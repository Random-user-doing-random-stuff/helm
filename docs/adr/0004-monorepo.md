# ADR-0004: Monorepo with Cargo + pnpm workspaces

**Status:** Accepted
**Date:** 2026-05-15

## Context

The agent, server, and dashboard share the gRPC schema and the DB schema. Polyrepo would mean coordinating versions across three repos for every protocol change.

## Decision

Single repository. Cargo workspace for Rust crates; pnpm workspace for TS packages; Just as a cross-language task runner.

## Consequences

- Atomic commits across server + agent + dashboard.
- One CI pipeline; clear matrix of what to build per change.
- Tooling becomes more involved (e.g., agent cross-compile lives next to server build).
- We commit to discipline on coupling: domain logic must not leak between crates without an explicit API.
