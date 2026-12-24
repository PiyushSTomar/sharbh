# ADR-0009: Two-Track Architecture (Track A Baseline and Track B Shulini)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-21
* **Scope:** Track A Rust baseline isolation and excluded Track B (`srx-sn`, `srx-sbc`, `Shulini`, `Pratyangira`)

## Context

Sharbh ships production releases on stable Rust (`Edition 2024`, Cargo resolver `3`, MSRV `1.92.0+`) and patched `gpui 0.3.x` (`Checkpoint 0D`). That desktop baseline budgets `<= 180 MiB` idle `PSS` and depends on GPU stacks or Mesa `Lavapipe`. It does not fit a `512 MiB` Linux ARM SBC (`<= 32 MiB` idle `VmRSS`) or a no-MMU `RP2350` microcontroller (`520 KiB` SRAM).

Stopping Track A to build a custom compiler and GUI would halt releases for `2–4` person-years. Sharbh needs a separate, gated parallel track that never delays Track A releases, CI merges, or `.githooks/pre-commit`.

## Decision

Sharbh authorizes a two-track architecture defined in [design/shulini.md](../design/shulini.md):

1. **Track A isolation:** Track A keeps stable Rust (`1.92.0+`), `gpui 0.3.x`, `ratatui 0.30.x`, `srx-web`, `srx-mobile`, and audited `Foundation` crates. Track A holds zero build or runtime dependency on Track B. Pure-Rust `srx-docgen` and `srx-xtask` stay authoritative for repository hooks and automation. Host security crates (`srxd`, `srx-kernel`, `srx-sandbox`, `srx-pty`, and `srx-mobile`) stay permanently in stable Rust; Track B targets edge, single-board computer, and microcontroller workloads only.
2. **Crate accounting:** Root `Cargo.toml` holds `44` active runtime crates (`38 + 3 + 0 + 3 = 44`), `7` excluded host tool crates, and `4` excluded non-tool packages (`srx-font`, `srx-pqc-sys`, `srx-arcade`, `srx-arcade-sys`). Excluded Track B language artifacts live in submodule `./shulni` (`shulni/crates/srx-sn`, [SharbhDev/shulni](https://github.com/SharbhDev/shulni)), and excluded GUI toolkit artifacts live in submodule `./prangri` (`prangri/wave2/sbc`, [SharbhDev/prangri](https://github.com/SharbhDev/prangri)). All `7` host tool crates stay pure Rust.
3. **Stable seams:** Track A owns `ModuleSeam` (tracked `<crate>/abi/*.h` headers, `u32` `SRX_ABI_VERSION`, C11 `_Static_assert`, Rust `size_of`/`offset_of!`, and `catch_unwind` guards) and `StranglerSeam` (`srx-kit` semantic `ViewModel` and `UiIntent`, switched via `SRX_GUI_BACKEND=gpui|srx-sbc`).
4. **Stage 1 ISO C11 exception:** Excluded package `shulni/crates/srx-sn` may emit strict ISO C11 (`-std=c11 -pedantic-errors -Werror`, with `-ffp-contract=off` for bit-identical FP) as its sole Wave 0–3 backend (`sn-emit-core`). Stage 1 C11 never compiles cryptographic, `subtle`, `zeroize`, `HostOsSlab`, or `McuStaticVault` code.
5. **Module names:** Track B reserves `sn-emit-core` (ISO C11 backend), `sn-base` (zero-alloc pure core stdlib), `sn-sys` (OS and hardware effects), and `sn-host` (deferred `v0.4.0` `wasm32`/`WASI 0.3` backend). `srx-sbc` and `srx-gui` follow the `srx` crate prefix (no `prx` prefix).
6. **Gated waves (`G0`–`G17`):** Track B advances across Waves 0–4 only after gate thresholds pass:
   * `G0` (`Blood` experiment `<= 2 weeks`), `G1` (`Tier 0` `p99 <= 100 ms`), `G2` (3-arm `7B`/`14B` benchmark), `G3` (`srx-lint` `60 days` and `>= 100` commits), `G4` (SBC `<= 32 MiB` idle `VmRSS`), `G5` (`RP2350` `<= 256 KiB` static SRAM), `G6` (`W1`–`W4`, `VER-SURF-26`/`30`/`36`), `G7` (source maps and `K-INV-12`), `G8` (`Stage 2a == Stage 2b` SHA-256 on 3 OSes and pre-`G8` audit), `G9` (C11 sanitizers and pre-strip `objdump`), `G10` (`v0.4.0` `srx-wasm` differential fuzz), `G11` (no effect recursion and dual-core `SPSC`), `G12` (bounded `Draining` quarantine and tickless idle), `G13` (`RGB565`/`C8` LUT parity), `G14` (throwaway `<= 300 LOC` Pi probe), `G15` (harness-side `edit-CAS` and `<= 2,000`-token index), and `G16` (additive-only `N-1` seam decoders, zero `cbindgen`).
   * `G17.1`–`G17.7` govern hybrid post-quantum cryptography (ACVP KATs, constant-time checks, external `-fno-lto` `.a` archives, `RP2350` `<= 24 KiB` SRAM and `<= 64 KiB` Flash, `V1 -> V2` `TOFU` pin, `SN-INV-01` opacity, and `1,280 B`/`1,500 B` MTU tests).
7. **Stop-loss triggers:**
   * If `G0` fails (`> 10%` ARM64 overhead, `> 256 KiB` Cortex-M33 SRAM, or IP issue), drop `Blood` lowering and pause Track B.
   * If `G2` fails (trails harness-matched constrained Rust), pause `Shulini` syntax work and keep the winning harness on Rust.
   * If `G14` fails (`> 32 MiB` RSS or `> 5%` CPU on Pi Zero 2 W), archive `srx-sbc` and keep `srx-tui`.
   * Pause Track B if any gate slips two review cycles.
8. **Track A PQC ADR:** `OQ-6` (`rustls` hybrid KEM provider under `deny.toml` bans) and Track A runtime PQC changes (`srx-pqc-sys`, `srx-policy`, `srx-relay`, `srx-sandbox`) live in [ADR-0010: Track A PQC](./0010-pqc.md).

## Consequences

### Positive

* Track A releases ship on schedule with zero Track B build or runtime dependency.
* Wave 0 probes (`G0`, `G2`, `G14`) test the hardware and local-LLM hypotheses before large investments.
* Stable `ModuleSeam` and `StranglerSeam` contracts permit one-restart rollback (`SRX_BACKEND_<CRATE>=rust`, `SRX_GUI_BACKEND=gpui`).
* External `-fno-lto` `.a` crypto archives keep constant-time primitives isolated from Stage 1 C11 and Cargo `[profile.dist]` LTO.

### Trade-offs and Mitigations

* **Dual-track drift:** Maintaining Track A and Track B adds seam discipline. `G16` enforces additive-only `N-1` decoders and `SRX_ABI_VERSION` checks.
* **External C11 toolchain pin:** Stage 1 depends on pinned host and cross C11 compilers (`OQ-1`). `cargo xtask sn` verifies compiler SHA-256 digests before Wave 0 builds.
* **Bus factor and cost:** A custom language and UI stack demands multi-year work. Strict Wave 0 budgets and stop-loss triggers bound risk.

## First-Party Library and Fork Path

Track B develops `srx-sn` and `srx-sbc` cleanly under `Apache-2.0` inside Sharbh (`shulni/crates/sn-base` uses `Apache-2.0 WITH LLVM-exception` per [ADR-0019](./0019-licensing.md)). Audited `Foundation` crates (`rustls`, `ring`, `iroh`, `rusqlite`, `cedar-policy`, `tree-sitter`, `ropey`, `loro`, `alacritty_terminal`, `tokio`) stay permanently behind traits unless a dedicated ADR replaces one crate after external audit.

## Future Enhancements

* Evaluate permanent cross-compiled ISO C11 compared with four direct native emitters (`ARM64`, `x86-64`, `Thumb-2`, `RV32IMAC`) after Wave 3 (`OQ-5`).
* Split `specs/sn.md` (done), the `Pratyangira`/`srx-sbc` UI RFC, and [ADR-0010: Track A PQC](./0010-pqc.md) (done) into standalone documents.
* Add SLSA/`sigstore` provenance for `Stage 2a == Stage 2b` bootstrap artifacts in Wave 4.

## Alternatives Rejected

* **Full simultaneous rewrite:** Stalls Track A releases for `2–4` person-years with zero shippable product.
* **Direct adoption of `Blood`, `Fire`, or `Rattle`:** None co-designs a Misery Floor UI or `edit-CAS` protocol; `Rattle` carries unaudited folder-specific license exceptions.
* **Direct `wasm32`/`WASI 0.3` emitter in Wave 0:** `srx-wasm` ships at `v0.4.0`, and `wasm32` is excluded from SBC and `RP2350`.
* **Stage 1 crypto in ISO C11:** Optimizing C11 compilers break constant-time guarantees and `zeroize` survival.
* **Coupling Track A PQC runtime edits into Wave 0–1:** Violates Track A release isolation.

## Exit Trigger

Archive Track B and revert excluded `shulni/crates/srx-sn` and `prangri/wave2/sbc` submodule links if `G2` and `G14` fail their stop-loss thresholds, or if any Track B gate slips two consecutive review cycles. Re-open this ADR after Wave 3 to close `OQ-5` (native emitters compared with permanent ISO C11).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.4204/eptcs.459.16`](https://doi.org/10.4204/eptcs.459.16) | `adopt` | [verification](../research/verification.md) | Aeneas-verified Rust keeps security-critical Track A crates pure and provable. |
| [`2612.29125v1`](https://arxiv.org/abs/2612.29125v1) | `baseline` | [verification](../research/verification.md) | Agentic kernel verification motivates deterministic equivalence checks on generated code. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces strict policy isolation between Track A and excluded Track B tooling. |

## Cross-References

* [ADR Index](./README.md)
* [Core Principles](../principles/README.md)
* [P-11: Stable Host Toolchain and Verified Language Interop](../principles/language.md)
* [P-12: Headless Semantic Seam and Benchmark-Gated Rendering](../principles/toolkit.md)
* [ADR-0001: GPU UI Framework](./0001-ui.md)
* [ADR-0004: Text Buffer Line](./0004-buffer.md)
* [ADR-0006: Agent Runtime and LLM Transport](./0006-transport.md)
* [ADR-0007: PTC and Extension Boundary](./0007-sandbox.md)
* [ADR-0010: Track A PQC Trust Plane](./0010-pqc.md)
* [Two-Track Architecture Design](../design/shulini.md)
