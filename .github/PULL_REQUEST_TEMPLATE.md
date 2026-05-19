<!--
Thanks for contributing! Before you open this PR, please:
  1. Confirm CI passes locally (cargo fmt + clippy + test, pnpm build).
  2. Write the squash-commit-message as the PR title (Conventional Commits).
  3. Link any related issues with "Closes #123".
-->

## What

<!-- One paragraph: what does this change, in plain English. -->

## Why

<!-- The problem this solves, or the goal. Link the issue if one exists. -->

Closes #

## How

<!-- Notable implementation choices reviewers should know about. Skip if obvious from the diff. -->

## Checklist

- [ ] CI is green (`cargo fmt`, `clippy`, `cargo test`, `pnpm build`)
- [ ] PR title follows [Conventional Commits](https://www.conventionalcommits.org/) (e.g. `feat(server): …`)
- [ ] If this changes user-visible behavior: `CHANGELOG.md` updated under `[Unreleased]`
- [ ] If this touches `db/migrations/`: forward-only, no edits to shipped migrations
- [ ] If this touches `proto/`: backwards-compatible (additive); breaking changes go in `helm.v2`
- [ ] If this touches the dashboard: no hex colors — design tokens only
- [ ] New tests added for new behavior (or explained why none were needed)

## Notes for reviewers

<!-- Anything specific you want eyes on, areas of uncertainty, follow-up work, etc. -->
