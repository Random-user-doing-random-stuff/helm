# Threat Model — Helm

Targets and the most relevant attacks, scoped to the MVP.

## Assets

1. **Device fleet root access** — a compromised server with the wrong design could reboot or run scripts on thousands of production devices.
2. **Telemetry data** — operational, but can leak workload patterns and hardware fingerprints.
3. **Audit trail** — must be tamper-evident.
4. **Authentication credentials** — admin sessions, agent certs, enrollment tokens.

## Adversaries

| Adversary                | Capability        | What we defend against                        |
| ------------------------ | ----------------- | --------------------------------------------- |
| Network attacker         | Sniff, MITM       | mTLS end-to-end                               |
| Compromised server       | Full server state | Allow-list compiled in agent; signed commands |
| Compromised admin laptop | Steal JWT         | Short token TTL; TOTP for destructive ops     |
| Compromised device       | Forge data        | Per-device cert; rate limits; audit           |
| Insider with DB access   | Read or alter     | Append-only audit; hash chain; RLS            |

## Surfaces & mitigations

### Enrollment

- One-time token, hashed at rest, short TTL (default 24h).
- Bound to tenant; optionally to a hostname hint.
- Audit `device_enrolled` records who issued the token.

### Command execution

The most dangerous code path.

- Agent has compile-time allow-list of kinds (`Kind` enum in `commands/allowlist.rs`).
- Custom scripts are only executable if their SHA-256 already exists in `/etc/fleet/scripts/` — provisioned out-of-band (Ansible/image baking).
- Server signs every command with Ed25519; agent verifies before executing.
- Destructive kinds (`reboot`, `shutdown`, `update_agent`) require fresh 2FA on the issuing session.
- Bulk commands require explicit typed confirmation in the UI.

### Audit log

- `helm.audit_log` is append-only via triggers (`prevent_audit_mutation`).
- Each row's `entry_hash` chains the previous row's hash. Tampering with any row breaks the chain from there onward.
- DB role `helm_app` has `INSERT` only; `UPDATE`/`DELETE` are revoked.

### Tenant isolation

- Application enforces `tenant_id` filter in every query.
- RLS policies (migration 0011) enforce it again at the DB level as defense-in-depth.

## Known limitations (MVP)

- No HSM-backed signing keys; Ed25519 key lives on the server filesystem.
- No CRL/OCSP distribution to agents (revoked certs are still rejected by the server because they're flagged in `helm.device_certificates.revoked_at`).
- Agent does not verify the server's signing key fingerprint at first boot — bootstrap is TOFU. To be addressed in v1.

## Out-of-scope (deliberately)

- DDoS protection at the edge (deploy behind Cloudflare or similar).
- Insider threats with `helm_migrator` access — they can do anything; restrict to bastion access only.
