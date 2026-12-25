# Sharbh Release Roadmap (`v0.1.0` to `v1.0.0`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Approved (ORCA-core Desktop + TUI + Mobile re-slice)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [architecture.md](./architecture.md) | [sharbh.md](./sharbh.md) | [INDEX.md](../dossiers/README.md) | [features/freeze.md](../features/freeze.md) | [features/plan.md](../features/plan.md) | [orca/README.md](../dossiers/orca/README.md) | [rscode/README.md](../dossiers/rscode/README.md) | [specs/README.md](../specs/README.md) | [adr/README.md](../adr/README.md) | [AGENTS.md](../AGENTS.md)

---

## 1. Release Principles

* **Version-tier rule:** Keep `VERSION` at `0.0.1` (optional `0.0.x`) for pre-ADE foundation and core runtime work (`0A`–`0C`). Start `0.1.0-alpha.1` only at Checkpoint `0D` (first usable Desktop + TUI ADE). Ship `0.1.0-rc.1` at `0E` and `0.1.0` GA at Checkpoint `0F`.
* **ORCA-core + Antigravity + RSCode + Zed + OpenCode + T3 Code parity + Mobile + Verify/Index first release:** `v0.1.0` ships a 3-OS (`macOS`, `Linux`, `Windows`) Desktop + TUI + Web + Mobile/Relay ADE with out-of-process browser, schedules, IDE modalities, verification, RSCode IDE parity, Zed Editor parity, OpenCode parity, and T3 Code control-plane parity (`38` crates).
* **Self-hosting gate:** Checkpoint `0C` (`19` crates) ships a complete 3-OS TUI + `srx-agent` + `srx-vcs` loop. Sharbh builds `0D` and `0E` inside Sharbh.
* **All twenty-nine ADRs accepted:** Keep `srxd`/`srx-pty` split, `gpui`, `loro`, SQLite FTS5, `ropey`, `alacritty_terminal`, `opencode-ai`, `0G` pure-Rust `srx-wasm`/`srx-wit` + `srx-ptc` `Code Mode` (`FF-039`, [ADR-0029](../adr/0029-ptc.md)) + `v0.4.0` `wasmtime` AOT (`ADR-0007`, `ADR-0015`), optional `nvx` microVM `Interop` (`ADR-0008`), `Sharbh Hub` (`ADR-0014`), blobs/airgap/proximity (`ADR-0016`–`ADR-0018`), sole `Apache-2.0` licensing (`ADR-0019`), and zero-entitlement commercial boundary (`ADR-0020`).
* **No premature runtime scaffolding:** `9` standalone repository-tooling packages (`crates/srx-xtask`, `crates/srx-docgen`, `crates/srx-font`, `crates/srx-track`, `crates/srx-flow`, `crates/srx-research`, `crates/srx-dossier`, `crates/srx-site`, `crates/srx-pitch`) and `3` non-tool excluded crates (`srx-pqc-sys`, `srx-arcade`, `srx-arcade-sys`) run outside the runtime Cargo workspace (`12` excluded first-party crates total, `--manifest-path crates/<name>/Cargo.toml`). Runtime `v0.1.0` crates (`srx-proto`..`srx-mobile`) start at Checkpoint `0A`.
* **Exact crate conservation:** All `44` crates and binaries from [architecture.md](./architecture.md) map across four minor releases (`38 + 3 + 0 + 3 = 44`).
* **Fail-closed safety floor:** `v0.1.0` ships zero silent downgrades, zero default Full Access, zero plaintext secrets, and zero auto-trusted repository configs.

---

## 2. Milestone Flow

```mermaid
flowchart LR
    V00["v0.0.1 (Design Hold)"] --> C0A["0.0.x (0A: Pre-ADE Foundation, 6 Crates)"]
    C0A --> C0B["0.0.x (0B: Pre-ADE Sandbox, PTY, Icons, 7 Crates)"]
    C0B --> C0C["0.0.x (0C: Pre-ADE Self-Host TUI/VCS/Agent, +6 = 19)"]
    C0C --> C0D["v0.1.0-alpha.1 (0D: First Usable Desktop + TUI ADE, +4 = 23)"]
    C0D --> C0E["v0.1.0-rc.1 (0E: Mobile + Relay, +2 = 25)"]
    C0E --> V01F["0F: Verify, Index, Browser (+6 = 31)"]
    V01F --> V01G["0G: Full RSCode IDE Parity (+3 = 34)"]
    V01G --> V01H["0H: Complete Zed Editor Parity (+2 = 36)"]
    V01H --> V01I["0I: OpenCode + Desktop + Mobile Parity (+2 = 38)"]
    V01I --> V01["v0.1.0 (0J: T3 Code Parity, +0 = 38)"]
    V01 --> V02["v0.2.0 (Design, Bots, Dream, +3 = 41)"]
    V02 --> V03["v0.3.0 (TV + Web Marketplace, +0 = 41)"]
    V03 --> V04["v0.4.0 (Computer, Cluster, Telemetry, +3 = 44)"]
    V04 --> V10["v1.0.0 (GA Soak, Fuzz, Full ORCA Parity Freeze)"]
```

---

## 3. Exact 44-Crate Partition (`38 + 3 + 0 + 3 = 44`)

| Release | Checkpoint | Count | Crates / Binaries | Platform Scope |
| :--- | :--- | ---: | :--- | :--- |
| **`v0.1.0`** | `0A` (`0.0.x` Pre-ADE Foundation) | 6 | `srx-proto`, `srx-proto-sys`, `srx-policy`, `srx-sys`, `srx-kernel`, `srx-store` | macOS + Linux + Windows |
| **`v0.1.0`** | `0B` (`0.0.x` Pre-ADE Foundation) | 7 | `srx-sandbox-sys`, `srx-sandbox` (`srx-proxy`, `srx-jail`), `srxd`, `srx-pty-sys`, `srx-pty`, `srx`, `srx-icons` | macOS + Linux + Windows (ConPTY + Job Objects) |
| **`v0.1.0`** | `0C` (`0.0.x` Pre-ADE Self-Host) | 6 | `srx-tui`, `srx-llm`, `srx-agent`, `srx-vcs`, `srx-mcp`, `srx-lint` | macOS + Linux + Windows |
| **`v0.1.0`** | `0D` (`0.1.0-alpha.1` Desktop ADE) | 4 | `srx-editor`, `srx-kit`, `srx-ui`, `srx-drive` (dev/CI only) | macOS + Linux + Windows (`WARP` CI) |
| **`v0.1.0`** | `0E` (`0.1.0-rc.1` Mobile + Relay) | 2 | `srx-relay`, `srx-mobile` (Universal Phone/Tablet/TV) | iOS/iPadOS + Android + `iroh` relay |
| **`v0.1.0`** | `0F` (`v0.1.0` Verify, Index, Browser) | 6 | `srx-index`, `srx-index-sys`, `srx-onnx`, `srx-verify`, `srx-oracle`, `srx-webview` | macOS + Linux + Windows |
| **`v0.1.0`** | `0G` (`v0.1.0` RSCode Full IDE Parity) | 3 | `srx-debug`, `srx-wasm`, `srx-wit` | macOS + Linux + Windows |
| **`v0.1.0`** | `0H` (`v0.1.0` Zed Editor Complete Parity) | 2 | `srx-collab`, `srx-remote` | macOS + Linux + Windows |
| **`v0.1.0`** | `0I` (`v0.1.0` OpenCode, Desktop, and Mobile Parity) | 2 | `srx-web`, `srx-voice` | macOS + Linux + Windows + Web + Mobile |
| **`v0.1.0`** | `0J` (`v0.1.0` T3 Code Control-Plane and Multi-Surface Parity) | 0 | `srx-web` promoted in `0I`; adds Thread Hub, checkpoints, `t3.json` import, device approval | Desktop + TUI + Web + Mobile/Relay |
| **`v0.2.0`** | Design, Bots and Dream | 3 | `srx-design`, `srx-bots`, `srx-dream` | macOS + Linux + Windows |
| **`v0.3.0`** | TV and Web Marketplace Parity | 0 | `srx-web` promoted to `v0.1.0` `0I`; retains `TV` and `Web` marketplace | Web DOM/Canvas2D + TV |
| **`v0.4.0`** | Computer, Cluster and Telemetry | 3 | `srx-computer`, `srx-cluster`, `srx-telemetry` | 3-OS AX + K8s + OTLP |
| **`v1.0.0`** | GA Graduation | 0 | All `44` crates frozen under `1.0` wire and DDL compatibility | All supported targets |

### 3.1 `v0.1.0` ORCA-Core Scope and Pragmatic Trims

* **Desktop workbench (`srx-ui`, `srx-kit`, `srx-editor`, `srx-icons`):** Split panes, file explorer, Jump Anywhere quick-open, declarative themes, and `AccessKit` (`10–15 Hz`).
* **Previews:** Pure-Rust Markdown (`pulldown-cmark`, rich WYSIWYG, LaTeX), CSV/TSV tabular preview, Image (`image` PNG/JPEG/WebP/SVG), Code/Diff/3-Way Merge previews, and out-of-process visual PDF via `srx-webview` (`v0.1.0` `0F`).
* **Full RSCode IDE parity (`0G`, pure Rust):** Adds undo/redo history, find/replace, folding, brackets, wrap, minimap, sticky scroll, snippets, and native JSON-RPC 2.0 LSP (`srx-index`). Also adds `EditorGrid`, Secondary Side Bar, Bottom Panel, Command Palette, GUI Settings/Keybindings, Tasks, multi-root workspaces, profiles, trust, and i18n. Wires `srx-debug` (DAP, disassembly, console), Test Explorer, Jupyter Notebooks, out-of-process `srx-webview` panels/Simple Browser, and `WASI 0.3` `srx-wasm`/`srx-wit` plugins. Keeps all `AGENTS.md` bans (zero Bun/Node `exthost`, zero C `onig`).
* **Sublime Text full-surface parity (`FF-175`–`FF-178`, [sublime.md](./sublime.md)):** Converges `srx-ui`, `srx-tui`, and `srx-web` on `EditorSession` with safe `PagedBuffer` (`8 MiB` desktop / `2 MiB` TUI LRU, zero `memmap2`). Adds `KeymapPreset::Sublime`, passive `.sublime-*` import, secret-free hot-exit, fast frame-0 probes (`< 100 ms` cold start), `srx edit -w` passed OS wait pipe (`0x00B0`–`0x00B2`), editor-free `srx-mobile` linkage over 8 frozen C-ABI symbols, and `srx-site` `/editor/` and `/migrate/sublime/` routes. Verified by `srx-drive` gates `VER-SURF-69`–`78`.
* **Worktrees and plain folders (`srx-vcs`):** APFS `clonefile`, Linux `FICLONE`, Windows Dev Drive ReFS `FSCTL_DUPLICATE_EXTENTS_TO_FILE`, and NTFS fallback with index stat patching. `PlainFolder` disables `TrustedRepoHead` permanently.
* **Unified orchestration (`srx-kernel`):** `Run` (`orchestration_runs`), `Task` (`dag_nodes`), `Dispatch` (`task_leases` with `nesting_depth <= 4`), FIFO `run_mailbox`, and atomic `decision_gates` (`first-wins`). Splits `Settled` (`NodeState`) from `WorkerLifecycle`.
* **Review and issue views:** `HashAnchoredAnnotation` sends inline diff comments back to agents. Adds Git commit/PR drafting, full GitHub views, and read-only Linear/Jira views tagged `TrustRank::UntrustedExternal`. Bidirectional webhook/bot sync ships in `v0.2.0` `srx-bots`.
* **Local automations and plugins:** `local_automations` table capped by `TaskUsdCap`, `CampaignUsdCap`, `AutonomyMode` (default `PairXp`), and `EgressTier` (`AirgapLocal`). Plugins ship as declarative themes, hybrid `SKILL.md` stubs, MCP manifests, and signed `WASI 0.3` plugins (`srx-wasm`/`srx-wit` promoted to `v0.1.0` `0G`).
* **Mobile and Relay (`srx-mobile`, `srx-relay`, Checkpoint `0E`):** `srx-relay` runs self-hosted `srx-relay serve` (`iroh-relay 1.4.2`) plus a lazy host-side `srx-relay bridge`. It starts only during active pairing (`0 MB` idle in `AirgapLocal`) and keeps `rustls` and `iroh` out of `srxd`. `srx-mobile` (`libsrx_mobile.{a,so}`) delivers QR pairing (`120 s` nonce), revocable Ed25519 device keys, and E2EE Noise/QUIC + blind-TLS port-443 fallback. It also ships optional APNs/FCM push, `MobileApprovalCard` (`U-11`) with biometric `ApprovalReceipt`, live chat/terminal steering, and diff review.
* **3-tier BYO CLI execution (`ByoExecutionTier`):** `NativeCedar` (`srx-agent` default), `ByoProxyInjected` (ephemeral nonce + loopback `*_BASE_URL` -> `ScopedReverseProxy`, badged `ToolGate: OsSandboxOnly`), and explicit opt-in `ByoOAuthEscrow`. Uses `FencedSessionPivot` (`stream-json`/`ACP v2` <-> `srx-pty --resume <id>`) and `hooks > OSC 7501` status.

### 3.2 RSCode (`Apache-2.0`) Reuse Allowlist and Ban List

| RSCode Source | Status | Target / Rule |
| :--- | :--- | :--- |
| `rscode/diff` (0 deps) | **Port** | `srx-editor::diff` behind `ropey` slices and `ADR-0004` typed offsets. |
| `rscode/treesitter` `TokenStore` | **Adapt** | Port 2-3 tree + `TextSource` over `ropey` with native compiled `tree-sitter` (zero `wasmtime`). |
| `rscode/search` matchers | **Port** | Behind `WorkspaceSearch` for `v0.1.0` Jump Anywhere and instant grep (`srx-index` ships `GraphCompleteness::Partial` at Checkpoint `0F`, then expands full semantic call graphs in `v0.2.0` `FF-017`). |
| `rscode/pixeldiff` | **Port** | Dev/CI visual regression helper inside `srx-drive` only. |
| `rscode/app` `PartView`/keybinding/contextkey | **Pattern** | Clean-room `RenderGuard`, `KeybindingResolver`, and `ContextKeyExpr` inside `srx-kit` over upstream `gpui`. |
| `rscode/files` encoding/atomic write | **Adapt** | Combine with clean-room `orca-sidecar` 50 ms Linux `inotify`/`eventfd` watcher and health canary. |
| `rscode/treesitter` WASM / `wasmtime` | **Banned** | Violates `ADR-0007` and breaks `wasm32` `srx-editor`. |
| `rscode/textmate` / C `onig` | **Banned** | C memory-safety risk; use native `tree-sitter` plus pure-Rust `syntect` (`fancy-regex`). |
| `rscode/gpui-fast` `OFL-1.1` fonts / `exthost` | **Banned** | `OFL-1.1` is outside `AGENTS.md` allowlist; zero Bun/VS Code `1.151.0` coupling. |
| `rscode/storage` / `rscode/config` precedence | **Banned** | Duplicates `srx-store` and violates tighten-only `ConfigLayer`. |
| `rscode/ghostty_vt` (Zig `0.17`) | **Default-Off** | Optional `--features ghostty-vt` (`ADR-0005`); default is pure-Rust `alacritty_terminal 0.26.x`. |

### 3.3 Cargo Decoupling and Isolation Walls

* **`srx-agent` trait seams:** Keep zero-dep `ToolProvider`, `RepoInspector`, `IssueTrackerProvider`, and `OnnxProvider` traits in `srx-agent`. Gate `onnx` and `ptc` behind default-off Cargo features.
* **No `srx-onnx` edge from `srx-agent`:** `srx-index` (`v0.1.0` `0F`), optional `srx-llm` classifiers, and `srx-voice` (`v0.1.0` `0I`) share the single `srx-onnx` pin (`ort = "=2.0.0-rc.15"`).
* **Separate `srx-sandbox` binary build:** Build `srx-proxy` and `srx-jail` with `--bins --features proxy,jail` apart from `srxd` to block `rustls`, `argon2`, `landlock`, and `seccompiler` leakage.
* **Separate `srx-webview` crate (`v0.1.0` `0F`):** Keep `libwebkit*`, `libgtk*`, and `WebView2` completely outside `srx-ui`.
* **`gix` `default-features = false`:** Lock `srx-vcs` to local object, ref, `reftable`, and index features with zero HTTP, TLS, or curl crates.

### 3.4 `v0.1.0` Safety and Ergonomics Floor

* **Edit rollback (`FileTurnCheckpoint`):** Save `CAS` pre-image backups in `srx-store`, render `LastTurnOnly` diffs, and keep `/undo [turn_id]` past the `10 s` `UndoToast`.
* **Autonomy caps:** Disable `DarkFactory` and `Ship` verdicts during `0A`–`0E`, capping interim outputs at `UnverifiedCandidate` or `Hold`. Enable `srx-verify`, `srx-oracle`, and `Ship` verdicts at `v0.1.0` GA (`0F`).
* **Protected-path write guard:** Enforce `Srx::Action::"WriteFile"` protection in `srx-policy` and `srxd` for `.srx/`, `Cargo.toml`, `deny.toml`, and `.github/workflows/`.
* **Shared secret matcher (`K-INV-12`, `V-TEST-38`):** Ship the linear-time matcher in `srx-policy` on Day 1 for `srx-sandbox`, `srx-agent`, `srx-store`, `srx-tui`, and `srx-ui`.
* **Budget and retry safety:** Reserve worst-case costs in `spend_reservations` before every `srx-llm` call. Cap HTTP `429`/`529` retries at `5` attempts and `120 s` wall time.
* **OS confinement transparency:** Record one-time `UserGlobal` acknowledgment for macOS `Seatbelt` and Windows Job Object/Restricted Token `EgressEnforcement::BestEffort`.

---

## 4. Milestone Exit Gates

### Checkpoint `0A` (`0.0.x` Pre-ADE Foundation — 6 Crates)

* `cargo test -p srx-proto-sys -p srx-proto -p srx-policy -p srx-sys -p srx-kernel -p srx-store` passes on macOS, Linux, and Windows.
* `cargo check --no-default-features -p srx-proto` passes with zero LLM, UI, SQLite, or K8s crates.
* `srx-proto` encodes all unit `#[repr(u8)]` enums with `serde_repr`, unifies `PackedCell`/`PackedViewportFrameV1`, and exports `OwnedIpcHandle`, `SocketOwnershipProbe`, `ConfigLayer::OrgMdm`, `AgentMode`, `TabRef`, `ToolOutputEnvelope`, `PushEventKind`, and `EncryptedPushBox`.
* `srx-kernel.db` creates all `46` `v0.1.0` tables at `PRAGMA user_version = 1` (including `orchestration_runs`, `run_mailbox`, `decision_gates`, `diff_annotations`, `local_automations`, `project_groups`, `multi_repo_projects`, `workspace_env_refs`, `activity_events`, `plan_exec_links`, and `task_leases.target_host_id`) and passes `KRN-FF-01..10`.
* `srx-audit.db` creates all `7` append-only hash-chained tables with abort triggers and RFC 8785 `JCS` golden vectors.
* `srx-policy` passes `WriteFile` protected-path denial tests and `K-INV-12` secret-matcher parity checks.

### Checkpoint `0B` (`0.0.x` Pre-ADE Foundation — 7 Crates, Cumulative 13)

* `srx-icons` ships as a zero-dependency leaf crate holding static tokens (`< 20 KiB`) and the headless `ThemeResolver` (zero filesystem I/O).

* `srxd` starts in `<150 ms` under `50 MB` idle RSS with zero `.srx/` files and zero Docker on macOS, Linux, and Windows.
* `srx-pty` stays under `15 MB` base RSS and survives `srxd` restart (`PTY-*` handover tests) across UDS and Windows Named Pipes (`FILE_FLAG_FIRST_PIPE_INSTANCE` + SDDL).
* Hardened Windows ConPTY passes CVE-2024-24576 `.cmd`/`.bat` rejection, nested `KILL_ON_JOB_CLOSE` reaping, and `QueryInformationJobObject` fenced writes.
* `cargo tree -p srxd --no-default-features` excludes `rustls`, `argon2`, `landlock`, `seccompiler`, `wasmtime`, and `openssl-sys`.
* Separate `srx-sandbox --bins --features proxy,jail` build passes SSRF, `ScopedReverseProxy`, `OptInLocalCaMitm`, and 3-OS confinement tests.
* `srx doctor` passes in a clean `HOME` on macOS, Linux, and Windows and prints `EgressEnforcement`.

### Checkpoint `0C` (`0.0.x` Pre-ADE Self-Hosting Milestone — +6 = 19 Crates)

* `srx-tui`, `srx-llm`, `srx-agent`, `srx-vcs`, `srx-mcp`, and `srx-lint` build and pass on macOS, Linux, and Windows.
* `ByoExecutionTier` (`NativeCedar`, `ByoProxyInjected`, opt-in `ByoOAuthEscrow`) and `FencedSessionPivot` (`hooks > OSC 7501` 2-minute fallback) pass tests.
* `srx-vcs` passes CoW worktree cloning (`clonefile`, `FICLONE`, Windows Dev Drive ReFS `FSCTL_DUPLICATE_EXTENTS_TO_FILE`, NTFS fallback) and `PlainFolder` config restriction.
* `V-LLM-01..08` and `V-AGT-01..07`, `10`, `12` pass. `cargo xtask package --target cli` bundles all `9` `v0.1.0` CLI binaries (`srx` unifies CLI and TUI).
* Sharbh builds and tests Checkpoints `0D` and `0E` inside Sharbh itself.

### Checkpoint `0D` (`v0.1.0-alpha.1` First Usable Desktop ADE — +4 = 23 Crates)

* `srx-editor`, `srx-kit`, `srx-ui`, and dev/CI `srx-drive` pass on macOS Metal, Linux Vulkan `lavapipe`, and automated `windows-latest` WARP CI.
* `srx-ui` stays `<= 250 MB` `VmRSS` (`<= 180 MiB` PSS) at `1440p` with `<= 5 MiB` leak slope per `1,000` frames and zero `libwebkit*`, `libgtk*`, `WebView2`, or `libssl*` linkage.
* `PTY-17` (`PackedViewportFrameV1` SHM via `SCM_RIGHTS` on Unix and `CreateFileMappingW` + `DuplicateHandle` on Windows) passes on all three operating systems.
* `HashAnchoredAnnotation` diff review, Git commit/PR drafting, full GitHub views, and read-only Linear/Jira `UntrustedExternal` views pass `VER-SURF-26..36`. Markdown/Image/PDF-metadata previews and declarative themes/`SKILL.md`/MCP manifests also pass.

### Checkpoint `0E` (`v0.1.0-rc.1` Mobile + Relay — +2 = 25 Crates)

* `srx-relay` (`serve` + lazy `bridge`) keeps `rustls` and `iroh` outside `cargo tree -p srxd --no-default-features`. It passes QR pairing (`120 s` nonce), blind-TLS port-443 SNI fallback, and optional APNs/FCM push tests.
* `libsrx_mobile.{a,so}` passes the 8-symbol `srx_mobile.h` C-ABI golden test (`Q6`), Android `16 KB` ELF check, `VER-SURF-13`, and `VER-SURF-24` (`MobileApprovalCard` `U-11` biometric `ApprovalReceipt`).
* `scripts/mobile.sh` and `scripts/relay.sh` pass build verification.

### `v0.1.0` Verify + Index + Antigravity (Checkpoint `0F` — +6 = 31 Crates)

* Ships `srx-index`, `srx-index-sys`, `srx-onnx` (`ort = "=2.0.0-rc.15"`), `srx-verify` (`cedar-policy-symcc` + `cvc5`), `srx-oracle`, and out-of-process `srx-webview` (vault domain auto-block + Add-to-Chat).
* `srx-verify` runs warm `VerifyLane::Lane0` in `<200 ms` (`<40 MB` idle RSS). `srx-index` scores `55/55` target on `adebench`.
* Ships full Antigravity ADE, IDE, and CLI parity (`FF-034`, `FF-095`–`FF-097`, `FF-137`–`FF-144`): `srx acp`, Tab Supercomplete/Jump/Import, `Cmd+I` inline command, code lenses, visual diff overlays, diagnostic auto-fix, ADE Chat Canvas, Aux Pane, searchable Settings, `/schedule`, plugins/hooks/sidecars, `/learn`, and plan-execute orchestrator with dynamic subagents.
* `cargo llvm-cov --branch` reaches `>= 75%` on `srx-proto`, `srx-policy`, `srx-kernel`, and `srx-store`. `cargo deny check licenses bans sources` passes.
* Verified `FF-132` to `FF-134` swarm work (`PlanProposalBatch` `0x0133`/`0x0137`, `inv-9b`, blind `/hyperplan`, offline `/map` `0x0800`, and live `srxd`/`srx`/`srx-tui`/`srx-ui` UDS IPC).
* Verified `FF-135` and `FF-136` pure-Rust guards and live UDS IPC (`SWARM_V1`, `0x0138`/`0x0139`, `--council` firewall, `Observer`, presets); `user_version = 2` stays staged for `v0.2.0`.
* Verified live `srx-agent` `work-wave` and `loop-tick` subprocess execution, `Bucket D` audit receipts, and `0x013A`/`0x013B` push streaming across `srxd`, `srx`, `srx-tui`, and `srx-ui`.

### `v0.1.0` RSCode Full IDE Parity GA (Checkpoint `0G` — +3 = 34 Crates)

* Ships `srx-debug` (DAP, disassembly, console), `srx-wasm`, and `srx-wit` (`WASI 0.3` signed plugins and read-only pure-Rust `srx-ptc` `Code Mode`, `FF-039`, [ADR-0029](../adr/0029-ptc.md)).
* Ships pure-Rust RSCode IDE parity (`FF-145`–`FF-154`): undo/redo, local history, find/replace, folding, brackets, wrap, minimap, sticky scroll, snippets, 3-way merge, SCM graph, and native JSON-RPC 2.0 LSP.
* Ships `EditorGrid`, Secondary Side Bar, Bottom Panel, Command Palette, GUI Settings/Keybindings, Tasks, multi-root workspaces, profiles, trust, i18n, one-way VS Code importers, Notebooks, and Test Explorer.
* Desktop packagers (`cargo xtask package`) bundle `15` `v0.1.0` runtime binaries at `0G` (`16` at `0I` with `srx-voice`; `17` in `v0.2.0` with `srx-bots`) and CLI archives (`V01_CLI_BINS`) ship `10` binaries including `srx-wasm` (`PASS3_CLI_CRATES = 7`). `srx` unifies CLI and TUI while `srx-tui` stays a library crate. This adds `srx-ui`, `srx-relay`, `srx-index`, `srx-verify`, `srx-oracle`, `srx-webview`, and `srx-wasm` while `srx-drive` stays excluded.
* Keeps zero `libwebkit*`, `libgtk*`, or `WebView2` linkage inside `srx-ui`, and keeps zero Bun/Node `exthost` or C `onig`.

### `v0.1.0` Zed Editor Complete Parity (Checkpoint `0H` — +2 = 36 Crates)

* Promotes `srx-collab` and `srx-remote` into `v0.1.0` alongside `0G`'s `srx-debug`, `srx-wasm`, and `srx-wit` (`FF-105`, `FF-110`, `FF-111`, `FF-113`, `FF-155`–`FF-166`).
* **Wave 1 (`t-zed-wave1-editor-lsp`):** Editable multibuffer, branching `UndoTree`, passive modelines, full Vim/Helix modal execution, `16`-language registry, live JSON-RPC `2.0` LSP client, split-pane tabs, MRU switcher, Command Palette, and interactive `gpui` editor canvas.
* **Wave 2 (`t-zed-wave2-tasks-git-ai`):** Tasks runner, Git gutter hunks/stash/blame, live edit prediction, inline assistant, Agent Panel parity, and Zed CLI flags.
* **Wave 3 (`t-zed-wave3-dap-remote-wasm`):** Live DAP UI, interactive REPL, SSH/WSL/DevContainer remote projects, and sandboxed `WASI 0.3` extensions.
* **Wave 4 (`t-zed-wave4-collab-polish`):** P2P `loro` CRDT editing, follow mode, channels, and `iroh`/`str0m` calls with zero Zed Cloud lock-in.
* Keeps Zed Cloud billing, telemetry, and `GPL-3.0`/`AGPL-3.0` crates excluded.

### `v0.1.0` OpenCode, Desktop, and Mobile Parity (Checkpoint `0I` — +2 = 38 Crates)

* Promotes `srx-web` and `srx-voice` into `v0.1.0` alongside `0H`'s `36` crates (`FF-032`, `FF-076`, `FF-078`, `FF-106`, `FF-107`, `FF-179`–`FF-186`).
* Desktop packagers bundle all `16` `v0.1.0` desktop runtime binaries (`+ srx-voice`; `17` in `v0.2.0` with `srx-bots`).
* Ships OpenCode RPCs (`0x0080..=0x0096`), `42`-provider (`43`-entry) catalog, built-in agent tools, StreamableHTTP MCP, CLI parity (zero `--yolo`), and TUI composer/pickers/`/btw` drawer.
* Ships zero-`unsafe` `srx-sys::desktop` shell, `OpenCodeDeskState` in `srx-ui`, strict-CSP zero-storage `srx-web` shell, E2EE push decrypt, and P-256 device-pinned approvals.
* Preserves the frozen 8-symbol `srx_mobile.h` C-ABI and keeps `srxd` free of `rustls`, `iroh`, `wasmtime`, `libwebkit*`, and `openssl-sys`.

### `v0.1.0` T3 Code Control-Plane and Multi-Surface Parity (Checkpoint `0J` — +0 = 38 Crates)

* Reuses `srx-web` (already promoted in `0I`) as a single-host control plane across Desktop, TUI, Web, Mobile, and CLI (`FF-106`, `FF-187`–`FF-194`).
* Adds lifecycle CLI (`srx up`, `srx serve`, `srx status --json`, `srx connect`) and env overrides (`SRX_HOST`, `SRX_PORT`, `SRX_PORT_OFFSET`, `SRX_INSTANCE`).
* Ships Multi-Agent Thread Hub (`0x00A0..=0x00A9`) with mid-thread provider/model swap, cross-agent handoff, and live prompt steering/queueing (`steer` / `queue`).
* Ships turn-by-turn Git checkpoints with `expected_tree_oid` guard and rollback, plus worktree commit, policy-gated push, and structured PR draft actions (`0x0027..=0x0029`).
* Ships fail-closed one-way `t3.json` importer (`runOnWorktreeCreate`, `runOnSettle`, `stopOnSettle`, loopback `previewUrl`), neutralizing auto-hooks on untrusted repositories.
* Ships default-on new-device approval gate (`CMD_PAIR_APPROVE`, `0x0055`) and BYO-subscription quota/cost telemetry.
* Keeps Electron, Node.js, unsandboxed auto-run hooks, and hosted `T3 Connect` relay defaults excluded.

### `v0.2.0` Design, Bots and Dream (+3 = 41 Crates)

* Ships `srx-design`, `srx-bots`, and `srx-dream` (`srx-webview` ships in `v0.1.0` `0F`).
* `srx-kernel.db` migrates forward from `user_version = 1` to `2` (`VACUUM INTO` backup kept through `10 s` boot gate).
* `srx-design` drives out-of-process `srx-webview` for Design Mode overlays (`FF-098`; `srx-ui` retains zero `libwebkit*`/`libgtk*`/`WebView2`).
* `srx-bots` ships pure-Rust self-hosted webhooks, `SOUL.md`/`MEMORY.md` with trust ranking (`UserGlobal`/`RepoUnverified`/`ToolOutput`), and Slack/Linear/GitHub bridges.
* Desktop packagers expand to `17` runtime binaries (`+ srx-bots`). Branch coverage reaches `>= 85%` on core crates.

### `v0.3.0` TV and Web Marketplace Parity (+0 = 41 Crates)

* Retains `srx-web` (promoted to `v0.1.0` `0I`) with DOM + `Canvas2D` + direct `web-sys` WebGPU `GlyphGrid` (`<= 2.0 MiB` gzip) and adds live read-only marketplace browse (`FF-174`).
* `srx-kernel.db` migrates forward from `user_version = 2` to `3`.
* `BEP 14` stays disabled in `AirgapLocal`. `VER-SURF-01..52` passes at `390`, `768`, and `1440 px` plus TV focus checks (`srx-kit::{breakpoints,tv}`, `srx-ui --kiosk-tv`, `srx-web?mode=tv`).

### `v0.4.0` Computer Use, Cluster and Telemetry (+3 = 44 Crates)

* Ships `srx-computer` (pure-Rust AX/UIAutomation/AT-SPI + emulator pane), `srx-cluster` (`K8sJobTarget`), and `srx-telemetry` (`srx-remote` moved to `v0.1.0` `0H`; `srx-voice` moved to `v0.1.0` `0I`).
* Also ships blind mailboxes (`mls-rs 0.58`), `/teleport`, and `srx-av-livekit`.
* `srx-kernel.db` migrates forward from `user_version = 3` to `4`.
* `cargo tree` verifies zero `kube`, `k8s-openapi`, `async-nats`, or `spiffe` outside `srx-cluster`.
* `TC-01..25`, `V-DRM-01..02`, and `V-DBG-01..03` pass. `ADE-bench` and `ADEMark` run in non-blocking scheduled CI.

### `v1.0.0` General Availability Graduation

* Wire protocol `1.0` and all primary SQLite schemas (`srx-kernel.db`, `srx-audit.db`, `srx-index.db`, `srx-oracle.db`, `srx-collab.db`) freeze with documented deprecation windows; rebuildable caches (`srx-verify.db`, `srx-advisory.db`) remain drop-and-rebuild.
* `cargo fuzz run` completes `10M` runs each on `frame_codec`, `osc_parser`, `policy_eval`, and `cas_ref`.
* `cargo +nightly miri test` passes on pure logic and mocked FFI suites.
* `72 h` soak test runs across `srxd`, `srx-pty`, `srx-agent`, and `srx-collab` with zero RSS leaks or hash-chain breaks.
* `cargo-about`, CycloneDX `1.6` SBOM, and `sigstore` attestations sign every release artifact.

---

## 5. Pre-Kickoff Freeze Checklist

Complete these items in the kickoff PR (`0.0.x` Pre-ADE Foundation):

### 5.1 Wire Protocol, Cross-Platform IPC, and Storage Freeze

* **Explicit `u8` enum codecs:** Derive `serde_repr` on every unit `#[repr(u8)]` enum in `srx-proto`.
* **Unified `PackedViewportFrameV1`:** Single canonical `#[repr(C)]` `PackedCell` and `PackedViewportFrameV1` in `srx-proto`, re-exported by `srx-pty`.
* **Cross-platform IPC traits:** Use `srx_proto::OwnedIpcHandle` and `SocketOwnershipProbe` instead of Unix `OwnedFd` or `OwnedDirRef { dev, ino }`.
* **Windows SHM and Named Pipes:** Freeze `FILE_FLAG_FIRST_PIPE_INSTANCE`, owner-only SDDL DACL (`REJECT_REMOTE_CLIENTS`), and `CreateFileMappingW` + `DuplicateHandle(FILE_MAP_READ)` contract.
* **Partitioned `kind: u16` ranges and `Reject`:** Reserve ranges per crate family; encode `Reject { code: u16, detail: String }` and `RpcEnvelope.ext_bytes` TLV (`0x01` `must_understand`).
* **Frozen `7`-table `srx-audit.db`:** Lock RFC 8785 `JCS` golden vectors. Do not run `ALTER TABLE` on `srx-audit.db`.
* **Versioned `srx-kernel.db`:** Forward-only migrations `user_version = 1..4` with downgrade refusal (`user_version > BINARY_MAX`).
* **`gix` minimalism:** Set `default-features = false` on `gix` inside `srx-vcs` so zero HTTP/TLS crates enter `srx-vcs`.

### 5.2 License and `cargo-deny` Freeze

* **`Q5` (`Unicode-3.0`) closed:** Add crate-scoped `[[licenses.exceptions]]` in `deny.toml` for transitive data-table crates and keep notice text in `NOTICE`. Never add `Unicode-3.0` to global `allow`.
* **`ring` clarification:** Add `[[licenses.clarify]]` plus a scoped exception for `ring` (`ISC AND MIT AND OpenSSL`). Ban `openssl-sys`, `onig`, `mupdf`, `espeak-ng`, and `OFL-1.1` bundled fonts.
* **`webpki-roots` floor:** Ban `webpki-roots < 0.26` (`MPL-2.0`). Set `default-features = false` on `opencode-ai`, `reqwest`, and `tokio-tungstenite`.

### 5.3 Open Question Triggers (`Q2`–`Q4`, `Q6`–`Q7`)

* **`Q2` (`gpui` pin):** Pin exact upstream `gpui` SHA in `Cargo.lock` if SemVer breaks ([adr/0001-ui.md](../adr/0001-ui.md)).
* **`Q3` (macOS/Windows sandbox):** Default native Xcode/Metal and Windows desktop jobs to `BestEffort` with one-time `UserGlobal` acknowledgment; route untrusted jobs to `Tier1MicroVm` (`Strict`).
* **`Q4` (prebuilt C-ABI archives):** Unify optional `libghostty-vt`, `libonnxruntime`, and `cvc5` (`BSD-3-Clause`, external `Interop` binary for `cedar-policy-symcc`) under one SHA-256 and `sigstore` manifest.
* **`Q6` (`srx-mobile` C ABI):** Limit `libsrx_mobile.{a,so}` to coarse `postcard` frames plus `srx_abi_version() -> u32` in `v0.1.0` (`0E`).
* **`Q7` (`16 GB` local weights):** Enforce mutually exclusive `ResourceLeaseBroker` slots inside `srx-llm`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Microkernel minimality justifies keeping `srxd` small with disposable workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` anchors staged policy enforcement across `v0.1.0` to `v1.0.0` milestones. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker proves lightweight microVM isolation works for untrusted roadmap tiers. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | Eg-walker underpins `loro` sync planning for collaborative roadmap phases. |
