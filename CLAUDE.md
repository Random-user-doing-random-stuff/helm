# Helm — working context

Fleet management platform for edge devices (Raspberry Pi-class). Monorepo: Rust workspace (agent/server/cli) + SvelteKit dashboard + PostgreSQL/TimescaleDB.

## 🛑 New to this conversation? Read [`docs/handoff.md`](docs/handoff.md) first

It has: project state, user profile (Windows, has `act`+docker), known pitfalls already discovered, file map, recent commits, and a prioritized backlog. Skim it before starting work — it will save you re-deriving things from `git log`.

## Layout

- `crates/` — Rust workspace
    - `helm-core` — shared types, errors, ids, telemetry init
    - `helm-proto` — generated from `proto/` via `tonic-build` + vendored `protoc`. **Never hand-edit.**
    - `helm-agent` — edge binary
    - `helm-server` — central server
    - `helm-cli` — `helmctl` admin tool (bootstrap, enroll, migrate, fake-fleet)
    - `helm-testkit` — fixtures/mocks
- `apps/dashboard` — SvelteKit 5 with runes
- `proto/helm/v1/` — `.proto` sources
- `db/migrations/` — sqlx migrations, forward-only in prod
- `deploy/` — docker, compose
- `docs/` — ADRs, runbooks, architecture

## Quick start

```bash
./bootstrap.sh        # or .\bootstrap.ps1 on Windows
cargo run -p helm-server
pnpm --filter dashboard dev
```

Then login `admin@helm.local` / `admin` and (optionally) `cargo run -p helm-cli -- fake-fleet --count 10`.

## Rules

- **No hand-edits to generated proto code** (`crates/helm-proto/src/gen/` is built at compile time into `OUT_DIR`).
- **Migrations are forward-only in prod.** Drop columns 2 releases after deprecation.
- **No hex colors in `.svelte`** — only design tokens.
- **Audit log is append-only.** Triggers enforce.
- **Server must accept agents N-2 versions back.** See `docs/architecture/compatibility.md`.
- **Tenant isolation:** every query touching tenant data filters by `tenant_id`. RLS is defense-in-depth.

## Dev vs prod auth

- **Dev (`HELM_SERVER__INSECURE=true`):** gRPC over plain HTTP/2; devices identify with `x-helm-tenant`/`x-helm-hostname` metadata headers. Used by `fake-fleet`. Bootstrap sets this by default.
- **Prod:** mTLS. Server identifies devices by client cert fingerprint stored in `helm.devices.cert_fingerprint`. Devices enrolled with one-time tokens.

## Useful commands

- `cargo run -p helm-cli -- bootstrap` — idempotent dev setup (re-run anytime)
- `cargo run -p helm-cli -- migrate` — apply migrations
- `cargo run -p helm-cli -- enroll --tenant dev --hostname my-pi` — issue real enrollment token
- `cargo run -p helm-cli -- fake-fleet --count 50` — load test
- `cargo run -p helm-server` — start backend
- `pnpm --filter dashboard dev` — start UI

`just` is optional; every recipe is a thin wrapper around the above.

## Tech stack pin

- Rust 1.95+ (see `rust-toolchain.toml`)
- PostgreSQL 16 + TimescaleDB 2.15+
- Node 20+ (`.nvmrc`)
- pnpm via corepack (no global install needed)
- `protoc` vendored via `protoc-bin-vendored` crate — **not a system dependency**
- gRPC: tonic 0.14 + tonic-prost-build (build.rs in helm-proto)

## Recent changes

> For a full synthesis of project state (so you don't read the git log commit by
> commit), see [`docs/handoff.md`](docs/handoff.md). The live backlog is
> [`docs/roadmap.md`](docs/roadmap.md). Newest first:

- 2026-06-01: Real-Pi testing. `run_script` (SHA-256 disk allow-list, no shell, enforced timeout). Hostname via `sysinfo` not `$HOSTNAME` (empty under systemd). Reconnecting device clears its `decommissioned_at` tombstone. First-Pi-test runbook. **Current frontier: onboarding real devices over Tailscale.**
- 2026-05-31: **mTLS gRPC transport** wired (server requires CA-signed client certs; identity = peer cert fingerprint) and **`RotateCert`** end-to-end (agent auto-rotates ~7d before expiry; migration 0015 adds the `cert_rotated` audit action). Installs the rustls `ring` provider explicitly to dodge the dual-provider panic. ESLint flat config + Prettier + svelte-check all green.
- 2026-05-28: Backend + UI for alert-rule CRUD, TOTP enrollment, scripts/users/tenants CRUD, bulk command dispatch, `GET /users/me`. "Industrial Cartography" design-system rebrand + WCAG 2.1 AA pass.
- 2026-05-22: Full design system (~34 contract-tested primitives + `/dev/gallery`), self-hosted OpenAPI/Swagger at `/docs`, test pyramid (integration on pg16/17, proptest, cargo-mutants, Playwright e2e).
- 2026-05-20: Bumped Rust toolchain to 1.95, tonic 0.12 → 0.14 (with tonic-prost-build), rcgen 0.13 → 0.14 (Issuer-based CSR signing), rand 0.8 → 0.10 (using getrandom directly for crypto bytes, RngExt for non-crypto), axum 0.7 → 0.8 (`{id}` path syntax, `Utf8Bytes` for Message::Text), jsonwebtoken 10, sha2 0.11, sysinfo 0.39. Core MVP behaviour (signed command dispatch via outbox, agent executor, anti-flap alert engine, live WebSocket dashboard).
- 2026-05-19: Eliminated `protoc`, `just`, `sqlx-cli`, `buf`, `cross` from required prerequisites. Added `helmctl bootstrap` + `bootstrap.{ps1,sh}` wrappers. Added `--insecure` mode for dev/CI.

> DB schema is at migration **0015** (forward-only). Server is a `[lib] + [bin]`.
