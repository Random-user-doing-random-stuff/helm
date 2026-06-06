# Helm — Feature Proposals

> Forward-looking features to **make the app better**, beyond the 1.0 go-live work
> in [`production-readiness.md`](production-readiness.md). Grouped by theme. Each
> proposal carries an **origin** tag:
>
> - **[roadmap]** — already tracked in [`roadmap.md`](roadmap.md); restated here
>   with product framing.
> - **[net-new]** — not yet in the roadmap; proposed here.
>
> Effort: **S** = 1–2 days · **M** = 3–7 days · **L** = 2–3 weeks · **XL** = a month+
> (same scale as the roadmap). Milestone tags: EA / 1.0 / 1.5 / 2.0.

---

## Theme A — Operator UX & dashboards

### A1. Alert notification channels (email / Slack / webhook) · [net-new]
- **Problem.** Alert rules exist and the engine fires, but alerts only surface
  *in-app*. An operator not looking at the dashboard misses everything — which
  defeats the point of alerting for an unattended fleet.
- **Proposal.** A `helm.notification_channels` table + a delivery worker that fans
  a firing alert out to email (SMTP), Slack (incoming webhook), and a generic
  webhook. Per-rule channel selection in `/settings/alerts`. Reuse the existing
  anti-flap engine as the trigger source; deliver from the event bus.
- **Value.** Turns alerting from "dashboard-only" into actual on-call coverage —
  the single biggest UX gap for real operations.
- **Effort:** M · **Milestone:** 1.0 candidate (strongly consider pulling in) ·
  **Depends on:** alert engine (done), event bus (done).

### A2. Geographic map view (`/map`) · [roadmap]
- **Problem.** `location_lat` / `location_lng` exist in `helm.devices` but there's
  no spatial view; you can't see *where* a fleet is or which site is dark.
- **Proposal.** A `/map` route (Leaflet/MapLibre) clustering device markers by
  status, click-through to device detail. Overlay `live.statuses`.
- **Value.** Instant situational awareness for geographically distributed fleets.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** lat/lng populated.

### A3. Device groups + saved fleet views · [roadmap]
- **Problem.** The fleet is a flat list filtered by JSONB tags; no first-class
  grouping, no reusable filters.
- **Proposal.** `helm.device_groups` + join table (roadmap DB item); saved views
  persist a filter/sort/column set per user. Groups become targets for bulk
  commands and `update_agent` rollouts.
- **Value.** Scales the operator's mental model from "devices" to "cohorts."
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** migration; bulk dispatch (done).

### A4. Maintenance windows (alert suppression) · [net-new]
- **Problem.** Planned reboots / `update_agent` rollouts trip alerts and page
  people for non-incidents.
- **Proposal.** Schedule a maintenance window over a device/group; the alert engine
  suppresses (but still records) firings inside it. Surfaced as a banner on
  affected devices.
- **Value.** Removes the #1 source of alert fatigue once notifications (A1) exist.
- **Effort:** S–M · **Milestone:** 1.5 · **Depends on:** A1, A3.

### A5. Cert fingerprint + expiry on device detail · [roadmap]
- **Problem.** mTLS is enforced but the operator can't *see* a device's cert
  fingerprint, `cert_expires_at`, or rotation status.
- **Proposal.** Surface them on the device-detail Info tab (pairs with the heartbeat
  echoing `cert_expires_at`).
- **Value.** Makes the security posture legible; catches a stalled rotation early.
- **Effort:** S · **Milestone:** 1.0 candidate · **Depends on:** heartbeat field.

### A6. Audit search & export · [net-new]
- **Problem.** The audit log is append-only and tamper-evident but there's no UI to
  search/filter it or export for compliance.
- **Proposal.** A filterable audit view (actor, action, device, time range) +
  CSV/JSON export. Read-only; the chain stays immutable.
- **Value.** Turns the audit log from a DB table into a compliance asset.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** audit storage (done).

---

## Theme B — Scale & reliability

### B1. Redis pub/sub for WebSocket fan-out · [roadmap — "Watch closely"]
- **Problem.** `tokio::broadcast` starts dropping past ~50 concurrent dashboards,
  and it doesn't span multiple server instances.
- **Proposal.** Move fan-out to Redis pub/sub so any server replica can serve any
  dashboard and back-pressure is explicit. Keep the in-process bus as the
  single-instance default.
- **Value.** Unblocks both more concurrent operators and horizontal scaling.
- **Effort:** M · **Milestone:** 1.5 (pull forward if the 1.0 load test demands).

### B2. HA Postgres + read replicas · [roadmap]
- **Problem.** Single Postgres is a SPOF; the 1.0 DR story is restore-from-backup,
  not failover.
- **Proposal.** Primary + replica with automated failover; route read-heavy metric
  queries to the replica.
- **Value.** The reliability backbone for the 1.5 "10k devices" milestone.
- **Effort:** L · **Milestone:** 1.5 · **Depends on:** load-test numbers.

### B3. Server-side pagination for large fleets · [roadmap]
- **Problem.** `DataTable` virtualization was deferred; >1k-row fleets render
  everything client-side.
- **Proposal.** Cursor-based pagination on the devices/audit/commands list
  endpoints; the table requests pages.
- **Value.** Keeps the dashboard responsive at fleet scale.
- **Effort:** M · **Milestone:** 1.5.

### B4. Metric downsampling & retention policies · [net-new]
- **Problem.** Raw metrics accumulate forever; TimescaleDB continuous aggregates
  exist but there's no retention/rollup policy, so storage grows unbounded.
- **Proposal.** Timescale retention policies + tiered rollups (raw → hourly →
  daily); configurable per tenant. Charts pick resolution by time range.
- **Value.** Bounds storage cost and keeps long-range charts fast — essential at 10k
  devices.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** TimescaleDB (in use).

### B5. Anomaly detection · [roadmap]
- **Problem.** Alert rules are threshold-based; they miss "this device is behaving
  unlike its peers / its own history."
- **Proposal.** Per-metric rolling baseline + z-score (or seasonal-Hampel) flags as
  a new alert-rule type, reusing the anti-flap engine.
- **Value.** Catches the failures static thresholds can't — the headline 1.5 feature.
- **Effort:** L · **Milestone:** 1.5.

---

## Theme C — Security & compliance

### C1. CRL / revocation endpoint · [roadmap]
- **Problem.** Device revocation is a DB flag; there's no `/ca/crl.pem` for
  defense-in-depth, so a revoked-but-not-yet-rotated cert is only stopped at the
  app layer.
- **Proposal.** Serve a signed CRL from the internal CA; agents/proxies can consult
  it. Revoking a device publishes to the CRL.
- **Value.** Closes the gap between "flagged revoked" and "cryptographically
  rejected."
- **Effort:** S · **Milestone:** 1.0 (non-blocking) / 1.5.

### C2. cosign-signed agent binaries + SBOM · [roadmap]
- **Problem.** `update_agent` verifies an Ed25519 manifest signature, but the
  release artifacts themselves aren't cosign-signed and ship no SBOM.
- **Proposal.** Sign release binaries with cosign in the release workflow; generate
  an SBOM (syft) per release; agent verifies cosign before swap.
- **Value.** Supply-chain integrity — a hard requirement for many orgs.
- **Effort:** M · **Milestone:** 1.0 (signing) + 1.0/1.5 (SBOM).

### C3. Custom RBAC roles · [net-new]
- **Problem.** Roles are fixed; orgs want least-privilege roles (e.g.
  "read-only auditor", "command operator, no user admin").
- **Proposal.** Role → permission mapping table + a role editor in `/settings/users`,
  enforced by the existing RBAC middleware.
- **Value.** Makes Helm adoptable by orgs with separation-of-duties requirements.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** RBAC (present).

### C4. Session management & revocation · [net-new]
- **Problem.** JWTs are stateless; a compromised token can't be revoked before
  expiry, and there's no "active sessions" view.
- **Proposal.** A revocation list (jti denylist in Redis/DB) checked by auth
  middleware; a sessions view in `/settings/security` with "sign out everywhere."
- **Value.** Real incident response for account compromise.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** auth (present).

### C5. Secrets backend for the signing key (Vault / KMS) · [net-new]
- **Problem.** The Ed25519 command-signing key lives on disk
  (`./secrets/command-signing.key`) — accepted for 1.0, documented in the threat
  model, but a single-file compromise forges commands.
- **Proposal.** Pluggable signer: file (default) or a KMS/Vault transit backend that
  signs without exposing the key. A stepping stone to HSM.
- **Value.** Removes the highest-impact key-at-rest risk (R6).
- **Effort:** M–L · **Milestone:** 1.5 · **Depends on:** signing abstraction.

### C6. Audit → SIEM export · [net-new]
- **Problem.** The audit log is local; enterprises want it in their SIEM.
- **Proposal.** Stream audit rows to syslog/OTLP-logs/webhook sinks; pairs with the
  audit search UI (A6).
- **Value.** Enterprise compliance integration.
- **Effort:** S–M · **Milestone:** 2.0 · **Depends on:** A6.

---

## Theme D — Platform & ecosystem

### D1. Webhooks / plugin system · [roadmap]
- **Problem.** No way to extend Helm or integrate it into external workflows
  (ticketing, ChatOps, automation).
- **Proposal.** `helm.webhooks` (roadmap DB item): subscribe to events
  (device online/offline, alert fired, command completed); signed payloads,
  retries, a delivery log. The substrate A1 and C6 also build on.
- **Value.** Turns Helm from an app into a platform.
- **Effort:** M · **Milestone:** 1.5 · **Depends on:** event bus (done).

### D2. Public REST API + generated SDK · [net-new]
- **Problem.** The REST API is documented (`/docs`, utoipa OpenAPI) but framed as
  internal; there's no API-token story for third-party automation or a typed SDK.
- **Proposal.** First-class API tokens (scoped, the `helm.api_tokens` table exists),
  rate-limited public endpoints, and an SDK generated from the existing OpenAPI
  spec (TS + Python).
- **Value.** Lets users automate Helm (IaC, CI, scripts) without scraping the UI.
- **Effort:** M · **Milestone:** 1.5/2.0 · **Depends on:** OpenAPI (present), API tokens (present).

### D3. Multi-tenant switching · [roadmap]
- **Problem.** `/tenants/me` is read-only; a user belonging to several tenants
  can't switch.
- **Proposal.** `helm.user_tenants` + JWT re-issue + switcher UI (this is also a
  1.0 multi-tenancy task — see the readiness gate). Listed here as the platform
  enabler it unlocks.
- **Value.** Makes Helm usable by MSPs managing multiple customer fleets.
- **Effort:** M · **Milestone:** 1.0 · **Depends on:** GUC plumbing.

### D4. White-label theming · [net-new]
- **Problem.** Branding is fixed ("Industrial Cartography"); resellers/MSPs want
  their own.
- **Proposal.** The design-token system already centralizes color/type — expose a
  per-tenant theme override (logo + token palette) loaded at runtime. No `.svelte`
  hex literals needed (the token rule already enforces this).
- **Value.** Reseller/white-label readiness with near-zero structural change.
- **Effort:** S–M · **Milestone:** 2.0 · **Depends on:** token system (done).

### D5. Read-only mobile / PWA companion · [net-new]
- **Problem.** No on-the-go view; an operator away from a desk can't check fleet
  health or acknowledge an alert.
- **Proposal.** A responsive PWA (or thin RN app) for read-only fleet status + push
  notifications for firing alerts (rides A1's delivery layer).
- **Value.** On-call coverage from a phone.
- **Effort:** L · **Milestone:** 2.0 · **Depends on:** A1.

---

## Prioritization summary

| Pull into / near 1.0 | Core 1.5 | 2.0+ / on-demand |
|---|---|---|
| A1 notifications, A5 cert info, C1 CRL, C2 cosign+SBOM, D3 tenant switch | A2 map, A3 groups, A4 maintenance windows, A6 audit search, B1 Redis, B2 HA PG, B3 pagination, B4 retention, B5 anomaly, C3 RBAC, C4 sessions, C5 secrets backend, D1 webhooks, D2 public API | C6 SIEM, D4 white-label, D5 mobile |

> **Headline recommendation:** **A1 (notification channels)** is the highest-value
> net-new item and the most defensible "what's next" story for the presentation —
> it converts an existing-but-half-finished capability (alerting) into something
> operationally complete, and it's the substrate D1/D5/C6 all reuse.

> None of these contradict the roadmap's "Cut / defer" decisions (k8s Helm chart,
> federation, i18n, Helm-side HSM remain deferred); C5 is explicitly framed as the
> *stepping stone before* HSM, not HSM itself.
