//! Prometheus `/metrics` endpoint (text exposition format v0.0.4).
//!
//! Two kinds of series:
//!   - **Counters** are process-lifetime atomics held in [`Metrics`] (in
//!     `AppState`) and incremented on the hot path (e.g. metric ingestion).
//!   - **Gauges** that reflect current fleet state are queried from the DB at
//!     scrape time, so they're always accurate rather than drifting from a
//!     missed in-process increment.
//!
//! We hand-render the (simple, stable) exposition format rather than pull in a
//! metrics framework + global recorder: the set is small, has no dynamic
//! labels, and staying state-based keeps it testable without globals.
//!
//! The endpoint is unauthenticated, like `/healthz` — scrapers can't easily
//! carry a bearer token. Keep it on a private network / behind the LB. Latency
//! histograms are a deliberate follow-up (see docs/roadmap.md).

use crate::AppState;
use axum::{
    extract::State,
    http::{header::CONTENT_TYPE, StatusCode},
    response::{IntoResponse, Response},
};
use std::sync::atomic::{AtomicU64, Ordering};

/// Process-lifetime counters. Lives in `AppState` as an `Arc`.
#[derive(Debug, Default)]
pub struct Metrics {
    /// Metric samples successfully persisted since server start.
    metrics_ingested_total: AtomicU64,
}

impl Metrics {
    pub fn inc_ingested(&self, n: u64) {
        self.metrics_ingested_total.fetch_add(n, Ordering::Relaxed);
    }
}

/// A point-in-time view of every exported series.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub version: String,
    pub devices_online: i64,
    pub devices_total: i64,
    pub alerts_firing: i64,
    pub metrics_ingested_total: u64,
}

/// `GET /metrics` — Prometheus scrape target.
pub async fn handler(State(state): State<AppState>) -> Response {
    match gather(&state).await {
        Ok(snap) => (
            [(CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
            render_exposition(&snap),
        )
            .into_response(),
        Err(e) => {
            // Return 5xx so the scraper marks the target down rather than
            // recording stale/zero values as if they were real.
            tracing::warn!(error = %e, "metrics scrape failed");
            (StatusCode::INTERNAL_SERVER_ERROR, "metrics unavailable").into_response()
        }
    }
}

/// Collect the current values. Cross-tenant aggregate counts — this is an
/// operational view of the whole server, not a tenant-scoped API.
pub async fn gather(state: &AppState) -> anyhow::Result<Snapshot> {
    let devices_online: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM helm.devices WHERE status = 'online' AND decommissioned_at IS NULL",
    )
    .fetch_one(&state.db)
    .await?;

    let devices_total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM helm.devices WHERE decommissioned_at IS NULL")
            .fetch_one(&state.db)
            .await?;

    let alerts_firing: i64 =
        sqlx::query_scalar("SELECT count(*) FROM helm.alerts WHERE state = 'firing'")
            .fetch_one(&state.db)
            .await?;

    Ok(Snapshot {
        version: env!("CARGO_PKG_VERSION").to_string(),
        devices_online,
        devices_total,
        alerts_firing,
        metrics_ingested_total: state.metrics.metrics_ingested_total.load(Ordering::Relaxed),
    })
}

/// Render a [`Snapshot`] into the Prometheus text exposition format. Pure, so
/// it's unit-testable without a DB.
pub fn render_exposition(s: &Snapshot) -> String {
    let mut out = String::new();

    out.push_str("# HELP helm_build_info Build metadata; value is always 1.\n");
    out.push_str("# TYPE helm_build_info gauge\n");
    out.push_str(&format!(
        "helm_build_info{{version=\"{}\"}} 1\n",
        escape_label_value(&s.version)
    ));

    emit(
        &mut out,
        "helm_devices_online",
        "Devices currently online (not decommissioned).",
        "gauge",
        s.devices_online,
    );
    emit(
        &mut out,
        "helm_devices_total",
        "Devices known to the fleet (not decommissioned).",
        "gauge",
        s.devices_total,
    );
    emit(
        &mut out,
        "helm_alerts_firing",
        "Alerts currently in the firing state.",
        "gauge",
        s.alerts_firing,
    );
    emit(
        &mut out,
        "helm_metrics_ingested_total",
        "Metric samples persisted since server start.",
        "counter",
        s.metrics_ingested_total as i64,
    );

    out
}

fn emit(out: &mut String, name: &str, help: &str, typ: &str, value: i64) {
    out.push_str(&format!("# HELP {name} {help}\n"));
    out.push_str(&format!("# TYPE {name} {typ}\n"));
    out.push_str(&format!("{name} {value}\n"));
}

/// Escape a label value per the exposition format: backslash, double-quote and
/// newline. (Our only label is the crate version, but escape defensively.)
fn escape_label_value(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Snapshot {
        Snapshot {
            version: "1.2.3".into(),
            devices_online: 7,
            devices_total: 10,
            alerts_firing: 2,
            metrics_ingested_total: 18_432,
        }
    }

    #[test]
    fn renders_each_family_with_help_type_and_value() {
        let out = render_exposition(&sample());
        assert!(out.contains("helm_build_info{version=\"1.2.3\"} 1"));
        assert!(out.contains("# TYPE helm_devices_online gauge"));
        assert!(out.contains("\nhelm_devices_online 7\n"));
        assert!(out.contains("\nhelm_devices_total 10\n"));
        assert!(out.contains("\nhelm_alerts_firing 2\n"));
        assert!(out.contains("# TYPE helm_metrics_ingested_total counter"));
        assert!(out.contains("\nhelm_metrics_ingested_total 18432\n"));
    }

    #[test]
    fn every_series_has_exactly_one_help_and_type() {
        let out = render_exposition(&sample());
        for name in [
            "helm_build_info",
            "helm_devices_online",
            "helm_devices_total",
            "helm_alerts_firing",
            "helm_metrics_ingested_total",
        ] {
            assert_eq!(
                out.matches(&format!("# HELP {name} ")).count(),
                1,
                "{name} should have exactly one HELP line"
            );
            assert_eq!(
                out.matches(&format!("# TYPE {name} ")).count(),
                1,
                "{name} should have exactly one TYPE line"
            );
        }
    }

    #[test]
    fn label_values_are_escaped() {
        let mut s = sample();
        s.version = r#"1.0"weird\path"#.into();
        let out = render_exposition(&s);
        assert!(out.contains(r#"version="1.0\"weird\\path""#));
    }

    #[test]
    fn inc_ingested_accumulates() {
        let m = Metrics::default();
        m.inc_ingested(3);
        m.inc_ingested(5);
        assert_eq!(m.metrics_ingested_total.load(Ordering::Relaxed), 8);
    }
}
