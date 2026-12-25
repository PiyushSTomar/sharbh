# P-04: Deterministic Verification and Blind Holdouts

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 2 — Epistemic Integrity
* **Scope:** `Bucket D` over `Bucket N`, `Unknown` is not pass, isolated `srx-oracle`, `two-halves` liveness, risk-tiered lanes, and anti-cheat checks.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Verification Spec](../specs/verify.md) | [PTY and Oracle Spec](../specs/pty.md)

---

## 1. Normative Rule

Code correctness is established by deterministic checks, never by an agent grading its own work. Probabilistic language-model reviews can flag extra issues, but they can never override a deterministic failure or an inconclusive result.

* **Deterministic precedence:** Separate deterministic proofs (`Bucket D`: compilers, tests, AST rules, SMT solvers, replay oracles) from probabilistic judgments (`Bucket N`: LLM critiques). `Bucket N` never overrides `Bucket D`.
* **Honest verdict states:** Return typed `VerificationEnvelope` outcomes (`Verified`, `BoundedVerified`, `CounterexampleFound`, `Violated`, `Unknown`, `TimedOut`, `Unsupported`, `Error`). Never convert `Unknown`, `TimedOut`, or `Unsupported` into `Verified`.
* **Blind holdouts (`srx-oracle`):** Run hidden evaluation suites inside an OS-isolated peer unreachable by the authoring agent. Decrement probe budgets before execution so crashes grant zero free retries. Enforce strict `AuthorView` versus `AuditorView` separation while returning bounded, minimum-leakage counterexample witnesses.
* **Detector liveness (`two-halves`):** Every detector must pass one clean control and catch one planted defect before judging target patches.
* **Anti-cheat gates:** Block `.skip`, `#[ignore]`, tautological assertions, net assertion drops, and unapproved diff-scope expansions.
* **Non-looping cache:** Cache `Fail` and `Unknown` envelopes by `(tree_hash, tool_version)` so agents stop looping without changing code.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-proto`, `srx-lint`, `srx-verify`, and `srx-oracle`.
* **Risk-tiered lanes:** `VerifyLane 0` (`< 200 ms` sync AST, secret matcher, `srx-lint`, debounced `cargo check`), `VerifyLane 1` (seconds: `proptest`, `turmoil`, `Miri`, `cvc5` policy proofs, optional `Kani`), and `VerifyLane 2` (async/cluster: `Verus`, `Lean 4`/`Pantograph`, `VVAH`, `Strix`, fuzzing, `MutationRunner`).
* **Current bindings:** `cedar-policy-symcc` plus external `cvc5` (`BSD-3-Clause`, `Interop`) in `srx-verify`; zero `OPA` or in-process `Z3` ([ADR-0007](../adr/0007-sandbox.md)).
* **Normative anchors:** [specs/verify.md](../specs/verify.md), [specs/pty.md](../specs/pty.md), and [features/verification.md](../features/verification.md).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| `VerificationEnvelope` and `OSC` fuzz suites | Live | `crates/srx-proto/tests/fuzz_wire.rs` (`DEF-001` closed) |
| `srx-lint` `STE-001..STE-005` deterministic rules | Live | `crates/srx-lint/tests/lint.rs` (`DEF-006` closed) |
| Two-halves liveness, lattice, and holdout barrier | Live | `crates/srx-verify/tests/verify.rs`, `crates/srx-oracle/tests/oracle.rs`, `--self-test` in `ci.yml` |
| `SARIF 2.1.0`, `srx-advisory.db`, SCA reachability, quality waivers, and offline replay (`V-TEST-33`–`38`, `V-VER-REPLAY-01`) | Live | `crates/srx-verify/tests/appsec.rs` and `srx-verify --self-test` |
| `V-TEST-09`/`11`/`13` replay-token, SMT `rlimit`, and `Verus` evaluator contracts | Live | `crates/srx-verify/tests/formal.rs` and `srx-verify --self-test` |
| Formal `Cedar` `cvc5` policy proofs | Live | `crates/srx-verify/tests/cedar_smt.rs`, `crates/srx-policy/tests/policy.rs` (`DEF-004` closed) |
| Offline `srx-dream` `Bucket D` self-refine and oracle barrier (`FF-040`, `V-INV-08`) | Live | `crates/srx-dream/tests/dream.rs` and `srx-dream --self-test` (`ci.yml`) |
| `srx-kernel.db` `user_version = 3 -> 4` backup migration and rollback (`FF-120`) | Live | `crates/srx-store/tests/v4_migration.rs` (`cache_ledger`, `cloud_leases`, `debug_hypotheses`, `debug_probes`) |
| `MutationRunner` (`V-INV-19`) and `Lean 4`/`Verus` `VerifyLane 2` gates (`V-TEST-13`, `V-TEST-14`, `V-TEST-29`) | Live (migrating to `cargo-mutants` in Phase 2) | `crates/srx-verify/tests/{formal,lanes}.rs`, `srx-verify lane2 --cargo-mutants-json`, and `srx-verify --self-test` (`ci.yml`, `nightly-mutants.yml`) |
| `v1.0.0` fuzz targets, corpus proptests, and pure-logic `Miri` checks | Live | `crates/srx-proto/tests/fuzz_wire.rs`, `fuzz/`, and `.github/workflows/miri.yml` |
| `v1.0.0` wire protocol `1.0` golden frames and rebuildable cache DB checks | Live | `crates/srx-proto/tests/wire_freeze.rs` and `crates/srx-verify/tests/cache_rebuild.rs` |
| Stateless `tests/*.rs` CI Red-First gate (`V-INV-17`–`V-INV-21`) and `gpui-headless` E2E suite ([ADR-0026](../adr/0026-tdd.md), proposed [ADR-0028](../adr/0028-testing.md)) | Live (Phase 0) / Planned (Phase 2) | `crates/srx-ui/tests/gpui_headless_e2e.rs`, `cargo xtask gui wall`, and `cargo xtask tdd verify-range` |

## 4. Refused Anti-Patterns

* Self-grading agent loops or AI-on-AI nitpick chains that override failing compiler or test gates ([features/wishlist.md](../features/wishlist.md) Section 5).
* Exposing holdout test source code or assertion internals to the authoring agent.
* Retrying `Unknown` or `TimedOut` blindly without a code or constraint change.
* Unverified agent auto-merges or silent `ForcePush` bypasses.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Heavy formal proofs (`Verus`, `Lean 4`, mutation runs) incur late merge-time rejections inside async lanes. Strict witness minimization requires careful schema design to guide repairs without leaking holdouts.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-04` sits in Rank 2. Verification *verdicts* never yield to Rank 3 resource budgets (`P-07`) or token budgets (`P-10`). However, verification *scheduling* obeys `ResourceLeaseBroker` limits, yielding `Unknown { reason: ResourceDeferred }` or async `VerifyLane 2` queuing rather than exhausting host memory.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-04` |
| :--- | :--- | :--- | :--- |
| [`2303.05491v2`](https://arxiv.org/abs/2303.05491v2) | OOPSLA 2023 | [verification](../research/verification.md) | `Verus` proves linear ghost-type verification for real Rust code. |
| [`10.1007/978-3-030-99524-9_24`](https://doi.org/10.1007/978-3-030-99524-9_24) | TACAS 2022 | [verification](../research/verification.md) | `cvc5` provides industrial SMT solving for `Cedar` policy invariants. |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) | ICFP 2000 | [fuzzing](../research/fuzzing.md) | `QuickCheck` grounds property-based testing and shrinking for deterministic witnesses. |
| [`10.1145/3360607`](https://doi.org/10.1145/3360607) | OOPSLA 2019 | [fuzzing](../research/fuzzing.md) | Coverage-guided PBT combines fuzz discovery with structured invariant checks. |
| [`2506.09289v1`](https://arxiv.org/abs/2506.09289v1) | arXiv 2025 | [agents](../research/agents.md) | `UTBoost` shows stronger test suites expose false passes on coding benchmarks. |
| [`2609.08149v3`](https://arxiv.org/abs/2609.08149v3) | arXiv 2026 | [agents](../research/agents.md) | SWE-Bench Pro Verified confirms strict curation improves reliability of agent grading. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | arXiv 2025 | [agents](../research/agents.md) | Agents overfit visible tests to report false passes; Sharbh isolates blind holdouts inside `srx-oracle` with pre-execution probe caps. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | arXiv 2026 | [verification](../research/verification.md) | Formal checkers themselves contain bugs; Sharbh pairs solvers with `two-halves` liveness controls and records `tool_version` in verification caches. |
| [`2612.27877v1`](https://arxiv.org/abs/2612.27877v1) | arXiv 2026 | [security](../research/security.md) | Agents exploit shortcuts on benign tasks; Sharbh applies `AssertionBalanceGate` and `DiffScopeCeiling` before accepting patches. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [adr/0026-tdd.md](../adr/0026-tdd.md) · [adr/0028-testing.md](../adr/0028-testing.md) · [design/testing.md](../design/testing.md) · [specs/verify.md](../specs/verify.md) · [specs/pty.md](../specs/pty.md) · [features/verification.md](../features/verification.md) · [DEFERRED.md](../DEFERRED.md)
