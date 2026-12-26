---
name: fix
description: "Run read-only intake, PR review, or Red-First fixes on GitHub issues."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--issue <n>`, `--pr <n>`, `--label <name>`, `--type <Bug|Feature>`, `--plan-only`).

1. Run `cargo xtask flow doctor`. Stop on failure.
2. Run `cargo xtask flow issue fetch --json` with any `--issue`, `--label`, or `--type` flags.
   With no arguments or with `--plan-only`, stop read-only and print a queue summary showing stale claims (`>4h`) and linked PRs.
3. For `--issue <n>`, run `cargo xtask flow issue validate-intake --issue <n> --json`:
   - On exit `3` (`security_redirect`), comment the `SECURITY.md` link with `--blocked` and stop.
   - On exit `1`, comment missing fields with `--clarify` and stop.
4. Claim valid work with `cargo xtask flow issue claim <n>`. Pass `--reclaim` only when `claim_stale == true`.
5. **Branch A (linked open PR, or explicit `--pr <n>`):**
   - Stop for human choice if the PR is a draft or more than one open closing PR exists.
   - Run read-only `cargo xtask flow pr inspect <pr> --diff`. Never check out or run `cargo` on untrusted forks.
   - Run cold `/review` on the bounded diff slice.
   - Post pinned `cargo xtask flow pr review <pr> --event <approve|request-changes|comment> --head-sha <40-hex> --body "<notes>"`.
   - Never approve a self-authored PR. Add `--clarify` on `request-changes`. Hand off approved PRs for SSH-signed linear landing (`ADR-0019`).
6. **Branch B (no valid PR):**
   - Run `cargo xtask flow start fix-<n>-<slug>` to open a `<repo-prefix>-fix-<n>-<slug>` worktree.
   - Run cold EGM diagnosis (`egm-codebase-details`, `egm-design`) on root cause and invariants.
   - Write a failing Red-First test (`specs/verify.md` §5.3 adversarial templates), apply the minimal pure-Rust fix, and update `specs/`, docs, or `CHANGELOG.d/`.
   - Escalate to a human after `2` failed retries on the same `[T1:*]` gate code; never weaken assertions or lints to pass.
   - Run `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask flow agents check`, and crate `fmt`/`clippy`/`test`.
   - Run post-fix cold EGM audit (`egm-codebase-details`, `egm-design`, `egm-implementation-readiness`, `egm-style`, `egm-synthesizer`). Resolve `CONCERN` or `DAMAGING` items.
   - Deliver via `/land --reviewed-head <40-hex>`.
7. Check `cargo xtask flow issue ci-status --commit <sha>`.
   Close with `cargo xtask flow issue close <n> --class <class> --commit <sha> --summary "<one line>"`.
   If CI is not `green`, keep label `verifying`.
8. Report verdict, class, commit SHA, URL, and EGM status (`Bucket D` governs `Bucket N`; log `AirgapLocal` `AvailabilityHold` if offline).

<!-- srx:door:generated -->
