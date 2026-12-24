# Trinity TDD and Real-Surface UI Testing

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

---

## Overview

This document specifies a lean, three-phase test-driven development (TDD) and UI test plan across `sharbh`, `prangri`, and `shulni`.
The plan has three parts:

1. Isolate a `gpui-headless` feature in `crates/srx-ui` and fix four live desktop UI bugs Red-First.
2. Add real-surface test oracles for `srx-tui`, `prangri`, `shulni` (`sn_diff.rs`), and one `srx-xtask` browser smoke runner for `srx-web` and all three arcades.
3. Add one minimal stateless CI Red-First gate scoped to `tests/*.rs` diffs.

All three repositories (`sharbh`, `prangri`, `shulni`) and all three `xtask` crates (`srx-xtask`, `pn-xtask`, `sn-xtask`) use sole `Apache-2.0` per accepted `ADR-0019` (`sn-base` adds `LLVM-exception`).
Each repository keeps a separate `std`-only `xtask` crate for independent submodule builds and zero external dependencies.
Do not add a shared cross-repo runtime crate.

### Glossary

* **`.agents/doors/*`:** Short Markdown agent commands (such as `fix.md`, `ship.md`, `land.md`) capped at `3,500` bytes by `crates/srx-flow/src/doors.rs`.
* **`.srx/gates.yaml` / `tasks.yaml`:** Submodule adoption-gate and task manifests (`prangri` `20 + 8`, `shulni` `18 + 7`, `tasks.yaml` `30`).
* **`ADE`:** Agentic Development Environment built by Sharbh.
* **`AirgapLocal`:** Offline execution profile with zero network access.
* **`AlacrittyVtBackend`:** Virtual terminal cell parser in `srx-pty` that converts raw PTY bytes into cell grids.
* **`arcades`:** Three WASM/WebGL2 browser demos (`srx-arcade`, `pn-arcade`, `sn-arcade`).
* **`CiTier 1`:** Path-scoped Linux-first pull-request checks that target `<= 4 min` per shard and `< 5 min` total wall-clock time across 20 consecutive runs.
* **`CiTier 2`:** Deferred post-PR live-window, GPU swapchain, and hardware verification described in Future Improvements.
* **`K-INV-15`:** Surface crate dependency wall enforced by `crates/srx-xtask/src/gui.rs`.
* **`OverlayDispatcher`:** Event router for modal and overlay layers in `prangri`.
* **`Refinery`:** Parallel worktree merge queue defined in [workflows.md](./workflows.md).
* **`SafetyCapsuleCard`:** Top-layer desktop approval dialog in `srx-ui`.
* **`srx-docgen`:** Pure-Rust documentation sync and verification tool in Sharbh.
* **`srx-drive`:** Software-rendered Track A UI smoke driver.
* **`srx-flow`:** Sharbh parallel workflow CLI.
* **`SrxDisplayList`:** Render primitive list emitted by `prangri`.
* **`Track A`:** Primary pure-Rust `sharbh` ADE workspace.
* **`Track B`:** Excluded `prangri` GUI toolkit and `shulni` language submodules.

## The Problem

Current builds across `sharbh`, `prangri`, and `shulni` ship broken real UI behavior even though current tests pass.
Four concrete root causes appear in repository audits:

1. **Desktop tests run against a flat rectangle stub.**
   `HeadlessDesktopBackend::render_frame` (`crates/srx-ui/src/backend.rs:212-357`) draws four solid `160x96` color bands and one pixel.
   `GpuiSurfaceBackend::render_frame` (`crates/srx-ui/src/backend.rs:382-395`) delegates to that stub.
   `srx-drive smoke`, `srx-drive workloads`, and `srx-ui --smoke-render` never execute `SharbhDesktopView::render` (`crates/srx-ui/src/gpui_app.rs`, `10,795` lines).
   Current unit tests call struct methods directly without a `gpui::TestAppContext` or `gpui::Window`.

2. **Four live bugs exist in `crates/srx-ui` and pass every current test.**
   * `SharbhDesktopView` implements `gpui::EntityInputHandler` (`crates/srx-ui/src/gpui/input.rs:116-288`), but `SharbhDesktopView::render` (`gpui_app.rs:8998-9291`) never calls `window.handle_input(...)`.
     `enum InputTarget` (`gpui_app.rs:76-92`) defines `None` plus 13 active variants, yet `input.rs:81-118` omits seven (`WorkspaceSearch`, `EditorCanvas`, `SessionCommand`, `TerminalLive`, `BrowserUrl`, `SchedulePrompt`, `ScheduleCron`).
     `active_text_slice` and `active_text_slice_mut` return `Option<&str>` and `Option<&mut String>`, which cannot back `EditorCanvas` (`TextBuffer` rope) or `TerminalLive` (live PTY).
     `bounds_for_range` and `character_index_for_point` ignore their inputs because `SharbhDesktopView` stores no cached shaped line metrics.
   * `palette-card` (`crates/srx-ui/src/gpui/palette.rs:95-108`, `on_click` at line `108`) omits `cx.stop_propagation()` inside `palette-scrim`.
   * `settings-card` (`crates/srx-ui/src/gpui/palette.rs:614`) omits `cx.stop_propagation()` inside `settings-scrim`.
   * `code-tab-close-{rel}` (`crates/srx-ui/src/gpui/code.rs:90-99`) omits `cx.stop_propagation()` inside `code-tab-{rel}`.

3. **Terminal, web, arcade, `prangri`, and `shulni` gaps remain.**
   * `crates/srx-tui/src/render.rs:695-724` (`smoke_render_summary`) renders into `ratatui::backend::TestBackend` without cell, clipping, or PTY checks.
   * `crates/srx-web/tests/e2e_live_daemon.rs` inspects raw `TcpStream` HTTP text without a browser.
     `crates/srx-web/src/security.rs:41` sets `DOCUMENT_CSP` with `script-src 'self' 'wasm-unsafe-eval'`, whereas static `0 B` JavaScript routes enforce `script-src 'none'`.
     `srx-arcade`, `pn-arcade`, and `sn-arcade` check only `.wasm` builds and byte limits without browser WebGL2 execution.
   * `prangri/crates/pn-shell/src/workbench.rs` tests key chords on four fixed panes without pointer hit-tests across `OverlayDispatcher`.
   * `shulni/crates/sn-xtask/src/sn_diff.rs` (`2,658` lines) already runs C11 differential checks (`cargo xtask sn-diff`).
     However, `sharbh/.github/workflows/ci.yml:415-416` sets `continue-on-error: true` on `track-b-sn`, and `prangri/.github/workflows/ci.yml:75` hardcodes `SHULNI_SHA` with a duplicate cache key at line `69`.

4. **TDD rules exist in prose only.**
   `.agents/doors/fix.md` instructs agents to write a failing test first.
   No CI gate checks whether new integration tests fail on `BASE_SHA`.

## Goals

* Detect blank desktop frames, sibling control overlaps, occluded `SafetyCapsuleCard` dialogs, click-propagation bugs, focus loss, and broken IME before merge.
* Keep `gpui-native` free of `gpui/test-support` in every production `srx-ui` build.
* Replace stub checks with native oracles:
  * `srx-ui`: Execute `SharbhDesktopView::render` with `VisualTestContext` direct assertions and `proptest` sweeps.
  * `srx-tui`: Assert cell grids, clipping, and focus with `TestBackend`, plus 2–3 Unix real-PTY `AlacrittyVtBackend` smoke tests.
  * `srx-web` and arcades: Run one `std`-only headless-browser smoke runner in `crates/srx-xtask/src/cdp.rs` that checks exact per-route CSP headers and WebGL2 state.
  * `prangri`: Test pointer hit-tests across `OverlayDispatcher`, scroll viewports, focus, and IME in `pn-shell`.
  * `shulni`: Extend `sn-xtask/src/sn_diff.rs` with SSA IR comparison, OS-gated sanitizers, target-triple tags, and `10 s` timeouts.
* Enforce stateless CI Red-First checks on `tests/*.rs` diffs inside `pull_request` workflows without local receipt databases.
* Keep each `CiTier 1` shard at `<= 4 min` p95 and total PR wall-clock time under `5 min` across 20 consecutive runs.
* Emit `< 20`-line `[T1:*]` counterexamples, self-contained bundles under `target/ui-artifacts/<surface>/<test-id>/`, and one reproduction command per failure.
* Preserve sole `Apache-2.0` (`ADR-0019`), `K-INV-15`, `deny.toml`, zero-dependency `xtask` crates, and `.srx/gates.yaml` / `tasks.yaml` counts.

## Non-Goals

* Do not commit whole-app reference screenshot PNG files into Git history.
* Do not build a local `session.yaml` receipt database, `tdd <red|green|status|amend>` commands, or `Srx-Tdd-Receipt` commit trailers.
* Do not duplicate the 6-field Verdict Envelope or link `srx-verify` from `std`-only `srx-xtask`.
* Do not duplicate browser CDP clients inside `pn-xtask` or `sn-xtask`.
* Do not add Node.js, Playwright, `chromiumoxide`, `tokio`, `reqwest`, `hyper`, or shell scripts to `xtask` or `K-INV-15` crates.
* Do not ship `CiTier 2` nightly software-GPU runners, automated `git bisect`, off-Git baseline storage, or hardware attestation in this plan.
* Do not allow unverified visual-spike exemptions onto `main`.
* Do not run full 3-OS matrices on every pull request.
* Do not attach self-hosted GPU runners to untrusted public pull requests.
* Do not modify hardcoded `.srx/gates.yaml` counts (`prangri` `20 + 8`, `shulni` `18 + 7`) or `tasks.yaml` (`30`).
* Do not share a cross-repo Rust crate dependency between `sharbh`, `prangri`, and `shulni`.

## Open Questions

* **Question 1 (Phase 0 Step 1 gate):** Does `crates/srx-ui` with `--features gpui-headless` compile on `ubuntu-latest` without `gpui_platform` (Wayland, X11, or Metal libraries), and do all transitive crates pass `cargo deny check --config deny.toml --features srx-ui/gpui-headless`?
  If either check fails, fall back to an excluded `crates/srx-ui-harness` crate.

## Critical User Journeys (CUJs)

### CUJ 1: Fix a Live `srx-ui` Bug Red-First

* **Given:** A developer or agent fixes `palette-card`, `settings-card`, `code-tab-close-{rel}`, or IME input in `crates/srx-ui`.
* **When:** They add a `VisualTestContext` test in `crates/srx-ui/tests/gpui_headless_e2e.rs`, run `cargo test -p srx-ui --features gpui-headless`, confirm failure, fix the bug, and open a PR.
* **Then:** CI checks out `BASE_SHA`, applies only `tests/*.rs` diffs, confirms failure, runs `HEAD`, confirms pass with zero assertion drops, and completes within `5 min`.

### CUJ 2: Block a Tautological or Weakened Test PR

* **Given:** A PR changes both `src/` and `tests/*.rs`, yet the new test passes on `BASE_SHA`, deletes `assert*!` calls, or adds `#[ignore]`.
* **When:** The PR triggers `tdd-replay` in `CiTier 1`.
* **Then:** CI fails with `[T1:TDD]` and a `< 20`-line message that names the exact defect and blocks merge.

### CUJ 3: Graduate Visual Exploration from a Spike Branch

* **Given:** A developer tests layout spacing, theme tokens, or WGSL shaders on a `spike/*` branch or draft PR.
* **When:** They prepare to merge into `main`.
* **Then:** `main` accepts the merge only after at least one deterministic `CiTier 1` test covers the change.

### CUJ 4: Triage a Surface Regression Under 2 Minutes

* **Given:** A PR breaks `srx-tui`, `srx-web`, an arcade, `prangri`, or `shulni`.
* **When:** Only the affected `CiTier 1` shard runs on Linux.
* **Then:** The job prints a `< 20`-line `[T1:*]` counterexample, writes a bundle under `target/ui-artifacts/<surface>/<test-id>/`, and prints one reproduction command.

## Technical Plan (Architecture)

```mermaid
flowchart LR
    A["Real-Surface Oracles"] --> B["Stateless tests/*.rs Replay"]
    B --> C["Path-Scoped CiTier 1 Shards"]
    C -->|"Pass"| D["Merge to main"]
    C -->|"Fail"| E["Counterexample and Artifact Bundle"]
```

### 1. Desktop (`srx-ui`) `gpui-headless` Split and Four Live Bug Fixes

* **Feature isolation:**
  Keep `gpui-native = ["dep:gpui", "dep:gpui_platform"]` untouched in `crates/srx-ui/Cargo.toml`.
  Add `gpui-headless = ["dep:gpui", "gpui/test-support"]` as a separate non-default feature.
  Never add `gpui-headless` as a dependency of `gpui-native`.
  Add a check in `crates/srx-xtask/src/gui.rs` and CI that fails if `test-support` appears in `cargo tree --prefix none -p srx-ui --features gpui-native`.
  `crates/srx-xtask/src/gui.rs:195-204` checks `cargo tree --prefix none -p srx-ui` (default features), so `K-INV-15` stays clean.
  Update `crates/srx-ui/src/lib.rs:10-13` to gate `pub mod gpui;` and `pub mod gpui_app;` on `#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]`.
  Update the doc comment at `crates/srx-ui/src/gpui/mod.rs:1`.
  Gate `gpui_platform`-specific `run_native_window_with_fonts` in `crates/srx-ui/src/gpui_app.rs` on `#[cfg(feature = "gpui-native")]`.
  Add `proptest.workspace = true` to `crates/srx-ui/Cargo.toml` `[dev-dependencies]`.

* **Pixel boundary:**
  GPUI `VisualTestContext` executes a stub renderer with zero RGBA pixels.
  Use it for `SharbhDesktopView::render` layout bounds, hitboxes, click propagation, focus traversal, and IME assertions directly inside `srx-ui`.
  Do not write `.ppm` files from `VisualTestContext`.
  Do not reuse `prangri` WCAG or CVD code across repositories.
  Restrict `.ppm` bundles to pixel backends (`srx-drive` and `pn-render::SoftwareCompositor`).
  Defer generalized cross-surface `StructuralFrameAuditor` extraction until `srx-ui` invariants run with zero false positives.

* **IME and `InputTarget` adapter design:**
  Call `window.handle_input(...)` inside `SharbhDesktopView::render` (`crates/srx-ui/src/gpui_app.rs`).
  Replace `active_text_slice` (`Option<&str>`) and `active_text_slice_mut` (`Option<&mut String>`) in `crates/srx-ui/src/gpui/input.rs` with adapter methods on `SharbhDesktopView`.
  Keep modal precedence: `approval_capsule_open` blocks edits; `palette_open` maps to `palette_query`; `settings_open` maps to `ag.settings_search`.
  Map all 13 non-`None` `InputTarget` variants:

| `InputTarget` Variant | Backing Target | Adapter Operation |
| :--- | :--- | :--- |
| `QuickOpen` | `workspace.quick_open_query` | `String` read and replace |
| `WorkspaceSearch` | `workspace.workspace_search_query` | `String` read and replace |
| `EditorFind` | `editor_find_buf` | `String` read and replace |
| `EditorLine` | `editor_line_buf` | `String` read and replace |
| `SessionCommand` | `session_input_buf` | `String` read and replace |
| `ChatComposer` | `ag.chat_composer.input` | `String` read and replace |
| `InlineCommand` | `ag.inline_cmd_prompt` | `String` read and replace |
| `BrowserUrl` | `ag.browser_url` | `String` read and replace |
| `SettingsSearch` | `ag.settings_search` | `String` read and replace |
| `SchedulePrompt` | `ag.schedule_prompt` | `String` read and replace |
| `ScheduleCron` | `ag.schedule_cron` | `String` read and replace |
| `EditorCanvas` | Active tab `srx_editor::TextBuffer` rope | UTF-16 range read and edit |
| `TerminalLive` | Active terminal PTY stream | Preedit in `ime_state`; commit writes to PTY |

  Cache the active input element's `gpui::ShapedLine` and origin bounds during paint.
  Use that cache inside `bounds_for_range` and `character_index_for_point` to compute glyph rectangles and UTF-16 indices.

* **Click-propagation fixes:**
  Call `cx.stop_propagation()` inside `palette-card` (`crates/srx-ui/src/gpui/palette.rs:108`).
  Call `cx.stop_propagation()` inside `settings-card` (`crates/srx-ui/src/gpui/palette.rs:614`).
  Call `cx.stop_propagation()` inside `code-tab-close-{rel}` (`crates/srx-ui/src/gpui/code.rs:90-99`).

* **Direct `srx-ui` invariants and `proptest` sweeps:**
  Assert non-empty layout bounds, zero overlap between sibling controls, `SafetyCapsuleCard` top-band non-occlusion, click isolation, focus reachability, and IME round-trips.
  Run `proptest` sweeps across viewports (`320x240` to `3840x2160`), DPI (`1x` to `3x`), font scales (`0.8x` to `2.0x`), 0/1/10k rows, and RTL/CJK/IME preedit strings.

### 2. Real-Surface Oracles: `srx-tui`, Browser Runner, `prangri`, and `shulni`

* **TUI (`srx-tui`):**
  Add `srx-pty` and `srx-pty-sys` to `crates/srx-tui/Cargo.toml` `[dev-dependencies]`.
  Verify `cargo xtask gui wall` against `FORBIDDEN_TUI_CRATES` (`crates/srx-xtask/src/gui.rs:75`).
  Assert cell grids, clipping, overlays, and keystrokes with `ratatui::backend::TestBackend`.
  Add 2–3 Unix real-PTY smoke tests that feed live bytes into `AlacrittyVtBackend` (`TERM=xterm-256color`, `80x24` and `120x40`).
  Use predicate waits with bounded timeouts, zero fixed `sleep` calls, and process-group cleanup.

* **Single headless-browser smoke runner (`crates/srx-xtask/src/cdp.rs`):**
  Keep one `std`-only browser runner (`~500–700` lines, zero external crates) in `crates/srx-xtask/src/cdp.rs`.
  Do not add `cdp.rs` to `pn-xtask` or `sn-xtask`.
  Do not add `crates/srx-web/tests/cdp_smoke.rs`, because excluded `srx-xtask` cannot be imported by workspace crates.
  Run `cdp.rs` from outside against `srx-web`, `srx-arcade`, `pn-arcade`, and `sn-arcade`.
  Use `--headless=new --dump-dom` or `--screenshot` for static checks that need no input events.
  For interactive checks, use `--remote-debugging-pipe` on Unix or ephemeral `127.0.0.1:0` loopback WebSocket on non-Unix.
  Use per-run temporary profiles and RAII kill-on-drop process groups (no warm browser pools).
  Send interactive inputs with `Input.dispatchMouseEvent` and `Input.dispatchKeyEvent`.
  Assert exact per-route CSP headers:
  * `srx-web` document routes enforce `DOCUMENT_CSP` (`script-src 'self' 'wasm-unsafe-eval'`, `crates/srx-web/src/security.rs:41`).
  * Static `0 B` JavaScript routes enforce `script-src 'none'`.
  Launch `srx-arcade`, `pn-arcade`, and `sn-arcade` with `--use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader`.
  Assert zero console, page, or CSP errors, a non-null WebGL2 context, a non-monochrome framebuffer sample, and one input state transition.
  Resolve the browser binary in order: `SRX_CHROMIUM_BIN`, pinned Chrome-for-Testing cache (SHA-256 check with OS tools or `crates/srx-xtask/src/sha256.rs`), or system Chromium.
  Fail closed in CI; report `blocked_missing_prereq` locally under `AirgapLocal`.

* **Prangri (`pn-*`):**
  Add pointer hit-tests across `OverlayDispatcher`, scroll viewports, focus traversal, and IME checks in `prangri/crates/pn-shell/tests/hittest_and_overlay.rs`.
  Run them against pure-Rust `pn-*` crates (`pn-render::SoftwareCompositor`, `pn-diff`).
  Replace hardcoded `SHULNI_SHA` at `prangri/.github/workflows/ci.yml:75` with `prangri/.srx/shulni.lock` (single-line `sha=<40-hex-sha>` format).
  Remove the duplicate cache key at `prangri/.github/workflows/ci.yml:69`.
  Keep `prangri/.srx/gates.yaml` (`20 + 8`) unchanged.

* **Shulni (`srx-sn`):**
  Extend `shulni/crates/sn-xtask/src/sn_diff.rs` (`2,658` lines, `cargo xtask sn-diff`) instead of a new differential harness.
  Add SSA IR interpreter comparison where absent.
  Tag diagnostics with target triple and compiler family (`gcc`, `clang`, or `msvc`).
  Enable `-fsanitize=undefined,address` only on supported Clang and GCC targets; omit it on MSVC.
  Set `ASAN_OPTIONS=detect_leaks=0` where leak detection is unsupported.
  Enforce a `10 s` per-test timeout plus output and memory limits.
  Keep `shulni` `hook pre-tool` intact.
  Keep `shulni/.srx/gates.yaml` (`18 + 7`) and `tasks.yaml` (`30`) unchanged.

### 3. Stateless CI Red-First Gate, Submodule Order, and Shards

* **Local loop:**
  Developers and agents run plain `cargo test` locally.
  No `session.yaml`, `Srx-Tdd-Receipt` trailer, `.srx/tdd.yaml` database, or `pre-push` receipt check is used.

* **Stateless CI command (`cargo xtask tdd verify-range --base <sha>`):**
  Implement `crates/srx-xtask/src/tdd.rs` (`std`-only, zero `srx-verify` linkage) and wire it in `crates/srx-xtask/src/main.rs` and `crates/srx-xtask/src/lib.rs`.
  Emit plain exit codes and `< 20`-line `[T1:TDD]` text output.
  If JSONL output is later required, reuse `VerificationEnvelope` field names from `specs/verify.md`.
  Scope differential replay to integration tests under `tests/*.rs`:
  1. Auto-exempt doc-only, `plan/`, `CHANGELOG.d/`, and `dossiers/` diffs.
  2. When both `src/` files (`ΔP`) and `tests/*.rs` files (`ΔT`) change, create a temporary Git worktree at `BASE_SHA` with an isolated `CARGO_TARGET_DIR`.
  3. Apply only `ΔT` in that worktree, run affected crate integration tests, and require failure.
     Accept compile failure only when the PR body sets `Red-Compile: true` for new public APIs.
  4. Run the same integration tests on `HEAD` and require exit `0`.
  5. Check every changed `tests/*.rs` diff (including `ΔP == ∅`): net `assert*!` macro calls must not decrease, and `#[ignore]` count must not increase.
  6. When `ΔP != ∅` and `ΔT == ∅`, run affected tests at `HEAD` and emit a warning unless the PR body sets `Refactor-Only: true`.

* **Submodule order:**
  Land cross-repo changes inside-out (`shulni`, then `prangri`, then `sharbh`).
  Do not replay old submodule SHAs in shallow PR clones.

* **ADR slots and governance:**
  Target `sharbh/adr/0023-tdd.md` (next free slot after `design/morph.md` proposed `adr/0021-morph.md` and `design/mesh.md` proposed `adr/0022-mesh.md` in `design/README.md`).
  Register it in `adr/README.md`.
  Target `prangri/adr/0008-testing.md` and `shulni/adr/0007-testing.md` (`shulni/adr/0006-airgap-proximity.md` is already accepted).
  Keep `.agents/doors/{fix,ship,land}.md` below `MAX_DOOR_BYTES = 3500` (`crates/srx-flow/src/doors.rs`).
  Re-render agent files with `cargo xtask flow agents render` and verify with `cargo xtask flow agents check`.
  Keep all `xtask` crates compliant with `unsafe_code = "forbid"` and `unwrap_used` / `expect_used` = `"deny"`.

* **Path-scoped `CiTier 1` shards:**
  * `tdd-replay`: Runs `cargo xtask tdd verify-range --base <base>` on `pull_request` (never `pull_request_target`).
  * `ui-headless-desktop`: Runs on `srx-ui`, `srx-kit`, `srx-drive`, and `gpui` paths.
  * `ui-tui-pty`: Runs on `srx-tui`, `srx-pty`, `srx-pty-sys`, and `srxd` paths.
  * `ui-web-cdp`: Runs on `srx-web`, `srx-webview`, `*-arcade*`, and `*-site*` paths.
  * `pn-surface`: Runs `prangri` `pn-shell` hit-tests and software compositor checks.
  * `sharbh-sn-differential`: Runs `sn-diff` inside `sharbh` CI (distinct from `sn-differential` inside `shulni` CI).
  Keep macOS and Windows matrices (`sharbh/.github/workflows/ci.yml:29`) on merge queues, release builds, and platform-specific paths.
  Remove `continue-on-error: true` from `track-b-sn` (`sharbh/.github/workflows/ci.yml:415-416`) after 14 consecutive passing runs.

### 4. Diagnostics and Artifact Bundles

* **Prefixes:** `[T1:LAYOUT]`, `[T1:HITTEST]`, `[T1:IME]`, `[T1:PTY]`, `[T1:CDP]`, `[T1:SHULNI]`, `[T1:TDD]`.
* **Counterexample format:** Cap inline failure text at `< 20` lines and print one reproduction command (`cargo xtask test ui --tier 1 --case <id> --artifacts <dir>`).
* **Bundle path:** `target/ui-artifacts/<surface>/<test-id>/`:
  * `gpui`: layout bounds JSON, hitbox z-stack, focus snapshot, and IME snapshot (zero `.ppm` files).
  * `prangri` and `srx-drive`: layout bounds JSON plus `before.ppm`, `after.ppm`, and `heatmap.ppm` (pixel backends only).
  * `tui`: raw `.ansi` capture, parsed `AlacrittyVtBackend` `.txt` grid, and dimensions.
  * `cdp`: DOM `outerHTML`, console/page/CSP JSONL log, and PNG screenshot.
* **Status values:** `pass`, `fail`, `blocked_missing_prereq`.

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| Untrusted PR code executes inside `tdd-replay` | Run only on `pull_request` (never `pull_request_target`) with `permissions: contents: read`, zero secrets, `persist-credentials: false`, and isolated worktree and target directories. |
| `gpui/test-support` leaks into production `srx-ui` | Keep `gpui-headless` separate from `gpui-native`; fail CI if `test-support` appears in `cargo tree --prefix none -p srx-ui --features gpui-native`. |
| `gpui/test-support` fails Linux build or `deny.toml` | Execute Phase 0 Step 1 spike first; fall back to an excluded `crates/srx-ui-harness` crate. |
| Inline `#[cfg(test)]` edits bypass `tests/*.rs` replay | Pair `tests/*.rs` replay with assertion-deletion checks and PR review until real gaps justify AST tools. |
| Headless Chromium flake or SwiftShader timeout | Use `--dump-dom` for static checks, per-run temporary profiles, RAII process-group cleanup, pinned SHA-256 Chrome-for-Testing, and bounded per-case timeouts. |
| Sanitizer flags fail on macOS, Windows, or MSVC | Gate `-fsanitize=undefined,address` by OS and compiler family inside `sn_diff.rs`; set `ASAN_OPTIONS=detect_leaks=0` where leak detection is unsupported. |

## Alternatives Considered

### Alternative A: Local Hash-Bound `session.yaml` Receipt Database

* **Pros:** Gives local feedback without a base worktree in CI.
* **Cons:** Autonomous agents can spoof local receipts with weak assertions or `git stash` tricks. Local hashes break under `git rebase`, `cargo fmt`, `srx-docgen sync`, and Refinery worktrees.
* **Reason for Rejection:** High maintenance and spoof risk; replaced by plain local `cargo test` plus stateless CI replay on `tests/*.rs`.

### Alternative B: Prose-Only TDD Rules in `.agents/doors/*`

* **Pros:** Zero code and zero CI runtime cost.
* **Cons:** `.agents/doors/fix.md` already requests failing tests first, yet stubbed desktop checks and four live `srx-ui` bugs pass every gate.
* **Reason for Rejection:** Prose alone does not catch tautological or skipped tests under automated edits.

### Alternative C: Mergeable `--visual-spike` Exemption on `main`

* **Pros:** Speeds up visual exploration inside pull requests.
* **Cons:** Automated agents pick exemption flags whenever a failing UI test is hard to write.
* **Reason for Rejection:** Breaks PR verification integrity; replaced by `spike/*` branches and draft PRs.

### Alternative D: Whole-Screen Reference PNG Diffs in `CiTier 1`

* **Pros:** Detects pixel changes across a full window.
* **Cons:** Font hinting, anti-aliasing, and driver updates cause chronic false failures across operating systems and inflate Git history.
* **Reason for Rejection:** Low signal and high churn in PR gates; replaced by structural invariants and primitive-only `.ppm` diffs.

### Alternative E: Node.js, Playwright, or `chromiumoxide` in `xtask`

* **Pros:** Reuses third-party browser automation packages.
* **Cons:** Violates zero-dependency `xtask` rules and `K-INV-15` bans on `tokio`, `hyper`, `reqwest`, and `native-tls`.
* **Reason for Rejection:** Incompatible with workspace dependency walls; replaced by one `std`-only runner in `crates/srx-xtask/src/cdp.rs`.

### Alternative F: Separate CDP Clients in `srx-xtask`, `pn-xtask`, and `sn-xtask`

* **Pros:** Keeps browser code inside each submodule.
* **Cons:** Triples maintenance cost (~1,500–2,100 lines total) for identical protocol logic.
* **Reason for Rejection:** Unnecessary duplication; one runner in `srx-xtask` drives `srx-web` and all three arcades.

### Alternative G: Full Real-PTY TUI Suite and Windows ConPTY in `CiTier 1`

* **Pros:** Exercises OS PTY behavior for every terminal test.
* **Cons:** Slow under CI contention and sensitive to Windows ConPTY EOF races.
* **Reason for Rejection:** High latency for grid logic covered by `TestBackend`; replaced by `TestBackend` plus 2–3 Unix PTY smoke tests.

### Alternative H: Unconditional 3-OS Matrix on Every Pull Request

* **Pros:** Runs every surface check on Linux, macOS, and Windows per PR.
* **Cons:** Exceeds the `< 5 min` PR budget and multiplies macOS runner cost. `sharbh/.github/workflows/ci.yml:29` already scopes private PRs to `ubuntu-latest`.
* **Reason for Rejection:** Exceeds PR time and cost limits; path-scoped Linux-first shards handle PRs.

## Non-Functional Requirements

* **Security and Privacy:**
  * Run `tdd-replay` only on `pull_request` with `permissions: contents: read`, zero secrets, and `persist-credentials: false`.
  * Preserve `srx-web` `DOCUMENT_CSP` (`script-src 'self' 'wasm-unsafe-eval'`) and static `0 B` JavaScript `script-src 'none'`.
  * Use `--remote-debugging-pipe` on Unix or `127.0.0.1:0` loopback on non-Unix, temporary profiles, and RAII kill-on-drop cleanup.
  * Preserve sole `Apache-2.0` (`ADR-0019`), `deny.toml`, `K-INV-15`, and zero-dependency `xtask` lint rules (`unsafe_code = "forbid"`, `unwrap_used` / `expect_used` = `"deny"`).
* **Performance and Latency:**
  * Target `<= 4 min` p95 per `CiTier 1` shard and `< 5 min` total PR wall-clock time across 20 consecutive runs.
  * Cap inline counterexamples at `< 20` lines.
* **Rollout and Rollback:**
  * Execute three phases:
    1. **Phase 0:** Confirm `gpui-headless` Linux build and `deny.toml`, freeze ADRs and specs, and fix the four live `srx-ui` bugs Red-First.
    2. **Phase 1:** Land surface oracles inside-out (`shulni` `sn_diff.rs`, then `prangri` hit-tests and `shulni.lock`, then `sharbh` `srx-tui` PTY smoke and `srx-xtask` browser runner).
    3. **Phase 2:** Enable `tdd-replay` with `TDD_GATE_MODE=warn`, update `.agents/doors/*`, and switch to `enforce` after 14 consecutive clean PR runs.
  * Rollback sets `TDD_GATE_MODE=warn` in workflow environment settings with zero code or schema revert.

---

## Additional Resources

* [Design Index](./README.md) — Sharbh technical design document index.
* [Parallel Workflows](./workflows.md) — Worktree and Refinery parallel execution rules.
* [Morph Design](./morph.md) — Adaptive fidelity design (`adr/0021-morph.md`).
* [Mesh Design](./mesh.md) — P2P compute and inference mesh design (`adr/0022-mesh.md`).
* [Verification Specification](../specs/verify.md) — Risk-tiered verification lanes and `VerificationEnvelope`.
* [Surfaces Specification](../specs/surfaces.md) — Surface contracts across desktop, TUI, web, and mobile.
* [Research Index](../research/README.md) — Verified academic literature catalog and 12 domain briefs.
* `crates/srx-ui/src/backend.rs:212-357,382-395`, `crates/srx-ui/src/gpui_app.rs`, `crates/srx-ui/src/gpui/input.rs`, `crates/srx-ui/src/gpui/palette.rs:95-108,614`, `crates/srx-ui/src/gpui/code.rs:90-99`.
* `crates/srx-tui/src/render.rs:695-724`, `crates/srx-web/src/security.rs:41`, `crates/srx-xtask/src/gui.rs:75,195-204`, `crates/srx-verify/src/lanes.rs:952-954`.
* `prangri/crates/pn-shell/src/workbench.rs`, `prangri/.github/workflows/ci.yml:69,75`, `shulni/crates/sn-xtask/src/sn_diff.rs`.

## Future Improvements

* **Deferred `CiTier 2` suite:** Hosted nightly software-GPU runners (Lavapipe, WARP, macOS offscreen), off-Git SHA-256 visual baseline storage, and signed maintainer hardware pre-release attestation in `crates/srx-xtask/src/release.rs`.
* **Cross-surface frame auditor:** Extract shared layout and focus checks only after `srx-ui` invariants run with zero false positives.
* **Replay build cache:** Evaluate `sccache` or copy-on-write `target/` seeding only if measured `CiTier 1` timings exceed budget.
* **Nightly mutation audits:** Wire `srx-verify::DeterministicMutationRunner` (`crates/srx-verify/src/lanes.rs:952-954`) into nightly runs.
* **Windows ConPTY and Prangri OS-leaf tests:** Add ConPTY smoke tests and live OS-window checks once `pn-platform` stabilizes.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

#### Phase 0 — Spec Freeze, `gpui-headless` Split, and Four `srx-ui` Fixes (`sharbh`)

##### 1. `adr/0023-tdd.md` (Create) and `adr/README.md` (Modify)

* **Scope:** Architecture Decision Record (ASD-STE100 Issue 9).
* **Changes:** Record the `gpui-headless` split, single `srx-xtask` browser runner, `sn_diff.rs` reuse, and stateless `tests/*.rs` CI Red-First gate. Note `design/morph.md` proposes `adr/0021-morph.md` and `design/mesh.md` proposes `adr/0022-mesh.md`. Register the ADR in `adr/README.md`.

##### 2. `specs/verify.md`, `specs/surfaces.md`, `principles/determinism.md`, `principles/toolkit.md`, `.srx/ste-glossary.toml` (Modify)

* **Scope:** Specifications, core principles (`P-04`, `P-12`), and glossary.
* **Changes:** Document stateless `tests/*.rs` Red-First rules, exact `srx-web` CSP expectations, `gpui-headless` vs. pixel backend boundaries, and register `CiTier`, `CdpOracle`, and `TddReplay`. Do not create `P-16`.

##### 3. `crates/srx-ui/Cargo.toml`, `crates/srx-ui/src/lib.rs`, `crates/srx-ui/src/gpui/mod.rs` (Modify)

* **Scope:** Crate manifest and feature gates.
* **Changes:** Add `gpui-headless = ["dep:gpui", "gpui/test-support"]`. Keep `gpui-native = ["dep:gpui", "dep:gpui_platform"]` unchanged. Gate `pub mod gpui;` and `pub mod gpui_app;` (`lib.rs:10-13`) on `#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]`. Update `gpui/mod.rs:1` doc comment. Add `proptest.workspace = true` to `[dev-dependencies]`. Fallback: excluded `crates/srx-ui-harness` crate if `deny.toml` flags `gpui/test-support`.

##### 4. `crates/srx-ui/src/gpui_app.rs` and `crates/srx-ui/src/gpui/input.rs` (Modify)

* **Scope:** Desktop view root and IME handler.
* **Changes:** Gate `gpui_platform` window runners (`run_native_window_with_fonts`) on `#[cfg(feature = "gpui-native")]`. Call `window.handle_input(...)` inside `SharbhDesktopView::render`. Replace `active_text_slice` / `active_text_slice_mut` with adapter methods for all 13 non-`None` `InputTarget` variants (`TextBuffer` rope for `EditorCanvas`, PTY write for `TerminalLive`). Cache `gpui::ShapedLine` and origin bounds during paint for `bounds_for_range` and `character_index_for_point`.

##### 5. `crates/srx-ui/src/gpui/palette.rs` and `crates/srx-ui/src/gpui/code.rs` (Modify)

* **Scope:** Modal and tab click handlers.
* **Changes:** Add `cx.stop_propagation()` inside `palette-card` (`palette.rs:108`), `settings-card` (`palette.rs:614`), and `code-tab-close-{rel}` (`code.rs:90-99`).

##### 6. `crates/srx-ui/tests/gpui_headless_e2e.rs` (Create)

* **Scope:** Headless GPUI integration and property tests.
* **Changes:** Add Red-First `VisualTestContext` tests for all four bugs, layout bounds, sibling overlap, `SafetyCapsuleCard` top-band non-occlusion, keyboard focus reachability, and `proptest` sweeps across viewports, DPI, font scales, 0/1/10k rows, and RTL/CJK/IME text.

#### Phase 1 — Surface Oracles Inside-Out (`shulni`, `prangri`, `sharbh`)

##### 7. `shulni/adr/0007-testing.md` (Create), `shulni/adr/README.md`, `shulni/specs/sn.md`, `shulni/.srx/ste-glossary.toml` (Modify)

* **Scope:** `SharbhDev/shulni` governance (`shulni/adr/0006-airgap-proximity.md` is already accepted).
* **Changes:** Add thin adoption ADR linked to `sharbh/adr/0023-tdd.md`, specify differential checks, and register terms. Keep `shulni/.srx/gates.yaml` (`18 + 7`) and `tasks.yaml` (`30`) unchanged.

##### 8. `shulni/crates/sn-xtask/src/sn_diff.rs` and `shulni/.github/workflows/ci.yml` (Modify)

* **Scope:** Existing differential runner (`2,658` lines) and `shulni` CI.
* **Changes:** Add SSA IR interpreter comparison where absent, target-triple and compiler tags, OS-gated `-fsanitize=undefined,address` (`ASAN_OPTIONS=detect_leaks=0` where unsupported; omitted on MSVC), `10 s` timeouts, and minimal `.sn` reproducers (`[T1:SHULNI]`). Keep `hook pre-tool` unchanged. Keep `sn-differential` job name inside `shulni` CI.

##### 9. `prangri/adr/0008-testing.md` (Create), `prangri/adr/README.md`, `prangri/specs/renderer.md`, `prangri/.srx/shulni.lock` (Create), `prangri/.srx/ste-glossary.toml` (Modify)

* **Scope:** `SharbhDev/prangri` governance and submodule pin.
* **Changes:** Add thin adoption ADR linked to `sharbh/adr/0023-tdd.md`, specify `OverlayDispatcher` hit-test invariants, create `shulni.lock` (`sha=<40-hex-sha>`), and register terms. Keep `prangri/.srx/gates.yaml` (`20 + 8`) unchanged.

##### 10. `prangri/crates/pn-shell/tests/hittest_and_overlay.rs` (Create) and `prangri/.github/workflows/ci.yml` (Modify)

* **Scope:** Pure-Rust `pn-*` hit-test suite and `prangri` CI.
* **Changes:** Add pointer hit-tests across `OverlayDispatcher`, scroll viewports, focus traversal, and IME checks (`pn-render::SoftwareCompositor`, `pn-diff`). Read `prangri/.srx/shulni.lock` instead of hardcoded `SHULNI_SHA` (`ci.yml:75`) and remove duplicate cache key (`ci.yml:69`).

##### 11. `crates/srx-tui/Cargo.toml` (Modify) and `crates/srx-tui/tests/grid_and_pty.rs` (Create)

* **Scope:** Terminal test dependencies and grid/PTY tests.
* **Changes:** Add `srx-pty` and `srx-pty-sys` to `[dev-dependencies]` (checked against `FORBIDDEN_TUI_CRATES` in `gui.rs:75`). Add `TestBackend` cell-grid assertions plus 2–3 Unix real-PTY `AlacrittyVtBackend` smoke tests with predicate waits, bounded timeouts, and process-group cleanup.

##### 12. `crates/srx-xtask/src/cdp.rs` (Create) and `crates/srx-xtask/src/{gui.rs,main.rs,lib.rs}` (Modify)

* **Scope:** Single `std`-only headless-browser smoke runner (`~500–700` lines) and `K-INV-15` check.
* **Changes:** Implement browser smoke checks for `srx-web` (`DOCUMENT_CSP` and static `0 B` JavaScript routes), `srx-arcade`, `pn-arcade`, and `sn-arcade`. Use `--dump-dom` or `--screenshot` for static routes, `--remote-debugging-pipe` on Unix or `127.0.0.1:0` on non-Unix, temporary profiles, RAII kill-on-drop, and `Input.dispatchMouseEvent` / `Input.dispatchKeyEvent`. Extend `gui.rs` to reject `test-support` in `cargo tree --prefix none -p srx-ui --features gpui-native`.

#### Phase 2 — Stateless CI Red-First Gate and Agent Doors (`sharbh`)

##### 13. `crates/srx-xtask/src/tdd.rs` (Create) and `crates/srx-xtask/src/{main.rs,lib.rs}` (Modify)

* **Scope:** Zero-dependency stateless CI Red-First checker (`std`-only, zero `srx-verify` linkage).
* **Changes:** Implement `cargo xtask tdd verify-range --base <sha>` scoped to `tests/*.rs`: doc exemptions, temporary `BASE_SHA + ΔT` worktree check, `Red-Compile: true` opt-in, `HEAD` pass check, net `assert*!` and `#[ignore]` checks, and `Refactor-Only: true` warning handling.

##### 14. `.agents/doors/{fix.md,ship.md,land.md}` (Modify)

* **Scope:** Canonical agent doors (`< MAX_DOOR_BYTES = 3500`).
* **Changes:** Add short imperative instructions for plain local `cargo test` Red-First workflow and PR `tdd-replay` compliance. Re-render with `cargo xtask flow agents render`.

##### 15. `.github/workflows/ci.yml` (Modify)

* **Scope:** Path-scoped `CiTier 1` shards and `pull_request` Red-First gate.
* **Changes:** Add `tdd-replay` (`pull_request` only, `permissions: contents: read`, zero secrets, `persist-credentials: false`, `TDD_GATE_MODE=warn` initially), `ui-headless-desktop`, `ui-tui-pty`, `ui-web-cdp`, `pn-surface`, and `sharbh-sn-differential`. Remove `continue-on-error: true` from `track-b-sn` (`ci.yml:415-416`) after 14 consecutive passing runs. Switch `TDD_GATE_MODE=enforce` after 14 clean PR runs.

### Verification Plan

* **Compilation and Dependency Isolation:**
  * Run `cargo check --workspace --offline`.
  * Run `cargo check -p srx-ui --features gpui-headless --offline`.
  * Confirm `test-support` is absent from `cargo tree --prefix none -p srx-ui --features gpui-native`.
  * Run `cargo build --manifest-path prangri/Cargo.toml --offline` and `cargo build --manifest-path shulni/Cargo.toml --offline`.
* **Unit, Integration, and Standalone Crate Tests:**
  * Run `cargo test -p srx-ui --features gpui-headless --offline`.
  * Run `cargo test -p srx-tui -p srx-web -p srx-verify --offline`.
  * Run `--manifest-path` tests for every excluded standalone crate:
    * `cargo test --manifest-path crates/srx-xtask/Cargo.toml --offline`
    * `cargo test --manifest-path crates/srx-arcade/Cargo.toml --offline`
    * `cargo test --manifest-path prangri/crates/pn-xtask/Cargo.toml --offline`
    * `cargo test --manifest-path prangri/crates/pn-arcade/Cargo.toml --offline`
    * `cargo test --manifest-path shulni/crates/sn-xtask/Cargo.toml --offline`
    * `cargo test --manifest-path shulni/crates/sn-arcade/Cargo.toml --offline`
  * Run `cargo test --manifest-path prangri/Cargo.toml -p pn-shell --offline` and `cargo test --manifest-path shulni/Cargo.toml -p srx-sn --offline`.
* **Static Analysis, License, and Policy Gates:**
  * Run `cargo fmt --check` and `cargo clippy --all-targets --offline -- -D warnings`.
  * Run `cargo deny check --config deny.toml --features srx-ui/gpui-headless`.
  * Run `cargo xtask gui wall`, `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask backlog check`, and `cargo xtask flow agents check`.
  * Run `docs check`, `agents check`, and `gates check` inside `prangri` and `shulni`.
* **End-to-End Smoke and Replay Gates:**
  * Run the `srx-xtask` browser smoke runner against `srx-web`, `srx-arcade`, `pn-arcade`, and `sn-arcade`.
  * Run `cargo xtask tdd verify-range --base origin/main` on one tautological test PR (must fail) and one real Phase 0 fix PR (must pass).
  * Confirm `CiTier 1` shards finish in `<= 4 min` p95 and `< 5 min` total across 20 consecutive runs.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) (*Investigating Test Overfitting on SWE-bench*) | `threat` | [agents](../research/agents.md) | Test overfitting motivates stateless CI Red-First replay (`BASE_SHA + ΔT` fails, `HEAD` passes) and assertion-deletion checks. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) (*Who Checks the Model Checkers: Hardened Testing of TLA+ Tools*) | `adopt` | [verification](../research/verification.md) | Differential oracle checks across independent implementations ground `sn_diff.rs` SSA IR vs. strict ISO C11 tests. |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) (*QuickCheck*) | `adopt` | [fuzzing](../research/fuzzing.md) | Property-based testing grounds `proptest` sweeps across viewports, DPI, font scales, and RTL/CJK/IME text. |
| [`2612.11350v1`](https://arxiv.org/abs/2612.11350v1) (*SWE-Fuzz: Coding Agents Are Autonomous Software Fuzzers*) | `baseline` | [fuzzing](../research/fuzzing.md) | Automated fuzz workflows inform structured counterexample reports for agent repair loops. |
| [`2612.00173v1`](https://arxiv.org/abs/2612.00173v1) (*TerminalWorld Multimodal: Agentic Terminal Use Is Visual*) | `baseline` | [terminal](../research/terminal.md) | Visual terminal layout motivates parsed cell-grid assertions (`TestBackend` and `AlacrittyVtBackend`) over empty smoke strings. |
| [`2608.03743v1`](https://arxiv.org/abs/2608.03743v1) (*Can LLMs Test Terminal User Interfaces?*) | `adopt` | [terminal](../research/terminal.md) | TUI test findings motivate `(row, col)` cell-grid counterexamples and live Unix PTY smoke tests. |
