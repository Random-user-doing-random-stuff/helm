//! Bi-directional stream handler. One task per device session.

use crate::bus::Event;
use crate::ingestion::identify::Identity;
use crate::storage;
use crate::AppState;
use helm_proto::v1::{
    agent_message::Payload as AgentPayload, server_message::Payload as ServerPayload, AgentMessage,
    Command, HelloAck, MetricAck, ServerMessage,
};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::{wrappers::ReceiverStream, Stream, StreamExt};
use tonic::{Status, Streaming};

const ACK_BATCH: usize = 64;
const ACK_FLUSH_INTERVAL: Duration = Duration::from_secs(2);
const COMMAND_POLL_INTERVAL: Duration = Duration::from_secs(1);

pub async fn handle(
    state: AppState,
    identity: Identity,
    mut inbound: Streaming<AgentMessage>,
) -> impl Stream<Item = Result<ServerMessage, Status>> {
    let (tx, rx) = mpsc::channel::<Result<ServerMessage, Status>>(64);

    tracing::info!(device = %identity.device_id, "stream opened");

    // Outbound: poll the command outbox and forward.
    {
        let state = state.clone();
        let tx = tx.clone();
        let device_id = identity.device_id;
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(COMMAND_POLL_INTERVAL);
            loop {
                tokio::select! {
                    _ = ticker.tick() => {}
                    _ = state.shutdown.cancelled() => break,
                }
                if tx.is_closed() {
                    break;
                }
                match storage::commands::claim_pending(&state.db, device_id, 8).await {
                    Ok(rows) => {
                        for r in rows {
                            let kind_enum = command_kind_to_proto(&r.kind);
                            let payload_json = match serde_json::to_vec(&r.payload) {
                                Ok(b) => b,
                                Err(e) => {
                                    tracing::error!(
                                        command_id = %r.command_id,
                                        error = %e,
                                        "failed to serialize command payload; skipping"
                                    );
                                    continue;
                                }
                            };
                            let cmd = Command {
                                id: r.command_id.to_string(),
                                kind: kind_enum as i32,
                                issued_at: Some(prost_types::Timestamp::from(
                                    std::time::SystemTime::now(),
                                )),
                                timeout_at: Some(prost_types::Timestamp::from(
                                    std::time::SystemTime::UNIX_EPOCH
                                        + std::time::Duration::from_secs(
                                            r.timeout_at.timestamp() as u64
                                        ),
                                )),
                                payload_json,
                                signature: r.signature,
                            };
                            let msg = ServerMessage {
                                payload: Some(ServerPayload::Command(cmd)),
                            };
                            if tx.send(Ok(msg)).await.is_err() {
                                return;
                            }
                        }
                    }
                    Err(e) => tracing::warn!(error = %e, "outbox poll failed"),
                }
            }
        });
    }

    // Inbound: drain agent messages, persist, periodically ack.
    {
        let state = state.clone();
        let tx_out = tx.clone();
        tokio::spawn(async move {
            let mut last_seq: i64 = 0;
            let mut pending_inserts: Vec<storage::metrics::InsertSample> = Vec::new();
            let mut flush = tokio::time::interval(ACK_FLUSH_INTERVAL);
            loop {
                tokio::select! {
                    _ = state.shutdown.cancelled() => {
                        tracing::info!(device = %identity.device_id, "server shutting down, closing stream");
                        break;
                    }
                    msg = inbound.next() => {
                        match msg {
                            Some(Ok(am)) => {
                                if let Err(e) = handle_agent_message(
                                    &state, &identity, am, &mut last_seq, &mut pending_inserts, &tx_out
                                ).await {
                                    tracing::warn!(error = %e, "msg handling failed");
                                }
                                if pending_inserts.len() >= ACK_BATCH {
                                    flush_inserts(&state, &identity, &mut pending_inserts, last_seq, &tx_out).await;
                                }
                            }
                            Some(Err(e)) => {
                                tracing::info!(error = %e, "stream error, closing");
                                break;
                            }
                            None => {
                                tracing::info!(device = %identity.device_id, "stream closed by peer");
                                break;
                            }
                        }
                    }
                    _ = flush.tick() => {
                        if !pending_inserts.is_empty() {
                            flush_inserts(&state, &identity, &mut pending_inserts, last_seq, &tx_out).await;
                        }
                    }
                }
            }
            // Final flush
            if !pending_inserts.is_empty() {
                flush_inserts(&state, &identity, &mut pending_inserts, last_seq, &tx_out).await;
            }
        });
    }

    ReceiverStream::new(rx)
}

async fn handle_agent_message(
    state: &AppState,
    identity: &Identity,
    am: AgentMessage,
    last_seq: &mut i64,
    pending: &mut Vec<storage::metrics::InsertSample>,
    tx_out: &mpsc::Sender<Result<ServerMessage, Status>>,
) -> anyhow::Result<()> {
    let Some(p) = am.payload else { return Ok(()) };
    match p {
        AgentPayload::Hello(h) => {
            tracing::info!(
                device = %identity.device_id,
                agent_version = %h.agent_version,
                last_metric_seq = h.last_metric_seq_sent,
                "hello"
            );
            let ack = ServerMessage {
                payload: Some(ServerPayload::HelloAck(HelloAck {
                    max_inflight_metrics: 256,
                    server_time_unix_ms: chrono::Utc::now().timestamp_millis(),
                    command_verifying_key: state.signer.verifying_key_bytes().to_vec(),
                })),
            };
            let _ = tx_out.send(Ok(ack)).await;
        }
        AgentPayload::Metric(m) => {
            let ts = ts_from_proto(m.ts.as_ref());
            *last_seq = (*last_seq).max(m.seq);
            pending.push(storage::metrics::InsertSample {
                device_id: identity.device_id,
                tenant_id: identity.tenant_id,
                ts,
                seq: m.seq,
                cpu_pct: opt_real(m.cpu_pct),
                mem_pct: opt_real(m.mem_pct),
                disk_pct: opt_real(m.disk_pct),
                temp_cpu_c: opt_real(m.temp_cpu_c),
                temp_max_c: opt_real(m.temp_max_c),
                raw: None,
            });
            state.bus.publish(Event::MetricSample {
                tenant_id: identity.tenant_id,
                device_id: identity.device_id,
                cpu_pct: opt_real(m.cpu_pct),
                mem_pct: opt_real(m.mem_pct),
                ts_unix_ms: ts.timestamp_millis(),
            });
        }
        AgentPayload::Event(_e) => {
            // TODO: persist into helm_metrics.events
        }
        AgentPayload::CommandAck(a) => {
            let cmd_id: uuid::Uuid = a.command_id.parse()?;
            let state_str = match a.state {
                1 => "received",
                2 => "running",
                3 => "succeeded",
                4 => "failed",
                5 => "rejected",
                _ => "received",
            };
            storage::commands::record_ack(
                &state.db,
                cmd_id,
                state_str,
                a.exit_code,
                a.stdout.as_deref(),
                a.stderr.as_deref(),
                a.error.as_deref(),
            )
            .await?;
        }
        AgentPayload::Heartbeat(_) => {
            mark_seen(state, identity).await;
        }
    }
    Ok(())
}

/// Update `last_seen_at` for the streaming device and, if it had been marked
/// offline, publish the offline→online transition so the dashboard updates
/// live. Called on every metric flush (a streaming device is, by definition,
/// alive) and on heartbeats.
async fn mark_seen(state: &AppState, identity: &Identity) {
    match storage::devices::touch_seen(&state.db, identity.device_id).await {
        Ok(true) => state.bus.publish(crate::bus::Event::StatusChanged {
            tenant_id: identity.tenant_id,
            device_id: identity.device_id,
            status: "online".into(),
        }),
        Ok(false) => {}
        Err(e) => tracing::warn!(error = %e, "touch_seen failed"),
    }
}

// The long-lived Stream RPC isn't spanned for its whole lifetime; instead each
// metric batch-persist is its own bounded span carrying the device id and row
// count. Detached from the RPC span (background task), so it roots its own
// trace — that's intentional, keeping span duration tied to a unit of work.
#[tracing::instrument(
    name = "ingest.flush_batch",
    skip_all,
    fields(device.id = %identity.device_id, rows = pending.len())
)]
async fn flush_inserts(
    state: &AppState,
    identity: &Identity,
    pending: &mut Vec<storage::metrics::InsertSample>,
    last_seq: i64,
    tx_out: &mpsc::Sender<Result<ServerMessage, Status>>,
) {
    let started = std::time::Instant::now();
    let result = storage::metrics::insert_batch(&state.db, pending).await;
    state.metrics.observe_ingest_batch(started.elapsed());
    match result {
        Ok(n) => {
            state.metrics.inc_ingested(n);
            tracing::debug!(rows = n, "inserted metrics batch");
        }
        Err(e) => tracing::warn!(error = %e, "metric insert failed"),
    }
    pending.clear();
    // A device that just streamed metrics is alive now — keep last_seen fresh
    // and revive it if the offline sweep had marked it down.
    mark_seen(state, identity).await;
    let ack = ServerMessage {
        payload: Some(ServerPayload::MetricAck(MetricAck {
            up_to_seq: last_seq,
        })),
    };
    let _ = tx_out.send(Ok(ack)).await;
}

fn ts_from_proto(t: Option<&prost_types::Timestamp>) -> chrono::DateTime<chrono::Utc> {
    match t {
        Some(p) => {
            // Proto Timestamp nanos are defined as [0, 999_999_999] but a
            // malformed agent could send a negative value; clamp before cast.
            let nanos = p.nanos.max(0) as u32;
            chrono::DateTime::from_timestamp(p.seconds, nanos).unwrap_or_else(chrono::Utc::now)
        }
        None => chrono::Utc::now(),
    }
}

fn opt_real(v: f32) -> Option<f32> {
    if v.is_nan() || v == 0.0 {
        None
    } else {
        Some(v)
    }
}

fn command_kind_to_proto(kind: &str) -> helm_proto::v1::CommandKind {
    use helm_proto::v1::CommandKind as K;
    match kind {
        "reboot" => K::Reboot,
        "shutdown" => K::Shutdown,
        "restart_service" => K::RestartService,
        "clear_tmp" => K::ClearTmp,
        "update_agent" => K::UpdateAgent,
        "rotate_cert" => K::RotateCert,
        "run_script" => K::RunScript,
        "collect_diagnostics" => K::CollectDiagnostics,
        _ => K::Unspecified,
    }
}
