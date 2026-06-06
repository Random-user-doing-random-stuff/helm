# Helm — Project Plan

> The project-management layer on top of the engineering tracking. For *what's
> implemented* see [`handoff.md`](handoff.md); for the *live task punchlist* see
> [`roadmap.md`](roadmap.md) (the source of truth). This document is the **vision,
> goals, scope, and plan to 1.0** — written to be presented.
>
> **Companion docs:** [`production-readiness.md`](production-readiness.md) (the
> go-live gate) · [`feature-proposals.md`](feature-proposals.md) (what's next) ·
> [`presentation-outline.md`](presentation-outline.md).
>
> **Last updated:** 2026-06-06.

---

## 1. Vision

**Helm is a control plane for fleets of Linux edge devices.** A small Rust agent
runs on each device (Raspberry Pi-class), streams telemetry, and executes
cryptographically-signed commands; a central Rust server ingests metrics, issues
commands, evaluates alert rules, and serves an API; a SvelteKit dashboard is the
operator's window into the fleet.

The bet: managing 10 or 10,000 distributed devices should feel like managing one.
Enrollment is one command, security is on by default (mTLS, signed commands,
append-only audit), and the operator never has to touch SQL to run the fleet.

**One-line pitch:** *"Fleet management for edge devices — secure by default,
operable by one person, and honest about what every device is doing right now."*

---

## 2. Goals by milestone

The milestone definitions are shared with [`roadmap.md`](roadmap.md) so the two
never drift:

| Tag      | Definition of done                                                                                                                       |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| **EA**   | 3 friends each enrol a real Pi, see metrics live, dispatch commands, create alert rules via UI. No SQL hand-edits. (~2–3 weeks focused.) |
| **1.0**  | Deployable for a small org (≤ 500 devices). On-call runbook, DR drilled, threat model reviewed externally. (~6–10 weeks past EA.)        |
| **1.5**  | 10k devices / tenant, HA database, anomaly detection.                                                                                    |
| **2.0+** | Ecosystem (mobile, marketplace, white-label). Reconsider when real users ask.                                                            |

**This plan targets 1.0 as the production finish line.** EA is functionally
complete — what remains there is hardware validation (exercise the privileged
executor and mTLS enrollment on a real Pi) and a GitHub setting (branch
protection). 1.5+ is captured as forward vision in
[`feature-proposals.md`](feature-proposals.md).

---

## 3. Scope for 1.0

### In scope (the go-live line)

| Area | What "done" means for 1.0 |
|---|---|
| **EA close-out** | Privileged executor (reboot/shutdown/restart_service) and mTLS enrollment validated on real hardware; 3 friends onboarded; branch protection on. |
| **Multi-tenancy** | `helm.user_tenants` + JWT re-issue, per-request `SET LOCAL helm.current_tenant_id` GUC wired, `BYPASSRLS` stopgap removed, tenant switcher UI, ADR-0006 written. |
| **Observability** | Agent + dashboard inject `traceparent` so traces are end-to-end (server side already done). |
| **Security** | CRL/revocation endpoint, cosign-signed agent binaries, SBOM in release, scheduled `cargo`/`pnpm audit`, **external threat-model review**, server-cert SAN + renewal story. |
| **Reliability** | Real network counters, heartbeat echoing `cert_expires_at`, density-toggle fix, load-test numbers, a decision on WS fan-out scaling. |
| **CI / release** | Multi-arch (amd64+arm64) server image, cosign release workflow, weekly mutation testing, visual-regression screenshots. |
| **DR / docs** | `backup.md` (pgBackRest + monthly drill), `incident.md` (on-call template), a drilled restore. |
| **`update_agent`** | Live swap + health-confirmed rollback validated on a real Pi. |

### Out of scope for 1.0 (deferred to 1.5+, by decision)

- Map view, device groups beyond JSONB tags, anomaly detection, HA Postgres,
  Redis WS fan-out — all **1.5** ([`feature-proposals.md`](feature-proposals.md)).
- Mobile app, marketplace, white-label, i18n, multi-cluster federation,
  HSM-backed signing — **2.0+** or on-demand (see `roadmap.md` "Cut / defer").
- Hosted/SaaS offering — self-hosted only until 1.0 (open decision #3).

---

## 4. Success criteria & KPIs

How we'll know 1.0 is real, not aspirational:

- **Onboarding:** a fresh device goes from `helmctl enroll` to live metrics in
  **< 10 minutes**, following only the runbook.
- **Zero-SQL operation:** every EA/1.0 workflow (alerts, users, scripts, tenants,
  updates) is doable from the UI — **no SQL hand-edits** (the EA bar, held to 1.0).
- **Security:** mTLS enforced in prod; commands Ed25519-signed; audit chain intact;
  **external threat-model review completed** with findings triaged.
- **Reliability:** server survives SIGTERM with zero dropped in-flight metric
  batches (already covered by a graceful-shutdown integration test); per-device
  rate limiting active.
- **DR:** a **monthly restore drill** completes within the documented RTO.
- **Observability:** a dashboard action can be traced end-to-end (dashboard →
  server → command → execution on the Pi).
- **Quality:** CI green across Rust (unit + clippy + fmt), dashboard (vitest +
  check + lint + build), integration (pg16/17), and e2e on every PR.

---

## 5. Resourcing & ways of working

- **Team:** solo lead developer, with **friends as EA testers** (each runs a real
  Pi — this is the EA gate, not a nice-to-have). Future contributors are
  anticipated: CONTRIBUTING, CODEOWNERS, PR/issue templates, and dependabot are
  already in place.
- **Cadence:** trunk-based-ish on `main` with short-lived feature branches and PRs;
  Conventional Commits; pre-commit (fmt + gitleaks + prettier) and pre-push
  (clippy + tests) hooks installed by `bootstrap`.
- **Definition of done:** "tests pass" ≠ "feature works." Agent-touching changes
  are validated on a real Pi over Tailscale before they're called done.
- **CI reproducer:** `act -j <job>` runs the GitHub Actions jobs locally.

---

## 6. Risk register

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | **Audit hash-chain is elegant but fragile** — first prod mismatch needs a documented re-keying procedure. | Med | High | Write the re-keying runbook before 1.0; insert correction rows (never UPDATE/DELETE). _(roadmap "Watch closely")_ |
| R2 | **WebSocket fan-out drops under load** — `tokio::broadcast` starts dropping past ~50 concurrent dashboards. | Med | Med | Load-test before 1.0; decide on Redis pub/sub migration (1.5 feature, pulled forward if numbers demand). |
| R3 | **mTLS / privileged executor only lightly tested on real hardware.** | High | High | EA close-out tasks are hardware-bound and scheduled first; validate on a real Pi, not in CI. |
| R4 | **Single maintainer** — bus factor of one through 1.0. | High | Med | Keep `handoff.md` current; collab scaffolding already in place; onboard EA-tester friends as contributors. |
| R5 | **Schedule estimates are S/M/L heuristics**, not measured. | High | Med | Durations derive transparently from roadmap effort codes; the schedule is a *plan*, recalculated as actuals land. |
| R6 | **Server signing key on disk** (`./secrets/command-signing.key`) — documented in threat model, not yet HSM-backed. | Low | High | Accepted for 1.0; external threat-model review must sign off; secrets-backend is a tracked proposal. |
| R7 | **`BYPASSRLS` dev stopgap** is a real tenant-isolation hole if it ships. | Med | High | Removing it is an explicit 1.0 scope item (wire the GUC first); gated in the readiness checklist. |

---

## 7. Timeline — sequence to 1.0

Durations track the roadmap's effort codes (**S** 1–2d · **M** 3–7d · **L** 2–3wk).
The work is sequenced as a critical path with reliability/scale and docs running in
parallel lanes:

1. **EA close-out** (S–M) — hardware validation (mTLS enrollment + privileged
   executor on a real Pi) + branch protection.
2. **Multi-tenancy completion** (M) — `user_tenants` → JWT re-issue → `SET LOCAL`
   GUC → remove the `BYPASSRLS` stopgap (R7) → tenant switcher → ADR-0006.
3. **Observability close-out** (S–M) — agent + dashboard `traceparent` → end-to-end
   traces.
4. **Security hardening** (M) — CRL, server-cert SAN, cosign + SBOM, scheduled
   audits, and the **external threat-model review** (the long pole).
5. **Reliability & scale** (S–M, parallel) — network counters, heartbeat,
   density-toggle fix, load test → WS fan-out decision.
6. **CI / release engineering** (M) — multi-arch image, cosign release workflow,
   mutation + visual-regression testing.
7. **Docs & runbooks** (S, parallel) — backup, incident, drilled DR restore.
8. **`update_agent` finalization** (M) — live swap + rollback on real hardware.
9. **1.0 release gate** — production-readiness sign-off, tag `v1.0`.

Estimate to 1.0: **~6–10 focused weeks past EA** (per the milestone definition).
Treat these as planning estimates, not commitments (Risk R5).

---

## 8. Open decisions (carry-overs that gate scope)

From [`roadmap.md`](roadmap.md) — restated here because they shape the plan:

1. **Multi-tenant separation:** shared DB + RLS vs DB-per-tenant. *Recommendation:
   shared + RLS until 1.5.* (ADR-0006 to formalize — a 1.0 task.)
2. **Hosted vs self-hosted:** *self-hosted only until 1.0.*
3. **Agent telemetry / phone-home:** *opt-in, off by default.*
4. **License:** keep AGPL; add a CLA only if a paying customer appears.
