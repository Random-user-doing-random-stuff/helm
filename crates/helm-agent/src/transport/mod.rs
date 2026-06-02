//! gRPC bi-directional streaming transport.
//!
//! Two modes:
//!   - **insecure** (dev/CI): plain HTTP/2 + identity metadata headers.
//!   - **mTLS** (prod): client cert + key + CA bundle from disk.

use crate::buffer::Buffer;
use crate::commands::{allowlist::Kind, executor, update, verify};
use crate::config::Config;
use ed25519_dalek::VerifyingKey;
use helm_proto::v1::{
    agent_message::Payload as A, agent_service_client::AgentServiceClient,
    server_message::Payload as S, AgentMessage, CommandAck, CommandAckState, Hello, MetricSample,
};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex};
use tokio_stream::{wrappers::ReceiverStream, StreamExt};
use tonic::transport::{Channel, ClientTlsConfig, Endpoint, Identity};
use tonic::{metadata::MetadataValue, Request};

pub async fn connect_and_run(cfg: &Config, buffer: Arc<Buffer>) -> anyhow::Result<()> {
    let channel = build_channel(cfg).await?;
    let mut client = AgentServiceClient::new(channel);

    let (tx, rx) = mpsc::channel::<AgentMessage>(64);
    let outbound = ReceiverStream::new(rx);

    let mut req = Request::new(outbound);
    if cfg.insecure {
        let tenant = MetadataValue::try_from(cfg.tenant.as_str())?;
        let hostname = MetadataValue::try_from(cfg.hostname.as_deref().unwrap_or("unknown-host"))?;
        req.metadata_mut().insert("x-helm-tenant", tenant);
        req.metadata_mut().insert("x-helm-hostname", hostname);
    }

    let mut inbound = client.stream(req).await?.into_inner();

    // Hello.
    let hello = AgentMessage {
        payload: Some(A::Hello(Hello {
            agent_version: env!("CARGO_PKG_VERSION").into(),
            last_metric_seq_sent: 0,
            last_command_acked: 0,
        })),
    };
    tx.send(hello).await.ok();

    // Server-issued verifying key, populated after HelloAck.
    let verifying_key: Arc<Mutex<Option<VerifyingKey>>> = Arc::new(Mutex::new(None));

    // Drain buffer task.
    {
        let buffer = buffer.clone();
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_millis(500));
            loop {
                ticker.tick().await;
                if tx.is_closed() {
                    break;
                }
                let pending = match buffer.drain(64) {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::warn!(error = %e, "buffer drain failed");
                        continue;
                    }
                };
                for row in pending {
                    let msg = AgentMessage {
                        payload: Some(A::Metric(row_to_metric(row))),
                    };
                    if tx.send(msg).await.is_err() {
                        return;
                    }
                }
            }
        });
    }

    // Inbound: ack metrics, execute commands.
    while let Some(item) = inbound.next().await {
        match item {
            Ok(msg) => {
                if let Some(p) = msg.payload {
                    match p {
                        S::HelloAck(h) => {
                            tracing::info!(
                                max_inflight = h.max_inflight_metrics,
                                "server hello-ack"
                            );
                            match verify::build_key(&h.command_verifying_key) {
                                Ok(k) => {
                                    *verifying_key.lock().await = Some(k);
                                    tracing::info!("command verifying key installed");
                                }
                                Err(e) => {
                                    tracing::warn!(error = %e, "invalid verifying key in HelloAck");
                                }
                            }
                            // A healthy connection is the success signal for a
                            // pending self-update: clear the marker so the
                            // rollback guard stands down.
                            update::confirm(env!("CARGO_PKG_VERSION"));
                        }
                        S::MetricAck(ack) => {
                            if let Err(e) = buffer.ack(ack.up_to_seq) {
                                tracing::warn!(error = %e, "buffer ack failed");
                            }
                        }
                        S::Command(cmd) => {
                            let key = *verifying_key.lock().await;
                            let tx = tx.clone();
                            let cfg = cfg.clone();
                            tokio::spawn(async move {
                                handle_command(cmd, key, tx, cfg).await;
                            });
                        }
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "stream recv error");
                anyhow::bail!("stream closed: {e}");
            }
        }
    }
    Ok(())
}

async fn handle_command(
    cmd: helm_proto::v1::Command,
    key: Option<VerifyingKey>,
    tx: mpsc::Sender<AgentMessage>,
    cfg: Config,
) {
    let now = std::time::SystemTime::now();
    let now_ts = prost_types::Timestamp::from(now);

    // Verify signature first.
    let Some(key) = key else {
        send_ack(
            &tx,
            &cmd.id,
            CommandAckState::Rejected,
            now_ts,
            None,
            None,
            None,
            Some("no verifying key yet"),
        )
        .await;
        return;
    };
    let timeout_at_s = cmd.timeout_at.as_ref().map(|t| t.seconds).unwrap_or(0);
    let canonical = verify::canonical_bytes(
        &cmd.id,
        &kind_str(cmd.kind),
        &cmd.payload_json,
        timeout_at_s,
    );
    if !verify::verify(&key, &canonical, &cmd.signature) {
        send_ack(
            &tx,
            &cmd.id,
            CommandAckState::Rejected,
            now_ts,
            None,
            None,
            None,
            Some("bad signature"),
        )
        .await;
        return;
    }

    let Some(kind) = Kind::from_proto(cmd.kind) else {
        send_ack(
            &tx,
            &cmd.id,
            CommandAckState::Rejected,
            now_ts,
            None,
            None,
            None,
            Some("unknown command kind"),
        )
        .await;
        return;
    };

    // Announce running.
    send_ack(
        &tx,
        &cmd.id,
        CommandAckState::Running,
        now_ts,
        None,
        None,
        None,
        None,
    )
    .await;

    let payload: serde_json::Value =
        serde_json::from_slice(&cmd.payload_json).unwrap_or(serde_json::Value::Null);

    // update_agent is special: it needs the channel (to download) and the
    // verifying key (to check the manifest), and on success it must restart the
    // process. Everything else is a self-contained executor action.
    let (result, restart) = if kind == Kind::UpdateAgent {
        update::apply(&cfg, &key, &payload).await.into_result()
    } else {
        (
            executor::execute(kind, &payload, &cfg.scripts_dir).await,
            false,
        )
    };

    let final_state = if result.exit_code == 0 {
        CommandAckState::Succeeded
    } else {
        CommandAckState::Failed
    };
    let completed_ts = prost_types::Timestamp::from(std::time::SystemTime::now());
    send_ack(
        &tx,
        &cmd.id,
        final_state,
        completed_ts,
        Some(result.exit_code),
        Some(result.stdout),
        Some(result.stderr),
        None,
    )
    .await;

    // The binary has been swapped and the rollback guard armed; give the ack a
    // moment to flush over the stream, then exit so systemd starts the new
    // binary. On the next healthy connect the new agent clears the marker.
    if restart {
        tokio::time::sleep(Duration::from_secs(2)).await;
        tracing::info!("restarting into the updated binary");
        std::process::exit(0);
    }
}

#[allow(clippy::too_many_arguments)]
async fn send_ack(
    tx: &mpsc::Sender<AgentMessage>,
    command_id: &str,
    state: CommandAckState,
    at: prost_types::Timestamp,
    exit_code: Option<i32>,
    stdout: Option<String>,
    stderr: Option<String>,
    error: Option<&str>,
) {
    let ack = CommandAck {
        command_id: command_id.to_string(),
        state: state as i32,
        at: Some(at),
        exit_code,
        stdout,
        stderr,
        error: error.map(|s| s.to_string()),
    };
    let _ = tx
        .send(AgentMessage {
            payload: Some(A::CommandAck(ack)),
        })
        .await;
}

fn kind_str(k: i32) -> String {
    use helm_proto::v1::CommandKind as K;
    let kind = match k {
        x if x == K::Reboot as i32 => "reboot",
        x if x == K::Shutdown as i32 => "shutdown",
        x if x == K::RestartService as i32 => "restart_service",
        x if x == K::ClearTmp as i32 => "clear_tmp",
        x if x == K::UpdateAgent as i32 => "update_agent",
        x if x == K::RotateCert as i32 => "rotate_cert",
        x if x == K::RunScript as i32 => "run_script",
        x if x == K::CollectDiagnostics as i32 => "collect_diagnostics",
        _ => "unspecified",
    };
    kind.to_string()
}

pub(crate) async fn build_channel(cfg: &Config) -> anyhow::Result<Channel> {
    let endpoint = Endpoint::from_shared(cfg.server_url.clone())?
        .timeout(Duration::from_secs(30))
        .tcp_keepalive(Some(Duration::from_secs(30)))
        .http2_keep_alive_interval(Duration::from_secs(20));

    if cfg.insecure {
        return Ok(endpoint.connect().await?);
    }

    // rustls 0.23 needs an explicit provider when more than one is in the
    // graph (ring via tonic's tls-ring + aws-lc-rs via rustls defaults), or
    // the first handshake panics. Install ring once. Idempotent.
    let _ = rustls::crypto::ring::default_provider().install_default();

    let cert = std::fs::read(&cfg.cert_path)?;
    let key = std::fs::read(&cfg.key_path)?;
    let ca = std::fs::read(&cfg.ca_bundle_path)?;

    let identity = Identity::from_pem(cert, key);
    let ca_cert = tonic::transport::Certificate::from_pem(ca);

    let tls = ClientTlsConfig::new()
        .identity(identity)
        .ca_certificate(ca_cert);

    Ok(endpoint.tls_config(tls)?.connect().await?)
}

fn row_to_metric(row: crate::buffer::Pending) -> MetricSample {
    let ts = prost_types::Timestamp::from(
        std::time::UNIX_EPOCH + std::time::Duration::from_millis(row.ts_ms.max(0) as u64),
    );
    MetricSample {
        seq: row.seq,
        ts: Some(ts),
        cpu_pct: row.cpu_pct.unwrap_or(0.0),
        cpu_load_1m: 0.0,
        cpu_load_5m: 0.0,
        cpu_load_15m: 0.0,
        mem_used_bytes: 0,
        mem_total_bytes: 0,
        mem_pct: row.mem_pct.unwrap_or(0.0),
        swap_used_bytes: 0,
        disk_used_bytes: 0,
        disk_total_bytes: 0,
        disk_pct: row.disk_pct.unwrap_or(0.0),
        disk_io_read_bps: 0,
        disk_io_write_bps: 0,
        temp_cpu_c: row.temp_cpu_c.unwrap_or(0.0),
        temp_max_c: 0.0,
        throttle_count: 0,
        net_rx_bps: 0,
        net_tx_bps: 0,
        net_rx_packets: 0,
        net_tx_packets: 0,
        net_errors: 0,
        uptime_seconds: 0,
        process_count: 0,
    }
}
