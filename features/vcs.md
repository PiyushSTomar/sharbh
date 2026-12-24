# Feature Spec: Native VCS, Git 3.0, and Refinery

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-vcs`, `srxd`
* **ADRs:** [ADR-0002](../adr/0002-crdt.md)
* **References:** [Feature Matrix](./matrix.md) | [Orca](../dossiers/orca/README.md) | [Code2Prompt](../dossiers/code2prompt/README.md)

`srx-vcs` prepares Sharbh for Git 3.0 (`SHA-1` and `SHA-256`), fast Copy-on-Write worktrees, and atomic multi-state checkpoints.

---

## 1. Core Mechanisms

* **Dual-backend VCS:** Use pure-Rust `gix` for fast lock-free repository reads and object diffs. Delegate writes safely to optional `git` CLI (`GPL-2.0` external `Interop`) or `jj`.
* **Git 3.0 readiness:** Support both `SHA-1` and `SHA-256` object formats cleanly inside internal `ObjectId` and `ChangeId` newtypes.
* **Copy-on-Write (CoW) worktrees:** Spawn isolated agent worktrees with APFS `clonefile` (macOS) or `FICLONE` reflinks (Linux) so parallel DAG tasks share disk blocks.
* **Refinery local merge queue:** Validate each ready worktree through required verification lanes before landing commits onto the target branch.
* **Two-phase `HolisticCheckpoint`:** Commit DB branch, VCS snapshot, flat-log offset, and memory snapshot under one logical `ChangeId`. Append-only `srx-audit.db`, breaker, and `srx-oracle.db` ledgers never rewind.
* **Four single-writer SQLite databases:** Separate `srx-kernel.db`, `srx-audit.db`, `srx-index.db`, and `srx-oracle.db`. Mirror audit intents from `srx-kernel.db` via a transactional outbox because SQLite WAL `ATTACH` does not commit atomically across files.
* **Pluggable `DbBranchProvider`:** Default to local SQLite snapshots; support optional `Dolt`/`DoltgreSQL` or `Neon` branches as external `Interop`.

---

## 2. Trade-offs and Mitigations

* **Non-CoW filesystems:** Fall back to sparse worktrees or standard clones cleanly when `clonefile` or `FICLONE` returns `EXDEV` or `ENOTSUP`.
* **Cross-DB migration safety:** Hold an exclusive startup lock, create a `VACUUM INTO` backup, bump `PRAGMA user_version`, use transactional DDL, and restore on error.

---

## 3. Verification Targets

* Run `ChangeId` rollback tests confirming code and kernel state rewind while `srx-audit.db` and `srx-oracle.db` remain monotonic.
* Verify `SHA-256` Git repository reads, diffs, and worktree isolation in CI.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2404.05427v3`](https://arxiv.org/abs/2404.05427v3) | `adopt` | [agents](../research/agents.md) | `AutoCodeRover` motivates clean patch isolation and AST-grounded diffs. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Merge and state drift in parallel swarms require strict worktree isolation. |
| [`10.1145/3380787.3393680`](https://doi.org/10.1145/3380787.3393680) | `baseline` | [editor](../research/editor.md) | Chronofold models contiguous change-history tracking for atomic rewinds. |
