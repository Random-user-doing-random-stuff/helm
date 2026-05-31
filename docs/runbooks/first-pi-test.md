# Setup guide — your first Pi test (laptop server + one Pi)

This is the friendly, hold-your-hand version for the exact thing you're doing
right now: **run the Helm server on your Windows laptop, run the agent on one
Raspberry Pi, connect them over Tailscale.** No reflashing, no cloud, no SQL by
hand. ~30 minutes, most of it waiting on a Rust build.

For the production path (systemd units, mTLS, hardening) see
[`deploy.md`](deploy.md). This guide deliberately uses **insecure mode** — see
[the note at the end](#what-this-guide-skips-on-purpose) for what that means and
why it's fine for a private test.

---

## The mental model (read this once)

```
   ┌─ Windows laptop ──────────────┐          ┌─ Raspberry Pi ────────┐
   │  Postgres (Docker)            │          │                       │
   │  helm-server  :50051 (gRPC) ◀─┼──────────┼─ helm-agent           │
   │               :8080  (API/WS) │ tailnet  │  (systemd service)    │
   │  dashboard    :5173 (browser) │          │  collects CPU/mem/…   │
   └───────────────────────────────┘          └───────────────────────┘
```

- The **agent** is just a normal background program on the Pi (a systemd
  service). Nothing gets wiped; you're installing a service like any other.
- The Pi talks to the laptop over **Tailscale**, a private mesh VPN — so you
  don't expose anything to the public internet or fight your home router.
- Metrics flow Pi → laptop continuously; commands (reboot, etc.) flow laptop →
  Pi when you click them in the dashboard.

---

## Prerequisites

**On the laptop (Windows):**
- Rust (`rustup`), Node 20+, Docker Desktop **running**, `pnpm` (via `corepack enable`).
- [Tailscale](https://tailscale.com/download) installed + logged in.

**On the Pi:**
- Any Raspberry Pi OS / Linux that already boots (you do **not** reinstall the OS).
- Tailscale, and a C toolchain for building the agent:
  ```bash
  sudo apt update && sudo apt install -y build-essential pkg-config curl
  ```

---

## Part 1 — Bring up the server (laptop)

From the repo root in PowerShell:

```powershell
.\bootstrap.ps1
```

This starts Postgres in Docker, runs migrations, generates the CA + secrets,
seeds the dev tenant + admin, writes `.env`, and installs dashboard deps. It's
idempotent — safe to re-run anytime.

Then, in **two separate terminals** (both from the repo root):

```powershell
# Terminal 1 — the server
cargo run -p helm-server
#   wait for:  "http listening" and "grpc listening"

# Terminal 2 — the dashboard
pnpm --filter dashboard dev
#   serves on http://localhost:5173
```

Open **http://localhost:5173**, log in with **`admin@helm.local`** / **`admin`**.
You'll see an empty fleet — that's correct, no devices yet.

> **Sanity check (optional):** `cargo run -p helm-cli -- fake-fleet --count 5`
> spins up 5 simulated devices so you can confirm the dashboard works before
> involving the Pi. Refresh — five nodes appear. (They vanish when you stop it.)

---

## Part 2 — Put both machines on Tailscale

Install + log in on **both** the laptop and the Pi (same Tailscale account):

```bash
# On the Pi:
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up
```

Then get the **laptop's** tailnet IP — you'll need it for the Pi's config:

```powershell
# On the laptop:
tailscale ip -4        # e.g. 100.101.102.103
```

Write that `100.x.y.z` down. **Quick proof it works:** from the Pi, run
`ping 100.x.y.z` — you should get replies.

> **Windows Firewall:** the first time `helm-server` binds its ports, Windows
> may pop "Allow helm-server to communicate…" — **click Allow** (private
> networks is enough). If you dismissed it and the Pi later can't connect, open
> the port once from an **admin** PowerShell:
> ```powershell
> New-NetFirewallRule -DisplayName "Helm gRPC" -Direction Inbound -Protocol TCP -LocalPort 50051 -Action Allow
> ```

---

## Part 3 — Install the agent (Pi)

### 3.1 — Build the agent

Clone the repo on the Pi (or `scp` it over), then:

```bash
# Install Rust if the Pi doesn't have it:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Build just the agent (a few minutes on a Pi 4; longer on older models):
cargo build --release -p helm-agent

# Install the binary system-wide:
sudo install -m 0755 target/release/helm-agent /usr/local/bin/
```

<details>
<summary><b>Faster alternative: cross-compile on the laptop</b> (optional)</summary>

You have Docker, so you can avoid the slow on-Pi build with
[`cross`](https://github.com/cross-rs/cross):

```powershell
cargo install cross
# 64-bit Pi OS (most modern Pis — check with `uname -m` → aarch64):
cross build --release -p helm-agent --target aarch64-unknown-linux-musl
# then scp target/aarch64-unknown-linux-musl/release/helm-agent to the Pi.
```
Use `armv7-unknown-linux-musleabihf` instead if `uname -m` shows `armv7l`.
Both targets are already pinned in `rust-toolchain.toml`.
</details>

### 3.2 — Configure it

Create the directories and the config file:

```bash
sudo mkdir -p /etc/helm /var/lib/helm-agent
sudo nano /etc/helm/agent.toml
```

Put this in `/etc/helm/agent.toml` — **replace `100.x.y.z` with your laptop's
tailnet IP from Part 2:**

```toml
insecure   = true                       # dev/test transport (see note at end)
server_url = "http://100.x.y.z:50051"    # ← laptop's TAILNET ip, NOT localhost
tenant     = "dev"
# Absolute path: a systemd service runs from / , so a relative buffer path
# would land in the wrong place.
buffer_path = "/var/lib/helm-agent/buffer.db"
sample_interval_seconds = 5
```

> ⚠️ **The single most common first-test mistake:** leaving `server_url` as
> `localhost`. On the Pi, `localhost` is the Pi itself — it must point at the
> **laptop**. Use the `100.x.y.z` address.

### 3.3 — Run it as a service

Create `/etc/systemd/system/helm-agent.service`:

```ini
[Unit]
Description=Helm fleet agent
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/helm-agent --config /etc/helm/agent.toml
Restart=on-failure
RestartSec=5
StateDirectory=helm-agent

[Install]
WantedBy=multi-user.target
```

Start it and watch the logs:

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now helm-agent
journalctl -u helm-agent -f        # expect "starting agent" then steady sampling
```

> **Why it runs as root:** fleet commands like reboot / restart-service need
> privilege, so the unit runs as root (no `User=`). That also means a dispatched
> `run_script` would run as root — fine for managing your own Pi, just know it.
> To try metrics-only without root, add `User=helm` (after creating the user) —
> but then reboot/restart won't work.

---

## Part 4 — Verify the whole path

1. **Fleet:** refresh the dashboard. Your Pi appears within ~10s (named after
   its hostname), status **online**, with CPU/MEM filling in every 5s.
2. **Live charts:** click the device → live CPU/memory should be moving.
3. **A command:** on the device page, click **Collect diagnostics**. Watch it go
   `pending → running → succeeded`; expand the row to see the output.
4. **Audit:** the command shows up in the **Audit** log.

If all four work — **you have a real fleet.** 🎉 Stop the agent anytime with
`sudo systemctl stop helm-agent`; the Pi goes `offline` in the dashboard.

---

## Troubleshooting

| Symptom | Likely cause | Fix |
|---------|--------------|-----|
| Pi never appears in the fleet | `server_url` still `localhost`, or wrong IP | set it to the laptop's `tailscale ip -4` address |
| `journalctl` shows connection refused / timeout | Windows Firewall, or server not running | allow the firewall prompt / open port 50051 (Part 2); confirm `cargo run -p helm-server` is up |
| Agent logs `unknown tenant dev` | tenant slug mismatch | `tenant` in `agent.toml` must be `dev` (the seeded tenant) |
| Agent exits: can't open buffer / permission denied | relative `buffer_path` under systemd | use the absolute `/var/lib/helm-agent/buffer.db` shown above |
| `ping 100.x.y.z` fails from the Pi | Tailscale not up on one side | `sudo tailscale up` on both; check `tailscale status` |
| Dashboard login fails | server restarted with a new JWT secret | just log in again |
| Device shows but charts are flat | samples not arriving | check the agent log is sampling; confirm `:8080` (API/WS) reachable too |

---

## What this guide skips on purpose

- **mTLS / enrollment tokens.** This guide uses `insecure = true`: the agent
  identifies by tenant + hostname headers and auto-registers, no certificates.
  That's safe **on a private Tailscale network** (only your devices can reach
  the server) and is the same path the test suite exercises. Commands are still
  Ed25519-signed, so a network snoop can't forge them. Do **not** expose the
  server's ports on the public internet in this mode. The production mTLS path
  is in [`deploy.md`](deploy.md).
- **Multiple Pis.** Adding more is just Part 3 again on each one.
- **Running the server as a service.** On the laptop, `cargo run -p helm-server`
  in a terminal is fine for testing. For an always-on host, see `deploy.md`.
