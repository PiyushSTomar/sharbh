# P-03: Non-Bypassable Human Authority and Consent

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** Signed `ApprovalReceipt` and `DeclassificationReceipt`, OS biometrics, voice and TV destructive blocks, and non-override rules.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Sandbox Spec](../specs/sandbox.md) | [Surfaces Spec](../specs/surfaces.md)

---

## 1. Normative Rule

Humans retain final authority over irreversible, privileged, and egress-expanding actions. Automated agents, backend classifiers, voice transcripts, and passive kiosk displays can propose work, but they can never fabricate or override a valid human consent decision.

* **Cryptographic receipts:** Bind every elevated approval (`ApprovalReceipt`), taint declassification (`DeclassificationReceipt`), and tier override (`SessionTierOverride`) to an Ed25519 signature, paired device key, single-use nonce, session ID, exact action digest, and expiry timestamp.
* **No classifier override:** Once `srxd` validates a human `ApprovalReceipt`, backend classifiers cannot block or rewrite that decision before expiry. Conversely, agents can never self-approve `ForcePush`, `DarkFactory` with `Tier3WorktreeOnly`, or `ExternalMutation` sinks.
* **Channel-proportional authentication:** Forbid voice-only confirmation of destructive actions, tier promotions, or egress expansion. Keep TV wallboards strictly read-only, requiring a companion mobile QR step-up for mutations. Require in-app OS biometric proof for inline push approvals above `LocalStateWrite`.
* **Blast-radius clarity:** Present exact scope, affected files, symbol counts, and reversibility class (`NonReversible` badge) before requesting consent.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-proto`, `srx-policy`, `srxd`, `srx-relay`, `srx-mobile`, `srx-voice`, and `srx-computer`.
* **Kernel storage:** Track `paired_devices`, `pairing_nonces`, `approval_nonces`, and `decision_gates` inside `srx-kernel.db`.
* **Current bindings:** `Cedar` invariants 1, 2, 3, 4, and 5 enforce human-only gates and `@advice("require_approval")` dominance via `diagnostics.reason()` ([specs/sandbox.md](../specs/sandbox.md)).
* **Normative anchors:** `U-08` and `U-11` in [design/architecture.md](../design/architecture.md), `INV-SURF-07` through `INV-SURF-10` in [specs/surfaces.md](../specs/surfaces.md), `FF-090`/`FF-091` in [features/freeze.md](../features/freeze.md), and [ADR-0010](../adr/0010-pqc.md) (preserving `2,600 B` push box, QR v40 `SHA-384`/`BLAKE3` commitment, and frozen `SRX_MOBILE_ABI_VERSION = 1` under hybrid PQC).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| `Cedar` human-only `ForcePush` and `@advice` | Live | `crates/srx-policy/` unit tests and `crates/srx-sandbox/tests/sandbox.rs` |
| `srx-relay` `2,600 B` E2E box and replay tests | Live | `crates/srx-relay/` tests (`FF-090`/`FF-117`) |
| Mobile QR step-up, cryptographic biometric receipts, and replay caps | Live | `crates/srx-mobile/tests/mobile.rs` and `c_abi_harness.c` (`INV-SURF-07`, `INV-SURF-09`; `ci.yml`) |
| `ApprovalReceipt`-gated forge/tracker mutations, stack merges, and CLI updates (`FF-037`, `FF-081`, `FF-087`) | Live | `crates/srx-agent/tests/forges_trackers.rs` |
| Voice safety gate (`ActionRisk` barrier) | Live | `crates/srx-voice/tests/voice.rs` and `srx-voice --self-test` in `.github/workflows/ci.yml` ([features/voice.md](../features/voice.md)) |
| `Cedar` approval modal auto-pause and `INV-GUI-10` self-click defense | Live | `crates/srx-computer/tests/computer.rs` and `srx-computer --self-test` in `.github/workflows/ci.yml` ([specs/surfaces.md](../specs/surfaces.md)) |

## 4. Refused Anti-Patterns

* Blind mobile push approvals that strip diff scope or blast-radius context ([features/wishlist.md](../features/wishlist.md) Section 5).
* Voice-only confirmation for `git push`, secret injection, or destructive deletes.
* Inline push notification approvals for `NonReversible` actions without opening the biometric prompt.
* Remote or agent-initiated `SessionTierOverride` stored inside repository `.srx/` configs.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Cryptographic consent adds deliberate friction on destructive and cross-boundary steps. Device revocation drops active streams within one second and requires re-pairing.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-03` sits in Rank 1. Human authority outranks runtime optimization (`P-07`–`P-13`) and convenience (`P-14`). Only `P-02` `OrgMdm` tighten-only policy may restrict what an operator can approve inside an explicitly enrolled enterprise host, and it stays visible in `srx config show --defaults`.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-03` |
| :--- | :--- | :--- | :--- |
| [`10.1145/357401.357402`](https://doi.org/10.1145/357401.357402) | ACM TOCS 1984 | [transport](../research/transport.md) | Saltzer, Reed, and Clark argue authority checks belong at the application endpoint, not hidden intermediaries. |
| [`10.1145/3767308.3838633`](https://doi.org/10.1145/3767308.3838633) | ACM MM 2026 | [security](../research/security.md) | `AgentHazard` shows autonomous computer-use agents perform harmful actions without strict boundary gates. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | arXiv 2024 | [terminal](../research/terminal.md) | Trust No AI maps prompt-injection threats across confidentiality, integrity, and availability. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | Human Factors 1997 | [agents](../research/agents.md) | Parasuraman and Riley document automation misuse, disuse, and alert fatigue; Sharbh restricts prompts strictly to real boundary crossings with compact blast-radius cards so approvals never degrade to muscle memory. |
| [`2612.13684v1`](https://arxiv.org/abs/2612.13684v1) | arXiv 2026 | [voice](../research/voice.md) | Full-duplex voice agents optimize low-latency turn-taking, increasing accidental trigger risk; Sharbh stages transcripts in previews and forbids voice-only destructive confirmation. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [specs/sandbox.md](../specs/sandbox.md) · [specs/surfaces.md](../specs/surfaces.md) · [adr/0010-pqc.md](../adr/0010-pqc.md) · [features/voice.md](../features/voice.md) · [features/wishlist.md](../features/wishlist.md)
