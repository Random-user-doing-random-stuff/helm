# Handoff — read this first

You are continuing work on **Helm**, a fleet management platform for edge
devices. The previous Claude (Opus 4.7) ran out of context. This document
exists so you don't have to re-derive everything from `git log`.

If you read **one** other doc, read [`docs/architecture/overview.md`](architecture/overview.md).
If you read **two**, also read [`docs/testing.md`](testing.md).

---

## Who you are working with

- **Language: Portuguese (pt-PT).** The user writes in Portuguese, you respond
  in Portuguese. Code, comments, commit messages remain English.
- **Solo dev, planning to collaborate with friends.** This is why the GitHub
  setup (CONTRIBUTING, CODEOWNERS, PR/issue templates, dependabot, branch
  protection guidance) matters and was done early.
- **Engineering-savvy.** Asks good follow-ups, pushes back when you cut
  corners. They asked "shouldn't every component have tests?" and you had
  to reconsider — turned out yes, you under-sold component coverage initially.
  When you're confident, say so; when you're wrong, own it.
- **Windows host.** PowerShell is the default shell. Path separators are
  backslashes in `Read`/`Edit` calls. Bash via Git Bash works too.
- **They have `act` installed** for running GitHub Actions locally. When CI
  fails, `act -j <job>` is the canonical reproducer. They've used this and
  expect you to use it too.
- **Postgres on host 5433** (not 5432). The bundled docker-compose binds
  `5433:5432` to avoid clashing with a native install.
- **Has `cargo-mutants` installed**. Slow but useful — see the mutation
  testing section in `docs/testing.md`.

## Communication style they expect

- **Direct, opinionated.** Don't hedge ("it depends"). Give a real
  recommendation, name the trade-off, and let them push back.
- **Honest about uncertainty.** If `act` is the right way to verify, say
  so. If something might not work, say so instead of claiming success.
- **Verify before declaring done.** They've called out that "tests pass"
  doesn't mean "feature works." Run the thing. Use `act` for CI, `docker
ps` for postgres, `cargo test` for tests.
- **Tests pyramid, not 100% coverage.** "Would I be scared to delete this?"
  is the heuristic. See `docs/testing.md`. They explicitly asked about
  this — don't recite religion, but do test the load-bearing stuff.

## Commit conventions

Conventional Commits. Subject ≤ 70 chars. Body explains the **why**, not
just the **what** (the diff already shows the what).

```text
feat(server): add bulk command dispatch endpoint
fix(dashboard): unbreak Vite 8 build (CSS + lockfile)
test(integration): repo round-trips + audit chain + RLS, on pg16/17
chore(deps): bump toolchain to Rust 1.95, sync workspace deps
ci(fmt+clippy): make the workflow's strict gates pass
db: add helm.device_groups (ADR-0007)
proto: add Heartbeat message to AgentMessage oneof
```

Recent commits worth scanning:

```text
41cdc04 test(e2e): Playwright suite + dedicated CI job with real backend
42b2b73 test: proptest on canonical bytes + mutation testing on alert engine
60115d4 test(integration): repo round-trips + audit chain + RLS, on pg16/17
60ec950 feat(api): self-hosted OpenAPI + Swagger UI at /docs
dc016d1 test(ds): contract tests for every primitive + dev gallery
29a4567 feat(ds+ui): full design system + four-page dashboard
31bb957 chore(deps): bump toolchain to Rust 1.95, sync workspace deps
```

---

## Where the project is

### What works end-to-end

- `bootstrap.{ps1,sh}` or `helmctl bootstrap` sets up the whole dev env in
  one command (postgres up, migrations, CA, JWT secret, dev tenant + admin).
- `cargo run -p helm-server` + `pnpm --filter dashboard dev` → open
  `http://localhost:5173`, login `admin@helm.local` / `admin`.
- `cargo run -p helm-cli -- fake-fleet --count 10` → 10 synthetic devices
  appear in the UI, live-updating via WebSocket.
- Click into a device → 4 live charts (CPU/Mem/Disk/Temp), tabs for
  Metrics / Commands / Info. Commands tab works for `clear_tmp` and
  `collect_diagnostics` (real subprocess). `reboot`/`shutdown` are
  simulated on non-Linux builds.
- Theme switcher in `/settings`: light / dark / system.
- `/docs` — self-hosted Swagger UI from utoipa annotations.
- `/dev/gallery` — every component in every variant, dev-only.

### What's working but isn't fully end-to-end tested

- **Agent ↔ server mTLS enrollment.** The code is there
  (`crates/helm-agent/src/enrollment.rs` + the server `Enroll` RPC) but
  has never been exercised against a real freshly-enrolling device.
  Insecure mode is the path the fake-fleet uses.
- **Real metric collection on the agent.** `sysinfo` reads CPU/mem/disk
  but no test asserts the values are sane on a Pi. `/sys/class/thermal`
  is read on Linux only.
- **Command executor on real Linux.** `executor::execute` shells out
  (`systemctl reboot`, etc.) — works in theory, untested on a real Pi.

### What's stubbed or missing

- **Alert rules CRUD UI.** The engine evaluates rules from `helm.alert_rules`
  but there's no UI to create/edit them. Currently rules have to be inserted
  via SQL.
- **Bulk command dispatch.** Single-device only. The design doc imagined
  multi-select + footer bar; not built.
- **Device groups / tags beyond flat JSONB.** Tags exist; group hierarchies
  don't.
- **Update-agent flow.** `update_agent` command returns "not implemented" —
  no A/B partition, no rollback.
- **Run-script.** Same — the design is `script_hash` matching a
  pre-provisioned `/etc/fleet/scripts/`, but the agent side rejects it
  for now.
- **Cert rotation.** No automatic rotation 7 days before expiry yet.
- **TOTP setup flow.** TOTP verification works (`auth::password::verify`
    - login flow checks `totp_enabled`), but there's no UI to enroll a new
      TOTP device.
- **Map view.** Deferred.
- **Storybook.** `/dev/gallery` was chosen as the lighter alternative.
  Reconsider when components > 50.

### What's deliberately not done

- **Full proto v2.** Compatibility matrix is documented; no breaking
  changes planned pre-1.0.
- **HSM-backed signing.** Server's Ed25519 key lives on disk
  (`./secrets/command-signing.key`). Documented in threat model.
- **CRL/OCSP distribution.** Revocation is via the DB flag; agents don't
  poll a CRL.

---

## Tech stack pins (so you don't re-discover the wrong versions)

- **Rust 1.95** (in `rust-toolchain.toml`). The previous Claude tried
  1.85 and 1.88; both bounced off modern crates. 1.95 is right.
- **tonic 0.14 + tonic-prost-build 0.14**. Don't downgrade. The build.rs
  in helm-proto uses `protoc-bin-vendored` so users don't need a system
  protoc.
- **rcgen 0.14** with `features = ["x509-parser"]`. Note that
  `CertificateParams::from_ca_cert_pem` was removed in 0.14 — `Ca::load`
  reconstructs the params from a fixed CN.
- **rand 0.10**. `thread_rng()` is now `rng()`. The `Rng` trait was
  renamed to `RngExt` (because `rand_core` took the `Rng` name).
- **axum 0.8**. Path params are `/{id}` not `/:id`. Message::Text takes
  `Utf8Bytes`.
- **getrandom 0.3** is used directly for crypto bytes (sidesteps rand_core
  version drift between ed25519-dalek and the rest of the stack).
- **Svelte 5** with runes. Stores use `$state` / `$derived` / `$effect`.
- **Vite 8 + Vitest 4**. The build runs CSS through `lightningcss`, which
  is strict — see pitfalls.
- **@lucide/svelte 1.x**. The non-scoped `lucide-svelte` is deprecated.
- **utoipa 5 + utoipa-swagger-ui 9**. Code-first OpenAPI.

---

## Pitfalls already discovered (don't re-discover these)

1. **`pnpm/action-setup@v6` rejects `with: { version: 9 }`** if
   `package.json` has a `packageManager: pnpm@9.x.x` field. Use one OR the
   other — we use `packageManager`. The `version:` field is removed from
   the workflow.

2. **`lightningcss` rejects technically-invalid CSS** that older Vite
   tolerated. Specifically, you can't combine a selector and an at-rule
   in a selector list:

    ```css
    /* BAD — lightningcss says "Invalid empty selector" */
    [data-theme='dark'], @media (prefers-color-scheme: dark) { … }
    ```

    Use two separate blocks. Vite 8 also tightens this.

3. **`jsdom`'s `fireEvent.click` bypasses the disabled state.** The
   browser prevents click events on `disabled` buttons; jsdom dispatches
   the event programmatically anyway. Assert `.toBeDisabled()` for the
   contract — don't write tests that expect "click on disabled doesn't
   fire onclick."

4. **`jsonwebtoken` has a default 60s leeway** on the `exp` claim. JWT
   tests that issue with `-10s` TTL still verify. Use `-3600s` to
   meaningfully expire.

5. **`pnpm install --frozen-lockfile` is the default under `CI=true`.**
   The old `|| pnpm install` fallback didn't actually loosen the install —
   `pnpm install` without flags still froze in CI. Don't try to fall back;
   instead, keep `pnpm-lock.yaml` in sync (regenerate locally with
   `pnpm install --no-frozen-lockfile` when deps change).

6. **Dependabot auto-bumped to versions that didn't exist** at the time
   the previous Claude looked (rustc 1.95, vite 8, vitest 4). They DO
   exist now. Don't pin downward without verifying the version exists.
   Use `rustup check`, `pnpm view <pkg> version`.

7. **`helm-server` is now a `[lib] + [bin]`** so `tests/integration.rs`
   can `use helm_server::storage`. Don't add `mod foo;` declarations to
   `main.rs` — those go in `lib.rs`. `main.rs` does `use helm_server::…`.

8. **`canonical_command_bytes` lives in `helm_core::protocol`.** Don't
   duplicate it in `helm-server::crypto::signing` or
   `helm-agent::commands::verify` — both re-export from helm-core via
   `pub use`. There must be exactly one byte-layout impl, or agents and
   server silently disagree on signatures.

9. **OpenAPI: three steps to add an endpoint**, easy to miss step 3:
    - `#[utoipa::path(...)]` on the handler.
    - `#[derive(ToSchema)]` on DTOs, `IntoParams` on query structs.
    - Register in `paths(...)` AND `components(schemas(...))` in
      `crates/helm-server/src/api/openapi.rs`. Forgetting this third step
      means the endpoint works at runtime but is invisible in `/docs`.

10. **Audit log is append-only via DB triggers.** `UPDATE` and `DELETE`
    on `helm.audit_log` return an error; the application role
    `helm_app` has those revoked too. If you ever want to "fix" an
    audit row, you must insert a correction row.

---

## How to verify the current state is still green

Quick health check, all from repo root:

```bash
# Rust: 54 unit tests + clippy strict
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Dashboard: 109 vitest tests + vite build
pnpm install --frozen-lockfile
pnpm --filter dashboard test
pnpm --filter dashboard build

# Integration tests (needs postgres on :5433)
docker compose -f deploy/compose/docker-compose.yml up -d postgres
cargo run -p helm-cli -- bootstrap --no-wait    # idempotent
HELM_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:5433/helm \
  cargo test -p helm-server --features integration --test integration -- --ignored
# → 6 tests pass

# CI parity (locally, via act)
act -j rust
act -j dashboard
act -j integration
act -j e2e

# End-to-end smoke (manual): two terminals
cargo run -p helm-server                        # terminal 1
pnpm --filter dashboard dev                     # terminal 2
cargo run -p helm-cli -- fake-fleet --count 10  # terminal 3
# Then http://localhost:5173 — login admin@helm.local / admin
```

---

## What to work on next (backlog, rough priority)

These came up explicitly in conversation but weren't done. Pick one and
ship it as its own PR.

### High value, well-scoped

1. **Alert rules CRUD UI** — `/settings/alerts` or `/alerts/rules`. Form
   to create/edit/disable rules. Backing API endpoints under
   `/api/v1/alert-rules`. Storage repo already has `alerts::list` for
   firing alerts; need a sibling for rules. The engine reloads rules
   every 30s so changes propagate automatically.

2. **Bulk command dispatch.** Multi-select in the fleet table (shift+click,
   cmd+click). Floating action bar shows count + Reboot / Update Agent /
   Run Script. ConfirmDialog with `typeToConfirm` for destructive bulk.
   Server-side: a `POST /devices/commands` (no id) with `device_ids: []`
   payload, or N POSTs to the existing endpoint. Latter is simpler.

3. **Real device enrollment end-to-end test.** Use the `tests/` workspace
   layer to spin up a server + an agent in a tokio task, have the agent
   call `Enroll`, verify it persists into the DB. Currently `enrollment`
   is the least-tested critical path.

4. **Agent: real `restart_service` allowlist.** Currently any service
   name that matches the regex is accepted. Probably wants an explicit
   allowlist of allowed services per device (a `helm.allowed_services`
   table?), or a tenant-level config.

### Medium

1. **Cert rotation.** Agent should rotate proactively 7 days before
   `cert_expires_at`. Add a background task in `helm-agent::supervisor`.
   Server side: a `RotateCert` RPC method that takes a new CSR and
   returns a fresh cert, reusing the existing CA::sign_csr.

2. **TOTP enrollment UI** in `/settings/security`. QR code via
   `totp-rs::TOTP::get_qr_base64()`, verify the first code before
   flipping `totp_enabled`.

3. **`update_agent` command.** This is non-trivial: A/B partition layout,
   download a signed binary, verify signature, swap symlink, mark "tried"
   on first boot, rollback if next contact fails. Probably an ADR first.

### Low-priority / nice-to-have

1. **Storybook (proper)**, replacing `/dev/gallery`. Only if a designer
   joins or component count > 50.

2. **Map view** for geo-located devices (`location_lat`, `location_lng`
   already in schema). MapLibre + clustering.

3. **Mutation testing in CI** as a weekly run (not gating). Use
   `mutants.out/outcomes.json` parsing to post a comment on missed
   mutants.

4. **Postgres 18 + pg17 latest in CI matrix.** Currently 16 + 17.

5. **`run_script` proper implementation.** Pre-provisioned scripts by
   SHA-256. Need to define the `/etc/fleet/scripts/` provisioning story.

---

## Conventions cheat-sheet

- **No hex literals in `.svelte` files.** Lint rule planned; design tokens
  are the source of colour.
- **Forward-only migrations.** `.down.sql` is dev-only. Drop columns 2
  releases after deprecation.
- **`tenant_id` filter on every query touching tenant data.** RLS is
  defense-in-depth (migration 0011), not the primary guard.
- **Tests live next to the code** (`#[cfg(test)] mod tests` at the bottom).
  Integration tests in `crates/<crate>/tests/`.
- **`integration` feature + `#[ignore]`** on tests needing Postgres.
- **Don't hand-edit `crates/helm-proto/src/gen/`.** Regenerated by `build.rs`.
- **Bench/run command pattern for helmctl bootstrap:** `--no-wait` skips
  the Postgres readiness loop (already true in CI because the service
  health check ensures readiness).
- **`act -j <job>` is the canonical CI reproducer.** Use it before
  declaring a CI fix done.

---

## File map (where the important stuff lives)

```text
helm/
├── crates/
│   ├── helm-core/src/
│   │   ├── protocol.rs        ← canonical_command_bytes (wire contract)
│   │   ├── ids.rs             ← DeviceId / TenantId / etc. newtypes
│   │   └── error.rs           ← shared Error enum
│   ├── helm-server/src/
│   │   ├── lib.rs             ← module re-exports for tests/
│   │   ├── main.rs            ← thin: just builds AppState + spawns tasks
│   │   ├── api/
│   │   │   ├── mod.rs         ← axum router, mounts /docs
│   │   │   ├── openapi.rs     ← OpenApi spec assembly
│   │   │   ├── mw/auth.rs     ← JWT middleware
│   │   │   ├── ws.rs          ← WebSocket fan-out
│   │   │   └── routes/        ← auth, devices, alerts, audit, health
│   │   ├── auth/              ← password (argon2), jwt, rbac
│   │   ├── crypto/            ← ca (rcgen Issuer), signing (Ed25519)
│   │   ├── ingestion/         ← gRPC server: enroll + bidi stream
│   │   ├── alerts/            ← rule engine (consumes bus)
│   │   ├── storage/           ← repository pattern: devices, metrics,
│   │   │                        commands, alerts, audit
│   │   └── bus/               ← tokio::broadcast event bus
│   ├── helm-agent/src/
│   │   ├── main.rs            ← entry; calls enrollment then supervisor
│   │   ├── enrollment.rs      ← first-boot CSR + token exchange
│   │   ├── supervisor.rs      ← collector + transport reconnect loop
│   │   ├── transport/         ← gRPC bidi client
│   │   ├── buffer/            ← SQLite WAL offline queue
│   │   ├── collector/         ← sysinfo + /sys/class/thermal
│   │   └── commands/          ← allowlist + verify (Ed25519) + executor
│   ├── helm-cli/src/commands/
│   │   ├── bootstrap.rs       ← idempotent dev setup
│   │   ├── enroll.rs          ← issue enrollment token
│   │   ├── migrate.rs         ← run sqlx migrations
│   │   └── fake_fleet.rs      ← N synthetic agents
│   └── helm-testkit/          ← fixtures (currently small)
├── apps/dashboard/
│   ├── src/lib/
│   │   ├── tokens/            ← colors/typography/spacing/layout CSS
│   │   ├── components/        ← 22 Svelte 5 primitives + tests
│   │   ├── stores/            ← auth, live, theme, toast
│   │   └── api/client.ts      ← HelmClient typed REST client
│   ├── src/routes/
│   │   ├── +page.svelte       ← Fleet overview (KPIs + table)
│   │   ├── login/             ← bare layout
│   │   ├── devices/[id]/      ← detail with live charts + commands
│   │   ├── alerts/  audit/  settings/
│   │   └── dev/gallery/       ← internal component browser, dev-only
│   ├── tests/e2e/             ← 4 Playwright specs
│   ├── vite.config.ts
│   └── playwright.config.ts
├── proto/helm/v1/             ← agent.proto + commands + metrics + enrollment
├── db/migrations/             ← 12 forward-only files
├── deploy/
│   ├── compose/docker-compose.yml   ← postgres on 5433
│   └── docker/{server,agent,dashboard}.Dockerfile
├── docs/
│   ├── handoff.md             ← THIS FILE
│   ├── testing.md             ← pyramid + commands
│   ├── design-system/README.md
│   ├── architecture/{overview,compatibility,threat-model}.md
│   └── adr/0001-0004
├── .github/
│   ├── workflows/ci.yml       ← rust + dashboard + integration (matrix) +
│   │                             e2e + agent-cross-compile
│   ├── PULL_REQUEST_TEMPLATE.md
│   ├── ISSUE_TEMPLATE/*
│   ├── CODEOWNERS
│   └── dependabot.yml
├── bootstrap.{ps1,sh}         ← one-shot dev setup
├── Justfile                   ← optional task runner
└── CLAUDE.md                  ← project context (auto-loaded into Claude)
```

---

## When in doubt

- Read [`CLAUDE.md`](../CLAUDE.md) for the codebase rules.
- Read [`docs/testing.md`](testing.md) for the test philosophy.
- Read the most recent 5 commits — they show conventions and motion.
- `act -j <job>` reproduces CI.
- If you're unsure whether something works, **run it**. The user has called
  this out as the difference between a useful answer and a hopeful one.
