# Helm — working context

Fleet management platform for edge devices (Raspberry Pi-class). Monorepo: Rust workspace (agent/server/cli) + SvelteKit dashboard + PostgreSQL/TimescaleDB.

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

- Rust 1.85+ (see `rust-toolchain.toml`)
- PostgreSQL 16 + TimescaleDB 2.15+
- Node 20+ (`.nvmrc`)
- pnpm via corepack (no global install needed)
- `protoc` vendored via `protoc-bin-vendored` crate — **not a system dependency**

## Recent changes

- 2026-05-19: Eliminated `protoc`, `just`, `sqlx-cli`, `buf`, `cross` from required prerequisites. Added `helmctl bootstrap` + `bootstrap.{ps1,sh}` wrappers. Added `--insecure` mode for dev/CI (skips mTLS, identifies devices via gRPC metadata).
