# Feature Spec: Editor and Morphing UI

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srx-ui`, `srx-kit`, `srx-tui`, `srx-editor`, `srx-icons`, `srx-index`
* **ADRs:** [ADR-0001](../adr/0001-ui.md), [ADR-0004](../adr/0004-buffer.md)
* **References:** [Feature Matrix](./matrix.md) | [Feature Freeze](./freeze.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Zed](../dossiers/zed/README.md) | [RSCode](../dossiers/rscode/README.md) | [Rune](../dossiers/opencode-rune/README.md) | [Sublime Text](../dossiers/sublime-text/README.md) | [Neovim](../dossiers/neovim/README.md) | [LazyVim](../dossiers/lazyvim/README.md) | [Doom Emacs](../dossiers/doom-emacs/README.md)

Sharbh pairs an Electron-free GPU desktop client with a first-class SSH/CLI terminal client over one framed Unix-socket RPC.

---

## 1. Core Mechanisms

* **Dual client parity:** Run `gpui` (`Apache-2.0`) on macOS (Metal), Windows (DirectX), and Linux (Vulkan) at under `250 MB` base RSS. Keep `Ratatui` (`MIT`) as the SSH and CLI baseline on all three platforms at under `30 MB` RSS.
* **Software fallback:** Support Vulkan `lavapipe` on GPU-less Linux hosts. Direct headless SSH users to `Ratatui`.
* **Morphing interface:** Switch between `ThreadFirst` and `IdeFull` with `Cmd+Alt+M` / `Ctrl+Alt+M` (`SPC w m` Vim/Helix alias) without restarting sessions.
* **Adaptive Fidelity Morph:** `Workspace Morph` changes pane layout (`ThreadFirst <-> IdeFull`), while `Adaptive Fidelity Morph` (`F0`–`F4`, `Set Morph Level`, [morph.md](../design/morph.md)) scales visual fidelity independently.
* **Typed rope editor core:** Wrap `ropey 1.6.x` (`MIT`) inside `srx-editor` behind `TextBuffer` (per [ADR-0004](../adr/0004-buffer.md)). Enforce newtypes for `ByteOffset`, `CharOffset`, and `Utf16UnitOffset`, UAX #29 grapheme stepping, and ephemeral IME pre-edit overlays. Port audited `Apache-2.0` RSCode `diff`, native `tree-sitter` `TokenStore` (zero `wasmtime`), `search` matchers, and `srx-kit` `PartView`/keybinding/contextkey patterns with `NOTICE` attribution. Ban `onig` and `OFL-1.1` fonts.
* **Previews and diff review (`v0.1.0`):** Ship Markdown, Image, Code/Diff, and PDF metadata + system-viewer previews (visual PDF moves to `v0.2.0` `srx-webview`). Generalize `HashAnchoredAnnotation` across plans, Markdown specs, code diffs, and HTML previews.
* **Arbor-minimal default shell:** Start `ThreadFirst` with only the Worktree Rail, Active Thread/Terminal, and collapsed Diff Drawer. Reveal secondary panes only on demand.
* **Incremental language intelligence:** Maintain `Tree-sitter` ASTs, `SCIP` symbol indexes, a live JSON-RPC `2.0` LSP client (`FF-147`), a `16`-language registry (`FF-157`), and LRU-evicted `LSP` children (`400 MB–2 GB`) inside `srx-index`.
* **Zed Editor parity (`v0.1.0` `0H`, `FF-155`–`FF-159`):** Ship editable multibuffers, branching `UndoTree`, passive modelines, interactive `gpui` split-pane tabs, MRU switcher, Command Palette, and project-wide multibuffer find and replace. Keep all implementations clean-room `Apache-2.0` Rust with zero `GPL-3.0`/`AGPL-3.0` crates.
* **Sublime-Grade Editor Parity (`v0.1.0`, `FF-175`–`FF-178`):** Converge `srx-ui`, `srx-tui`, and `srx-web` on one headless `EditorSession` with zero `memmap2` or C `onig`. Read files above editable caps via `PagedBuffer` (`8 MiB` desktop / `2 MiB` TUI LRU). Add bounded `regex`, declarative macros, bookmarks, `KeymapPreset::Sublime`, and secret-free hot-exit. Import `.sublime-*` files passively while blocking `.sublime-build` and `SafetyCapsuleLock` overrides. Signal `srx edit -w` completion through a passed OS wait pipe (`0x00B0`–`0x00B2`). Keep `srx-mobile` on the frozen 8-symbol C-ABI with zero `srx-editor` linkage, and keep `srx-kit::tv` read-only.
* **Standardized iconography:** Embed `Lucide` (`ISC`), first-party Sharbh SVGs, and monochrome tray marks via `srx-icons` per [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md). Support BMP Unicode and strict ASCII fallbacks in `Ratatui`.
* **Accessibility:** Use built-in `gpui` `AccessKit` (`macos`, `unix`, `windows` UIA) with `0 ms` flush for focus and typing, and `10–15 Hz` coalescing for streams. Never encode status by color alone.

---

## 2. Keyboard-First and Modal Ergonomics

* **Modal grammar presets:** Ship native Vim (counts, registers, marks, macros, operators, motions, text objects, ex-commands) and Helix (selection-first) execution engines in `srx-editor` (`FF-156`). Omit legacy C and Elisp code.
* **Multi-cursor and `Goto Anything`:** Support simultaneous column, regex, and incremental-match edits. Pair fuzzy file, symbol (`@`), line (`:`), and command overlays across surfaces.
* **Leader HUD and screen jumps:** Keep `Ctrl+Space` for LSP completion. Use `Ctrl+K` / `Cmd+K` in `CUA` mode and `SPC` in `Vim`/`Helix` normal mode for the live `which-key` overlay.
* **Magit-class Git UI:** Stage single hunks or lines, run interactive rebase, and undo via reflog in `srx-vcs`. Require zero companion Git apps.
* **Universal artifact review (`Crit` / `Plannotator`):** Anchor batch inline comments onto plans, Markdown specs, diffs, and HTML previews with `[Approve & Execute]` and `[Send Comments]`.
* **Org-style Git outliner and runbooks:** Store plain-text Markdown, backlinks, tables, and executable blocks in `refs/sharbh/docs/*`. Sync via `loro` with zero `GPL-3.0` Elisp.
* **Declarative config and health checks:** Validate `.srx/` module flags, local tools, and sandbox health with `srx sync` and `srx doctor`.
* **Optional `syntect` fallback:** Use `Tree-sitter`, `SCIP`, and `LSP` first. Permit `MIT` Rust `syntect` for optional `.sublime-syntax` DFA grammar fallback.

---

## 3. Trade-offs and Mitigations

* **Missing `gpui` widgets:** Sharbh builds `srx-editor`, `srx-kit` headless models (`wasm32`-clean), and `A11ySubtreeBuilder` extensions explicitly so a future fork or `sharbh-gpu` swap stays local.
* **LSP child memory spikes:** The Resource Lease Broker evicts idle `LSP` children first under Linux PSI or macOS `memorystatus` pressure.
* **Typing lag regressions:** Enforce retained-mode region caching and automated render-count assertions on every major pane.

---

## 4. Verification Targets

* Track cold-start latency, idle RAM, and typing lag against `ADEMark` baselines (`<250 MB` GPU base, `<30 MB` TUI).
* Run `proptest` round-trips on `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` over emoji and multi-byte UTF-8 fixtures.
* Run `srx-drive` Sublime parity gates `VER-SURF-69`–`78` (`--release --features gpui-native`): `100,000`-file `Goto Anything` (`< 150 ms`), `120 MiB` pager LRU (`<= 8 MiB`), cold start (`< 100 ms`), warm open (`< 30 ms`), hot-exit secret omission, untrusted `.sublime-*` import guards, wait pipe EOF, Git allowlist, TUI bounds, Web CSP split, and frozen Mobile C-ABI.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Ropes ground immutable, logarithmic-edit text buffers in `srx-editor`. |
| [`10.1145/3359061.3361085`](https://doi.org/10.1145/3359061.3361085) | `adopt` | [editor](../research/editor.md) | Incremental GLR parsing keeps syntax trees responsive during edits. |
| [`2508.10074v2`](https://arxiv.org/abs/2508.10074v2) | `adopt` | [editor](../research/editor.md) | Next Edit Prediction guides inline multi-line completion UX. |
| [`10.1145/3380787.3393680`](https://doi.org/10.1145/3380787.3393680) | `baseline` | [editor](../research/editor.md) | Chronofold models contiguous edit-history storage for collaborative buffers. |
| [`10.1145/2642937.2642982`](https://doi.org/10.1145/2642937.2642982) | `adopt` | [editor](../research/editor.md) | GumTree grounds optional `tree-sitter` structural AST diffs for move-aware review. |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | `adopt` | [editor](../research/editor.md) | Build-system taxonomy structures dependency invalidation for incremental editor queries. |
| [`2607.25130v3`](https://arxiv.org/abs/2607.25130v3) | `validate` | [editor](../research/editor.md) | DECODE guides low-friction diff rejection and protects recent human edits. |
