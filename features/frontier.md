# Feature Spec: Frontier 2026–2027 Capabilities and Multi-Surface Baseline

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Owners:** `srxd`, `srx-ui`, `srx-tui`, `srx-agent`, `srx-index`, `srx-collab`, `srx-wasm`, `srx-llm`, `srx-voice`, `srx-kit`
* **ADRs:** [ADR-0001](../adr/0001-ui.md), [ADR-0002](../adr/0002-crdt.md), [ADR-0003](../adr/0003-search.md), [ADR-0004](../adr/0004-buffer.md), [ADR-0005](../adr/0005-vt.md), [ADR-0006](../adr/0006-transport.md), [ADR-0007](../adr/0007-sandbox.md)
* **References:** [Feature Matrix](./matrix.md) | [Surfaces](./surfaces.md) | [Orchestration](./orchestration.md) | [Editor](./editor.md) | [Collaboration](./collaboration.md) | [Tokens](./tokens.md) | [Security](./security.md)

Sharbh tracks official and unofficial features across every major ADE and agent tool. It targets the December 2026 stable Rust and open-protocol baseline across all six first-party surfaces.

---

## Frontier Plane Architecture

```mermaid
flowchart TD
    UI["All 6 Surfaces (CLI, GUI, Web, Mobile, Tablet, TV)"] --> Inbox["srxd Proactive Inbox (Event Triggers + Cedar)"]
    UI --> Design["srx-design Visual DOM Picker + Device Emulation"]
    UI --> McpApps["MCP Apps (io.modelcontextprotocol/ui) + TUI Fallback"]
    UI --> Handoff["/teleport and /handoff + ghost_commit Checkpoints"]
    Inbox --> Dream["srx-dream Sleep-Time Compute + .srx/taste.md"]
    Inbox --> Debug["srx-debug Runtime Log Probes (DAP Hypotheses)"]
    Inbox --> Codemap["SCIP Codemaps + Auto-Wiki (refs/sharbh/docs)"]
    Inbox --> Predict["srx-llm Lead-Worker Routing + Zeta2 Edit Prediction"]
```

---

## 1. Cross-Industry Multi-Surface Variation Matrix

| Tool Family | CLI / TUI | Desktop GUI | IDE Plugin | Web | Mobile / Tablet | TV | Official and Unofficial Frontier Features |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh (Pure Rust)** | `Native` (`srx`, `srx-tui`) | `Native` (`srx-ui`) | `ACP v2` | `Native` (`srx-web`) | `Native` (`srx-mobile`, `srx-kit::breakpoints`) | `Native` (`srx-kit::tv`) | All 10 frontier capabilities natively in Rust. |
| **Command Code** | `cmd` CLI | Desktop / Studio | `None` | Cloud sandboxes | `None` | `None` | Plan Mode, `/design` DOM picker, `.commandcode/taste/taste.md`, `/loop`, `/fork`, `/btw`. |
| **Claude Code** | `claude` CLI | Desktop `Code` tab | VS Code, JetBrains | `claude.ai/code` | Mobile + Remote | `None` | `/teleport`, `--rc`, leaked `KAIROS`, `AUTO_DREAM`, `ULTRAPLAN`, `VOICE_MODE`, `BUDDY`. |
| **Codex** | `codex` CLI | Desktop App | VS Code, Cursor, Windsurf | ChatGPT Cloud | Mobile sync | `None` | `multi_agent`, `ghost_commit`, `memories`, `steer`, removed `js_repl`. |
| **Cursor** | `cursor-agent` | Electron IDE | Built-in | Cloud Agents | `None` | `None` | Debug Mode, Visual Editor, subagents, hooks, Cursor Blame. |
| **Windsurf / Devin** | `Devin CLI` | `Devin Desktop` | `ACP` local | `Devin Cloud` | `None` | `None` | Rust `Devin Local`, Codemaps, DeepWiki, `/handoff`, `Fusion`, `windsurf-unlocked`. |
| **OpenCode** | `OpenTUI` CLI | Rune Desktop | `ACP` / `LSP` | `wasm32` Web | iOS, Android | `None` | `opentunnel` blind-TLS, voice calls, `plugins/pairing`, `OmO`, auth rotators. |
| **Goose** | `goose` CLI | Electron Desktop | `ACP` host | `None` | `None` | `None` | `MCP-UI` / `MCP Apps`, recipes, `goosed`, `GOOSE_LEAD_MODEL`. |
| **Qwen Code** | `qwen` CLI | Desktop App | VS Code, JetBrains, Zed | Web UI | `None` | `None` | Subagents, agent teams, auto-memory, LSP, Git worktrees. |
| **Mistral Vibe** | `vibe-rs` TUI | Vibe Desktop | VS Code | Vibe Code Web | `None` | `None` | Python core plus `Ratatui` TUI, approval gates. |
| **Kimi Code** | CLI / TUI | Desktop App | VS Code, `ACP` | Web UI | `None` | `None` | `1M+` token context workflows and subagents. |
| **Gemini / Antigravity** | `gemini`, `agy` | Antigravity IDE | VS Code, JetBrains | Cloud companion | `None` | `None` | Large context CLI plus Gemini Code Assist bridge. |
| **Aider / AiderDesk** | `aider` CLI | `AiderDesk` Electron | JetBrains, VS Code | `--browser` | `None` | `None` | PageRank repo-map, diff dashboards, MCP connectors. |
| **Cline** | `@cline/cli` | `None` | VS Code, JetBrains | `None` | `None` | `None` | Headless `--json` CI, Kanban workflows, Replit acquisition. |
| **Kilo Code** | `@kilocode/cli` | `None` | VS Code, JetBrains | Cloud control | `None` | `None` | Local daemon plus cloud agent orchestration. |
| **OpenHands** | Native CLI | `None` | `None` | `Agent Canvas` | `None` | `None` | Zero-Docker CLI plus REST/WebSocket V1 SDK. |
| **Replit** | `None` | Desktop app | `None` | Cloud IDE | iOS, Android | `None` | Microsoft Execution Containers, holistic checkpoints, mobile previews. |
| **Warp / oz** | `warp`, `oz` | Rust GPU App | `None` | Cloud runs | `None` | `None` | Headless CI `oz` (`WARP_API_KEY`) and any-terminal `warp`. |
| **Zellij** | Rust TUI | `None` | `None` | Web Client PWA | `None` | `None` | Bookmarkable WebSocket URLs, remote cursors, Agent Inbox. |
| **Qodo** | `Qodo Command` | `None` | Retiring legacy | `--ui` web | `None` | `None` | `qodo review`, Agentic Toolbox, webhook server, MCP. |
| **Augment** | `auggie` CLI | `None` | VS Code, JetBrains | Cloud | `None` | `None` | 500k-file sub-100ms Context Engine. |
| **ForgeCode** | Rust CLI/TUI | `None` | VS Code helper | `None` | `None` | `None` | `@[file:line]` helper plus `Muse`, `Forge`, `Sage` subagents. |
| **Amp** | `@ampcode/cli` | `None` | VS Code, Neovim | Web threads | `None` | `None` | Read-only `Oracle`/`Librarian` plus Orbs runners. |
| **Pi / OMP** | `pi`, `omp` TUI | `pi-gui` (community) | `pi-acp` | `pi-web` | `None` | `None` | `/tree` history, `pi install`, 31+ `omp` tools, `Hindsight`. |
| **OpenClaw** | CLI gateway | `ClawX`, official | `None` | Vite+Solid UI | iOS, Android | `None` | Visual sandbox settings, Tailscale/Teleport control UI. |
| **Gas Town / Beads** | Mayor TUI | `gastown-gui` | `None` | Port `7667` UI | `None` | `None` | Dolt-backed `Beads` graphs, `Bead Me Up Scotty`. |
| **Zed** | `None` | Rust `gpui` | `ACP v2` host | `None` | `None` | `None` | Agent Panel, DAP debugger, `Zeta2` next-edit prediction. |
| **JetBrains Junie / Air** | `Junie CLI` | `JetBrains Air` | IntelliJ family | `None` | `None` | `None` | Live IDE-to-CLI semantic bridge, `Junie Lite`, `Mellum`. |
| **Trae** | `None` | Electron IDE | Built-in | `None` | `None` | `None` | `Trae Solo` autonomous end-to-end execution mode. |
| **Kiro** | `Kiro CLI` | Electron IDE | Built-in | `None` | `None` | `None` | EARS requirements, steering files, agent hooks. |
| **Vibe Kanban** | `None` | Desktop app | `None` | Web board | `None` | `None` | Per-task branch, terminal, dev server, browser preview. |

---

## 2. Ten Frontier Capabilities Built Natively in Sharbh

1. **Proactive inbox and event triggers:** `srxd` runs an always-on inbox for webhooks, scheduled briefs, and `MCP` push events under `Cedar`. It adapts the `KAIROS` pattern without a heavy daemon.
2. **Sleep-time memory consolidation and `.srx/taste.md`:** A `Batch`-priority `srx-dream` worker compacts logs and extracts accepted-versus-rejected diff style rules. It combines Letta sleep-time compute, `AUTO_DREAM`, and transparent `.srx/taste.md` extraction.
3. **Runtime-instrumented Debug Mode:** `srx-debug` injects temporary log probes over `DAP` and tests competing root-cause hypotheses before it edits code. It matches Cursor Debug Mode cleanly.
4. **Interactive Visual Design Mode:** `srx-design` pairs a live browser preview with click-to-select DOM context, CSS token controls, and device emulation. It unifies Command Code `/design`, Cursor Visual Editor, and Vibe Kanban previews.
5. **`MCP Apps` (`io.modelcontextprotocol/ui`) widgets:** Sharbh renders sandboxed `ui://` widgets in GUI, Web, Mobile, Tablet, and TV clients. `srx-tui` displays a structured-text fallback.
6. **Interactive Codemaps and Auto-Wiki:** `srx-index` generates live `SCIP` and `Tree-sitter` dependency maps plus Git-backed wiki pages in `refs/sharbh/docs/*`. It supersedes Windsurf Codemaps and DeepWiki without SaaS lock-in.
7. **Bidirectional `/teleport`, `/handoff`, and shadow checkpoints:** Move live sessions across all six surfaces and `srx-cluster` nodes cleanly. Shadow `ghost_commit` checkpoints keep main Git history clean until human promotion.
8. **Live steering, `/tree`, `/fork`, `/btw`, and AI Blame:** Steer active turns mid-run, branch session trees, ask side-questions, and trace line origins by `ChangeId`.
9. **Lead-Worker routing and `Zeta2`-class edit prediction:** `srx-llm` pairs a strong lead model with a fast worker model. It runs open-weight multi-line next-edit predictions locally.
10. **Cross-agent discovery and live semantic bridge:** `srx-agent` reads `.srx/agents`, `.claude/agents`, `.codex/agents`, and `.cursor/agents` under `TrustRank` taint limits. The `srx` CLI queries live `srx-ui` and `srx-index` sessions directly.

---

## 3. December 2026 Technology Baseline

* **Rust toolchain:** Target Edition `2024`, Cargo resolver `3`, and latest stable **`1.100.x`**. Keep rolling workspace MSRV at **`1.92.0+`**. That floor stays above `rmcp 3.15.x` (`1.88.0`), `opencode-ai` (`1.88.0`), `opencode-pty` (`1.90.0`), and `alacritty_terminal` (`1.85.0`).
* **Runtime and sandbox standards:** Adopt **`WASI 0.3`** native async components (`future<T>`, `stream<T>`) on `wasmtime 48.0.x`.
* **Agent and UI protocols:** Implement **`MCP Apps` (`io.modelcontextprotocol/ui`)** and **`ACP v2`** natively.
* **Storage, transport, and telemetry:** Target **`Git 3.0`** (`SHA-256` and `reftable`), **`HTTP/3`**, **`WebTransport`**, **`iroh` QUIC**, blind-TLS TCP/443, **`OSC 7501`/`7577`/`133`**, **`SCIP`**, **`SARIF`**, and **`OTel GenAI`**.

---

## 4. Frontier-Surpassing Benchmark Scorecard

Sharbh measures superiority through objective CI benchmarks, not marketing claims. Each target below beats measured desktop ADE baselines on the same hardware.

| Metric and Suite | Competing Baseline | Sharbh Target | Enforcing Owner |
| :--- | :--- | :--- | :--- |
| **Idle memory (`ADEMark`)** | `741–2,397 MiB` Electron shells | `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<250 MB` `srx-ui` | Resource Lease Broker |
| **Cold start and input lag (`ADEMark`)** | Slow JS startup and frame drops | `<150 ms` daemon, `<50 ms` PTY attach, `120 fps` GPU UI | `srxd`, `srx-pty`, `srx-ui` |
| **Token tax (`ADEMark`)** | `19.5K–120K+` hello tax tokens | `<1k` prompt, `50–100` `SKILL.md` stubs, `60–90%` `CAS` cut | `srx-agent`, `srx-pty` |
| **Memory recall and abstention (`adebench`)** | Flat history without taint checks | `55`-point recall, `srx-dream` compaction, `TrustRank` | `srx-index`, `srx-dream` |
| **Surface and SaaS independence** | Partial apps plus paid cloud tools | All 6 surfaces (`CLI`, `GUI`, `Web`, `Mobile`, `Tablet`, `TV`), zero SaaS | `srx-collab`, `srx-kit::tv` |
| **Confinement and proofs (`ADE-bench` / `VVAH`)** | Full Access defaults and leaked keys | `Cedar` + Z3 gate, OS sandbox, `srx-oracle`, 5 SQLite breakers | `srx-sandbox`, `srx-oracle` |

---

## 5. Verification Targets

* Confirm `srxd` proactive inbox denies unapproved external webhooks when `Cedar` blocks the sender.
* Confirm `srx-dream` pauses immediately when `Interactive` or `Foreground` memory pressure rises.
* Confirm `srx-debug` removes every temporary log probe before final diff promotion.
* Confirm `srx` CLI falls back cleanly when no live `srx-ui` semantic bridge runs.

---

## Research Evidence Base

| Paper | Relation | Domain | Feature Grounding |
| :--- | :--- | :--- | :--- |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | SWE-bench anchors end-to-end repository issue resolution tasks. |
| [`2404.05427v3`](https://arxiv.org/abs/2404.05427v3) | `adopt` | [agents](../research/agents.md) | `AutoCodeRover` motivates AST and symbol retrieval before raw file scans. |
| [`2407.01489v2`](https://arxiv.org/abs/2407.01489v2) | `counterpoint` | [agents](../research/agents.md) | `Agentless` provides a low-cost three-phase repair baseline for comparisons. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` grounds entropy-gated adaptive parallel decoding for fast local runs. |
