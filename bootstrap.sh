#!/usr/bin/env bash
# Helm — one-shot dev setup.
# Prerequisites: Rust 1.85+, Node 20+, Docker.

set -euo pipefail

have() { command -v "$1" >/dev/null 2>&1; }

echo "→ Checking prerequisites…"
have cargo  || { echo "Rust not found. Install: https://rustup.rs"; exit 1; }
have node   || { echo "Node not found. Install Node 20+: https://nodejs.org"; exit 1; }
have docker || { echo "Docker not found."; exit 1; }

if ! have pnpm; then
  echo "→ Enabling pnpm via corepack…"
  corepack enable
fi

# Point git at the repo's hooks (fast fmt/secret-scan on commit; full
# lint+test on push). No-op outside a work tree (e.g. tarball builds).
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "→ Installing git hooks (core.hooksPath=.githooks)…"
  git config core.hooksPath .githooks
fi

echo "→ Starting Postgres (Docker)…"
docker compose -f deploy/compose/docker-compose.yml up -d postgres >/dev/null

echo "→ Building helmctl (first build may take a few minutes)…"
cargo build -p helm-cli --release

echo "→ Bootstrapping (migrations, CA, secrets, seed admin)…"
./target/release/helmctl bootstrap

echo "→ Installing dashboard deps…"
pnpm install --silent

cat <<EOF

✅ Ready. Run in two terminals:
   1)  cargo run -p helm-server
   2)  pnpm --filter dashboard dev

Then open http://localhost:5173 — login: admin@helm.local / admin
To add fake devices:  cargo run -p helm-cli -- fake-fleet --count 10
EOF
