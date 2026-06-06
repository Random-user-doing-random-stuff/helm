# Helm — Final Presentation Outline

> A slide-by-slide skeleton for the final project presentation. Each slide lists
> its **purpose**, **talking points**, and the **backing artifact** to cite (or
> screenshot). Aim ~12–14 slides / 15–20 minutes + live demo.
>
> Backing docs: [`project-plan.md`](project-plan.md) · [`handoff.md`](handoff.md) ·
> [`production-readiness.md`](production-readiness.md) ·
> [`feature-proposals.md`](feature-proposals.md) ·
> [`architecture/overview.md`](architecture/overview.md).

---

## Slide 1 — Title
- **Purpose:** set the frame.
- **Points:** "Helm — fleet management for edge devices." Your name, course,
  date. One-line pitch: *secure by default, operable by one person, honest about
  every device in real time.*
- **Backing:** `project-plan.md` §1.

## Slide 2 — The problem
- **Purpose:** why this matters.
- **Points:** fleets of Raspberry-Pi-class devices in the field; how do you see
  health, push commands, and stay secure across hundreds of them without SSHing
  one-by-one? Existing tools are heavy/cloud-locked/insecure-by-default.
- **Backing:** your own framing; `project-plan.md` §1 vision.

## Slide 3 — What Helm is (the 60-second version)
- **Purpose:** the mental model.
- **Points:** Rust **agent** on each device streams telemetry + runs signed
  commands → Rust **server** ingests, dispatches, evaluates alerts, serves the API
  → **SvelteKit dashboard** is the operator UI. Postgres + TimescaleDB underneath.
- **Backing:** `handoff.md` "What Helm is."

## Slide 4 — Architecture
- **Purpose:** show the engineering shape.
- **Points:** bi-directional **gRPC** stream; **mTLS in prod** (identity = client
  cert fingerprint), insecure header mode in dev; **Ed25519-signed commands** with
  a compile-time allow-list; **append-only audit log** (per-tenant SHA-256 chain);
  storage split into relational / metrics-hypertable / outbox schemas.
- **Backing:** `architecture/overview.md`; diagram (consider FigJam/draw.io export).

## Slide 5 — Live demo
- **Purpose:** prove it's real. *(Do this live; keep these as the script.)*
- **Script:**
  1. `bootstrap` → server + dashboard up; login `admin@helm.local`.
  2. `helmctl fake-fleet --count 10` → devices appear live (WebSocket).
  3. Open a device → 4 live charts (CPU/mem/disk/temp); dispatch a command; show
     the command timeline with captured stdout.
  4. Create an alert rule in `/settings/alerts`; show it fire.
- **Backing:** `handoff.md` "What works end-to-end."

## Slide 6 — Security keystone
- **Purpose:** the part to be proud of.
- **Points:** the trust chain — **enrollment** (one-time token → CSR → internal CA
  signs) → **mTLS** transport → **RotateCert** (agent auto-rotates ~7d before
  expiry) → **signed commands** (code never crosses the wire; `run_script` ships
  only a SHA-256). Defense-in-depth: RLS, append-only audit, gitleaks.
- **Backing:** `handoff.md` arc step 8; `architecture/threat-model.md`.

## Slide 7 — Quality engineering
- **Purpose:** show rigor, not just features.
- **Points:** the **test pyramid** — ~94 Rust unit + 19 integration on a real
  pg16/pg17 matrix (enrollment, mTLS handshake, cert-rotation e2e, graceful-
  shutdown drain) + ~187 vitest + 4 Playwright e2e + proptest + mutation testing.
  CI reproducible locally via `act`.
- **Backing:** `testing.md`; `handoff.md` "How to verify."

## Slide 8 — Operability / observability
- **Purpose:** "it can actually be run in production."
- **Points:** Prometheus `/metrics` (counters + DB gauges + latency histograms),
  OpenTelemetry tracing (server side), graceful SIGTERM drain, per-device gRPC
  rate limiting, self-hosted Swagger at `/docs`.
- **Backing:** `production-readiness.md` §2–3; ADR-0007.

## Slide 9 — Project management: milestones
- **Purpose:** show you planned the work, not just coded.
- **Points:** the four milestones — **EA → 1.0 → 1.5 → 2.0** — with their
  definitions of done. Where we are: EA functionally complete; targeting **1.0**
  (small-org deployable, ≤500 devices, DR drilled, threat model reviewed).
- **Backing:** `project-plan.md` §2; `roadmap.md` milestone table.

## Slide 10 — Project management: the road to 1.0
- **Purpose:** show the sequenced plan.
- **Points:** walk the critical path as a timeline — EA close-out → multi-tenancy →
  observability → security (threat-model review) → CI/release → `update_agent` on
  hardware → **1.0 release gate**. Reliability/scale and docs run in parallel.
  Durations come straight from the roadmap's S/M/L effort codes; ~6–10 weeks past
  EA. Consider a simple timeline/Gantt-style graphic built in your slide tool.
- **Backing:** `project-plan.md` §7.

## Slide 11 — The road to production (go-live gate)
- **Purpose:** "I know what 'done' means."
- **Points:** the 1.0 readiness checklist by category (security, observability,
  reliability, DR, multi-tenancy, CI/release). Highlight the blocking items left:
  external threat-model review, DR drill, remove `BYPASSRLS`, multi-arch + cosign
  release, load-test numbers.
- **Backing:** `production-readiness.md` "Definition of 1.0 Done."

## Slide 12 — What's next (new features)
- **Purpose:** vision beyond 1.0.
- **Points:** the headline net-new — **alert notification channels**
  (email/Slack/webhook) turning alerting into real on-call coverage — plus the 1.5
  story: map view, device groups, Redis fan-out, HA Postgres, anomaly detection,
  webhooks/plugin, public API + SDK.
- **Backing:** `feature-proposals.md` (lead with A1).

## Slide 13 — Risks & lessons learned
- **Purpose:** maturity / reflection.
- **Points:** top risks (audit-chain fragility, WS fan-out at scale, single
  maintainer, hardware-bound validation) + mitigations. Lessons: "tests pass ≠
  feature works — validate on a real Pi"; minimal-prerequisites design;
  dependency-leap pain (Rust/tonic/rustls) captured as pitfalls so they're not
  re-learned.
- **Backing:** `project-plan.md` §6; `handoff.md` "Pitfalls."

## Slide 14 — Close
- **Purpose:** land it.
- **Points:** recap — a secure-by-default, single-operator-friendly fleet control
  plane, EA-complete with a concrete, scheduled path to 1.0. Thank-you + Q&A.
- **Backing:** —

---

## Demo backup (if live fails)
Have screenshots ready: fleet overview, device detail with live charts, command
timeline, `/settings/alerts`, and `/docs` Swagger. A short screen recording of the
`fake-fleet` flow is the safest fallback.

## Time budget (≈18 min)
Title/problem/what-is (1–3): 3 min · architecture + security (4,6): 3 min · **demo
(5): 5 min** · quality/ops (7–8): 2 min · **PM + schedule + go-live (9–11): 3
min** · future + lessons + close (12–14): 2 min.
