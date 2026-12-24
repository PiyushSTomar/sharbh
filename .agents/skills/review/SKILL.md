---
name: review
description: "Run a read-only cold EGM Goldfish swarm review against Sharbh invariants."
disable-model-invocation: true
---

Arguments: `<argument>` (commit SHA, branch range, `HEAD`, or `--pr <n>`; optional `--full`).

This door is strictly read-only. Do not write to GitHub or Git.

1. Inspect only the target diff and affected contracts. Avoid unrelated workspace state.
   For `--pr <n>`, call read-only `cargo xtask flow pr inspect <n> --diff`. Never check out or run `cargo` on untrusted fork branches.
2. Launch parallel zero-context Goldfish subagents with zero prior reasoning shared:
   - Focused diffs (minimum 4 lenses): `egm-design`, `egm-codebase-details`, `egm-implementation-readiness`, `egm-style`.
   - Specs, architecture, major diffs, or `--full` (all 8 lenses): add `egm-zoom-out`, `egm-comprehension`, `egm-inventive-catalyst`, `egm-structural`.
   - Compile deduplicated findings through `egm-synthesizer`.
   If subagents are unavailable offline under `AirgapLocal`, record `AvailabilityHold` (`Skipped` advisory).
3. Audit every changed file against Sharbh invariants:
   - License allowlist (`deny.toml`, `AGENTS.md` Section 1); zero copyleft or source-available code copied.
   - Clean-room pure Rust with zero third-party deps in `srx-xtask`, `srx-docgen`, `srx-track`, `srx-flow`, `srx-research`, and `srx-dossier`.
   - `#![forbid(unsafe_code)]`, `rust_2018_idioms`, and zero `unwrap`/`expect` calls.
   - ASD-STE100 Issue 9 prose in docs, specs, door templates, CLI help, and error text.
   - Fail-closed defaults, `K-INV-12` secret redaction, zero raw host paths leaked, and regression tests.
4. Assign one verdict (`Bucket D` governs `Bucket N`, max disposition `Hold`):
   - `SAFE`, `SAFE-WITH-NOTES`, `CONCERN`, or `DAMAGING`.
5. State that the review is blind by attestation, not sandbox-isolated. Record per-lens status (`ran` or `AvailabilityHold`).
6. Route `CONCERN` and `DAMAGING` items forward through `/fix` with reproduction steps.
7. Output a deduplicated table: lens, file, invariant, finding, severity, and verdict.

<!-- srx:door:generated -->
