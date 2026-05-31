# Helm — Fleet Management for Edge Devices

[![CI](https://github.com/Random-user-doing-random-stuff/helm/actions/workflows/ci.yml/badge.svg)](https://github.com/Random-user-doing-random-stuff/helm/actions/workflows/ci.yml)
[![License: AGPL v3](https://img.shields.io/badge/License-AGPL_v3-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-orange.svg)](rust-toolchain.toml)
[![Node](https://img.shields.io/badge/node-20%2B-green.svg)](.nvmrc)

Monitor, manage, and command fleets of Raspberry Pi-class edge devices from a single web dashboard.

## Quick start (one command)

**Prerequisites:** [Rust 1.95+](https://rustup.rs), [Node 20+](https://nodejs.org), Docker.
That's it — no `protoc`, no `just`, no `sqlx-cli`, no `buf`.

```bash
# Windows (PowerShell)
.\bootstrap.ps1

# macOS / Linux
./bootstrap.sh
```

Then in two terminals:

```bash
cargo run -p helm-server                # backend (HTTP :8080, gRPC :50051)
pnpm --filter dashboard dev              # dashboard (http://localhost:5173)
```

Login: `admin@helm.local` / `admin`.

### Add some fake devices to see the UI come alive

```bash
cargo run -p helm-cli -- fake-fleet --count 10
```

### Connect a real device

Want to run the agent on an actual Raspberry Pi (server on your laptop, over
Tailscale)? Follow the step-by-step
[**first Pi test guide**](docs/runbooks/first-pi-test.md). For the production
deployment path (systemd, mTLS, hardening) see
[`docs/runbooks/deploy.md`](docs/runbooks/deploy.md).

## What the bootstrap does

`bootstrap.{ps1,sh}` is a thin wrapper around `helmctl bootstrap`. It:

1. Verifies Rust, Node, and Docker are installed.
2. Starts Postgres + TimescaleDB in Docker.
3. Builds `helmctl` (release).
4. Runs migrations (creates `helm_app` and `helm_readonly` roles).
5. Generates `./secrets/ca.{crt,key}`, JWT secret, command-signing key.
6. Writes `.env` with sensible dev defaults (including `HELM_SERVER__INSECURE=true`).
7. Seeds a `dev` tenant and `admin@helm.local` user (password `admin`).
8. Installs dashboard JS deps via pnpm.

Re-running the script is safe (everything is idempotent).

## Components

| Path                 | What                                                            |
| -------------------- | --------------------------------------------------------------- |
| `crates/helm-agent`  | Rust agent for each device (offline buffer, mTLS, command exec) |
| `crates/helm-server` | Rust server (tonic gRPC + axum HTTP/WS)                         |
| `crates/helm-cli`    | `helmctl` admin tool — bootstrap, enrollment, fake-fleet        |
| `crates/helm-core`   | Shared types, errors, ID newtypes, telemetry                    |
| `crates/helm-proto`  | Generated gRPC types (auto from `proto/`)                       |
| `apps/dashboard`     | SvelteKit 5 web UI (runes + design tokens)                      |
| `db/migrations`      | PostgreSQL + TimescaleDB schema (forward-only in prod)          |
| `proto/helm/v1`      | gRPC contract (source of truth)                                 |
| `deploy/compose`     | docker-compose for Postgres + full stack                        |
| `docs/`              | ADRs, architecture, threat model, runbooks                      |

## Dev vs prod modes

- **Dev (default after bootstrap):** `HELM_SERVER__INSECURE=true`. gRPC over plain HTTP/2; the server identifies devices by `x-helm-tenant` + `x-helm-hostname` metadata. Trivial for `fake-fleet` and CI.
- **Prod:** unset `HELM_SERVER__INSECURE`. mTLS required. Devices enrolled with one-time tokens (`helmctl enroll --tenant <slug>`).

## Useful commands

```bash
# Apply migrations only
cargo run -p helm-cli -- migrate

# Generate a real enrollment token (prints to stdout)
cargo run -p helm-cli -- enroll --tenant dev --hostname my-pi

# Spawn the full stack in Docker (server + dashboard + postgres)
docker compose -f deploy/compose/docker-compose.yml --profile full up
```

## API docs

Once the server is running, browse the interactive API spec at
[`http://localhost:8080/docs`](http://localhost:8080/docs). Raw OpenAPI JSON
lives at `/api-doc/openapi.json`. The spec is generated from `utoipa`
annotations on the handlers — there's no separate spec file to drift.

To try an endpoint:

1. Hit `POST /api/v1/auth/login` with `{"email":"admin@helm.local","password":"admin"}` to grab a JWT.
2. Click **Authorize** at the top of `/docs` and paste `Bearer <token>`.
3. Every other endpoint is now callable from the UI.

## Contributing

PRs welcome. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for branch strategy, commit conventions, and the pre-PR checklist. Be kind — we follow the [Contributor Covenant](CODE_OF_CONDUCT.md).

Security issues: please don't open public issues — see [`SECURITY.md`](SECURITY.md).

## License

AGPL-3.0-or-later. See [`LICENSE`](LICENSE) for the full text. Design rationale lives in [`docs/architecture/overview.md`](docs/architecture/overview.md) and ADRs under [`docs/adr/`](docs/adr/).
