---
name: start
description: "Start a dedicated Sharbh worktree or fork branch with a cold EGM kickoff check."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>` and optional `--branch`, `--base <ref>`, `--owner <id>`).

1. Run `cargo xtask flow doctor`. Stop if `git` or `cargo` is missing.
2. Derive a lowercase slug (`a-z`, `0-9`, `-`, 1 to 48 bytes) from `<argument>` or ask the user for one.
3. For a dedicated worktree, run `cargo xtask flow start <slug> [--branch] [--base origin/main] [--owner <id>]`.
   External fork contributors may work on a standard feature branch in their fork.
4. Confirm inside the active checkout:
   - `git config user.name` and `git config user.email` are non-empty.
   - `git config core.hooksPath` equals `.githooks`.
   - When using the founder SSH key in `.srx/allowed_signers`, confirm `user.email` equals `sarvex.jatasra@gmail.com`, `gpg.format` equals `ssh`, and `commit.gpgsign` equals `true`.
5. List the exact files this task owns and linked `specs/` or `adr/` contracts. Do not edit files outside that scope.
6. Run a cold EGM kickoff check in parallel (zero prior reasoning shared):
   - `egm-implementation-readiness`: verify entry prerequisites, concrete test targets, and unambiguous scope.
   - `egm-zoom-out`: flag scope creep, duplicate helpers, and cross-session file overlap.
   If subagents are unavailable offline under `AirgapLocal`, log `AvailabilityHold` (`Skipped` advisory).
7. Resolve any kickoff blocker before edits begin. Report the worktree or branch path, base SHA, and EGM kickoff status.

<!-- srx:door:generated -->
