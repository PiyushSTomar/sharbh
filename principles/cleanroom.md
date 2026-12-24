# P-01: Pure-Rust Clean-Room and Permissive Boundary

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** `Apache-2.0` core, closed SPDX allowlist, `#![forbid(unsafe_code)]`, trait-wrapped `Foundation`, and four-class `Interop` wall.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [ADR Index](../adr/README.md) | [Workspace Rules](../AGENTS.md)

---

## 1. Normative Rule

Sharbh ships core software under a single permissive license (`Apache-2.0`) and builds differentiating components cleanly from public specifications. Core code forbids unsafe memory operations and isolates external dependencies behind stable internal interfaces.

* **Closed SPDX allowlist:** Linked Cargo crates allow only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, or `Apache-2.0 WITH LLVM-exception`. Scoped exceptions cover `Unicode-3.0` transitive data tables, `CDLA-Permissive-2.0` certificate roots, `Zlib` (`zlib-rs`, `foldhash`, `slotmap`), `ring`, and attributed `CC-BY-4.0` docs or weights.
* **Four-artifact-class boundary:** Separate (1) linked Cargo graphs, (2) native C-ABI and shared libraries, (3) external binaries, weights, and dictionaries, and (4) out-of-process `Interop` targets. Never bundle copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), source-available (`SUL-1.0`, `FSL`, `BSL`, `ELv2`), or proprietary code.
* **Memory-safety wall:** Pure-Rust core crates set `#![forbid(unsafe_code)]`. Restrict `#![deny(unsafe_code)]` to audited OS and FFI leaf crates with documented `SAFETY:` contracts.
* **Trait-wrapped foundations:** Wrap every reused permissive crate (`Foundation`) behind a first-party Sharbh trait so replacements never rewrite caller crates.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** All 30 runtime workspace crates (including `srx-proto`, `srx-policy`, `srx-kernel`, `srx-store`, `srx-sandbox`, `srx-pty`, `srx-vcs`, `srx-agent`, `srx-llm`, `srx-mcp`, `srx-lint`, `srx-editor`, `srx-relay`, `srx-mobile`, `srx-kit`, `srx-ui`, `srx-drive`, `srx-verify`, `srx-oracle`, `srx-index`, `srx-onnx`) plus `-sys` FFI leaves (`srx-proto-sys`, `srx-sandbox-sys`, `srx-pty-sys`, `srx-index-sys`).
* **Verdict taxonomy:** Classify every external tool as `Supersede`, `Foundation`, `Interop`, or `Disqualified` per [AGENTS.md](../AGENTS.md).
* **Normative anchors:** [specs/README.md](../specs/README.md), [adr/README.md](../adr/README.md), `deny.toml`, and `NOTICE`.
* **License audit scope:** Block `MPL-2.0` (`UniFFI`, `cbindgen`), `openssl-sys`, `onig`/`onig_sys`, and `option-ext`. Scope `Zlib` strictly to `zlib-rs`, `foldhash`, and `slotmap` via `deny.toml` with `NOTICE` attribution. Excluded `shulni/crates/srx-sn` keeps `Apache-2.0`, `unsafe_code = "forbid"`, and zero external crates ([ADR-0009](../adr/0009-shulini.md)); `shulni/crates/sn-base` uses `Apache-2.0 WITH LLVM-exception` ([ADR-0019](../adr/0019-licensing.md)). Excluded `-fno-lto` `srx-pqc-sys` C-ABI archives wrap `libcrux` and `ring` audited against `deny.toml` while keeping `aws-lc-rs` banned ([ADR-0010](../adr/0010-pqc.md)).

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| SPDX license and ban allowlist | Live | `deny.toml` via `cargo deny` in `.github/workflows/ci.yml` |
| `K-INV-15` dependency wall | Live | `cargo tree` checks in `.github/workflows/ci.yml` |
| `unsafe_code = "forbid"` + 6-crate `deny` allowlist | Live | `Cargo.toml` and `cargo xtask validate` (`srx-proto-sys`, `srx-pty-sys`, `srx-sandbox-sys`, `srx-pqc-sys`, `srx-arcade-sys`, `srx-mobile`) |
| `Miri` unsafe-boundary and `SAFETY:` contract checks | Live | `.github/workflows/miri.yml`, `srx-verify miri` (`V-TEST-10`), and `--audit-safety` in `.github/workflows/ci.yml` |
| Non-Cargo SBOM and symbol audit | Live | `crates/srx-verify/tests/sbom.rs` and `srx-verify --self-test` (`CycloneDX 1.6`, [specs/verify.md](../specs/verify.md)) |
| Workspace `CycloneDX 1.6` SBOM, `about.toml` SPDX audit, and offline `DSSE` release attestation | Live | `about.toml`, `cargo xtask release attest`, `srx-verify attest`, and `crates/srx-verify/tests/sbom.rs` |
| Clean-room `Apache-2.0` Nerd Font compiler and opt-in PUA profile gate (`ADR-0012`) | Live | `crates/srx-font/`, `cargo xtask font check`, and [adr/0012-font.md](../adr/0012-font.md) |

## 4. Refused Anti-Patterns

* Copyleft or source-available code copied from rival repos (including `omo` `SUL-1.0` and `unsloth` `AGPL-3.0` subdirectories). See [features/freeze.md](../features/freeze.md) Section 12.
* Bundled `OFL-1.1` fonts, `espeak-ng` (`GPL-3.0`), `MPL-2.0` `UniFFI`/`cbindgen`, or copyrighted ASD-STE100 dictionary files.
* Direct exposure of third-party crate types inside `srx-proto` or public traits.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Clean-room reimplementation takes longer upfront than wrapping rivals. Sole `Apache-2.0` carries an explicit patent grant, Section 3 defensive termination, and Section 6 trademark carve-out ([ADR-0019](../adr/0019-licensing.md)).
* **Conflict precedence:** Under `M-01` Two-Phase Precedence in [principles/README.md](./README.md), `P-01` sits in Rank 1. Collisions with `P-02` (for example `bwrap`, Linux guest kernels, or `git` CLI) resolve across the four-artifact-class wall: linked code obeys `P-01`, and copyleft OS/microVM isolation runs strictly out-of-process as `Interop`.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-01` |
| :--- | :--- | :--- | :--- |
| [`10.1145/361598.361623`](https://doi.org/10.1145/361598.361623) | CACM 1972 | [orchestration](../research/orchestration.md) | Parnas information hiding backs trait-wrapped `Foundation` boundaries so upstream swaps stay local. |
| [`10.1145/3371109`](https://doi.org/10.1145/3371109) | POPL 2020 | [verification](../research/verification.md) | Stacked Borrows defines formal aliasing invariants for Rust `unsafe` leaf boundaries. |
| [`10.1145/3735592`](https://doi.org/10.1145/3735592) | PLDI 2025 | [verification](../research/verification.md) | Tree Borrows refines soundness rules for auditing `#![deny(unsafe_code)]` FFI leaves. |
| [`10.1145/3798277`](https://doi.org/10.1145/3798277) | TOSEM 2026 | [verification](../research/verification.md) | Empirical study shows encapsulation and tooling discipline govern unsafe Rust risk. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`2612.15912v1`](https://arxiv.org/abs/2612.15912v1) | arXiv 2026 | [verification](../research/verification.md) | FerroLens finds flawed `SAFETY:` comments hide soundness bugs; Sharbh confines `unsafe` to `-sys` leaves and requires executable checks (`Miri`, ABI assertions) rather than prose alone. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [AGENTS.md](../AGENTS.md) · [adr/README.md](../adr/README.md) · [adr/0009-shulini.md](../adr/0009-shulini.md) · [adr/0010-pqc.md](../adr/0010-pqc.md) · [specs/README.md](../specs/README.md) · [features/freeze.md](../features/freeze.md)
