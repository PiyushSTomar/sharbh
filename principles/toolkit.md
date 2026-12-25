# P-12: Headless Semantic Seam and Benchmark-Gated Rendering

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** `unsafe`-free headless UI seam (`StranglerSeam`), four-step host escalation ladder, surface-native Web rendering, and Tier-0 SPDX hygiene.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [ADR-0001 UI Framework](../adr/0001-ui.md) | [ADR-0009 Two-Track Architecture](../adr/0009-shulini.md) | [Renderer Design](../design/renderer.md)

---

## 1. Normative Rule

All presentation state, ViewModels, layout semantics, focus stacks, and user intents live inside a renderer-agnostic, `unsafe`-free headless library behind a semantic `StranglerSeam`. Rendering hosts are replaceable commodities—never build a custom GUI engine while a permissive host passes reproducible latency, memory, accessibility, and license gates.

* **Strict headless seam:** Domain crates, daemon IPC, and normative behavioral invariants never reference framework-specific widget types. The headless core stays `wasm32`-clean with `#![forbid(unsafe_code)]`.
* **Four-step escalation ladder:** (1) Ship on a patched permissive `Foundation` desktop host; (2) apply narrow permissive forks (separating external driver faults such as software-rasterizer leaks from host bugs); (3) run a minimal `< 200 LOC` OS IME and `1x`-DPI glyph-legibility spike; (4) start a clean-room renderer only if the spike passes AND an ADR formally amends the crate budget (at most `+3` crates without a new ADR).
* **Surface-proportional native rendering:** Use hardware-accelerated native rendering on desktop with safe software or TUI fallback, native terminal cells over SSH/headless, and native browser DOM plus thin canvas/GPU viewports on Web without shipping heavy desktop GPU shader stacks into WASM. Stream syntax tokens from the daemon so thin Web clients avoid bundling C parser grammars.
* **Tier-0 UI SPDX hygiene:** Pass license, `ldd`, and `dlopen()` audits before benchmarks. Exclude `MPL-2.0` codegen, `LGPL` toolkit bindings, `option-ext`, and bundled `OFL-1.1` fonts.
* **Adaptive pacing and fault cushioning:** Enforce `0 Hz` dormant idle, interactive high-refresh typing, coalesced accessibility updates, and WAL draft flush before software/TUI failover on repeated GPU resets.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-editor`, `srx-icons`, `srx-tui`, `srx-kit`, `srx-ui`, `srx-drive`, `srx-mobile`, and `srx-web`.
* **Current bindings (non-normative):** Patched `gpui` (`Apache-2.0`, checked-in `scene.h` with `size_of`/`offset_of!` ABI checks removing `cbindgen`) + `srx-grid` on desktop; `ratatui` on TUI; semantic DOM + `Canvas2D` + direct `web-sys` WebGPU `GlyphGrid` on `srx-web` (`<= 2.0 MiB` gzip cap per [design/renderer.md](../design/renderer.md)); pure `extern "C"` shims on `srx-mobile`.
* **Excluded Track B adapter:** `srx-sbc` (`prangri/wave2/sbc` in [SharbhDev/prangri](https://github.com/SharbhDev/prangri), `SRX_GUI_BACKEND=gpui|srx-sbc`) reuses `srx-kit` `StranglerSeam` for `512 MiB` SBC and `RP2350` targets outside the `44`-crate Track A freeze under [ADR-0009](../adr/0009-shulini.md) (`G14` stop-loss trigger).
* **Out-of-scope / owned elsewhere:** Font/SPDX policy lives in `P-01`; global RSS targets live in `P-07`; WCAG/`cvd_safe`/`AccessKit` ergonomics live in `P-14`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| SPDX and `unknown-git` allowlist | Live | `deny.toml` via `cargo deny` in `.github/workflows/ci.yml` |
| `srx-editor` buffer, diff, and `TokenStore` tests | Live | `crates/srx-editor/` unit tests |
| Headless `StranglerSeam`, SHM, `VER-SURF-01/02/03/04/07/08/09/16/22/26/28/29/30/31/32/33/34/40/41/50/59/62/66`, swarm feed, interactive Roadmap DAG, and 22-theme swatches | Live | `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-drive/tests/drive.rs`, `cargo xtask gui tier0` |
| `srx-web` origin-isolated loopback workspace, PTY terminal, diff viewer, Roadmap DAG, and TV wallboard (`VER-SURF-50/67`) | Live | `crates/srx-web/tests/ver_surf_67.rs` |
| Desktop `W1`–`W4`, `IME`, `AccessKit`, and `0 Hz` gates | Live | `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-drive/tests/def_005.rs` (`DEF-005` closed) |
| `W5` single-bundle Web size (`<= 2.0 MiB` gzip) and DOM/`Canvas2D` failover check | Live | `crates/srx-web/tests/w5_bundle.rs`, `crates/srx-xtask/tests/web.rs` (`package/web.rs`) |
| `v0.2.0` Plan DAG culling, Manhattan routes, `srx-media://` grants, `json_edit`, CSV, formatters, Markdown, notebooks, Test Explorer, SCM swimlane, and opt-in `ghostty-vt` | Live | `crates/srx-editor/tests/v02_features.rs`, `crates/srx-vcs/tests/swimlane.rs`, `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-pty/src/vt.rs` (`--features ghostty-vt`) |
| Linux `gpui-headless` and `prangri` `OverlayDispatcher` hit-test alignment (`V-INV-17`–`V-INV-21`, proposed [ADR-0028](../adr/0028-testing.md)) | Planned (Phase 1) | `crates/srx-ui/tests/gpui_headless_e2e.rs`, `prangri/crates/pn-shell/tests/hittest_and_overlay.rs`, and `cargo xtask gui wall` |

## 4. Refused Anti-Patterns

* Premature clean-room GUI toolkit rewrite before Phase B1 records a genuine Hard Fail (`2–4` person-years of OS IME and `AccessKit` risk).
* Triggering a full rewrite solely from an upstream Mesa `Lavapipe` driver leak without isolating host bugs.
* Compiling `wgpu`, `naga`, `vello`, or native `tree-sitter` C grammars into `wasm32` `srx-web`.
* Vendoring `OFL-1.1` fonts, using `AppKit`/KVO swizzles, or mounting in-process OS WebViews.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Separate desktop (`gpui`) and Web (DOM + direct WebGPU) adapters over `srx-kit` add view-binding upkeep. Vendored `scene.h` requires ABI verification on upstream `gpui` bumps.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-12` sits in Rank 3. `P-01` enforces Tier-0 SPDX hygiene; `P-07` governs unified-memory contention alongside `P-13` (dormant `0 Hz` UI yields VRAM to active inference); `P-14` governs `AccessKit` and contrast floors.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-12` |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | ACM TOG 2005 | [editor](../research/editor.md) | Loop and Blinn ground resolution-independent GPU curve rendering for crisp glyphs and UI shapes. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | AFIPS 1968 | [editor](../research/editor.md) | Grounds interactive frame-pacing and keystroke latency targets. |
| [`10.1145/361598.361623`](https://doi.org/10.1145/361598.361623) | CACM 1972 | [orchestration](../research/orchestration.md) | Modular information hiding justifies isolating rendering hosts behind `StranglerSeam`. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | ACM TOCHI 2000 | [editor](../research/editor.md) | Myers, Hudson, and Pausch document high maintenance cost, low ceiling, and moving-target churn in custom UI toolkits; Sharbh mandates the four-step escalation ladder before any `srx-gui` rewrite. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [adr/0001-ui.md](../adr/0001-ui.md) · [adr/0009-shulini.md](../adr/0009-shulini.md) · [adr/0026-tdd.md](../adr/0026-tdd.md) · [adr/0028-testing.md](../adr/0028-testing.md) · [design/testing.md](../design/testing.md) · [design/renderer.md](../design/renderer.md) · [design/gui.md](../design/gui.md) · [specs/surfaces.md](../specs/surfaces.md)
