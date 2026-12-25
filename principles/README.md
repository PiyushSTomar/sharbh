# Sharbh Core Principles (`principles/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** All 15 Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Brief](../design/principles.md) | [Master Architecture](../design/architecture.md) | [ADR Index](../adr/README.md) | [Specs Index](../specs/README.md) | [Research Index](../research/README.md) | [Governance](../GOVERNANCE.md)

This directory is the single normative constitution of Sharbh. Each principle governs at least two crates (runtime or standalone `srx-*` tooling), maps to live checks or tracked roadmap milestones, and cites verified supporting and counter-evidence literature from [research/catalog.yaml](../research/catalog.yaml).

---

## 1. Document Role Map

| Directory or File | Normative Role | What Belongs There |
| :--- | :--- | :--- |
| `principles/` | Constitution | Durable invariants, conflict precedence, and verified literature backing. |
| `adr/` | Technical choices | Library selections, trade-offs, fork paths, and exit triggers (`ADR-0001` onward). |
| `specs/` | Crate contracts | Rust traits, wire frames, SQLite DDL, invariants, and test gates. |
| `features/` | UX behavior | Subsystem flows, sensible defaults table, freeze ledger, and wishlist. |
| `journeys/` | Executable UX contracts | 14 journey state machines, 6-surface topological wireframes, generated SVGs/Mermaid, and real-surface test bindings (subordinate to `principles/`, `adr/`, and `specs/`). |
| `AGENTS.md` | Workflow rules | Clean-room rules, Git identity, worktrees, and doc sync commands. |

---

## 2. Normative Principles Index

<!-- srx:sync:start:principles_index_summary -->
* **Normative Principles:** 15 | **Version:** `0.0.1`

| ID | Title | Precedence | Status | Scope |
| :--- | :--- | :--- | :--- | :--- |
| [P-01](./cleanroom.md) | Pure-Rust Clean-Room and Permissive Boundary | Rank 1 — Hard Boundary | **Normative** | `Apache-2.0` core, closed SPDX allowlist, `#![forbid(unsafe_code)]`, trait-wrapped `Foundation`, and four-class `Interop` wall. |
| [P-02](./confinement.md) | Capability Confinement and Fail-Closed Isolation | Rank 1 — Hard Boundary | **Normative** | Single-hop `Cedar` gate, zero ambient secrets, scoped proxy, SSRF guard, tighten-only `ConfigLayer`, and honest OS disclosure. |
| [P-03](./consent.md) | Non-Bypassable Human Authority and Consent | Rank 1 — Hard Boundary | **Normative** | Signed `ApprovalReceipt` and `DeclassificationReceipt`, OS biometrics, voice and TV destructive blocks, and non-override rules. |
| [P-04](./determinism.md) | Deterministic Verification and Blind Holdouts | Rank 2 — Epistemic Integrity | **Normative** | `Bucket D` over `Bucket N`, `Unknown` is not pass, isolated `srx-oracle`, `two-halves` liveness, risk-tiered lanes, and anti-cheat checks. |
| [P-05](./provenance.md) | Tamper-Evident Provenance and Holistic Reversibility | Rank 2 — Epistemic Integrity | **Normative** | Dual temporal planes, pre-hash-chain secret scrub, four single-writer SQLite DBs, `HolisticCheckpoint`, and offline `DSSE`/`SSHSIG`/`in-toto`. |
| [P-06](./empiricism.md) | Evidence-Grounded Engineering and Anti-Feature Discipline | Rank 2 — Epistemic Integrity | **Normative** | Research Trust Tiers `T1–T5` (`T0` banned), `PRISMA-S` receipts, benchmarks, mechanized refusals, and shrink-only `DEFERRED.md`. |
| [P-07](./frugality.md) | Microkernel Minimality and Lease-Bounded Resources | Rank 3 — Runtime Architecture | **Normative** | Minimal resident kernel, crash-surviving OS peers, lazy zero-idle workers, `ResourceLeaseBroker`, and perceptual latency gates. |
| [P-08](./offline.md) | Local-First Sovereignty and Zero-K8s-Tax | Rank 3 — Runtime Architecture | **Normative** | Offline solo laptop execution, zero Docker/K8s/SaaS/telemetry defaults, Git 3.0 + CRDT + P2P sync, and nine-trait cluster wall. |
| [P-09](./orchestration.md) | Structured Multi-Agent Orchestration and Cold-Context Review | Rank 3 — Runtime Architecture | **Normative** | SQLite Task DAG, single-active-lease, CoW worktrees, zero shared mutable boards, contract-pinned dispatch, bounded cold review, and five breakers. |
| [P-10](./tokens.md) | Minimal Token Overhead and Lossless CAS Context | Rank 3 — Runtime Architecture | **Normative** | Net verified-task token efficiency, minimal prompt floor, lazy stubs, KV-cache stability, six-stage compaction, and lossless `CAS` recovery. |
| [P-11](./language.md) | Stable Host Toolchain and Verified Language Interop | Rank 3 — Runtime Architecture | **Normative** | Single stable host toolchain, out-of-process polyglot verified language `Interop`, proof caching, and excluded Track B language gate (`ADR-0009`). |
| [P-12](./toolkit.md) | Headless Semantic Seam and Benchmark-Gated Rendering | Rank 3 — Runtime Architecture | **Normative** | `unsafe`-free headless UI seam (`StranglerSeam`), four-step host escalation ladder, surface-native Web rendering, and Tier-0 SPDX hygiene. |
| [P-13](./inference.md) | Airgap-Capable Lease-Bounded Local Inference | Rank 3 — Runtime Architecture | **Normative** | Pure-compute airgap-capable inference, Two-Tier Residency on 16 GB hosts, positive weight allowlist, post-decode security, and scrubbed local adaptation. |
| [P-14](./ergonomics.md) | Sensible Defaults, Calm UX, and Universal Accessibility | Rank 4 — Human Experience | **Normative** | Zero-config safe-basin utility, progressive disclosure, calm deterministic tiling, `UndoToast`, `AccessKit`, WCAG, and `cvd_safe` contrast. |
| [P-15](./legibility.md) | Unambiguous Human Communication | Rank 4 — Human Experience | **Normative** | ASD-STE100 Issue 9 on canonical shipped surfaces, tool-borne compliance, zero bundled copyrighted dictionary, and machine/human channel boundary. |
<!-- srx:sync:end:principles_index_summary -->

---

## 3. Two-Phase Conflict Precedence (`M-01`)

Sharbh separates **design-time synthesis** from **runtime tie-breaking** so precedence never excuses lazy compromises:

1. **Runtime phase (fail-closed):** `Rank 1` strictly overrides `Rank 2`, `Rank 2` overrides `Rank 3`, and `Rank 3` overrides `Rank 4`.
2. **Design phase (synthesize first):** Engineers must attempt a structural separation transform before dropping a lower-ranked principle. Rank override applies at design time only for proven legal, physical, or mathematical invariants recorded in an ADR.
3. **Immutable IDs:** `P-01` through `P-15` are strictly monotonic across Ranks 1 through 4. Future additions append sequentially and never renumber existing IDs.

```mermaid
flowchart TD
    R1["Rank 1 — Hard Boundary: P-01 Clean-Room, P-02 Confinement, P-03 Human Consent"]
    R2["Rank 2 — Epistemic Integrity: P-04 Determinism, P-05 Provenance, P-06 Empiricism"]
    R3["Rank 3 — Runtime Architecture: P-07 Frugality, P-08 Offline, P-09 Orchestration, P-10 Tokens, P-11 Language, P-12 Toolkit, P-13 Inference"]
    R4["Rank 4 — Human Experience: P-14 Ergonomics, P-15 Legibility"]
    R1 -->|"Strict runtime veto"| R2
    R2 -->|"Verdict integrity over speed"| R3
    R3 -->|"Bounded resources and seams"| R4
```

---

## 4. Cross-Principle Resolution Matrix

| Collision Pair | Structural Mechanism | Accepted Secondary Cost |
| :--- | :--- | :--- |
| **`P-01` vs. `P-02`** | Four-artifact-class wall: linked Cargo code obeys `P-01`; copyleft OS/microVM tools run out-of-process as `Interop`. | IPC hop and external image verification (`srx doctor`). |
| **`P-02` vs. `P-14`** | Safe-basin zero-config utility plus explicit `BestEffort` disclosure and actionable denial cards. | One explicit `srx auth login` step for cloud keys. |
| **`P-02` vs. `P-04`** | Two-phase build isolation: pinned fetch via `DeclassificationReceipt`, then offline verification. | Explicit fetch step before airgapped build/verify. |
| **`P-02` vs. `P-05`** | Pre-hash-chain `SecretMatcher` scrubbing plus indirect `ContentDigest` pointers in `srx-audit.db`. | Extra indirection when inspecting archived payloads. |
| **`P-04` vs. `P-07` and `P-10`** | Risk-tiered lanes (`Lane 0` under `200 ms`), minimum-leakage `AuditorView` witnesses, `(tree_hash, tool_version)` cache, and broker scheduling. | Late async `Lane 2` merge rejections; witness schema care. |
| **`P-05` vs. `P-08`** | Dual temporal planes: forward-compensating projection undo while accountability ledgers stay monotonic. | Transactional outbox and startup orphan GC. |
| **`P-06` vs. `P-09`** | Contract-pinned `plan/` dispatch, mechanized `Refinery` gates, and `RollingCleanRate` wave throttle. | Upfront task-contract authoring overhead. |
| **`P-09` vs. `P-10`** | Cold-context review mandatory only at merge/trust boundaries, sharing read-only `CAS` digests. | Bounded extra token spend at merge gates. |
| **`P-11` vs. `P-01` and `P-06`** | Stable Rust host; verified external languages out-of-process behind `VerificationEnvelope` cache; excluded Track B `srx-sn` gate (`ADR-0009`). | IPC/version tracking; transitive cache invalidation. |
| **`P-12` vs. `P-01` and `P-07`** | `unsafe`-free `srx-kit` `StranglerSeam`; four-step ladder (`gpui` -> fork -> IME spike -> ADR); native Web DOM + direct WebGPU. | Dual Desktop/Web adapters; vendored `scene.h` upkeep. |
| **`P-13` vs. `P-02`, `P-04`, `P-07`** | Pure-compute workers; Two-Tier Residency on 16 GB; `llguidance` syntax-only post-decode `Cedar` gate; `Bucket D` eval-gated LoRA. | Slot-swap wake latency; more offline escalations. |
| **`P-12` and `P-13` (UMA)** | `ResourceLeaseBroker` priority (`Interactive > Foreground > Batch`) plus `0 Hz` dormant UI pacing. | Background tuning pauses during active editing. |
| **`P-11` and `P-13` (Synergy)** | Sub-`200 ms` `VerifyLane 0` and `Interop` counterexamples guide local repair loops without overriding `Bucket D`. | Bounded local retry cycles on failing proofs. |
| **`P-15` vs. `P-14` and `P-10`** | Tool-borne `srx-lint` on shipped surfaces only; informal PR prose exempt; terse compaction restricted to agent-to-tool traffic. | Glossary curation and diff review on auto-rewrites. |

---

## 5. Principle-to-Subsystem Map

```mermaid
flowchart LR
    R1["Rank 1: P-01, P-02, P-03"] --> C1["deny.toml, srx-policy, srx-sandbox, srx-relay"]
    R2["Rank 2: P-04, P-05, P-06"] --> C2["srx-verify, srx-oracle, srx-store, srx-research, DEFERRED.md"]
    R3A["Rank 3: P-07, P-08, P-09, P-10"] --> C3A["srxd, srx-pty, srx-kernel, srx-vcs, srx-agent, srx-index"]
    R3B["Rank 3: P-11, P-12, P-13"] --> C3B["srx-proto, srx-kit, srx-ui, srx-web, srx-llm, srx-onnx"]
    R4["Rank 4: P-14, P-15"] --> C4["brand/tokens.toml, srx-icons, srx-tui, srx-lint, srx-docgen"]
```

---

## 6. Amendment Governance and Literature Policy

* **Amendments:** Changing, suspending, or superseding any principle follows [GOVERNANCE.md](../GOVERNANCE.md): open an ADR in [adr/README.md](../adr/README.md), complete a cold-context review, and obtain Lead Maintainer approval.
* **Literature checks:** Every principle cites at least one verified `T1` supporting paper and at least one verified `threat` or `counterpoint` paper in [research/catalog.yaml](../research/catalog.yaml). CI audits citations via `cargo xtask research audit-citations`.

---

## 7. Glossary for Cold Readers

| Term | Meaning |
| :--- | :--- |
| `ASD-STE100` | Simplified Technical English Issue 9: controlled prose with short active sentences and zero bundled copyrighted dictionary. |
| `Bucket D` / `Bucket N` | Deterministic checks (compilers, tests, SMT) vs. probabilistic LLM judgments (`Bucket N` never overrides `Bucket D`). |
| `CAS` | Content-Addressable Storage (`BLAKE3`-hashed immutable blobs; not compare-and-swap). |
| `ConfigLayer` | Precedence lattice: `BuiltIn (0) < UserGlobal (1) < TrustedRepoHead (2) < Cli (3) < OrgMdm (4)`. |
| `PRISMA-S` | Systematic-review search reporting standard logged as append-only receipts in `research/receipts.jsonl`. |
| `Refinery` | Local merge queue that re-verifies candidate branches before integration. |
| `StranglerSeam` | Renderer-agnostic trait boundary inside `srx-kit` decoupling domain logic from UI hosts. |
| `T1–T5` (`T0` banned) | Admitted Research Trust Tiers in [research/protocol.md](../research/protocol.md); `T0` model memory is forbidden. |
| `TrustRank` | Data-origin taint lattice from `UntrustedExternal` to `OperatorSigned` (not web PageRank). |
| `two-halves` | Detector liveness check: pass one clean control and catch one planted defect before use. |

Full acronyms live in [specs/README.md](../specs/README.md) Section 5.
