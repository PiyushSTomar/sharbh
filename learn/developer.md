# Sharbh Developer Handbook

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

---

## 1. Daily Workspace Loop

Sharbh keeps all build automation, doc checks, packaging, and static site generation in pure Rust under `cargo xtask`. Do not add shell or PowerShell scripts under `scripts/` or `benches/`.

Use these commands during daily development:

```console
cargo xtask validate
cargo xtask docs check
cargo xtask track check
cargo xtask site check --verify-target gh-pages --verify-target website --mode full
```

Prefix doc and site checks with `SRX_NO_PREBUILT=1` when you edit `srx-docgen`, `srx-track`, `srx-research`, or `srx-site`.

## 2. Six-Stage Token Compression Pipeline

Large prompts waste money, increase latency, and lower model accuracy. Sharbh shrinks raw workspace context from `24,800` tokens down to an `842`-token base prompt before inference starts:

```mermaid
flowchart LR
    Raw["24,800 tok"] --> S1["S1: Prefix"]
    S1 --> S2["S2: PTY Filter"]
    S2 --> S3["S3: AST Compact"]
    S3 --> S4["S4: FTS5 Index"]
    S4 --> S5["S5: Dedupe"]
    S5 --> S6["S6: 842 tok"]
```

Every stage preserves lossless recovery. Whenever a model needs exact lines from a trimmed log or AST span, it resolves the `CAS` pointer on demand instead of carrying stale text across turns.

Review the exact stage budgets and invariants in [features/tokens.md](../features/tokens.md#1-six-stage-compression-pipeline).

## 3. Two-Phase HolisticCheckpoint and `/undo`

File rollbacks alone leave agents confused about edits they still believe exist. Sharbh fixes this gap with `HolisticCheckpoint`:

1. **Snapshot before side effects:** `srxd` writes dirty workspace blobs, index state, and pending agent context into immutable `CAS` storage.
2. **Execute inside the sandbox:** Tools edit copy-on-write files only after policy approval.
3. **Commit or revert atomically:** Running `/undo` restores both workspace files and agent turn state to the chosen checkpoint.
4. **Preserve audit history:** `srx-audit.db` is append-only; the rollback itself appends a new event record.

| State Store | On `/undo` | Purpose |
| :--- | :--- | :--- |
| Workspace worktree files | Reverted to checkpoint hash | Keeps code clean and buildable |
| Agent turn context | Reverted to checkpoint hash | Stops hallucinated stale edits |
| `srx-audit.db` log | Appended, never erased | Preserves forensic accountability |

Read the complete recovery protocol in [features/vcs.md](../features/vcs.md#1-core-mechanisms).

## 4. Fail-Closed Cedar Policy Invariants

Untrusted repository code and prompt injections must never reach host credentials. `AgentPolicyGate` evaluates every sensitive tool call with deterministic precedence:

```text
forbid  >  @advice("require_approval")  >  permit
```

Follow these core rules when you write or test runtime tools:

* Host secret files such as `~/.ssh` and OS keychains never mount into sandboxes.
* Explicit `forbid` rules always override `permit` rules and interactive prompts.
* Untrusted repository configs can tighten policy, never weaken user or system floors.
* Default egress stays fail-closed unless the user activates a scoped route.

Inspect the full invariant list in [specs/sandbox.md](../specs/sandbox.md#4-security-privacy-and-failure-invariants).

## 5. Recommended Browser Labs

Explore these interactive browser labs on `sharbh.dev`:

* **[Cedar Gatekeeper (`cedar`)](https://sharbh.dev/learn/play/cedar/):** Intercept simulated tool requests with fail-closed policy rules.
* **[Token Golf (`tokens`)](https://sharbh.dev/learn/play/tokens/):** Activate six compression stages and measure latency and cost savings.
* **[CAS `/undo` Time-Machine (`undo`)](https://sharbh.dev/learn/play/undo/):** Recover from rogue edits while audit history stays monotonic.

Continue to the [Architect Handbook](architect.md) when you need IPC boundaries, ADR rationale, or blind-relay cryptography.
