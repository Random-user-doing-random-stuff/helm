# Security Policy

Helm runs privileged code on edge devices. A vulnerability here can mean someone reboots, wipes, or backdoors an entire fleet. We take this seriously and so should reporters.

## Supported versions

While the project is pre-1.0, only the latest release on `main` is supported. After 1.0 we will publish a support matrix here.

| Version                  | Supported |
| ------------------------ | --------- |
| `main` (HEAD)            | ✅        |
| Tagged releases < latest | ❌        |

## Reporting a vulnerability

**Do not open a public GitHub issue.**

Use one of these channels:

1. **Preferred:** [GitHub Security Advisory](../../security/advisories/new) — private to maintainers, supports CVE assignment.
2. **Alternative:** email the maintainers directly (see `git log` for current addresses).

Please include:

- A clear description of the issue and its impact.
- Steps to reproduce, ideally as a minimal test case.
- Affected versions / commits.
- Any mitigations you've identified.

## Response timeline

| Stage                    | Target                                                     |
| ------------------------ | ---------------------------------------------------------- |
| Acknowledge receipt      | within 48 hours                                            |
| Initial assessment       | within 7 days                                              |
| Patch or mitigation plan | within 30 days for High/Critical; 90 days for Low/Medium   |
| Public disclosure        | coordinated with the reporter; typically after a fix ships |

We follow a **90-day disclosure deadline** by default. Critical issues may have shorter or longer windows depending on severity and patch complexity.

## What counts as a vulnerability

In scope:

- Authentication / authorization bypass on the server, dashboard, or gRPC API.
- Privilege escalation on the agent (e.g., executing commands outside the compile-time allow-list).
- Tamper-evident audit log bypass (forging or silently deleting `helm.audit_log` entries).
- Tenant isolation breaks (one tenant reading or writing another tenant's data).
- Cryptographic flaws: weak signing, predictable tokens, cert validation issues.
- Remote code execution via crafted gRPC payloads or HTTP requests.
- SQL injection, command injection, path traversal.

Out of scope (won't fix, please don't report):

- Issues that require root on the device the agent is already running on.
- Denial-of-service against an individual device (devices can already restart themselves).
- Reports of "TLS 1.2 / weak cipher allowed" without a working downgrade attack.
- Best-practice recommendations without an exploit.
- Vulnerabilities in third-party dependencies — please report those upstream and we will follow.

## Rewards

We do not currently run a bug bounty program. We do credit reporters in release notes if they wish.

## Cryptography

Helm uses well-reviewed primitives via established Rust libraries:

- **TLS:** `rustls` (no OpenSSL).
- **mTLS certs:** `rcgen` (ring-backed).
- **Command signing:** Ed25519 via `ed25519-dalek`.
- **Password hashing:** Argon2id via `argon2`.
- **JWT:** HS256 via `jsonwebtoken` (HS512 / asymmetric on the roadmap).
- **Audit hash chain:** SHA-256 via pgcrypto.

We are not in the business of rolling our own crypto.

## Threat model

See [`docs/architecture/threat-model.md`](docs/architecture/threat-model.md) for the formal threat model. Reports that demonstrate breaks against the assumptions documented there are especially welcome.
