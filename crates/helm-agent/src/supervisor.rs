//! Top-level loop: collect metrics, buffer, ship over gRPC. Reconnects on
//! disconnect with exponential backoff capped at 60s.

use crate::buffer::Buffer;
use crate::collector::Collector;
use crate::config::Config;
use crate::{rotation, transport};
use std::sync::Arc;
use std::time::Duration;

pub async fn run(cfg: Config) -> anyhow::Result<()> {
    let buffer = Arc::new(Buffer::open(&cfg.buffer_path)?);
    let collector = Arc::new(Collector::new());

    // Cert rotation task — mTLS only (header/insecure mode has no cert). Runs
    // independently of the stream: it renews the on-disk cert ~7 days before
    // expiry, which the reconnect loop below picks up on its next handshake.
    if !cfg.insecure {
        let cfg = cfg.clone();
        tokio::spawn(rotation::run(cfg));
    }

    // Producer task: sample → buffer.
    {
        let buffer = buffer.clone();
        let collector = collector.clone();
        let interval = Duration::from_secs(cfg.sample_interval_seconds);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            loop {
                ticker.tick().await;
                let sample = collector.sample().await;
                if let Err(e) = buffer.append(&sample) {
                    tracing::warn!(error = %e, "buffer append failed");
                }
            }
        });
    }

    // Consumer: gRPC stream with reconnect.
    let mut backoff = Duration::from_secs(1);
    loop {
        match transport::connect_and_run(&cfg, buffer.clone()).await {
            Ok(()) => {
                tracing::info!("stream closed cleanly; reconnecting");
                backoff = Duration::from_secs(1);
            }
            Err(e) => {
                tracing::warn!(error = %e, "transport error; backing off");
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }
}
