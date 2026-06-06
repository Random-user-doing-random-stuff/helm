//! Per-RPC tracing spans for the gRPC ingestion service.
//!
//! Mirrors `api::mw::trace` on the HTTP side: each RPC gets one SERVER span
//! named by the RPC method, and an inbound W3C `traceparent` carried in the
//! request metadata is set as the span's parent so an agent→server call joins
//! one end-to-end trace. Long-lived `Stream` RPCs are deliberately *not* wrapped
//! for their whole lifetime — the establishment is spanned here and the
//! per-batch persist work is spanned where it happens (see `stream.rs`).
//!
//! When export is disabled the `otel.*` fields and `set_parent` are inert, so
//! these spans are always safe to create.

use opentelemetry::propagation::Extractor;
use tonic::metadata::{KeyRef, MetadataMap};
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Adapts a tonic `MetadataMap` to the OTel propagation `Extractor` trait.
struct MetadataExtractor<'a>(&'a MetadataMap);

impl Extractor for MetadataExtractor<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|v| v.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.0
            .keys()
            .map(|k| match k {
                KeyRef::Ascii(k) => k.as_str(),
                KeyRef::Binary(k) => k.as_str(),
            })
            .collect()
    }
}

/// Build a SERVER span for an ingestion RPC and parent it on any inbound trace
/// context. `device.id` starts empty and should be filled in by the handler
/// once the peer is identified, via
/// `tracing::Span::current().record("device.id", id.to_string())`.
pub fn rpc_span(method: &'static str, metadata: &MetadataMap) -> Span {
    let span = tracing::info_span!(
        "grpc_request",
        otel.name = method,
        otel.kind = "server",
        rpc.system = "grpc",
        rpc.service = "helm.v1.AgentService",
        rpc.method = method,
        device.id = tracing::field::Empty,
    );

    let parent_cx = opentelemetry::global::get_text_map_propagator(|propagator| {
        propagator.extract(&MetadataExtractor(metadata))
    });
    // Errs only when no OpenTelemetry layer is registered (export disabled),
    // which is an expected no-op.
    let _ = span.set_parent(parent_cx);

    span
}
