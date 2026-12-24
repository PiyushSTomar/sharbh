# P-06: Evidence-Grounded Engineering and Anti-Feature Discipline

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 2 — Epistemic Integrity
* **Scope:** Research Trust Tiers `T1–T5` (`T0` banned), `PRISMA-S` receipts, benchmarks, mechanized refusals, and shrink-only `DEFERRED.md`.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Research Protocol](../research/protocol.md) | [Feature Freeze](../features/freeze.md)

---

## 1. Normative Rule

Architectural decisions, performance claims, and feature refusals rely on reproducible evidence rather than hype, intuition, or model recollection. Every accepted anti-feature refusal compiles into a deterministic check so discipline holds under autonomous parallel execution.

* **Sub-clause `P-06a` (Evidence grounding):** Admit external claims only from verified Research Trust Tiers `T1–T5` (peer-reviewed papers, RFCs, benchmarks, technical reports, engineering records) with append-only `PRISMA-S` search receipts. Model memory (`T0`) and unverified rumors (`T7`) never enter the catalog. Label pre-code targets explicitly as exit budgets, never measured results.
* **Sub-clause `P-06b` (Anti-feature discipline):** Maintain explicit refusal ledgers (`features/freeze.md` Section 12 and `features/wishlist.md` Section 5). Compile every banned pattern into a CI, `deny.toml`, `Cedar`, or `Refinery` check rather than leaving it as prose alone.
* **Shrink-only honesty register:** Track every unimplemented normative requirement in `DEFERRED.md`. CI blocks any increase in open rows without an approved ADR in the same commit.
* **External benchmark discipline:** Evaluate speed, tokens, data workflows, and memory recall out-of-process using reproducible suites (`ADEMark`, `ADE-bench`, `adebench`).

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-research`, `srx-docgen`, `srx-track`, `srx-dossier`, and `srx-xtask` (standalone repository-tooling crates outside the runtime workspace).
* **Authoritative ledgers:** `research/catalog.yaml` (`sharbh.research-catalog/v1`), `research/receipts.jsonl` (`PRISMA-S` append-only log), `features/ledger.yaml`, `features/freeze.md`, and `DEFERRED.md`.
* **Exit triggers:** Every accepted ADR in [adr/README.md](../adr/README.md) defines a concrete falsifiable exit trigger that re-opens the choice when metrics or upstream health degrade.
* **Normative anchors:** [research/protocol.md](../research/protocol.md), [features/freeze.md](../features/freeze.md), [features/wishlist.md](../features/wishlist.md), and [DEFERRED.md](../DEFERRED.md).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| `catalog.yaml`, GRADE, PDF-ban, and render check | Live | `cargo xtask research check` (`.githooks/pre-commit`, `docs.yml`) |
| Cross-repo citation audit (`adr`, `specs`, `features`, `principles`) | Live | `cargo xtask research audit-citations` (`.githooks/pre-commit`, `docs.yml`) |
| `DEFERRED.md` shrink-only open-row ratchet | Live | `cargo xtask docs deferred-check` (`docs.yml`) |
| `V-TEST-26` `Bucket D` benchmark evaluators and hook probe | Live | `crates/srx-verify/tests/bench.rs`, `cargo xtask bench hooks`, and `.github/workflows/ci.yml` |
| Offline `srx-dream` self-refine budget, stall, and receipt gate (`FF-040`) | Live | `crates/srx-dream/tests/dream.rs` and `srx-dream --self-test` (`ci.yml`) |
| `460/460` 17-section strategic build-grade dossiers | Live | `cargo xtask design check --require-frameworks` |
| External `ADEMark`, `ADE-bench`, and `adebench` `Interop` sweeps | Live | `srx-verify bench`, `cargo xtask bench hooks`, and `.github/workflows/bench-interop.yml` ([specs/verify.md](../specs/verify.md)) |

## 4. Refused Anti-Patterns

* Forced cloud accounts, growth nags (`star-nag`), PostHog analytics, or opt-out telemetry ([features/freeze.md](../features/freeze.md) Section 12).
* Fabricated `T0` citations from model memory or PDF files committed into Git.
* Desktop pets, 3D/RTS office metaphors, infinite 2D zoomable canvases, or bundled studio suites that bloat runtime RAM ([features/wishlist.md](../features/wishlist.md) Section 5).
* Expanding `DEFERRED.md` silently without an ADR in the same commit.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Maintaining `PRISMA-S` receipts, `catalog.yaml`, and shrink-only `DEFERRED.md` checks adds upfront rigor before admitting new claims or dependencies.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-06` sits in Rank 2. Against `P-09` (autonomous parallel velocity), `P-06` compiles refusals into zero-human-wait `Refinery` gates and hash-pinned `plan/` dispatch contracts so restraint enables safe speed rather than serial review bottlenecks.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-06` |
| :--- | :--- | :--- | :--- |
| [`10.1145/3786771`](https://doi.org/10.1145/3786771) | TOSEM 2026 | [agents](../research/agents.md) | Systematic assessment identifies reliability and validity criteria for software-engineering benchmarks. |
| [`2407.01502v1`](https://arxiv.org/abs/2407.01502v1) | arXiv 2024 | [agents](../research/agents.md) | AI Agents That Matter argues for cost-controlled, reproducible evaluations over cherry-picked leaderboards. |
| [`2601.11868`](https://arxiv.org/abs/2601.11868) | ICLR 2026 | [terminal](../research/terminal.md) | `Terminal-Bench` shows realistic execution-based CLI evaluation. |
| [`2505.23419v2`](https://arxiv.org/abs/2505.23419v2) | arXiv 2025 | [agents](../research/agents.md) | SWE-bench Goes Live reduces contamination via continuously refreshed issues. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2612.26154v1`](https://arxiv.org/abs/2612.26154v1) | arXiv 2026 | [fuzzing](../research/fuzzing.md) | Evidence-mapping SoK finds weak claim-to-transfer validity across LLM security studies; Sharbh enforces GRADE downgrade domains and falsifiable `ClaimCard` targets in `catalog.yaml`. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | arXiv 2025 | [agents](../research/agents.md) | Static benchmarks suffer test overfitting; Sharbh pairs public benchmarks with hidden `srx-oracle` holdouts and live-updated suites. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [research/protocol.md](../research/protocol.md) · [research/README.md](../research/README.md) · [features/freeze.md](../features/freeze.md) · [DEFERRED.md](../DEFERRED.md)
