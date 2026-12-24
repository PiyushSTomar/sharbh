# Sharbh Rust GUI Framework Comparison and Architecture Audit

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active Pointer
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Renderer Pointer](./renderer.md) | [ADR-0001](../adr/0001-ui.md) | [Master Architecture](./architecture.md) | [Design Index](./README.md) | [Workspace Rules](../AGENTS.md)

The Rust GUI framework audit moved into the **Prangri (`pn`)** toolkit submodule under `SharbhDev`:

* **Full GUI audit (29 libraries):** [SharbhDev/prangri `design/gui.md`](https://github.com/SharbhDev/prangri/blob/main/design/gui.md).
* **Renderer architecture design:** [SharbhDev/prangri `design/renderer.md`](https://github.com/SharbhDev/prangri/blob/main/design/renderer.md).
* **Prangri toolkit ADR:** [SharbhDev/prangri `adr/0001-toolkit.md`](https://github.com/SharbhDev/prangri/blob/main/adr/0001-toolkit.md).
* **Track A UI decision:** [ADR-0001](../adr/0001-ui.md).

## Track A Boundary

* Root [Cargo.toml](../Cargo.toml) excludes `prangri`.
* Desktop `srx-ui`, `srx-kit`, `srx-web`, and `srx-drive` stay in this repository.
* Run `git submodule update --init prangri` to inspect local Prangri files inside `./prangri/`.
