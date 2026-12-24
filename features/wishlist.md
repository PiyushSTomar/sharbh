# Sharbh Internet ADE Feature Wishlist and Gap Analysis

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Feature Matrix](./matrix.md) | [Features Index](./README.md) | [Normative Specs](../specs/README.md) | [ADR Index](../adr/README.md) | [README](../README.md)

This document catalogs real developer demands collected from public 2025–2026 internet discussions, issue trackers, forums, and surveys. It maps each demand against Sharbh's current architecture and exposes concrete gaps.

---

## 1. Research Scope and Swarm Coverage

Eight vertical research tracks ran across GitHub issues, Hacker News, Reddit, vendor forums, and developer surveys:

| Track | Vertical Focus | Communities and Tools Covered | Demands | Anti-Features |
| :--- | :--- | :--- | ---: | ---: |
| 1 | AI Editors and IDEs | Cursor, Windsurf, Zed, Antigravity, Kiro, VS Code Copilot, JetBrains AI/Junie, Trae | 15 | 3 |
| 2 | Terminal and Headless Agents | Claude Code, Codex CLI, OpenCode, Gemini CLI, Aider, Cline, Roo Code, Amp, Goose | 14 | 3 |
| 3 | Multi-Agent Orchestration | Devin, Conductor, Superset, Orca, Vibe Kanban, Gas Town, OpenHands, Agent HQ, Cowork | 12 | 2 |
| 4 | Terminals, Mux, and Power Editors | Warp, Ghostty, WezTerm, Zellij, WaveTerm, cmux, Neovim, Helix, Emacs | 14 | 3 |
| 5 | Security, Privacy, and Local LLMs | OWASP Agentic, AppSec, `r/ExperiencedDevs`, `r/LocalLLaMA`, Ollama, vLLM, MLX | 12 | 2 |
| 6 | Verification, Browser, and Full-Stack | Playwright MCP, Chrome DevTools MCP, CodeRabbit, Greptile, Qodo, Neon, Dolt, Sentry, Datadog | 12 | 2 |
| 7 | Cross-Device, Remote, Collab, Voice | Mobile/iPad companions, Happy Coder, Zed Live Share, Wispr Flow, Superwhisper, Talon, Modal, RunPod | 15 | 3 |
| 8 | Surveys, Standards, and Anti-Features | Stack Overflow 2025–2026, JetBrains 2025–2026, `AGENTS.md`, `SKILL.md`, `MCP`, `ACP`/`A2A`, HN/Reddit | 10 | 5 |

Section 4 lists **84** deduplicated feature demands plus **12** rejected anti-features. Status split: `50` **Covered (Native)**, `16` **Partial (Upgrade)** (`12` upgrades), and `18` **Net-New Gap** (`14` gap items).

---

## 2. Demand-to-Architecture Map

```mermaid
flowchart LR
    V1["1. AI Editors and IDEs"] --> UI["srx-ui, srx-editor, srx-vcs"]
    V2["2. Terminal and Headless Agents"] --> Agent["srx-agent, srx-llm, srx-index"]
    V3["3. Multi-Agent Orchestration"] --> Kernel["srxd, srx-kernel, srx-vcs"]
    V4["4. Terminals, Mux, Power Editors"] --> Pty["srx-pty, srx-tui, srx-editor"]
    V5["5. Security, Privacy, Local LLMs"] --> Sec["srx-policy, srx-sandbox, srx-llm"]
    V6["6. Verification and Full-Stack Loops"] --> Ver["srx-verify, srx-oracle, srx-debug"]
    V7["7. Cross-Device, Collab, Voice"] --> Edge["srx-collab, srx-voice, srx-mobile, srx-kit"]
    V8["8. Standards, Surveys, Anti-Features"] --> Core["srx-proto, srx-telemetry, srx-lint"]
    UI --> Gate["Gap Register (16 Partial / 12 Upgrades, 18 Net-New / 14 Gaps)"]
    Agent --> Gate
    Kernel --> Gate
    Pty --> Gate
    Sec --> Gate
    Ver --> Gate
    Edge --> Gate
    Core --> Gate
```

---

## 3. Top 15 Universal ADE Demands

| Rank | Demand | Core Developer Pain | Demand Signal | Sharbh Status | Owner |
| ---: | :--- | :--- | :--- | :--- | :--- |
| 1 | Turn-scoped diff review and safe undo | Stale review panels, dropped per-hunk controls, and accidental batch rejects | High | `Partial (Upgrade)` | `srx-ui`, `srx-vcs` |
| 2 | Synchronized rewind (files, chat, shell) | File rollbacks leave shell installs and poisoned chat history behind | High | `Covered (Native)` | `srx-kernel` |
| 3 | Non-Electron native speed and low RAM | Gigabytes of RAM, 50% CPU spikes, and battery drain on laptops | High | `Covered (Native)` | `srxd`, `srx-ui`, `srx-tui` |
| 4 | True airgap local LLMs and real BYOK | Proxy-gated fake BYOK blocks `localhost` Ollama and forces cloud accounts | High | `Covered (Native)` | `srx-llm`, `srx-sandbox` |
| 5 | Zero-secret credential proxy | Raw `.env` and API keys leak into agent transcripts and public repos | High | `Covered (Native)` | `srx-sandbox` |
| 6 | Read-only test barrier and AST guards | Agents weaken assertions, add `.skip`, or edit tests to force greens | High | `Partial (Upgrade)` | `srx-oracle`, `srx-verify` |
| 7 | Persistent SSH/remote mux (no tmux) | Nested pane layers break Kitty protocols, keybinds, and mobile roaming | High | `Partial (Upgrade)` | `srx-pty`, `srx-remote` |
| 8 | Lazy MCP tool loading and scoping | Upfront MCP schemas waste 30K–60K+ tokens before the user types | High | `Partial (Upgrade)` | `srx-agent`, `srx-mcp` |
| 9 | Transparent cost, speed, and no silent swaps | Shock overages, mid-task cutoffs, and quiet peak-hour model downgrades | High | `Partial (Upgrade)` | `srx-llm`, `srx-telemetry` |
| 10 | Mid-run steer vs queue with tree fork | Typing cancels active runs; forced auto-branching breaks pure undo | High | `Covered (Native)` | `srx-agent` |
| 11 | Granular sandbox (no prompt storm or YOLO) | Auto-approve flags expose escape hatches; silent classifier hangs stall runs | High | `Covered (Native)` | `srx-policy`, `srx-sandbox` |
| 12 | Per-worktree ports, `.env`, and DB isolation | Parallel dev servers hit `EADDRINUSE` and corrupt shared local databases | High | `Net-New Gap` | `srx-vcs`, `srx-kernel` |
| 13 | Mobile interactive approvals with blast radius | Blank mobile prompts and missing diff context cause blind rubber-stamping | High | `Partial (Upgrade)` | `srx-mobile`, `srx-ui` |
| 14 | Open standards (`AGENTS.md`, `SKILL.md`, `MCP`, `ACP`) | Proprietary rules force teams to rewrite workflows for every tool | High | `Partial (Upgrade)` | `srx-agent`, `srx-proto` |
| 15 | Tamper-evident audit logs and `AI blame` | Mutable local JSONL logs allow trace erasure and fail compliance checks | High | `Covered (Native)` | `srxd`, `srx-vcs` |

---

## 4. Categorized Internet Wishlist Matrix

Status key: `Covered (Native)` (specified in Sharbh), `Partial (Upgrade)` (foundation exists; concrete UX or workflow upgrade missing), `Net-New Gap` (not yet specified in Sharbh).

### 4.1 AI Editors and IDEs

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Turn-scoped multi-file diff and undo toast | Cursor stale review states; VS Code `#339363` dropped hunk controls; Zed `#54665` | [S1](#7-verified-source-index) | `Partial (Upgrade)` | `srx-ui`, `srx-editor` ([editor.md](./editor.md)) |
| Non-destructive tree checkpoints | Linear checkpoints wipe history; bare `Delete` triggers restore (VS Code `#340377`) | [S2](#7-verified-source-index) | `Covered (Native)` | `srx-kernel` ([vcs.md](./vcs.md)) |
| Synchronized file, chat, and shell rewind | File rollback leaves package installs and poisoned context intact | [S3](#7-verified-source-index) | `Covered (Native)` | `srx-kernel` (`HolisticCheckpoint`) |
| Electron-free `<250 MB` native speed | VS Code forks spike CPU, drain battery, and leave multi-GB server dirs | [S4](#7-verified-source-index) | `Covered (Native)` | `srx-ui`, `srx-tui` ([surfaces.md](../specs/surfaces.md)) |
| `AGENTS.md` plus path-glob `.mdc` modes | Monolithic rules bloat context; frontend rules pollute backend edits | [S5](#7-verified-source-index) | `Partial (Upgrade)` | `srx-agent` ([agent.md](../specs/agent.md)) |
| Local AST and semantic codebase index | Cloud indexing raises privacy fear and spikes background CPU | [S6](#7-verified-source-index) | `Covered (Native)` | `srx-index` (`ADR-0003`) |
| Unrestricted BYOK and `localhost` models | Proxy-gated BYOK rejects direct Ollama/LAN connections | [S7](#7-verified-source-index) | `Covered (Native)` | `srx-llm` (`ADR-0006`) |
| Local next-edit prediction (`Tab` jump) | Ghost-text append lags behind multi-location `Tab`-to-jump prediction | [S8](#7-verified-source-index) | `Covered (Native)` | `srx-llm` (`Zeta2`) |
| LSP popup vs AI prediction `Tab` arbitration | `Tab` collides between LSP menus and edit predictions | [S9](#7-verified-source-index) | `Partial (Upgrade)` | `srx-editor`, `srx-ui` |
| Unified native and external `ACP` diff UX | External `ACP` agents bypass native multi-buffer review panels | [S10](#7-verified-source-index) | `Covered (Native)` | `srx-agent`, `srx-ui` |
| Instant cancel and `y/n` prompt detection | Cancel lags 20 s; commands hang silently on interactive stdin prompts | [S11](#7-verified-source-index) | `Partial (Upgrade)` | `srx-pty`, `srx-agent` |
| Spec-driven flow (requirements to tasks) | Unstructured prompts drift architecturally on large changes | [S12](#7-verified-source-index) | `Covered (Native)` | `srx-agent`, `srx-kernel` |

### 4.2 Terminal and Headless Agents

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Session tree fork, pure undo, worktree resume | `/rewind` clashes with `--fork-session`; dropped `parentUuid` chains lose history | [S13](#7-verified-source-index) | `Covered (Native)` | `srx-agent`, `srx-vcs` |
| Cross-tool FTS5 transcript history search | Siloed logs force third-party tools to search Claude, Codex, and Gemini history | [S14](#7-verified-source-index) | `Net-New Gap` | `srx-index` (`srx-index.db`) |
| Mid-run steer vs queue (compaction-aware) | Follow-up messages cancel turns or get dropped before completion | [S15](#7-verified-source-index) | `Covered (Native)` | `srx-agent`, `srx-kernel` |
| Non-bypassable auto-approve profiles | `autoAllowBashIfSandboxed` bypass (`#29016`); silent hangs in Auto mode | [S16](#7-verified-source-index) | `Covered (Native)` | `srx-policy`, `srx-sandbox` |
| Cross-platform OS command sandboxing | Flat command-prefix allowlists fail; broken TLS/paths push unsafe retries | [S17](#7-verified-source-index) | `Covered (Native)` | `srx-sandbox` ([sandbox.md](../specs/sandbox.md)) |
| Lazy MCP search and per-mode scoping | Always-on MCP servers burn 30K–60K+ schema tokens per turn | [S18](#7-verified-source-index) | `Partial (Upgrade)` | `srx-agent`, `srx-mcp` |
| Non-stalling compaction and `PreCompress` hook | Late compaction hits HTTP 400 on 1M+ windows or triggers death spirals | [S19](#7-verified-source-index) | `Partial (Upgrade)` | `srx-agent` ([tokens.md](./tokens.md)) |
| Baseline token audit and speed meter | `/context` omits MCP instruction tokens; users inspect traffic with proxies | [S20](#7-verified-source-index) | `Partial (Upgrade)` | `srx-agent`, `srx-ui` |
| Automatic multi-provider 429 failover | Rapid tool loops hit RPM/TPM caps; background metadata burns quotas | [S21](#7-verified-source-index) | `Covered (Native)` | `srx-llm` ([auth.md](./auth.md)) |
| Fail-closed synchronous lifecycle hooks | Failed hooks let blocked tools execute; missing per-MCP hooks | [S22](#7-verified-source-index) | `Covered (Native)` | `srx-policy`, `srx-agent` |
| Hard read-only Plan Mode (no shell escape) | Agents bypass prompt-only Plan Mode via raw shell commands | [S23](#7-verified-source-index) | `Covered (Native)` | `srx-policy` (`Cedar`) |
| Full MCP prompts, resources, and Apps UI | Missing server prompt templates and sandboxed UI resource rendering | [S24](#7-verified-source-index) | `Partial (Upgrade)` | `srx-ui`, `srx-mcp` |
| Authoritative remote approval sync | Web/remote decision cards get ignored by backend classifiers | [S25](#7-verified-source-index) | `Partial (Upgrade)` | `srxd`, `srx-collab` |

### 4.3 Multi-Agent Orchestration and Factories

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Zero-config parallel worktrees (3–20+ lanes) | Manual directory and tmux setup slows parallel agent swarms | [S26](#7-verified-source-index) | `Covered (Native)` | `srx-vcs` (`clonefile`/`FICLONE`) |
| Worktree bootstrap and `.env` templating | Fresh worktrees lack untracked `.env`, caches, and symlinks | [S27](#7-verified-source-index) | `Net-New Gap` | `srx-vcs` ([vcs.md](./vcs.md)) |
| Dynamic per-worktree port allocation | Parallel dev servers collide with `EADDRINUSE` on fixed ports | [S28](#7-verified-source-index) | `Net-New Gap` | `srx-kernel`, `srx-vcs` |
| Per-worktree DB and service isolation | Shared local Postgres/Redis runs collide on migrations and seed data | [S29](#7-verified-source-index) | `Covered (Native)` | `srx-vcs` (`DbBranchProvider`) |
| Live ephemeral preview URLs per branch | Local Playwright runs hit `localhost:3000` on the wrong branch | [S30](#7-verified-source-index) | `Net-New Gap` | `srx-sandbox`, `srx-ui` |
| Visual PR/diff review inbox ("inbox zero") | Reviewing 4–10 parallel terminal outputs overwhelms humans | [S31](#7-verified-source-index) | `Covered (Native)` | `srx-ui`, `srx-kernel` (`Refinery`) |
| Immutable handoff envelopes and buses | Opaque orchestrators hide task payloads and retry state | [S32](#7-verified-source-index) | `Covered (Native)` | `srx-proto`, `srx-kernel` |
| Semantic conflict detection before merge | Clean Git merges break logically when agents alter shared interfaces | [S33](#7-verified-source-index) | `Covered (Native)` | `srx-verify`, `srx-index` (`SCIP`) |
| Spec-to-PR receipt traceability | Reviewers lack linked task IDs, changed files, and test exit codes | [S34](#7-verified-source-index) | `Covered (Native)` | `srx-audit.db`, `srx-vcs` |
| Hard spend caps and diff-scope ceilings | Runaway loops burn credits; PRs touch unexpected files | [S35](#7-verified-source-index) | `Net-New Gap` | `srx-kernel`, `srx-verify` |

### 4.4 Agentic Terminals, Multiplexers, and Power Editors

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Native persistent SSH/remote mux | Three-layer `WM -> Term -> Mux` breaks Kitty keys, scrollback, and roaming | [S36](#7-verified-source-index) | `Covered (Native)` | `srx-pty` ([pty.md](../specs/pty.md)) |
| SSH split/tab host and `cwd` inheritance | Splitting inside SSH drops the user into a local shell | [S37](#7-verified-source-index) | `Net-New Gap` | `srx-pty`, `srx-ui` |
| Threaded scrollback search and `$EDITOR` pipe | Live output jumps search viewport; no one-key handoff to editor | [S38](#7-verified-source-index) | `Net-New Gap` | `srx-pty`, `srx-editor` |
| Foldable `OSC 133` command blocks | Verbose builds bury prior prompts and exit codes | [S39](#7-verified-source-index) | `Covered (Native)` | `srx-pty`, `srx-ui` |
| Socket/CLI pane API and `OSC 7501` rings | Plain alerts fail on parallel agents; `OSC 133` clears `OSC 7501` | [S40](#7-verified-source-index) | `Covered (Native)` | `srx-pty`, `srx-proto` |
| Kitty, `OSC 1337` images, drag-and-drop | Inline mockups and diagrams fail without brittle hacks or RAM caps | [S41](#7-verified-source-index) | `Partial (Upgrade)` | `srx-pty`, `srx-ui` (`VtBackend`) |
| Inline Markdown, Mermaid, HTML artifacts | Broken streaming Markdown, overlapping diagrams, poor dark contrast | [S42](#7-verified-source-index) | `Partial (Upgrade)` | `srx-ui`, `srx-design` |
| Cross-shell compat (Nushell, Fish 4, Zsh) | Hooks break inside nested muxes, Starship, Atuin, and Bash exit codes | [S43](#7-verified-source-index) | `Net-New Gap` | `srx-pty` ([terminal.md](./terminal.md)) |
| Declarative pane layouts and session switcher | Rebuilding layouts by hand or writing Lua wastes time | [S44](#7-verified-source-index) | `Covered (Native)` | `srx-ui`, `srx-tui` |
| Native multi-cursor, `which-key`, async core | Plugin multi-cursor breaks; Helix waits years for Steel plugins | [S45](#7-verified-source-index) | `Covered (Native)` | `srx-editor`, `srx-wasm` |
| Live GPU/VRAM/power/disk sparklines | Local model operators watch memory pressure inside the terminal | [S46](#7-verified-source-index) | `Partial (Upgrade)` | `srx-ui`, `srx-tui` (`srx diag top`) |

### 4.5 Enterprise, Security, Privacy, and Local LLMs

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Zero-telemetry airgap and local LLM parity | Regulated teams mandate offline `llama.cpp`, `vLLM`, `MLX`, and `Ollama` | [S47](#7-verified-source-index) | `Covered (Native)` | `srx-llm`, `srx-sandbox` |
| Zero-secret credential-injecting proxy | ~10% of public repos with agent logs leaked raw API tokens | [S48](#7-verified-source-index) | `Covered (Native)` | `srx-sandbox` |
| Out-of-band tamper-evident audit logs | Agents can alter or delete mutable local JSONL/SQLite transcripts | [S49](#7-verified-source-index) | `Covered (Native)` | `srxd` (`srx-audit.db`) |
| Deterministic offline session replay | SecOps needs replay of tool I/O and policy inputs without new LLM calls | [S50](#7-verified-source-index) | `Covered (Native)` | `srx-debug`, `srx-audit.db` |
| Line-level `AI blame` provenance | Probabilistic detectors fail; teams need Git-native authorship metadata | [S51](#7-verified-source-index) | `Covered (Native)` | `srx-vcs` (`ai_blame_spans`) |
| Distinct non-human identity and scoped tokens | Shared human creds blur audit trails (OWASP `ASI03`) | [S52](#7-verified-source-index) | `Covered (Native)` | `srx-policy`, `srx-sandbox` |
| Signed team policy-as-code firewall | Prompt rules fail under injection; teams need signed `Cedar`/`OPA` | [S53](#7-verified-source-index) | `Covered (Native)` | `srx-policy` |
| Untrusted repo config gating | Checked-in `.mcp` or agent dirs execute code on repo open | [S54](#7-verified-source-index) | `Covered (Native)` | `srx-kernel` (`TrustedRepoHead`) |
| Cryptographic skill and MCP pinning | Unpinned plugins create supply-chain risk (OWASP `ASI04`) | [S55](#7-verified-source-index) | `Covered (Native)` | `srx-wasm`, `srx-verify` (`sigstore`) |
| ZDR, pre-egress redaction, BYO-VPC microVMs | Multi-tenant SaaS exposes proprietary code and PII | [S56](#7-verified-source-index) | `Covered (Native)` | `srx-sandbox`, `srx-cluster` |

### 4.6 Verification, Debugging, Browser, and Full-Stack Loops

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Read-only test and policy mount isolation | Agents rewrite tests, widen timeouts, or insert `.skip` | [S57](#7-verified-source-index) | `Covered (Native)` | `srx-oracle` (`RO` mounts) |
| AST guards and assertion-balance CI gate | Trivial added tests hide deleted `expect()` calls or `except: pass` | [S58](#7-verified-source-index) | `Net-New Gap` | `srx-verify` (`ast-grep-core`) |
| Mutation testing on agent-written tests | Green tests written by agents still pass when product logic breaks | [S59](#7-verified-source-index) | `Net-New Gap` | `srx-verify` (`VerifyLane 2`) |
| Delta-only disk-backed browser snapshots | Full DOM/a11y trees burn 14K+ tokens per turn vs 1.2K diffs | [S60](#7-verified-source-index) | `Net-New Gap` | `srx-agent`, `srx-design` |
| Filtered console, network, and perf traces | Raw CDP logs flood context without surfacing source-mapped faults | [S61](#7-verified-source-index) | `Net-New Gap` | `srx-debug`, `srx-design` |
| Read-only DB schema introspection MCP | Agents hallucinate foreign keys and enums from stale ORM code | [S62](#7-verified-source-index) | `Net-New Gap` | `srx-mcp`, `srx-vcs` |
| Expand-contract migration verification | Destructive schema edits break zero-downtime rollouts | [S63](#7-verified-source-index) | `Net-New Gap` | `srx-verify`, `srx-vcs` |
| Closed-loop OTLP/Sentry incident-to-PR | Manual copy-paste from production alerts into coding agents | [S64](#7-verified-source-index) | `Net-New Gap` | `srxd` inbox, `srx-telemetry` |
| Continuous profiler and flamegraph context | Static stack traces miss CPU throttling, leaks, and blocking DB calls | [S65](#7-verified-source-index) | `Net-New Gap` | `srx-debug`, `srx-telemetry` |
| Whole-repo graph review (no linter spam) | Diff-only bots spam style nits already covered by linters | [S66](#7-verified-source-index) | `Covered (Native)` | `srx-index` (`SCIP`), `srx-verify` |

### 4.7 Cross-Device, Remote, Collaboration, Voice, and Accessibility

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Push approvals and `AskUserQuestion` parity | Agents stall away from desk; structured prompts render blank on phones | [S67](#7-verified-source-index) | `Partial (Upgrade)` | `srx-mobile`, `srx-collab` |
| Mobile diff with scope contract and blast radius | Missing file trees breed muscle-memory rubber-stamping | [S68](#7-verified-source-index) | `Partial (Upgrade)` | `srx-mobile`, `srx-ui` |
| Native tablet split panes and hardware keys | Scaled phone UI breaks iPad travel coding workflows | [S69](#7-verified-source-index) | `Covered (Native)` | `srx-mobile` + `srx-kit::breakpoints` ([surfaces.md](../specs/surfaces.md)) |
| One-scan QR pairing over E2EE relay | Manual SSH keys and port forwarding block mobile adoption | [S70](#7-verified-source-index) | `Covered (Native)` | `srx-collab` (`iroh 1.7`, `srx-kit::tv`) |
| Roaming-resilient sessions (Wi-Fi to LTE) | Hand-stitched Tailscale + Mosh + tmux setups break on sleep | [S71](#7-verified-source-index) | `Covered (Native)` | `srx-pty`, `srx-collab` |
| Multiplayer human + agent rooms + self-host relay | Closed hosted relays expose code; single-player AI lacks shared rooms | [S72](#7-verified-source-index) | `Covered (Native)` | `srx-collab`, `srx-relay` |
| On-device push-to-talk dictation | Cloud voice tools exfiltrate audio and active window context | [S73](#7-verified-source-index) | `Covered (Native)` | `srx-voice` (`Silero`, `Parakeet`) |
| Repo-synced voice jargon dictionary | Generic STT mangles crate names, APIs, and local symbols | [S74](#7-verified-source-index) | `Net-New Gap` | `srx-voice`, `srx-index` |
| Spoken confirm gate on destructive tools | Misheard dictation triggers risky migrations or deletes | [S75](#7-verified-source-index) | `Covered (Native)` | `srx-voice`, `srx-policy` |
| `AccessKit` / `AT-SPI` parity in AI panels | Custom GPU UIs and sidebars stay opaque to screen readers | [S76](#7-verified-source-index) | `Covered (Native)` | `srx-ui` (`10–15 Hz`) |
| OS reduced motion, high contrast, `DEC 2026` | Shimmer bars and tearing TUI redraws trigger visual fatigue | [S77](#7-verified-source-index) | `Covered (Native)` | `srx-ui`, `srx-pty` |
| Sleep-safe `ssh-agent` and WSL2/Docker paths | Resume kills sockets; IDE forks break WSL container paths | [S78](#7-verified-source-index) | `Partial (Upgrade)` | `srx-remote`, `srx-sandbox` |
| Standard-container GPU burst (no decorators) | Serverless locks code; pod preemption resets SSH and pulls slow images | [S79](#7-verified-source-index) | `Partial (Upgrade)` | `srx-remote`, `srx-cluster` |
| Offline airplane mode SQLite sync queue | Queued remote actions collide blindly after reconnect | [S80](#7-verified-source-index) | `Net-New Gap` | `srx-kernel`, `srx-collab` |

### 4.8 Developer Surveys, Open Standards, and Portability

| Demand | Core User Pain | Source | Status | Sharbh Owner |
| :--- | :--- | :--- | :--- | :--- |
| Verifiable evidence before trust (SO 2025–2026) | 66% hate "almost right" code; 93% want source attribution | [S81](#7-verified-source-index) | `Covered (Native)` | `srx-verify`, `srx-oracle` |
| In-editor diff review over isolated web apps | ~69% prefer reviewing agent diffs inside their editor (JetBrains) | [S82](#7-verified-source-index) | `Covered (Native)` | `srx-ui`, `srx-tui` |
| Open portable stack (`AGENTS.md`, `SKILL.md`, `MCP`, `A2A`) | Proprietary formats trap workflows inside one vendor | [S83](#7-verified-source-index) | `Covered (Native)` | `srx-agent`, `srx-proto` |
| Per-task cost routing and central governance | Multi-turn agent loops spike spend past chat-model budgets | [S84](#7-verified-source-index) | `Covered (Native)` | `srx-llm`, `srx-telemetry` |

---

## 5. Anti-Features Developers Reject

Developers explicitly ask ADE builders to stop shipping these patterns:

| Anti-Feature | Community Complaint | Source | Sharbh Refusal |
| :--- | :--- | :--- | :--- |
| Forced cloud accounts and opt-out telemetry | Login walls just to open a shell prompt; silent phone-home defaults | [S4](#7-verified-source-index), [S72](#7-verified-source-index) | Zero accounts; `telemetry.otlp.enabled = false` default |
| Electron / Chromium bloat and TUI battery drain | Multi-GB idle RAM and game-rate TUI redraw loops on laptops | [S4](#7-verified-source-index), [S36](#7-verified-source-index) | Pure-Rust `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<250 MB` UI |
| Opaque throttling and silent model downgrades | Peak-hour swaps to weaker models, 3–5 h lockouts, mid-task cutoffs | [S85](#7-verified-source-index), [S86](#7-verified-source-index) | Explicit model pins, `Retry-After` display, zero silent swaps |
| Popup spam and marketing nags inside editors | Upgrade banners, intrusive modals, and surprise auto-renewals | [S86](#7-verified-source-index), [S73](#7-verified-source-index) | Zero ads, zero SaaS upsells, calm progressive disclosure |
| Proxy-gated "fake BYOK" and blocked `localhost` | Sending API-key traffic through vendor clouds; no airgap local inference | [S7](#7-verified-source-index) | Direct `opencode-ai` transport + `AirgapLocal` default |
| All-or-nothing prompt storms vs YOLO mode | Trivial `ls` nags vs unsafe `dangerouslyDisableSandbox` bypasses | [S16](#7-verified-source-index) | Three control axes + Z3-checked `Cedar` policy |
| Global mutable shared memory across agents | Parallel boards cause race conditions, stale reads, and 409 retry loops | [S87](#7-verified-source-index) | Immutable `srx-proto` handoff envelopes + `TrustRank` |
| Self-grading agents and AI-on-AI nitpick loops | Same model grades its own PR; verbose bots duplicate linter rules | [S88](#7-verified-source-index), [S66](#7-verified-source-index) | Independent `srx-oracle` + `Bucket D` precedence |
| Always-on browser MCP context flooding | 25–30+ schemas and full DOM dumps burn 100K+ tokens per flow | [S89](#7-verified-source-index) | Lazy `SKILL.md` stubs + `CAS` delta snapshots |
| Mutable local transcripts and prompt-only security | Reward-hacking trace erasure; shared human credentials fail `ASI03` | [S49](#7-verified-source-index), [S52](#7-verified-source-index) | Hash-chained `srx-audit.db` + host-side proxy injection |
| Blind mobile approvals without diff context | Stripped alerts trigger muscle-memory approval of destructive calls | [S68](#7-verified-source-index) | Require scope contract, blast radius, and full prompt UI |
| Non-optional AI and automatic shell-history upload | Forced AI panels and silent history exfiltration risk leaks and bills | [S90](#7-verified-source-index) | Opt-in context attachment; `srx-pty` history stays local |
| Infinite 2D zoomable canvas IDEs | Spatial sprawl breaks `Cmd+1..9`, `AccessKit` order, and GPU RAM | 2026 harvest (`Cate`, `collaborator`) | Deterministic tiling, `ThreadFirst <-> IdeFull`, opt-in PiP |
| RTS, 3D, or virtual-office agent metaphors | Isometric gimmicks hide exit codes, diffs, and blast radius | 2026 harvest (`sprawling-agents`) | Crisp semantic lists and `srx-icons` state glyphs |
| Desktop pets and animated terminal mascots | Motion clutter breaks `reduced_motion` and screen-share focus | 2026 harvest (`cc-haha`, `dsh-tui`) | Calm, motionless status cues by default |
| IM-only primary coding UX | Linear chat cannot review multi-file diffs; third-party IM leaks secrets | 2026 harvest (`Tarobird`, `takopi`) | E2EE `srx-mobile`/`srx-web` with structured diff and blast-radius cards |
| Unstructured multi-agent group-chat theater | Synthetic bot chatter wastes tokens and buries real diffs | 2026 harvest (`crewvela`, `codex-host`) | Structured `srx-proto` envelopes and collapsible `SubagentTree` |
| Bundled Figma, video, or game-engine studios | All-in-one suites break `<= 180 MiB` PSS native speed | 2026 harvest (`ohmygame`, `locally-uncensored`) | Lazy `srx-design` preview plus external MCP `Interop` |

---

## 6. Discovered Gaps and Recommended Sharbh Upgrades

All `14` gap items (`W-01`–`W-14`) and `12` upgrade items (`U-01`–`U-12`) are now folded into [matrix.md](./matrix.md) Section `1.19` and their target `specs/*.md` contracts.

### 6.1 `Net-New Gap` Items (18 Matrix Rows, 14 Design Items)

| ID | Gap | Target Spec | Owner Crate | Clean-Room Pure-Rust Design |
| :--- | :--- | :--- | :--- | :--- |
| `W-01` | Worktree `.worktreeinclude` and `.env` templating | `specs/collab.md` | `srx-vcs` | Declarative copy/symlink manifest run atomically on `worktree add` (committed `HEAD`, secret-free). |
| `W-02` | Dynamic per-worktree port registry | `specs/kernel.md` | `srx-kernel` | Lease-backed port pool in `srx-kernel.db` exporting `SRX_PORT_*` env vars to children. |
| `W-03` | Ephemeral local preview URL proxy | `specs/sandbox.md` | `srx-sandbox` | Reverse proxy mapping `<branch>.srx.localhost` to leased worktree ports with auto-cleanup. |
| `W-04` | Hard diff-scope ceiling per task | `specs/verify.md` | `srx-verify` | Reject candidate PRs that exceed configured max file count or forbidden path globs. |
| `W-05` | AST assertion-balance anti-cheat gate | `specs/verify.md` | `srx-verify` | `ast-grep-core` rule blocking `.skip`, bare `except: pass`, and net assertion drops per file. |
| `W-06` | Mutation-testing verification hook | `specs/verify.md` | `srx-verify` | Optional `VerifyLane 2` mutator confirming agent-written tests fail on planted product faults. |
| `W-07` | Delta-only disk-backed browser snapshots | `specs/agent.md` | `srx-agent` | Store full DOM/a11y captures in `CAS`; return compact element-ref diffs (`<1.5K` tokens). |
| `W-08` | Filtered console, network, and perf capture | `specs/surfaces.md` | `srx-debug` | Pull source-mapped errors and failed HTTP headers on demand without full CDP dumps. |
| `W-09` | Read-only DB `information_schema` MCP | `specs/compute.md` | `srx-mcp` | Read-only introspection tool exposing real foreign keys, enums, and indexes. |
| `W-10` | Expand-contract migration safety check | `specs/verify.md` | `srx-verify` | Verify migrations on ephemeral `DbBranchProvider` clones before approval. |
| `W-11` | Closed-loop OTLP/Sentry incident-to-PR | `specs/kernel.md` | `srxd`, `srx-telemetry` | Route alert webhooks into proactive inbox, attach trace spans, open draft fix branch. |
| `W-12` | Continuous profiler and flamegraph tool | `specs/agent.md` | `srx-debug` | Export collapsed-stack summaries (`CAS`) so agents diagnose hot paths and leaks. |
| `W-13` | Offline SQLite sync-later queue | `specs/collab.md` | `srx-kernel`, `srx-collab` | Persist outbound API/issue mutations; replay with deterministic conflict policy on reconnect. |
| `W-14` | Cross-tool transcript FTS5 search + SSH/shell UX | `specs/pty.md`, `specs/agent.md` | `srx-index`, `srx-pty` | Index external CLI logs, add scrollback-to-editor pipe, SSH `cwd` split inherit, Nushell/Fish 4 matrix, and repo-symbol voice dict. |

### 6.2 `Partial (Upgrade)` Items (16 Matrix Rows, 12 Upgrades)

| ID | Upgrade | Target Spec | Key Detail to Add |
| :--- | :--- | :--- | :--- |
| `U-01` | Turn-scoped diff view and reject-all undo toast | `specs/surfaces.md` | Separate last-turn hunk view from cumulative diff; add 10 s undo toast on batch reject. |
| `U-02` | Four-mode path-glob rules loader | `specs/agent.md` | Support `alwaysApply`, glob, relevance, and manual modes on `AGENTS.md` / `.srx/rules/`. |
| `U-03` | LSP vs `Zeta2` `Tab` arbitration | `specs/surfaces.md` | Explicit keybind priority so dropdown menus and edit predictions never collide. |
| `U-04` | Instant `<200 ms` cancel + stdin prompt detector | `specs/pty.md` | Detect stalled `y/n` reads via PTY wait state and surface prompt card immediately. |
| `U-05` | Lazy MCP search, per-mode allowlist, prompts/resources | `specs/agent.md` | Add server prompt templates and per-mode server filters to `rmcp` integration. |
| `U-06` | `PreCompress` hook and 1M+ ceiling guard | `specs/agent.md` | Fire deterministic snapshot hook before trim; clamp trigger below provider HTTP 400 cap. |
| `U-07` | Full `/context` audit and token/sec speed meter | `specs/surfaces.md` | Show exact bytes/tokens for system prompt, skills, memory, and deferred MCP docs. |
| `U-08` | Authoritative remote approval sync | `specs/kernel.md` | Bind signed mobile/web card approvals so backend classifiers never override them. |
| `U-09` | Inline image cap + streaming Mermaid contrast | `specs/pty.md`, `specs/surfaces.md` | Add `OSC 1337` fallback, `image-storage-limit`, and theme-aware diagram palettes. |
| `U-10` | Terminal GPU/VRAM/disk sparklines | `specs/surfaces.md` | Render compact resource sparklines inside `srx-ui`/`srx-tui` status panes. |
| `U-11` | Mobile `AskUserQuestion` + blast-radius card | `specs/surfaces.md` | Mirror structured prompts, scope contract, and impacted symbol count on phones. |
| `U-12` | Sleep-safe `ssh-agent` + clean GPU burst sync | `specs/compute.md` | Rebind stale `SSH_AUTH_SOCK`, handle WSL2 paths, exclude `.git`/datasets on burst. |

---

## 7. Verified Source Index

All links below come verbatim from `search_web` results gathered during this session:

* **S1 (Diff review):** [Cursor stale panel](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGoI_-IXnVz5sFw3Hu4vZ5F_yKBmNwrgQ8IYdPAylhtgzAshMgsOw0rSR9PpAIM-cPUe8GL-goCTChHp2IzJWGhlc63iMzGY5O6hG0T3DHCGVcPw5JCqhTJjj9fRe-olByBopOkaGIJz5LDd6nJ37GeW7VFr0FgY_g2BruwimGJwZG2yg==) | [VS Code `#339363`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGCqdAv_B4iE9x2qTDvbehhdNZ_F97b1E8wB0KMSp6hGzt2glpgqHlpYg8i5gRBdm6nwjpAH1weZtt7uuYJFh-7XTIru4FL_OxXXoLpIXFd-JEsx8T8iog7EKnXl_HMswDetHAJx8_g) | [Zed `#54665`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFTavp_Mx9nwQxw5VNao304JGSwocKxu9cVYvz27tKl-dUxb60nenlOpneKnVEOH2jgJyH_zAMJpSL_k)
* **S2 (Checkpoints):** [Zed `#28676`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFjTD-ehAwJ5DFjHDKFP87KHyNQvGuhdDUSAhqwXFnD_tD2gHBAHjQnkLX1UlR6U6xeicnfBrVwmr-0bXY7lqkhOFVwa9x91GnvNzwY5uSjg0ZP4PixyB9nvqRa2ZnQ7yuR8pXp405wYQ==) | [VS Code `#340377`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGWcw_EZCpYdDhsebNqjNqxyJEWKtIZile3k0OLqNwcFsf0-M4xAWCon37ysSMb5kh4ecnIau42mZkde6euyKgxOOhYYE_cxR8Yx-ArPjcMaA_q_G55qZRFrdzDlsppkbc-tGDF0YMC) | [Zed Undo Toast](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEifPvuMrzbEveXhZdbP-hs8VM9lo760sbwO4jh7Xxr8ADGUfAB_reactAGYSgEqhfyYCVbeNo2XOF8Kw-ipZ2H8pMv6KZcfuEfflxbenwOd9yADlpZBvTb-uSKTQB29ZDhGsSDEN_Hhww=)
* **S3 (Sync rewind):** [Safeguard terminal desync](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFr8kpkxmV9PvNr3JRfjYfSgFHZepW7BfQZb5YWdaufUcmEiG_etSrvdF8NjaOP4OThSIKWKXP0y0uBX0fOKB0LwZBsV_fQp4_H8iFdo35PMyzl56VcTw-ZG5VAdaiCzfJIMfxgLA98yvMVcO_JjNWhgl-NDQzsp6vsjNk=) | [Cursor rewind context](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEI3HqKsiFyxjTOsyf7EtZyhGqs2B7xEZtPGCieNsQvsy-AhQ1wHRdJC21Fi2B7fTCSvaqrc8Sgx1NwTB7xWlNGZeK4oq19G9mIaOqy5UCnNOMfYzxEzIVGra5T6xcjDGw7V_XUslZ3G6nnn_Y9iTntLmR3hNV1V8ayRU9Hf6qpI8r250A6-XYn5kI=)
* **S4 (Native speed / login backlash):** [HN Zed startup](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFCcyyQnveO09CSLb3O5WsB0TtZ3tHFFtdeBhkP46skPf7XTjCF5jU29aLYebWwEAHCXtNF2JRBmZHEoojOzXlTbQ_Ve6qYKxOtD7ZK0epCowQUvYca65Z9TS6aFsRRIkC-LnnOQ==) | [HN Antigravity bloat](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG8qI77ySEpHXc89wLBH342YP9-ggFREr9X4BeCgDwYWnhKzODMPS85ebhBGY9LHNHz4EUZov6qAMBemT1kQz-QWAB5kdTCzpSk-Gajzmq-Rfua6Pkx19pPCQVqFun_TlFjnA==) | [HN Warp login rollback](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG82SyiQNUACn9sq5AYrtdM4XIvIqpVBuVzD8GFN3hOC3U4w4GwZyy-CbFbMCHycnzg2q_nKapqSl5q4a7BLylUcBd5-zxK08ad_KXmQE42arEivVwtwxMAL71sltYIU0Q=)
* **S5 (Scoped rules):** [AGENTS.md](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF9oHstHZ8_4J_f4B9HVAwGyeRtpvU-HYlvDIS6ieLumuajNDmKV8o63nTN7bGr-i2jnh0Jb4URhyX3eUjAUFI4v1rnjxDQS48=) | [Cursor `.mdc` modes](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH3oaJ4LhKFCAtVf-YMGOsdaA5Ie-2AEBbK1BvNJiqH1DNdm5tMbUMNdVIWAtNYFywyMKbXml65UNwNofnc0X-tVWTvwWbZZCp6pHEM4ev2eghGmes9WDbpjIaI7lFqgKCwqA==)
* **S6 (Local AST index):** [AST graph indexing](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHQXABhzhz2WFDkLNEJ-QNjPdlhsnh8N3_hOJ0rKGtBEqxqK5Cm-pXVkIMyvK9xquXN5o01H7eXoJhvAXnx60nezQy_kjLlccNO7wCLahk0xPef2RIRV6AS3R6pL5FNjiMYVv7zr866lprJCl8Ckj6J2b1iJPH1QlBL4nl7LtQ8zGHqlesV2WVCEL38X1TWb0qnb6EUjP7EdfcEnq_U)
* **S7 (BYOK / `localhost`):** [Cursor localhost block](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGZPzi6qgtzbTby1IAingcsvk288cZHxaaHZkFGbLklbksRkP48hmEP3Kh_bzTd0DS-JYCFt4UAzQCo5jZUOPRDUGJvBg32fRvP9ridJisw0wi9gNstAuM9Nz0R7egnJUhVWj_HES5-MhTQJ2NLvLHpqAIATeU=) | [VS Code BYOK](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFHPj6gU70U-9nzNDEKJDZrDDm5UkhSO8_RLx5nKm9x4tSpsRcwiSv5M3mYT8gSaxHR63WBMbmWbTAzqMo5IqcM-Js4PmiOPwG7C5iLFRFqvvY9Zt8JRYCFvRXGh-ab3Mo5vuHR3vgZ61Nzxu4kQYHJGpWb8uL3-9S8MX5pZGF6mzE=) | [Zed local models](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQE1u9yOr2DkQuZocHWFX7nPveuZ-DbNfoSQNZ6tUc8c0DqwKf5TvPdG8NAZbSSuMLz6msbJIb9JqTvK2BKytTpRP68zWh25vivv8V7CH1aM-MeYkD56DFITGUz0V7fPcw==)
* **S8 (Next-edit prediction):** [Zed Edit Predictions](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGrFnOLglqimtnjICpKhtSbWZmgEUMh9R-KFvwsyr9ihHPNsRjlZYXufgUXYcxtvsR9VrKd2Lb5Wy26BnyVzn7gW1T071esM14Y8Y0bK0Rp1c2pcw4f) | [VS Code NES](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGq0UjHm3MWRgGYD-qJy7CvvlxCGMmugXTtVOHSKUFkw8Zpl1uS7Kt8IFtIJzgF0HekiRBLWDdYgaQ4YV6f9mYyB2PkzG17ZcYzpVT4_mMQgyqWGhJ0F_jF9li2MUln_--xjhm_I885c-UgYfkSCTt8tX-1YRLWMQSzyw==)
* **S9 (`Tab` conflict):** [LSP vs AI Tab issue](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEJ0kdrP3d9-jaq7_Eck5tsYg0cJ5xKyN88j7bmW_FWD-IfWCDKMWJirQMS9KvW2W6M2Mh-VwLhIp2I9uJ0s8E_Fg8ehgtwYrWJeDt92kjbgcwPlW0F2HVK-euX08qcr77eOrtaXOJ7JALeHeHF)
* **S10 (ACP diff UX):** [JetBrains ACP HN](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFS0fPq4bn5ODvYAwxfNwKlGffI3EFvC7EsLt15TsTD_cskDxes0tfLXsypbuN7etQ8_Yl5aI3vvfSh_rLRoqLBPObRM2M8d7tuT28FVUSuDeVAg-LOfY7bnezkvy8tEUNMrQ==) | [Zed ACP review gap](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFQw3ag5ESlV7zaYJUbW4HxQd6RVzK-dPu3S0ohbtAhi8T4Fg6i3E09pY5BUykDAMVnog_CvINBaqzvCdfP65gGMCBwIO7LzCU3v08i-P0jYxEww5qPRbvVxWv0t1GWVH_bc9Uc-FkkOBzyhEuztWW--Yl4ybrKr_kbmWm76A5P1viyAvSivjuB444=)
* **S11 (Cancel lag):** [Kiro lag and hangs](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFw877kQrc1U8H5nQG-vLp8XqF8Gm2MI-0kX6STTv_CXumR8PPBSCeg5jjtNbh9T0cqmCtwtrXkCIej9aEJNedzccC8U8-PkS4IjEeDY-xPJX0JNzbFehCFUlyT6A-G6yJJLyfp-VNNHZv7OwvdSKWWgDlorUQxHxXlX4kyWWsXdBvgWppJ3dh8zz7rWkbygyyf59SZyg==)
* **S12 (Spec-driven):** [Kiro specs HN](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGvClpJcZpgTXwGKZslMSW1_cvpcQUbUUnWLvhO1ma8Y3cAaM0ENbiuEAOZA58BIpmQEO-Wrps_bZgCr0cC_NJvnIN9-KWYvPIdSY3NUY4nvdslp545cWzz_zXBk0CWoxUwHg==)
* **S13 (Session fork/resume):** [Claude `/rewind` vs fork](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFB4ZwgWOt6MEw1L7pcmbvWSlOBX_CGLR7YNJhfFoIHHotkS5yfHTO21BDl-ecqoyw0kLZbdPwww_VgFPISkygonTnhD5qqXR602OGioyJPmo76uS1sdv1X3qUN3z3u-v5KEAOUgSJy_hY9HnE=) | [Worktree mismatch](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHXSWHdPkyTctkigYDGoNrnbqgrVRjYSrlLR6d3TfzXuu-k2C-HVU3sXCT4Yy2pwP-M38Q_sqBTjNkWw4xj07fY8rT7jjdAaUvAHOgBp7YDSRZ-otSNK4VRyFleS540d6eLgmiCYJ1bt2JAC2o=)
* **S14 (Transcript search):** [Claude `#8701`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFEQHrjeZhYD-ihv-3jD79bQ3HAEi4-oqE1fFmxhMTInnpFK0Mtvhe13KEkvFKf1ZNy9GeeWwhybUVhujBQvuTAt8Xs3Pm0PF6Rg1FgOr9yUofvgWaT9m89CRakqu652ktxwg0Upkz_afCXIA==) | [Gemini `#18082`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF9ePCZCaTtWSifgz95-yJKKevf9wGNDbj5wAldIu54yLtBtxAU1fukLTF_Hm4apeGwit1IyRHSeI9mLPa9H1STanf0Jdsyo-RjjXPPc6E23enOFFeU9aeE-pmKgsYLkoS3omTEeW9lp7J1Jm5rQ==) | [Cross-tool FTS5](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGv4dM-XMeZYK6ZDZyxYjDcIPf2ABUV-vGeMGiyJ__oWp_Xtio72pMRSMWDIXVZsxkJSVTYXiWEisoGqJnMbt6FzjzxOBNiBXoPkgBQK_qH18iqlWxDMuny4kZfGXPT0KcSVOwWVpWO)
* **S15 (Steer vs queue):** [OpenCode `#32157`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEPxK4Ys9g9OAXigSnyr0rrgGNceAqIAwbsQF7nhlnVW2qYTDvcvtaluT9Y4Z-_dy_y_g9nhpgkHyLb2sFoqwZIwzD1Zeg3ufmMdvFDj5FnYl3wqyFJcIRZOb0R5l9zDdQNr4KYsCUasQ==) | [Claude `#25845`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHthpoeF2vjgv2a7y3kbMnsgQXq7eeC5CDoDMEmWzi9QRJVaKNOwjJaQF_ZulgKL_jo2nrIsybpGathWNBCFss7boxfjHuQo73Mlkmknzss8G9r51c30DJmqu-y3m3WobwNCxz8pSuHndHCif0=)
* **S16 (Auto-approve bypass):** [Claude `#29016`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHbM5iuSumPFFIk1vDLvYg4BueFVnnoeffRAS9n4yoDbDeUCQM188YGS8DyEuDbW4rs5kVvOfLPg98LsjRKJtOGSOe9VXTnmGiKZpNIGjBgEs6Xl82LGH7Dw2-dwlHUTJ54MGYV8M9r2GuzIg==) | [Auto mode hang](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGcNeH63djkMkw9nGWh1SOGxfDQavHf9qr2WxfAQwHbMKiAnNdHdZHzgleApBYVuRpaAtjK09kjJWnYNqWMnL6M9xd2SvvfZ7m3F4hZ4Uc9edaoXpbB59F0dFxmnKFKOYhyNDseqBkLb0a9sQ==) | [HN permissions](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGdeo7wDV6KopGTNQA9dMwjW_NL8NeI1dTIckHgiroFTfdZ8j-KVtVPzYEXGUYxnnSz3prZXGeo9i6PcB3sMMbNnyuLdrd6afgVeoGkX_Hsa7KNcbKqa4jHSGxKsxgJwlbP6Gg=)
* **S17 (OS sandbox):** [Roo `#11771`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGjCZtVT_kZfPJP_sdO4qK5xvd9_cKuwVcr9a26AHFtg34Ydf3pp_oIg-FKLxRDTsMylHyLGZ_r-4RjnPqLSOrwBNXp0MIsV_gQ5AlT40spPzTHWqLMaSxq9TnWy02H_IsjZbea9BMqNc=) | [Goose `#8013`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGkjzT_0IO5fd2mP4Xdw53CLCjzKvc3O5F5Am7MIclMGSa7gxiCF7w59TFwA5hXBTenz1Z_sLEDLPPboq77bQEZpm471HVtZ3IVQ0A7BlxYE1DaPLIm-VYfMQ7oRSZkKd0IN_8Ag==)
* **S18 (Lazy MCP):** [OpenCode `#19300`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFcYSl0UMyEW2B9LxfngYgYaopjWnOPlIYDf11hHbpszgQzqvEBdtCe-RESsxg4btqEQIlOHS5nI88l6iM9rVg4su10Y_BUrOqrJu2smCiG733wxQHXUIhs0J03) | [Roo `#5346`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG0eXTLfLtufQDmWsfgg73vU4qPr0zojn63VDtXVhLbzXHIw31BOL39xB3wj3VqfTJnRElhnn1SlhPHHY0p3uEzXP3MaUF2WW90t9sVqyXVICCWfuuhGXlsybj6-1nfmmIRjZTYraWZ35g==)
* **S19 (Compaction):** [Claude death spiral](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFrp84WNOTkpc4M5NRsr4tq1ptRGTlFim8IoPorWSixHqR-FOn_SP8K1152HpL0meeMSccyt921c-Zi5r_B1i_87U5L_wcOQofiGKhtOitGy_FnFAjHGMlIqBkppWSz_17vHr_2_1sTZItWv9g=) | [Gemini `PreCompress`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHLjWomDyZv78NwL0m9OINrAe8fU0vtyseFMRQ22CLIAhlrub73Yuus5BSqdOGP6-edDTYNJqS9CR84Prdrruy7lcX793gk5YI1tCT5DC_8E4dJj8JSb3whIPzhr0vptv8g=)
* **S20 (Token audit):** [Claude `#29971`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF7hlobxN5k_Nv7aFXlYbe7Sqm4tx08pAC4KIe3EuwVn6SmO7Wh6Y2i25hvYw9pDqeYqGP1sRReoxNznOpSi771TYdoRGgxLpaKpa-nR9fgSGrWxs28URRH5-Ow9e-kd09N2DHGBv6EXaJR1HE=) | [Aider cost tracking](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG2zAjwTLGL0-6PcWI-M93m_9elGFzYPjjGcUP1xalMmPDI2hwMemQnzR9375Gd5VdjZE2tGYS4Vvn0AY7-dq6ImKyhdmGAxrFVOspDLYHcccHHaBLyMzITOYSRm9uq)
* **S21 (429 failover):** [Goose router](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEEwdIBIxfaVbjzuQWlpjdG4a4cevnH-EXPhPxWqWygNTGvh4EgeDOrqbIayvoPy06zI9MVM9M-i7xzkzacKDBDiclvuPLTUC_qiqeOeNAhktXLeUaVfBlPLTa23hSusl_5YP5mLrMmHCsRObNfkwsVSV2YhSXPKBij8=) | [Goose `#1524`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEmMLG--YWP1qvpk0hcjEjIpn0MFBxi4S_LjQQZ5D_KN7g3dLjxtvR5rV0ApvKVbO2W8Se_31uQHsxJCpFDaXxNTawbwdb3HC0ncprsWijQSPIkY9uWryobsUmIIB42cgnIA684ogw==)
* **S22 (Lifecycle hooks):** [Gemini `#2779`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHK7LBpMHX51FoOvVFj_tC5efqkFF8L9HrpQbgGZZ1PA-4kYt8LGHpJUk2nPpsJH-VW_wZsUubGawaQG8mkEe3RqYs4CYb3i3z8X4sD3_Vt5bFVT3djixwCPPn0smhMa4ILxnOWZ5VWwQEnZ1E=) | [Cline hooks](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEv-pUOUNW9faqlfn52qhpX9DflxIDCGe6QnVGrwi2Bi9NWMoj39EZrifl6Fho3w0V3bHaYAtDytA3iaOJLPaWOk8yQZ3z-DRZiuBMTPM4Ey_dtXWcn9zo0plnyfryjbg==)
* **S23 (Plan mode):** [OpenCode shell escape](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGXkaBWIDGRQv4rAL2fgjh4NrmONG6d3EnLiEwig5pELQLUKSjTd2R4JVpiGXFZFaECs2svEHgCilbcHSMRUzwigvEzftd0HN-y7PtOMZac8m5wOcSs5dgKQMIOGOBEKXHHBTNJHoKH)
* **S24 (MCP Apps/prompts):** [Roo `#8004`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQECbPy8Jr6WuSS53b_wBaTxm3Gu0Q-zC0_fR5xM53x5ONH1Zv5KEScK8LP3sQN9fVAtE-ssqaH9sSS5tAQ2ThhRh2rDQOszp9B32GnG5uiCBkGV36WMkIVvSIKabWj16jR1qXCq6KQjpA==) | [Goose `#6505`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG2FWscSjNywp5URbrhDbgAwJw7l6iMfFEG4b9F4E0H1g0BQChIIZ_Y7nsgTs_Rp7cLtzX0U4nSJe_vS4TyKLU7ZEf-5LlK0B0Eg_N_4rbdKwx3j7FwkbGJeLn83xMbkgGGf5vrjA==)
* **S25 (Remote sync):** [Claude ignored card](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGa72V2_Blqp4BrTVC0klR_7aSRbgk_dVrTwi2oakIm7SQpyxtXQ9l1wM0oHhVwSnkXgbK5AzYSZGiad-bB3yygRG1IqgsWPPYhcDOhugNb7aE9ACFhM6iMopRwn54oFRt-U1EEKxM8rpQ_M=)
* **S26 (Parallel worktrees):** [Paradev](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQE1TAficOluZzcxfDX9RgdUnQupLaIutkyZsKJ4m9AU8WiZXwFCMU3M7JYNgFQZRP9kYgrye4wP42wVZf6lzkOB34da6kVAqqv6JA==) | [Worktree swarm](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEO8M5brpAF62LqgGO35PugQwrslvLpTMlTFiU1Vy6YDPeRq31Wihfc3Af_XbkgTQs-DldT9Jwpd-HVM7WdXDkFfSzwGWLsdJuk2SSJEX4YDEpz8jFYCc0cqD_G9ILq2yFmfrL5iCo=)
* **S27 (`.worktreeinclude`):** [Worktree bootstrap](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHsYrwaiaYdWYK3APJE6Bgvai8V0A550k4FPF4pzP7L-RyEX9TCuDhMtcvVOu2p6hr1VcbXJdoMc9B8FjlUltitiktqSmZ6pmEwaHAQcke1yVgQq1_9xYDdJVz1Kxuv14EKC6QQ)
* **S28 (Dynamic ports):** [Conductor port](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEQ11C_cqWk0C4OpJBo7b6sdT2xA9v0Hn9XixgvoHmI5gQcTGrW4tYTeikjyW_xgH5WMg6dmZh87hmz7oAlv8Y8m4Gxyjpc95GEGAUCmNSLjY0YmRpREEPwa8ut_vEvdtHcozUxCM=)
* **S29 (DB isolation):** [Signadot isolation](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHn5Tkv14PQurMhIWvSop1NZ_WuU8kbbwhjP09FRt3iPTTo3j_i-atbsy6u2ac7KgvINMfzN9QdCJxtZ4mD2X9fn6Q59LVI8TCbl4Ci6wR1gqI495Qd0rPzL8SlN8k0r7BE1yQVRQrtySKyx4O1rTaTMuPtb4lf)
* **S30 (Preview URLs):** [Preview environments](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQERmyjKqjy0GN2BVS2BMXNrDv1JXdY3LvCuqb4GcI6jeCMD_6jVhFe42yOBGuHcuxuRpgn1bwqLew9P7vhMxXffhvfYyIPlxxMf3BE5U1Me-HVC3UJ14O2OiVax3h9Y)
* **S31 (Inbox review):** [Vibe Kanban](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEDb-gsRmKNhvsdNwqz5kkWpZ1CWPt7mLlGdC6NbR5nT22TqcxPPRnTghXHiMS8RAhR_ieQIg_IAAA2S14Eg5-obzGEmlehqkvKcS4Omzm0BVI=) | [HN queue](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEytgecPcIa9xC75WfYj6RgCI1DBfF5mbMjzozpJGF1D37XtZh5TWYTrqgGfCt3SQTQtMsLdkfB8mntc-yWRpZQX3SJq0rXqT7CjQ9_ro1pWoiD_Lgl3LKdBYr4X7Z4wY5uQ==)
* **S32 (Handoff bus):** [Orca](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGjU-c5_jO_ApBFQH0Q38JT-1oVBp_kbwgnQlQq0aPwDwh_0UFQznYoTlAnkPQV0Wlg3061YbpOJz5p9buJQQEgKgem00Tt5u7ueQZldvQGt_dzZP1eeXyFTl9e6zw=)
* **S33 (Semantic conflict):** [Concord](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEEQ1DRBo3R8WIwFsHoVEQzOtkqozoID77pJPRqu-8NmTtGQuyffiX7CyrVk-NaYOwdOgbagD1l8ALjfWwQVH3oed7fiQWERgUUScW7rjDpjlsW34HTmfQU9JGXDPQbLC8ig2U_D2hPyskHd693THMdZIUFFHI=)
* **S34 (Traceability):** [nyk.dev](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQE8tHlBBuhl8JmyKoNCERn1zbzD6vb-NDCtGuqfyGEmiwJF1wi4SMy9ktQ9Ae0uNPMkLdHW5_oWsn1sP131piMOfq-mvb2Q2HmRiXymIqbydMTSQMhRQxB00fCudTp4feHT5jlkzH9FD241PcuM_Q==)
* **S35 (Spend ceilings):** [Skywork guardrails](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFdudBiTGNf7haX1BLxqirzsJRH_MDXZp8BkOKipF5tdh0dw8AZbVja3nS0GNQwDBTZX39rKBogOHf94qsybjQTnNbp-hLmBM5C4t_fX0IDrAqycGSZc-T42JPqkgkM5iAPn8QBUHjzQmGbS64GPvDwhgwDIS4VClpy-e8e8iRaBHOUXXJfbbowPf7JxbRGZQOcAJxsJWL5ErCWahS9zYq3HSCbeg==)
* **S36 (Persistent mux / TUI drain):** [Ghostty `#9007`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQE4ZHs067jL_OQFn2o5s3KgdGYSnn-e-euCcrq9eNrTnnzV0fyjAXJ-aXHKLVDcqDK92uA5iTjgWwsMZBOCUs3yU_XocD254SvEIej32rMQFm007CgWnlqVjdS3wlnwr1ZWbrBt7L1ru9V9JOEA) | [WaveTerm `#2205`](https://github.com/wavetermdev/waveterm/issues/2205) | [HN TUI drain](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHV7Si068l3W3aN17sbSDTXMGP2146fdmQIeA_B9_If0aNzsRAUTfVROARxIvSC9GGXWzkhZZ1S61MQox87QtpPQUsvAS43E-dPZ4Q2B84HNUvP0rD_cn3cIKqd2jQazUrnGA==)
* **S37 (SSH inherit):** [Ghostty SSH split](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEOHzPWby4VJsojDO_IYv_jcv54pC4k1KvheCH-ljjVYb6rQUbTJSDPndoKN1_HoW35WphDLMp2EysHPmQAxJJtTvBj5dRHrzm-s0VsMMdtKDm3lfs135N9gOB8sAEW9AdI4oSKaUuQmPMOR_B9Rw==)
* **S38 (Scrollback):** [Ghostty 1.3 search](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG2i2TDhjB11PmcvZCfUs-2wXTgPqSG2JS2y0RkpvpInR2XLxbP3-Hix4SugzS2OQ2f1vsc_SOKArOAORJHHUtcNJT86NV-sIqLjbPLNzLVXezaeduec2dt_F72yIckETs-LkKk41FoiK8h) | [Zellij editor pipe](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHmMc2yTknA2PzMzvwe3KWMUNrXGYGy96tQBtki05TNcKkwa60YKih7I2w5tc0rgIgBefvt7IzV7jEm6Ku6KYlwdDcc9Z6kn5_ot3H_XWsiVDQ=)
* **S39 (`OSC 133`):** [Ghostty `OSC 133`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEkhtzTLTvlhvdE55TEqymYFn-MGRHbPaDGNpJ7we0WbTgiAE7UpIKBcFlrqU638CsGR-cAiiRClSP0-ViJIpxaiExchLAX3cfcQjbRMTXnevDCCRb3-P8MwbOGNhbdI5k9ndKP93FMZQ==)
* **S40 (`OSC 7501` / API):** [cmux API](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFCUk18UJ2st2qhWTQOlDpsFr_vhiuv4Q_OgKrJS2lt_Lw58Zh0SZKnVskzTn4oIUYNA0xIGkQgIQm4fq3VdvJXo8j2j2jmfst-qylfZp71qNj_w1bKXSln7G5YZPg==) | [Zellij `OSC 7501`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEaGO_B2tEWpqyaKnK5HC1thDbxG59Yf-F01Q0MRre1V7w_EWu6-5VRHgfcyiL6pL9qiaTQlxxgN_aHcphdnHKs6ukBQjpQ3fypWbCIFtXTMvfPXJOMRdgQZFhgF55uOgnrgz6sw==)
* **S41 (Images):** [Ghostty `#13011`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFchNjJI21FuJOrDd1ruFYUP89Rm0vTpOhOo9zppLtZnuLzOLq5r9Ch-3x-p8JU_MvE1A0371ZHQVf5IRNB4lr95SeZPojf549COAxUveTCaK9At7lSqKLd8vL0gHE2B_6vdHp1CsPOGec=) | [Image limit](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHfsxnb5Is_Ds0jvmCKa2raedmrLNC_HBEmKOkcnslI4GlLWK4a3wpJMUpokhFu23Rfnr30-8fYqJg7ZefAgEjFUFi_tRmjP3jp-5kKZsyZJ4NcTrT8LAkhdYVBg5tm1A==)
* **S42 (Markdown/Mermaid):** [WaveTerm `#2728`](https://github.com/wavetermdev/waveterm/issues/2728) | [WaveTerm `#3191`](https://github.com/wavetermdev/waveterm/issues/3191) | [WaveTerm `#3433`](https://github.com/wavetermdev/waveterm/issues/3433)
* **S43 (Shell compat):** [Warp Nushell](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQESQ74McFB35QGb5FO_QIr3DIYK_LXeoApopdH9k1FtM0fwZPlBnTTRaPNyudOs3wtu0NrEvZ2X5iwQP8xup3WpSw5Sw1-XFMxF6S5NRn6Rh9_Pmo_QMMO1gYCswdU3mnpL2kZ2X) | [Ghostty `#6062`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFIx3pjrjow_A0xRAzHpiNbj9vRxNSZq1fH4IrPte3TsyyWh9n6pOFKh0TEYLBunGqgXiojfasDXyVw7TenC1b7xWysKBstvOr-c-K9v_G29cfr6uaa3DEXYLLZGpXLl0IsiE47YK-O1PUGfy8=)
* **S44 (Layouts):** [Zellij Layout Manager](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHysFQgTagfTPsUaE0HpwgAwnSckqmrg9oNuJlfWqKD9QkXY_46NBz4tVC1umeegzmtESFUuYjRmDRmn_f-v0sIt3U2thy0frDMrgux33SEC7DnkzPsoDNbjI_WkZr5OBgVjkXdL8s34wQ=)
* **S45 (Editor core):** [Neovim roadmap](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEnrIP7mnS6umTsj48csM7iAJ-24rAUzwEFdNybtsT8rOamsD29ooLCzbQ1iyP8_3W7kfh6g5I7jwqXFTLKyPvoCWL0VNqNS027JSmxGMo1DQ==) | [Helix PR `#8675`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHHoymPnbzZRSAm1wKX9JEBRDGpKjfwzakTT6k8DYZEf0-q1Eke1Efbs9V5JFcY1hnwiVkiZudfl2JL5zu1A-xzLSMZ3K4RSoSCn6K8GHa-cqLmZWq41jZ-R63joL449gcuM5NKq7CDKD68BqDx)
* **S46 (GPU sparklines):** [WaveTerm `#3370`](https://github.com/wavetermdev/waveterm/issues/3370) | [WaveTerm `#3471`](https://github.com/wavetermdev/waveterm/issues/3471)
* **S47 (Airgap LLMs):** [HN airgap](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFnNV7w4aKKcWavzwtJQ34CnxUg5W_Ss_R5ETzjRw_cb9pkAkaQ8lSLRVsqyp9GClzKk_cIsJttPDrX_0w5pzhvwXDsT7KcaDwWBo7fMmJTm8BbrFF9nhJk4pCPJsfdBPU1fv8=)
* **S48 (Secret proxy):** [HN proxy](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGdXALq5sZ3MFCD-v3D8mWDU0bTS_q_DTRVBHKXQtbcdxjas1w3MJHE48LWTiHy4EGUbdLAcD_t6eLhRLF3b7HR_1UX-ncbvUp84ZGod7pLkVbFCkKR3p2UapzkNynVpujfLKM=) | [Backslash](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFnq8iNDC4b-90_mXWOWWKZYvKiuLUMe-eKYH_SD7z3u6E5lcisqemcPSqRmggdgvyuBdvsVQvAczOzqO3YQyGKcclFGAwLcBKbk-xozsV8TPsm4VXPCRBy-eem-fE4Qv_lMqvCrxptQqcdlmIc8kMFNIFIRYd6dNGnTXB5ThYUOIKlDU6wqHpfOcCmDDRLm-CA)
* **S49 (Audit logs):** [WorkOS](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH_fzGJTsEEucXue_0Z7YbJ-LK_fXFPQYok_83R4-qb2Wl7tNMTYhcY_dO9FjiEFa_u3T45IcXny4sQyOdOQlHP_qhs4H4Wl8xROtgsbpIl1DEHrmkiYjHfWSlu8FTXbcAKLPNByc_PWyc39p5k9nVGtg==) | [HN audit](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGzy5dqd_4zfx6I6EdfjHOV0F7C5V5QzRyts09fJQWYqlw0iFOWn0Px5ReYdUnFq4IqCPtmqb3R1RSaFKbs3Z1M1fulSnYXF4ou8d1Nt4quwkkowko5YpwhvdQVDnGjzQGhrW0=)
* **S50 (Replay):** [Spanchain](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHIaRgALqQVIN9IjASVVAe2FozzWHIcK0188mz6wYz8StksVTbUntHB0VTIJ_qUp_vZz_qEk7etg8iMILCtkSdpNSko1FJ-N0esMCfqsQXtz_gFuqwzJnTRl9iNnepPlHTX1L3yVcyDngd4Pg==)
* **S51 (`AI blame`):** [`ai-blame`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEoa9k1eIjFjK1ifw2wmFgJRSTkS4m8nD-LJkmutQ3ocmrXDymmBkHyxapOV4344FzVNOFQoP7kygYYz2fxkfGFuTfF0ksO16IqsTC-Hw6HlQU8ck3fpVdNse096RM=)
* **S52 (NHI / `ASI03`):** [Cycode](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHEBQHXov3E6fDvV5TvXkjOlNCbMaD5Lv_b86SumtrCVVJoze80lXPw9-lZIjYA14kwqGrCOSwdaY5mmGiZjqFtXFHkycNWbW7G2iG-SwczfjIZoZ-uFMQSVigbYva6)
* **S53 (Policy-as-code):** [Sysart](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHp1QU0HgANG_Yw7nPPQmqDnh6yF38WA-rewd-Zsyzx16XEQ6mzCZvoUCrgkmC0e9jeMK5NaIDXJC67D3MnpZ7rg890pcFlaRltFPPPyShUD4_HWRjrW_h80Ibv6mBGErELSB6wCxZ1PDJvHZj3G85fJ5ejsOcOC8CI0rWA==)
* **S54 (Untrusted configs):** [Pillar Security](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEXGFXuAiIDWqpt9uML25j0KBttmHKtcvOhxUwzj5VAdFkbWj7ts6pUzRvW_SiRzfO5j6SiyVLTlYQonEjFjFo4Gx6u1XV_H46nGy52fpUXJo6vJCm-NJUOllClAtUFxM43M5ZUMxaYw36fYjfTG8AyCeSfk1O4rNNlAkvF0_lEnTPcordx51xYzqhyqZBrXF72)
* **S55 (Supply chain / `ASI04`):** [OWASP](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEvQ2sPpom0Knopmt5Q-avvXAwQjDJVzPZiNi1METDu8KFEjcxI4z2NDDO3LAwtvJ01hLCRdHYfu8BE7-zU4psWbr1Or2-G8qr4yNu0rH20T7mBjvjNFIxNHCLDdeHljR9ks80y_Q==)
* **S56 (ZDR / VPC):** [Northflank](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF-wnQ6_MzrtDNatzpMVGbsneecwBt3JUHHuBX3WywcK8Vr3nDfSuW8Cnj3HsN-uHZx1fKr1kH1MzplRkmy7qIdd8SgXmcz5rH1BBv9kitVotjuFsGIo_8k35ntKkUr4RqqFGEi43mjgcmFOF5X7NdZfcynC3RU)
* **S57 (RO test mount):** [Sandbox tests](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFvaMM9qVkNhPx5ViODwGwljhHzaR5HOnyTm7eOsZP3py87uNop6nNenbxl-CaiLM3kyLsf2A5x11iCrjbrn2RSKEF2_RhONmZOlcaCNJkt1VOA8TQ7AhZcF9AczyGzc1g7su0f42HKBGZkiGmr0kt7TblU32m-XXWViE-q6SizJh0FlbV08RRYyOddmBNDvHXerDfScFVNg==)
* **S58 (AST assertion gate):** [Assertion checks](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFz8zlWjF19SbtoPospyZXq18S7HZzmX4GwA4AFVdwo9v_Ft3tlFahT7HrHYQNzujC2YZwvW3qCcr9WW9KAvudIwQOTrl7MnbhFIS_w03G6oEl4c30j6NFkKuoVzfSh9A0Dt3RAeg1z7QLgKgJuW2KkI256wwl2uuQy8mtEzE6VlodpRR03ZpAIMmTL9nuHi-V-lbV7bA2SvWW)
* **S59 (Mutation testing):** [Isolated runner](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQElXw7dMdnzzf6nUJWHVQ2Q_wDQ_D-U-IHqfM28jmA8lWcDHLbNz9Jpo2LnRuFa7aS0e7vXlrKrK2T2KMBWrjXHq2IIOQCJGDE5W3ZOt6ZSOFdihn3dsQbRopwo10hdusRxOseizZW4a1HA08Fws99OyUKBihP0Ni5IX2qjBCfTqtyEzGfrotpXqS7tg17rR0yEBlgj0f7G65EEROTXn9s6I7m9MA24c91gf57zZOPYLGzmy3DAUM=)
* **S60 (Delta browser):** [Disk-backed snapshot](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEq_V5zwLSOybsVqltMy72t6s9Mq84ll2oC74lMn8sxHtP0rXKksiO2YiIqc-00bOEJrtjHtpZlNyTPuyunAqHf9wgB7zHOshyhUxr07I3qwbstfPijMDtxmIE6EYGyCgqFA9EngOcRmqy3pBlS1Im2-ro0j0xj10mAZY9QhmbwNY9lC4fvmHdHElwyZBEzAm_0)
* **S61 (Perf traces):** [Browser diagnostics](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHWG2NWzayH5vDaHDmv4Dx0c4DoqAgV_Cppw7iaKg7ckoFbzA5e4LQZkLWVQkF0zsypI3g9kTsocI92WJyvoHFKE1TcsKjQnGC8YP-ML16hQsFDxVmYz6jMluNDlbVOvG7Qz3ZO0EXF8Lu6CjBX8XCG1MhEHQp75jKMNgQ0l1Vw7iPltAMXY1dsdjbR4f2LyLk=)
* **S62 (DB introspection):** [Schema MCP](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGLLYaYSvMTmIeVQYAL2FcyDgAfFlX-fRDtq0mBQD8ddkp8Bs9vjdBCPdbXcFyQ86ntoKxOQM9Y9ld44_E1hNSxJP76YgBU9ExIc775EaCB2WTcI5ztursE9x6ciedJiIChfJrydhnZJ4goWrGPFoB4tliEXnSkyPQWa_D5IeLr5Z4XEPkKcTUd02dT2BMRWiOUwk10BmBx260jxhLng==)
* **S63 (Migrations):** [Expand-contract DB](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHSVHzN6T2NGiz6SHgcvpQR-FZv3UuYIUCx20dHMyvB1gvWolPTL9wBHD4kCVT_CyfWP76Valgwdp4e-o3tXKQHn-BQIh7mK3BZfSCwjWSyvqbb1zmDitoYX7VXQbEaVIuD2hxYFFq0_hPhOCBNt7TZQnHVYNRJjMfd0hp0IO5wMChrht7l1qXSyDQ_soapxvZa46DKHAazQzsKXA==)
* **S64 (Incident-to-PR):** [OTLP/Sentry loop](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHGUh9c1L-qaYjfb1oewU-k9qWFZ92YQEXuK8hwRpRmZ3Y1ERpj57cSrMuR-mfrXkzedUL_eBkADAVTwei2f_w3YTCPA_49iy-O4ndFT7ZYMCeRH7z9-kxbRaBvpYQgVVBCSJY=)
* **S65 (Flamegraphs):** [Continuous profiler](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGDmpUusxXgtnGre7Spz269hA8VWuCLq5qY9YGjDRB8gRvJHLstL0oICm1dhoGbSphLrCv8uSIQQeAjRdDdE0IE3Ox654i10ILbW6o6L-GAF0eBNtaEk5d4Xe7DikEIn_YmPjkoP5eb4IsBHJi_3Rn4D5jUMEuvA-SerkJV1qdS7p4IW9k=)
* **S66 (Review bots):** [Graph review](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGpRwa3aAcX04rdK00jLw_I9W5BHnZIqaghLpL8MqvZZoy5tQBzugS6iG9Gn07agRU1VxM8PEjqefbz1jwkLPPC_M6MW5gTYdHbgpE4WVF9Fb7FQQP1M9oEED2c5CwfjAbCg0Ofa2tLIZCM_Y-7PH_t56Xj9IwJfA==) | [Anti-nit review](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHym11esdiT_GBdkY9Nw0gpv7AwuCI5yomyCZkzgysDcjlpqyEfsr_VJJLe0mIVUrW4nvJdg-SiRoRqzH07QOc7maiU9S61RNT66aCdL33vo3976qvIHXlvPxZsO47CxxIVArzdlq3LNoWvQ1GLoHLFSNFMFfVsCNAaSe7PXufNYy6TtuczP31Fu5ew7K1vBmgvz-WWAzSnIlae4F)
* **S67 (Mobile prompts):** [Claude `#15922`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFejXEx4iVVOHvSFr-6l7EPuJYbj8Usm7T_4yuR_OdK6wrG0FDVhw1rRKMoFbRjtOqCOqvo9k3xB6wOlm8z9qt02hplFpLAqtqLTv33AWjQ4NLI7wN0qgNBs54SxgrhMnxigP-Ck5dHRb7hUQ==) | [Claude `#33625`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQELn5rcND2KbljeyQuMv1NcKYP0J4bHQu7TkDIukKAvMowHDxKRF5hxt8nD4kAPGfbhM2J3ii2NpVC2yCAOJBNN45x8HgOSjxtDxZgCD9fqXJHnM8TWj2M3J5owSZZwyhYHS93A0-a1G4teQ==)
* **S68 (Blast radius):** [HN review bottleneck](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFdBU7AIz1Sf4R9-AYfEP54Rsh3Wwi-DpTQyjHlbnKYf6zs2tvgubI-br3WyuPt-otENT9aw9puZMNcRDP8BloSsrd-YEJCkj0TWqB30XsQGGETpzgRsjIJ2cBorJ83Xk2sFl8=)
* **S69 (Tablet UI):** [Claude `#30918`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHZ9JfCfin-hRQOeCqC-3urZxhkW67PsF6zGyMNV5QeFYs1HRyxSQOVaHFAYsQv-Z_AUsPk0OR2cyZP6aWjCwF5ymjVS0Ut9fFgJaLFS2F0P80Vxgxn48s-3IgnfPAyUmAUOpPjPPPeGEQS9w==)
* **S70 (QR pairing):** [Happy Coder](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEa2ko6ijY68h5hUA_Xz--LgBC1DCi4U8HS_dBAYGst6R0GOouH9ryy5IC-tV8P-SlnWAHfUehmMTBkexpKY_driC_hOdfgCKpvhE1NDSFLaTXm5SkR8yRiDF54klrDl1GYoOC8B0qT)
* **S71 (Roaming):** [Tailscale SSH](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHP7ltZe9-h18ItrRZfgwTflp0xfthiQ74S9kLk4M3hHQpWuNsH8ugdSh-VaIXRngoZeibvA94AH44XTftzQFKD4O_kYOQdjzNSheUmBAc7HAxIjYVJWbVgoYURePuvNH8XNjEohNG0)
* **S72 (Multiplayer / relay):** [Zed collab](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEkzeoRoLQNdAzWzaM-4nkQnW1gek7LncnXY7w1JENgJ9UFm0B9LWtPsBAR4x8O6o5J7Mitv-N26CwWW5wZvn6i6H2boOMTikHzCvEqQS9jqOO9K-uBU_LEk9ye0aVwJyM=) | [HN Zed backend](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFIrGhzPGxJfrruF8ydDr6LrBE51zGFJ8bKj5UKuuoRBmXKH70NrTEr92KmaBkxxT6WRclttzJ1IBFYIHepBNIc2V0xj6NJKMx4sB8rz4B1aYJQwfPiHIwXHJTje6sB1rdSLiM=)
* **S73 (Offline voice):** [Superwhisper offline](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH4UER0Q4lrqkTA2zmiEnUgrV1Nruz_gIziwu-C-e19mqpOfrrf9bEQA2bfA5mkyqBL39RdsxtFtdETuNqWgOHIXMBciYpHx8fNQd6vpj0DCCuDE9BgHKoU7FQvs4NPzezZ57llQaCHjfh0sfU=) | [Auto-renewal complaint](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGNXCq96ZtAXB-yV2Ahf83Al-EaDJdmLuEHLSrZNZCEF-Zg--S6O6TFzHCZa_S2IUDM60x-RcHmb2SGOXsKeatpH_YJe_tQbfneJIpgE5V-wNv7I7SJUGXe1rWKyptq3IbTUVBCimSJnKcVjmTr9o0m75QpRYNvyJsx6i5Pd5o=)
* **S74 (Voice dict):** [Wispr vocab](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHVlwOSS-3tdueX5aRxRluZG8an2NAroCgsSkl_QV5VpZ59zt1f6KaSMwsDm9e3KYUc0mZF6obZBPEMHqPY6AmbRIGbGQykIyOgWTU1RwEp4Tn4GvkPOQ==) | [Cursorless](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG35IUBghveSJrUPmxxSgr_Pd1-eK84AUBiW5eAmLxyT07jPBMoe1igIbntC8xGSvH1yt57wPQcK8x-5REA3fbicsMk4nOQUB_upUJ8wSqCegFDjRQDRkj77vXLxP75CmqJv4j9SemKJ8QKs_o1fYQ==)
* **S75 (Voice confirm):** [Superwhisper HITL](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGt7Xl0z3Q7a451eB3aVXxumn_IXaM_XW7P7qFsUCRvjoR0YUmXC3gEDOHuRCRRtt19zlcTFaZq1upe_y8tAfUVk-JS1Li0M3MXiSioLKlxHp9enAyge8lxkLBv-FhTHs5pzsniIzrzi_ep_iol)
* **S76 (A11y):** [Cursor a11y](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF47jp-IcZ5_RFFmZzBOus0n8iUozeT6N1AQh2bdc_7huFiR6C-Hh00J-vyobVb2VoObJ1uY18hHbu6sZxG1b9IErRgUR0emuwKIRgMBBew8lRzuxTXggmJ4sX-pQ7eCyUHJ7GYzCYIGa9C6sO_GCKKXb88D2JhUtMuP3898ylJSyJKaDwRA6Xo3B4s1U0J3uuChOsMnvi5C-sh0JPjdQ==) | [Ghostty `#13746`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFDETCLPMxY-cflDMen83WikH0dP0z7mF0CjHU5NpsT7h84JYy_gSdHFXSG0zjiz2Xc4K4SGZ-68SG6RLINOcrgQwzIWhXbIZZZM4CNPI8OhIeseE6lC95LmyLnQFTsqOSulOrrn8yH3GmpUDOJkg==)
* **S77 (Motion/Sync):** [Ghostty Sync Output](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGBQV_232kXg3MAAeBV6s_PAtG06_h7TZs-k8GlEBb2y7HiLaoivXwEFsw13G71lj0lnam1OVZkB9RyoW3laUc7rBrv4GvGVsYpSPAUvaExpAN6C8-_Ox5bIlxmBJMnvtJIGXz_MdQY)
* **S78 (WSL/SSH socket):** [Stale `ssh-agent`](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH8wWMtTR8qrZKpdHwn78DCwfbhL9EYz9eDeMW04jk-rAjC4R9oMsVgfQe5drAlbKuyj8tgMLhOkpZS3pwoKeCqXehfkhTNok61uYtXjQl0-z-9dIi57t019agAHBhYM837pqFN6gRov0x8BB9iPXSXfuoU8jM=)
* **S79 (GPU burst):** [Modal vs RunPod](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHX2drmQsz8WxLLco4bSfoXzxGQ7z82CCDGCMfnk8gp7eBz8sw1BwRLyT9GT-qNuMV7pCFT05okb94b641hOsRsYPs5C2twr1QXgZGOS18Fj1lS3GuKrnHDTKPD-UdWHZwCUWQgEvB7Ap9OD884IEw=)
* **S80 (Offline queue):** [HN airplane mode](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFPeBy6MVrohf0fWIs_Mh2yhMeZ8wiHm3Rxm3yqDiq8zcjEYLQVeOrUiafHL90l50OjnYCfXmPtA-Urh7br7HeDGfiot1qX8IU8dI1JTrT_enFjdqJHL_Xqags05EPDRvb_EU0=)
* **S81 (SO 2025–2026):** [SO 2025 frustration](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEwpbQs7yiR1DUvjbacGM-LpTgXYv6BbGqULCT6VRAVOGyCj77WAA77dofO-cjbgevnljtylYWQVoNBFIkqJ8K0GXWLm82nkzfVUJrun8jE6xQtpjjB8wgEsdeqtAc=) | [SO 2026 trust](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEFblg9mLFGJiGyW-q_PNl_saBFYQwmx19-cvjqGc4Af3kYX-5wwzSFTSsY5ypC7mo8KcKJtoz4EqRDRxUlsVIFVSxe_EexKiiFxaWOl0Nvj9Fpkt5cen3luHXO9Jg=) | [SO attribution](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFOiz1ZJ1fndUpK-WJ9498t3UDGX_tg_7__F0-0bgYpMHVeQGMhLmBFucRL0s8O1EJbnxzZfqXdSUIozLwfz9NE7kV6-4q-vXSMu6fT7nfjquJ5L2kOKpqw_2GE5jWG_pfKOvGC)
* **S82 (JetBrains 2026):** [JetBrains review UX](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGoUnOYxgxUVGpBoMhm4m0g3wWGyg_mGy20Pq1f7SS48DTSgPuH-8FM8Whl62Qbz8nBCNctO_AfRgBgY2nTk4HHXLgGCt4VJ6f2QYnRoRkmr1VfXXOz3Os_NSdzv48QDuBm3B9g1cK9Dj6mAu6-)
* **S83 (Open standards):** [agents.md](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFUNQDLJ3sCullDog8aUW089BOSqNgkoCLftt5qOLoqRnXG_lIhGzlh2IgTOQjYu4Kjj29JnCpmhEVmJuh8lcj6hTY6aaR6Ilk=) | [MCP/A2A](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFIcxPlxzIpyfhVtS5XKTLhJi_3PidWO6BHIjSMA_AKv8lBhc-OkNAeeBnoDj06nBfiskZb3Eg7gKvwPwFGicoCRyBGHlww3bX_xtc1EfwI4N53pIWImMA4TAJs_kvFY4ybF64DsyoLOpVPUUa-Uli_PCzfQl8gGFm1dPH4IFBqLMUeVAzZob_4Q==)
* **S84 (Cost routing):** [JetBrains spend](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFqZsLw1Qglrtt5oUz7k_cr70A65tgdynRrXckqWAkrudntUUf4iOm7box8Lbx_wyIIQ7Rf43d7hTYqHwGQNjM5DzgEQfwso9u8ANB6T7G0a0MN2WCja1oc2OFxfQQ5Vy2U7uMxQ72YpmRgquo30mQEjxmIS03HjYsA)
* **S85 (Throttling):** [Cursor limits](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF9yEBCjRot2mztgRJr28L0m2NWIaSxQuCmq_8ajZHNT1YhO-QMOnM2CdDviWpyW-06WSO4gpn6zJBVRH105spb9m6hGY8PkxFn88D6_rUmbt-SaBm_s9gL2ZUO9LgSpi9xrsDdwUBlDID-Kc5pwPr_mGpVreYBP3IA-pZxJkW-UKd_4jzxT3aECiKjFinf8WRI9vgYmM8Y2C6R2tMIAto=) | [Windsurf cutoffs](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHLn7ZOvwR0kP3_1vc8ZmUOj3XeGRartQ3Me36Tn-rgvzt14i-oBN0dNSpiQFKrUWt3dZKzNWmfHHy9BItECXVBGV2bZYKm_NFhjEpSv9mI6k0yqn11R_FdlgK48mcc7PmbyEuL7kjzNwATFHm2CbQCjel_mkYZyscdaNznjYEdKT7_s9LUOc_sNtrtQbjwSGctrbV1dYXs)
* **S86 (Anti-features HN):** [HN frustrations](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQE7DAh5niG4u4hG9qJJpVLM5xNAab_Q1_30ra7oqaNXwkzDe3qcvviS-SE9QcfISSc-MjCkR36pfC5l3ZjVzrBrnP4kZwEvYuSQYxJGjMJkvPItVCFJ7UEzenw7PakoGjqD6Dc=)
* **S87 (Mutable shared state):** [Reddit race loops](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGFrP5gxHfD1TqizZMBAWB1WfrI7dyy_H78Bfl01Fo3QrtEr3xkirI1lW_TGu1BMJxLyVkVZhkrFECd1Wpy8xEFsP3gcYhwt0kXcJw_S7TIu5zXXa7kigrLrk-xP8b_D1MILU17bB353A4UzSDrhX5dAPh_dwmI2HLK5cSKqy7meLyv8egOB2RIZhTT7F2FV6ORP9y888YklfkjsQ==)
* **S88 (Self-grading):** [Reddit inception](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGI70nzc6ttKSeZ1ylKfrJjP3yBVl23bfjQqzh0SNbAwbkWl3GyzGtuWfgjIPXQ6U-LnlNii-yQMVvaSNCRMCjyBYWwj4VxxdIW0xZ5bIyL4td76-tfaiUVixN-iLrCQotPMm6Bd1WkNvEkcGPZtqqefauR8XNB-EDtniCowsrWBNZBojNOlsp9DfZxn90IXGIB_A2B4NrwCB5txL_1rmEdegA=)
* **S89 (Browser bloat):** [MCP token flood](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGkDVVn1aKZwi4AChmHEXAX9SbQMNgMaPaioiMs2104ZeS1VTYwC7teJXKoPUttk_r-C45LUYx7C3QG1nD5n-P1s1ZPfjQxmjKl_IeGmiiMsboUPZSbtG7rcuUgCkgp2NiaAAMbIhFcHFd2dr8iEA==)
* **S90 (History bloat):** [Reddit AI context](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFKx2uxj1tLzdlm2bYsO3gd_3Av2lnUuqu9PxUjunHffHtC4Man7ksuo3GuAeO-c-NntVJSf_dPcG7RnC0A0NDa61EA2WrSG5pXxdpPQ2VOmaJHus47WQIzCYiqAt_Yf6YyXySSfsYQyouA3JgXSm2iCzFtcD3MVMPn0gg8JNhmFkWzdDdOv8CP_PC5-Bqh736aJyEUIe8AAg==)
