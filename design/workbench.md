# Sharbh Native GPUI Desktop Workbench Redesign

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Draft RFC (Team Feedback)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Brand Design](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Icons Spec](./icons.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0005](../adr/0005-vt.md) | [Zed Dossier](../dossiers/zed/README.md) | [Zed Delta Dossier](../dossiers/zed-delta/README.md) | [Google Antigravity Dossier](../dossiers/google-antigravity/README.md) | [Design Index](./README.md)

## Overview

This RFC replaces the flat 7,800-line `crates/srx-ui/src/gpui_app.rs` prototype with a modular native GPUI desktop workbench. It combines an ORCA worktree and terminal command center with a Zed-style code workbench. The target user runs local repositories, multiple Git worktrees, live shell sessions, and agent runs on macOS, Linux, or Windows.

The redesigned desktop provides four visual zones:

1. A unified macOS titlebar with native traffic-light clearance on macOS and native window chrome on Linux and Windows. It holds the workspace indicator, `Cmd+K` command pill, and minimal layout toggles.
2. A collapsible left worktree and file rail. Each worktree binds its own root directory, open files, and shell sessions.
3. A center tiled workbench with a 1-or-2-pane horizontal or vertical split. It hosts GPU-painted monospace terminal panes alongside syntax-highlighted code panes.
4. A collapsible right inspector for agent runs, diff review, plan DAG, and pending approvals. Secondary tools (`Proposals`, `Report`, `Pairing`, worker diagnostics, theme, font, and CVD toggles) move into `Settings` and the `Cmd+K` command palette.

```mermaid
flowchart LR
  Title["Unified Titlebar (Cmd+K, Worktree)"] --> Rail["Left Rail (Worktrees, Files)"]
  Rail --> Stage["Center Stage (1 or 2 H/V Split)"]
  Stage --> Term["PTY Pane (alacritty_terminal + GPUI Element)"]
  Stage --> Code["Code Pane (StyledText + 20 SyntaxTokens)"]
  Stage --> Inspector["Right Inspector (Agent, Diff, Plan, Approvals)"]
```

## Analysis

Seven parallel Goldfish reviews (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-comprehension`, `egm-implementation-readiness`, `egm-structural`, and `egm-inventive-catalyst`) audited the repository. They flagged six structural blockers:

### 1. GPUI Flex-`div()` Explosion, Root Repaints, and Proportional Font Bug

* `render_terminal_canvas` emits one nested flex `div()` per row and per `TerminalSpan`. Across tiled terminals, this creates 1,500 to 3,500 layout nodes and notifies one root `SharbhDesktopView` entity every 50 ms. That breaks frame-time budgets and `INV-SURF-14` (`VER-SURF-05` keystroke-scoped damage).
* Under default `DesktopFontProfile::SystemNative`, `gpui_app.rs` skips `.font_family(...)`, so code and terminal render in a proportional UI font. `ResolvedFontProfile::default().mono_family` uses `"ui-monospace"`, which is a CSS generic keyword and not a CoreText family name.
* **Resolution:** Paint each terminal grid with one custom GPUI `Element` (`window.paint_quad` plus cached `shape_line` runs supporting bold, italic, dim, underline, and exact pixel-to-cell `(row, col)` math). Render code panes with `uniform_list` and `StyledText::with_highlights(...)`. Resolve an OS monospace font (`Menlo` or `SF Mono` on macOS, `DejaVu Sans Mono` on Linux, `Consolas` on Windows, or verified `Sharbh Mono Nerd Font`) and notify only the target pane on PTY updates.

### 2. Synchronous UI-Thread UDS Polling Breaks Tiled Terminals

* `DesktopDaemonClient::execute()` opens a new Unix domain socket and runs a 3-frame handshake per RPC call. `start_live_stream_loop` calls `poll_selected_session_incremental()` synchronously on the GPUI main thread for only one selected session.
* With multiple visible tiled terminals, unselected panes appear frozen while synchronous socket connects stall frames.
* **Resolution:** Move daemon IPC (`CMD_SESSION_READ` across all visible sessions, `CMD_SESSION_WRITE`, and debounced `CMD_SESSION_RESIZE`) off the UI thread onto a persistent-socket worker on `cx.background_executor()`. Pace updates with `AdaptiveFramePacer` (`0 Hz` dormant, `<= 60 Hz` focused pane, `<= 10-15 Hz` background panes). Keep `ShmViewportReader` (`crates/srx-ui/src/shm.rs`) for Phase 2 zero-copy transport.

### 3. Modifier Conflation, `Cmd+K` Collision, and Multi-Pane Focus

* `handle_key_input_with_modifiers` merges `ctrl || platform` into `mod_primary` and intercepts `b/f/p/j/\`/s/k` before `TerminalLive`. This steals POSIX, Readline, Vim, and `tmux` shortcuts (`Ctrl+B`, `Ctrl+P`, `Ctrl+K`, `Ctrl+F`) from shells and agents.
* Existing tests also assert `Ctrl+K` clears `editor_line_buf`, and macOS terminals bind `Cmd+K` to clear scrollback.
* **Resolution:** On macOS, bind workbench, palette, split, and clipboard actions strictly to `Cmd+*` (`Cmd+C` copies selection when present; `Ctrl+C` sends `SIGINT` `0x03`). Pass `Ctrl+*` raw to focused terminals. On Linux and Windows, require `Ctrl+Shift+*` for workbench actions when a terminal pane has focus. Assign one GPUI `FocusHandle` per pane, restore focus on modal close, and route `Cmd+K` and `Settings` through `DesktopShell::overlays` (`OverlayDispatcher`) so LIFO `Esc` never dismisses pending `Cedar` approvals or `UndoToast`.

### 4. Theme, ANSI, Icon, 4 px Grid, and Sealed `SafetyCapsule` Drift

* `terminal.rs` and `gpui_app.rs` hardcode dark RGB and ANSI-16 palettes instead of reading `ThemeSpec::ansi()` from `srx-icons`. This violates `shunya-dark` (`#000000` OLED canvas), `hc-dark`/`hc-light` (`>= 7.0:1` contrast), and all 44 `cvd_safe` states.
* `gpui_app.rs` renders ASCII strings (`"</>"`, `"[]"`, `">_"`) instead of `srx-icons`'s 55 embedded SVGs (`DefaultIconRegistry`). It also mixes non-4 px pixel dimensions and renders approvals with plain chrome instead of the 4 hoisted sealed `SafetyCapsuleSet` statics.
* **Resolution:** Bind `tokens.rs` and `pty.rs` strictly to `ThemeSpec::{chrome, ansi, syntax, diff, safety}()` with zero hardcoded RGB fallbacks. Serve embedded `srx-icons` SVGs through a zero-disk `gpui::AssetSource` plus a small clean-room `Apache-2.0` chrome icon map. Align spacing to the 4 px grid and render pending approvals and gates with `SafetyCapsuleSet` tokens even when the right inspector is collapsed.

### 5. Memory Duplication, PTY Dimension Mismatch, and Terminal Gaps

* `SharbhDesktopView` keeps three copies of terminal output (`session_output`, `session_scrollbacks`, `terminal_emulators`) and never evicts exited sessions. This threatens the `180 MiB` PSS cap (`INV-SURF-14`).
* `gpui_app.rs` spawns PTYs at `120×36` against a `120×24` `TerminalScreen` and never calls the already-wired `CMD_SESSION_RESIZE`. `TerminalScreen` clamps to `240×80`, whereas `srxd` clamps to `20..=400 × 5..=200`. It also lacks DEC `?2004` bracketed paste, DECSTBM scroll margins (`CSI top;bot r`), wide CJK/emoji widths, line reflow, `Alt`/`Option` encoding, and `extract_selection`.
* **Resolution:** Wrap `alacritty_terminal = "0.26"` (`Apache-2.0`, approved as `Foundation` in `ADR-0005`) behind `crates/srx-ui/src/terminal.rs` as the single source of truth. Evict closed sessions immediately, align bounds with `srxd`, debounce `CMD_SESSION_RESIZE` (`50-75 ms` or drag-end), keep `OSC 52` hard-dropped, route `OSC 8` through `Osc8LinkGuard`, and run pastes through `DropPasteGuard::sanitize_text`.

### 6. Backward Compatibility, Security Boundaries, and Module Layout

* `UiStateStore` (`ui-state.v1.json`) uses `#[serde(deny_unknown_fields)]` with `schema_ver == 1`. Persist new workbench geometry in an additive sibling file `workbench-layout.v1.json` (`0o600`, `O_NOFOLLOW`, `.bak` rotation) so rollback remains lossless.
* Over 20 existing GPUI unit and live IPC tests import `srx_ui::gpui_app::{DesktopTab, InputTarget, SharbhDesktopView}`. Keep `gpui_app` as a stable Strangler compatibility facade delegating into headless controllers and thin GPUI presenters.
* `gpui_app.rs` calls `Command::new("git")` directly on the UI thread. Move all Git diff and hunk actions into `srxd` RPCs off the UI thread. Gate every new mutating action through one fail-closed `kiosk_tv` read-only check.
* Place GPUI presenters under single-word `crates/srx-ui/src/gpui/` (`mod`, `tokens`, `assets`, `chrome`, `rail`, `splits`, `pty`, `code`, `inspector`, `palette`, `kiosk`), gated behind `#[cfg(feature = "gpui-native")]` to preserve `K-INV-15` and `cargo xtask gui wall`.

## Goals vs. Non-Goals

* **In-Scope Goals (Phase 1):**
  * Modular decomposition of `gpui_app.rs` behind a compatible facade with zero regression in existing tests.
  * 3-zone ORCA + Zed hybrid layout: unified macOS titlebar, worktree-bound left rail, center 1-or-2-pane H/V split, collapsible right inspector, `Cmd+K` palette, and `Settings` modal.
  * `alacritty_terminal` adapter rendered via one batched GPUI `Element` (`shape_line` + `paint_quad`), `ThemeSpec::ansi()` colors, real OS/sidecar monospace fonts, bold/italic/dim/underline, selection, copy/paste, wheel scrollback, off-UI-thread multi-pane polling, and debounced `CMD_SESSION_RESIZE`.
  * Syntax-highlighted multi-tab code viewer and quick-edit (`uniform_list` + `StyledText` + pure-Rust Rust/TOML/YAML/JSON/Markdown/Cedar/Shell lexer mapped to 20 `SyntaxTokens`).
  * Zero-disk `gpui::AssetSource` for `srx-icons` embedded SVGs, 4 px grid, sealed `SafetyCapsuleSet`, additive `workbench-layout.v1.json`, and strict `INV-SURF-10` TV kiosk read-only enforcement.
* **Out-of-Scope Non-Goals (Deferred to Phase 2+):**
  * Arbitrary recursive N-pane `SplitTree` and drag-out multi-window docking.
  * Live `ShmViewportReader` (`PackedViewportFrameV1`) zero-copy transport.
  * External Tree-sitter C grammar crates, LSP semantic tokens, and full direct multi-line inline canvas editing.
  * Custom Linux/Windows client-side titlebars and Kitty graphics protocol.
  * Track B `Prangri` (`./prangri/`) changes.

## Alternatives Weighed

* **Patch `gpui_app.rs` styles in place:** Rejected because flex-`div()` explosion, proportional `SystemNative` fonts, synchronous single-session UDS polling, and 10 top-level chrome tabs cannot meet frame-time budgets or Day-0 usability.
* **Switch Track A desktop away from GPUI:** Rejected by author; GPUI 0.3 is already vendored, audited (`zero-cbindgen`, `zero-option-ext`), and passes `cargo xtask gui linked-libs`.
* **Keep hand-rolled `TerminalScreen` in Phase 1:** Rejected by author in favor of `alacritty_terminal` (`ADR-0005` `Foundation`) to gain reflow, wide CJK/emoji widths, DECSTBM, `?2004`, and selection immediately.
* **Build recursive N-pane `SplitTree` and full inline code editor in Phase 1:** Rejected by author to ship visual polish and terminal fidelity faster in Phase 1.
* **Mutate `ui-state.v1.json` in place:** Rejected because `#[serde(deny_unknown_fields)]` and `schema_ver == 1` break rollback.
* **Name GPUI modules `crates/srx-ui/src/ui/*`:** Rejected because `srx_ui::ui::*` stutters, collides with `terminal.rs`, and breaks single-word naming.

## Key Decisions & Implementation Phases

1. **Phase 0 — Mechanical Decomposition:** Split `gpui_app.rs` behind its existing public facade into `crates/srx-ui/src/gpui/{mod,tokens,assets,chrome,rail,splits,pty,code,inspector,palette,kiosk}.rs` (`#[cfg(feature = "gpui-native")]`).
2. **Phase 1 — Tokens, Monospace Fonts, and SVG Assets:** Bind `ThemeSpec::{chrome,ansi,syntax,diff,safety}()`, resolve OS/sidecar monospace fonts, and add zero-disk `gpui::AssetSource` for `srx-icons`.
3. **Phase 2 — Background IPC and 3-Zone Hybrid Layout:** Move daemon IPC off the UI thread onto a persistent-socket worker (`AdaptiveFramePacer`), implement the 3-zone + 2-slot H/V split with persistent `ScrollHandle`s, drag-resize state machine, and unified macOS `TitlebarOptions`.
4. **Phase 3 — `alacritty_terminal` Adapter and Batched Terminal Element:** Wrap `alacritty_terminal` in `terminal.rs`, paint with one custom GPUI `Element` (`shape_line` + `paint_quad`), add selection, `DropPasteGuard`-sanitized copy/paste, wheel scrollback, and debounced `CMD_SESSION_RESIZE`.
5. **Phase 4 — Code Pane, `Cmd+K` Palette, and Daemon Isolation:** Wire multi-tab syntax-highlighted `code.rs`, route `Cmd+K` and `Settings` through `OverlayDispatcher` (with `Cmd` vs `Ctrl` separation and `kiosk_tv` gating), and move direct `Command::new("git")` calls into `srxd` RPCs.
6. **Phase 5 — Layout Persistence and Live Test Parity:** Persist layout in additive `workbench-layout.v1.json` and add `CMD_SESSION_RESIZE` handling and assertions to `crates/srx-ui/tests/live_desktop.rs`.

## Wave 2 Polish & Antigravity / Zed Delta Parity (Audited Against `4e18a26f`)

An audit of `origin/main` (`4e18a26f`) confirmed that Phase 1 modules under `crates/srx-ui/src/gpui/` now exist alongside `crates/srx-ui/src/antigravity.rs` (`2,266` lines) and `design/icons.md` (clean-room `Apache-2.0` icon IR that supersedes Lucide `ISC`). Eight verified polish and architecture gaps remain before the desktop workbench matches Zed, Zed Delta, and Google Antigravity 2.0 craft.

### Verified `origin/main` (`4e18a26f`) Polish Gaps

1. **Broken brand icon and static titlebar inset (`gpui/chrome.rs`, `gpui/assets.rs`):** `icon("sharbh-mark", ...)` falls through `resolve_ui_icon` to `UiIcon::Info`. Map `"sharbh-mark"` to `IconId::Trinity(TrinityIcon::SharbhMark)` with monochrome fill for titlebar clarity. Compute the macOS traffic-light inset dynamically (`76 px` windowed, `12 px` fullscreen via `window.is_fullscreen()`). Keep the native OS titlebar plus slim top bar through Checkpoint `0D` Phase B1 (`W1`–`W4`). Defer 3-OS custom CSD titlebars until `gpui 0.3.0` passes `0D`.
2. **Flat file rail without `FileIconResolver` (`gpui/rail.rs`):** `rail.rs` renders a flat 48-item list with generic `icon("file", ...)`. It bypasses the `100` clean-room `Apache-2.0` file icons and BiDi-safe `FileIconResolver` specified in [icons.md](./icons.md). Upgrade the rail to a collapsible directory tree with `FileIconResolver` icons. Tint file icons with `SyntaxTokens` roles only (zero alarm colors per `INV-SURF-13`).
3. **Legacy 13-tab dead end (`gpui_app.rs`, `9,679` lines):** `Board`, `Chat`, `Preview`, `Diff`, `Roadmap`, `Proposals`, `Approvals`, `Pairing`, `Report`, `Schedules`, `Plugins`, `Browser`, and `Settings` replace the center stage with unstyled legacy views (`0` `.hover()` states) under a `"<- Back to Workbench"` bar. Move `Chat`, `/btw`, `Schedules`, `Plugins`, `Browser`, and `Settings Search` (`antigravity.rs::filtered_settings()`, unused in `gpui/palette.rs`) into the modular `gpui/` shell and searchable `Cmd+,` Settings overlay (`Appearance`, `Editor & Keymap`, `Agent & Permissions`, `Devices & Pairing` with `< 1 s` `Revoke`, and `Diagnostics & Report`).
4. **True `ThreadFirst <-> IdeFull` dual-mode morph (`WorkspaceMode`):** Wire `WorkspaceMode::ThreadFirst` (default) and `WorkspaceMode::IdeFull` as an `O(1)` visibility, ratio, and `DensityProfile` (`Spacious` vs `Compact`) preset over `6` long-lived `PartRegion` GPUI sub-entities (`TopBar`, `WorkspaceRail`, `MainStage`, `DiffDrawer`, `TerminalDock`, `StatusBar`). This preserves cursor, PTY, and `ChangeId` state with `0` leaked observers (`VER-SURF-26`). Ship `ThreadFirst` immediately over live `srxd` worktrees, runs, plans, proposals, artifacts, diffs, and PTY sessions. Upgrade smoothly when `ThreadTimeline` turn-streaming RPCs land. Keep collapsible fixed-ratio docks (`Cmd+B`, `Cmd+J`, `Cmd+Alt+B`) through `0D` Phase B1.
5. **Zed Delta structured cards and `Agent Blame` provenance:** Replace plain `Vec<String>` chat transcripts with typed `ThreadCard` views (`Prompt`, `ToolCall`, `CommandBlock`, `DiffSummary`, `Approval`, `Handoff`). Add worktree-scoped conversation forking. Remove `hunk_index` from `compute_hunk_change_id` so hunk acceptance does not shift downstream IDs. Render clickable `ChangeId` provenance chips (`Turn N · title · short_id`) that jump from diff hunks to the source prompt.
6. **Real `EntityInputHandler`, virtualization, and visual craft:** Replace fake `"|"` `on_key_down` buffers (`gpui/palette.rs`, `InputTarget`) with one reusable GPUI `EntityInputHandler` `TextInput` wired to `srx_editor::ImePreedit`, `DefaultModalEngine::ime_suspended()`, and `DropPasteGuard` (`VER-SURF-36`). Replace the `MAX_CODE_RENDER_LINES = 600` cap in `gpui/code.rs` with `uniform_list` or `srx-grid` virtualization. Add typography hierarchy (`FontWeight::SEMIBOLD` headings and active tabs), active-pane border indicators, contrast-checked `focus_ring`, `shunya-dark` zero-shadow rules, `hc-*` `border_default`, and `:focus-within` parity for hover actions.
7. **Two-tier non-stealing `Cedar` approval contract and `OverlayDispatcher` dismiss API:** Pending approvals appear in a non-stealing titlebar Approval Beacon (`Alt+A`) without stealing keyboard focus. Opening the sealed `SafetyCapsule` (`SealedDark`, `SealedLight`, `SealedHcDark`, `SealedHcLight`) keeps `Esc` strictly blocked (`VER-SURF-27`) and shows this micro-hint: `"Approval pending. Press Alt+A to minimize, or choose Allow or Deny."` `Alt+A` minimizes the card back to the beacon without approval or denial. Add explicit `dismiss(kind)` and `pop_protected()` methods to `srx_kit::OverlayDispatcher`.
8. **Kiosk isolation, `RenderGuard` / `0 Hz` dormant, and `deny.toml` `gpui-native` gate:** Implement `gpui/kiosk.rs` as a separate read-only `TvWallboardView` (`NormalizedTileGrid`, `5%` overscan, `2 Hz` max). Wire `PartViewHost::flush_dirty` and `RenderGuard` per `PartRegion` entity with `AdaptiveFramePacer` `PacingTier::InteractiveNative { refresh_mhz }` (uncapped `> 120 Hz` VRR, `Dormant0Hz` idle halt per [morph.md](./morph.md) and [ADR-0021](../adr/0021-morph.md)). Pass a real `GpuiSurfaceBackend` descriptor into `DesktopShell::new`. Gate CI on `cargo deny check --features srx-ui/gpui-native`, because `all-features = false` in `deny.toml` currently skips optional `gpui-native` crates.

```mermaid
flowchart TD
    Daemon["srxd Daemon (Background Async Worker via srx-proto)"]
    Store["WorkbenchController + DesktopShell (srx-kit StranglerSeam)"]
    Icons["srx-icons (Clean-Room MIT IR + 22 Themes + 4 SafetyCapsules)"]
    Daemon -->|"Snapshots + Wakeups"| Store
    Icons --> Shell["6 Long-Lived PartRegion Entities (ThreadFirst / IdeFull)"]
    Store --> Shell
    Store --> Overlays["OverlayHost (Palette, Searchable Settings, SafetyCapsule)"]
    Store --> Kiosk["Read-Only TvWallboardView (--kiosk-tv, 2 Hz max)"]
    Shell --> Top["TopBar (Brand Mark, Mode Toggle, Beacon, Health)"]
    Shell --> Rail["WorkspaceRail (Worktrees, Dir Tree, FileIconResolver)"]
    Shell --> Stage["MainStage (ThreadCard, Code, Terminal, PlanDag)"]
    Shell --> Right["DiffDrawer (ChangeId Agent Blame, Hunk Review)"]
    Shell --> Bottom["TerminalDock (alacritty_terminal, PTY Raw Lock)"]
    Shell --> Foot["StatusBar (Posture, Keymap, Cursor, Health)"]
```

### Wave 2 Delivery Phases (Phases 6–9)

6. **Phase 6 — Visual Craft, Brand Icon, Tree Rail, and Focus Hierarchy:** Fix `"sharbh-mark"` resolution in `gpui/assets.rs`, add dynamic macOS fullscreen inset in `gpui/chrome.rs`, upgrade `gpui/rail.rs` to a collapsible tree with `FileIconResolver`, and apply `FontWeight::SEMIBOLD` hierarchy, `focus_ring`, `shunya-dark` zero-shadow rules, `hc-*` `border_default`, and `:focus-within` parity.
7. **Phase 7 — Six-Region `ThreadFirst / IdeFull` Morph and Provenance:** Mount `6` long-lived `PartRegion` entities with `DensityProfile` morphing and collapsible fixed-ratio docks (`Cmd+B`, `Cmd+J`, `Cmd+Alt+B`). Replace plain chat strings with typed `ThreadCard` views, add worktree-scoped conversation forking, remove `hunk_index` from `compute_hunk_change_id`, and render clickable `ChangeId` provenance chips.
8. **Phase 8 — `EntityInputHandler`, Searchable Settings, and Non-Stealing `SafetyCapsule`:** Build the reusable `EntityInputHandler` `TextInput` (`ImePreedit`, `DropPasteGuard`), consolidate legacy views into the searchable `Cmd+,` Settings overlay (with `antigravity.rs::filtered_settings()` and `< 1 s` device `Revoke`), add `dismiss` / `pop_protected` to `OverlayDispatcher`, and enforce the non-stealing `Alt+A` Approval Beacon plus `Esc`-blocked `SafetyCapsule` micro-hint.
9. **Phase 9 — Kiosk, Virtualization, `0 Hz` Pacing, and Verification Gates:** Implement `gpui/kiosk.rs`, wire `RenderGuard`, `AdaptiveFramePacer` `Dormant0Hz` halt, and `GpuiSurfaceBackend` telemetry, replace the `600`-line code cap with `uniform_list` / `srx-grid`, add `#[gpui::test]` (`VisualTestContext`) checks, and enforce `cargo deny check --features srx-ui/gpui-native` in CI.

### Trinity Alignment (Prangri and Shulni)

Wave 2 UI parity spans all three Trinity repositories:

* **Prangri ([SharbhDev/prangri](https://github.com/SharbhDev/prangri)):** `pn-core::OverlayDispatcher::pop_protected` blocks `Esc` on `SafetyModal`. `pn-widgets::SafetyCapsuleCard` omits shadows on `ShunyaDark`, supports `Alt+A` minimize, and shows `APPROVAL_ESC_MICRO_HINT`. `pn-widgets::ThreadTimelineWidget` provides `DensityProfile`, typed `ThreadCard` items, and `ChangeProvenance` chips. `pn-shell::PrangriWorkbench` exposes `density_profile` and `handle_escape`.
* **Shulni ([SharbhDev/shulni](https://github.com/SharbhDev/shulni)):** `sn-lsp` serves `textDocument/semanticTokens/full` and `textDocument/inlayHint`. Inlay hints show effect rows, `@crypto_leaf`, and contract counts inline. Track A `srx-ui` highlights `.sn` syntax directly in [syntax.rs](../crates/srx-ui/src/syntax.rs).
* **Cross-surface Wave 2 parity (`srx-kit`, `srx-tui`, `srx-web`):** `srx-kit::overlay` owns the shared `APPROVAL_ESC_MICRO_HINT` constant for `srx-ui` and `srx-tui`. `srx-tui::ApprovalModal` blocks `Esc`, toggles with `Alt+A`, and shows a header beacon. `srx-web` highlights `.sn` files, emits `--syn-attr`, `--syn-tag`, and `--syn-doc`, sets zero shadows on `shunya-dark` and `hc-*`, and renders a `0 B` JS approval beacon.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering informs crisp GPU text and pane vector output. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey highlights maintenance risks in bespoke widget stacks. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds motivate moving daemon IPC off the UI render thread. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | `threat` | [terminal](../research/terminal.md) | Terminal CIA injection risks require `DropPasteGuard` and escape sanitization. |
