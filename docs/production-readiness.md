# Helm — 1.0 Production-Readiness Gate

> The go-live checklist: the **final steps to production**. Every item links back
> to [`roadmap.md`](roadmap.md) (the source of truth) or is flagged **[new gate]**
> where it's a release condition the roadmap doesn't track as a code task.
>
> **Target:** 1.0 — *deployable for a small org (≤ 500 devices), on-call runbook,
> DR drilled, threat model reviewed externally.*
>
> **Status legend:** ✅ done · ⏳ in progress / partial · 🟥 not started.
> **Gate:** 🚪 blocking (1.0 cannot ship without it) · ◽ non-blocking (target, not a stop).

---

## How to read this

This is not a second backlog. It's the **subset of work that constitutes the 1.0
release gate**, organized by operational concern rather than by code area. When an
item is done, the proof (test, runbook, endpoint) is named. When it's open, it
points at the roadmap line that tracks it.

A 1.0 release requires **every 🚪 item ✅**. ◽ items are strong targets but won't
hold the release.

---

## 1. Security 🔐

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| mTLS gRPC transport (CA-signed client cert = identity) | ✅ | 🚪 | In-process handshake test (accepts enrolled, rejects no-cert). |
| Ed25519-signed commands + compile-time allow-list | ✅ | 🚪 | One canonical byte layout in `helm_core::protocol`. |
| `RotateCert` auto-rotation (~7d before expiry) | ✅ | 🚪 | Handler + e2e mTLS rebind tests. |
| Append-only audit log (per-tenant SHA-256 chain) | ✅ | 🚪 | DB triggers; `helm_app` UPDATE/DELETE revoked. |
| Gitleaks (pre-commit hook + CI job) | ✅ | 🚪 | Authoritative `gitleaks-action` on every push/PR. |
| **External threat-model review** (1 person outside project) | 🟥 | 🚪 | roadmap → Security. The 1.0 definition-of-done condition. |
| Server-cert SAN config + renewal story (`bootstrap` hardcodes localhost) | 🟥 | 🚪 | roadmap → Server. Real deploys must re-issue the leaf for their host. |
| CRL / revocation endpoint (`/ca/crl.pem`) | 🟥 | ◽ | roadmap → Security. Revocation is a DB flag today; defense-in-depth. |
| cosign-signed agent binaries | 🟥 | 🚪 | roadmap → Security / CI. Supply-chain integrity for `update_agent`. |
| SBOM in the release pipeline | 🟥 | ◽ | roadmap → CI. |
| Scheduled `cargo audit` + `pnpm audit` (monthly) | 🟥 | ◽ | roadmap → CI. |
| Remove `BYPASSRLS` dev stopgap (see Multi-tenancy) | 🟥 | 🚪 | Tenant-isolation hole if it ships. Risk R7. |

## 2. Observability 📈

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| Prometheus `/metrics` (counters + DB gauges + latency histograms) | ✅ | 🚪 | `crate::metrics`; pure renderer unit-tested, `gather()` DB-tested. |
| OpenTelemetry tracing — server (HTTP + gRPC spans, OTLP exporter, off by default) | ✅ | 🚪 | ADR-0007; inbound `traceparent` join. |
| Agent-side `traceparent` injection (true end-to-end traces) | 🟥 | ◽ | roadmap → "Next up". Closes dashboard→server→Pi trace loop. |
| Dashboard `traceparent` injection | 🟥 | ◽ | Pairs with the agent side. |

## 3. Reliability & performance ⚙️

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| Graceful shutdown on SIGTERM/SIGINT (drains streams) | ✅ | 🚪 | `CancellationToken` in `AppState`; integration test drives a stream across shutdown. |
| Per-device gRPC ingestion rate limiting | ✅ | 🚪 | Token bucket keyed by device id/hostname → `RESOURCE_EXHAUSTED`. |
| Prompt WS disconnect detection (10s ping + 25s watchdog) | ✅ | ◽ | _User-reported; fixed._ |
| Density toggle actually changes row rhythm | 🟥 | ◽ | roadmap → Frontend. `--row-*` tokens unused by the custom ARIA grids. _User-reported._ |
| Real network counters (`collector/network.rs` is a stub) | 🟥 | ◽ | roadmap → Agent. |
| Heartbeat echoing `cert_expires_at` (sanity) | 🟥 | ◽ | roadmap → Agent / Protocol. |
| **Load-test numbers** (`docs/performance.md`) | 🟥 | 🚪 | roadmap → Docs. Establishes the ≤500-device claim + WS fan-out limit. |
| WS fan-out scaling decision (Redis pub/sub vs accept limit) | 🟥 | ◽ | Risk R2; informed by the load test. |

## 4. Multi-tenancy 🏢

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| `helm.user_tenants` join table + JWT re-issue | 🟥 | 🚪 | roadmap → Server. Unblocks the tenant switcher. |
| Per-request `SET LOCAL helm.current_tenant_id` GUC | 🟥 | 🚪 | roadmap → Server. Lets us remove `BYPASSRLS`. |
| Tenant switcher UI (`/tenants/me` is read-only today) | 🟥 | ◽ | roadmap → Frontend. |
| ADR-0006: final multi-tenant decision (keep RLS?) | 🟥 | 🚪 | roadmap → Docs. Formalizes Open Decision #1. |

## 5. DR / backup 💾

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| `docs/runbooks/db-restore.md` (starting point) | ✅ | ◽ | Exists. |
| `docs/runbooks/backup.md` (pgBackRest + monthly drill) | 🟥 | 🚪 | roadmap → Docs. |
| **Drilled restore** (run it once, time the RTO) | 🟥 | 🚪 | The 1.0 "DR drilled" condition. KPI: completes within documented RTO. |
| Audit-chain re-keying procedure (first prod mismatch) | 🟥 | ◽ | Risk R1. |

## 6. CI / release engineering 🚢

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| Rust + dashboard + integration (pg16/17) + e2e + gitleaks CI | ✅ | 🚪 | `.github/workflows/ci.yml`. |
| Git hooks (pre-commit + pre-push) via `core.hooksPath` | ✅ | ◽ | Auto-installed by bootstrap. |
| GitHub branch protection (require PR + 1 review + CI green) | 🟥 | 🚪 | roadmap → CI. EA-tagged; a GitHub setting, not code. |
| Multi-arch server image (amd64 + arm64) | 🟥 | 🚪 | roadmap → CI. Pis are arm64. |
| Release workflow + cosign on agent binaries | 🟥 | 🚪 | roadmap → CI / Security. Pairs with cosign verify in `update_agent`. |
| Weekly (non-blocking) mutation testing | 🟥 | ◽ | roadmap → CI. Already runs locally. |
| Visual regression (Playwright screenshots) | 🟥 | ◽ | roadmap → CI. |

## 7. `update_agent` finalization 🔄

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| End-to-end built (store → download RPC → apply → rollback guard → dispatch → UI) | ✅ | 🚪 | ADR-0005; slices 1–4b done. |
| **Live swap + rollback validated on a real Pi** | 🟥 | 🚪 | roadmap → Agent. Swap/guard are Linux/systemd — must be exercised on hardware. |
| Bulk fleet-rollout UI | 🟥 | ◽ | Nice-to-have follow-up. |

## 8. Docs & runbooks 📚

| Item | Status | Gate | Notes / proof |
|---|---|---|---|
| `deploy.md`, `first-pi-test.md` | ✅ | 🚪 | Exist. |
| `docs/runbooks/incident.md` (on-call template) | 🟥 | 🚪 | roadmap → Docs. The 1.0 "on-call runbook" condition. |
| `docs/performance.md` (load-test numbers) | 🟥 | 🚪 | See Reliability. |
| ADR-0006 (multi-tenant) | 🟥 | 🚪 | See Multi-tenancy. |

---

## Definition of 1.0 Done — sign-off

1.0 ships when **all 🚪 items above are ✅** and:

- [ ] 3 friends have each onboarded a real Pi end-to-end (EA gate held to 1.0).
- [ ] mTLS enrollment + privileged executor validated on real hardware.
- [ ] `BYPASSRLS` stopgap removed; tenant isolation enforced at the DB layer.
- [ ] External threat-model review complete; findings triaged.
- [ ] DR restore drilled; RTO documented and met.
- [ ] On-call (`incident.md`) + backup (`backup.md`) runbooks written.
- [ ] Load-test numbers published; the ≤500-device claim is evidence-backed.
- [ ] Release pipeline produces multi-arch, cosign-signed, SBOM'd artifacts.
- [ ] CI green on `main`; branch protection enforced.

| Role | Name | Sign-off date |
|---|---|---|
| Lead developer | | |
| Threat-model reviewer (external) | | |

> When every box is checked, tag **`v1.0`**.
