#!/usr/bin/env pwsh
# Helm - one-shot dev setup.
# Prerequisites: Rust 1.95+, Node 20+, Docker Desktop.

$ErrorActionPreference = "Stop"

function Have($cmd) {
  return [bool](Get-Command $cmd -ErrorAction SilentlyContinue)
}

Write-Host '-> Checking prerequisites...'
if (-not (Have 'cargo')) { throw 'Rust not found. Install: https://rustup.rs' }
if (-not (Have 'node')) { throw 'Node not found. Install Node 20+: https://nodejs.org' }
if (-not (Have 'docker')) { throw 'Docker not found. Install Docker Desktop.' }

if (-not (Have 'pnpm')) {
  Write-Host '-> Enabling pnpm via corepack...'
  corepack enable
}

# Point git at the repo's hooks (fast fmt/secret-scan on commit; full
# lint+test on push). No-op outside a work tree.
$isWorkTree = git rev-parse --is-inside-work-tree 2>$null
if ($isWorkTree -eq 'true') {
  Write-Host '-> Installing git hooks (core.hooksPath=.githooks)...'
  git config core.hooksPath .githooks
}

Write-Host '-> Starting Postgres (Docker)...'
docker compose -f deploy/compose/docker-compose.yml up -d postgres | Out-Null

Write-Host '-> Building helmctl (first build may take a few minutes)...'
cargo build -p helm-cli --release

Write-Host '-> Bootstrapping (migrations, CA, secrets, seed admin)...'
& "./target/release/helmctl" bootstrap

Write-Host '-> Installing dashboard deps...'
pnpm install --silent

Write-Host ""
Write-Host 'OK. Ready. Run in two terminals:' -ForegroundColor Green
Write-Host '   1)  cargo run -p helm-server'
Write-Host '   2)  pnpm --filter dashboard dev'
Write-Host ""
Write-Host 'Then open http://localhost:5173 - login: admin@helm.local / admin'
Write-Host 'To add fake devices:  cargo run -p helm-cli -- fake-fleet --count 10'
