# Sharbh Cross-Surface UI Reliability and Bounded Widgets

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`

---

## Overview

Desktop (`crates/srx-ui`), web (`crates/srx-web`), and terminal (`crates/srx-tui`) surfaces exhibit layout overflow, clipped modals, missing scroll containers, and focus defects. Automated tests check refresh success without geometry verification.

As of `2026-12-26`, `SharbhDev/sharbh` holds `565` pre-audit open issues (`559` security alerts, `6` external defects, `0` prior visual issues). This audit filed `11` class-level visual issues (`#1282` through `#1292`).

This design fixes all `11` defect classes inside Sharbh's Track A workspace without new crates, ADR amendments, or submodule dependencies:

1. Build deterministic `CiTier 1` geometry, cell-grid, and HTML/CSS checks first.
2. Complete missing layout and widget models inside `crates/srx-kit` and `crates/srx-ui/src/gpui/widgets/`.
3. Share pure geometry parity with `prangri` through golden test vectors ([ADR-0021](../adr/0021-morph.md) §7).
4. Split `crates/srx-ui/src/gpui_app.rs` (`13,495` LOC as of `2026-12-26`) to under `1,500` LOC after `CiTier 1` guards run on `main`.

GitHub security-issue triage (`559` open items) is separate operational work and does not block this UI design.

---

## Definitions and Terms

| Term | Meaning in This Document |
| :--- | :--- |
| **ADE** | Agentic Development Environment. |
| **Track A / Track B** | Track A is Sharbh's stable Rust runtime (`srx-*`). Track B is the excluded `Shulni` (`.sn`) and `Prangri` SBC/MCU track ([ADR-0009](../adr/0009-shulini.md)). |
| **SBC** | Single-board computer target (`pn-sbc` in `./prangri/`). |
| **Shulni** | Track B programming language (`.sn`) in submodule `./shulni/`. |
| **`srxd`** | Local Sharbh background daemon that serves RPC requests and terminal sessions. |
| **`srx-webview`** | Optional out-of-process `v0.2.0` webview binary (outside this design scope). |
| **`K-INV-15`** | Isolation rule: `gpui-native` must exclude `test-support`, `postage`, and `futures-concurrency` ([ADR-0026](../adr/0026-tdd.md)). |
| **`CiTier 1` / `CiTier 2`** | `CiTier 1` is fast PR CI (`< 5 min` wall clock, zero `.ppm` diffs). `CiTier 2` is nightly software-GPU baseline CI ([ADR-0026](../adr/0026-tdd.md)). |
| **Zone 0 / Safety Capsule** | Highest-priority, opaque (`alpha == 255`), unblurred approval overlay that blocks `Esc` and click-outside dismissal ([ADR-0021](../adr/0021-morph.md)). |
| **Morph (`F0`–`F4`)** | Adaptive fidelity profile engine (`MorphPolicyEngine`) that scales visual effects across hardware limits ([ADR-0021](../adr/0021-morph.md)). |
| **CVD** | Color Vision Deficiency safe palette mode. |
| **`DropPasteGuard`** | `srx-ui` sanitizer for text paste, file-path drops, image drops, and secret redaction. |
| **`ThreadFirst` / `IdeFull`** | Primary workspace modes for agent timeline view and split code/terminal view. |
| **`opencode_desk.rs`** | Pure-Rust `srx-ui` session state model inspired by public UX concepts (zero copied TypeScript/Electron code). |
| **`UndoToast`** | Temporary banner in `srx-tui` diff review that reverses the last hunk rejection. |

---

## Tracked Defect Classes (`#1282`–`#1292`)

| Issue | Surface | Defect Class |
| :--- | :--- | :--- |
| [`#1282`](https://github.com/SharbhDev/sharbh/issues/1282) | `gui` | Viewport width collapse (`948 > 880 px`), titlebar/status bar overflow, duplicate `Files` labels, wide drag region. |
| [`#1283`](https://github.com/SharbhDev/sharbh/issues/1283) | `gui` | Nested Inspector Diff scroll, missing scroll in drawer tabs and `14` secondary tabs, unvirtualized `ThreadFirst` feed. |
| [`#1284`](https://github.com/SharbhDev/sharbh/issues/1284) | `gui` | Clipped modals at `880x560` (`Safety Capsule`, Command Palette, Settings nav, Morph popover click-outside). |
| [`#1285`](https://github.com/SharbhDev/sharbh/issues/1285) | `gui` | Silent `128`-row explorer truncation, missing ellipsis, code tab/toolbar/gutter and terminal bar overflow. |
| [`#1286`](https://github.com/SharbhDev/sharbh/issues/1286) | `gui` | Click-propagation focus loss in code rows, focus-border layout shift, missing horizontal scroll, caret, and CUA keys. |
| [`#1287`](https://github.com/SharbhDev/sharbh/issues/1287) | `gui` | `(0, 0)` root IME anchor, single-line `EntityInputHandler` on multiline editor, literal-pipe placeholder inputs. |
| [`#1288`](https://github.com/SharbhDev/sharbh/issues/1288) | `gui` | Unclipped terminal paint, CJK/emoji column drift, stuck drag selection, leaked button clicks, hidden IME preedit. |
| [`#1289`](https://github.com/SharbhDev/sharbh/issues/1289) | `gui` | Missing `debug_bounds` assertions in headless E2E suite; `render_eval_tab` skips community themes. |
| [`#1290`](https://github.com/SharbhDev/sharbh/issues/1290) | `web` | CSS theme override conflicts, undefined `.code-src` class, fixed grid/touch overflow, unclipped DAG SVG text. |
| [`#1291`](https://github.com/SharbhDev/sharbh/issues/1291) | `web` | Inactive Zone 0 approval beacon on `6` of `8` views, hidden keyboard focus, unescaped markup, WASM `GlyphGrid` defects. |
| [`#1292`](https://github.com/SharbhDev/sharbh/issues/1292) | `tui` | `80x24` modal/typeahead clipping, ignored startup `--theme`, frozen diff scroll, tab/CJK drift, `srx-kit` threshold drift. |

---

## The Problem

Three architectural gaps cause these regressions:

1. **Duplicate constants and incomplete headless widgets.** `crates/srx-kit` already provides `BreakpointClass`, `LayoutTree`, `DockState`, `PaneGroup`, `OverlayDispatcher`, `SafetyCapsuleLock`, `CommandPalette`, `VirtualDiffProjection`, `NormalizedTileGrid`, and `MorphPolicyEngine`. `crates/srx-editor` provides `HeightIndex` and `RopeBuffer`. However, `srx-ui` duplicates rail/inspector constants in `state.rs` and `gpui/tokens.rs`, omits dock budget clamping, and embeds unbounded widgets inside `gpui_app.rs` (`13,495` LOC, `9` inline tab renderers) and `antigravity.rs` (`5` inline tab renderers plus `aux_pane`).
2. **Cross-surface drift.** `srx-web` diverges on CSS breakpoints, specificity, and WASM display widths. `srx-tui` diverges on mini-layout thresholds, tab expansion, and Unicode width math. `srx-kit` leaves `DockState::new`, `PaneGroup::open_tab`, `LayoutTree::morph` focus state, and `MorphPolicyEngine` edge cases open.
3. **Incomplete verification gates.** `crates/srx-ui/tests/gpui_headless_e2e.rs` checks `vcx.refresh().is_ok()` and `has_registered_bounds() == true`. It omits containment, overlap, center-width, click-isolation, and non-zero IME anchor assertions.

---

## Goals

* Fix all `11` visual defect classes (`#1282`–`#1292`) inside Sharbh's sole `Apache-2.0` pure-Rust workspace ([AGENTS.md](../AGENTS.md) §1).
* Enforce deterministic `CiTier 1` geometry, cell-grid, and HTML/CSS assertions with zero `.ppm` diffs; target `< 2 s` test runtime per suite ([ADR-0026](../adr/0026-tdd.md), [ADR-0028](../adr/0028-testing.md)).
* Keep zero Cargo dependencies on `./prangri/` and `./shulni/`, preserving [ADR-0001](../adr/0001-ui.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0020](../adr/0020-commercial.md) §5, and [ADR-0021](../adr/0021-morph.md) §7.
* Reuse `crates/srx-kit` and `crates/srx-editor` as the single Track A headless layer, and add reusable GPUI presenters in `crates/srx-ui/src/gpui/widgets/`.
* Reduce `crates/srx-ui/src/gpui_app.rs` from `13,495` LOC (as of `2026-12-26`) to under `1,500` LOC.
* Export golden test vectors for shared geometry helpers so `prangri` verifies Shulni parity independently ([ADR-0021](../adr/0021-morph.md) §7).

---

## Non-Goals

* This design does not close or classify the `559` open security micro-issues; handle that work in a separate `srx-flow issue audit` task.
* This design does not copy `GPL-3.0` Zed editor, workspace, or UI crates into Sharbh.
* This design does not port TypeScript or Electron code from `orca` or `opencode`.
* This design does not add `.ppm` golden screenshot diffs to `CiTier 1`.
* This design does not audit `srx-webview`, Apple SwiftUI, or Android Compose surfaces.
* This design does not add Cargo edges from Track A crates into `./prangri/` or `./shulni/`.
* This design does not create a separate `pn-gpui` or `srx-gpui` crate for one consumer.

---

## Open Questions

* **Question 1 (Phase 2 entry):** Which exact golden-vector file format matches `prangri` parity checks (`morph_golden_vectors.yaml` in `crates/srx-kit/tests/fixtures/`)?
* **Question 2 (Phase 1 Linux CI):** Does `gpui-headless` pass on `ubuntu-latest` without display libraries ([ADR-0028](../adr/0028-testing.md) Phase 0A), or stay gated on `macos-latest` until `srx-ui-harness` lands?

---

## Critical User Journeys (CUJs)

### CUJ 1: Resize Desktop Window to Minimum Viewport

* **Given:** `srx-ui` opens with persisted maximum rail (`420 px`) and inspector (`520 px`) widths, `6+` open tabs, and `4` terminal sessions.
* **When:** The user resizes the window to `880x560`.
* **Then:** Effective dock widths clamp so the center stage keeps `>= 320 px` width. Chrome bars stay inside viewport bounds with zero sibling overlap and distinct button labels. (`#1282`, `#1285`)

### CUJ 2: Edit Code, Compose with IME, and Use Safety Capsule

* **Given:** The user edits line `200` of a `10,000+`-line file while `5` approvals wait in Queue.
* **When:** The user clicks a breakpoint icon, enters CJK IME text, uses CUA arrow keys, and presses `Alt+A` at `880x560`.
* **Then:** Breakpoint clicks isolate focus and cursor position. Focus rings shift layout by `<= 1 px` (snapped `0 px` at integer DPI). Line numbers clear code text. IME popups anchor to the active caret. Safety Capsule scrolls internally so decision controls stay visible and `Esc` cannot dismiss it. (`#1284`, `#1286`, `#1287`)

### CUJ 3: Inspect Diffs and Terminal Output Across Surfaces

* **Given:** Output includes CJK/emoji characters, `\t` characters, wrapped diff hunks, and a pending approval.
* **When:** The user opens diffs on `srx-ui` (`328 px` inspector), `srx-web` (default `threads` view, explicit theme), and `srx-tui` (`80x24` and `100x30`).
* **Then:** Desktop `Diff` uses one scroll owner with uniform row height, and terminal cells match display widths. Web keeps explicit themes, indents diff rows, activates `#srx-approvals` from all views, and shows focus rings. TUI shows `ApprovalModal` actions at `80x24`, applies startup `--theme`, expands `\t`, and scrolls up after `G`. (`#1283`, `#1288`, `#1290`, `#1291`, `#1292`)

### CUJ 4: Catch Regressions in `CiTier 1`

* **Given:** A pull request introduces overflow, overlap, focus shift, or `(0, 0)` IME bounds.
* **When:** `CiTier 1` executes headless tests on the pull request.
* **Then:** `LayoutAudit`, `TestBackend`, or HTML/CSS assertions fail with the exact selector and bounds. Zero `.ppm` baselines are necessary. (`#1289`)

---

## Technical Plan (Architecture)

### Component Boundaries

```mermaid
flowchart LR
    K["crates/srx-kit (wasm32-clean headless models)"] --> UI["crates/srx-ui (gpui/widgets + gpui/tabs)"]
    E["crates/srx-editor (ropey + HeightIndex)"] --> K
    E --> UI
    K --> WEB["crates/srx-web (HTML/CSS + WASM)"]
    K --> TUI["crates/srx-tui (ratatui)"]
    K -. "golden YAML vectors (ADR-0021)" .-> PN["prangri (Shulni Track B, zero Cargo edge)"]
```

### Rollout Sequence

```mermaid
flowchart LR
    P1["Phase 1: CiTier 1 Harness (green on main)"] --> P2A["Phase 2A: srx-kit, srx-web, srx-tui + Atomic Red-First Fixes"]
    P1 --> P2B["Phase 2B: srx-ui::gpui::widgets + Atomic Red-First Fixes"]
    P2A --> P3["Phase 3: Split gpui_app.rs into gpui/ modules"]
    P2B --> P3
```

### Phase 1: `CiTier 1` Deterministic Harness

Keep `main` green in Phase 1. Add reusable harness helpers and checks for invariants that pass today. Pair each failing regression test for `#1282`–`#1292` with its fix inside Phase 2 atomic PRs so `BASE_SHA + ΔT` fails while `HEAD` passes ([ADR-0026](../adr/0026-tdd.md), [ADR-0028](../adr/0028-testing.md)).

* **Desktop role-prefix `LayoutAudit`:** Walk all registered `VisualTestContext::debug_bounds(...)` entries using typed ID prefixes (`clip:*`, `bar:*`, `bar-item:*`, `modal:*`, `focus-stable:*`, `input:*`, `zone0:*`). Enforce containment (`epsilon = 1.0 px`), disjoint sibling bounds inside `bar:*`, minimum center width (`>= 320 px` at `>= 880 px`), focus stability (`<= 0.5 px` at `1.0x`/`2.0x`, `<= 1.0 px` at `1.25x`), and non-zero IME bounds inside active `input:*`. Test boundary viewports (`320x240`, `880x560`, `1360x860`) plus density/mode spot checks to stay under the `2 s` target.
* **TUI `TestBackend` harness:** Provide mode-aware grid helpers for `40x12`, `80x24` (`Mini`), `98x36` (forced `Mini`), and `100x28`/`100x30`/`100x32` (`Full`), checking Unicode display width, tab expansion, ANSI fallback color projection, and minimum pane height (`inner_height >= 4` in `Full` mode).
* **Web structural harness:** Validate emitted CSS class coverage against `build_app_css()`, attribute escaping, URL query percent-encoding, SVG `<clipPath>` elements, `:focus-visible` rules, and `wasm_client.rs` invariants.

### Phase 2: Single-Source `srx-kit` Solvers and Surface Fixes

Fix `srx-kit`, `srx-web`, and `srx-tui` independently in parallel with `srx-ui` presenter work.

* **Canonical `srx-kit` layer (`#![forbid(unsafe_code)]`, `wasm32`-clean, no `std::time` wall clock):**
  * Consolidate rail/inspector width constants in `crates/srx-kit/src/shell.rs` (`rail: 180..=420`, default `248`; `inspector: 240..=520`, default `328`) and remove duplicates in `srx-ui/src/state.rs` and `srx-ui/src/gpui/tokens.rs`.
  * Add `clamp_dock_widths(viewport_w: u32, rail_open: bool, rail_px: u32, inspector_open: bool, inspector_px: u32, sash_px: u32, min_center_px: u32) -> ClampedDocks` with deterministic auto-collapse below `740 px` (collapse inspector first when `< 880 px`, collapse rail when `< 640 px`, preserve persisted preferred widths).
  * Fix `DockState::new`, `PaneGroup::open_tab` (reject new unpinned opens or evict oldest preview when all `MAX_TABS_PER_PANE` tabs are pinned/dirty), and `LayoutTree::morph` (reassign `focused_pane` to the first visible pane).
  * Add `srx_kit::text::display_cell_width` and UTF-16/byte offset helpers with exported golden YAML vectors for `prangri` parity.
  * Align `srx-kit` mini-layout thresholds with `srx-tui` (`cols < 100 || rows < 28`), and fix `MorphPolicyEngine` first-frame EWMA seeding and critical-cap immediacy.
* **GPUI presenters in `crates/srx-ui/src/gpui/widgets/` (zero new crates):**
  * Build focused widgets directly over `srx-kit`, `ThemeId`, `ADR-0021` Morph tokens, `DropPasteGuard`, and `SafetyCapsuleLock`: `TextInputWidget` (element-local `window.handle_input(bounds, ...)`, caret/selection/scroll, clipboard, multiline dispatch), `TabBarWidget`, `OverflowBarWidget` (priority hide/icon-only collapse), `PanelGroupWidget` (constant border width), `VirtualTreeWidget` (`uniform_list`, capped `MAX_TREE_NODES`, lazy expand, symlink-cycle guard, clamped indent `depth.min(8)`), and `ModalPopoverWidget` (viewport clamp, single scroll owner, click-outside scrim).
  * Enforce fail-closed security contracts: require a mandatory `DropPasteGuard` reference covering `sanitize_text`, `validate_path`, `sanitize_image`, and IME commit text (zero default no-op). Render Safety Capsule in a dedicated non-dismissible `Zone0OverlaySlot` (`alpha == 255`, unblurred, sealed contrast, never controlled by a modal boolean flag).
  * Treat `srx-ui/src/gpui/` presenters as disposable Track A GPUI views over durable `srx-kit` models (no false claim of zero-churn swap to `pn-render`).
* **Surface fixes (`#1282`–`#1292`):** Address every defect class listed in the table above; keep per-line bug checklists inside the GitHub issues rather than duplicating them in architecture prose.

### Phase 3: Monolith Decomposition

Coordinate Phase 3 with [view.md](./view.md), which retires all `16` `DesktopTab` variants, `self.ag`, and `self.zed_agent` onto the `6` `PartRegion` hosts and `8` `ToolId` values in `DesktopShell`. Do not extract permanent `gpui/tabs/` modules for tabs that [view.md](./view.md) retires. For any remaining secondary view during transition, wrap it in `SrxSubviewShell` (`crates/srx-ui/src/gpui/subview.rs`). Split `crates/srx-ui/src/gpui_app.rs` (`13,495` LOC as of `2026-12-26`; `14,421` LOC on `origin/main` as of `view.md`) into:

* `gpui/state/mod.rs` — layout, resize, overlay, focus, preferences (single `WorkbenchLayoutV2` in `srx-kit::shell`).
* `gpui/daemon_bridge.rs` — `3`-lane `DaemonWorker`, wakeup flags, MCP DTO scrubbing.
* `gpui/keybindings.rs` — modal precedence and CUA editing dispatch.
* `gpui/window.rs` — native window bootstrap and platform probes.

`crates/srx-ui/src/gpui_app.rs` remains a `< 1,500`-LOC root coordinator.

---

## Alternatives Considered

### Alternative A: Migrate Reusable UI Components to `./prangri/` (`pn-gpui`)

* **Pros:** One repository holds widget models for both Track A and Track B.
* **Cons:** `prangri/adr/0003-shulni-exclusive.md` marks `pn-core`, `pn-layout`, and `pn-widgets` as temporary Rust bootstrap oracles slated for deletion. `7` of `8` `pn-widgets` modules hard-import `pn-sbc` types in public APIs. `prangri/deny.toml` sets `all-features = true` without `Unicode-3.0`/`Zlib` exceptions and lacks `sharbh`'s `[patch.crates-io]` (`MPL-2.0` `cbindgen`). Primary `ci.yml` jobs skip `./prangri` checkouts. `ADR-0020` §5 and `ADR-0021` §7 forbid Track A Cargo edges into `./prangri/`. `srx-kit` and `srx-editor` already own most headless models.
* **Reason for Rejection:** Technical complexity and governance conflict across `7+` ADRs outweigh benefits when `srx-kit` + golden-vector parity already eliminates duplicate logic with zero Cargo coupling.

### Alternative B: Unconditional `gpui-component` Adoption

* **Pros:** Provides pre-built inputs, tabs, resizable panels, and virtual trees on `gpui = "=0.3.0"`.
* **Cons:** Adds a large transitive dependency graph (`rust-i18n`, `lsp-types`, `pulldown-cmark`, `tree-sitter`), risks `deny.toml` and `K-INV-15` conflicts, and imposes a global `Root`/`Theme` singleton incompatible with `22` `ThemeId` palettes, Morph tokens, Zone 0 Safety Capsule, and `DropPasteGuard`.
* **Reason for Rejection:** Direct integration breaks theming and security invariants; focused presenters inside `srx-ui/src/gpui/widgets/` avoid external widget lock-in.

### Alternative C: Separate `crates/srx-gpui` Crate in `sharbh`

* **Pros:** Physically isolates GPUI widget code from `srx-ui`.
* **Cons:** `srx-ui` is the sole GPUI consumer in `sharbh`. Extra crate boundaries add trait inversion boilerplate (`PnThemePalette`, `DropPastePolicy`, `Zone0OverlaySlot`) and workspace compile overhead.
* **Reason for Rejection:** Premature abstraction (YAGNI); extract a crate only if a second GPUI consumer appears.

### Alternative D: Retire `gpui` Now for `prangri` Native Renderer

* **Pros:** Single pure-Rust renderer across desktop, web, and SBC.
* **Cons:** Blocks Track A desktop releases until `pn-render`/`pn-platform` achieves macOS, Linux, and Windows IME, text shaping, GPU fallback, and `AccessKit` parity ([ADR-0009](../adr/0009-shulini.md)).
* **Reason for Rejection:** Keep `gpui = "=0.3.0"` on Track A until `pn-render` passes full parity gates.

### Alternative E: PR-Blocking `.ppm` Golden Screenshots in `CiTier 1`

* **Pros:** Detects pixel, color, and glyph anti-aliasing changes automatically.
* **Cons:** Violates [ADR-0026](../adr/0026-tdd.md) (`< 5 min` PR budget, zero `.ppm` files in PR CI). Cross-OS font rasterization (CoreText, DirectWrite, CosmicText) produces nondeterministic failures.
* **Reason for Rejection:** Use deterministic geometry, cell-grid, and HTML/CSS checks in `CiTier 1`; keep raster baselines in `CiTier 2` nightly.

### Alternative F: Copy Local `zed/`, `orca/`, `opencode/`, or Unlicensed Clones

* **Pros:** Provides mature desktop editor implementations.
* **Cons:** Zed editor/workspace/UI crates use `GPL-3.0`. `orca` and `opencode` are TypeScript/Electron apps. `mycelium/`, `trinity/`, and `yantra/` lack top-level license files.
* **Reason for Rejection:** Violates [AGENTS.md](../AGENTS.md) §1 clean-room `Apache-2.0` and pure-Rust policy.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **`gpui_app.rs` split breaks hidden tab state** | High | Require `LayoutAudit` coverage across all `14` secondary tabs (`SrxSubviewShell`) before Phase 3 begins; split in small atomic commits. |
| **Linux `gpui-headless` requires display libraries** | Medium | Verify on `ubuntu-latest` per [ADR-0028](../adr/0028-testing.md) Phase 0A; keep `macos-latest` active or extract `srx-ui-harness` if blocked. |
| **Fractional DPI causes flaky `0.0 px` focus checks** | Low | Snap/allow `<= 0.5 px` at integer DPI and `<= 1.0 px` at `1.25x`/`1.5x` inside `LayoutAudit`. |
| **Large monorepo explorer exhausts RAM/CPU** | Medium | Enforce `MAX_TREE_NODES`, lazy directory expansion, and symlink-cycle rejection in `VirtualTreeWidget`. |
| **`srx-web` WASM bundle exceeds `2.0 MiB` gzip** | Medium | Run `wasm32-unknown-unknown` build and size check in CI; avoid heavy Unicode crates beyond minimal width tables. |
| **Fail-open paste or Zone 0 dismissal** | High | Require mandatory `DropPasteGuard` parameter (zero no-op default) and dedicated non-dismissible `Zone0OverlaySlot`. |
| **Cross-surface layout math drifts from `prangri`** | Low | Export deterministic YAML golden vectors from `srx-kit` for `prangri` parity checks ([ADR-0021](../adr/0021-morph.md) §7). |

---

## Non-Functional Requirements

* **Security:** `srx-kit` and `srx-ui` enforce `#![forbid(unsafe_code)]`, `K-INV-15` (`cargo xtask gui wall`), mandatory `DropPasteGuard` sanitization, and non-dismissible Zone 0 Safety Capsule rendering.
* **License:** Zero new external crates, zero copyleft/source-available code, and zero changes to `deny.toml` allowlists.
* **Performance:** `CiTier 1` geometry, `TestBackend`, and HTML/CSS suites target `< 2 s` each (total PR wall clock `< 5 min` per [ADR-0026](../adr/0026-tdd.md)). `srx-web` WASM bundle stays `<= 2.0 MiB` gzip ([ADR-0001](../adr/0001-ui.md)).
* **Hygiene:** `srx-kit` remains `wasm32`-clean, compiles with `--no-default-features`, and obeys `check_kit_clock_hygiene` (zero wall-clock calls).
* **Rollback:** Every fix lands as an atomic commit paired with its Red-First test inside `sharbh` only; reverting any UI commit never breaks `./prangri/` or `Cargo.lock`.

---

## Additional Resources

* **Visual defect issues:** `#1282`–`#1292` on `SharbhDev/sharbh`.
* **Related open issues:** `#410` (EWMA math), `#618` (dock clamping), `#984` (`LayoutTree` focus after morph), `#1056` (non-finite terminal bounds), `#1058` (explorer path depth), `#1072` (IME preedit bounds).
* **External functional/perf issues (separate scope):** `#18`, `#20`, `#46`, `#48`, `#1220`, `#1237`.
* **Architecture decisions:** [ADR-0001](../adr/0001-ui.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0020](../adr/0020-commercial.md), [ADR-0021](../adr/0021-morph.md), [ADR-0024](../adr/0024-fix.md), [ADR-0026](../adr/0026-tdd.md), [ADR-0028](../adr/0028-testing.md).

---

## Future Improvements

* **Nightly raster tier (`CiTier 2`):** Add offscreen software-GPU perceptual diffs stored outside Git after `CiTier 1` `LayoutAudit` stabilizes ([ADR-0026](../adr/0026-tdd.md) §6).
* **Independent backlog audit:** Add cursor-paginated `srx-flow issue audit` in `crates/srx-flow/src/issue.rs` (invoked out-of-process via `dispatch::run_tool`, tested with `--manifest-path crates/srx-flow/Cargo.toml`) to verify the `559` security micro-issues using class-proof batch receipts (`srx.issue.audit/v1`) and `redact_secrets`/`is_bidi_override` sanitization.
* **Native secondary surface audits:** Audit `srx-webview`, Apple SwiftUI (`app/apple/`), and Android Compose (`app/android/`).
* **Future `prangri` native renderer:** Swap `srx-ui/src/gpui/` for `pn-render` once `prangri` completes macOS, Linux, and Windows parity.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

#### 1. Phase 1 — `CiTier 1` Harness Helpers (Keep `main` Green)

* **`crates/srx-ui/src/gpui/palette.rs`** (`Modify`): Add `.debug_selector(...)` on `pal-item-{idx}` and `set-sec-{label}` so `debug_bounds` locates them accurately.
* **`crates/srx-ui/tests/gpui_headless_e2e.rs`** (`Modify`): Add reusable role-prefix `LayoutAudit` walker (`clip:*`, `bar:*`, `bar-item:*`, `modal:*`, `focus-stable:*`, `input:*`, `zone0:*`) and helpers for currently passing invariants. Keep UTF-16 offset helper imports stable.
* **`crates/srx-tui/tests/tui.rs`** (`Modify`): Add mode-aware `TestBackend` grid helpers for `40x12`, `80x24`, `98x36`, `100x28`, `100x30`, and `100x32`.
* **`crates/srx-web/tests/hardening.rs`** (`Modify`): Add structural HTML/CSS/SVG validator helpers (`build_app_css()` class lookup, escaping, percent-encoding, `<clipPath>` checks).

#### 2. Phase 2A — Single-Source `srx-kit` Models & Golden Vectors

* **`crates/srx-kit/src/shell.rs`** (`Modify`): Standardize canonical rail (`180..=420`, default `248`) and inspector (`240..=520`, default `328`) width constants.
* **`crates/srx-kit/src/workspace_layout.rs`** (`Modify`):
  * Add `pub struct ClampedDocks { pub rail_px: u32, pub inspector_px: u32, pub rail_collapsed: bool, pub inspector_collapsed: bool }` and `pub fn clamp_dock_widths(viewport_w: u32, rail_open: bool, rail_px: u32, inspector_open: bool, inspector_px: u32, sash_px: u32, min_center_px: u32) -> ClampedDocks`. Collapse inspector below `880 px` and rail below `640 px`.
  * Clamp `DockState::new(open, active_panel, size_px)` to safe bounds (`180..=520`) or add `DockState::new_for_side(side, open, active_panel, size_px)`.
  * Enforce `tabs.len() <= MAX_TABS_PER_PANE` in `PaneGroup::open_tab` when all tabs are pinned or dirty (return error or reject open without overflow).
* **`crates/srx-kit/src/breakpoints.rs`** (`Modify`): Keep `BreakpointClass::min_touch_target_pt()` and `min_touch_target_android_dp()`. Update `LayoutTree::morph` to reassign `focused_pane` to the first visible pane when hiding the active pane.
* **`crates/srx-kit/src/text.rs`** (`Create`) and **`crates/srx-kit/src/lib.rs`** (`Modify`): Add pure-Rust `display_cell_width(&str) -> usize`, `utf16_len`, `utf16_to_byte_offset`, `byte_to_utf16_offset`, and `pack_overflow_bar` (priority-tier helper). Export all public items from `lib.rs`.
* **`crates/srx-kit/src/widgets.rs`** (`Create`): Add renderer-agnostic `TextInputModel` (caret, selection, horizontal scroll, multiline flag), `VirtualTreeModel` (`MAX_TREE_NODES`, lazy expansion, clamped `depth.min(8)`), and `ModalLayoutModel` (`max_w`/`max_h` clamp, single scroll owner, click-outside flag).
* **`crates/srx-kit/src/density.rs`** (`Modify`): Align mini-layout thresholds with `srx-tui` (`cols < 100 || rows < 28`) and guarantee `inner_height >= 4` for `Full` panes.
* **`crates/srx-kit/src/morph.rs`** (`Modify`): Seed `ewma_p95_us = p95` on the first sample in `record_frame_time_us`, and preserve `immediate |= is_imm` inside `apply_cap` when `clamped <= ceiling`.
* **`crates/srx-kit/tests/fixtures/layout_golden_vectors.yaml`** (`Create`): Deterministic test vectors for `clamp_dock_widths`, `display_cell_width`, and `pack_overflow_bar` (for `prangri` parity).

#### 3. Phase 2B — `srx-web`, `srx-tui`, and `srx-ui::gpui::widgets` Fixes (`#1282`–`#1292`)

Pair each failing Red-First test directly with its fix in the same atomic commit.

* **`crates/srx-web/src/ui.rs`** (`Modify`, `#1290`, `#1291`): Align media queries to `BreakpointClass`; fix explicit `#mode-night`/`#mode-day`, CVD scoping, `.site-header` `color-mix` (with opaque fallback), `.code-table`/`.code-txt`, `.mode-switch` `min-height`, `.audit-row` column 2, sticky header offsets, stray `\` token, Explorer `<details open>`, Plan DAG `<clipPath>` with `srx_kit::text::display_cell_width`, `#srx-approvals:target`, `:focus-visible` outlines, `popovertargetaction="hide"`, attribute escaping (`notice.0`, `select_opt`), and query percent-encoding.
* **`crates/srx-web/src/wasm_client.rs`** (`Modify`, `#1291`): Use `srx_kit::text::display_cell_width` in `GlyphGrid::write_str_at`, render styled `' '` cells, resize `self.grid` and `tv_focus.nodes`, separate `now_ms` from `reinit_elapsed_ms` in `on_gpu_device_lost`, and clamp cursors in `WebEditorIsland::replace_regex_all`. Add unit tests in `crates/srx-web/tests/hardening.rs`.
* **`crates/srx-tui/src/{render,app,runtime,editor}.rs`** (`Modify`, `#1292`): Clamp `ApprovalModal` and `Settings` heights at `80x24`; hide `render_typeahead_popup` when a modal opens and anchor above `composer_rect.y`; reclaim `24` sparkline columns when `app.sparkline` is `None`; update `self.theme_ref` in `with_theme`; project swatches through `OutputCapability` (`Ansi16`/`Ansi256`); clamp `diff_scroll_offset` on `k`/`PageUp` after `G`/`End`; pin `UndoToast` row; tail-scroll `render_chat`; cursor-scroll `render_editor`; clamp `goto_compound` and `replace_regex_all`; wrap or scroll composer; expand `\t`; use `srx_kit::text::display_cell_width`; pass `mini_mode = true` from `render_mini_layout`.
* **`crates/srx-ui/src/gpui/widgets/mod.rs`**, **`input.rs`**, **`bars.rs`**, **`panels.rs`**, **`tree.rs`**, **`modal.rs`**, **`zone0.rs`** (`Create`): Build GPUI presenters directly over `srx-kit` models, `ThemeId`, Morph tokens, mandatory `DropPasteGuard` (text, path, image, IME commit), and dedicated non-dismissible `Zone0OverlaySlot`. Emit role-prefix `debug_selector` tags on every widget.
* **`crates/srx-ui/src/gpui/mod.rs`** (`Modify`): Export `widgets` (and Phase 3 submodules `subview`, `state`, `daemon_bridge`, `tabs`, `keybindings`, `window`).
* **`crates/srx-ui/src/gpui/subview.rs`** (`Create`): Define `SrxSubviewShell` (`pub fn render_subview_shell(...) -> impl IntoElement`) providing one scrollable container and header for all `14` secondary tabs and `aux_pane`.
* **`crates/srx-ui/src/gpui/{chrome,rail,code,pty,inspector,thread,palette,capsule,kiosk,input,tokens}.rs`** (`Modify`, `#1282`–`#1289`):
  * Replace duplicate constants in `tokens.rs` with `srx_kit::shell` constants.
  * Preserve `utf16_len`/`utf16_to_byte_offset`/`byte_to_utf16_offset` re-exports from `gpui/input.rs`.
  * Fix `capsule.rs` focus border width in both `live.approvals` and `live.gates` loops, and in `kiosk.rs` `tv-tile-*`.
  * Wire `chrome.rs` (`WindowControlArea::Drag` on spacers only, rename `btn-rail-toggle` to `Sidebar`), `rail.rs`, `code.rs` (dynamic gutter, horizontal scroll, caret/selection, `cx.stop_propagation()` on `code-bp-*`/`code-fold-*`/`code-ln-*`), `pty.rs` (`ContentMask`, cell spans, scrollable drawer tabs/body, `pty-jump-bottom`/`pty-empty-spawn` isolation, triple-click `cols.saturating_sub(1)`, IME preedit), `inspector.rs` (single scroll owner on `Diff`, compact tabs, truncated `HunkHeader`), `thread.rs` (virtualized feed, wrapping bars, `TextInputWidget`), and `palette.rs` (clamped cards, scroll to `palette_selected`, morph scrim).
* **`crates/srx-ui/src/{state,opencode_desk}.rs`** (`Modify`): Remove duplicate width constants from `state.rs`. Delegate `update_viewport_width` in `opencode_desk.rs` to `BreakpointClass::from_width_px`, and update `opencode_desk_breakpoints_pins_filter_and_qr` for `640 -> NarrowDesktop`.
* **`crates/srx-ui/src/gpui_app.rs`** (`Modify`): Clear `term_dragging` in root `on_mouse_up`, pass measured `line_h` to `scroll_active_terminal_px`, and switch `render_eval_tab` to `active_palette().chrome()`.

#### 4. Phase 3 — Split `crates/srx-ui/src/gpui_app.rs` (`13,495` to `< 1,500` LOC)

* **`crates/srx-ui/src/gpui/state/mod.rs`** (`Create`): Layout, split/resize, overlay, focus, and persisted preferences (reusing single `WorkbenchLayoutV2` in `srx-kit::shell`).
* **`crates/srx-ui/src/gpui/daemon_bridge.rs`** (`Create`): `3`-lane `DaemonWorker`, wakeup flags, and MCP DTO scrubbing.
* **`crates/srx-ui/src/gpui/keybindings.rs`** (`Create`): Modal precedence and CUA editing key dispatch.
* **`crates/srx-ui/src/gpui/window.rs`** (`Create`): Native window bootstrap and platform probes.
* **Secondary tab retirement ([view.md](./view.md)):** Retire the `16` `DesktopTab` variants (`9` in `gpui_app.rs`, `5` in `antigravity.rs`, plus `Editor`/`Sessions`) onto the `6` `PartRegion` hosts and `8` `ToolId` values instead of creating permanent `gpui/tabs/` modules. Use `SrxSubviewShell` (`crates/srx-ui/src/gpui/subview.rs`) for transitional views only.
* **`crates/srx-ui/src/gpui_app.rs`** (`Modify`): Thin root coordinator (`< 1,500` LOC).

### Verification Plan

Run checks inside dedicated worktrees (do not pass `--no-verify` or `--no-gpg-sign`):

* **Hygiene & feature walls:** `cargo deny check && cargo xtask gui wall && cargo check --no-default-features -p srx-kit`
* **WASM target & budget:** `cargo check -p srx-web --target wasm32-unknown-unknown` (verify `<= 2.0 MiB` gzip bundle)
* **Unit & integration tests:** `cargo test -p srx-kit -p srx-web -p srx-tui -p srx-ui`
* **Headless GPUI E2E (`CiTier 1`):** `cargo test -p srx-ui --features gpui-headless` (target `< 2 s` for `gpui_headless_e2e`, zero `.ppm` files)
* **Native build check:** `cargo check -p srx-ui --features gpui-native`
* **Formatting & Clippy:** `cargo fmt --check && cargo clippy -p srx-kit -p srx-ui -p srx-web -p srx-tui --all-targets -- -D warnings`
* **Documentation & agent rules:** `cargo xtask docs sync && cargo xtask docs check && cargo xtask flow agents check`
* **Staging gate ([ADR-0028](../adr/0028-testing.md)):** `cargo xtask tdd verify-range --base origin/main`

---

## Research Evidence Base

| Paper | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | Documents complexity and maintenance risks in custom UI toolkits; grounds bounded Track A widgets over `srx-kit`. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Supports resolution-independent vector and glyph rendering on GPU desktop views. |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Grounds reuse of `srx-editor` rope buffers for `10,000+`-line code editing. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Grounds mandatory `DropPasteGuard` and BiDi/invisible-character sanitization in inputs. |
