# ADR-0002: gRPC bi-directional streaming for agent ↔ server

**Status:** Accepted
**Date:** 2026-05-15

## Context

The agent must (a) push telemetry continuously, (b) receive commands without polling, (c) traverse NAT/firewall, (d) authenticate strongly.

## Decision

Use gRPC over HTTP/2 with bi-directional streaming, secured by mTLS. Fallback transport (HTTP/1.1 long-poll) reserved for restricted networks.

## Alternatives considered

| Option              | Why not                                                    |
| ------------------- | ---------------------------------------------------------- |
| MQTT                | Broker becomes SPOF; request/reply for commands is awkward |
| HTTP long-poll only | Higher latency, more connections, no native push           |
| QUIC custom         | Server-side Rust QUIC tooling not mature enough yet        |

## Consequences

- Single canonical `AgentService.Stream` RPC.
- `helm-proto` is the source of truth; both Rust and TS clients generated from it.
- Devices behind HTTP/2-blocking proxies require explicit fallback config — documented in `docs/runbooks/`.
