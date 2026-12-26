---
name: ship
description: "Pick a backlog feature, run two-wave EGM review and tests, and release."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `<key>`, `--epic <key>`, `--milestone <m>`, `--bump alpha|beta|rc|graduate|patch|minor|major`, `--release none`, `--dry-run`).

1. Run `cargo xtask flow doctor` and `cargo xtask backlog check`. Stop on failure.
2. Select a ready feature from `plan/tasks/`:
   - If `<key>` is given, run `cargo xtask backlog show <key>`. Otherwise run `cargo xtask backlog next` (with any `--epic` or `--milestone` filter).
   - Run `cargo xtask flow start feat-<key>` and claim the task with `cargo xtask backlog pick <key>`.
3. Wave 1 (Pre-code EGM design and readiness):
   - Read `plan/tasks/<key>.md`, linked `specs/`, `adr/`, and `features/freeze.md` rows. Confirm `AGENTS.md` license and security rules.
   - Run parallel cold Goldfish (`egm-design`, `egm-zoom-out`, `egm-implementation-readiness`, `egm-inventive-catalyst`) + `egm-synthesizer` (zero shared reasoning).
   - Resolve contradictions, lock clean-room design, and freeze the test matrix before edits. Log `AirgapLocal` `AvailabilityHold` if offline.
4. Implement in pure Rust with Red-First tests (`specs/verify.md` §5.3 templates):
   - Write failing unit (logic, bounds, invariants) and integration tests (happy, error, idempotency, fail-closed security/redaction) first.
   - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo check --no-default-features -p srx-proto`.
   - Escalate to a human after `2` failed retries on the same `[T1:*]` gate code; never weaken assertions or lints to pass.
5. Complete the task and run `Bucket D` gates:
   - Add an ASD-STE100 entry at `CHANGELOG.d/<key>.md`.
   - Run `cargo xtask backlog set-status <key> done` and `cargo xtask backlog sync`.
   - Run `cargo xtask validate`, `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`, `cargo xtask flow agents check`, and `cargo xtask package --target all --dry-run`.
6. Wave 2 (Post-code EGM audit before guarded release):
   - Run parallel cold Goldfish (`egm-codebase-details`, `egm-design`, `egm-comprehension`, `egm-style`) + `egm-synthesizer` on diff, tests, `CHANGELOG.d/<key>.md`, and release preview.
   - Resolve `CONCERN`/`DAMAGING` items and re-run tests (`Bucket D` governs `Bucket N`; log `AirgapLocal` `AvailabilityHold` if offline).
   - Commit atomic changes in the worktree (SSH-signed, active hooks).
7. Prepare a guarded release:
   - Default to `--release none` in `0.0.x`; push via `srx-flow stage-push` for `/promote` (`(tree_oid, base_oid)`). Reserve `/land --direct` for maintainer-only pushes.
   - For `>= 0.1.0-alpha.1`, pass the Usable ADE gate (`cargo xtask release status`).
   - Run `cargo xtask release prepare --bump <tier> --dry-run` (`patch` pre-ADE, `alpha` after gate).
   - Show tests, EGM, version, changelog, and packager plan. Ask maintainer before write/tag/push. Stop on `--dry-run`.
8. After explicit human confirmation:
   - Run `cargo xtask release prepare --bump <tier>`; commit `chore(release): v<version>`.
   - Rebase onto `origin/main`, push `HEAD:main`, sign `git tag -s v<version> -m "Release v<version>"`, push tag. Never force-push.
   - Run `cargo xtask flow cleanup feat-<key>`. Report key, tests, EGM, version, SHA, and tag.

<!-- srx:door:generated -->
