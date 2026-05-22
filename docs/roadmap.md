# Helm — Roadmap

> **What's left, in priority order, with honest effort estimates and explicit
> trade-offs.** This document is opinionated: items I'd cut or defer are
> called out. If you disagree with the sequencing, change it here first
> rather than diverging silently.

---

## What "done" means

Helm is feature-rich for a pre-1.0 platform, but "done" depends on what
you're shipping for. Four definitions, each with concrete tests:

| Milestone | Definition of done | Approximate scope |
| --- | --- | --- |
| **Early access (EA)** | A small group of friends can each enroll a real Raspberry Pi, see metrics live, dispatch commands, and receive alerts based on rules they configure. Nothing is hand-edited in SQL to make it work. | 2–3 weeks focused |
| **1.0** | Helm is operationally deployable for a small organization (≤ 500 devices, single region, ≤ 10 admins). On-call playbook exists. Disaster recovery has been drilled. Threat model reviewed externally. | 6–10 weeks past EA |
| **1.5** | Operable at scale (10k devices/tenant), HA database, multi-region capable. Anomaly detection baseline per device. | 2–3 months past 1.0 |
| **2.0+** | Ecosystem — mobile, marketplace, white-label. Aspirational; reconsider when you have real users asking. | indefinite |

The honest read: **EA is achievable in a focused month of weekends**. 1.0 is
real work, probably 2–3 months part-time. Past that, more depends on
whether anyone besides friends adopts it.

Effort tags below use:

- **S** — 1–2 days
- **M** — 3–7 days
- **L** — 2–3 weeks
- **XL** — a month or more

Risk tags: **low / med / high**.

---

## Where we are right now

See [`docs/handoff.md`](handoff.md) for the full snapshot. In short:

- ✅ End-to-end working: login, fleet overview with live metrics, device detail with charts + commands, themes, design system, `/dev/gallery`, `/docs` (Swagger).
- ✅ Test pyramid in place: 54 Rust unit + 109 vitest + 6 integration (pg16 / pg17 matrix) + 7 Playwright e2e + proptest + mutation tests on the alert engine.
- ⚠️ Working but lightly tested on real hardware: agent enrollment, real metric collection, command executor on Linux.
- 🟥 Stubbed: alert rules CRUD UI, bulk commands, TOTP enrollment UI, cert rotation, `update_agent`, `run_script`.

Tests are green on `main`; CI is green on `act`. The scaffold is **load-bearing**, not demo-grade.

---

## Phase 1 — Early Access (EA)

**Goal:** three friends can each plug in a Pi and use Helm for real, with no SQL hand-editing or shell-into-server. Anything that requires admin to bypass the UI is a bug.

### Critical path (must ship to declare EA)

1. **Alert rules CRUD UI** — **M** — low risk
   - `/settings/alerts` page: list rules, create form, edit, enable/disable, delete.
   - Backend: REST endpoints under `/api/v1/alert-rules` (handlers already half-shaped in `storage::alerts`). Add `create/update/delete/list_rules` to `storage::alerts`.
   - The engine already reloads rules every 30s, so no engine change.
   - **DoD:** a friend can write a rule "cpu > 80 for 60s" via UI, see it fire on a synthetic spike.

2. **Real agent enrollment end-to-end test** — **M** — low risk
   - `tests/enrollment.rs` at workspace level: spawn server + agent in tokio tasks, agent enrolls with a fresh token, server persists device row, agent connects, streams metrics, server records them.
   - This is the least-tested critical path and the most-load-bearing one.
   - **DoD:** the test runs in CI, reliably, in under 30s.

3. **TOTP enrollment UI** — **M** — low risk
   - `/settings/security` page. QR code via `totp-rs::TOTP::get_qr_base64()`, "verify first code" before flipping `totp_enabled`.
   - Login flow already supports TOTP; we just lack the way to set one up.
   - **DoD:** an admin can enable TOTP from the UI, scan with an app, log in afterwards.

4. **Operational deploy guide** — **S** — low risk
   - `docs/runbooks/deploy.md`: how to point Helm at a real Postgres (not the docker-compose one), provision the CA, generate the first enrollment token, install the agent on a Pi (incl. systemd unit), iptables / WireGuard / Tailscale considerations.
   - **DoD:** a friend, working from this guide alone, gets a Pi reporting to a remote Helm instance in under an hour.

5. **Bulk command dispatch** — **S** — low risk
   - Multi-select in the fleet table (shift+click); floating action bar with Reboot / Update / Run Script.
   - Server-side: loop the existing single-device endpoint. No new API.
   - **DoD:** select 5 devices, dispatch reboot, ConfirmDialog with typed hostname-list, see 5 commands queued.

### Should ship for EA polish

1. **Per-device command timeline / log view** — **S** — low risk
   - Already have `GET /devices/:id/commands`; the device detail page renders it as a table. Add: filter by status, expand row to show stdout/stderr.

2. **Login redirect after auth** — **S** — low risk
   - Currently always goes to `/`. Should restore the originally-requested URL.

3. **Loading skeletons** — **S** — low risk
   - Replace `<Spinner>` blockers with skeleton rows on the fleet table and device detail. Reduces perceived latency on slow connections.

4. **404 / 500 pages** — **S** — low risk
   - Custom SvelteKit `+error.svelte` pages using `<EmptyState>`.

### Defer to 1.0

- `update_agent`, `run_script`, cert rotation. The `helm.alert_rules` row format is sufficient for ad-hoc rules; bulk update/migrations of those rules is a 1.0 concern.

### EA exit criteria

- [ ] Three real Pis (mine + 2 friends) reporting to a single Helm instance for 7 days continuously.
- [ ] Each friend has set up TOTP, created at least one alert rule, and dispatched a command.
- [ ] No SQL hand-edits required to recover from any observed failure.

**Estimate:** 2–3 weeks focused (~50–70 hours).

---

## Phase 2 — 1.0 ("trustworthy")

**Goal:** Helm is deployable for a small organization. We trust it; an external reviewer trusts it. The threat model has been picked at.

### Critical for 1.0

1. **`update_agent` with A/B partition + rollback** — **L** — high risk
   - Design: agent has two install slots. On `update_agent`, download signed binary into the *inactive* slot, swap symlink, mark slot as "trying", reboot/restart. On next successful handshake with server, slot is "confirmed". If no handshake within timeout, bootloader reverts.
   - Server: store the binary fingerprints for each agent version, serve via signed URL.
   - This is the single biggest piece of work in 1.0. **Write an ADR first.**
   - **DoD:** mass-update 100 fake-fleet agents, simulate one crashing-after-update, watch it auto-revert.

2. **Cert rotation** — **M** — med risk
   - Agent: background task that, when `cert_expires_at - now < 7 days`, calls a new `RotateCert` RPC with a fresh CSR. Server signs and returns. Agent atomically swaps cert.
   - Server: `RotateCert` reuses existing `Ca::sign_csr`, inserts into `helm.device_certificates`, marks old fingerprint revoked.
   - **DoD:** synthetic test: agent's cert is set to expire in 1 hour, watch rotation happen automatically.

3. **`run_script` with pre-provisioned hash matching** — **M** — med risk
   - Agent: maintains an inventory of `/etc/fleet/scripts/*.sh` with their SHA-256. Server's `run_script` command includes `script_hash` only. Agent matches hash → executes; no match → rejects with "unknown script".
   - Server: `helm.scripts` table is already there; add CRUD UI for it.
   - **DoD:** create a script in UI, push it via Ansible to all devices, dispatch with `run_script`, see expected output.

4. **Proper multi-tenant separation** — **M** — med risk
   - Currently the dev tenant is the only one in active use. Need: tenant signup flow, per-tenant settings, admin can switch tenants if member of multiple.
   - RLS policies already exist (migration 0011); enforce in app code by setting `helm.current_tenant_id` GUC on every transaction.
   - **DoD:** integration test that proves tenant A cannot read tenant B's devices, even via crafted requests.

5. **Observability** — **L** — low risk
   - Prometheus metrics export from helm-server: `helm_devices_online{tenant}`, `helm_metrics_ingested_total`, `helm_command_dispatch_seconds_bucket`, `helm_db_query_seconds_bucket`.
   - OpenTelemetry traces for HTTP + gRPC handlers.
   - JSON logs in prod (already supported in `telemetry::init_json`).
   - **DoD:** a Grafana dashboard from the metrics shows live fleet status; a trace shows a slow command end-to-end.

6. **Rate limiting per device** — **S** — low risk
   - A misbehaving agent shouldn't be able to overwhelm ingestion. Use `tower-governor` on the gRPC service, keyed by device-cert fingerprint.
   - **DoD:** synthetic test sends 1000 metrics/s from one device, watches the rate limiter drop the excess.

7. **Backup + restore runbook + drill** — **M** — low risk
   - `docs/runbooks/backup.md`: how to take a base backup of the Helm Postgres (incl. TimescaleDB hypertables), how to restore.
   - Monthly drill: restore to a separate instance, point a probe at it, confirm it answers.
   - **DoD:** a friend, with the runbook and no other help, restores from yesterday's backup in under 30 minutes.

8. **Threat model reviewed externally** — **S** — low risk (but blocking)
   - Ask one person who knows their security stuff to read `docs/architecture/threat-model.md` and the actual code paths around enrollment + command signing + audit chain.
   - File any issues found.
   - **DoD:** at least one external pair of eyes has signed off in writing.

### Strongly recommended for 1.0

1. **Signed agent binaries** — **M** — low risk
   - GitHub Actions release workflow: build agent, sign with cosign, attach to GitHub release. Server's `update_agent` only ships URLs to signed binaries; agent verifies signature before swapping.
   - **DoD:** an unsigned binary is rejected by the agent during update.

2. **CRL endpoint** — **S** — low risk
    - `/ca/crl.pem` served by helm-server. Agents poll daily. Server populates from `helm.device_certificates.revoked_at`.
    - Without this, revocation only works because the *server* rejects revoked certs; an agent who's been pwned doesn't know its own cert was revoked. Defense-in-depth.

3. **Performance benchmarks** — **M** — low risk
    - `tools/load-test/` with k6 + a fake-fleet runner. Targets: 10k metrics/s ingestion, p99 < 50ms; 1k concurrent WebSocket clients.
    - **DoD:** numbers committed to `docs/performance.md`. Regression check in CI (weekly, not gating).

### Defer past 1.0

- HSM-backed signing keys (good idea, premature)
- Multi-region (no one needs this yet)
- ClickHouse migration path (Postgres will be fine to ~1M points/s)

### 1.0 exit criteria

- [ ] All "Critical for 1.0" items shipped.
- [ ] At least one friend's company is using Helm in production-ish (≥ 50 devices, ≥ 30 days).
- [ ] External threat model review complete with no unresolved high-severity issues.
- [ ] Disaster recovery drill performed successfully.

**Estimate:** 6–10 weeks past EA.

---

## Phase 3 — 1.5 ("operable at scale")

**Goal:** 10k devices per tenant. HA database. Multi-region capable.

These are real but only matter if usage grows. **Don't pre-build these.** Each
becomes a clear "we just hit a wall" event.

1. **High-availability database** — **XL** — high risk
   - Patroni or Stolon for Postgres HA. Or migrate to managed (RDS / Aurora / Crunchy Bridge).
   - Trigger: a single-instance outage exceeds your tolerance.

2. **Continuous aggregates as the read path** — **M** — low risk
   - The chart endpoint already reads raw metrics. At higher cardinality, switch to `helm_metrics.metrics_5m` for windows > 1h.
   - Trigger: chart queries start showing in slow query log.

3. **ClickHouse migration path for `helm_metrics`** — **XL** — med risk
   - ADR first. Migration scripts. Keep relational data in Postgres. Cross-store joins via app-level.
   - Trigger: you exceed ~1M points/s sustained.

4. **Anomaly detection baseline per device** — **L** — med risk
   - Statistical baseline (EWMA of weekly seasonality) per device, alert on N-sigma deviation. Lives in `helm-server/src/alerts/anomaly.rs`.
   - Trigger: users complain that threshold-based alerts are noisy.

5. **Cost tracking per tenant** — **M** — low risk
   - Compute storage + ingest cost per tenant, surface in `/settings/billing`. Necessary if you ever want to charge.

6. **Plugin / webhook system** — **L** — med risk
   - Tenants register outbound webhooks for alerts, commands. Idempotent retries.
   - HMAC-signed payloads.

7. **Geographic map view** — **M** — low risk
   - MapLibre + the `location_lat`/`location_lng` columns. Clustering at zoom-out.
   - Won't ship before someone actually has devices at multiple sites.

---

## Phase 4 — 2.0+ / Wishlist

These were mentioned in earlier conversations or are obvious extensions.
**Almost all of them are bad ideas to start without specific user demand.**
Listed here only so they don't reappear as surprises.

- Mobile app (probably PWA is enough)
- White-labeling
- Marketplace for scripts/checks
- BI exports (Looker/Metabase connector)
- Internationalization (i18n) beyond pt-PT (English already there)
- Federated multi-cluster
- Edge-side WASM scripting for custom metrics
- A formal compliance certification (SOC 2 etc.)

If any of these comes up: **ask the requester for the specific problem** before
designing. The default answer is "not yet."

---

## Cross-cutting work (every phase)

Some work doesn't belong to a feature but to ongoing health.

### Documentation

- [ ] **Runbooks** — currently we have `docs/runbooks/db-restore.md` (stub). Need: deploy, backup, on-call, incident response template, dependency-update process.
- [ ] **ADRs** — write one for every architecturally significant decision: `update_agent` design, multi-tenant approach for 1.0, observability stack choice.
- [ ] **CHANGELOG entries** — every PR that's user-visible. Currently the `[Unreleased]` section is the discipline.
- [ ] **API docs** — auto-generated via utoipa already; keep annotations in sync.
- [ ] **Decision log** for collaborators — what we considered and rejected, with reasons.

### Security

- [ ] **Dependency audit** monthly: `cargo audit`, `pnpm audit`.
- [ ] **Secret scanning** in pre-commit (gitleaks or similar).
- [ ] **SBOM generation** in the release pipeline.
- [ ] **Threat model refresh** at each major release.
- [ ] **Bug bounty** — once you have any users beyond friends.

### Testing

- [ ] **Mutation testing in CI** as a weekly non-blocking run (slow but valuable signal).
- [ ] **Visual regression** (Playwright screenshots) on key pages.
- [ ] **Property-based tests** for: alert rule evaluation, audit hash chain integrity, command-outbox claim semantics.
- [ ] **Load test in CI** weekly.

### Developer experience

- [ ] **Pre-commit hooks** that run `cargo fmt + clippy + nextest` and `pnpm test` on touched files only.
- [ ] **Branch protection rules** on GitHub (you can configure these from Settings).
- [ ] **Renovate or dependabot** policy: auto-merge patch versions of dev deps; manual review for prod deps and major bumps.
- [ ] **Lint custom rules**: no `unwrap()` in non-test code; no hex literals in `.svelte`.
- [ ] **Bench harness** (criterion) for hot paths: signing, alert engine, ingestion batch insert.

### Operations

- [ ] **Helm Helm chart** (yes really) for Kubernetes deploys, when someone needs it.
- [ ] **Multi-arch container builds** in CI (already cross-compiling agent; do same for server image: amd64 + arm64).
- [ ] **Health endpoints** richer than current `/healthz`: include DB latency, queue depth.
- [ ] **Graceful shutdown** — drain in-flight gRPC streams on SIGTERM.

---

## Open decisions (block other work until decided)

These need a call before the dependent work can start.

1. **`update_agent` delivery mechanism** — blocks Phase 2 item #1.
   - Options: GitHub Release URLs, S3-compatible bucket, served by helm-server itself.
   - Trade-off: self-served is simpler but couples binary distribution to the control plane.
   - **Recommend:** GitHub Releases for now; revisit if anyone goes air-gapped.

2. **Multi-tenant: separate DBs or shared DB with RLS?** — blocks Phase 2 item #4.
   - Currently: shared DB + RLS opt-in.
   - For ≤ 100 tenants: shared DB stays simple. For > 1000: separate DBs per tenant becomes attractive.
   - **Recommend:** shared DB + enforce RLS through to 1.0; revisit at 1.5.

3. **Hosted offering or self-hosted only?** — affects roadmap weight.
   - Self-hosted only: skip billing, skip provisioning automation.
   - Hosted: add billing, signup flow, automated tenant provisioning.
   - **Recommend:** self-hosted only through 1.0. Decide on hosted as a function of demand.

4. **Telemetry / phone-home from agents?** — privacy + ops trade-off.
   - Helps debug (anonymous opt-in version-pings); some users will hate it.
   - **Recommend:** opt-in only, document explicitly, off by default.

5. **License — AGPL stays or change?** — affects who'll contribute.
   - AGPL is correct for the goals (defense against closed forks). Some companies refuse to touch it.
   - **Recommend:** AGPL stays. Add a CLA only when the first paid customer wants one.

---

## Recommended sequencing (the next 8 weeks)

If you do nothing else from this document but follow this order, you'll get to EA cleanly:

| Week | Focus |
| --- | --- |
| **1** | Alert rules CRUD UI (Phase 1 #1) — gets the most-visible feature complete, and surfaces missing patterns (CRUD forms in the DS). |
| **2** | TOTP enrollment UI (#3) + login redirect polish (#7) + 404 page (#9). Small but they make the UI feel done. |
| **3** | Real enrollment e2e test (#2) — this is the load-bearing one. Block on getting this green in CI. |
| **4** | Deploy guide (#4) + bulk commands (#5). Have a friend follow the guide on a real Pi end-to-end. |
| **5** | EA week — get 2 friends onboarded. Watch what breaks. Fix it. |
| **6–7** | Cert rotation (Phase 2 #2) + observability (Phase 2 #5). These are the two things you'll wish you had once friends are using it. |
| **8** | Threat model review (Phase 2 #8) — kick off the review, write tests for any findings. |

After week 8, you're past EA and well into 1.0 work. Re-plan then with the
real signal from friends.

---

## How to use this document

- Each item is small enough to be a GitHub issue. Open them with the
  appropriate label (`good first issue` for the smaller ones — useful when
  friends start contributing).
- When you finish a Phase 1 item, tick it here AND move the relevant bullet
  from `docs/handoff.md`'s "Open work" section to "Done".
- If something becomes irrelevant, **delete it**, don't quietly skip. A
  roadmap full of zombie items is worse than a smaller honest one.
- Reconsider this whole document every 4 weeks. Reality shifts.

---

## Personal opinion (read once, then ignore if you disagree)

Things I'd genuinely cut from the current ambition:

1. **Helm chart for Kubernetes.** Until someone asks. The dashboard + Postgres + a single server binary fits on one box for years.
2. **Federated multi-cluster.** A real customer problem; not yours yet.
3. **i18n beyond pt-PT and en.** Don't translate to a third language until someone writes the first PR.
4. **Marketplace / plugin ecosystem.** This is product-market-fit theatre. Ship the product first.

Things I'd push **higher** than I see them ranked:

1. **Backup drill** is in 1.0 — it should be in EA. Practice failure mode early.
2. **Pre-commit hooks** would save your friends 30 minutes a week each.

Things I'd watch closely:

1. The audit chain is elegant but brittle. The first time a row mismatches in
   production you'll wish you had a documented re-keying procedure.
2. WebSocket fan-out under load — when you get to 50+ concurrent dashboard
   users, the broadcast channel will start dropping. Plan for redis pubsub.
