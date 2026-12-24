# P-11: Stable Host Toolchain and Verified Language Interop

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Single stable host toolchain, out-of-process polyglot verified language `Interop`, proof caching, and excluded Track B language gate (`ADR-0009`).
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [ADR-0009 Two-Track Architecture](../adr/0009-shulini.md) | [Shulini Spec](../specs/sn.md) | [Rattle Dossier](../dossiers/rattle/README.md) | [Landscape Section 8D](../design/landscape.md)

---

## 1. Normative Rule

Sharbh builds its host kernel, daemon, workers, and UI on one mainstream, memory-safe, permissively licensed systems language. Emerging contract-verified or agent-native languages run strictly out-of-process as optional external targets, never as a host runtime rewrite.

* **Host-runtime freeze:** Keep core runtime binaries in stable Rust with mature cross-architecture (`arm64` and `x86_64`) and security ecosystems. Never bet ADE stability on preview-stage compilers.
* **Out-of-process verified `Interop`:** Invoke external verified or agent-native languages strictly through CLI, LSP, or sandboxed `WASI` boundaries behind one language-neutral `VerificationEnvelope`. Report `Unsupported` or `Unknown` honestly when a platform or external verifier is absent.
* **Incremental proof cache:** Cache verification obligations in `srx-oracle.db` by `(ast_hash, spec_hash, solver_version, flags)` so edit-verify loops re-check only dirty slices while interactive typing stays under `16 ms`.
* **License quarantine:** Never bundle external compilers or provers with un-audited folder-specific license exceptions or source-available compiler components inside Sharbh release archives.
* **Excluded Track B language gate (`ADR-0009`):** Keep the Track A host runtime (`44`-crate roadmap) strictly in stable Rust with zero Track B build or runtime dependency. Authorize excluded Track B (`shulni/crates/srx-sn` in [SharbhDev/shulni](https://github.com/SharbhDev/shulni), `Shulini` `.sn`) strictly under `[workspace].exclude` per [ADR-0009](../adr/0009-shulini.md) and [specs/sn.md](../specs/sn.md) for `512 MiB` SBC and `RP2350` MCU targets, gated by `G0`–`G17` and hard stop-loss triggers (`G0` `Blood` probe, `G2` 3-arm `7B`/`14B` benchmark against harness-matched constrained Rust, and `G14` Pi Zero 2 W probe). Prohibit Stage 1 ISO C11 from compiling cryptographic, `subtle`, `zeroize`, `HostOsSlab`, or `McuStaticVault` code (`SN-INV-01`, [ADR-0010](../adr/0010-pqc.md)).

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** Track A owns `srx-proto` (`VerificationEnvelope`), `srx-agent` (LSP/CLI dispatch), `srx-verify`, `srx-oracle`, `srx-wasm`, and `srx-wit`. Excluded Track B owns `shulni/crates/srx-sn` (Wave 0–4, pure Rust `std`, `unsafe_code = "forbid"`, zero Track A dependency).
* **Non-normative 2026 watchlist (`Interop`):** `Rattle`/`AnTT` (Dec 2026 `x86_64` Linux preview; folder-specific license exceptions quarantined), `Blood` (`MIT`; content-addressed AST concept informs cache keys), and `MoonBit` (source-available compiler strictly excluded from linking; external WASI guest only).
* **Current host toolchain:** Rust Edition `2024`, rolling MSRV declared in [AGENTS.md](../AGENTS.md) Section 1 (`#![forbid(unsafe_code)]` cores plus `#![deny(unsafe_code)]` `-sys` leaves).
* **Out-of-scope / owned elsewhere:** SPDX rules live in `P-01`; sandbox confinement lives in `P-02`; formal `Bucket D` precedence lives in `P-04`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Host toolchain pin and edition compliance | Live | `rust-toolchain.toml` and `Cargo.toml` in `.github/workflows/ci.yml` |
| External toolchain non-bundling check | Live | `deny.toml` and `crates/srx-xtask` packager manifests |
| Bounded verification cache and anti-spoofing | Live | `crates/srx-verify/tests/verify.rs` and `crates/srx-oracle/tests/oracle.rs` |
| Formal `cvc5` proof cache entries | Live | `crates/srx-verify/tests/cedar_smt.rs` (`DEF-004` closed) |
| `WASI` guest sandbox execution | Live | `crates/srx-wasm/tests/wasm_host.rs`, `srx-wasm --self-test`, and `K-INV-15` CI gate ([adr/0007-sandbox.md](../adr/0007-sandbox.md)) |
| Track B Wave 0–4 isolation, C11 conformance, `G3` `srx-lint`, `G7` trap lookup, `G17.6` `SN-INV-01`, `srx-sbc` parity, `G12` runtime parity, and `G8` Stage 2 `checker.sn`/`emitter.sn` checks | Live | `shulni/crates/srx-sn/tests/conformance.rs`, `prangri/wave2/sbc`, and `cargo xtask sn check` / `test` / `parity-sbc` / `parity-runtime` / `bootstrap-stage2` (`ci.yml`, [adr/0009-shulini.md](../adr/0009-shulini.md)) |
| Track B `G0`/`G2`/`G14` hardware probes and Wave 3–4 stop-loss gates | Planned (`Wave 3–4`) | `shulni/crates/srx-sn` and `prangri/wave2/sbc` ([adr/0009-shulini.md](../adr/0009-shulini.md), [specs/sn.md](../specs/sn.md)) |

## 4. Refused Anti-Patterns

* Rewriting `srxd` or `srx-ui` in a preview-stage, single-architecture, or un-audited language.
* Forcing user repositories off Rust, Python, TypeScript, or Go onto a bespoke language.
* Bundling source-available compilers or un-audited license exceptions inside core `Apache-2.0` archives.
* Blocking `srx-editor` typing on uncached formal-proof runs.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Out-of-process `Interop` incurs IPC serialization and external version-tracking overhead compared to an in-process compiler query engine. Coarse AST cache keys can miss transitive dependency invalidations until full merge checks run.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-11` sits in Rank 3. `P-01` (clean-room `Apache-2.0` Rust; Track B `sn-base` adds `WITH LLVM-exception`) and `P-06` (evidence-gated restraint) govern excluded Track B (`srx-sn`) advancement under [ADR-0009](../adr/0009-shulini.md). Fast `VerifyLane 0` feedback pairs cleanly with local repair loops in `P-13`.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-11` |
| :--- | :--- | :--- | :--- |
| [`10.1145/1538788.1538814`](https://doi.org/10.1145/1538788.1538814) | CACM 2009 | [verification](../research/verification.md) | Leroy (`CompCert`) proves end-to-end verified compilation works—and shows its multi-year specialization cost. |
| [`2303.05491v2`](https://arxiv.org/abs/2303.05491v2) | OOPSLA 2023 | [verification](../research/verification.md) | `Verus` brings SMT-checked formal contracts directly to mainstream Rust without a new host language. |
| [`2612.24169v1`](https://arxiv.org/abs/2612.24169v1) | arXiv 2026 | [verification](../research/verification.md) | `PL-Bench` evaluates LLM proof construction across type-system metatheory tasks. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | IEEE TSE 2023 | [agents](../research/agents.md) | `MultiPL-E` reveals sharp LLM code-generation accuracy drops on low-resource languages versus mainstream ecosystems; Sharbh keeps the host in widely represented Rust and gates any new guest language on solving that deficit. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | arXiv 2026 | [verification](../research/verification.md) | Even mature verification tools carry soundness bugs; Sharbh treats external language provers as cache-versioned `Interop` oracles behind `two-halves` liveness checks. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [dossiers/rattle/README.md](../dossiers/rattle/README.md) · [dossiers/blood/README.md](../dossiers/blood/README.md) · [adr/0007-sandbox.md](../adr/0007-sandbox.md) · [adr/0009-shulini.md](../adr/0009-shulini.md) · [adr/0010-pqc.md](../adr/0010-pqc.md) · [specs/sn.md](../specs/sn.md) · [specs/verify.md](../specs/verify.md)
