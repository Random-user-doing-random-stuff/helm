# Testing strategy

> Tests exist to make change safe. The right amount of testing is "enough that
> we can refactor without fear," not "as much as possible."

## The pyramid

We follow the classic test pyramid: lots of fast unit tests, a layer of
integration tests against real dependencies, and a small number of end-to-end
flows.

```text
       ┌──────────────────────────────┐
       │      e2e (Playwright)        │   ← seconds-each; few
       │  login + fleet + device + cmd│
       ├──────────────────────────────┤
       │      integration             │   ← needs Postgres
       │  storage round-trips, bootstrap,│
       │  ingestion ↔ db, enrollment  │
       ├──────────────────────────────┤
       │           unit               │   ← milliseconds-each; many
       │  crypto, alerts, rbac, jwt,  │
       │  buffer, canonical bytes,    │
       │  components, stores          │
       └──────────────────────────────┘
```

## What gets tested where

| Layer                      | Where                                     | What it proves                                                                                                                                                         |
| -------------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Rust unit**              | `#[cfg(test)] mod tests` next to the code | Pure functions, parsers, signers, encoders/decoders. No I/O.                                                                                                           |
| **Rust integration**       | `crates/<crate>/tests/*.rs`               | Storage repos round-trip against a real Postgres. Gated by `HELM_TEST_DATABASE_URL` env var; tests are `#[ignore]`'d by default and run via `cargo test -- --ignored`. |
| **Cross-crate**            | `crates/helm-server/tests/cross.rs`       | Server ↔ agent contracts that _must_ match byte-for-byte (canonical signing bytes, gRPC enum mappings). Failure here = silent breakage in production.                  |
| **Vitest (dashboard)**     | `src/**/*.{test,spec}.ts`                 | Store reducers (toast queue, theme), component output (StatusDot color by status, MetricGauge threshold class).                                                        |
| **Playwright (dashboard)** | `apps/dashboard/tests/e2e/*.spec.ts`      | Happy-path user flows: login, fleet renders with fake-fleet, device detail charts paint, command dispatch goes through.                                                |

## Rules

1. **Unit tests live next to the code.** New module ⇒ open the file ⇒ scroll to bottom ⇒ add `#[cfg(test)] mod tests`. Don't move tests to a sibling file just to "tidy up."
2. **Test the behavior, not the implementation.** Renaming a private helper should not break a test. If it does, the test was probing too deep.
3. **No flaky tests.** A test that "sometimes fails" is worse than no test — it teaches the team to ignore failures. Quarantine (`#[ignore]`) or delete.
4. **Integration tests use a real database.** No mocking PostgreSQL. We have docker-compose; use it.
5. **One assertion concept per test.** A test can have multiple `assert_eq!` lines, but they should all be checking one logical claim. If you find yourself writing "and then…" comments, split the test.
6. **Names describe the case.** `test_signature_verifies_after_roundtrip` beats `test_sign`.

## What we deliberately don't test

- **Generated code** (`helm-proto`): the generator is upstream's responsibility.
- **Glue layers we can change in seconds.** A four-line `From` impl with no logic is not worth a test.
- **Logging output.** It's not a contract.
- **Implementation details** of third-party crates. Trust them or replace them.

## Running

```bash
# Rust — all unit tests, fast
cargo test --workspace

# Rust — including integration tests (needs Postgres up)
docker compose -f deploy/compose/docker-compose.yml up -d postgres
HELM_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:5433/helm \
  cargo test --workspace -- --ignored

# Dashboard — unit
pnpm --filter dashboard test

# Dashboard — e2e (requires server + dashboard running)
pnpm --filter dashboard test:e2e
```

CI runs `cargo test --workspace` and `pnpm --filter dashboard test` on every
PR. Integration and e2e are wired but not yet gating; see the CI workflow.

## Coverage

We don't enforce a coverage percentage. Instead, two heuristics:

- **The "would I be scared to delete this?" test.** If a function feels load-bearing, it should have tests that fail when the function lies.
- **Bug-driven coverage.** When a bug ships, the fix PR also adds the test that would have caught it. Over time, this targets coverage where it matters.

## Property-based tests

In `crates/helm-core/src/protocol.rs` we use `proptest` to fuzz the
canonical signing bytes:

```bash
cargo test -p helm-core protocol::tests
```

Three properties run ~256 random cases each:

1. `canonical_is_deterministic` — same inputs always yield the same bytes.
2. `canonical_always_begins_with_version_tag` — the version prefix is
   non-negotiable.
3. `signature_verifies_iff_canonical_unchanged` — sign with a random key,
   verify the original; perturb the timestamp and confirm verification
   fails (unless the perturbation collides, which proptest skips).

When a property regresses, proptest shrinks the failing input to a
minimal example. The seed of any failure is persisted under
`crates/<crate>/proptest-regressions/` and re-tried on every run.

## Mutation testing

We run `cargo-mutants` on the alert engine because it's pure logic on the
hot path (every metric sample passes through it):

```bash
cargo install cargo-mutants --locked
cargo mutants -p helm-server \
  --file "crates/helm-server/src/alerts/rules.rs" \
  --file "crates/helm-server/src/alerts/state.rs"
```

Last sweep: **25 caught / 4 missed**, and the missed ones are documented
trade-offs:

- `rules.rs:23:52` — replacing `<` with `<=` in the EPSILON float check.
  Indistinguishable in practice (a value lands exactly at the boundary
  with probability ~0).
- `rules.rs:30` — `load()` is gated by Postgres; covered by the
  integration suite, not by unit tests.
- `state.rs:21:33` and `state.rs:23:18` were caught after we added the
  `cutoff_uses_subtraction_not_division` and
  `sample_exactly_at_cutoff_is_retained` tests.

When mutants regress in CI (not yet wired), the PR's author owns either
killing the mutant with a test or documenting why it's a wash.

## Roadmap

- [ ] Playwright e2e for the four core flows.
- [ ] Mutation testing in CI as a non-blocking signal (it's too slow to
      gate merges, but a weekly run + a comment-bot would catch drift).
