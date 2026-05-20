//! Spawn N fake agents that connect insecurely and stream synthetic metrics.

use clap::Parser;
use futures::future::join_all;
use helm_proto::v1::{
    agent_message::Payload as A, agent_service_client::AgentServiceClient,
    server_message::Payload as S, AgentMessage, Hello, MetricSample,
};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;
use tonic::metadata::MetadataValue;
use tonic::transport::Channel;
use tonic::Request;

#[derive(Parser)]
pub struct Args {
    /// Number of fake devices to simulate.
    #[arg(long, default_value_t = 10)]
    pub count: u32,
    /// Server URL.
    #[arg(long, default_value = "http://localhost:50051")]
    pub server: String,
    /// Tenant slug.
    #[arg(long, default_value = "dev")]
    pub tenant: String,
    /// Hostname prefix.
    #[arg(long, default_value = "fake-")]
    pub prefix: String,
    /// Sample interval in seconds.
    #[arg(long, default_value_t = 2)]
    pub interval: u64,
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    tracing::info!(count = args.count, server = %args.server, "spawning fake fleet");

    let mut handles = Vec::with_capacity(args.count as usize);
    for i in 0..args.count {
        let hostname = format!("{}{:03}", args.prefix, i);
        let server = args.server.clone();
        let tenant = args.tenant.clone();
        let interval = args.interval;
        handles.push(tokio::spawn(async move {
            if let Err(e) = run_one(server, tenant, hostname.clone(), interval).await {
                tracing::warn!(device = %hostname, error = %e, "fake agent stopped");
            }
        }));
        // Slight stagger so we don't thundering-herd the server.
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    join_all(handles).await;
    Ok(())
}

async fn run_one(
    server: String,
    tenant: String,
    hostname: String,
    interval_s: u64,
) -> anyhow::Result<()> {
    let channel = Channel::from_shared(server)?.connect().await?;
    let mut client = AgentServiceClient::new(channel);

    let (tx, rx) = mpsc::channel::<AgentMessage>(32);
    let mut req = Request::new(ReceiverStream::new(rx));
    req.metadata_mut()
        .insert("x-helm-tenant", MetadataValue::try_from(tenant.as_str())?);
    req.metadata_mut().insert(
        "x-helm-hostname",
        MetadataValue::try_from(hostname.as_str())?,
    );

    let mut inbound = client.stream(req).await?.into_inner();

    // Hello.
    tx.send(AgentMessage {
        payload: Some(A::Hello(Hello {
            agent_version: format!("fake-{}", env!("CARGO_PKG_VERSION")),
            last_metric_seq_sent: 0,
            last_command_acked: 0,
        })),
    })
    .await?;

    // Producer: emit synthetic samples.
    let tx_p = tx.clone();
    let hostname_p = hostname.clone();
    tokio::spawn(async move {
        let mut seq: i64 = 1;
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_s));
        // Per-device phase so the fleet doesn't move as one.
        let phase: f32 = (hostname_p.bytes().map(|b| b as u32).sum::<u32>() % 360) as f32;
        loop {
            ticker.tick().await;
            if tx_p.is_closed() {
                break;
            }
            let t = seq as f32 / 10.0;
            let cpu = 30.0 + 20.0 * ((t + phase).sin()) + jitter(8.0);
            let mem = 50.0 + 10.0 * ((t * 0.3 + phase).cos()) + jitter(4.0);
            let disk = 40.0 + jitter(2.0);
            let temp = 55.0 + 5.0 * ((t * 0.5 + phase).sin()) + jitter(2.0);

            let sample = MetricSample {
                seq,
                ts: Some(prost_types::Timestamp::from(std::time::SystemTime::now())),
                cpu_pct: cpu.clamp(0.0, 100.0),
                cpu_load_1m: 0.0,
                cpu_load_5m: 0.0,
                cpu_load_15m: 0.0,
                mem_used_bytes: 0,
                mem_total_bytes: 0,
                mem_pct: mem.clamp(0.0, 100.0),
                swap_used_bytes: 0,
                disk_used_bytes: 0,
                disk_total_bytes: 0,
                disk_pct: disk.clamp(0.0, 100.0),
                disk_io_read_bps: 0,
                disk_io_write_bps: 0,
                temp_cpu_c: temp,
                temp_max_c: temp,
                throttle_count: 0,
                net_rx_bps: 0,
                net_tx_bps: 0,
                net_rx_packets: 0,
                net_tx_packets: 0,
                net_errors: 0,
                uptime_seconds: seq * interval_s as i64,
                process_count: 100,
            };
            let _ = tx_p
                .send(AgentMessage {
                    payload: Some(A::Metric(sample)),
                })
                .await;
            seq += 1;
        }
    });

    // Consumer: drain server messages.
    while let Some(item) = inbound.next().await {
        match item {
            Ok(msg) => {
                if let Some(S::Command(c)) = msg.payload {
                    tracing::info!(device = %hostname, cmd = %c.id, "fake agent received command");
                }
            }
            Err(e) => {
                anyhow::bail!("stream: {e}");
            }
        }
    }
    Ok(())
}

fn jitter(scale: f32) -> f32 {
    use rand::RngExt;
    let mut rng = rand::rng();
    (rng.random::<f32>() - 0.5) * 2.0 * scale
}
