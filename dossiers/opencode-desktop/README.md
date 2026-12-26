# OpenCode Desktop (`anomalyco/opencode`, `packages/desktop/`)

* **Category:** Track 3 — Code Editors & Full IDEs (native GPU agent desktop shell)
* **Source / Distribution:** [anomalyco/opencode](https://github.com/anomalyco/opencode) *(also mirrored as `anomalyco/opencode-rune`)*
* **Access & License:** Open-source, **MIT** (`packages/desktop/Cargo.toml:85`, `opencode/LICENSE`)
* **Language / Stack:** Rust Edition `2024`, Cargo resolver `3`, **76 workspace members** built on `anomalyco/rune` (`rev = a1fcfba7c6ba27e0c1a80031b95933a3f01cef46`), `rune-psychoscript` JS plugins, `libghostty-vt` terminal, CEF sidecar (`apps/browser-engine`), BetterOffice sidecar (`apps/office-engine`), `wasm32`/WebGPU web build (`apps/web`), Windows thin-launcher DLL split (`apps/desktop-thin` + `apps/desktop-library`)
* **Sharbh Verdict:** **Supersede** (native pure-Rust modular ADE shell with full testing, OS sandboxing, LSP/DAP, collaboration, and zero TypeScript server dependency)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/opencode` | SPDX `MIT` | release `v2.6.6` | stars `234,930` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Thin launcher flags and dev/plugin hot-reload flags; core agent loop lives in the TS/Bun server. |
| **TUI** | None | Separate OpenCode TUI exists; Desktop is the GPU shell. |
| **Desktop GUI** | Native | 76-member Rust Rune app replacing Electron/SolidJS across macOS, Linux, and Windows. |
| **IDE** | Partial | Embeds `opencode-code-view` diffs, `libghostty-vt`, and review surfaces without full LSP/DAP IDE tooling. |
| **Web** | Native | `apps/web` compiles `opencode-desktop` lib to `wasm32` / WebGPU sharing zero duplicate feature deps. |
| **Mobile** | Indirect | Pairs via `plugins/pairing/init.js` (`opentunnel`) and mirrors pin order with `opencode-mobile/ios`. |
| **Tablet** | Partial | Supports `narrow` (`<768 px`) responsive layout feature crate. |
| **TV** | None | No TV runtime target. |

### Hidden Flags, Environment Variables, and Wrappers

* **`--plugin-hot` live reload:** Watches Psychoscript CommonJS plugins in debug builds with `0 ms` Rust recompile; embeds via `build.rs` in release builds.
* **Windows thin-launcher split (`apps/desktop-thin` + `apps/desktop-library`):** Isolates heavy UI code into a DLL to bypass Windows Defender's `30–36 ms/MiB` executable scan penalty.
* **Patched `libmimalloc-sys`:** Sets Linux per-VMA `MADV_NOHUGEPAGE`, saving `~46 MB` anonymous RSS on THP=`always` distros without leaking `PR_SET_THP_DISABLE` to child shells.
* **Excluded heavy sidecars:** `apps/browser-engine` (CEF) and `apps/office-engine` (BetterOffice) download lazily outside core startup.

---

## Core Concepts & Technical Mechanisms

OpenCode Desktop implements a strict **3-lane / 4-tier progressive-disclosure architecture** (`ARCHITECTURE.md`) spanning 76 Rust workspace members built on `anomalyco/rune`.

* **Tier 1 (`plugins/`, Lane A):** `22` hot-reloadable Psychoscript CommonJS plugins targeting `opencode-plugin-spec` (`contract.json`), embedded in release builds via `build.rs`.
* **Tier 2 (`features/`, Lane B):** `39` decoupled `opencode-feature-*` crates with **zero cross-feature dependencies**, communicating strictly through object-safe `&dyn *Host` / `&mut dyn *Host` traits.
* **Strict unsafe isolation:** Nearly all `features/*` crates enforce `#![forbid(unsafe_code)]`; only OS/GPU glue in `egg`, `office`, `open-in`, and `updater` carries allowlists.
* **Feature breadth:** Ships `annotations`, `automations`, `browser`, `cold-pack`, `diag` (privacy-safe `.runecap` v1 offline time-travel capture), `dictation` (Hex client), `export-logs`, `find`, `history`, `inbox`, `mcp-apps` (sandboxed `io.modelcontextprotocol/ui` loopback host), `narrow`, `plugin-boot`, `plugin-dormancy`, `review`, `subagents`, `switcher`, `tab-preview`, `terminal-surface`, `tick-cadence`, and `workspace-tools`.
* **Tier 3 (`crates/`, Lane C):** `33` shared crates including `opencode-kernel`, `opencode-ui`, `session-view`, `opencode-code-view`, `opencode-pickers`, `opencode-search` (headless), `opencode-storage` (SQLite native / IndexedDB `wasm32`), `browser-extensions` (CRX3 verifier + bounded zip unpacker), `leveldb-ro`, `tar-zst` (`8 MiB` zstd window), `update-delta` (`ocpatch-v1` binary deltas), `otlp-lite`, `rune-drive`, and `rune-parts`.
* **`opencode-kernel` scheduler:** Combines `StateSlots` / `Slot<T>` O(1) indexed reactive state, `OverlayDispatcher`, and a Kahn-sorted 4-phase `LifecycleScheduler` (`Ingest -> Derive -> React -> Persist`).
* **`App` state ratchet:** Caps effective struct fields in `apps/desktop/src/app.rs` at `<= 94` to prevent god-object drift.
* **Tier 4 (`apps/`):** Ships `desktop`, `web` (`wasm32`/WebGPU), `installer`, `desktop-thin` + `desktop-library`, plus excluded sidecars `browser-engine` (CEF) and `office-engine`.
* **Shared mobile pin order:** `apps/desktop/src/shell/navigation/pin_drag.rs` mirrors `opencode-mobile/ios` (`DrawerPinDrag.swift`) so pin order stays identical across desktop and mobile.
* **Cross-target Rune flags:** Enables `cpu-boot`, `partial-damage` (`VK_KHR_incremental_present`), `retained-paint` (`PaintKeep`), `layer-effects`, `uber-shaders`, `virtual-list`, `text-edit`, and `text-full`.

```mermaid
flowchart LR
    Plugins["Tier 1: 22 Psychoscript Plugins"] --> HostTraits["&dyn *Host Trait Boundary"]
    Features["Tier 2: 39 Zero-Cross-Dep Features"] --> HostTraits
    HostTraits --> Kernel["Tier 3: opencode-kernel (Ingest / Derive / React / Persist)"]
    Kernel --> Shared["33 Shared Crates (storage, tar-zst, update-delta, otlp-lite)"]
    Shared --> Apps["Tier 4: desktop / web / desktop-thin"]
    Apps --> Server["External TypeScript / Bun opencode Server"]
```

---

## Release Notes and Feature Evolution

* **`anomalyco/opencode` (`v2.6.6`, verified `2026-12-20`, `234,617` stars):** Dropped Electron and SolidJS in favor of the native Rune Rust desktop shell under `MIT`.
* **Zero Chromium at startup:** Replaced always-on Chromium with a lazily downloaded CEF sidecar (`apps/browser-engine`) invoked over RPC only when preview tabs open.
* **Binary delta updates:** Introduced `update-delta` (`ocpatch-v1`) and `tar-zst` (`8 MiB` zstd window) for compact incremental releases.
* **Offline diagnostics:** Added `diag` (`.runecap` v1 time-travel capture) and `plugin-dormancy` to cut idle background overhead.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `plugin-dormancy` | Feature crate | Sleeps idle Psychoscript plugins | Native worker idle-reap in `srxd` |
| `cold-pack` | Feature crate | Packs inactive session transcripts | Append-only cold archive in `srx-kernel` |
| `narrow` (`<768 px`) | Layout mode | Collapses sidebars for tablet/compact panes | Shared responsive rules across `srx-ui` |
| `.runecap` v1 (`diag`) | Diagnostics | Privacy-safe offline time-travel capture | Scoped local replay log inside `srx-audit.db` |
| `MADV_NOHUGEPAGE` | Allocator (`mimalloc`) | Avoids THP anonymous RSS inflation | Evaluate per-VMA flag inside `srxd` workers |
| `apps/desktop/src/app.rs` cap | Lint ratchet | Caps `App` struct fields at `<= 94` | Enforce modularity checks in `srx-xtask` |

---

## Developer Workflow Analysis

1. **Startup:** `desktop` (or `desktop-thin` + DLL on Windows) boots Rune + `opencode-kernel`, connects to the local TS/Bun server over HTTP/SSE/WS, and loads active plugins.
2. **State cycle:** Incoming events pass through Kahn-sorted `Ingest -> Derive -> React -> Persist` phases across zero-cross-dep `features/*` crates.
3. **Optional previews:** Web preview opens the lazy CEF sidecar (`browser-engine`) and MCP UI views run on a sandboxed `io.modelcontextprotocol/ui` loopback host (`mcp-apps`).
4. **Update & diagnostics:** Background `update-delta` patches binaries; users export `.runecap` v1 offline bundles when triaging regressions.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `234,617` GitHub stars on `anomalyco/opencode`, release `v2.6.6`, pushed `2026-12-20`, SPDX `MIT`.
* **Architecture metrics:** `76` workspace members (`22` plugins, `39` feature crates, `33` shared crates), `<= 94` `App` fields, `~46 MB` anonymous RSS saved by per-VMA `MADV_NOHUGEPAGE`, and `30–36 ms/MiB` Defender scan cost bypassed by the thin launcher.
* **Build cost:** `25–60 min` and `~10 GB RAM` documented for full fat-LTO release builds; exact idle RSS comparison against Sharbh `<50 MB` `srxd` target remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Sidecar & plugin hygiene:** Uses `#![forbid(unsafe_code)]` across most features, CRX3 verification + bounded zip unpacking in `browser-extensions`, and loopback isolation for `mcp-apps`.
* **CVEs and advisories:** No standalone NVD CVE entries disclosed specifically for `packages/desktop/` as of `2026-12-20`; monitor CEF sidecar CVEs closely when downloaded.
* **Zero automated tests policy (pain point):** `packages/desktop/AGENTS.md` and architecture checks explicitly ban `#[test]`, `#[cfg(test)]`, mocks, and fuzzers across 76 crates.
* **TS/Bun backend coupling (pain point):** Desktop remains a UI client talking HTTP/SSE/WS to a TypeScript/Bun server rather than a self-contained pure-Rust daemon.
* **Heavy release build times (pain point):** `25–60 min` fat-LTO builds and `rustc 1.99.1` AArch64 workarounds slow shipping.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Exemplary 3-lane modular Rust architecture (`39` zero-cross-dep `#![forbid(unsafe_code)]` features); `.runecap` time-travel diagnostics; `update-delta`; `MADV_NOHUGEPAGE` RSS win; native + `wasm32`/WebGPU targets. |
| **Weaknesses** | Explicit ban on `#[test]` / `#[cfg(test)]` / fuzzers across 76 crates; relies on TS/Bun server backend; `25–60 min` fat-LTO builds; lazy CEF sidecar binary weight; no built-in sandboxing/LSP/DAP/collaboration. |
| **Opportunities** | Leaf MIT utility crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`, `opencode-search`) offer clean reference or selective `Foundation` reuse patterns. |
| **Threats** | Untested UI state regressions shipping without automated test coverage; TS/Bun backend overhead persisting despite a native Rust shell; CEF security patch lag. |

### Strategic Takeaways

* **SO:** Mirror the 3-lane zero-cross-dep feature boundary and Kahn-sorted 4-phase lifecycle scheduler inside `srx-ui` while backing it with pure-Rust `srxd`.
* **WO:** Pair modular boundaries with full unit tests, `proptest`, DST (`tear`/`turmoil`), and headless UI gates—rejecting the no-tests ban.
* **ST:** Keep browser QA external via ephemeral Playwright/CDP/`MCP` instead of shipping a bundled CEF sidecar in core builds.
* **WT:** Replace the TS/Bun backend completely with Sharbh's `<50 MB` idle `srxd` and OS-sandboxed workers.

---

## Competitive Positioning and TCO

| Dimension | OpenCode Desktop (`packages/desktop`) | `Zed` | `Cursor` | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0`) + API spend | `GPL`/`AGPL` parts + SaaS | Proprietary SaaS | `MIT` core + BYOK/local weights |
| **Idle Footprint** | No Chromium at boot; `MADV_NOHUGEPAGE` (`-46 MB`) | GPU-native (`Unmeasured`) | Electron/Chromium heavy | `<50 MB` `srxd` + native GPU/TUI |
| **Offline / Air-Gap** | Needs local TS server + local model | Strong local editing | Cloud-first AI features | `AirgapLocal` default + local weights |
| **Extensibility** | Psychoscript JS plugins + `mcp-apps` | Wasm extensions | VS Code extensions | `WASI 0.3` + `MCP Apps` + `ACP` |
| **Governance / Testing** | **Zero automated tests** across 76 crates | Full Rust test suite | Closed commercial | Unit + PBT + DST + blind holdout |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Power Agent Operator** | Run fast multi-pane coding agents without Electron lag. | Still pays TS/Bun backend overhead and lacks full IDE LSP/DAP. | Low; `MIT` stack and standard `MCP`/`SKILL.md` formats. | Native pure-Rust daemon + GPU/TUI shell + Git 3.0 worktrees. |
| **Reliability Engineer** | Ship UI refactors without silent state regressions. | Zero `#[test]` or fuzzer coverage across 76 desktop crates. | High if rewriting tests after adopting shell directly. | Full automated test/DST/headless verification baked in from Day 1. |
| **Windows Enterprise User** | Launch desktop app fast past Defender AV scans. | Single huge exe pays `30–36 ms/MiB` Defender scan cost. | Low; packaging pattern only. | Adopt thin-launcher + signed DLL split inside `srx-xtask` packaging. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Paired mobile client impersonates desktop operator. | `opentunnel` pairing flow in `plugins/pairing/init.js`. | No Z3-verified `Cedar` device/capability grants. |
| **Tampering** | Malicious browser extension zip or update delta corrupts install. | CRX3 signature check + bounded zip unpacker + `ocpatch-v1`. | Needs reproducible SSH/Sigstore release attestation. |
| **Repudiation** | Plugin executes desktop action with no signed audit record. | `.runecap` v1 offline diagnostics and `export-logs`. | No append-only hash-chained `srx-audit.db`. |
| **Information Disclosure** | `.runecap` bundle leaks API tokens or repo secrets. | Designed as privacy-safe capture format. | Untested redaction paths risk secret leakage. |
| **Denial of Service** | Unbounded plugin loop or CEF sidecar tab exhausts RAM. | `plugin-dormancy` and lazy CEF sidecar separation. | No kernel cgroup/Landlock limits on local server children. |
| **Elevation of Privilege** | Unsafe FFI or CEF renderer exploit reaches host shell. | `#![forbid(unsafe_code)]` on almost all feature crates. | CEF and TS/Bun server run unconfined on host user rights. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Regressed UI state from zero-test policy** | High | High | Broken pane/session workflows on release | Manual QA / user bug reports | Roll back release; no automated CI catch. |
| **CEF sidecar CVE exposure** | Critical | Medium | Renderer exploit from untrusted web preview | Sidecar update monitor | Update/disable CEF sidecar; prefer external QA MCP. |
| **TS/Bun server crash or hang** | High | Medium | Desktop shell disconnects mid-turn | WS disconnect banner | Restart local server; reconnect session state. |
| **Fat-LTO release build stall** | Low | High | `25–60 min` blocked CI runner | CI timeout alerts | Split crates, tune LTO profiles, pin rustc. |
| **Windows Defender cold-launch stall** | Low | High | Multi-second startup lag | Startup telemetry | Ship thin-launcher exe + library DLL split. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power agent operators and Windows or macOS desktop developers dropping Electron bloat for a native GPU agent workspace. |
| **Positioning & Messaging** | `MIT` 76-crate Rust `Rune` desktop and `wasm32`/WebGPU shell (`v2.6.6`, `234,930` stars) replacing Electron/SolidJS with zero startup Chromium. |
| **Distribution & Acquisition Channels** | `anomalyco/opencode` (`packages/desktop/`), desktop installers (`update-delta` `ocpatch-v1`), `apps/web` WebGPU builds, and lazy CEF/BetterOffice sidecars. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source client paired with user-funded model API spend; standalone desktop commercial pricing remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Existing `OpenCode` CLI/TUI users adopt the native desktop binary, connect to their local TS/Bun server, and load Psychoscript plugins. |
| **Ecosystem, Partnerships & Moats** | Disciplined 3-lane architecture (`39` `#![forbid(unsafe_code)]` features, `<=94` `App` fields), `.runecap` v1 diagnostics, and Defender-friendly DLL splits build momentum. |
| **Retention, Expansion & Risks** | Policy banning `#[test]` and fuzzers across 76 crates, TS/Bun backend coupling, and `25–60 min` / `~10 GB RAM` fat-LTO builds risk regressions. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target engineering teams alarmed by zero automated test coverage across 76 UI crates or blocked by TypeScript/Bun backend lag and missing LSP/DAP.
* **Migration and proof-of-value:** Replace the TS/Bun server with `<50 MB` idle `srxd` and isolated workers (`srx-pty`, `srx-index`, `srx-agent`, `srx-llm`, `srx-verify`, `srx-sandbox`, `srx-oracle`), enforcing `proptest`, `tear`/`turmoil` DST, and headless UI gates while selectively evaluating leaf `MIT` crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`).
* **Counter-messaging:** Deliver the same GPU speed and modular isolation backed by full automated testing, native Git 3.0 `ChangeId` editing, and zero TypeScript daemon tax.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenCode Desktop Effective Today

* Disciplined 3-lane progressive-disclosure layout (`plugins/` -> zero-cross-dep `#![forbid(unsafe_code)]` `features/*` -> shared `crates/*`) with Kahn-sorted `Ingest -> Derive -> React -> Persist` scheduling, O(1) `StateSlots`, `.runecap` diagnostics, `plugin-dormancy`, and pure-Rust utility crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`).

### How Sharbh Outperforms or Uses It

* **Pure-Rust end-to-end daemon + UI (`srxd` + `srx-ui`):** Replaces the TypeScript/Bun server with `<50 MB` idle `srxd` and isolated workers (`srx-pty`, `srx-index`, `srx-agent`, `srx-llm`, `srx-verify`, `srx-voice`, `srx-collab`, `srx-wasm`, `srx-cluster`).
* **Full testability and DST:** Keeps modular boundaries while enforcing unit tests, render-count assertions, `proptest`, `tear`/`turmoil` DST, and headless UI gates—rejecting the no-tests ban.
* **Complete 16-track ADE:** Adds native editor (`ropey` + `Tree-sitter` + `SCIP` + LSP/DAP), Git 3.0 + `ChangeId` provenance, `srx-sandbox` (`Landlock`/microVM), `Cedar` policies, blind holdouts (`srx-oracle`), and `iroh`/CRDT collaboration rooms.
* **Selective leaf reuse:** Pure-Rust `MIT` crates (`tar-zst`, `update-delta`, `leveldb-ro`, `browser-extensions`, `opencode-search`) can inform or serve as `Foundation` modules if vetted.
* **Shipped `v0.1.0` desktop parity (`FF-233`–`FF-234`, `VER-SURF-80`–`84`):** Ships `session-headers.v1.json` Frame-0 cache, `4`-entry session LRU, `Dormant0Hz` window observers, `srx-webview` raster and metadata PDF workers, and `ExternalLauncher` path and `AirgapLocal` guards.

### Structural Weaknesses Sharbh Refuses to Inherit

* Prohibition on automated tests across 76 workspace crates.
* Single-commit git lock-in to a pre-release UI framework with `25–60 min` fat-LTO builds.
* Dependence on a TypeScript/Bun backend server or bundled CEF sidecar inside default builds.

---

## Primary Sources

* [anomalyco/opencode GitHub repository (`packages/desktop/`)](https://github.com/anomalyco/opencode)
* [anomalyco/rune UI Framework Repository](https://github.com/anomalyco/rune)
* [OpenCode Releases (`v2.6.6`)](https://github.com/anomalyco/opencode/releases)

---

## Cross-References

* [OpenCode Core Dossier](../opencode/README.md)
* [OpenChamber Dossier](../openchamber/README.md)
* [CodeNomad Dossier](../codenomad/README.md)
* [Anomaly Rune UI Framework Dossier](../opencode-rune/README.md)
* [OpenCode Mobile Dossier](../opencode-mobile/README.md)
* [OpenTunnel Dossier](../opentunnel/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
