//! Device lifecycle rules. Status transitions, offline detection.

use chrono::{DateTime, Utc};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Online,
    Degraded,
    Critical,
    Offline,
    Decommissioned,
}

pub fn derive_status(last_seen: Option<DateTime<Utc>>, current: Status, offline_threshold: Duration) -> Status {
    let now = Utc::now();
    let stale = match last_seen {
        Some(t) => now.signed_duration_since(t).to_std().unwrap_or_default() > offline_threshold,
        None => current == Status::Pending,
    };
    if matches!(current, Status::Decommissioned | Status::Pending) {
        return current;
    }
    if stale {
        Status::Offline
    } else {
        current
    }
}
