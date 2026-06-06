use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Initialize tracing for a service. Honors RUST_LOG; defaults to `info`.
///
/// Log-only: equivalent to [`init_with_otlp`] with no OTLP endpoint. The
/// returned guard is a no-op, so callers that don't export traces (the agent
/// and CLI) can simply discard it.
pub fn init(service_name: &str) {
    let _ = init_with_otlp(service_name, None, 1.0);
}

/// Init JSON logs (for prod). Pipe to stdout. Log-only (no trace export).
pub fn init_json(service_name: &str) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .json()
        .with_current_span(true)
        .with_span_list(false);

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .init();

    tracing::info!(service = service_name, "telemetry initialized (json)");
}

/// Initialize tracing **and**, when `otlp_endpoint` is set, an OpenTelemetry
/// OTLP/HTTP span exporter wired into the *same* subscriber registry as the
/// fmt layer. Honors RUST_LOG; defaults to `info`.
///
/// Off-by-default contract: when `otlp_endpoint` is `None` (or blank) this
/// installs exactly the same fmt-only subscriber as [`init`] — no exporter, no
/// propagator, no background thread — and the returned guard is inert. This is
/// covered by the `provider_for` unit test below.
///
/// `sample_ratio` is a head-based ratio in `[0.0, 1.0]` applied via a
/// parent-respecting sampler, so an inbound sampled trace (propagated through
/// `traceparent`) is always continued regardless of the local ratio.
///
/// The exporter uses the HTTP/protobuf transport with a blocking reqwest client
/// and the batch span processor, which runs on its own dedicated OS thread — it
/// neither needs nor blocks the caller's async runtime. `endpoint` must be a
/// plain `http://` URL (the exporter is built without a TLS backend; see the
/// workspace `Cargo.toml`).
///
/// Returns an [`OtelGuard`] that must be kept alive for the lifetime of the
/// process and shut down on graceful exit (`guard.shutdown()`) so buffered
/// spans are flushed to the collector.
#[must_use = "the OtelGuard must be held and shut down on exit to flush spans"]
pub fn init_with_otlp(
    service_name: &str,
    otlp_endpoint: Option<&str>,
    sample_ratio: f64,
) -> OtelGuard {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false);

    let provider = provider_for(service_name, otlp_endpoint, sample_ratio);

    match &provider {
        Some(provider) => {
            use opentelemetry::trace::TracerProvider as _;

            // Server spans should continue a trace carried in inbound
            // `traceparent` headers, so install the W3C TraceContext propagator
            // globally for the extract/inject helpers used by the HTTP + gRPC
            // layers.
            opentelemetry::global::set_text_map_propagator(
                opentelemetry_sdk::propagation::TraceContextPropagator::new(),
            );

            let tracer = provider.tracer(service_name.to_string());
            let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);

            tracing_subscriber::registry()
                .with(filter)
                .with(fmt_layer)
                .with(otel_layer)
                .init();

            tracing::info!(
                service = service_name,
                otlp_endpoint = otlp_endpoint.unwrap_or_default(),
                sample_ratio,
                "telemetry initialized (otlp trace export enabled)"
            );
        }
        None => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt_layer)
                .init();

            tracing::info!(service = service_name, "telemetry initialized");
        }
    }

    OtelGuard { provider }
}

/// Build an OTLP/HTTP tracer provider, or `None` when tracing export is
/// disabled (no/blank endpoint) or the exporter fails to build (logged).
///
/// Kept free of any global/subscriber side effects so the off-by-default
/// contract is unit-testable without initializing the process-wide subscriber.
fn provider_for(
    service_name: &str,
    otlp_endpoint: Option<&str>,
    sample_ratio: f64,
) -> Option<opentelemetry_sdk::trace::SdkTracerProvider> {
    use opentelemetry_otlp::{Protocol, SpanExporter, WithExportConfig};
    use opentelemetry_sdk::trace::{RandomIdGenerator, Sampler, SdkTracerProvider};
    use opentelemetry_sdk::Resource;

    let endpoint = otlp_endpoint?.trim();
    if endpoint.is_empty() {
        return None;
    }

    let exporter = match SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint)
        .with_protocol(Protocol::HttpBinary)
        .build()
    {
        Ok(exporter) => exporter,
        Err(e) => {
            // Don't take the process down because the collector config is off;
            // degrade to log-only and surface the reason.
            tracing::error!(
                error = %e,
                otlp_endpoint = endpoint,
                "failed to build OTLP span exporter — trace export disabled"
            );
            return None;
        }
    };

    // Parent-based ratio sampler: honor an upstream sampling decision when one
    // is propagated, otherwise sample locally at `sample_ratio`.
    let sampler = Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
        sample_ratio.clamp(0.0, 1.0),
    )));

    let resource = Resource::builder()
        .with_service_name(service_name.to_string())
        .build();

    Some(
        SdkTracerProvider::builder()
            .with_batch_exporter(exporter)
            .with_sampler(sampler)
            .with_id_generator(RandomIdGenerator::default())
            .with_resource(resource)
            .build(),
    )
}

/// Owns the OpenTelemetry tracer provider and flushes/​shuts it down on exit.
///
/// When tracing export is disabled the guard is inert (`provider == None`) and
/// both [`OtelGuard::shutdown`] and `Drop` are no-ops.
#[must_use = "hold the guard for the process lifetime; dropping it flushes spans"]
pub struct OtelGuard {
    provider: Option<opentelemetry_sdk::trace::SdkTracerProvider>,
}

impl OtelGuard {
    /// Flush and shut down the tracer provider, blocking until buffered spans
    /// are exported (bounded by the SDK's internal timeout). Call this on
    /// graceful shutdown, within the server's drain grace window. A no-op when
    /// trace export is disabled.
    pub fn shutdown(mut self) {
        if let Some(provider) = self.provider.take() {
            if let Err(e) = provider.shutdown() {
                tracing::warn!(error = %e, "OTLP tracer provider shutdown failed");
            }
        }
    }
}

impl Drop for OtelGuard {
    fn drop(&mut self) {
        // Safety net if `shutdown()` was never called (e.g. early error path).
        if let Some(provider) = self.provider.take() {
            let _ = provider.shutdown();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::provider_for;

    /// Off-by-default contract: with no endpoint (or a blank one) no tracer
    /// provider — and therefore no exporter/propagator/background thread — is
    /// created, so the server behaves exactly as it did before OTel was added.
    #[test]
    fn otlp_disabled_without_endpoint() {
        assert!(provider_for("test", None, 1.0).is_none());
        assert!(provider_for("test", Some(""), 1.0).is_none());
        assert!(provider_for("test", Some("   "), 1.0).is_none());
    }
}
