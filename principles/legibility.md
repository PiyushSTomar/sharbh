# P-15: Unambiguous Human Communication

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 4 — Human Experience
* **Scope:** ASD-STE100 Issue 9 on canonical shipped surfaces, tool-borne compliance, zero bundled copyrighted dictionary, and machine/human channel boundary.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Workspace Rules](../AGENTS.md) | [Verification Spec](../specs/verify.md)

---

## 1. Normative Rule

All canonical human-facing specifications, decisions, CLI help text, UI labels, and error messages use clear, short, unambiguous Simplified Technical English (`ASD-STE100 Issue 9`). Automated repository tooling carries the compliance burden so contributors focus on engineering intent rather than memorizing style manuals.

* **Controlled prose rules:** Keep descriptive sentences short (at most 25 words), procedural sentences shorter (at most 20 words), active voice, simple tenses, and one word for one meaning. Remove contractions, idioms, promotional adjectives, and filler verbs (`use` instead of `utilize` or `leverage`; `make sure` instead of `ensure`).
* **Tool-borne compliance:** Enforce style rules through fast local checks (`srx-lint`, `srx-docgen`) with exact line diagnostics and preferred replacements. Apply strict blocking checks only to canonical normative artifacts and shipped UI/CLI/error strings; exempt informal issues, PR comments, and brainstorm threads.
* **Channel separation:** Keep terse compression strictly inside agent-to-tool machine traffic (`P-10`). Human-facing summaries, docs, errors, and labels stay strictly in ASD-STE100 prose.
* **Copyright IP boundary:** Never commit, bundle, or redistribute copyrighted ASD-STE100 Issue 9 specification text or official ASD dictionary files. Accept an optional user-supplied dictionary path at runtime only.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-lint` (runtime workspace crate) and `srx-docgen` (standalone tooling crate), plus `.srx/ste-glossary.toml` (`technical_names`, `technical_verbs`, `banned_terms`, `preferred_replacements`).
* **Synchronized headers and blocks:** Guard derived counts, versions, and tables inside `<!-- srx:sync:start:<id> -->` and `<!-- srx:sync:end:<id> -->` markers rendered automatically by `srx-docgen`.
* **Public-doc jargon gate:** Exclude internal authoring workflow terms listed in `crates/srx-docgen/src/check.rs` from public docs (`README.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `SECURITY.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CONDUCT.md`).
* **Normative anchors:** [AGENTS.md](../AGENTS.md) Section 4, [specs/verify.md](../specs/verify.md) (`V-INV-09`), and `.srx/ste-glossary.toml`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| `srx-lint` `STE-001..STE-005` and dictionary `O_NOFOLLOW` | Live | `crates/srx-lint/tests/lint.rs` (`DEF-006` closed) and `--errors-only` in `.github/workflows/ci.yml` |
| Header, link, Mermaid, arXiv, and banned-term checks | Live | `cargo xtask docs check` (`.githooks/pre-commit`, `docs.yml`) |
| `PUBLIC_JARGON` check on public docs and site HTML | Live | `srx-docgen` and `srx-site` checks (`docs.yml`) |
| External dictionary SHA-256 runtime opt-in | Live | `crates/srx-lint/` (`V-INV-09`) |

## 4. Refused Anti-Patterns

* Committing or bundling official ASD-STE100 dictionary files or specification text ([AGENTS.md](../AGENTS.md) Section 4).
* Shipping vague errors, contractions, or marketing fluff inside CLI help, UI labels, or normative specs.
* Blocking external contributors on informal PR discussion prose or requiring them to purchase a copyrighted dictionary.
* Hand-editing auto-synced documentation markers instead of running `cargo xtask docs sync`.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Curating `.srx/ste-glossary.toml` and checking sentence limits adds minor editing friction. Automated prose rewrites need diff review to confirm technical meaning stays intact.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-15` sits in Rank 4. Against `P-14` (contributor ergonomics), `srx-lint` runs locally in `< 200 ms` and exempts informal discussion. Against `P-10` (token compaction), channel separation keeps machine traffic compact and human prose explicit.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-15` |
| :--- | :--- | :--- | :--- |
| [`10.1162/COLI_a_00168`](https://doi.org/10.1162/COLI_a_00168) | Comp. Linguistics 2014 | [verification](../research/verification.md) | Kuhn surveys 100+ Controlled Natural Languages, proving reduced ambiguity improves human and machine comprehension. |
| [`2611.35056v1`](https://arxiv.org/abs/2611.35056v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Clear written design intent improves downstream agent fidelity and review speed. |
| [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1) | arXiv 2026 | [orchestration](../research/orchestration.md) | Specification-driven engineering depends on unambiguous normative requirements. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1145/1982185.1982510`](https://doi.org/10.1145/1982185.1982510) | ACM SAC 2011 | [verification](../research/verification.md) | Controlled natural language interfaces add authoring constraints and learning overhead; Sharbh supplies fast local `srx-lint` diagnostics, a repo glossary, and exempts informal contributor discussion. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [AGENTS.md](../AGENTS.md) · [specs/verify.md](../specs/verify.md) · [features/tokens.md](../features/tokens.md) · [DEFERRED.md](../DEFERRED.md)
