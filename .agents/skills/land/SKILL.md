---
name: land
description: "Verify, run a cold EGM pre-land audit, commit with DCO, land, and clean up a worktree."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>`, optional `--direct` or `--refinery`, optional `--reviewed-head <40-hex>`).

1. Confirm you are inside a dedicated worktree (`$SRX_WORKTREE_ROOT` or `<repo-parent>/worktrees`) or an external fork feature branch. Do not commit directly on a shared primary `main` checkout.
2. Run deterministic `Bucket D` checks:
   - `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask backlog check`
   - `cargo xtask flow agents check`, `cargo xtask validate`
   - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` for each touched crate.
3. Run a cold EGM pre-land audit in parallel (`egm-codebase-details`, `egm-design`, `egm-style`, `egm-synthesizer`) on `git diff origin/main..HEAD`.
   Skip this audit only when `--reviewed-head` matches live `git rev-parse HEAD`.
   Block landing on unresolved `DAMAGING` or high-severity `CONCERN` findings.
   `Bucket D` governs `Bucket N`. If offline under `AirgapLocal`, log `AvailabilityHold` (`Skipped` advisory).
4. Stage only explicitly owned paths. Do not run `git add -A` or `git add .`.
5. Commit atomic logical changes with `git commit -s -m "<type>(<scope>): <summary>"` (DCO 1.1).
   Do not pass `--no-verify`. Do not pass `--no-gpg-sign` for maintainer commits.
6. Choose landing mode:
   - **External fork PR:** Push your feature branch to your fork and open a pull request.
   - **Parallel worker mode (default):** Run `cargo xtask flow enqueue <slug>`, `cargo xtask flow step`, and `cargo xtask flow stage-push` onto `refs/heads/refinery/verified`. Hand off `(tree_oid, base_oid)` to `/promote`.
   - **Direct maintainer mode (`--direct`):** Run `git fetch origin`, `git rebase origin/main`, re-run checks if `origin/main` moved, and push with `git push origin HEAD:main`. Never force-push.
7. For direct maintainer pushes, verify signature and email `sarvex.jatasra@gmail.com` with `git log -n 1 --format=fuller --show-signature`.
8. Remove any finished worktree with `cargo xtask flow cleanup <slug>`. Report commit SHA, test results, and EGM status.

<!-- srx:door:generated -->
