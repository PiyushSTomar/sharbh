# Normative Specification Pointer: Shulni Compiler (`srx-sn`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active Pointer
* **Standard:** ASD-STE100 Issue 9
* **Frozen ADRs:** [ADR-0009: Two-Track Architecture](../adr/0009-shulini.md)
* **Cross-References:** [Specs Index](./README.md) | [P-11 Language](../principles/language.md) | [Two-Track Design Pointer](../design/shulini.md) | [Workspace Rules](../AGENTS.md)

The normative `srx-sn` compiler, typed SSA IR, strict ISO C11 emitter, and `edit-CAS` specification moved to submodule `./shulni`:

* **Language specification:** [SharbhDev/shulni `specs/sn.md`](https://github.com/SharbhDev/shulni/blob/main/specs/sn.md)
* **Bootstrap compiler crate:** `shulni/crates/srx-sn`
* **Stage 1 ISO C11 ADR:** [SharbhDev/shulni `adr/0001-stage1-c11.md`](https://github.com/SharbhDev/shulni/blob/main/adr/0001-stage1-c11.md)

Prangri GUI toolkit SBC specifications moved to submodule `./prangri`:

* **SBC specification:** [SharbhDev/prangri `specs/sbc.md`](https://github.com/SharbhDev/prangri/blob/main/specs/sbc.md)
* **SBC probe and Wave 2 core:** `prangri/probes/sbc` and `prangri/wave2/sbc`

Run `git submodule update --init shulni prangri` before running `cargo xtask sn`.
