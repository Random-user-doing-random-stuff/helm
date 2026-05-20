# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial scaffold: Rust workspace (`helm-agent`, `helm-server`, `helm-cli`, `helm-core`, `helm-proto`, `helm-testkit`).
- SvelteKit 5 dashboard with design tokens, `StatusDot`, `MetricGauge`, `Button`, `Badge` primitives.
- PostgreSQL 16 + TimescaleDB schema (12 migrations): tenants, users, devices, commands, alerts, audit log, metrics hypertable, continuous aggregates, internal outbox, RLS policies, application roles.
- gRPC contract under `proto/helm/v1/`: `AgentService` with `Enroll` + bi-directional `Stream`.
- One-shot setup: `bootstrap.{ps1,sh}` wraps `helmctl bootstrap` (CA generation, JWT secret, dev tenant + admin seed).
- `--insecure` gRPC mode for dev/CI — identifies devices via metadata headers instead of mTLS.
- `helmctl fake-fleet` synthetic-metrics simulator for load tests and UI demos.
- ADRs 0001–0004 (Rust on edge, gRPC streaming, TimescaleDB, monorepo), threat model, compatibility matrix.

### Notes

This is the pre-1.0 scaffold. Public APIs may change between minor versions until 1.0.

[Unreleased]: https://github.com/Random-user-doing-random-stuff/helm/commits/main
