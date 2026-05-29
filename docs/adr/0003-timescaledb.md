# ADR-0003: TimescaleDB for metrics, in the same cluster as relational data

**Status:** Accepted
**Date:** 2026-05-15

## Context

We need a time-series store for device metrics (high write, mostly-recent reads, downsampling). We also have relational data (tenants, devices, commands, audit) that must JOIN cleanly.

## Decision

Use **TimescaleDB on PostgreSQL 16** in a single cluster, with three schemas:

- `helm` — relational
- `helm_metrics` — hypertables + continuous aggregates
- `helm_internal` — outbox / job state

## Alternatives considered

| Option     | Why not                                                                           |
| ---------- | --------------------------------------------------------------------------------- |
| InfluxDB   | Separate tooling; cannot JOIN with relational rows                                |
| ClickHouse | Excellent for analytics but inserts are batch-oriented; overkill at <100k devices |
| Prometheus | Pull-based, doesn't fit intermittent edge connectivity                            |

## Consequences

- Operational simplicity wins: one DB, one backup story, one set of credentials.
- If we exceed ~1M points/s, we will split: `helm_metrics` → ClickHouse (ADR to follow); `helm` stays on Postgres.
- Continuous aggregates give us cheap 1m / 5m / 1h rollups for dashboard queries.
- Retention: 30 days raw, 1 year at 1h aggregates.
