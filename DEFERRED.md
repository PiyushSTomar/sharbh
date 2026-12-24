# Sharbh Deferred Enforcement Register

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Active Baseline
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Verification Spec](./specs/verify.md) | [Release Roadmap](./design/roadmap.md) | [Workspace Rules](./AGENTS.md)

This register tracks each specification requirement that lacks live executable enforcement. CI compares the count of rows with an empty `Enforced By` column against the prior commit on `main`, and any unapproved increase fails CI unless an ADR records it.

| ID | Spec Ref | Enforced By | Rationale |
| :--- | :--- | :--- | :--- |
| `DEF-001` | `specs/proto.md` | `crates/srx-proto/tests/fuzz_wire.rs`, `crates/srx-proto/tests/proto.rs` | Enforced by bounded `OSC` parser (`133`/`7501`/`7577`/`8`) and wire/TLV/OSC `proptest` fuzz suites in `srx-proto`. |
| `DEF-002` | `specs/kernel.md` | `crates/srx-store/tests/store.rs`, `crates/srx-kernel/tests/kernel.rs` | Enforced in Checkpoint `0A`: all 7 `srx-audit.db` tables, 14 abort triggers, tamper checks, and RFC 8785 JCS golden vectors pass. |
| `DEF-003` | `specs/sandbox.md` | `crates/srx-sandbox-sys/tests/sandbox_sys.rs`, `crates/srx-sandbox/tests/sandbox.rs` | Enforced by OS confinement (`Seatbelt`, `Landlock`/`seccomp`, Windows batch/job probes), SSRF/redirect guards, `PreviewProxy`, and `srx-proxy` tests. |
| `DEF-004` | `specs/verify.md` | `crates/srx-verify/tests/cedar_smt.rs`, `crates/srx-policy/tests/policy.rs` | Enforced by deterministic SMT-LIB2 `Cedar` invariant proofs, `Q4` SHA-256 `cvc5` `Interop` checks, `AvailabilityHold` fallback, and live `CedarPolicyEngine` witnesses. |
| `DEF-005` | `specs/surfaces.md` | `crates/srx-drive/tests/def_005.rs`, `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-web/tests/w5_bundle.rs`, `crates/srx-xtask/tests/web.rs` | Enforced by `W1`–`W4` RSS and leak-slope gates, hardware-tier metadata checks, `W5` gzip and DOM/`Canvas2D` checks, `AccessKit` latency gates, and release exclusion scans. |
| `DEF-006` | `specs/verify.md` | `crates/srx-lint/tests/lint.rs` | Enforced by `srx-lint` ASD-STE100 rules (`STE-001..STE-005`), glossary allowlists, and `O_NOFOLLOW`/SHA-256 external dictionary checks. |
