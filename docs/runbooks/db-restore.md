# Runbook — Restore the Helm database from backup

**When to use:** corruption, accidental drop, region failover.
**Estimated time:** 15–60 min depending on size.
**Owner:** Platform on-call.

## Pre-flight

1. Identify the failure: is it data loss, corruption, or full-cluster outage?
2. Stop `helm-server` (agents will buffer; no data loss while it's down).
3. Confirm latest backup integrity: `pgbackrest info --stanza=helm`.

## Restore

```bash
# 1. Stop everything pointing at the DB
systemctl stop helm-server

# 2. Restore
pgbackrest restore --stanza=helm --type=time --target="2026-05-15 09:30:00"

# 3. Start postgres
systemctl start postgresql

# 4. Verify
psql -U helm_app -d helm -c "SELECT count(*) FROM helm.devices;"
psql -U helm_app -d helm -c "SELECT max(ts) FROM helm_metrics.metrics;"
```

## Post-restore

1. Start `helm-server`. Agents will reconnect within ~30s.
2. Drain command outbox carefully — some commands may have been mid-flight; cancel any that are pre-restore.
3. Notify operators that any metrics from the gap window are lost (agents will replay their local buffers).
4. Write incident report; file in `docs/incidents/`.

## Drill cadence

Restore drill is mandatory **monthly**. Schedule on the first Wednesday at 14:00. Block 2h on the on-call calendar.
