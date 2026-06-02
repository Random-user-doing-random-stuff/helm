# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Initial scaffold**: Rust workspace (`helm-agent`, `helm-server`, `helm-cli`, `helm-core`, `helm-proto`, `helm-testkit`), SvelteKit 5 dashboard, PostgreSQL 16 + TimescaleDB schema.
- **gRPC contract** under `proto/helm/v1/`: `AgentService` with `Enroll`, `RotateCert`, and a bi-directional `Stream`.
- **One-shot setup**: `bootstrap.{ps1,sh}` wraps `helmctl bootstrap` (migrations, CA, JWT secret, command-signing key, server TLS leaf, dev tenant + admin seed). Idempotent.
- **`--insecure` gRPC mode** for dev/CI — identifies devices via metadata headers instead of mTLS; `helmctl fake-fleet` synthetic-metrics simulator uses it.
- **Command dispatch**: Ed25519-signed commands persisted via an outbox in one transaction + an audit row. Agent verifies signatures against a compile-time allow-list; implementations for reboot, shutdown, restart_service, clear_tmp, collect_diagnostics, and `run_script`.
- **`run_script`**: command carries a SHA-256 only; the agent runs the matching file in `scripts_dir` under an allow-listed interpreter (no shell, argv only), with enforced timeout (SIGKILL → exit 124). Server-side script CRUD with content-hash + soft delete.
- **Alert engine**: anti-flap sliding-window evaluation, dedup + auto-resolve, reloads rules every 30s. Alert-rule CRUD (REST + `/settings/alerts` UI).
- **mTLS gRPC transport**: server presents a CA-signed leaf and requires a CA-signed client cert; identity is the peer cert fingerprint. Insecure header mode remains for dev/CI.
- **`RotateCert`**: agent auto-rotates ~7 days before cert expiry; server re-signs the CSR, rebinds the fingerprint atomically, and writes a `cert_rotated` audit row (migration 0015).
- **Graceful shutdown**: SIGTERM/SIGINT drains the HTTP server, gRPC server, alert engine, and live device/WS streams (active streams flush their pending metric batch) within `shutdown_grace_seconds` (default 25).
- **Per-device ingestion rate limiting**: token-bucket limiter on the gRPC RPCs keyed by device id (Stream/RotateCert) or claimed hostname (Enroll); over-limit calls get `RESOURCE_EXHAUSTED`. Configurable via `grpc_rate_limit_burst` / `grpc_rate_limit_per_sec` (burst 0 disables).
- **Prometheus `/metrics`**: unauthenticated text-exposition endpoint — `helm_build_info`, DB-derived gauges (`helm_devices_online` / `helm_devices_total` / `helm_alerts_firing`), the `helm_metrics_ingested_total` counter, and latency histograms (`helm_http_request_duration_seconds`, `helm_ingest_batch_duration_seconds`). (OpenTelemetry tracing is still to come.)
- **TOTP** enrollment (REST + `/settings/security` UI), enforced at login when enabled.
- **Bulk command dispatch**: `POST /commands/bulk` (per-device transaction) + multi-select fleet UI.
- **CRUD** for scripts, users (incl. `GET /users/me`), and a read-only tenant view.
- **Dashboard**: live WebSocket store (metrics/statuses/alerts), Fleet overview, device detail with live charts + command timeline, alerts, audit, settings; "Industrial Cartography" design system (~34 primitives, `/dev/gallery`); WCAG 2.1 AA pass.
- **Self-hosted OpenAPI** + Swagger UI at `/docs` (utoipa code-first).
- **Tests**: ~94 Rust unit + 19 integration (pg16/pg17, incl. enrollment, mTLS handshake, cert-rotation e2e, ingestion rate limit, graceful-shutdown drain, /metrics gather, agent-binary store + download) + proptest + cargo-mutants; ~187 vitest across 31 files; 4 Playwright e2e specs.
- **Tooling**: git hooks (`core.hooksPath=.githooks` — fmt/gitleaks/prettier on commit, clippy/tests/lint on push), gitleaks CI job, ESLint flat config + Prettier.
- **Docs**: ADRs 0001–0004, threat model, compatibility matrix, deploy runbook, first-Pi-test guide, DB-restore runbook, handoff + roadmap.

- **Agent over-the-air updates** (in progress, ADR-0005): server-side binary store — migration 0016 `helm.agent_binaries`, `helm_core::canonical_manifest_bytes`, and `helmctl agent-release push/list` which signs the release manifest with the command-signing key and stores binaries content-addressed on disk; a `FetchAgentBinary` server-streaming gRPC RPC that serves a published binary (size + sha256 re-verified) to authenticated devices over the mTLS channel; the agent-side apply — verify size+sha256+manifest signature, atomic in-place swap with backup, restart, and a health-confirmed rollback guard (a detached old-binary process restores the previous binary if the new one doesn't reconnect in time); server-side dispatch that fills the `update_agent` command payload from the binary store (single + bulk); `GET /agent-releases`; and a dashboard device-detail "Update agent" version picker. The live swap+rollback on real hardware (Linux/systemd) is the remaining validation.

### Changed

- **Toolchain/deps**: Rust → 1.95; tonic 0.12 → 0.14 (tonic-prost-build); rcgen 0.13 → 0.14 (Issuer-based CSR signing); rand 0.8 → 0.10 (getrandom for crypto bytes); axum 0.7 → 0.8; jsonwebtoken 9 → 10; sha2 0.10 → 0.11; sysinfo 0.32 → 0.39; Vite 5 → 8; Vitest 2 → 4.
- **DB schema** grown to 16 forward-only migrations.

### Fixed

- **Device-detail UI polish:** the "Update agent" panel now balances the version picker and button heights and shows a readable label (`0.2.0 · ARM64` instead of the full target triple); the quick-action buttons are separated, evenly-sized cards instead of a cramped joined bar.
- **Device liveness was dishonest.** `last_seen_at` only advanced on heartbeats (which the agent never sends), there was no offline detection, and `StatusChanged` was never published — so a streaming device showed a stale "last seen" and a dead agent stayed "online" forever. Now `last_seen_at` updates on every metric flush, a background sweep marks quiet devices `offline` past `offline_threshold_seconds` and publishes the transition, revival is published on the next signal, and the device-detail page overlays the live metric timestamp + status so it reflects reality without a reload.

- Dev workflow unblocked: Postgres moved to host port **5433**, pre-auth RLS chicken-and-egg (migration 0013), config env vars silently swallowed, jsonwebtoken crypto-provider panic.
- rustls 0.23 dual-provider startup panic — install the `ring` provider explicitly before any TLS.
- Agent hostname via `sysinfo` instead of `$HOSTNAME` (empty under systemd).
- Reconnecting/re-enrolling device clears its `decommissioned_at` tombstone (was "online but invisible forever").

### Notes

This is the pre-1.0 development line. Public APIs may change between minor versions until 1.0.

[Unreleased]: https://github.com/Random-user-doing-random-stuff/helm/commits/main
