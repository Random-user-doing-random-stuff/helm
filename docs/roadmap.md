# Helm — Roadmap

> Bulleted punchlist of what's left, grouped by area, with phase tags and
> effort estimates. This is the working list; reorganise here before
> diverging in code.
>
> **Planning the work?** The project-management layer sits on top of this list:
> [`project-plan.md`](project-plan.md) (vision + 1.0 scope) and
> [`production-readiness.md`](production-readiness.md) (the go-live gate). This
> file stays the source of truth for tasks; those docs link back to it.

## Milestones

| Tag      | Definition of done                                                                                                                       |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| **EA**   | 3 friends each enrol a real Pi, see metrics live, dispatch commands, create alert rules via UI. No SQL hand-edits. (~2–3 weeks focused.) |
| **1.0**  | Deployable for a small org (≤ 500 devices). On-call runbook, DR drilled, threat model reviewed externally. (~6–10 weeks past EA.)        |
| **1.5**  | 10k devices / tenant, HA database, anomaly detection.                                                                                    |
| **2.0+** | Ecosystem (mobile, marketplace, white-label). Reconsider when real users ask.                                                            |

Effort: **S** = 1–2 days · **M** = 3–7 days · **L** = 2–3 weeks · **XL** = a month+

## Where we are

See [`docs/handoff.md`](handoff.md). Short version:

- ✅ End-to-end working: login, fleet, device detail with live charts + commands, alert-rule CRUD, TOTP enrollment, bulk dispatch, themes, `/docs`, `/dev/gallery`.
- ✅ mTLS gRPC transport wired (server requires CA-signed client certs); insecure header mode for dev/CI.
- ✅ Test pyramid: ~94 Rust unit + 19 integration (pg16/pg17, incl. enrollment + mTLS handshake + cert-rotation e2e + ingestion rate limit + graceful-shutdown drain + /metrics gather + agent-binary store + binary download) + ~187 vitest (31 files) + 4 Playwright e2e specs + proptest + mutation testing.
- ⚠️ Working but lightly real-world tested: a real agent has connected from a Pi in **insecure mode over Tailscale** (which surfaced + fixed the hostname-detection and decommission-tombstone bugs); the **mTLS path on real hardware** and the privileged executor commands (reboot/shutdown/restart_service) still need a live Pi pass.
- 🟦 `update_agent` (ADR-0005) — **built end to end** (store + signed manifest + `helmctl agent-release`, `FetchAgentBinary` download RPC, agent apply+verify+swap+rollback-guard, server-side dispatch payload, and the dashboard "Update agent" picker). Remaining: a live swap+rollback validation on a real Pi (the swap/guard are Linux/systemd) and an optional bulk fleet rollout UI.
- 🟦 OpenTelemetry tracing — **server-side done** (HTTP + gRPC spans, OTLP/HTTP exporter, off by default; ADR-0007). Remaining: agent-side `traceparent` injection for true end-to-end traces.
- 🟥 Stubbed / partial: agent network counters (`crates/helm-agent/src/collector/network.rs`).

---

## Frontend / pages

- [x] **EA · M** — `/settings/alerts`: rule CRUD (list, form, edit, enable/disable)
- [x] **EA · M** — `/settings/security`: TOTP enrollment (QR + verify the first code)
- [x] **1.0 · M** — `/settings/scripts`: CRUD for pre-approved scripts (for `run_script`)
- [x] **1.0 · M** — `/settings/users`: invite, change role, deactivate
- [x] **1.0 · S** — `/settings/tenants`: read-only view of the current tenant (device usage, plan)
      — a real switcher needs `user_tenants` (see Server below)
- [x] **EA · S** — `+error.svelte`: 404 / 500 pages with `<EmptyState>`
- [x] **EA · S** — Login redirect: return to the original URL instead of `/`
- [x] **EA · S** — Loading skeletons in lists (replace `<Spinner>` in fleet/device)
- [x] **EA · S** — Command timeline on device-detail: filter by status, expand stdout/stderr
- [x] **EA · S** — Bulk command dispatch: multi-select fleet + floating action bar
- [x] **EA · S** — Device liveness honesty: live status overlay + live last-seen on device-detail (pairs with the server offline sweep). Fleet mission-strip already overlays `live.statuses`.
- [x] **1.0 · S** — **Prompt disconnect detection**: the server now sends a WS keepalive `ping` every 10s, and the client runs a staleness watchdog — if no event/ping arrives for 25s (~2.5 missed pings) it flips `CONN` to DOWN and force-reconnects. A silently-killed server is now detected in seconds instead of waiting on a TCP timeout. _Reported by user._
- [x] **1.0 · S** — **Density toggle was a no-op**: `--row-padding-*` were consumed only by `DataTable`, but the fleet + command tables are custom ARIA grids that hardcoded `var(--s-4)` vertical padding. Wired their vertical row padding to `--row-padding-y` so compact↔regular now changes row rhythm (horizontal gutter kept at `--s-6` to preserve the regular look). _Reported by user._
- [ ] **1.5 · S** — Device-detail: surface cert fingerprint + `cert_expires_at` + rotation status (now that mTLS is enforced)
- [ ] **1.5 · M** — `/map`: geographic view (lat/lng already exist in `helm.devices`)

## Design system — components

All shipped 2026-05-22 — available in `/dev/gallery` to preview.

- [x] **EA · S** — `Combobox`: search-and-select (tags, devices)
- [x] **EA · S** — `MultiSelect`: chips with multi-select
- [x] **1.0 · M** — `DataTable`: sortable headers + pagination (virtualization deferred: server-side pagination is the better answer for >1k rows)
- [x] **1.0 · S** — `TimeRange`: presets (5m → 30d) + custom from/to
- [x] **EA · S** — `Stepper`: for TOTP enrollment + install wizard
- [x] **1.0 · S** — `ProgressBar`: for `update_agent` rollouts (determinate + indeterminate)
- [x] **1.0 · S** — `Avatar`: initials + deterministic tone
- [x] **EA · S** — `Banner`: page-level inline alert (≠ Toast)
- [x] **1.0 · S** — `FileUpload`: drag-drop + click-to-select
- [x] **EA · S** — `Form` + `FormField`: scaffold with multi-field validation

> Cartography redesign (2026-05): tokens, chrome (rail / mission strip / topbar
> / status bar), and `Segmented` / `SearchInput` / `Vital` / `SevTile` /
> `StatCell` / `BigMetric` / `InfoGrid` / `List` / `ListItem` / `PageHeader` /
> `CommandPalette` / `HelmGlyph` / `MetricBar` / `CornerMarks` / `Divider`
> extracted along the way.

## Server (`helm-server`)

- [x] **EA · M** — REST CRUD for `alert_rules` (POST/PUT/DELETE/list)
- [x] **1.0 · M** — REST CRUD for `scripts`, `users` (incl. `GET /users/me`), `tenants` (tenants read-only for now)
- [x] **EA · S** — Bulk command dispatch endpoint (`POST /commands/bulk`, per-device tx)
- [x] **1.0 · M** — mTLS gRPC transport: `ingestion::serve` negotiates TLS + requires a CA-signed client cert (`ServerTlsConfig` + client-CA root); `helmctl bootstrap` issues the server leaf; agent already presents its enrolled cert. Verified by an in-process handshake test (accepts enrolled cert, rejects no-cert). Fixed the rustls-provider startup panic this surfaced.
- [x] **EA · S** — Reconnecting/re-enrolling device clears its `decommissioned_at` tombstone in both registration paths (`upsert_by_hostname` + `insert_enrolled`). Found on a real Pi (decommissioned device stayed online-but-invisible forever). Regression test added.
- [ ] **1.0 · S** — Server-cert SAN config + regeneration via `helmctl` — `bootstrap` currently hardcodes `localhost` / `127.0.0.1`, so real deploys must re-issue the leaf with their host (see the deploy-runbook caveat). Also decide the renewal story for the ~825-day server leaf.
- [ ] **1.0 · M** — `helm.user_tenants` join table + JWT re-issue for tenant switching
- [x] **1.0 · M** — gRPC `RotateCert` RPC + handler — re-signs a CSR for an mTLS-authenticated device, rebinds the cert fingerprint atomically, audits `cert_rotated` (migration 0015 adds the action). Handler test + e2e mTLS rebind test (rotated cert identifies the device; the pre-rotation one stops).
- [ ] **1.0 · L** — `update_agent` backend (ADR-0005, sliced):
      - [x] **slice 1** — binary store: migration 0016 `helm.agent_binaries`, `helm_core::canonical_manifest_bytes`, `storage::agent_binaries`, `helmctl agent-release push/list` (signs the manifest with the command-signing key, stores bytes content-addressed on disk).
      - [x] **slice 2** — `FetchAgentBinary` server-streaming RPC + handler: authenticated devices download a published binary over the mTLS channel in 64 KiB chunks; the server re-verifies size + sha256 against the row before serving (catches on-disk corruption). Config `agent_binaries_dir`. Integration test reassembles a multi-chunk binary byte-for-byte + asserts NotFound.
      - [x] **slice 3** — agent apply + health-confirmed rollback (see the Agent section).
      - [x] **slice 4a** — dispatch: `update_agent` command issue (single + bulk) fills the payload from the matching `agent_binaries` row server-side, so the device gets the authentic sha256/size/signature (never client-supplied); the command signature then covers it. `GET /agent-releases` lists published builds for the dashboard picker. Payload-contract pinned by a unit test.
      - [x] **slice 4b** — dashboard: device-detail "Update agent" panel — version picker populated from `GET /agent-releases`, dispatches `update_agent {version, arch}` through the existing confirm flow (gated as destructive since the agent restarts). (Bulk fleet rollout is a nice-to-have follow-up.)
- [x] **1.0 · M** — `/metrics` Prometheus export — unauthenticated text-exposition endpoint (`crate::metrics`): `helm_build_info`, `helm_devices_online` / `helm_devices_total` / `helm_alerts_firing` (DB-derived gauges, queried at scrape time so they can't drift), and `helm_metrics_ingested_total` (process counter incremented on each persisted batch). Hand-rendered (no framework/global recorder); pure renderer is unit-tested, `gather()` has a DB integration test.
- [x] **1.0 · S** — `/metrics` latency histograms — `helm_http_request_duration_seconds` (axum middleware) and `helm_ingest_batch_duration_seconds` (metric batch inserts), default Prometheus buckets. Hand-rolled lock-free `Histogram` (per-bucket atomics + ns sum), unit-tested for cumulative buckets/sum/count. Verified live against `GET /metrics`.
- [x] **1.0 · M** — OpenTelemetry tracing in HTTP + gRPC handlers — OTLP/HTTP-protobuf exporter (reqwest, no TLS backend → no second tonic/rustls provider; `cargo tree -d` clean), **off by default** behind `HELM_SERVER__OTLP_ENDPOINT` (typed `config.otlp_endpoint`, unit-tested `None`-is-a-no-op contract). All OTel churn isolated behind `helm_core::telemetry::init_with_otlp` (agent + CLI stay log-only). HTTP spans named by route template + inbound `traceparent` join (`api::mw::trace`); per-RPC gRPC server spans + batch-persist spans, not whole-stream-lifetime (`ingestion::trace`); `auth.login`/`commands.bulk` instrumented with no-secret fields. Parent-respecting ratio sampler (`HELM_SERVER__OTLP_SAMPLE_RATIO`, default 1.0). Guard flushed after the drain join. See ADR-0007.
- [ ] **1.0 · S** — `/ca/crl.pem` endpoint for defense-in-depth
- [x] **1.0 · S** — Per-device rate limiting on gRPC ingestion — a token-bucket limiter (`ingestion::ratelimit`) keyed by device id (Stream/RotateCert) or claimed hostname (Enroll), rejecting with `RESOURCE_EXHAUSTED`. Hand-rolled rather than `tower-governor` because the key is the *resolved device*, not the peer IP, and identity is only known inside the handler. Config: `grpc_rate_limit_burst` / `grpc_rate_limit_per_sec` (burst 0 disables). Unit-tested (deterministic clock) + gRPC-level integration test.
- [x] **1.0 · S** — Graceful shutdown on SIGTERM/SIGINT (drain streams) — a `CancellationToken` in `AppState`; HTTP (`with_graceful_shutdown`), gRPC (`serve_with_shutdown`), the alert engine, live device streams, and WS sockets all observe it. Active streams flush their pending metric batch and close cleanly; `main` joins all tasks within `shutdown_grace_seconds` (default 25). Integration test drives an active stream across shutdown.
- [ ] **1.0 · M** — Multi-tenant: `SET LOCAL helm.current_tenant_id` GUC per request (RLS is already there)

## Agent (`helm-agent`)

- [x] **EA · M** — Enrollment e2e test — server-side path (token claim → CSR sign → device persist → token binding → replay/expiry rejection) in `helm-server/tests/integration.rs`, real Postgres + CA. Only remaining: validate against a real agent on a Pi.
- [x] **1.0 · M** — `RotateCert` background task — reads the cert's real `notAfter` (x509-parser) and rotates ~7 days before expiry; fresh keypair, atomic cert/key swap, picked up on next reconnect. Skipped in insecure mode.
- [x] **1.0 · L** — `update_agent` flow: download (`FetchAgentBinary`) → verify size+sha256+manifest signature → atomic in-place swap (backup to `.prev`) → restart, with a **health-confirmed rollback** — a detached guard (the old binary, `helm-agent rollback-guard`) restores `.prev` if the new binary doesn't confirm a healthy connection within the deadline. Arch self-check via build.rs (`HELM_AGENT_TARGET`), idempotent on version. Pure parts unit-tested; swap/guard are Linux-only. _Remaining: validate the live swap+rollback on a real Pi._
- [x] **1.0 · M** — real `run_script`: the command carries a SHA-256; the agent runs the matching file in `scripts_dir` (default `/etc/fleet/scripts`) under an allow-listed interpreter, args as argv (no shell). Code is never shipped over the wire. Pure `plan_run_script` unit-tested (hash/interpreter validation, hash→file resolution, no-match rejection).
- [ ] **1.0 · S** — Real network counters (`crates/helm-agent/src/collector/network.rs` is currently a stub)
- [ ] **1.0 · S** — Periodic heartbeat echoing `cert_expires_at` (sanity)
- [ ] **1.5 · M** — Configurable sample interval (server push, not hardcoded)
- [x] **EA · S** — Hostname detection via `sysinfo` (not `$HOSTNAME`, which is empty under systemd); explicit `agent.toml` value still wins. Found on a real Pi (registered as "unknown-host").
- [ ] **EA · S** — Validate the privileged executor on a real Pi (reboot/shutdown/restart_service) + enroll over real mTLS rather than insecure mode

## Database — new migrations

- [x] **1.0 · S** — `helm.agent_binaries` (migration 0016): version/arch/sha256/size + Ed25519 manifest signature; bytes stored on disk content-addressed by hash.
- [ ] **1.5 · M** — `helm.device_groups` + join table (device groups)
- [ ] **1.5 · M** — `helm.webhooks` for a plugin system
- [ ] **1.5 · S** — Index review after there's real traffic

## Protocol (`.proto`)

- [x] **1.0 · S** — new `RotateCert` RPC in `agent.proto`
- [x] **1.0 · S** — `update_agent` payload — rides the opaque `payload_json` (no `.proto` change): `{ version, arch, sha256, size, signature }` (hex Ed25519 over the canonical manifest). Plus the additive `FetchAgentBinary` RPC for the download.
- [x] **1.0 · S** — `script_hash` in the `run_script` payload — rides the opaque `payload_json` (JSON: `script_hash` + optional `interpreter`/`args`), so no `.proto` change was needed.
- [ ] **1.0 · S** — `Heartbeat` enriched with `cert_expires_at`

## CI / DevOps

- [ ] **1.0 · S** — Weekly non-blocking mutation testing (already runs locally)
- [ ] **1.0 · M** — Visual regression with Playwright screenshots
- [ ] **1.0 · M** — Multi-arch server image (amd64 + arm64)
- [ ] **1.0 · M** — Release workflow: cosign on the agent binaries
- [x] **EA · S** — Git hooks via `core.hooksPath=.githooks` (auto-installed by bootstrap): pre-commit = fmt-check + gitleaks + staged prettier; pre-push = clippy -D warnings + nextest/cargo test + dashboard lint+vitest
- [ ] **1.0 · S** — SBOM in the release pipeline
- [ ] **1.0 · S** — `cargo audit` + `pnpm audit` monthly (scheduled workflow)
- [ ] **EA · S** — Branch protection on GitHub (Settings → Branches → require PR + 1 review + CI green)

## Docs / Runbooks

- [x] **EA · S** — `docs/runbooks/deploy.md`: compose + bare-host/systemd, bootstrap, enrol a Pi, Tailscale, mTLS-as-production note + server-cert SAN caveat, troubleshooting table
- [x] **EA · S** — `docs/runbooks/first-pi-test.md`: hold-your-hand onboarding (laptop server + one Pi over Tailscale, insecure mode); covers the `server_url`-not-localhost, Windows Firewall, and absolute-buffer-path gotchas
- [ ] **1.0 · S** — `docs/runbooks/backup.md`: pgBackRest + monthly drill (`db-restore.md` exists as a starting point)
- [ ] **1.0 · S** — `docs/runbooks/incident.md`: on-call template
- [x] **1.0 · S** — ADR-0005: `update_agent` design — server-hosted delivery, Ed25519-signed manifest (reusing the command-signing key as the single trust root), health-confirmed auto-rollback via a detached guard. Implementation sliced into store → download RPC → agent apply → dashboard.
- [ ] **1.0 · S** — ADR-0006: final multi-tenant decision (do we keep RLS?)
- [x] **1.0 · S** — ADR-0007: observability stack — OTel tracing alongside (not replacing) Prometheus `/metrics`; OTLP/HTTP-protobuf transport chosen to avoid a second tonic/rustls provider; off-by-default contract; route-template/batch-scoped span policy; parent-respecting head sampler.
- [ ] **1.0 · S** — `docs/performance.md`: load-test numbers

## Security

- [ ] **1.0 · S** — External threat-model review (1 person outside the project)
- [ ] **1.0 · S** — CRL endpoint (also under Server above)
- [ ] **1.0 · M** — Agent binaries signed with cosign
- [x] **EA · S** — Gitleaks: pre-commit hook (native, warn-skip if absent) + authoritative `gitleaks-action` CI job on every push/PR
- [ ] **2.0 · S** — Bug-bounty policy (post-1.0)

---

## Next up (post-EA, ordered by ROI)

EA is functionally close — what's left there is hardware-bound (validate the
executor on a real Pi) and a GitHub setting (branch protection). The
substantive backlog, in the order it pays off:

1. **`helm.user_tenants`** + JWT re-issue — unblocks the tenant switcher UI.
2. **Agent-side `traceparent` injection** — the server already extracts inbound
   trace context on HTTP + gRPC; injecting it from the agent (and the dashboard)
   closes the loop to true end-to-end traces from dashboard → server →
   command → execution on the Pi. (Follow-up to the tracing work below.)

(Done this cycle: **OpenTelemetry tracing** in the HTTP + gRPC handlers — the
last observability piece — OTLP/HTTP exporter, off by default, route-template
spans, inbound `traceparent` join, batch-scoped stream spans, parent-respecting
sampler; ADR-0007 (see `docs/adr/0007-observability-stack.md`). Before it, the
full **Prometheus `/metrics`** export — counters + DB gauges + latency
histograms — and **prod hardening** (graceful SIGTERM/SIGINT shutdown that
drains streams + per-device gRPC ingestion rate limiting). Earlier: mTLS
transport, then **`RotateCert`** — proto + server handler + agent auto-rotation
— which mTLS made load-bearing, since an un-rotated cert now means a locked-out
device.)

## Original plan (weeks 1–8 to EA)

Kept for reference. Weeks 1–4 shipped; week 5 onward is the live work.

| Week | Focus                                                                                | Status                               |
| ---- | ------------------------------------------------------------------------------------ | ------------------------------------ |
| 1    | Alert rules CRUD UI (frontend + backend) + `Form` component                          | ✅                                   |
| 2    | TOTP enrollment UI + login redirect + 404 page                                       | ✅                                   |
| 3    | Enrollment e2e test (blocks EA — load-bearing)                                       | ✅                                   |
| 4    | Deploy guide + bulk commands; test with a friend on a real Pi                        | ✅ guide + commands; 🔵 real-Pi test in progress (insecure mode works; mTLS pending) |
| 5    | EA week: 2 friends onboarded, watch what breaks                                      | 🔵 in progress — first Pi onboarded, bugs found + fixed |
| 6–7  | Cert rotation + Prometheus export — what you'll want the moment there's real traffic | ⏳                                   |
| 8    | Kick off the external threat-model review                                            | ⏳                                   |

## Open decisions (block work)

1. ~~**`update_agent` delivery:** GitHub Releases vs S3 vs self-served.~~ **Decided (ADR-0005): server-hosted** — the fleet's server isn't internet-facing, so binaries are stored on the server and streamed over the mTLS channel.
2. **Multi-tenant separation:** shared DB with RLS vs DB-per-tenant. _Recommendation: shared + RLS until 1.5._
3. **Hosted vs self-hosted only:** _Recommendation: self-hosted only until 1.0._
4. **Agent telemetry / phone-home:** _Recommendation: opt-in, off by default._
5. **Keep the AGPL license?** _Recommendation: yes. Add a CLA only if a paying customer appears._

## Cut / defer (opinion)

- Kubernetes Helm chart — until someone asks.
- Multi-cluster federation, mobile app, marketplace, i18n for a third language — all premature.
- Helm-side HSM — add when the device count justifies it.

## Watch closely

- **Audit chain:** elegant but fragile. The first mismatch in production, you'll want a documented re-keying procedure.
- **WebSocket fan-out under load:** with 50+ concurrent dashboards `tokio::broadcast` starts dropping — plan a migration to Redis pub/sub.
