# ADR-0005: Over-the-air agent updates (`update_agent`)

**Status:** Accepted
**Date:** 2026-06-01

## Context

Updating an agent today means SSHing to each device, pulling, and recompiling.
We want an operator to push a new agent build from the dashboard and have every
selected device download it, swap in place, restart, and reconnect — with a
safety net if the new build is broken.

This is the most security-sensitive feature in Helm: by design it executes
operator-supplied code on every device. The design has to make a compromised
*download path* or *binary store* insufficient on its own to run arbitrary code
on the fleet — the trust root must be the same Ed25519 key that already signs
commands.

Two forks were decided up front (see the roadmap "open decisions"):

- **Delivery: server-hosted.** The Helm server stores binaries and serves them
  over the existing authenticated gRPC channel. The fleet's server is often not
  internet-facing (Tailscale-only), so GitHub Releases / S3 are a poor fit and
  add an external dependency. Object storage is deferred until scale demands it.
- **Rollback: health-confirmed auto-rollback.** Keep the previous binary; after
  swap + restart the new agent must confirm a healthy server connection within a
  window, or a detached guard restores the previous binary and restarts. A/B
  partitions are overkill for a systemd service on a Pi.

## Decision

### Binary store (server)

- New table `helm.agent_binaries` (migration 0016): `version`, `arch` (Rust
  target triple, e.g. `aarch64-unknown-linux-gnu`), `sha256`, `size_bytes`,
  `signature` (Ed25519 over the canonical manifest), `uploaded_by`,
  `created_at`. `UNIQUE (version, arch)`.
- Bytes live **on disk** under `agent_binaries_dir` (default
  `/var/lib/helm/agent-binaries`), content-addressed by sha256 — not in Postgres
  (10–20 MB rows bloat backups). The DB row is the metadata source of truth.
- Upload via `helmctl agent-release push --version X --arch T --bin ./path`,
  which: computes sha256 + size, **signs the canonical manifest with the
  command-signing key** (helmctl already has disk access to it), stores the file,
  and inserts the row. `helmctl agent-release list` shows what's available.

### Manifest & trust

- `helm_core::protocol::canonical_manifest_bytes(version, arch, sha256, size)` —
  a single byte layout both signer and verifier import (mirrors
  `canonical_command_bytes`), so they can't drift.
- The agent already receives the command-signing **verifying key** in `HelloAck`.
  Two independent signatures must both hold before a swap:
  1. the **command** signature (existing) — "an authorized operator told me to
     update", and
  2. the **manifest** signature — "these exact bytes are a genuine Helm release".
  A compromised download channel or a swapped file on disk fails (2); a spoofed
  command fails (1). The signing key on the server is the single trust root,
  same as command dispatch (documented in the threat model).

### Triggering (dashboard → command)

- Reuses the existing `update_agent` command kind. Payload rides the opaque
  `payload_json` (like `run_script`, so no `.proto` change for the command):
  `{ version, arch, sha256, size, signature }`. The server fills it from the
  `agent_binaries` row matching the **device's advertised arch**.
- Agents advertise `arch` in `Hello` (added field); the server stores it on the
  device row so the dashboard only offers builds that match, and bulk dispatch
  picks the right binary per device.

### Download (agent ← server)

- New **server-streaming** RPC `FetchAgentBinary(version, arch) → stream
  AgentBinaryChunk` over the authenticated mTLS channel (reuses the device's
  cert identity; no second credential, works over Tailscale). Chunked so a
  20 MB binary doesn't buffer as one message.

### Apply + rollback (agent, Linux/systemd)

1. Verify the command signature (existing path) and parse the payload.
2. No-op if already running `version` (idempotent acks).
3. `FetchAgentBinary`, assemble, verify **size + sha256 + manifest signature**.
   Reject anything that doesn't match.
4. Resolve the running binary via `current_exe()`. Write the new bytes to a temp
   file in the same directory, `chmod +x`.
5. Back up current → `<exe>.prev`; atomically `rename` temp → `<exe>`. Write an
   update marker `{ new_version, prev_path, deadline }`.
6. Spawn a **detached rollback guard** (the still-running old process, re-exec'd
   as `helm-agent rollback-guard …` via `setsid` so it survives the restart),
   then exit 0 so systemd (`Restart=always`) starts the new binary.
7. On startup the new agent sees the marker, connects, and on the first healthy
   `HelloAck` **confirms** (deletes the marker) and the server writes an
   `agent_updated` audit row (agent-driven, no human actor — like `cert_rotated`).
8. The guard sleeps until `deadline`; if the marker still exists (not confirmed),
   it restores `<exe>.prev`, restarts the service, and exits. Because the guard
   is the *old* process it doesn't depend on the new binary booting.

Non-Linux (dev) builds simulate the swap, like `reboot`/`shutdown` do.

### Audit & state

- `agent_updated` added to the `audit_action` enum (migration 0016).
- Device row already tracks `agent_version` (sent in `Hello`); the dashboard
  surfaces current vs. available and offers the update.

## Consequences

- **Trust root stays the Ed25519 signing key** — no new key material, no new
  trust anchor. Compromise scope is unchanged from command dispatch.
- Works fully offline of the internet (server-hosted over Tailscale).
- Rollback survives a binary that won't boot or won't connect, without A/B
  partitions — but it is **Linux/systemd-specific** (the guard + `systemctl
  restart`). Other init systems are out of scope for now.
- The server becomes a binary host: needs a writable `agent_binaries_dir` and it
  must be in backups. Disk-backed (not DB) keeps Postgres lean.
- New proto surface: `FetchAgentBinary` RPC + an `arch` field in `Hello`. Both
  are additive (N-2 compatibility holds; older agents simply never call it).

## Implementation slices (each its own PR)

1. **Server store**: migration 0016 + `helm_core::canonical_manifest_bytes` +
   `storage::agent_binaries` + `helmctl agent-release push/list`.
2. **Download**: `FetchAgentBinary` RPC + server streaming handler.
3. **Agent apply + rollback**: fetch/verify/swap, the marker, the rollback guard,
   confirm-on-connect; `arch` in `Hello`.
4. **Dashboard**: per-device + bulk "Update agent" with version picker, gated by
   `typeToConfirm` for the fleet-wide case.

## Alternatives considered

- **GitHub Releases / S3 delivery** — rejected: external dependency at odds with
  the Tailscale-only, self-hosted model. Revisit S3 only at multi-region scale.
- **Unsigned binaries protected only by the command signature** — rejected: the
  second (manifest) signature means a tampered file at rest is also caught, for a
  few lines of code.
- **A/B partitions** — rejected: heavyweight and OS-image-shaped; we update a
  single systemd-managed binary.
- **HTTP download endpoint** — rejected: the agent only holds a gRPC/mTLS client;
  a streaming RPC reuses that identity instead of bolting client-cert auth onto
  the axum server.
