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

/// Process-lifetime counters + latency histograms. Lives in `AppState` as an
/// `Arc`. `Default` is implemented manually because the histograms need their
/// bucket bounds.
#[derive(Debug)]
pub struct Metrics {
    /// Metric samples successfully persisted since server start.
    metrics_ingested_total: AtomicU64,
    /// End-to-end HTTP request latency.
    http_request_seconds: Histogram,
    /// Time to insert one metric batch into the hypertable.
    ingest_batch_seconds: Histogram,
}

/// Prometheus' default latency buckets (seconds). Reasonable for both HTTP
/// requests and DB batch inserts on this workload.
const DEFAULT_LATENCY_BUCKETS: &[f64] = &[
    0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];

impl Default for Metrics {
    fn default() -> Self {
        Self {
            metrics_ingested_total: AtomicU64::new(0),
            http_request_seconds: Histogram::new(DEFAULT_LATENCY_BUCKETS.to_vec()),
            ingest_batch_seconds: Histogram::new(DEFAULT_LATENCY_BUCKETS.to_vec()),
        }
    }
}

impl Metrics {
    pub fn inc_ingested(&self, n: u64) {
        self.metrics_ingested_total.fetch_add(n, Ordering::Relaxed);
    }

    pub fn observe_http(&self, elapsed: std::time::Duration) {
        self.http_request_seconds.observe_duration(elapsed);
    }

    pub fn observe_ingest_batch(&self, elapsed: std::time::Duration) {
        self.ingest_batch_seconds.observe_duration(elapsed);
    }
}

/// A fixed-bucket latency histogram. Buckets are non-cumulative atomics
/// (cumulative counts are computed at snapshot time); the sum is accumulated in
/// nanoseconds to avoid an atomic `f64`.
#[derive(Debug)]
pub struct Histogram {
    /// Ascending upper bounds (`le`), excluding the implicit `+Inf`.
    bounds: Vec<f64>,
    /// One counter per bound plus a trailing `+Inf` overflow bucket.
    buckets: Vec<AtomicU64>,
    sum_nanos: AtomicU64,
}

impl Histogram {
    pub fn new(bounds: Vec<f64>) -> Self {
        let n = bounds.len() + 1; // + the +Inf overflow bucket
        Self {
            bounds,
            buckets: (0..n).map(|_| AtomicU64::new(0)).collect(),
            sum_nanos: AtomicU64::new(0),
        }
    }

    pub fn observe(&self, seconds: f64) {
        let seconds = seconds.max(0.0);
        let idx = self
            .bounds
            .iter()
            .position(|&b| seconds <= b)
            .unwrap_or(self.bounds.len());
        self.buckets[idx].fetch_add(1, Ordering::Relaxed);
        self.sum_nanos
            .fetch_add((seconds * 1e9) as u64, Ordering::Relaxed);
    }

    pub fn observe_duration(&self, d: std::time::Duration) {
        self.observe(d.as_secs_f64());
    }

    fn snapshot(&self) -> HistogramSnapshot {
        let mut cumulative = Vec::with_capacity(self.bounds.len());
        let mut running = 0u64;
        for b in &self.buckets[..self.bounds.len()] {
            running += b.load(Ordering::Relaxed);
            cumulative.push(running);
        }
        running += self.buckets[self.bounds.len()].load(Ordering::Relaxed); // +Inf
        HistogramSnapshot {
            bounds: self.bounds.clone(),
            cumulative,
            count: running,
            sum_secs: self.sum_nanos.load(Ordering::Relaxed) as f64 / 1e9,
        }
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
    pub http_request_seconds: HistogramSnapshot,
    pub ingest_batch_seconds: HistogramSnapshot,
}

/// Rendered histogram values: cumulative bucket counts aligned with `bounds`,
/// plus the total count and sum.
#[derive(Debug, Clone)]
pub struct HistogramSnapshot {
    pub bounds: Vec<f64>,
    pub cumulative: Vec<u64>,
    pub count: u64,
    pub sum_secs: f64,
}

/// Axum middleware: record each request's wall-clock latency. Mounted on the
/// whole router; WS upgrades return their 101 promptly so they don't skew it.
pub async fn track_http(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let started = std::time::Instant::now();
    let resp = next.run(req).await;
    state.metrics.observe_http(started.elapsed());
    resp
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
        http_request_seconds: state.metrics.http_request_seconds.snapshot(),
        ingest_batch_seconds: state.metrics.ingest_batch_seconds.snapshot(),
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

    emit_histogram(
        &mut out,
        "helm_http_request_duration_seconds",
        "End-to-end HTTP request latency.",
        &s.http_request_seconds,
    );
    emit_histogram(
        &mut out,
        "helm_ingest_batch_duration_seconds",
        "Time to insert one metric batch into the hypertable.",
        &s.ingest_batch_seconds,
    );

    out
}

fn emit(out: &mut String, name: &str, help: &str, typ: &str, value: i64) {
    out.push_str(&format!("# HELP {name} {help}\n"));
    out.push_str(&format!("# TYPE {name} {typ}\n"));
    out.push_str(&format!("{name} {value}\n"));
}

fn emit_histogram(out: &mut String, name: &str, help: &str, h: &HistogramSnapshot) {
    out.push_str(&format!("# HELP {name} {help}\n"));
    out.push_str(&format!("# TYPE {name} histogram\n"));
    for (bound, cumulative) in h.bounds.iter().zip(&h.cumulative) {
        out.push_str(&format!("{name}_bucket{{le=\"{bound}\"}} {cumulative}\n"));
    }
    out.push_str(&format!("{name}_bucket{{le=\"+Inf\"}} {}\n", h.count));
    out.push_str(&format!("{name}_sum {}\n", h.sum_secs));
    out.push_str(&format!("{name}_count {}\n", h.count));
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
        let h = Histogram::new(vec![0.1, 0.5, 1.0]);
        h.observe(0.05);
        h.observe(0.2);
        Snapshot {
            version: "1.2.3".into(),
            devices_online: 7,
            devices_total: 10,
            alerts_firing: 2,
            metrics_ingested_total: 18_432,
            http_request_seconds: h.snapshot(),
            ingest_batch_seconds: Histogram::new(vec![0.1, 0.5, 1.0]).snapshot(),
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

    #[test]
    fn histogram_buckets_are_cumulative() {
        let h = Histogram::new(vec![0.1, 0.5, 1.0]);
        h.observe(0.05); // → le=0.1
        h.observe(0.2); // → le=0.5
        h.observe(0.2); // → le=0.5
        h.observe(5.0); // → +Inf overflow

        let s = h.snapshot();
        // Cumulative: ≤0.1 = 1, ≤0.5 = 3, ≤1.0 = 3.
        assert_eq!(s.cumulative, vec![1, 3, 3]);
        assert_eq!(s.count, 4, "+Inf bucket is included in the total count");
        assert!((s.sum_secs - (0.05 + 0.2 + 0.2 + 5.0)).abs() < 1e-6);
    }

    #[test]
    fn histogram_renders_buckets_sum_and_count() {
        let mut s = sample();
        // Replace ingest histogram with a known one.
        let h = Histogram::new(vec![0.1, 0.5]);
        h.observe(0.05);
        h.observe(2.0); // +Inf
        s.ingest_batch_seconds = h.snapshot();

        let out = render_exposition(&s);
        assert!(out.contains("# TYPE helm_ingest_batch_duration_seconds histogram"));
        assert!(out.contains("helm_ingest_batch_duration_seconds_bucket{le=\"0.1\"} 1"));
        assert!(out.contains("helm_ingest_batch_duration_seconds_bucket{le=\"0.5\"} 1"));
        assert!(out.contains("helm_ingest_batch_duration_seconds_bucket{le=\"+Inf\"} 2"));
        assert!(out.contains("helm_ingest_batch_duration_seconds_count 2"));
    }
}
