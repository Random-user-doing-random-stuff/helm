# ADR-0001: Rust for the edge agent

**Status:** Accepted
**Date:** 2026-05-15

## Context

Devices target Raspberry Pi-class hardware running production workloads. The agent must consume negligible CPU/RAM and not GC-pause or panic into the host workload.

## Decision

Implement the agent in Rust (stable, edition 2021).

## Options considered

### Rust

- Pros: zero-cost abstractions, no GC, predictable footprint, mature async (tokio), strong cross-compilation (musl), `sysinfo` crate covers Linux probes well.
- Cons: longer ramp-up; cross-compile for armv7 / aarch64 requires `cross` setup.

### Go

- Pros: simpler tooling, easy static binaries.
- Cons: GC pauses (rare but real), larger binaries, mediocre embedded story.

### C/C++

- Pros: ubiquitous on embedded, smallest binaries.
- Cons: memory-safety hazards on a network-exposed binary; team productivity worse.

## Consequences

- All three target tiers (`x86_64-linux-gnu`, `aarch64-unknown-linux-musl`, `armv7-unknown-linux-musleabihf`) must be CI-tested.
- Allow-listed command executor is compiled in — agent updates require redeploy. Acceptable trade-off for security.
