//! Offline detection. A device's `status` goes `online` while it streams
//! (see `storage::devices::touch_seen`); this background task flips it to
//! `offline` once it has been quiet longer than `offline_threshold_seconds`,
//! and publishes `StatusChanged` so the dashboard updates live. Without it a
//! dead agent would read "online" forever.

use crate::bus::Event;
use crate::storage::devices;
use crate::AppState;
use std::time::Duration;

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let threshold = state.cfg.offline_threshold_seconds as f64;
    // Sweep at half the threshold (bounded to [5s, 60s]) so a quiet device is
    // marked offline within ~1.5× the threshold.
    let period = Duration::from_secs((state.cfg.offline_threshold_seconds / 2).clamp(5, 60));
    let mut tick = tokio::time::interval(period);
    tracing::info!(
        threshold_s = state.cfg.offline_threshold_seconds,
        period_s = period.as_secs(),
        "liveness sweep started"
    );

    loop {
        tokio::select! {
            _ = state.shutdown.cancelled() => {
                tracing::info!("liveness sweep stopping");
                break;
            }
            _ = tick.tick() => {}
        }
        match devices::mark_stale_offline(&state.db, threshold).await {
            Ok(transitioned) => {
                for (device_id, tenant_id) in transitioned {
                    tracing::info!(%device_id, "device marked offline (no recent signal)");
                    state.bus.publish(Event::StatusChanged {
                        tenant_id,
                        device_id,
                        status: "offline".into(),
                    });
                }
            }
            Err(e) => tracing::warn!(error = %e, "offline sweep failed"),
        }
    }
    Ok(())
}
