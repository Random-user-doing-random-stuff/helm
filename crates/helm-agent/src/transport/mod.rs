//! gRPC bi-directional streaming transport.
//!
//! Two modes:
//!   - **insecure** (dev/CI): plain HTTP/2 + identity metadata headers.
//!   - **mTLS** (prod): client cert + key + CA bundle from disk.

use crate::buffer::Buffer;
use crate::config::Config;
use helm_proto::v1::{
    agent_message::Payload as A,
    agent_service_client::AgentServiceClient,
    server_message::Payload as S,
    AgentMessage, Hello, MetricSample,
};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::{wrappers::ReceiverStream, StreamExt};
use tonic::transport::{Channel, ClientTlsConfig, Endpoint, Identity};
use tonic::{metadata::MetadataValue, Request};

pub async fn connect_and_run(cfg: &Config, buffer: Arc<Buffer>) -> anyhow::Result<()> {
    let channel = build_channel(cfg).await?;
    let mut client = AgentServiceClient::new(channel);

    // Outbound channel: messages we send to the server.
    let (tx, rx) = mpsc::channel::<AgentMessage>(64);
    let outbound = ReceiverStream::new(rx);

    // For insecure mode, attach identity metadata to the streaming request.
    let mut req = Request::new(outbound);
    if cfg.insecure {
        let tenant = MetadataValue::try_from(cfg.tenant.as_str())?;
        let hostname = MetadataValue::try_from(
            cfg.hostname.as_deref().unwrap_or("unknown-host"),
        )?;
        req.metadata_mut().insert("x-helm-tenant", tenant);
        req.metadata_mut().insert("x-helm-hostname", hostname);
    }

    let mut inbound = client.stream(req).await?.into_inner();

    // Send Hello.
    let hello = AgentMessage {
        payload: Some(A::Hello(Hello {
            agent_version: env!("CARGO_PKG_VERSION").into(),
            last_metric_seq_sent: 0,
            last_command_acked: 0,
        })),
    };
    tx.send(hello).await.ok();

    // Drain buffer task: every N ms, ship any pending samples.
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
                        }
                        S::MetricAck(ack) => {
                            if let Err(e) = buffer.ack(ack.up_to_seq) {
                                tracing::warn!(error = %e, "buffer ack failed");
                            }
                        }
                        S::Command(_cmd) => {
                            // TODO: dispatch to commands::execute and send CommandAck.
                            tracing::info!("command received (executor stub)");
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

async fn build_channel(cfg: &Config) -> anyhow::Result<Channel> {
    let endpoint = Endpoint::from_shared(cfg.server_url.clone())?
        .timeout(Duration::from_secs(30))
        .tcp_keepalive(Some(Duration::from_secs(30)))
        .http2_keep_alive_interval(Duration::from_secs(20));

    if cfg.insecure {
        return Ok(endpoint.connect().await?);
    }

    // mTLS: load client cert + key, CA bundle.
    let cert = std::fs::read(&cfg.cert_path)?;
    let key = std::fs::read(&cfg.key_path)?;
    let ca = std::fs::read(&cfg.ca_bundle_path)?;

    let identity = Identity::from_pem(cert, key);
    let ca_cert = tonic::transport::Certificate::from_pem(ca);

    let tls = ClientTlsConfig::new().identity(identity).ca_certificate(ca_cert);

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
