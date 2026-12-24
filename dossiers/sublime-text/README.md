# Sublime Text

* **Category:** Track 3 — Code Editors and Full IDEs
* **Source / Distribution:** [Sublime Text](https://www.sublimetext.com) *(open-source LSP plugin cited in Primary Sources)*
* **Access & License:** **Proprietary** (paid license per three-year upgrade cycle; companion Git client Sublime Merge sold separately)
* **Language / Stack:** **C++** core, OpenGL/Metal GPU renderer, `.sublime-syntax` DFA grammar engine, embedded Python 3.8 plugin API (`sublimelsp/LSP` and community ACP plugins)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Sublime Text**
<!-- srx:research:start -->
* **Verified Snapshot:** source `sublimetext.com` | license `Proprietary` (paid 3-year cycle; companion `sublimelsp/LSP` is `MIT`) | verified `2026-12-21` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `subl` launcher opens files, folders, diffs, and wait-mode editor prompts from terminals. |
| **TUI** | None | No headless terminal UI ships; SSH editing relies on external sync or forwarders. |
| **Desktop GUI** | Full | Native GPU-accelerated C++ desktop editor across macOS, Windows, and Linux. |
| **IDE** | Partial | Adds IDE-class diagnostics and completion via `sublimelsp/LSP` and community ACP packages. |
| **Web** | None | Desktop-only binary ships. |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sub-100 ms cold start:** Launches in `<100 ms` with roughly `30-80 MB` idle RAM, outperforming Electron editors by an order of magnitude.
* **`.sublime-syntax` DFA grammars:** Compiles syntax rules into non-backtracking deterministic finite automata to prevent regex catastrophic backtracking.
* **Community ACP integration:** Third-party Package Control ACP packages attach `Claude Code`, `Junie CLI`, and `OpenRouter` tools with `@` file completion.
* **Instant session snapshots:** Hot-exits and restores unsaved buffers and tabs immediately across restarts.

---

## Core Concepts & Technical Mechanisms

* **Multi-cursor & multi-selection editing:** Applies simultaneous column, regex, and incremental-match edits across disjoint buffer spans.
* **`Goto Anything` + Command Palette:** Combines fuzzy file open, symbol jump (`@`), line jump (`:`), and commands inside one keyboard overlay.
* **Large-file fluency:** Streams and scrolls multi-hundred-megabyte logs and source files without stalling the `UI` thread.
* **`.sublime-syntax` DFA grammars:** Compiles non-backtracking `DFA` highlighters that stay fast on minified or generated files.
* **Native GPU text rendering:** Draws glyphs and scrolling via `OpenGL` / `Metal` in `C++` with `<100 ms` cold starts.
* **Hot-exit session snapshots:** Persists unsaved buffers and tabs across restarts inside compact local state files.
* **Embedded `Python 3.8` plugin host:** Runs `Package Control` extensions including `sublimelsp/LSP` and community `ACP` bridges.
* **Terminal launcher (`subl`):** Supports `CLI` directory open, side-by-side `diff`, and wait-mode commit editing.
* **Companion Git client split:** Moves full staging, blame, and merge conflict UI into paid companion `Sublime Merge`.
* **Desktop-only architecture:** Omits headless `SSH` `TUI`, web client, mobile/tablet apps, and persistent agent `PTY` daemons.

```mermaid
flowchart LR
    Key["Keyboard / Multi-Cursor Input"] --> Core["Sublime C++ Core (Proprietary)"]
    Core --> Dfa[".sublime-syntax DFA Highlighting"]
    Core --> Gpu["OpenGL / Metal GPU Renderer"]
    Core --> Py["Embedded Python 3.8 Plugin Host (Unsandboxed)"]
    Py --> Lsp["sublimelsp/LSP + Community ACP Plugins"]
```

---

## Release Notes and Feature Evolution

| Release / Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`ST4` native GPU era** | Added `OpenGL`/`Metal` acceleration, updated `.sublime-syntax`, and improved LSP hooks. | Kept the `<100 ms` / `30-80 MB` idle bar ahead of Electron editors. |
| **Community `sublimelsp/LSP` & `ACP`** | Added diagnostics, completion, and external agent hooks via Package Control. | Extended a fast text editor toward partial IDE/agent workflows. |
| **Upgrade cycle model** | Maintained paid three-year upgrade cycles with `Sublime Merge` sold separately. | Splits core editor and Git ergonomics across two commercial products. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact / Key | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `subl` wait / diff flags | CLI | Launches files, diffs, or blocking commit editor prompts from shell. |
| `.sublime-syntax` | Language pack | Defines non-backtracking DFA syntax grammars (reusable via `MIT` `syntect`). |
| `Goto Anything` (`@` / `:`) | Editor overlay | Jumps to files, symbols, or line numbers with fuzzy matching. |
| `Package Control` (`LSP` / `ACP`) | Plugin host | Loads unsandboxed `Python 3.8` extensions under host user privileges. |

---

## Developer Workflow Analysis

1. **Launch instantaneously:** Operator opens a repo with `subl .` in `<100 ms` and `~30-80 MB` idle RAM.
2. **Navigate with `Goto Anything`:** Developer jumps straight to files, symbols (`@`), or lines (`:`) from the keyboard.
3. **Edit with multi-cursor:** User applies column, regex, or incremental-match edits across disjoint buffer spans.
4. **Add IDE/agent plugins:** User installs `sublimelsp/LSP` and community `ACP` packages through `Python 3.8` Package Control.
5. **Switch apps for Git:** Developer opens separate paid `Sublime Merge` for staging, blame, and conflict resolution.

---

## Empirical Metrics and Benchmarks

* **Cold-start & idle RAM baseline:** `<100 ms` startup and `~30-80 MB` idle RAM on standard desktop hardware (varies by plugins; `Unmeasured` inside Sharbh CI).
* **Large-file scaling:** Smoothly scrolls multi-hundred-megabyte logs vs. Electron DOM editors (`Unmeasured` vs. `srx-editor` `ropey`).
* **Upgrade license cycle:** Paid three-year cycle for Sublime Text; `Sublime Merge` sold separately (`Undisclosed` team volume pricing).

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed `Python 3.8` plugins:** Third-party Package Control extensions execute with full host user privileges and GIL limits, lacking `WASI 0.3` isolation.
* **Closed proprietary core:** Blocks source auditing, custom security patches, and `MIT` redistribution.
* **Missing agentic security plane:** Lacks `Cedar` policies, OS sandboxing (`Landlock`/`seccomp`/Seatbelt), `TrustRank` taint tags, and `srx-oracle` holdouts.
* **Split Git UX:** Forces purchasing and switching to a separate `Sublime Merge` binary for full staging and conflict resolution.
* **CVE record:** No verified public CVE advisory appeared in this snapshot (`Undisclosed` due to closed source).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | `<100 ms` cold start and `30-80 MB` RAM bar; multi-cursor speed; non-backtracking `.sublime-syntax` DFA grammars; cross-OS native GPU rendering. |
| **Weaknesses** | Closed proprietary core; paid split with `Sublime Merge`; unsandboxed `Python 3.8` plugins; no `SSH` TUI, web, mobile, or persistent `PTY` daemon. |
| **Opportunities** | Developers prize instant startup, large-file fluency, and keyboard-first overlays inside modern agentic ADEs. |
| **Threats** | Open-source pure-Rust GPU editors (`srx-editor` + `gpui` atop `ropey`) match native speed while adding `WASI 0.3` plugins, built-in Git, and 6-surface attach. |

### Strategic Takeaways

* Match Sublime Text's `<100 ms` startup, `ropey` large-file fluency, multi-cursor transactions, and `Goto Anything` overlays in `srx-editor`.
* Replace unsandboxed `Python 3.8` plugins and proprietary C++ with `WASI 0.3` extensions and unified `MIT` Git/PTY integration.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Sublime Text (`ST4`)** | Proprietary `C++` + `Python 3.8` | `<100 ms` start, `30-80 MB` RAM; offline desktop | Paid 3-year cycle + separate `Sublime Merge` license |
| **Electron IDEs** | Mixed OSS/proprietary JS | Higher RAM & slower startup vs. native GPU | Plugin/cloud lock-in and heavy idle footprint |
| **Sharbh (`srx-editor` + `gpui`)** | Pure-Rust **`MIT`** 6-surface ADE | Native GPU + `ropey` + `srxd` (`<50 MB`); full `Airgap-Local` | Zero license cost; built-in Git, `PTY`, and `WASI 0.3` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Speed-focused developer** | Open huge files and edit with multi-cursor at zero lag. | Low switching cost once `srx-editor` matches `Goto Anything` and multi-cursor keymaps. |
| **Remote / SSH engineer** | Keep the same editor and agent sessions alive over SSH. | Strong pull away from desktop-only ST4 toward `srxd` + SSH `Ratatui` attach. |
| **Security-minded team** | Run syntax/LSP extensions safely without full host Python privileges. | High churn away from unsandboxed `Python 3.8` plugins to `WASI 0.3` sandboxes. |

---

## STRIDE Threat Model

| Threat | Mechanism in Sublime Text | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Community `ACP` packages handle external auth outside an OS policy gate. | Authenticate `ACP` and `MCP` channels via `srxd` + `SO_PEERCRED`. |
| **Tampering** | Unsandboxed `Python 3.8` plugins can rewrite arbitrary workspace files. | Isolate extensions inside `wasmtime` (`WASI 0.3`) with fuel/memory caps. |
| **Repudiation** | Multi-cursor and plugin edits lack `ChangeId` task attestations. | Record agent-driven edits with `ChangeId` and `HolisticCheckpoint`. |
| **Information Disclosure** | Third-party Package Control code reads host `~/.ssh` or env secrets. | Deny filesystem/env access outside capability-granted `WASI` / `Cedar` scopes. |
| **Denial of Service** | Blocking plugins stall the shared `Python 3.8` GIL host. | Run plugins in isolated `WASI` instances and crash-isolated `srx-pty` daemons. |
| **Elevation of Privilege** | Compromised Package Control plugin inherits full host user rights. | Confine extensions via `srx-wasm` + `srx-sandbox` default-deny rules. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Malicious plugin reads host secrets** | Critical | Medium | Sandbox audit | Replace `Python 3.8` host with capability-bounded `WASI 0.3`. |
| **Backtracking regex freezes highlighter** | Medium | Low | Frame-time spike | Use `tree-sitter` first plus non-backtracking `syntect` DFA fallback. |
| **UI crash loses running agent shell** | High | Medium | Daemon reconnect | Detach long-running agent processes inside `srx-pty` / `srxd`. |
| **Large-file open stalls editor thread** | Medium | Medium | Latency probe | Stream chunks using `MIT` `ropey` piece-table buffers in `srx-editor`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Speed-focused systems developers, large-log analysts, and polyglot programmers who reject sluggish Electron editors. |
| **Positioning & Messaging** | Owns native C++ GPU performance (`<100 ms` cold start, `30-80 MB` idle RAM), multi-cursor precision, `.sublime-syntax` `DFA` speed, and `Goto Anything`. |
| **Distribution & Acquisition Channels** | Direct cross-OS desktop downloads at `sublimetext.com`, `subl` CLI launcher, and community `Package Control` (`sublimelsp/LSP` `MIT` and third-party `ACP` plugins). |
| **Pricing, Packaging & Monetization** | Proprietary commercial desktop license on a paid three-year upgrade cycle with companion Git client *Sublime Merge* sold separately (`Undisclosed` team volume pricing). |
| **Sales Motion & Adoption Loop** | Unlimited un-nagging or evaluation desktop installs drive individual developer purchases and separate *Sublime Merge* cross-sells. |
| **Ecosystem, Partnerships & Moats** | Loyal keyboard-first developer base, fast `.sublime-syntax` grammar ecosystem, and `Package Control` extensions built in `Python 3.8`. |
| **Retention, Expansion & Risks** | Closed source, split Git billing, unsandboxed `Python 3.8` GIL plugins, and zero headless `SSH` `TUI`, Web, Mobile, Tablet, or persistent `PTY` daemon erode modern agentic fit. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Sublime Text users who refuse Electron bloat yet need built-in `Git` staging, `WASI 0.3` plugin isolation, and persistent `SSH` `TUI` attach without split *Sublime Merge* licenses.
* **Concrete migration and proof-of-value:** Match `<100 ms` GPU speed in pure-Rust `MIT` `srx-editor` + `gpui` atop `ropey` (`FF-EDT-001`, `ADR-0001`, `ADR-0004`), and reuse `.sublime-syntax` grammars via `MIT` `syntect` fallback behind `tree-sitter`. Upgrade `Python 3.8` extensions to capability-bounded `srx-wasm` (`WASI 0.3`) plus `srx-pty` daemons (`ADR-0002`, `ADR-0003`, `ADR-0005`, `ADR-0006`, `ADR-0007`, `ADR-0008`).
* **Counter-messaging:** Keep native desktop speed and `Goto Anything` fluency under a single `MIT` six-surface ADE with zero closed C++ core or split upgrade taxes.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Sets the native GPU speed bar (`<100 ms` startup, `30-80 MB` RAM, fast multi-cursor editing).
* Crisp fuzzy navigation (`Goto Anything`) and reliable non-backtracking `.sublime-syntax` highlighting.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-editor` + `gpui` (`FF-175`, `FF-176`):** Sharbh implements converged `EditorSession`, safe `PagedBuffer` (`8 MiB` desktop / `2 MiB` TUI LRU, zero `memmap2`), bounded `regex`, declarative macros, bookmarks, `KeymapPreset::Sublime`, secret-free hot-exit, and `detect_host_probes_fast()` for `< 100 ms` frame-0 cold start across macOS, Windows, and Linux (`ADR-0001`, `ADR-0004`).
* **Six-surface parity (`FF-177`, `FF-178`):** Sharbh ships `srx-ui` (GPUI), `srx-tui` (zero C `tree-sitter`, `>= 100`-col split, KKP, `50 ms` ESC), `srx-web` (`wasm32` island, CSP split, zero browser storage), `srx-mobile` (frozen 8-symbol C-ABI, zero `srx-editor` linkage), `srx edit -w` (passed OS wait pipe `0x00B0`–`0x00B2`), read-only `srx-kit::tv`, and `0 B JS` `srx-site` routes `/editor/` and `/migrate/sublime/`.
* **Passive migration + `WASI 0.3` extensions:** `srx import sublime` parses `.sublime-keymap`, `.sublime-project`, and `.sublime-macro` passively while blocking `.sublime-build`, unsafe paths, and `SafetyCapsuleLock` overrides. Capability-bounded `WASI 0.3` plugins replace unsandboxed Python `3.8` plugins.
* **Built-in Git + verification (`VER-SURF-69`–`78`):** Unifies editor, persistent `srx-pty` mux, Magit-class staging, `Cedar` policy, and P2P collaboration under `Apache-2.0` (`ADR-0019`), verified by `srx-drive` gates `VER-SURF-69`–`78` ([sublime.md](../../design/sublime.md)).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on closed-source proprietary licensing or split paid upgrade cycles for core Git staging.
* Never ship unsandboxed `Python 3.8` GIL plugins lacking `WASI 0.3` capability boundaries.
* Never restrict fast native editing to desktop GUI only without TUI or remote attach.

---

## Primary Sources

* [Sublime Text Official Site](https://www.sublimetext.com)
* [sublimelsp/LSP Package Repository](https://github.com/sublimelsp/LSP)
* [Package Control: ACP Client Packages](https://packagecontrol.io)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)

---

## Cross-References

* [Editor Feature Spec](../../features/editor.md)
* [Feature Matrix](../../features/matrix.md)
* [ADR-0001: GPU UI Framework](../../adr/0001-ui.md)
* [ADR-0004: Text Buffer Line](../../adr/0004-buffer.md)
* [Design Directory Index](../README.md)
