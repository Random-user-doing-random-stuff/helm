# Helm — Architecture Overview

## Components

```text
┌──────────────────────────────────────────────────────────────────┐
│                       EDGE (N devices)                            │
│  Rust agent — collector + SQLite buffer + gRPC client + exec     │
└────────────────────────┬─────────────────────────────────────────┘
                         │ mTLS, bi-directional gRPC streaming
                         ▼
┌──────────────────────────────────────────────────────────────────┐
│                    SERVIDOR CENTRAL                               │
│  helm-server (Rust):                                              │
│    • tonic gRPC ingestion (helm.v1.AgentService)                 │
│    • axum HTTP + WebSocket API                                   │
│    • internal CA (rcgen) for device certs                        │
│    • Ed25519 command signer                                      │
│    • tokio::broadcast bus for fan-out                            │
│                                                                   │
│  PostgreSQL 16 + TimescaleDB                                     │
│    • helm.*           (relational)                                │
│    • helm_metrics.*   (hypertables, continuous aggregates)        │
│    • helm_internal.*  (outbox, heartbeats, locks)                 │
└────────────────────────┬─────────────────────────────────────────┘
                         │ HTTP + WS
                         ▼
┌──────────────────────────────────────────────────────────────────┐
│  SvelteKit dashboard                                              │
└──────────────────────────────────────────────────────────────────┘
```

## Data flow — happy path

1. Operator runs `helmctl enroll --tenant acme` → server inserts enrollment_token (hashed).
2. Device runs `helm-agent` with the token → calls `AgentService.Enroll` (gRPC, server-cert-only TLS).
3. Server validates token, signs the agent's CSR, returns cert + CA bundle.
4. Agent opens `AgentService.Stream` over mTLS with the new cert.
5. Agent sends `Hello { last_metric_seq_sent }`. Server responds with `HelloAck`.
6. Agent samples every N seconds → `MetricSample` on the stream.
7. Server batches inserts into `helm_metrics.metrics`, publishes `Event::MetricSample` on the bus.
8. Dashboard WebSocket clients receive the event, update charts.

## Resilience

| Failure              | Behavior                                                                                           |
| -------------------- | -------------------------------------------------------------------------------------------------- |
| Agent loses network  | Buffer in SQLite WAL; reconnect with exponential backoff; replay from `last_acked_seq`             |
| Server restarts      | Agent reconnects; negotiates `last_acked_seq` again — no duplicates due to PK (device_id, ts, seq) |
| Database unavailable | Server returns 503; agent buffers locally (the system gracefully degrades)                         |
| Cert expires         | Agent rotates 7 days before; alerts emitted server-side                                            |

## Security boundaries

- Agent ↔ Server: mTLS, certs issued by internal CA.
- Browser ↔ Server: TLS at the edge LB; JWT bearer; RBAC enforced in middleware; RLS as defense-in-depth.
- Commands: Ed25519-signed by server; agent allow-list compiled in binary; custom scripts only by hash already on disk.
- Audit log: append-only with SHA-256 hash chain per tenant.

## Cross-references

- ADRs in `docs/adr/`
- Schema in `db/migrations/`
- Protocol in `proto/helm/v1/`
- Component docs (UI) in design system spec
