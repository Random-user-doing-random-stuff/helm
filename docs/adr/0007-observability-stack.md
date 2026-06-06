# ADR-0007: Observability stack — OpenTelemetry tracing alongside Prometheus

**Status:** Accepted
**Date:** 2026-06-05

## Context

Helm already exposes a Prometheus `/metrics` endpoint (counters, DB-derived
gauges, and latency histograms — see roadmap). Metrics answer "how much / how
fast / how many" but not "what happened to *this one* request as it crossed the
dashboard → server → database (or agent → server) boundary." For a fleet tool
the high-value questions are causal and cross-process: why did this bulk command
dispatch take 4s, where did this login spend its time, which RPC stalled a
device's stream. That is distributed tracing.

This ADR settles the last observability decision (roadmap "ADR-0007:
observability stack") and the design of the tracing implementation: which
exporter/transport, where spans are created, the sampling and cardinality
policy, and — most importantly — that the whole thing is **off by default**.

Constraints that shaped the decision:

- **No new system dependencies.** The project deliberately vendors `protoc` and
  avoids native-tls/openssl so the build stays "cargo and nothing else." A
  tracing exporter must not reintroduce a C toolchain or a system TLS stack.
- **One TLS/crypto provider.** The server already pins the rustls `ring`
  provider explicitly to dodge the dual-provider panic (CLAUDE.md 2026-05-31). A
  second tonic or a second rustls crypto provider pulled in by an exporter would
  resurrect that class of bug.
- **Zero cost when unused.** The common deployment (a hobbyist/small-fleet
  operator) runs without a collector. Tracing must add no exporter, no
  background thread, and no behavior change unless explicitly switched on.

## Decision

### Tracing, not a second metrics path

OpenTelemetry is used for **traces only**. Metrics stay on the existing
hand-rolled Prometheus `/metrics` exposition — it is already wired, tested, and
scraped, and there is no reason to migrate it onto the OTel metrics SDK. The two
are complementary: Prometheus for fleet-wide aggregates and alerting, traces for
per-request causality. The OTel `metrics`/`logs` features are left disabled on
every OTel crate (`opentelemetry-otlp` is pulled `default-features = false,
features = ["trace", "http-proto", "reqwest-blocking-client"]`).

### Transport: OTLP over HTTP/protobuf — **not** OTLP/gRPC

The exporter speaks OTLP/HTTP-protobuf via a blocking `reqwest` client, **not**
OTLP/gRPC. Rationale:

- OTLP/gRPC would pull `opentelemetry-otlp`'s own `tonic` (a different minor than
  the server's `tonic 0.14`), duplicating the gRPC + rustls stack and risking the
  dual-provider panic.
- The transitively-pulled `reqwest` resolves with **no TLS backend at all** (only
  the `blocking` feature — verified with `cargo tree`), so it drags in neither
  native-tls/openssl (a system dep) nor a second rustls crypto provider
  (aws-lc-rs). `cargo tree -d` confirms a single `tonic`, a single `rustls`, and
  a single `reqwest`.

Consequence: **the OTLP endpoint must be a plain `http://` URL.** Collectors are
reached over a trusted/local network (a sidecar, or a private Tailscale address)
in the same deployments where the server already runs un-TLS'd gRPC internally.
TLS to the collector is intentionally out of scope; adding it later means
choosing a crypto provider deliberately, not by accident.

### Off by default

Controlled by one setting: `HELM_SERVER__OTLP_ENDPOINT` (typed as
`config.otlp_endpoint: Option<String>`). When it is unset/blank:

- no exporter is built, no batch-processor thread is spawned, no global
  propagator is installed, and the `tracing` subscriber is exactly the
  fmt-only registry it was before OTel existed;
- the per-request span makers still run, but `set_parent` and the `otel.*`
  fields are inert no-ops (there is no OTel layer to consume them).

This is a hard contract, unit-tested in `helm-core::telemetry`
(`otlp_disabled_without_endpoint`): `provider_for(None | "" | "  ")` returns
`None`. All the OTel version churn is isolated behind
`helm_core::telemetry::init_with_otlp`, so the agent and CLI (which call the
log-only `init`) never link a tracer.

### Where spans come from

- **One subscriber registry.** `init_with_otlp` adds `tracing_opentelemetry`'s
  layer to the *same* `tracing_subscriber` registry as the fmt layer, so a
  single `#[tracing::instrument]`/`info_span!` feeds both logs and traces.
- **HTTP** (`api::mw::trace`): a `TraceLayer` span maker names spans by the
  **matched route template** (`GET /api/v1/devices/{id}`), never the raw path,
  and records `http.request.method` / `http.route` / `http.response.status_code`.
  Inbound `traceparent` is extracted so a dashboard→server call joins one trace.
  Hot handlers (`auth.login`, `commands.bulk`/`dispatch_one`) add
  `#[tracing::instrument(skip_all, …)]` with non-sensitive fields only — login
  records the email identity but never the password/TOTP.
- **gRPC** (`ingestion::trace`): each RPC (`Enroll`, `RotateCert`, `Stream`,
  `FetchAgentBinary`) gets one SERVER span with `rpc.*` attributes and the
  device id, parented on the inbound `traceparent` from request metadata. The
  long-lived `Stream` RPC is **not** spanned for its whole lifetime; instead each
  metric **batch-persist** (`ingest.flush_batch`) is its own bounded span. This
  keeps span duration tied to a unit of work and avoids hour-long spans.

### Sampling & cardinality

- **Head-based, parent-respecting** sampler:
  `ParentBased(TraceIdRatioBased(ratio))` where `ratio =
  HELM_SERVER__OTLP_SAMPLE_RATIO` (default `1.0`). A trace sampled upstream
  (propagated via `traceparent`) is always continued regardless of the local
  ratio, so distributed traces aren't truncated at the boundary.
- **Route templates only** as span names — ids go in attributes, never span
  names — so span-name cardinality is bounded by the route table.

### Lifecycle

The batch span processor runs on its own dedicated OS thread (the SDK default in
0.32), so it neither needs nor blocks the tokio runtime. `init_with_otlp` returns
an `OtelGuard`; `main` calls `guard.shutdown()` **after** the task-drain join, so
buffered spans flush within the existing `shutdown_grace_seconds` window. `Drop`
is a safety net for early-exit paths.

## Consequences

- Operators who set `HELM_SERVER__OTLP_ENDPOINT=http://collector:4318` get
  end-to-end traces in any OTLP-compatible backend (Jaeger, Tempo, the OTel
  Collector → anything) with no code changes. Everyone else pays nothing.
- The exporter is HTTP-only and TLS-less by construction — fine for a
  sidecar/private-network collector, a deliberate limitation otherwise.
- Metrics and traces remain two separate subsystems; there is no single pane of
  glass inside Helm, by design — correlation happens in the operator's backend.
- A future **agent-side** `traceparent` injection (so a command issued in the
  dashboard traces all the way to execution on the Pi) is a natural follow-up;
  the server already extracts inbound context, so the agent only needs to inject.

## Alternatives considered

- **OTLP/gRPC exporter.** Rejected: a second `tonic` + rustls provider, the exact
  dual-provider footgun the project already hit. HTTP/protobuf sidesteps it.
- **`reqwest` with `rustls-tls` for an https collector.** Rejected for now: pulls
  a second rustls crypto provider (aws-lc-rs) and a C/NASM build step on some
  platforms. Not worth it when collectors live on a trusted network.
- **OTel metrics SDK replacing `/metrics`.** Rejected: the Prometheus endpoint is
  done, tested, and scraped; re-platforming it buys nothing and risks regressions.
- **`tokio`-runtime batch processor (`rt-tokio`).** Unnecessary in SDK 0.32 — the
  default dedicated-thread processor avoids coupling `helm-core` to tokio.
- **On by default with a no-op exporter.** Rejected: even a no-op exporter spawns
  a thread and installs a global propagator. An explicit `None` check keeps the
  default path byte-for-byte unchanged.
