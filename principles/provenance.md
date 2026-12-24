# P-05: Tamper-Evident Provenance and Holistic Reversibility

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 2 — Epistemic Integrity
* **Scope:** Dual temporal planes, pre-hash-chain secret scrub, four single-writer SQLite DBs, `HolisticCheckpoint`, and offline `DSSE`/`SSHSIG`/`in-toto`.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Kernel Spec](../specs/kernel.md) | [Master Architecture](../design/architecture.md)

---

## 1. Normative Rule

Local workspace edits must rewind atomically without losing concurrent human work, while security, cost, and verification ledgers must remain strictly append-only and tamper-evident. External side effects that cannot physically rewind must be fenced before execution.

* **Dual temporal planes:** Partition all state into (1) **Reversible Projection State** (worktrees, turn history, memory snapshots, database branches, CRDT documents) and (2) **Monotonic Accountability State** (audit events, circuit breakers, oracle probe budgets, attestations). Rewinding Plane 1 never deletes, truncates, or rewinds Plane 2.
* **Pre-hash-chain secret hygiene:** Scrub every record with the shared linear-time `SecretMatcher` before hashing into the immutable chain. Store large or redactable payloads behind indirect `ContentDigest` (`BLAKE3`) references so raw secrets never enter permanent audit pages.
* **Single-writer database isolation:** Keep mutable kernel state, append-only audit logs, rebuildable search caches, and isolated oracle budgets in four separate `STRICT` SQLite WAL databases. Use a transactional outbox inside `srx-kernel.db` for atomic cross-database reconciliation.
* **Two-phase `HolisticCheckpoint`:** Commit checkpoints in fixed order (`DB branch -> VCS snapshot -> flat-log offset -> SQLite memory snapshot`). Restore only `Committed` records and check `expected_tree_oid` before rollback. Tag external pushes, messages, and cloud triggers as `NonReversible`.
* **Portable offline provenance:** Export `in-toto` v1 + `DSSE`/`SSHSIG` proof bundles with zero raw prompts and zero required online Transparency Logs in `AirgapLocal`.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-store`, `srx-kernel`, `srx-vcs`, `srx-verify`, `srxd`, `srx-oracle`, plus planned `srx-collab` (`v0.3.0`).
* **Hash chain:** `srx-audit.db` enforces `BEFORE UPDATE`/`BEFORE DELETE` abort triggers across all 7 append-only tables plus `SHA-256(prev_row_hash || JCS(row))`. Corrections append superseding `tombstones` rows.
* **Four-layer undo:** `Keystroke Undo -> File/Turn Snapshot -> HolisticCheckpoint -> VCS Commit / Op-Log`.
* **Normative anchors:** [specs/kernel.md](../specs/kernel.md), [design/architecture.md](../design/architecture.md) Section 4, `K-INV-12`, `FF-004`/`FF-016`, and [ADR-0010](../adr/0010-pqc.md) (detached `ML-DSA-65`/`SLH-DSA` manifests and `G17.3` pre-strip `objdump` executable-section verification).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| 7 `srx-audit.db` tables, 14 abort triggers, JCS vectors | Live | `crates/srx-store/tests/store.rs`, `crates/srx-kernel/tests/kernel.rs` (`DEF-002` closed) |
| Read-only `O_NOFOLLOW` `srx audit verify` and `srx audit tail` | Live | `crates/srx-store/tests/store.rs`, `crates/srx/tests/audit_cli.rs` |
| Shadow `ghost_commit` and `expected_tree_oid` rollback | Live | `crates/srx-vcs/` unit tests (`FF-004`) |
| `srx-oracle` custody and crash-recovery ledger | Live | `crates/srx-oracle/tests/oracle.rs` (`--self-test` in `ci.yml`) |
| Offline `in-toto` / `DSSE` bundle export | Live | `crates/srx-verify/tests/dsse.rs` and `srx-verify --self-test` (`V-INV-14`, `V-INV-15`, `V-INV-21`, `V-TEST-22`) |
| `SSHSIG` release signature and pre-upload verification | Live | `crates/srx-xtask/tests/xtask.rs` (`crates/srx-xtask/src/release.rs`) |
| Detached hybrid PQC (`id-MLDSA65-Ed25519-SHA512` + `SLH-DSA`) release manifest check | Live | `crates/srx-verify/tests/pqc.rs` and `srx-verify --self-test` (`ADR-0010`, `G17.5`) |
| `DCO` 1.1 `Signed-off-by:` trailers and `.srx/allowed_signers` SSH signing | Live | [DCO](../DCO), `.srx/allowed_signers`, and [ADR-0019](../adr/0019-licensing.md) |
| Startup orphan GC for `Preparing`/`RollingBack` | Live | `crates/srx-kernel/` checkpoint lifecycle tests |

## 4. Refused Anti-Patterns

* Single shared SQLite file mixing mutable tasks, rebuildable indexes, and immutable audit logs ([design/architecture.md](../design/architecture.md)).
* Mutable local transcripts that allow agents to erase failing traces or reset spend breakers.
* Silent rewind across `EffectClass::NonReversible` actions (`git push`, chat sends, webhooks).
* Writing raw API keys or unredacted prompts directly into append-only hash-chained tables.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Four databases and a transactional outbox add schema bookkeeping compared to one file. Startup GC must reclaim abandoned `Preparing`/`RollingBack` branches and shadow-Git trees.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-05` sits in Rank 2. Pre-hash-chain scrubbing resolves the `P-02` (zero persisted secrets) versus `P-05` (immutable ledger) deadlock. Forward-compensating rollback resolves the `P-05` versus `P-08` (CRDT undo) conflict.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-05` |
| :--- | :--- | :--- | :--- |
| [`10.1007/s10207-022-00643-1`](https://doi.org/10.1007/s10207-022-00643-1) | IJIS 2023 | [security](../research/security.md) | `SealFSv2` validates tamper-evident ratcheting logs for local audit integrity. |
| [`RFC9162`](https://www.rfc-editor.org/rfc/rfc9162) | IETF RFC 2021 | [security](../research/security.md) | Certificate Transparency v2 grounds append-only Merkle inclusion and consistency proofs. |
| [`2606.04990v6`](https://arxiv.org/abs/2606.04990v6) | arXiv 2026 | [security](../research/security.md) | Survey confirms execution provenance and evidence tracing anchor agent trust. |
| [`W2967772953`](https://openalex.org/W2967772953) | USENIX Sec 2019 | [security](../research/security.md) | `in-toto` establishes end-to-end cryptographic supply-chain attestations across steps. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2006.10494v1`](https://arxiv.org/abs/2006.10494v1) | arXiv 2020 | [crdt](../research/crdt.md) | Only counter CRDTs admit universal mathematical undo; Sharbh scopes undo to forward-compensating local checkpoints rather than claiming arbitrary CRDT rollback. |
| [`2612.18011v1`](https://arxiv.org/abs/2612.18011v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | LLM agents corrupt state on mid-turn crashes; Sharbh enforces two-phase `HolisticCheckpoint` phases with startup GC. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [specs/kernel.md](../specs/kernel.md) · [adr/0002-crdt.md](../adr/0002-crdt.md) · [adr/0010-pqc.md](../adr/0010-pqc.md) · [design/architecture.md](../design/architecture.md) · [DEFERRED.md](../DEFERRED.md)
