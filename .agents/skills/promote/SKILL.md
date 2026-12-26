---
name: promote
description: "Run a cold EGM wave audit and promote a verified Refinery wave to origin/main."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--max-batch <n>`, `--max-bisect-depth <n>`, `--dry-run`).

1. Inspect the queue with `cargo xtask flow status --max-batch <n>`.
2. Run `cargo xtask flow step --max-batch <n> --max-bisect-depth <d>` to fold `CHANGELOG.d/` fragments and stage unsigned atomic commits via `cargo xtask flow stage-push` onto `refs/heads/refinery/verified`.
   Stop if attribution reports `CodeDefect`, `ToolchainFault`, or `ConflictWaiting`.
3. Run `cargo xtask flow promote` to print the deterministic wave manifest (`verified_ref`, `head_oid`, `tree_oid`, `base_oid`, and commit list). Confirm `(tree_oid, base_oid)` matches remote `CiTier 1`.
4. Run full `Bucket D` batch gates on the verified tip:
   - `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask docs deferred-check --base-ref origin/main`
   - `cargo xtask track check`, `cargo xtask backlog check`, `cargo xtask flow agents check`, `cargo xtask validate`
   - `cargo test` for touched crates.
5. Run a cold EGM wave audit in parallel (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-implementation-readiness` compiled by `egm-synthesizer`) on `git diff origin/main..refinery/verified`.
   Flag cross-branch interaction bugs, schema or dependency drift, and invariant regressions.
   `Bucket D` governs `Bucket N`. Log `AirgapLocal` `AvailabilityHold` explicitly if offline.
6. Stop under `--dry-run`. Otherwise present the manifest and EGM wave summary to the human maintainer to confirm `tree_oid` and the commit list.
7. Create one SSH-signed wave commit bound to the approved `(tree_oid, base_oid)` and push linearly to `origin/main`. Never force-push.
8. Run `cargo xtask flow sweep` to remove clean merged worktrees past idle age. Report promoted SHA, `tree_oid`, constituent commits, sweep count, and EGM status.

<!-- srx:door:generated -->
