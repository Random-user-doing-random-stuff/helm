# Helm — Roadmap

> Bulleted punchlist of what's left, grouped by area, with phase tags and
> effort estimates. This is the working list; reorganise here before
> diverging in code.

## Milestones

| Tag | Definition of done |
| --- | --- |
| **EA** | 3 friends each enrol a real Pi, see metrics live, dispatch commands, create alert rules via UI. No SQL hand-edits. (~2–3 weeks focused.) |
| **1.0** | Deployable for a small org (≤ 500 devices). On-call runbook, DR drilled, threat model reviewed externally. (~6–10 weeks past EA.) |
| **1.5** | 10k devices / tenant, HA database, anomaly detection. |
| **2.0+** | Ecosystem (mobile, marketplace, white-label). Reconsider when real users ask. |

Effort: **S** = 1–2 days · **M** = 3–7 days · **L** = 2–3 weeks · **XL** = a month+

## Where we are

See [`docs/handoff.md`](handoff.md). Short version:

- ✅ End-to-end working: login, fleet, device detail with live charts + commands, themes, `/docs`, `/dev/gallery`.
- ✅ Test pyramid: 54 Rust unit + 187 vitest + 10 integration (pg16/pg17, incl. enrollment e2e) + 7 Playwright + proptest + mutation testing.
- ⚠️ Working but lightly real-world tested: enrollment, metric collection on Pi, command executor on Linux.
- 🟥 Stubbed: alert rules UI, bulk commands, TOTP enrollment UI, cert rotation, `update_agent`, `run_script`.

---

## Frontend / pages

- [x] **EA · M** — `/settings/alerts`: CRUD para regras (list, form, edit, enable/disable)
- [x] **EA · M** — `/settings/security`: TOTP enrollment (QR + verify do primeiro código)
- [x] **1.0 · M** — `/settings/scripts`: CRUD de scripts pré-aprovados (para `run_script`)
- [x] **1.0 · M** — `/settings/users`: convidar, mudar role, desactivar
- [x] **1.0 · S** — `/settings/tenants`: read-only do tenant actual (device usage, plan)
       — switcher real precisa de `user_tenants` (ver Server abaixo)
- [x] **EA · S** — `+error.svelte`: páginas 404 / 500 com `<EmptyState>`
- [x] **EA · S** — Login redirect: voltar à URL original em vez de `/`
- [x] **EA · S** — Loading skeletons nas listas (substituem `<Spinner>` em fleet/device)
- [x] **EA · S** — Command timeline na device-detail: filtrar por status, expandir stdout/stderr
- [x] **EA · S** — Bulk command dispatch: multi-select fleet + floating action bar
- [ ] **1.5 · M** — `/map`: vista geográfica (lat/lng já existem em `helm.devices`)

## Design system — componentes

Todos shipped 2026-05-22 — disponíveis no `/dev/gallery` para visualizar.

- [x] **EA · S** — `Combobox`: search-and-select (tags, devices)
- [x] **EA · S** — `MultiSelect`: chips com selecção múltipla
- [x] **1.0 · M** — `DataTable`: sortable headers + pagination (virtualização adiada: server-side pagination é a melhor solução para >1k rows)
- [x] **1.0 · S** — `TimeRange`: presets (5m → 30d) + custom from/to
- [x] **EA · S** — `Stepper`: para TOTP enrollment + install wizard
- [x] **1.0 · S** — `ProgressBar`: rollouts de `update_agent` (determinate + indeterminate)
- [x] **1.0 · S** — `Avatar`: initials + tone deterministica
- [x] **EA · S** — `Banner`: alerta inline page-level (≠ Toast)
- [x] **1.0 · S** — `FileUpload`: drag-drop + click-to-select
- [x] **EA · S** — `Form` + `FormField`: scaffold com validação multi-campo

## Server (`helm-server`)

- [x] **EA · M** — REST CRUD para `alert_rules` (POST/PUT/DELETE/list)
- [x] **1.0 · M** — REST CRUD para `scripts`, `users`, `tenants` (tenants é read-only por agora)
- [x] **EA · S** — Bulk command dispatch endpoint (`POST /commands/bulk`, per-device tx)
- [x] **1.0 · M** — mTLS gRPC transport: `ingestion::serve` negotiates TLS + requires a CA-signed client cert (`ServerTlsConfig` + client-CA root); `helmctl bootstrap` issues the server leaf; agent already presents its enrolled cert. Verified by an in-process handshake test (accepts enrolled cert, rejects no-cert). Fixed the rustls-provider startup panic this surfaced.
- [ ] **1.0 · M** — `helm.user_tenants` join table + JWT re-issue p/ tenant switching
- [ ] **1.0 · M** — gRPC `RotateCert` RPC + handler
- [ ] **1.0 · L** — `update_agent` backend: binary store + URLs assinados + signature manifest
- [ ] **1.0 · M** — `/metrics` Prometheus export (`helm_devices_online`, `helm_metrics_ingested_total`, latency buckets)
- [ ] **1.0 · M** — OpenTelemetry tracing em HTTP + gRPC handlers
- [ ] **1.0 · S** — `/ca/crl.pem` endpoint para defense-in-depth
- [ ] **1.0 · S** — Rate limiting por device (`tower-governor`) na ingestão gRPC
- [ ] **1.0 · S** — Graceful shutdown em SIGTERM (drenar streams)
- [ ] **1.0 · M** — Multi-tenant: `SET LOCAL helm.current_tenant_id` GUC por request (RLS já lá está)

## Agent (`helm-agent`)

- [x] **EA · M** — Enrollment e2e test — server-side path (token claim → CSR sign → device persist → token binding → replay/expiry rejection) in `helm-server/tests/integration.rs`, real Postgres + CA. Falta só validar contra um agente real num Pi.
- [ ] **1.0 · M** — `RotateCert` background task — rotação 7 dias antes do expiry
- [ ] **1.0 · L** — `update_agent` flow: A/B partition + rollback (escrever ADR primeiro)
- [ ] **1.0 · M** — `run_script` real: match SHA-256 contra `/etc/fleet/scripts/`
- [ ] **1.0 · S** — Network counters reais (`collector/network.rs` actualmente stub)
- [ ] **1.0 · S** — Heartbeat periódico com echo de `cert_expires_at` (sanity)
- [ ] **1.5 · M** — Sample interval configurável (server push, não hardcoded)
- [ ] **EA · S** — Validação do executor num Pi real (reboot/shutdown/restart_service)

## Database — migrations novas

- [ ] **1.0 · S** — `helm.agent_binaries`: fingerprints + signing metadata para `update_agent`
- [ ] **1.5 · M** — `helm.device_groups` + join table (grupos de devices)
- [ ] **1.5 · M** — `helm.webhooks` para plugin system
- [ ] **1.5 · S** — Review de indexes depois de ter tráfego real

## Protocol (`.proto`)

- [ ] **1.0 · S** — `RotateCert` RPC novo em `agent.proto`
- [ ] **1.0 · S** — `update_agent` payload: `target_version`, `binary_url`, `signature`
- [ ] **1.0 · S** — `script_hash` field em `run_script` payload
- [ ] **1.0 · S** — `Heartbeat` enriquecido com `cert_expires_at`

## CI / DevOps

- [ ] **1.0 · S** — Mutation testing semanal não-bloqueante (já corre localmente)
- [ ] **1.0 · M** — Visual regression com Playwright screenshots
- [ ] **1.0 · M** — Multi-arch server image (amd64 + arm64)
- [ ] **1.0 · M** — Release workflow: cosign nos binários do agent
- [x] **EA · S** — Git hooks via `core.hooksPath=.githooks` (auto-installed by bootstrap): pre-commit = fmt-check + gitleaks + staged prettier; pre-push = clippy -D warnings + nextest/cargo test + dashboard lint+vitest
- [ ] **1.0 · S** — SBOM no release pipeline
- [ ] **1.0 · S** — `cargo audit` + `pnpm audit` mensais (workflow agendado)
- [ ] **EA · S** — Branch protection no GitHub (Settings → Branches → require PR + 1 review + CI green)

## Docs / Runbooks

- [x] **EA · S** — `docs/runbooks/deploy.md`: compose + bare-host/systemd, bootstrap, enrol a Pi, Tailscale, honest mTLS-pending note, troubleshooting table
- [ ] **1.0 · S** — `docs/runbooks/backup.md`: pgBackRest + drill mensal
- [ ] **1.0 · S** — `docs/runbooks/incident.md`: template on-call
- [ ] **1.0 · S** — ADR-0005: `update_agent` design
- [ ] **1.0 · S** — ADR-0006: decisão final de multi-tenant (RLS continuamos?)
- [ ] **1.0 · S** — ADR-0007: observability stack
- [ ] **1.0 · S** — `docs/performance.md`: números do load test

## Segurança

- [ ] **1.0 · S** — Threat model review externo (1 pessoa fora do projeto)
- [ ] **1.0 · S** — CRL endpoint (também em Server acima)
- [ ] **1.0 · M** — Binários do agent assinados com cosign
- [x] **EA · S** — Gitleaks: pre-commit hook (native, warn-skip if absent) + authoritative `gitleaks-action` CI job on every push/PR
- [ ] **2.0 · S** — Política de bug bounty (post-1.0)

---

## Ordem prática (próximas ~8 semanas até EA)

| Semana | Foco |
| --- | --- |
| 1 | Alert rules CRUD UI (frontend + backend) + componente `Form` |
| 2 | TOTP enrollment UI + login redirect + 404 page |
| 3 | Enrollment e2e test (bloqueia EA — load-bearing) |
| 4 | Deploy guide + bulk commands; testar com um amigo num Pi real |
| 5 | EA week: 2 amigos onboarded, observar o que parte |
| 6–7 | Cert rotation + Prometheus export — o que vais querer ter assim que houver tráfego real |
| 8 | Kick-off do threat model review externo |

## Decisões em aberto (bloqueiam trabalho)

1. **`update_agent` delivery:** GitHub Releases vs S3 vs self-served. *Recomendação: GitHub Releases até alguém precisar air-gapped.*
2. **Multi-tenant separation:** DB partilhada com RLS vs DB por tenant. *Recomendação: partilhada + RLS até 1.5.*
3. **Hosted vs self-hosted only:** *Recomendação: só self-hosted até 1.0.*
4. **Telemetry/phone-home dos agents:** *Recomendação: opt-in, off por defeito.*
5. **Licença AGPL fica?** *Recomendação: sim. Adicionar CLA só se aparecer cliente pagante.*

## Cortar / adiar (opinião)

- Helm chart de Kubernetes — até alguém pedir
- Multi-cluster federation, mobile app, marketplace, i18n para terceira língua — todos prematuros
- Helm-side HSM — adicionar quando o número de devices justificar

## Vigiar de perto

- **Audit chain:** elegante mas frágil. Primeiro mismatch em produção vais querer um procedimento de re-keying documentado.
- **WebSocket fan-out sob carga:** com 50+ dashboards concorrentes o `tokio::broadcast` começa a dropar — plano de migração para Redis pub/sub.
