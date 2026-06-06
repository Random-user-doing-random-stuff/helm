# Runbook — Deploy Helm + enrol a real device

**When to use:** standing up Helm for the first time on real hardware — a
control-plane host plus one or more Raspberry Pi-class agents.
**Estimated time:** 30–60 min for the control plane, ~5 min per device.
**Owner:** whoever runs the fleet.

> This is the EA path: get the server + dashboard up, put everything on a
> private network, and enrol a Pi without hand-editing SQL.

---

## Security status — read this first

Helm's device identity has **two modes** (see `crates/helm-server/src/ingestion/identify.rs`):

| Mode       | How the device is identified                                                                 | State today                                                                                                                 |
| ---------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `insecure` | `x-helm-tenant` + `x-helm-hostname` metadata headers; device auto-registers on first connect | ✅ wired — **dev/CI only**                                                                                                  |
| mTLS       | client-cert fingerprint stored in `helm.devices.cert_fingerprint`                            | ✅ wired — `ingestion::serve` negotiates TLS and requires a CA-signed client cert; `bootstrap` provisions the server's leaf |

mTLS is the production mode. Set `HELM_SERVER__INSECURE=false`, enrol each
device (so it has a CA-signed client cert), and the server will reject any
agent that doesn't present one. Still keep the control plane on a private
network — defence in depth, not a bastion (see
`docs/architecture/threat-model.md`).

> **Server-cert SAN caveat.** `helmctl bootstrap` issues the server's leaf
> with SANs `localhost` + `127.0.0.1` (fine for a single-box dev setup). For a
> real deployment, agents connect to a tailnet IP/hostname, so that name must
> be in the server cert's SAN or the TLS handshake fails. Regenerate the leaf
> with your host before going live (delete `secrets/server.{crt,key}` and
> re-run `bootstrap` after adding the host, or issue it with your own tooling).

**Cert rotation is automatic.** Once enrolled, the agent reads its own cert's
expiry and rotates ~7 days before it lapses (fresh keypair → `RotateCert` over
the current mTLS channel → atomic swap on disk; the new cert is presented on
the next reconnect). Certs never silently expire under a long-running fleet and
no operator action is needed. If a device is offline long enough that its cert
_does_ fully expire, mTLS will reject it — re-enrol with a fresh `helmctl
enroll` token.

`insecure` mode remains available for quick dev fleets: agents identify by
tenant + hostname headers and auto-register, no enrolment needed.

---

## Prerequisites

- **Control-plane host:** a small Linux box (1 vCPU / 1 GB is plenty for ≤ 100
  devices). Needs Docker, or a native PostgreSQL 16 + TimescaleDB 2.15+.
- **Devices:** Raspberry Pi (or any aarch64/amd64 Linux) on the same private
  network.
- **A VPN mesh:** [Tailscale](https://tailscale.com) recommended. Put the
  control-plane host and every Pi on the same tailnet.
- The Helm repo checked out on the control-plane host (to build binaries and
  run `helmctl`).

---

## Part A — Stand up the control plane

You can run the server two ways. **Compose** is the quickest; **bare host +
systemd** is what you'll want long-term.

### Option 1 — Docker Compose (quickest)

```bash
# From the repo root. The `full` profile builds server + dashboard too.
JWT_SECRET="$(openssl rand -base64 48)" \
  docker compose -f deploy/compose/docker-compose.yml --profile full up -d

# Apply migrations + seed the first tenant/admin (idempotent).
docker compose -f deploy/compose/docker-compose.yml exec server \
  helmctl bootstrap --no-wait
```

The compose file already sets `HELM_SERVER__INSECURE=true` and exposes the
gRPC ingest on `:50051`, the HTTP/WS API on `:8080`, and the dashboard on
`:3000`. **Override `JWT_SECRET`** — the default is a placeholder.

### Option 2 — Bare host + systemd

```bash
# 1. Build release binaries.
cargo build --release -p helm-cli -p helm-server
sudo install -m 0755 target/release/helmctl       /usr/local/bin/
sudo install -m 0755 target/release/helm-server    /usr/local/bin/

# 2. Postgres: use the bundled container, or a native install. Native default
#    port is 5432; the dev compose maps 5433 to avoid clashing with it.
docker compose -f deploy/compose/docker-compose.yml up -d postgres

# 3. Migrate + provision secrets + seed admin. `bootstrap` is idempotent and
#    writes ./secrets/{ca.crt,ca.key,jwt.secret,command-signing.key}.
sudo mkdir -p /var/lib/helm && sudo chown "$USER" /var/lib/helm
helmctl bootstrap \
  --database-url-migrator postgres://postgres:postgres@localhost:5433/helm \
  --database-url          postgres://helm_app:devpass@localhost:5433/helm \
  --secrets-dir           /var/lib/helm
```

Then write `/etc/helm/server.env` (the server reads `DATABASE_URL` + any
`HELM_SERVER__*` variables):

```ini
DATABASE_URL=postgres://helm_app:CHANGE_ME@localhost:5433/helm
HELM_SERVER__JWT_SECRET=PASTE_FROM_/var/lib/helm/jwt.secret
HELM_SERVER__HTTP_BIND=0.0.0.0:8080
HELM_SERVER__GRPC_BIND=0.0.0.0:50051
HELM_SERVER__INSECURE=true
HELM_SERVER__CA_KEY_PATH=/var/lib/helm/ca.key
HELM_SERVER__CA_CERT_PATH=/var/lib/helm/ca.crt
HELM_SERVER__COMMAND_SIGNING_KEY_PATH=/var/lib/helm/command-signing.key
RUST_LOG=info,helm_server=info
```

`/etc/systemd/system/helm-server.service`:

```ini
[Unit]
Description=Helm control-plane server
After=network-online.target
Wants=network-online.target

[Service]
EnvironmentFile=/etc/helm/server.env
ExecStart=/usr/local/bin/helm-server
Restart=on-failure
RestartSec=2
DynamicUser=yes
StateDirectory=helm

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload && sudo systemctl enable --now helm-server
journalctl -u helm-server -f          # watch it come up; expect "http listening" + "grpc listening"
```

### Harden before letting anyone in

1. **Rotate the seed admin password.** `bootstrap` seeds
   `admin@helm.local` / `admin`. Log in, then change it via Settings → Users
   (or `helmctl`), or delete and re-invite. Never leave `admin` live.
2. **Rotate the `helm_app` DB password.** Migration `0012` creates the role
   with the password `devpass`. On a real host:
   `ALTER ROLE helm_app PASSWORD '<random>';` and update `DATABASE_URL`.
3. **Back up `/var/lib/helm/`.** Losing `ca.key` means every enrolled cert is
   orphaned; losing `command-signing.key` invalidates queued commands.

---

## Part B — Put it on a private network

```bash
# On the control-plane host AND every Pi:
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up
tailscale ip -4        # note the host's tailnet IP, e.g. 100.x.y.z
```

The agents will talk to the server at `http://<host-tailnet-ip>:50051`. Do
**not** expose `:50051` or `:8080` on a public interface while running in
`insecure` mode.

---

## Part C — Enrol a device

### C.1 — Issue an enrolment token (on the control-plane host)

```bash
DATABASE_URL=postgres://helm_app:CHANGE_ME@localhost:5433/helm \
  helmctl enroll --tenant dev --hostname pi-sala-01 --ttl-hours 24
# prints a one-time token; copy it.
```

The token is single-use and expires (default 24 h). Its SHA-256 is stored;
the raw value is shown once.

### C.2 — Install the agent (on the Pi)

```bash
# Build on a matching arch (or cross-compile / scp a release binary):
cargo build --release -p helm-agent
sudo install -m 0755 target/release/helm-agent /usr/local/bin/
sudo mkdir -p /etc/helm /var/lib/helm-agent
```

`/etc/helm/agent.toml`:

```toml
# mTLS: use https:// so the agent does a TLS handshake. (http:// + insecure
# for the dev/header path.)
server_url = "https://100.x.y.z:50051"   # the host's tailnet IP (must be in the server cert SAN)
tenant     = "dev"
# First-boot only: drop the token here. The agent deletes it after a
# successful enrolment.
enrollment_token_path = "/etc/helm/enrollment.token"
cert_path      = "/var/lib/helm-agent/agent.crt"
key_path       = "/var/lib/helm-agent/agent.key"
ca_bundle_path = "/var/lib/helm-agent/ca.crt"
sample_interval_seconds = 5
# insecure = true   # dev/header path only — see note below
```

> **mTLS vs insecure.** Leaving `insecure` unset/false (the production mode)
> makes the agent enrol on first boot — generate keypair → CSR → receive a
> CA-signed client cert — then connect over mTLS, presenting that cert. The
> server verifies it against the CA and maps the fingerprint to the device.
> Use `https://` in `server_url`, and make sure the host you connect to is in
> the server cert's SAN (see the SAN caveat above).
>
> With `insecure = true` the agent skips enrolment, talks plain HTTP/2
> (`http://`), and identifies by tenant + hostname headers — quick for dev
> fleets on a trusted network, never for production.

Drop the token and start it:

```bash
echo 'PASTE_TOKEN_HERE' | sudo tee /etc/helm/enrollment.token >/dev/null
sudo chmod 600 /etc/helm/enrollment.token
```

`/etc/systemd/system/helm-agent.service`:

```ini
[Unit]
Description=Helm fleet agent
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/helm-agent --config /etc/helm/agent.toml
Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload && sudo systemctl enable --now helm-agent
journalctl -u helm-agent -f      # expect "enrollment successful" then "starting agent"
```

---

## Part D — Verify the whole path

1. **Dashboard:** open `http://<host-tailnet-ip>:8080` (or `:3000` for the
   compose dashboard). Log in.
2. **Fleet:** `pi-sala-01` should appear within ~10 s, status **online**, with
   live CPU/MEM filling in as samples arrive (every 5 s).
3. **Command:** open the device → Commands → **Collect diagnostics**. Watch it
   move `pending → dispatched → succeeded`; expand the row for stdout.
4. **Audit:** the command + the enrolment land in the Audit log.

If all four work, the device is fully operational.

---

## Upgrades & rollback

- **Server:** `systemctl stop helm-server`, swap the binary, run
  `helmctl migrate` if there are new migrations (forward-only — see
  `CLAUDE.md`), `systemctl start helm-server`. Agents buffer locally while the
  server is down; no metric loss for the gap.
- **Agent:** swap the binary and `systemctl restart helm-agent`. The on-disk
  buffer replays once it reconnects.
- **Database restore:** see [`db-restore.md`](db-restore.md).

---

## Observability — distributed traces (optional)

Prometheus metrics (`GET /metrics`) are always on. Distributed **tracing** is
**off by default** and turns on with a single env var pointing the server at an
OTLP collector. With it unset, the server behaves exactly as before — no
exporter, no extra thread (design rationale: [ADR-0007](../adr/0007-observability-stack.md)).

```bash
# Enable: point at an OTLP/HTTP collector. Must be plain http:// — the exporter
# ships without a TLS backend, so run the collector on the same trusted/private
# network (a sidecar, or a tailnet address). Note the HTTP port is 4318
# (OTLP/gRPC's 4317 is NOT what this speaks).
HELM_SERVER__OTLP_ENDPOINT=http://collector:4318

# Optional: head sampling ratio in [0.0, 1.0] (default 1.0 = every trace). An
# upstream-sampled trace is always continued regardless of this value.
HELM_SERVER__OTLP_SAMPLE_RATIO=0.1
```

Spin up a local collector + Jaeger UI to look at traces:

```bash
docker compose -f deploy/compose/otel-tracing.yml up -d
# then run the server with HELM_SERVER__OTLP_ENDPOINT=http://localhost:4318
# and open Jaeger at http://localhost:16686
```

You'll see one trace per HTTP request (named by route template, e.g.
`GET /api/v1/devices/{id}`) and per gRPC RPC (`Enroll`, `RotateCert`, `Stream`,
`FetchAgentBinary`), with `ingest.flush_batch` spans for metric persistence. A
dashboard or agent that forwards a `traceparent` header joins the same trace.
On graceful shutdown the server flushes buffered spans within
`shutdown_grace_seconds`.

---

## Troubleshooting

| Symptom                                             | Likely cause                                          | Fix                                                                     |
| --------------------------------------------------- | ----------------------------------------------------- | ----------------------------------------------------------------------- |
| Agent logs `no client cert and no enrollment token` | not in `insecure` mode, cert missing, token absent    | set `insecure = true`, or drop a fresh token at `enrollment_token_path` |
| Agent logs `unknown tenant dev`                     | tenant slug doesn't exist                             | create the tenant, or match `tenant` in `agent.toml` to a real slug     |
| `enroll failed: invalid or expired token`           | token reused or past TTL                              | issue a new one with `helmctl enroll`                                   |
| Device never appears                                | server unreachable on `:50051`                        | check the tailnet IP + that `GRPC_BIND` is `0.0.0.0`, not `127.0.0.1`   |
| `helmctl bootstrap` hangs on "Waiting for Postgres" | DB not up / wrong port                                | confirm Postgres on the migrator URL's port (compose maps 5433)         |
| Dashboard login fails after rotating secrets        | `JWT_SECRET` changed under a live session             | re-login; tokens are signed with the current secret                     |
| Agent rejected after a long offline period          | client cert fully expired before it could auto-rotate | re-enrol with a fresh `helmctl enroll` token                            |
