# `db/` — PostgreSQL + TimescaleDB schema

Single source of truth for the relational and time-series schema.

## Layout

- `migrations/` — sqlx-compatible `NNNN_name.{up,down}.sql` files, forward-only in prod.
- `seeds/` — dev fixtures (not run in prod).
- `functions/` — idempotent function/trigger definitions for documentation.

## Apply

```bash
just db-migrate
```

## Rules

- **Forward-only in production.** `.down.sql` exists for dev rollback only.
- **Drop columns in 2 releases.** First release: stop reading the column. Second release: `DROP COLUMN`.
- **Hash chain on `audit_log` is sacred.** Never `UPDATE` or `DELETE` rows. Triggers enforce this.
- **`tenant_id` is mandatory** on all tenant-scoped tables. RLS (migration 0011) is defense-in-depth.

## Migration order

| #    | File               | Purpose                                          |
| ---- | ------------------ | ------------------------------------------------ |
| 0001 | init               | schemas, extensions, enums, shared functions     |
| 0002 | tenants_users      | tenants, users, sessions, api_tokens             |
| 0003 | devices            | devices, enrollment_tokens, device_certificates  |
| 0004 | commands           | commands, scripts                                |
| 0005 | alerts             | alert_rules, alerts                              |
| 0006 | audit              | audit_log with hash chain                        |
| 0007 | metrics_hypertable | TimescaleDB hypertable + compression + retention |
| 0008 | metrics_aggregates | continuous aggregates 1m / 5m / 1h               |
| 0009 | events             | non-metric event stream                          |
| 0010 | internal           | command_outbox, heartbeats, job locks            |
| 0011 | rls_policies       | row-level security                               |
| 0012 | roles_grants       | application roles + grants                       |
