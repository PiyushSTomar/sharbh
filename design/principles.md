# Sharbh Core Principles Brainstorm and Adversarial Review Record

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Approved Brainstorm Brief (Normative rules live in [principles/](../principles/README.md))
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Principles Index](../principles/README.md) | [Master Architecture](./architecture.md) | [ADR Index](../adr/README.md) | [Research Index](../research/README.md)

---

## 1. Overview

This brief records the adversarial brainstorming process that produced Sharbh's 15 normative core principles (`P-01` through `P-15`) inside [principles/README.md](../principles/README.md). Normative rules, enforcement gates, and verified literature tables live strictly in `principles/`. This document never duplicates those rules.

Two parallel Elephant-Goldfish Model (EGM) cold-review waves tested the design:

* **Wave 1 (7 lenses):** Full audit of the initial 12-principle model (`P-01`–`P-12`) across design, codebase details, YAGNI, comprehension, implementation readiness, structure, and TRIZ.
* **Wave 2 (3 lenses):** Focused adversarial audit of the three added Rank 3 principles (`P-11` `language.md`, `P-12` `toolkit.md`, `P-13` `inference.md`) across design, YAGNI, and TRIZ.

---

## 2. Adversarial Review Ledger

### 2.1 Wave 1 — Seven-Lens Audit (Initial 12 Principles)

| Reviewer Lens | Key Objection | Resolution Applied in `principles/` |
| :--- | :--- | :--- |
| `egm-design` | Human authority subordinated in Tier 4; `P-05`/`P-07` secret-in-hash-chain deadlock; missing `counterpoint` papers; stale `OPA`/`Z3` references. | Promoted Human Consent to Rank 1 (`P-03`); added pre-hash-chain scrub + `ContentDigest`; resolved 10 new `T1` papers; aligned strictly to `Cedar` + `cvc5`. |
| `egm-codebase-details` | Adding open `DEFERRED.md` rows fails CI ratchet; 21 vs 44 crate reality; `srx-docgen`/`srx-research` skip `principles/`; `srx-site` coupling. | Zero new empty `DEFERRED.md` rows; explicit `Live`/`Deferred (DEF-004/005)`/`Planned` statuses; updated `srx-docgen`, `srx-research`, and verified `srx-site`. |
| `egm-zoom-out` | Risk of 14-file bureaucracy, duplicate rules, and custom amendment process duplicating `GOVERNANCE.md`. | Kept 15 files per maintainer decision, stripped duplicate rule prose into pointers, kept files concise (`<= 120` lines), deferred amendments to `GOVERNANCE.md`. |
| `egm-comprehension` | Bare `Tier` collides with 5 scales; scrambled IDs vs ranks; `T0–T5` inverted against `protocol.md`; ambiguous filenames (`local`, `capability`, `context`). | Renamed to `Precedence: Rank 1..4`; renumbered `P-01`–`P-15` monotonically; corrected to `T1–T5` (`T0` banned); chose unambiguous single-word filenames and added cold-reader glossary. |
| `egm-implementation-readiness` | `audit_repo_citations` ignores OpenAlex/RFC/paren DOIs; `PUBLIC_JARGON` fails on backticked terms; `SRX_NO_PREBUILT=1` needed; `research.rs` asserts 12 domains. | Extended `extract_citation_ids` + fenced-block parser; kept public docs jargon-free; mapped all papers into existing 12 domains; staged clean 4-commit rollout. |
| `egm-structural` | Unnumbered filenames vs sequential IDs; asymmetric `## 6.` section; O(N²) pairwise conflict duplication. | Locked immutable monotonic `P-01`–`P-15` + lowercase single-word filenames checked by `srx-docgen`; locked uniform 7-section template (`6.1`/`6.2` + `7.`); centralized lattice in `principles/README.md`. |
| `egm-inventive-catalyst` | Static lexical hierarchy excuses design-time compromises; 7 deep principle-vs-principle contradictions. | Added `M-01` Two-Phase Precedence (TRIZ synthesize at design time, fail-closed Rank 1..4 at runtime) and embedded the Cross-Principle Resolution Matrix. |

### 2.2 Wave 2 — Three-Lens Audit (`P-11`, `P-12`, `P-13`)

| Reviewer Lens | Key Objection | Resolution Applied in `principles/` |
| :--- | :--- | :--- |
| `egm-design` | Broken 16 GB VRAM math (missing coding slot, thrash, infeasible local QLoRA); `srx-llm-local` 45th-crate drift; `unsloth` `AGPL-3.0` and `onig`; `llguidance` jailbreak; missing `winit` IME spike; `srx-lang` crate sprawl. | Adopted `V-LLM-12` Two-Tier Residency; fixed `adr/0006-transport.md`; positive weight allowlist; gated LoRA to `>= 32 GB`/remote; post-decode `Cedar` wall; 4-step GUI ladder; post-`v1.0.0` guest-only `srx-lang` gate. |
| `egm-zoom-out` | Risk of mutable SemVer pins, feature flags, and roadmap details rotting inside constitutional docs. | Separated versionless normative rules (`## 1.`) from non-normative current bindings (`## 2.`) pointing to `adr/` and `specs/`; removed `113`-star `Fire` from mandates. |
| `egm-inventive-catalyst` | Three Rank 3 contradictions plus `P-12 × P-13` UMA contention and `P-11 × P-13` repair synergy. | Encoded Extraction, Intermediary, Segmentation, Preliminary Action, Inversion, and Dynamics transforms inside `P-11`, `P-12`, `P-13`, and `principles/README.md`. |

---

## 3. Ideal Final Result (IFR)

One concise, non-duplicative constitution (`principles/README.md` + 15 single-word files) governs all Sharbh crates and surfaces. Runtime conflicts fail closed monotonically (`Rank 1 > Rank 2 > Rank 3 > Rank 4`), design-time conflicts force structural TRIZ resolutions, every claim carries verified `T1` supporting and counter-evidence literature, and `srx-docgen` plus `srx-research` enforce structural, prose, and citation integrity offline in CI.

---

## 4. Goals vs. Non-Goals

* **Goals:** Durable Rank 1–4 constitution; zero unverified `T0` citations; every principle cites supporting and counter-evidence `T1` papers; live CI validation; explicit separation between `principles/` and `design/principles.md`.
* **Non-Goals:** No new empty `DEFERRED.md` rows or `ADR-0009` churn; no 13th research domain; no bespoke host programming language before `v1.0.0`; no premature clean-room GUI rewrite; no copying normative rules into this brainstorm brief.

---

## 5. Alternatives Weighed

| Rejected Option | Reason Rejected |
| :--- | :--- |
| Single flat `design/principles.md` (6–7 pillars) | Maintainer selected full 15-principle modular layout mirroring `adr/` with automated `srx-docgen` and `srx-research` enforcement. |
| Bare `Tier 1..4` naming | Collides with `SandboxTier`, `ByoExecutionTier`, Research `Trust Tier`, and `brand/DESIGN.md`. Replaced with `Precedence: Rank 1..4`. |
| Keeping Human Consent inside Rank 4 | Subordinates signed human approvals to runtime optimizations. Split into Rank 1 `P-03` (`consent.md`) and Rank 4 `P-14` (`ergonomics.md`). |
| Adding per-principle open rows in `DEFERRED.md` | Fails the shrink-only `deferred-check` CI ratchet without `ADR-0009`. Reused live CI gates, `DEF-004`, `DEF-005`, and milestone tags. |
| Adding a 13th `foundations` research domain | Breaks `crates/srx-research/tests/research.rs` (`domains.len() == 12`) and synced counts. Mapped all papers cleanly into existing 12 domains. |
| Unconditional `srx-lang` or `srx-gui` mandates | Violates `44`-crate conservation, `MultiPL-E` low-resource evidence, and `2–4` PY GUI rewrite risk. Replaced with evidence-gated horizons and escalation ladders. |

---

## 6. Key Decisions Carried Forward

1. **Authoritative location:** `principles/README.md` + 15 monotonically ranked single-word files (`P-01`–`P-15`).
2. **Stale drift reconciled:** Updated `adr/0006-transport.md` (`srx-llm-local` -> `srx-llm --features local-infer`).
3. **Tooling enforcement:** `srx-docgen` validates filenames, numbering, `Rank 1..4`, headers, sync blocks, and STE-100 prose; `srx-research` audits arXiv, DOI (including balanced parentheses), RFC, and OpenAlex links across `adr/`, `specs/`, `features/`, `principles/`, and `design/principles.md`.
4. **Canonical agent rules:** `.agents/rules/sharbh.md` carries only a compact Rank 1–4 pointer (`<= 12` lines) to keep default prompt overhead lean (`P-10`).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Brief |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults anchor the Rank 1 Hard Boundary principles. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal micro-kernel construction supports strict separation between `srxd` and isolated workers. |
| [`2612.02442`](https://arxiv.org/abs/2612.02442) | `counterpoint` | [agents](../research/agents.md) | Harness-minimalism findings balance constitutional rigor against unnecessary framework overhead. |
