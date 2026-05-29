# Optional convenience runner. Not required — every recipe is a short
# wrapper around `cargo` / `pnpm` / `docker compose` you can invoke directly.

set windows-shell := ["pwsh", "-NoLogo", "-Command"]

default:
    @just --list

# ── Setup ─────────────────────────────────────────────────────────────

# Full one-shot setup. Equivalent to running ./bootstrap.sh or .\bootstrap.ps1
setup:
    docker compose -f deploy/compose/docker-compose.yml up -d postgres
    cargo build -p helm-cli --release
    ./target/release/helmctl bootstrap
    pnpm install

# Install the repo's git hooks (fmt + secret-scan on commit, lint + test on push).
hooks:
    git config core.hooksPath .githooks
    @echo "Hooks installed. Bypass once with --no-verify or HELM_SKIP_HOOKS=1."

# ── Dev ───────────────────────────────────────────────────────────────

server:
    cargo run -p helm-server

dashboard:
    pnpm --filter dashboard dev

fake-fleet count="10":
    cargo run -p helm-cli -- fake-fleet --count {{count}}

# ── DB ────────────────────────────────────────────────────────────────

db-up:
    docker compose -f deploy/compose/docker-compose.yml up -d postgres

db-down:
    docker compose -f deploy/compose/docker-compose.yml down

db-migrate:
    cargo run -p helm-cli -- migrate

# ── Build ─────────────────────────────────────────────────────────────

build-agent target="aarch64-unknown-linux-musl":
    cargo build -p helm-agent --profile release-agent --target {{target}}

build-server:
    cargo build -p helm-server --release

build-cli:
    cargo build -p helm-cli --release

build-dashboard:
    pnpm --filter dashboard build

# ── Test ──────────────────────────────────────────────────────────────

test:
    cargo test --workspace
    pnpm --filter dashboard test

# ── Lint ──────────────────────────────────────────────────────────────

lint:
    cargo clippy --workspace --all-targets -- -D warnings
    cargo fmt --check
    pnpm --filter dashboard lint

fix:
    cargo clippy --fix --workspace --allow-dirty --allow-staged
    cargo fmt
    pnpm --filter dashboard format
