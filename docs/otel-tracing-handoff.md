# Handoff: OpenTelemetry Tracing (HTTP + gRPC)

> **✅ DONE (2026-06-05).** Phases 1–6 implemented on `feat/otel-tracing` and
> green (`cargo fmt --check`, `cargo clippy --workspace --all-targets -D
> warnings`, `cargo test --workspace`; `cargo tree -d` shows a single
> tonic/rustls/reqwest). What shipped:
> - **Deps + config:** `opentelemetry 0.32` / `opentelemetry_sdk 0.32` /
>   `opentelemetry-otlp 0.32` (`default-features=false`, `trace,http-proto,reqwest-blocking-client`) / `tracing-opentelemetry 0.33`. Exporter is **OTLP/HTTP-protobuf**; transitive reqwest has **no TLS backend** (http:// only) → no second tonic/rustls provider. Config: `otlp_endpoint: Option<String>` + `otlp_sample_ratio: f64` (`config.rs`).
> - **`helm_core::telemetry::init_with_otlp(service, endpoint, ratio) -> OtelGuard`** adds the OTel layer to the existing registry; `None`/blank endpoint is a verified no-op (`provider_for` + unit test `otlp_disabled_without_endpoint`). `init`/`init_json` remain for agent/cli.
> - **HTTP** (`api/mw/trace.rs`): route-template span names + `http.*` attrs + inbound `traceparent` join; `auth.login` / `commands.bulk` / `dispatch_one` instrumented with no-secret fields.
> - **gRPC** (`ingestion/trace.rs`): per-RPC SERVER spans + metadata `traceparent`; `Stream` spanned at establishment only, with per-batch `ingest.flush_batch` spans in `stream.rs`.
> - **Shutdown:** `main.rs` reads `HELM_SERVER__OTLP_ENDPOINT`/`_SAMPLE_RATIO` from env (telemetry inits before `config::load`), flushes the guard after the drain join.
> - **Docs:** ADR-0007 (`docs/adr/0007-observability-stack.md`), deploy runbook tracing section, `deploy/compose/otel-tracing.yml` (Jaeger all-in-one), roadmap updated.
>
> **Not done (deferred, see roadmap "Next up"):** agent-side `traceparent`
> injection for true end-to-end traces. **Not yet committed** — changes are in
> the working tree on `feat/otel-tracing`.

**Status (original):** Plan approved by user, implementation NOT started. Paused for cost reasons in the prior session (it had grown to ~$83 doing unrelated PR/CI work first).
**Branch:** `feat/otel-tracing` (already created and checked out; based on the post-#45 merge state + a favicon commit).
**Roadmap item:** "Next up #1" (`docs/roadmap.md:159`) / Server `1.0 · M` (`docs/roadmap.md:89`). Closes pending **ADR-0007** (`docs/roadmap.md:140`).

---

## How to resume (read this first)

1. You are on branch `feat/otel-tracing`. Recent commits on it:
   - `d37950a chore(dashboard): cartography favicon redesign + bootstrap.ps1 whitespace`
   - `d3260e1 fix(deps): regenerate pnpm-lock.yaml…` (already merged to main via PR #45)
2. **Local build gotcha (already fixed once, may recur):** `utoipa-swagger-ui` v9's build script extracts the Swagger UI dist assets to `OUT_DIR`, and the **sandboxed** build fails to do so — you get `#[derive(RustEmbed)] folder '…/swagger-ui-5.17.14/dist/' does not exist` + `no function 'get' found for SwaggerUiDist`. Fix: run the build **with the sandbox disabled** (`dangerouslyDisableSandbox: true` on the Bash tool), and if state is corrupted, `cargo clean -p utoipa-swagger-ui` first. CI builds it fine — this is local-only. Baseline `cargo check -p helm-server` is currently GREEN (verified end of prior session).
3. **First real task: resolve OTel dependency versions** (the #1 risk). Don't guess — add the deps, run `cargo check -p helm-server` (sandbox disabled), and let the compiler/cargo tell you the compatible set. Iterate there. This is the whole reason the local build was fixed first.

---

## Patterns to mirror (file:line — already scouted, trust these)

| Concern | Location | Note |
|---|---|---|
| Telemetry init | `crates/helm-core/src/telemetry.rs` (whole file, ~37 lines) | `tracing_subscriber::registry().with(filter).with(fmt_layer).init()`. Add the OTel layer to **this same registry**. `init` (line 4) + `init_json` (line 22) both exist. |
| Server telemetry call site | `crates/helm-server/src/main.rs:12` | `telemetry::init("helm-server");` — called BEFORE `config::Config::load()` at line 14. See "ordering" below. |
| Shutdown drain | `crates/helm-server/src/main.rs:82-106` | `shutdown.cancelled().await` then `tokio::time::timeout(grace, join!(...))`. Flush/shutdown the tracer provider **after** line 105 (after join completes), within `shutdown_grace_seconds`. |
| Config opt-out pattern | `crates/helm-server/src/config.rs:5` struct, fields like `grpc_rate_limit_burst` (`:54`) | `#[serde(default = "fn")]` + doc comment; `0`/empty disables. Mirror for `otlp_endpoint: Option<String>` (None disables) + optional `otlp_sample_ratio: f64` (default 1.0). Env prefix is `HELM_SERVER__`. |
| HTTP layer stack | `crates/helm-server/src/api/mod.rs:49-57` | Existing `.layer(metrics::track_http)` then `.layer(TraceLayer::new_for_http())` (`:53`). Replace/augment the `TraceLayer` with `.make_span_with(...)` for route-template span names + extract inbound `traceparent`. There's already a `mw` module (`api/mw/auth.rs`). |
| gRPC server | `crates/helm-server/src/ingestion/mod.rs:23` (`Server::builder()`), `:57` (`add_service`), handlers are `#[tonic::async_trait]` (`:97`) | Extract `traceparent` from request metadata at handler entry (identity is already resolved in-handler; reuse that spot). Per-RPC span: `Stream`, `Enroll`, `RotateCert`, `FetchAgentBinary`. **Span the batch-persist work, not the whole long-lived stream** (cardinality/duration). |
| Structured logging | `crates/helm-core/src/telemetry.rs:18` | `tracing::info!(field = value, "msg")`. |
| TLS provider | already installs rustls `ring` provider explicitly (see CLAUDE.md 2026-05-31 note) | If `opentelemetry-otlp` uses the tonic/grpc exporter it pulls another TLS stack — **risk of the dual-provider panic the project already hit.** Prefer reusing `ring`; consider the HTTP/protobuf exporter to dodge a second tonic. |

No pre-existing OpenTelemetry code. `opentelemetry*` crates are NOT in the workspace yet — only `tracing` / `tracing-subscriber 0.3` / `tracing-appender` (`Cargo.toml:74-77`).

---

## Workspace dep facts (for version alignment)

From root `Cargo.toml` `[workspace.dependencies]`:
- `tonic = "0.14"` (features `tls-ring`, `transport`), `prost = "0.14"`, `prost-types = "0.14"`
- `tracing-subscriber = "0.3"` (features `env-filter`, `json`)
- `tokio = "1.40"` (full), `rustls = "0.23"`, `ring = "0.17"`
- `hyper = "1"`, `tower = "0.5"`, `tower-http = "0.6"` (features `cors`, `trace`, `compression-gzip`)

**Version decision to make:** pick a matched set of `opentelemetry` / `opentelemetry_sdk` (feature `rt-tokio`) / `opentelemetry-otlp` / `tracing-opentelemetry` that agrees with `tracing-subscriber 0.3`. Two exporter options:
- **OTLP/gRPC (tonic):** lower friction conceptually, but must align with `tonic 0.14` or it pulls a 2nd tonic — check `cargo tree -d`. Risk: dual rustls provider panic.
- **OTLP/HTTP-protobuf (reqwest):** avoids tonic entirely; pulls `reqwest` (new dep, but `hyper` is already in-tree). Likely the **lower-risk** choice — recommend trying this first.

---

## Implementation phases (7 tasks already in the task list)

1. **Deps + config** — add the 4 OTel crates to root `Cargo.toml` + `helm-core/Cargo.toml` (layer lives in shared telemetry) + `helm-server/Cargo.toml`. Add `otlp_endpoint: Option<String>` (+ sample ratio) to `config.rs`. **Validate with `cargo check` before moving on.**
2. **Tracer-aware telemetry init** — `helm_core::telemetry::init_with_otlp(service, endpoint: Option<&str>, ratio)` adds `tracing_opentelemetry::layer()` to the existing registry; `None` endpoint ⇒ behaves EXACTLY like today (off-by-default contract — add a check/test). Return a guard for flush/shutdown. Keep `init`/`init_json` as wrappers (agent + cli stay log-only).
3. **HTTP tracing** — `api/mod.rs`: OTel span maker on the HTTP layer (route-template names, `http.*` attrs, extract inbound `traceparent` so dashboard→server joins a trace). `#[tracing::instrument(skip(state))]` on hot handlers (login, command dispatch). Route templates only — no raw paths (cardinality).
4. **gRPC tracing** — `ingestion/mod.rs`: extract `traceparent` from metadata, per-RPC server spans w/ device id + rpc name attrs. Span the batch work, not the stream lifetime.
5. **Shutdown flush** — `main.rs`: after the drain join (`:105`), shut down the tracer guard so spans flush within `shutdown_grace_seconds`.
6. **ADR-0007 + docs** — write `docs/architecture/adr-0007-*.md` (collector choice, sampling, off-by-default rationale, relationship to existing Prometheus `/metrics`). Add a `docs/runbooks/deploy.md` snippet (`HELM_SERVER__OTLP_ENDPOINT=http://collector:4317`) + optional local Collector+Jaeger compose. Update `docs/roadmap.md` (`:89`,`:159`) + `docs/handoff.md`.
7. **(optional, deferred)** agent-side `traceparent` injection for true end-to-end traces.

### Ordering caveat (Phase 2/5)
`main.rs` calls `telemetry::init` at `:12` BEFORE `config::load()` at `:14`, and `config::load()` emits `tracing::warn!` (config.rs `:126/:136/:145`) that you want captured. So DON'T reorder. Instead read the OTLP endpoint directly from env for the init call: `std::env::var("HELM_SERVER__OTLP_ENDPOINT").ok()`. Keep the typed `config.rs` field too (docs/typed access); note the intentional duplication in a comment.

---

## Validation commands

```bash
# IMPORTANT: run cargo with the sandbox disabled (utoipa-swagger-ui asset extraction).
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo tree -d            # confirm no duplicate tonic / rustls provider
# off-by-default proof: no OTLP env set -> no exporter errors, behaves as today
cargo run -p helm-server
# on: HELM_SERVER__OTLP_ENDPOINT=http://localhost:4317 cargo run -p helm-server  (point at a Collector/Jaeger)
```

Local hooks: pre-commit/pre-push honor `HELM_SKIP_HOOKS=1`. The pre-push gate fails locally on the same `utoipa-swagger-ui` issue + a pre-existing dashboard lint warning — CI is authoritative. There is no branch protection on `main` (no required checks).

## Risks (from approved plan)
1. **HIGH** — OTel ↔ tracing-opentelemetry ↔ tracing-subscriber 0.3 version churn. Isolate all of it behind `init_with_otlp`. Resolve via local `cargo check` iteration.
2. **MED** — second tonic/rustls provider → dual-provider panic. Prefer HTTP exporter; check `cargo tree -d`.
3. **MED** — high-cardinality spans. Route templates only; span batch work not stream lifetime.
4. **MED** — off-by-default regression. Explicit check that `None` endpoint == today's behavior.
5. **LOW** — exporter back-pressure. Use the batch span processor (async, rt-tokio), never the simple exporter.

## Done in the session that created this handoff
- Reviewed + merged PR #45 (Rust security review fixes), incl. fixing a `main` lockfile drift.
- Recovered user's stashed favicon redesign (cartography compass mark) + committed it (`d37950a`).
- Fixed the local `utoipa-swagger-ui` build break (clean + sandbox-disabled rebuild).
- Created branch `feat/otel-tracing` + this plan + 7 phase tasks.
