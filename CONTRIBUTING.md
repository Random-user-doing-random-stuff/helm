# Contributing to Helm

First off — thanks for taking the time. This guide covers everything you need to get productive.

## TL;DR

```bash
# One-time setup (Rust + Node + Docker required)
./bootstrap.sh           # or .\bootstrap.ps1 on Windows

# Pick a task, branch off main, push, open PR
git switch -c feat/your-thing
# … make changes …
cargo fmt && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
git commit -m "feat(server): add device search endpoint"
git push -u origin feat/your-thing
gh pr create     # or open in browser
```

## Branch strategy — trunk-based

- `main` is always deployable. Every commit on `main` passes CI.
- Work happens on **short-lived feature branches** off `main` — aim for < 3 days, ideally < 1 day.
- All changes land via **Pull Request**. At least one approval is required before merge.
- We **squash-merge** by default. The squash commit message becomes the canonical history entry — make it good.

Branch naming convention:

```text
<type>/<short-description>

feat/device-search
fix/cert-expiry-race
chore/bump-tokio
docs/threat-model-update
```

## Commit messages — Conventional Commits

The squash commit follows [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<scope>): <subject>

[body]

[footer]
```

**Types:**

| Type       | When                          |
| ---------- | ----------------------------- |
| `feat`     | New user-facing functionality |
| `fix`      | Bug fix                       |
| `docs`     | Documentation only            |
| `refactor` | No behavior change            |
| `perf`     | Performance change            |
| `test`     | Adding / fixing tests         |
| `chore`    | Tooling, deps, build config   |
| `db`       | Schema migration              |
| `proto`    | gRPC contract change          |
| `ci`       | CI / pipeline changes         |

**Scopes** (optional but encouraged): `agent`, `server`, `cli`, `dashboard`, `proto`, `db`, `deploy`.

**Examples:**

```text
feat(server): add bulk command dispatch endpoint
fix(agent): handle stream reconnect with stale seq
db: add helm.device_groups (ADR-0007)
proto: add Heartbeat message to AgentMessage oneof
docs: clarify enrollment token lifecycle
```

## Pre-PR checklist

Before opening a PR, please ensure:

- [ ] `cargo fmt` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes locally
- [ ] If you touched the dashboard: `pnpm --filter dashboard build` succeeds
- [ ] If you touched `.proto` files: regeneration is automatic via `build.rs`, but verify both `helm-server` and `helm-agent` still build
- [ ] If you touched migrations: see the [migration rules](#migration-rules) below
- [ ] If you touched UI components: no hex colors — only design tokens from `apps/dashboard/src/lib/tokens/`
- [ ] Updated `CHANGELOG.md` under `[Unreleased]` if your change is user-visible

CI runs the same checks. PRs cannot merge with red CI.

## Git hooks

`bootstrap.{sh,ps1}` points git at the repo's hooks (`core.hooksPath=.githooks`).
If you cloned without bootstrapping, install them with `just hooks` or:

```bash
git config core.hooksPath .githooks
```

Two hooks, split by cost so commits stay fast:

- **pre-commit** (every commit, sub-second): secret scan via `gitleaks` on the
  staged diff, `cargo fmt --check` if Rust is staged, `prettier --check` on
  staged dashboard files. `gitleaks` is optional locally — if it's not on
  `PATH` the local scan is skipped with a warning; the authoritative scan is a
  dedicated CI job (`gitleaks-action`) that always runs. Install gitleaks
  locally for fast feedback: <https://github.com/gitleaks/gitleaks>.
- **pre-push** (before code leaves your clone): `cargo fmt --check`, full
  `cargo clippy -D warnings`, the Rust test suite (`cargo nextest` if present,
  else `cargo test`), and the dashboard lint + vitest. Mirrors CI.

Bypass when you must: `git commit --no-verify` / `git push --no-verify`, or
set `HELM_SKIP_HOOKS=1` for a single command.

## Migration rules

The schema in `db/migrations/` is **forward-only in production**. Two hard rules:

1. **Never edit a migration that has shipped.** Add a new one.
2. **Don't drop a column in the same release you stop using it.** Stop reading it first; drop it in the next release. This guarantees zero-downtime deploys with rolling agents.

To add a migration:

```bash
cargo run -p helm-cli -- migrate            # apply current schema
# create new file db/migrations/00NN_my_change.up.sql (and .down.sql for dev)
# describe your change in the up file; the down file is dev-only convenience
cargo run -p helm-cli -- migrate            # apply the new one
```

The `helm.audit_log` table is **append-only** — never write `UPDATE` or `DELETE` against it. Triggers will reject the operation; ensure your code paths don't try.

## Adding REST endpoints

Every endpoint under `/api/v1` must show up in `/docs`. The Swagger UI
is generated from `utoipa` annotations on the handler — there is no
separate spec file. When you add an endpoint:

1. Put `#[utoipa::path(...)]` on the handler with `tag`, `path`, `params`,
   `request_body`, `responses`, and `security(("bearer" = []))` for authed
   routes.
2. Derive `ToSchema` on any new response/request DTOs (and `IntoParams`
   on query structs).
3. Register the handler in `paths(...)` and the DTOs in
   `components(schemas(...))` in `crates/helm-server/src/api/openapi.rs`.

Step 3 is the only common gotcha — the route works at runtime but is
invisible in `/docs` unless it's registered.

## Adding gRPC fields

The gRPC schema (`proto/helm/v1/*.proto`) is the source of truth. Both Rust and TS clients regenerate from it.

- **Adding fields is safe** — they default to zero/empty for older peers.
- **Renaming or repurposing fields is breaking** — instead, add a new field number and stop reading the old one.
- **Removing a service method or message is breaking** — add a new version (`helm.v2`) before deprecating `helm.v1`.

Remember the [compatibility matrix](docs/architecture/compatibility.md): the server must accept agents N-2 versions back.

## Code style

### Rust

- `rustfmt` is authoritative. Don't fight it.
- `clippy` warnings are errors in CI.
- Prefer `?` over `unwrap()` outside of tests and `main`.
- Newtypes over raw IDs: use `helm_core::DeviceId`, not `Uuid`.
- Error types per module use `thiserror`; top-level `main` uses `anyhow`.
- Async: keep `Send` bounds. Don't hold `MutexGuard` across `.await`.

### Svelte / TypeScript

- Svelte 5 with runes (`$state`, `$derived`, `$props`). No legacy reactive statements.
- TypeScript strict mode. No `any`.
- CSS: only design tokens from `$lib/tokens/`. The pre-commit lint will reject hex literals in `.svelte`.
- One component per file; named after the file (`StatusDot.svelte` exports `<StatusDot />`).

## Testing

- Unit tests live next to the code (`#[cfg(test)] mod tests`).
- Integration tests touching the DB go in `tests/` and require `DATABASE_URL` pointing at a test database.
- Fixtures live in `crates/helm-testkit`.
- The dashboard uses Vitest for unit tests, Playwright for e2e.

Run everything:

```bash
cargo test --workspace
pnpm --filter dashboard test
pnpm --filter dashboard test:e2e   # requires the server running
```

## Adding an ADR

If your change is architecturally significant (new service, new dependency category, major design choice), write an Architecture Decision Record:

1. Copy the template from an existing ADR in `docs/adr/`.
2. Number it sequentially: `NNNN-short-slug.md`.
3. Status starts as `Proposed`. Update to `Accepted` after merge.
4. Cross-link from the PR description.

## What needs doing

Check the [issues](../../issues) labelled `good first issue` or `help wanted`. If you're not sure where to start, open an issue with the `question` label and we'll point you somewhere.

## Reviews

- Be kind. Assume good intent.
- Ask for clarification before suggesting changes.
- Approve when **you would be comfortable merging this yourself**. Anything less, request changes with specifics.
- Reviewers can hit "Approve" even with nits — let the author decide whether to address them or merge.

## Releasing (maintainers)

1. Update `CHANGELOG.md`: move `[Unreleased]` content under a new dated version.
2. Bump versions in `Cargo.toml` (workspace) and `apps/dashboard/package.json`.
3. Tag: `git tag -a v0.x.y -m "Helm v0.x.y"` and push the tag.
4. GitHub Actions builds release artifacts (server image, agent musl binaries for arm64/armv7).

## Questions

Open a GitHub Discussion or ping in the team chat. Don't hesitate.
