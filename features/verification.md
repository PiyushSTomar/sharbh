# Feature Spec: Verification Lanes and Blind Holdouts

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-verify`, `srx-oracle`, `srxd`
* **ADRs:** [ADR-0003](../adr/0003-search.md)
* **References:** [Feature Matrix](./matrix.md) | [ASD-STE100 Linters](../dossiers/asd-ste100-linters/README.md)

Sharbh separates code generation from proof and holdout evaluation so autonomous agents cannot game tests or hide failures.

---

## 1. Risk-Tiered Verification Pipeline

```mermaid
flowchart LR
    Turn["Agent Edit"] --> T0["Tier 0 (under 200 ms): cargo check, ast-grep-core, srx-lint"]
    T0 --> T1["Tier 1 (Seconds): proptest, turmoil, Miri, Z3, Kani"]
    T1 --> T2["Tier 2 (Async): Verus, Lean 4, VVAH, Strix, cargo-fuzz"]
    T2 --> Holdout["srx-oracle Separate-NS Holdout Barrier"]
    Holdout --> Audit["Hash-Chained srx-audit.db + Refinery Queue"]
```

---

## 2. Core Verification Mechanisms

* **Separate-namespace `srx-oracle`:** Run `srx-oracle` inside its own mount or Kubernetes namespace with `srx-oracle.db` unreachable by `srx-agent`.
* **Decrement before execute:** Subtract and commit probe caps inside `srx-oracle.db` before running any holdout probe so crashes never grant free retries.
* **`AuthorView` vs `AuditorView`:** Expose only typed `AuditorView` verdicts back across the barrier. Never leak holdout source files or assertion internals.
* **`Bucket D` / `Bucket N` split:** Keep deterministic spec checks (`Bucket D`) separate from noisy heuristic or LLM checks (`Bucket N`).
* **Eight `VerificationEnvelope` statuses:** Return `Pass`, `Fail`, `Unknown`, `Timeout`, `ResourceExhausted`, `Cancelled`, `Skipped`, or `NotApplicable`. Never map `Unknown` or `Timeout` to `Pass`.
* **Pure-Rust `srx-lint`:** Link `Apache-2.0` `harper-core` with user-supplied `.srx/ste-glossary.toml` to check ASD-STE100 Issue 9 rules across docs, CLI help, UI labels, and errors. Ship zero copyrighted ASD dictionary files.
* **New-code quality gates and `AI Code Assurance`:** Scope blocking checks to active `ChangeId` hunks and `ai_blame_spans`. Keep legacy debt in an opt-in backlog.
* **Three-state `OSV`/`RustSec` reachability:** Use signed offline `srx-advisory.db` packs. Return `Reachable`, `ProvenUnreachable`, or `DynamicUnknown` (`Hold`); never hide incomplete `SCIP` paths.
* **Shared secret matcher and `SARIF 2.1.0`:** Reuse one linear-time regex/Aho-Corasick matcher with redaction across `srx-sandbox`, `srx-index`, and `srx-verify`. Keep `ast-grep-core` for `10–20` IaC rules and normalize external `SARIF 2.1.0` (`Wiz`, `SonarQube`, `Trivy`, `Opengrep`, `Gitleaks`, `Checkov`) as `UnverifiedCandidate`.
* **Hash-chained `srx-audit.db`:** Protect audit rows, breaker states, mirrored oracle receipts, and `sigstore` attestations with `BEFORE UPDATE`/`BEFORE DELETE` triggers and `prev_row_hash` chains.
* **Offline 4-layer containment proof (`sharbh.attack-proof/v1`):** Run `srx verify drill --keep-evidence ./proof` (`cargo xtask bench proof`) against synthetic fixtures to verify secret isolation, `OrgMdm`/`Cedar` downgrade denial, out-of-process `srx-oracle` lock, and `DSSE` tamper detection ([design/proof.md](../design/proof.md)).

---

## 3. Trade-offs and Mitigations

* **Heavy formal-proof runtime:** Push `Verus`, `Lean 4`, `Kani`, and fuzzing to async `Tier 2` lanes or burst them via `srx-cluster`.
* **Flaky `Unknown` retries:** Cache negative and `Unknown` envelopes by `(tree_hash, tool_version)` so agents do not loop endlessly without changing code.

---

## 4. Verification Targets

* Confirm `srx-agent` receives `EACCES` or `ENOENT` when attempting to open `srx-oracle.db`.
* Confirm `srx-audit.db` triggers reject `UPDATE` and `DELETE` statements and verify `prev_row_hash` chain integrity.
* Confirm `srx verify drill --keep-evidence ./proof` reports `passed == true` and `canary_leaked_bytes == 0`, and that `srx audit verify-bundle` detects payload tampering.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1145/3371109`](https://doi.org/10.1145/3371109) | `adopt` | [verification](../research/verification.md) | Stacked Borrows grounds aliasing soundness checks under `Miri`. |
| [`2303.05491v2`](https://arxiv.org/abs/2303.05491v2) | `adopt` | [verification](../research/verification.md) | Verus informs optional formal proof workflows for core Rust invariants. |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) | `adopt` | [fuzzing](../research/fuzzing.md) | QuickCheck grounds property-based testing inside `srx-verify` suites. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test overfitting motivates strict `srx-oracle` blind holdout isolation. |
| [`2612.11350v1`](https://arxiv.org/abs/2612.11350v1) | `baseline` | [fuzzing](../research/fuzzing.md) | `SWE-Fuzz` supplies a repository-level agentic fuzzing baseline for `srx-verify`. |
| [`2308.04748v3`](https://arxiv.org/abs/2308.04748v3) | `baseline` | [fuzzing](../research/fuzzing.md) | `Fuzz4All` informs polyglot LLM-guided fuzz-input generation benchmarks. |
