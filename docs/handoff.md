# Handoff — read this first

You are continuing work on **Helm**, a fleet management platform for edge
devices (Raspberry Pi-class). This document is a synthesis of the whole project
so far — it exists so you **don't have to read the git log commit by commit** to
get oriented. It is kept current; if you finish work that changes the picture
below, update this file in the same PR.

If you read **one** other doc, read [`docs/architecture/overview.md`](architecture/overview.md).
If you read **two**, also read [`docs/testing.md`](testing.md).
For what's left to build, see [`docs/roadmap.md`](roadmap.md) (the live punchlist).
For the **project-management layer** (vision, 1.0 scope, go-live gate, timeline),
see [`docs/project-plan.md`](project-plan.md).

> **Last synced:** 2026-06-01, after prod hardening (graceful shutdown +
> ingestion rate limiting) and the Prometheus `/metrics` export. If `git log`
> shows many
> commits since then, trust the code over this doc and re-sync this file.

---

## What Helm is (the 60-second version)

A control plane for managing a fleet of Linux edge devices. Each device runs a
small Rust **agent** that streams metrics and executes signed commands; a central
Rust **server** ingests telemetry, issues commands, evaluates alert rules, and
serves a REST/WebSocket API; a **SvelteKit dashboard** is the operator UI.

- **Agent ↔ server:** bi-directional gRPC stream. **mTLS in prod** (device
  identified by client-cert fingerprint), **insecure header mode in dev/CI**
  (device identified by `x-helm-tenant` / `x-helm-hostname` metadata — this is
  what `fake-fleet` uses).
- **Enrollment:** operator issues a one-time token (`helmctl enroll`); the agent
  sends a CSR; the server's internal CA signs it; the agent then connects over
  mTLS with that cert.
- **Commands** are Ed25519-signed by the server and verified by the agent against
  a **compile-time allow-list** of command kinds. Custom scripts (`run_script`)
  ship only a **SHA-256 hash** over the wire — the agent runs the matching file
  already present in its `scripts_dir`. Code is never sent over the wire.
- **Storage:** PostgreSQL 16 + TimescaleDB. Relational tables in `helm.*`,
  metrics hypertable + continuous aggregates in `helm_metrics.*`, outbox/locks in
  `helm_internal.*`. The **audit log is append-only** (SHA-256 hash chain per
  tenant, enforced by DB triggers).

---

## Who you are working with

- **Language: English.** The user communicates in English. Code, comments, and
  commit messages are English too.
- **Solo dev, planning to collaborate with friends.** This is why the GitHub
  setup (CONTRIBUTING, CODEOWNERS, PR/issue templates, dependabot, branch
  protection guidance) was done early.
- **Engineering-savvy.** Asks good follow-ups, pushes back when you cut corners.
  When you're confident, say so; when you're wrong, own it.
- **Windows host.** PowerShell is the default shell. Path separators are
  backslashes in `Read`/`Edit` calls. Bash via Git Bash works too.
- **They have `act` installed** for running GitHub Actions locally. When CI
  fails, `act -j <job>` is the canonical reproducer — use it before declaring a
  CI fix done.
- **Postgres on host port 5433** (not 5432). The bundled docker-compose binds
  `5433:5432` to avoid clashing with a native install.
- **Has `cargo-mutants` installed.** Slow but useful — see `docs/testing.md`.
- **Has at least one real Raspberry Pi** they test against over Tailscale. The
  most recent batch of fixes all came out of live Pi testing (see below).

## Communication style they expect

- **Direct, opinionated.** Don't hedge ("it depends"). Give a real
  recommendation, name the trade-off, let them push back.
- **Honest about uncertainty.** If something might not work, say so instead of
  claiming success.
- **Verify before declaring done.** "Tests pass" ≠ "feature works." Run the
  thing. Use `act` for CI, `docker ps` for Postgres, `cargo test` for tests, and
  a real device when the change touches the agent on hardware.
- **Tests pyramid, not 100% coverage.** "Would I be scared to delete this?" is
  the heuristic. See `docs/testing.md`.

## Commit conventions

Conventional Commits. Subject ≤ 70 chars. Body explains the **why**, not just
the **what** (the diff already shows the what). Recent commits are
`Co-Authored-By: Claude Opus 4.8`.

```text
feat(server): add bulk command dispatch endpoint
fix(dashboard): unbreak Vite 8 build (CSS + lockfile)
test(integration): repo round-trips + audit chain + RLS, on pg16/17
chore(deps): bump toolchain to Rust 1.95, sync workspace deps
db: add helm.device_groups (ADR-0007)
proto: add Heartbeat message to AgentMessage oneof
```

Commits worth scanning if you want the recent motion (newest last):

```text
b2124ad feat(server,agent): wire mTLS gRPC transport (the keystone)
2aaecec feat(proto,server,agent): RotateCert — automatic client-cert rotation
913a878 feat(agent): real run_script — SHA-256 disk allow-list
b8376e9 fix(agent): detect hostname via sysinfo, not $HOSTNAME
737490a fix(server): reconnecting device clears its decommissioned tombstone
```

---

## How the project got here (the arc, so you can skip the log)

1. **Scaffold** — the whole skeleton landed in one commit: Rust workspace, gRPC
   contract, 12 migrations, starter design system, ADRs + threat model, full
   GitHub collab setup. Guiding principle from day one: **minimal prerequisites**
   (no system `protoc`/`just`/`sqlx-cli`/`buf`/`cross`) and **one-command setup**
   via `bootstrap.{ps1,sh}` + `helmctl bootstrap`.
2. **Big dependency leap** — Rust → 1.95, tonic 0.12→0.14 (tonic-prost-build),
   rcgen 0.13→0.14 (Issuer-based signing), rand 0.8→0.10, axum 0.7→0.8, Vite
   5→8, Vitest→4. A lot of the early fix commits are fallout from this; the
   lessons are captured in **Pitfalls** below.
3. **Core MVP behavior** — command dispatch (signed, via outbox), agent executor,
   the anti-flap alert engine, the live WebSocket dashboard.
4. **"Unblock the dev workflow"** — five real blockers fixed at once (Postgres on
   5433, RLS chicken-and-egg on pre-auth tables, env vars silently swallowed,
   jsonwebtoken crypto provider). See Pitfalls.
5. **Design system + UI** — ~34 contract-tested primitives, `/dev/gallery`
   instead of Storybook, all dashboard pages, then a token rebrand chain:
   Tailwind-blue → **Helm Cobalt** → **"Industrial Cartography"** (Helm Lime,
   Space Grotesk / IBM Plex / JetBrains Mono), with a full WCAG 2.1 AA pass.
6. **Test pyramid** — unit tests, integration tests on a real pg16/pg17 matrix
   (repo round-trips, audit hash-chain, RLS, append-only triggers), proptest on
   the wire format, cargo-mutants on the alert engine, Playwright e2e.
7. **Filled the "stubbed" list** — alert-rule CRUD + UI, TOTP enrollment + UI,
   scripts/users/tenants CRUD + UI, bulk command dispatch.
8. **Security keystone arc** — enrollment e2e test → deploy runbook → git hooks +
   gitleaks → **mTLS transport wired** (server half) → **RotateCert** (autonomous
   cert renewal) → ESLint/Prettier/svelte-check all made green.
9. **Real-Pi testing (most recent)** — `run_script` via SHA-256 disk allow-list +
   timeout enforcement, hostname detection via `sysinfo` (not `$HOSTNAME`, empty
   under systemd), a first-Pi setup guide, and the decommissioned-tombstone fix
   (a Pi was "online but invisible forever"). **This is the current frontier:**
   getting real devices onboarded over Tailscale.

---

## Where the project is

### What works end-to-end (verified)

- `bootstrap.{ps1,sh}` or `helmctl bootstrap` sets up the whole dev env in one
  command (Postgres up, migrations, CA, JWT secret, command-signing key, server
  TLS leaf, dev tenant + admin). Idempotent — re-run anytime.
- `cargo run -p helm-server` + `pnpm --filter dashboard dev` → open
  `http://localhost:5173`, login `admin@helm.local` / `admin`.
- `cargo run -p helm-cli -- fake-fleet --count 10` → synthetic devices appear,
  live-updating via WebSocket.
- Device detail: 4 live charts (CPU/Mem/Disk/Temp), Metrics / Commands / Info
  tabs. Command dispatch works (`clear_tmp`, `collect_diagnostics` run a real
  subprocess; `reboot`/`shutdown` simulated on non-Linux). Command timeline shows
  captured stdout/stderr/error.
- **Alert rules CRUD UI** (`/settings/alerts`) — engine reloads rules every 30s.
- **TOTP enrollment UI** (`/settings/security`) — QR + verify, disable needs
  password + current code.
- **Scripts / Users / Tenants** management pages (`/settings/*`).
- **Bulk command dispatch** — multi-select in the fleet table + floating action
  bar; destructive bulk gated by type-to-confirm.
- Theme switcher (light/dark/system) + accent palette + density toggle.
- `/docs` — self-hosted Swagger UI from utoipa annotations.
- `/dev/gallery` — every component in every variant, dev-only.
- **mTLS gRPC transport** — server presents its CA-signed leaf and requires a
  CA-signed client cert; identity is the peer cert fingerprint. Covered by an
  in-process handshake integration test (accepts enrolled cert, rejects no-cert).
- **RotateCert** — agent reads its cert's real `notAfter` and rotates ~7 days
  before expiry; server re-signs the CSR, rebinds the fingerprint atomically, and
  writes a `cert_rotated` audit row. Covered by handler + e2e mTLS rebind tests.
- **Graceful shutdown** — SIGTERM/SIGINT cancels a `CancellationToken` in
  `AppState`; HTTP, gRPC, the alert engine, live device streams, and WS sockets
  all watch it. Active streams flush their pending metric batch and close cleanly;
  `main` joins all tasks within `shutdown_grace_seconds` (default 25). Integration
  test drives an active stream across shutdown.
- **Per-device ingestion rate limiting** — token-bucket limiter
  (`ingestion::ratelimit`) keyed by device id (Stream/RotateCert) or claimed
  hostname (Enroll); over-limit RPCs get `RESOURCE_EXHAUSTED`. Tunable via
  `grpc_rate_limit_burst` / `grpc_rate_limit_per_sec` (burst 0 disables).
- **`GET /metrics`** — Prometheus text exposition (`crate::metrics`,
  unauthenticated like `/healthz`): `helm_build_info`, DB-derived gauges
  (`helm_devices_online` / `_total`, `helm_alerts_firing`), and a process
  counter `helm_metrics_ingested_total`, plus latency histograms
  (`helm_http_request_duration_seconds` via an axum middleware,
  `helm_ingest_batch_duration_seconds`). OpenTelemetry tracing is the one
  remaining observability piece.

### Working, with at least some real-Pi exposure

- **Agent enrollment.** The server-side path has full integration coverage (token
  claim → CSR sign → device persist → token binding → replay/expiry rejection).
  A real agent has connected from a Pi in **insecure mode over Tailscale**; the
  mTLS path on real hardware is the next thing to exercise end-to-end.
- **Hostname detection / reconnect / decommission.** All three were hardened
  against bugs found on a live Pi (see arc step 9). A reconnecting device now
  resurrects its row instead of staying tombstoned.
- **Metric collection on a Pi.** `sysinfo` reads CPU/mem/disk; `/sys/class/thermal`
  on Linux. Has run on a Pi but there's no assertion that the values are sane.
- **Command executor on real Linux.** `reboot`/`shutdown`/`restart_service` shell
  out via `systemctl`. `run_script` is fully implemented (hash-resolve + argv, no
  shell, timeout-enforced with SIGKILL on elapse → exit 124). Still wants a pass
  on a real Pi for the privileged commands.

### Stubbed / not built yet (this is the real backlog — see roadmap.md)

- **`update_agent`** (ADR-0005) — **built end to end**: server binary store +
  `helmctl agent-release`, the `FetchAgentBinary` download RPC, agent
  apply (verify → swap → restart) with a health-confirmed rollback guard,
  server-side dispatch (fills the payload from the `agent_binaries` row),
  `GET /agent-releases`, and a dashboard device-detail "Update agent" picker.
  **Remaining:** a live swap+rollback test on a real Pi (the swap/guard are
  Linux/systemd) and an optional bulk fleet-rollout UI.
- **Observability** — Prometheus `/metrics` (counters + gauges + latency
  histograms) is **done**; only OpenTelemetry tracing in the HTTP/gRPC handlers
  remains.
- **Network counters** — `crates/helm-agent/src/collector/network.rs` is still a stub (no `/proc/net/dev`
  diffing yet).
- **Multi-tenant switching** — `/tenants/me` is read-only; needs a
  `helm.user_tenants` join table + JWT re-issue. RLS exists but the per-request
  `SET LOCAL helm.current_tenant_id` GUC isn't wired (hence `helm_app` has
  `BYPASSRLS` as a dev stopgap — see Pitfall #5).
- **CRL / revocation endpoint** — revocation is a DB flag; no `/ca/crl.pem`.
- **Map view** (`/map`) — `location_lat`/`lng` exist in schema; deferred to 1.5.
- **Device groups beyond flat JSONB tags** — deferred to 1.5.
- **Storybook** — `/dev/gallery` is the deliberate lighter alternative;
  reconsider only if a designer joins or components > 50.

### Deliberately not done (by decision, not omission)

- **Full proto v2 / breaking wire changes** — none planned pre-1.0. See
  `docs/architecture/compatibility.md` (server must accept agents N-2 back).
- **HSM-backed signing** — server's Ed25519 key lives on disk
  (`./secrets/command-signing.key`). Documented in the threat model.
- **CRL/OCSP distribution** — see above; revocation is the DB flag for now.

---

## Tech stack pins (so you don't re-discover the wrong versions)

- **Rust 1.95** (`rust-toolchain.toml`). Earlier attempts at 1.85/1.88 bounced
  off modern crates.
- **tonic 0.14 + tonic-prost-build 0.14.** Don't downgrade. `helm-proto`'s
  build.rs uses `protoc-bin-vendored` so there's **no system protoc dependency**.
- **rcgen 0.14** with `features = ["x509-parser"]`. `CertificateParams::from_ca_cert_pem`
  was removed in 0.14 — `Ca::load` reconstructs params from a fixed CN, and the CA
  stores an `Issuer<KeyPair>`. `signed_by` takes `&Issuer`.
- **rand 0.10.** `thread_rng()` → `rng()`; the `Rng` trait was renamed `RngExt`.
  **Crypto bytes come from `getrandom::fill` directly** (sidesteps rand_core
  version drift between ed25519-dalek and the rest of the stack). `getrandom 0.3`
  — its `Error` is no longer `std::error::Error`, so `?` into `anyhow` needs a
  `map_err` hop.
- **axum 0.8.** Path params are `/{id}` not `/:id`; `Message::Text` takes
  `Utf8Bytes`.
- **jsonwebtoken 10** with the `rust_crypto` crypto provider feature selected
  (v10 made the RustCrypto/aws-lc-rs choice explicit; without one it panics).
- **rustls 0.23** — install the **ring** CryptoProvider explicitly before any TLS
  (both server `serve()` and agent `build_channel`). See Pitfall #11.
- **Svelte 5** with runes (`$state` / `$derived` / `$effect`). **Vite 8 + Vitest 4**
  (build runs CSS through `lightningcss`, which is strict — Pitfall #2).
- **@lucide/svelte 1.x** (the unscoped `lucide-svelte` is deprecated).
- **utoipa 5 + utoipa-swagger-ui** — code-first OpenAPI.
- sha2 0.11, jsonwebtoken 10, x509-parser 0.18, sysinfo 0.39, totp-rs (with
  `qr` + `gen_secret`).

---

## Pitfalls already discovered (don't re-discover these)

1. **`pnpm/action-setup@v6` rejects `with: { version: 9 }`** if `package.json`
   has a `packageManager: pnpm@9.x.x` field. Use one OR the other — we use
   `packageManager`; the `version:` field is removed from the workflow.

2. **`lightningcss` (Vite 8) rejects technically-invalid CSS** older Vite
   tolerated. You can't combine a selector and an at-rule in a selector list:

    ```css
    /* BAD — "Invalid empty selector" */
    [data-theme='dark'], @media (prefers-color-scheme: dark) { … }
    ```

    Split into two separate blocks.

3. **`jsdom`'s `fireEvent.click` bypasses the disabled state.** Assert
   `.toBeDisabled()` for the contract — don't test "click on disabled doesn't
   fire onclick."

4. **`jsonwebtoken` has a default 60s leeway** on `exp`. JWT tests issuing with a
   `-10s` TTL still verify. Use `-3600s` to meaningfully expire.

5. **Pre-auth RLS chicken-and-egg.** `helm.users`, `helm.api_tokens`,
   `helm.enrollment_tokens` are looked up *before* the tenant is known, so RLS by
   `current_tenant_id()` returned zero rows and every login failed. RLS was
   dropped on those three (migration 0013); they stay tenant-scoped at the app
   layer. Separately, `helm_app` was granted **`BYPASSRLS`** (migration 0014) so
   writes work before the per-request `SET LOCAL helm.current_tenant_id` plumbing
   lands. Revert that when the GUC plumbing is done.

6. **`pnpm install --frozen-lockfile` is the default under `CI=true`.** Don't add
   a `|| pnpm install` fallback — it doesn't loosen anything in CI and masks
   lockfile drift. Keep `pnpm-lock.yaml` in sync (regenerate with
   `pnpm install --no-frozen-lockfile` when deps change).

7. **`helm-server` is a `[lib] + [bin]`** so `tests/integration.rs` can
   `use helm_server::storage`. Add modules in `lib.rs`, not `main.rs` (`main.rs`
   does `use helm_server::…`).

8. **`canonical_command_bytes` lives in `helm_core::protocol`.** Server and agent
   both `pub use` it — there must be exactly one byte-layout impl, or agents and
   server silently disagree on signatures. Don't duplicate it.

9. **OpenAPI: three steps to add an endpoint**, easy to miss step 3:
   `#[utoipa::path]` on the handler → `#[derive(ToSchema)]`/`IntoParams` on
   DTOs/query structs → **register in `paths(...)` AND `components(schemas(...))`
   in `api/openapi.rs`**. Miss step 3 and it works at runtime but is invisible in
   `/docs`.

10. **Audit log is append-only via DB triggers.** `UPDATE`/`DELETE` on
    `helm.audit_log` error out; `helm_app` has those revoked too. To "fix" a row,
    insert a correction row.

11. **rustls 0.23 dual-provider panic.** Both ring (via tonic `tls-ring`) and
    aws-lc-rs (rustls default) are in the graph, so the first TLS handshake panics
    with "could not determine the process-level CryptoProvider." We install the
    **ring** provider explicitly in `serve()` and the agent's `build_channel`
    before any TLS. Would crash every prod server/agent on first connect.

12. **`$HOSTNAME` is empty under systemd.** It's a bash *shell* variable, not
    exported to children. `detect_hostname()` now uses `sysinfo::System::host_name()`;
    `$HOSTNAME`/`$COMPUTERNAME` are last-ditch fallbacks. A real Pi registered as
    "unknown-host" before this. (Override: set `hostname` in `agent.toml`.)

13. **`bootstrap`'s generated `.env` hardcodes `HELM_AGENT__SERVER_URL=localhost`** —
    correct only for an agent on the same box. A real device's `/etc/helm/agent.toml`
    must point at this host's reachable (tailnet) address. The #1 first-Pi gotcha;
    see `docs/runbooks/first-pi-test.md`.

14. **`bind:this` refs in Svelte 5 need `$state`.** A plain `let` target emits
    `non_reactive_update` and reads after the binding won't see the latest value.
    Declare refs as `$state(undefined)` (bit us in Select/MultiSelect/Combobox).

---

## How to verify the current state is still green

```bash
# Rust: unit tests + strict clippy + fmt
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # ~94 unit tests

# Dashboard: ~187 vitest tests across 31 files + build + check
pnpm install --frozen-lockfile
pnpm --filter dashboard test
pnpm --filter dashboard check     # svelte-check: 0 errors
pnpm --filter dashboard lint      # eslint + prettier
pnpm --filter dashboard build

# Integration tests (needs Postgres on :5433) — 19 tests incl. enrollment,
# mTLS handshake, cert-rotation e2e, ingestion rate limit, graceful-shutdown
# drain, /metrics gather, agent-binary store + download
docker compose -f deploy/compose/docker-compose.yml up -d postgres
cargo run -p helm-cli -- bootstrap --no-wait    # idempotent
HELM_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:5433/helm \
  cargo test -p helm-server --features integration --test integration -- --ignored

# CI parity (locally, via act)
act -j rust ; act -j dashboard ; act -j integration ; act -j e2e

# End-to-end smoke (manual): three terminals
cargo run -p helm-server                        # 1
pnpm --filter dashboard dev                     # 2
cargo run -p helm-cli -- fake-fleet --count 10  # 3
# → http://localhost:5173 — login admin@helm.local / admin
```

---

## What to work on next

The functional EA surface is built. The live backlog (with phase tags and effort
estimates) is in **[`docs/roadmap.md`](roadmap.md)** — keep that as the source of
truth and don't duplicate it here. In ROI order, the substantive next items are:

1. **Validate the executor + mTLS path on a real Pi** — the EA milestone is
   hardware-bound now, not code-bound (reboot/shutdown/restart_service, and an
   agent enrolling over real mTLS rather than insecure mode).
2. **OpenTelemetry tracing** in the HTTP/gRPC handlers — the last observability
   piece (Prometheus `/metrics` counters, gauges, and latency histograms done).
3. **`helm.user_tenants`** + JWT re-issue — unblocks the tenant switcher UI and
   lets you remove the `BYPASSRLS` stopgap.
4. **`update_agent`** (ADR-0005) — built end to end; only a live swap+rollback
   test on a real Pi remains (and an optional bulk fleet-rollout UI).

(Landed this session: prod hardening — graceful SIGTERM drain + per-device gRPC
rate limiting — and the full Prometheus `/metrics` export, including latency
histograms; see "What works end-to-end".)

---

## Conventions cheat-sheet

- **No hex literals in `.svelte` files** — design tokens are the source of colour.
- **Forward-only migrations.** `.down.sql` is dev-only. Drop columns 2 releases
  after deprecation. Currently at **0015**.
- **`tenant_id` filter on every query touching tenant data.** RLS is
  defense-in-depth, not the primary guard.
- **Tests live next to the code** (`#[cfg(test)] mod tests`). Integration tests in
  `crates/<crate>/tests/`, gated by the `integration` feature + `#[ignore]`.
- **Don't hand-edit `crates/helm-proto/src/gen/`** — regenerated by `build.rs`.
- **`helmctl bootstrap --no-wait`** skips the Postgres readiness loop (already
  true in CI because the service health check ensures readiness).
- **`act -j <job>` is the canonical CI reproducer.** Use it before declaring a CI
  fix done.

---

## File map (where the important stuff lives)

```text
helm/
├── crates/
│   ├── helm-core/src/
│   │   ├── protocol.rs        ← canonical_command_bytes (wire contract) + proptests
│   │   ├── ids.rs             ← DeviceId / TenantId / etc. newtypes
│   │   └── error.rs           ← shared Error enum
│   ├── helm-server/src/
│   │   ├── lib.rs             ← module re-exports for tests/
│   │   ├── main.rs            ← thin: builds AppState + spawns tasks
│   │   ├── api/
│   │   │   ├── mod.rs         ← axum router, mounts /docs
│   │   │   ├── openapi.rs     ← OpenApi spec assembly (3-step checklist, Pitfall #9)
│   │   │   ├── mw/auth.rs     ← JWT middleware
│   │   │   ├── ws.rs          ← WebSocket fan-out
│   │   │   └── routes/        ← auth, devices, alerts, alert_rules, audit,
│   │   │                        scripts, users, tenants, security(TOTP), commands, health
│   │   ├── auth/              ← password (argon2), jwt, rbac, totp
│   │   ├── crypto/            ← ca (rcgen Issuer; issues server leaf + signs CSRs),
│   │   │                        signing (Ed25519)
│   │   ├── ingestion/         ← gRPC server: enroll + rotate + bidi stream + identify
│   │   ├── alerts/            ← anti-flap rule engine (consumes bus; rules.rs + state.rs)
│   │   ├── storage/           ← repository pattern: devices, metrics, commands,
│   │   │                        alerts, alert_rules, audit, scripts, users, tenants
│   │   ├── metrics.rs         ← Prometheus /metrics exposition (counters + DB gauges)
│   │   └── bus/               ← tokio::broadcast event bus
│   ├── helm-agent/src/
│   │   ├── main.rs            ← entry; enrollment then supervisor
│   │   ├── enrollment.rs      ← first-boot CSR + token exchange
│   │   ├── rotation.rs        ← cert auto-rotation (~7d before notAfter)
│   │   ├── supervisor.rs      ← collector + transport reconnect + rotation loop
│   │   ├── transport/         ← gRPC bidi client (build_channel = mTLS dialer)
│   │   ├── buffer/            ← SQLite WAL offline queue
│   │   ├── collector/         ← cpu/memory/disk/thermal (network.rs = STUB), hostname
│   │   ├── commands/          ← allowlist + verify (Ed25519) + executor + update (self-update + rollback guard)
│   │   └── build.rs           ← exports HELM_AGENT_TARGET (triple) for the arch self-check
│   ├── helm-cli/src/commands/
│   │   ├── bootstrap.rs       ← idempotent dev setup (CA, secrets, server leaf, seed)
│   │   ├── enroll.rs          ← issue enrollment token
│   │   ├── migrate.rs         ← run sqlx migrations
│   │   └── fake_fleet.rs      ← N synthetic agents (insecure mode)
│   └── helm-testkit/          ← fixtures (small)
├── apps/dashboard/
│   ├── src/lib/
│   │   ├── tokens/            ← colors/typography/spacing/layout CSS (Cartography)
│   │   ├── components/        ← ~34 Svelte 5 primitives + chrome + contract tests
│   │   ├── stores/            ← auth, live, fleet, theme, accent, tenant, toast
│   │   └── api/client.ts      ← HelmClient typed REST client
│   ├── src/routes/
│   │   ├── +page.svelte       ← Fleet overview (KPIs + ARIA-grid table + bulk dispatch)
│   │   ├── login/  alerts/  audit/
│   │   ├── devices/[id]/      ← detail: live charts + command timeline
│   │   ├── settings/          ← index, alerts, security(TOTP), scripts, users, tenants
│   │   └── dev/gallery/       ← internal component browser, dev-only
│   ├── tests/e2e/             ← 4 Playwright specs
│   ├── eslint.config.js  vite.config.ts  playwright.config.ts
├── proto/helm/v1/             ← agent.proto: Enroll + RotateCert + bidi Stream
├── db/migrations/             ← 15 forward-only files (0001–0015)
├── deploy/
│   ├── compose/docker-compose.yml   ← postgres on 5433 (+ --profile full)
│   └── docker/{server,agent,dashboard}.Dockerfile
├── docs/
│   ├── handoff.md             ← THIS FILE
│   ├── roadmap.md             ← live punchlist (source of truth for what's left)
│   ├── testing.md             ← pyramid + commands + mutation policy
│   ├── design-system/README.md
│   ├── architecture/{overview,compatibility,threat-model}.md
│   ├── runbooks/{deploy,first-pi-test,db-restore}.md
│   └── adr/0001-0004
├── .githooks/                 ← pre-commit (fmt + gitleaks + prettier), pre-push (clippy + tests)
├── .github/workflows/ci.yml   ← rust + dashboard + integration(pg16/17) + e2e +
│                                 agent-cross-compile + gitleaks
├── bootstrap.{ps1,sh}         ← one-shot dev setup
└── CLAUDE.md                  ← project context (auto-loaded into Claude)
```

---

## When in doubt

- Read [`CLAUDE.md`](../CLAUDE.md) for the codebase rules.
- Read [`docs/roadmap.md`](roadmap.md) for what's left and why.
- Read [`docs/testing.md`](testing.md) for the test philosophy.
- Read the most recent 5 commits — they show conventions and current motion.
- `act -j <job>` reproduces CI.
- If you're unsure whether something works, **run it** — on a real Pi if the
  change touches the agent. The user has called this out as the difference
  between a useful answer and a hopeful one.
```