//! HTTP request tracing span maker for the tower-http `TraceLayer`.
//!
//! Produces one OpenTelemetry-flavored server span per request, named by the
//! matched **route template** (e.g. `GET /api/v1/devices/{id}`) rather than the
//! raw path, so high-cardinality ids never become span names. When export is
//! disabled the OTel-specific bits (`otel.*` fields, `set_parent`) are inert —
//! the span is still a perfectly ordinary `tracing` span — so this is safe to
//! always install.

use axum::extract::{MatchedPath, Request};
use axum::http::HeaderMap;
use opentelemetry::propagation::Extractor;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Adapts an `http::HeaderMap` to the OTel propagation `Extractor` trait so the
/// global TraceContext propagator can read `traceparent`/`tracestate`.
struct HeaderExtractor<'a>(&'a HeaderMap);

impl Extractor for HeaderExtractor<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|v| v.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.0.keys().map(|k| k.as_str()).collect()
    }
}

/// Build the per-request span. Used as `TraceLayer::make_span_with`.
///
/// The span carries `http.request.method` and `http.route`, an empty
/// `http.response.status_code` field filled in on response, and the special
/// `otel.name`/`otel.kind` fields that `tracing-opentelemetry` maps onto the
/// exported span's name and SERVER kind. If the inbound request carries a W3C
/// `traceparent`, the extracted context is set as the span's parent so a
/// dashboard→server (or agent→server) call joins one end-to-end trace.
pub fn make_http_span(req: &Request) -> Span {
    let method = req.method().as_str();
    // Prefer the matched route template; fall back to the raw path only when no
    // route matched (e.g. a 404), which is low-cardinality in practice.
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str)
        .unwrap_or_else(|| req.uri().path());

    let span = tracing::info_span!(
        "http_request",
        otel.name = %format!("{method} {route}"),
        otel.kind = "server",
        http.request.method = %method,
        http.route = %route,
        http.response.status_code = tracing::field::Empty,
    );

    // Join an inbound distributed trace when present. With export disabled the
    // global propagator is the no-op propagator and `set_parent` finds no OTel
    // layer, so both calls are harmless no-ops.
    let parent_cx = opentelemetry::global::get_text_map_propagator(|propagator| {
        propagator.extract(&HeaderExtractor(req.headers()))
    });
    // `set_parent` errors when no OpenTelemetry layer is registered — exactly
    // the off-by-default case — so the result is intentionally ignored.
    let _ = span.set_parent(parent_cx);

    span
}
