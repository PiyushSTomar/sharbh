# Google Antigravity

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [antigravity.google](https://antigravity.google) (Google; IDE, 2.0 desktop app, `agy` CLI, and Python SDK)
* **Access & License:** **Proprietary / Closed-Source** (Google AI plans: Individual `$0`, Pro `$19.99/mo`, Ultra `$99.99–$199.99/mo`, Enterprise `~$30+/seat`)
* **Language / Stack:** VS Code-derived standalone IDE + desktop control center (macOS, Windows, Linux) + `agy` CLI (`agy acp` server) + Python SDK; Gemini 4 + optional Claude 5.5
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `Active (v2.0 ecosystem)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `agy` CLI for interactive shells, headless CI, SSH sessions, and `agy acp` server. |
| **TUI** | Partial | Terminal interaction through `agy` CLI. |
| **Desktop GUI** | Native (Electron/Webview) | Antigravity 2.0 control center (macOS, Windows, Linux) for parallel agents, diffs, and workspaces. |
| **IDE** | Full | Standalone VS Code-derived IDE plus extensions for VS Code, Visual Studio, JetBrains, Android Studio, Xcode, and Zed. |
| **Web** | Partial | Remote agents and cloud integrations; core workspace runs locally or across extensions. |
| **Mobile** | None | No native mobile IDE. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Embedded ACP server (`agy acp`):** Lets third-party ACP hosts (such as Zed) spawn and steer the Antigravity agent directly inside native panels.
* **Built-in slash commands:** Exposes `/swarm` for parallel background agent teams, `/btw` for non-disruptive side queries, and `/compact` for context management.
* **Extension marketplace:** Supports plugins, custom agents, and MCP connectors alongside a Python SDK for programmatic workflows and evaluations.

---

## Core Concepts and Technical Mechanisms

* **Multi-surface unified agent engine:** Shares one synchronized agent core across the standalone IDE, Antigravity 2.0 desktop control center, `agy` CLI, IDE extensions, and Python SDK — letting developers switch surfaces without losing workspace state.
* **Parallel agents and `/swarm`:** Runs multiple background agents concurrently across components or branches, pairing autonomous coding with live diff inspection inside mission-control views.
* **Autonomous browser and verification loop:** Spins up local dev servers (`localhost`), interacts with virtual displays/browsers, browses docs, and runs tests to self-verify patches.
* **Artifact and context discipline:** Structures outputs as inspectable artifacts with rule/skill config layers and `/compact` context trimming to keep long sessions coherent.
* **Cross-vendor paid model access:** Optimizes primarily for Google Gemini 4 models while exposing optional frontier alternatives (such as Claude 5.5) on paid tiers.
* **Open protocol bridge (`agy acp` + `MCP`):** Connects outward to third-party editors via ACP and external tools/data via MCP.
* **Two-model plan-and-execute split:** Pairs a reasoning planner model (`Gemini 4 Carbon`) with a faster execution model (`Gemini 4 Hydrogen`) over inspectable plan artifacts.
* **Local conversation forking:** Forks active or completed threads at any turn into the same folder or an isolated Git worktree for safe experimentation.
* **Three permission presets:** Switches between `Request Review` (default), `Auto (Preview)`, and `Turbo` inside sectioned `Agent Settings`.
* **Enterprise browser guardrails:** Adds admin URL allowlists, remote control limits, and automatic protection against password-manager vault domains.
* **Scheduled jobs and rich UI (`MCP Apps`):** Runs cron-style `/schedule` automations and renders live logs, metrics, and charts inline inside sidebars and tabs.

```mermaid
flowchart LR
    Surfaces["IDE / 2.0 App / agy CLI / Extensions"] --> Engine["Antigravity Agent Engine"]
    Engine --> Swarm["Parallel /swarm Subagents"]
    Engine --> Browser["Integrated Browser + Test Loop"]
    Engine --> Acp["agy acp Server (Zed / External Hosts)"]
    Engine --> Mcp["MCP Plugins + Marketplace"]
    Engine --> Cloud["Google AI Quotas (Gemini 4 / Claude 5.5)"]
```

---

## Release Notes and Feature Evolution

* **Antigravity `2.0` (2026):** Decoupled agents from IDE-only plugins into a standalone desktop app centered on conversations, artifacts, and multi-folder workspaces across macOS, Windows, and Linux.
* **December 2026 Refinements:** Shipped sectioned Settings (`Preferences`, `Agent`, `System`) with **Settings Search**, **local conversation forking** (same directory or isolated Git worktree), personal Gemini API keys with manual plan/quota refresh, **Add to Chat** browser element picking, tab mute toggles, trackpad pinch-zoom on screenshots, and password-manager vault domain auto-blocks.
* **MCP Apps & Automations:** Added interactive rich-UI **MCP Apps** (live logs, metrics, charts in sidebars/tabs) and cron-style `/schedule` background tasks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Settings layout:** Organized into `Preferences`, `Agent`, and `System` panes with built-in **Settings Search** plus *Software Engineering* vs. *Knowledge Work* mode toggle.
* **Permission presets (`Agent Settings`):**
  * `Request Review` (default): runs safe sandboxed terminal commands automatically; prompts for external writes or risky actions.
  * `Auto (Preview)`: evaluates commands and edits dynamically to pass safe reversible actions.
  * `Turbo`: unrestricted execution mode.
* **Customization hierarchy:** `.agents/` (`rules`, `skills/*/SKILL.md`, `hooks.json`) supporting `SessionStart`, `PreToolUse`, and `PostToolUse` JSON hooks.
* **Plugin & MCP management:** Managed under `Plugins -> Installed -> MCP Servers`.
* **Enterprise guardrails:** Admin URL allowlists, remote control limits, and automatic protection against agent interaction with sensitive password-manager vault domains.
* **Slash commands:** `/swarm`, `/btw`, `/compact`, and `/schedule`.

---

## Developer Workflow Analysis

1. **Dynamic orchestrator planning:** Reasoning planner model (`Gemini 4 Carbon`) writes an inspectable plan artifact before handing execution to a faster model (`Gemini 4 Hydrogen`).
2. **Parallel subagent delegation:** Primary orchestrator spawns focused subagents (`/swarm`, research, browser) to keep the main context window clean.
3. **Browser playtesting & visual verification:** Built-in `browser` subagent opens local apps, captures screenshots, inspects network calls, and supports **Add to Chat** context selection.
4. **Branching & experimentation:** Developer forks active or completed conversations at any turn into the same folder or an isolated Git worktree.
5. **Recurring automation:** Developer schedules repeatable checks via `/schedule` and inspects rich **MCP Apps** panels inline.

---

## Empirical Metrics and Benchmarks

* **Quota window model:** Pro (`$19.99/mo`) refreshes dynamic rate-limit pools every `5 hours`; Ultra tiers (`$99.99/mo` and `$199.99/mo`) scale rate allowances `5x` and `20x` over Pro.
* **Exact token caps and RSS:** Google publishes zero hard numerical token caps; exact idle RSS and startup timings are `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Closed proprietary runtime tied to Google cloud accounts and dynamic server-side rate limits. Offers marketplace MCP connectors and local browser/shell execution without publicly auditable `Cedar` policies or open-source sandbox verification.
* **CVEs and advisories:** No standalone public CVE assigned directly in NVD summaries as of `2026-12-20`; inherits standard closed-source auditability limits and upstream VS Code/Electron patch cadence.
* **Opaque quota pools (pain point):** Absence of published hard token caps prevents predictable budgeting before hitting sudden throttling walls.
* **Custom agent quota penalty (pain point):** Community measurements show custom/specialized subagent definitions burn dynamic rate-limit pools significantly faster than the default agent due to multi-step reasoning overhead.
* **Workspace account friction (pain point):** Consumer Pro/Ultra tiers require personal Google accounts rather than standard Google Workspace business accounts unless admins provision enterprise seats explicitly.

---

## Architectural Trade-offs and Limitations

* **Closed-source platform lock-in:** Zero auditable core crates, proprietary control plane, and account-bound quotas prevent offline `AirgapLocal` self-hosting.
* **Opaque billing dynamics:** Dynamic 5-hour quota pools obscure exact cost-per-task and penalize custom agent experiments unpredictably.
* **Heavy multi-surface JS/Electron footprint:** Standalone VS Code-derived IDE carries far higher idle RAM than a native pure-Rust kernel.
* **Enterprise account split:** Friction between personal Google accounts and Workspace/Cloud IAM policies complicates team adoption.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Tight multi-surface cohesion across standalone IDE, 2.0 desktop app, `agy` CLI, `agy acp`, Python SDK, and IDE extensions. | Closed-source proprietary platform blocks independent security audits and offline `AirgapLocal` self-hosting. |
| Built-in `/swarm`, `/btw`, `/compact`, `/schedule`, conversation forking, and autonomous browser playtesting. | Opaque 5-hour dynamic quota pools publish zero hard token caps and penalize custom subagent overhead. |
| Interactive `MCP Apps`, **Add to Chat** browser element picking, and password-manager vault auto-blocks. | Heavy VS Code / Electron multi-surface runtime carries far higher idle RAM than a native Rust kernel. |
| Optional access to Claude 5.5 alongside Gemini 4 plus `agy acp` interoperability for external editors. | Consumer Pro/Ultra tiers require personal Google accounts rather than standard Workspace business accounts. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate `/swarm`, artifact review, and local conversation forking inside open `Apache-2.0` pure-Rust `srx-ui`. | Sudden quota throttling and opaque custom-agent multipliers frustrate heavy power users and teams. |
| Interoperate optionally via `agy acp` behind `AgentPolicyGate` for users keeping paid Google AI subscriptions. | Pure-Rust open ADEs (`zed`, Sharbh) eliminate Electron overhead and account-gated local workflows. |
| Standardize `.agents/` (`rules`, `skills/*/SKILL.md`, `hooks.json`) cleanly across multi-agent ecosystems. | Personal-vs-Workspace account splits slow corporate IT rollouts and procurement reviews. |
| Pair browser playtesting workflows with sandboxed `srx-webview` and deterministic `srx-oracle` assertions. | Closed-source `Turbo` mode and marketplace MCP plugins raise audit concerns in regulated industries. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Match Antigravity's multi-surface unity and `.agents/` layout inside `Apache-2.0` pure-Rust `srxd` + six native surfaces.
* **WO (Weaknesses + Opportunities):** Replace opaque 5-hour quota pools with exact per-task token/dollar accounting, 5 circuit breakers, and local `srx-llm`.
* **ST (Strengths + Threats):** Allow optional `agy acp` coexistence behind `srx-sandbox` and `AgentPolicyGate` without binding Sharbh core to Google accounts.
* **WT (Weaknesses + Threats):** Avoid closed Electron stacks and mandatory cloud auth; ship auditable `Cedar` policies and blind `srx-oracle` gates.

## Competitive Positioning and TCO

| Dimension | Google Antigravity (`2.0`) | Direct Rivals (`cursor` / `kiro`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Individual `$0`, Pro `$19.99/mo` (`5h` pool), Ultra `$99.99` (`5x`) / `$199.99` (`20x`), Enterprise `~$30+/seat`. | `cursor`: seat + usage tiers. `kiro`: `$0`–`$200/mo` credit plans (`$0.04` overage). | `Apache-2.0` pure-Rust core; \$0 license with transparent local `srx-llm` or BYO cloud keys. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness (VS Code-derived Electron IDE + desktop control center). | Both ship Electron / VS Code-derived desktop binaries. | `<50 MiB` idle `srxd` daemon + native `gpui` desktop and `Ratatui` TUI. |
| **Offline / Air-Gap** | None for core cloud quotas (`Gemini 4` / `Claude 5.5`). | Cloud-bound primary inference loops. | Full air-gapped operation via `mistral.rs`, `llama-server`, and `mlx-lm`. |
| **Extensibility** | `.agents/` (`rules`, `skills`, `hooks.json`), `MCP` plugins, `MCP Apps`, `agy acp`, Python SDK. | `.cursor/` rules or `.kiro/` specs, `MCP`, extensions. | Canonical `.agents/`, `MCP`, `MCP Apps`, `ACP` v2, and `WASI 0.3` plugins. |
| **Governance / License** | Proprietary closed-source Google product; undisclosed repo. | Both proprietary closed-source products. | `Apache-2.0` pure-Rust core with strict permissive crate allowlist. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Full-Stack AI Builder** | Plan on a strong model, fork threads into worktrees, and visually verify web UIs with a browser agent. | Hits opaque 5-hour quota walls with no hard token counter before throttling strikes. | Low: `.agents/` rules and `SKILL.md` directories are portable Markdown standards. | Exact token/spend circuit breakers + CoW worktrees + native `srx-ui` across six surfaces. |
| **Zed / Multi-Editor User** | Embed a strong agent panel inside existing editors and terminals over `ACP` and SSH. | Standalone Electron app duplicates editor weight; personal-account rules complicate work laptops. | Low: `agy acp` and `MCP` connectors speak open JSON-RPC 2.0 protocols. | Host `agy acp` optionally inside `srx-tui`/`srx-ui` alongside local vendor-neutral `srx-agent`. |
| **Enterprise IT Admin** | Enforce URL allowlists, audit every tool call, and integrate with Google Workspace or Cloud IAM. | Consumer Pro/Ultra tiers block Workspace accounts; closed core limits security inspection. | Medium: admin URL policies, plugin marketplaces, and Enterprise seat contracts. | Auditable `Apache-2.0` Rust core with cvc5-checked `Cedar` policies and self-hosted `AirgapLocal` support. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Google Antigravity | Current Mitigation (`2.0`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious marketplace plugin or `MCP` connector impersonates a trusted tool provider. | Managed plugin pane and Enterprise admin restrictions. | Cryptographic `srx-mcp` pinning, signed manifests, and fail-closed `Cedar` consent. |
| **Tampering** | Browser agent visits hostile page and injects prompt text into active coding session. | Password-manager vault auto-blocks and admin URL allowlists. | Tag browser/web payloads `TrustRank::ToolOutput` and block privileged mutations in `Cedar`. |
| **Repudiation** | `Turbo` or `/swarm` background agents mutate repos across branches with opaque logs. | Inspectable plan artifacts and conversation history inside desktop app. | Hash-chained `srx-audit` WAL binding lease IDs, diffs, `OTLP` spans, and oracle receipts. |
| **Information Disclosure** | Browser subagent or `MCP` plugin interacts with authenticated password vaults or local secrets. | Automatic vault domain blocking and `Request Review` default preset. | Zero ambient secrets in worker/browser jails; host `ByoProxyInjected` scopes egress tokens. |
| **Denial of Service** | Custom subagent swarms burn dynamic 5-hour quota pools rapidly and halt active work. | Dynamic server-side rate-limit windows (`5x`/`20x` on Ultra). | Transparent per-task token/cost circuit breakers + local `srx-llm` fallback routing. |
| **Elevation of Privilege** | Switching permission preset to `Turbo` enables unrestricted host command execution. | Default `Request Review` preset and Enterprise remote-control limits. | Keep OS `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` active even in autonomous mode. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Opaque 5-hour quota wall hits mid-`/swarm`** | Medium | High | Parallel agents pause midway leaving partial unmerged edits. | Sudden rate-limit block inside desktop app (no pre-published token cap). | Route routine execution to `srx-llm` local models or fallback `BYO` providers cleanly. |
| **Custom subagent multiplier drains Pro pool** | Medium | High | Heavy reasoning overhead exhausts quota ahead of schedule. | Faster-than-expected quota drop in manual plan refresh UI. | Display real-time per-agent token/dollar burn with hard batch caps in `srx-flow`. |
| **Workspace account rejected on consumer tier** | Medium | Medium | Engineers cannot use Pro/Ultra plans with company logins. | Auth rejection during sign-in flow. | Support vendor-neutral local models and explicit org/BYO keys with zero login gate. |
| **`Turbo` mode executes destructive shell edit** | Critical | Medium | Unintended file loss or host mutation under user UID. | Post-facto diff inspection or broken workspace build. | Isolate every `/swarm` branch inside disposable CoW worktrees and OS sandboxes. |
| **Browser agent hits sensitive authenticated site** | High | Medium | Session cookies or vault pages exposed to prompt context. | Vault domain auto-block trigger or URL allowlist denial. | Run browser playtesting in ephemeral sandboxed profile with zero personal cookies. |
| **Closed Electron stack delays critical patch** | High | Low | Inherited Chromium/VS Code bugs remain unpatchable locally. | Upstream advisory awaiting proprietary release cycle. | Auditable `Apache-2.0` Rust core avoids Electron renderer exposure entirely. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack AI builders, multi-editor developers (VS Code, JetBrains, Android Studio, Xcode, Zed), and Google-aligned enterprise IT admins. Consumer tiers target individual Google accounts; Enterprise seats serve managed Workspace and Cloud IAM orgs. |
| **Positioning & Messaging** | Google Antigravity positions as a unified multi-surface agent platform spanning the standalone IDE, `2.0` desktop control center, `agy` CLI, Python SDK, and `agy acp`. Messaging highlights `Gemini 4 Carbon`/`Hydrogen` planning, `/swarm` teams, and autonomous browser testing. |
| **Distribution & Acquisition Channels** | Distribution runs through `antigravity.google`, IDE marketplace extensions (six major editors), the `agy` CLI, and built-in `MCP Apps` plugin discovery. Open `agy acp` support also distributes the agent inside third-party editors like Zed. |
| **Pricing, Packaging & Monetization** | Uses Google AI plans: Individual `\$0`, Pro `\$19.99/mo` (dynamic `5`-hour quota pools), Ultra `\$99.99` (`5x`) and `\$199.99/mo` (`20x`), and Enterprise `~\$30+/seat`. Optional personal Gemini API keys supplement plan access; hard token caps are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Freemium adoption begins with personal Google login across IDE or `2.0` desktop app, scaling through `/swarm`, conversation forking, and `/schedule` automations. Enterprise expansion layers admin URL allowlists, remote-control limits, and vault domain blocks. |
| **Ecosystem, Partnerships & Moats** | Moats combine first-party `Gemini 4` access, optional `Claude 5.5` on paid tiers, broad IDE extension reach, and `MCP Apps` rich UIs. Standardized `.agents/` (`rules`, `skills/*/SKILL.md`, `hooks.json`) and `agy acp` broaden ecosystem pull. |
| **Retention, Expansion & Risks** | Multi-surface state continuity keeps developers inside Google AI quotas. Risks include opaque `5`-hour throttling walls, custom subagent quota multipliers, personal-vs-Workspace account splits blocking corporate rollout, and closed Electron audit limits. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Approach users hit by `5`-hour quota walls mid-`/swarm` or personal-account Pro/Ultra blocks. Also target teams rejecting closed Electron `Turbo` execution.
* **Migration and proof-of-value:** Reuse portable `.agents/` rules and `SKILL.md` directories inside `srxd`, `srx-ui`, `srx-tui`, `srx-web`, and `srx-mobile`. Add exact token accounting, `srx-llm`, `srx-webview`, and `srx-oracle` (`ADR-0001`, `ADR-0002`).
* **Counter-messaging:** Offer open `Apache-2.0` multi-surface unity with transparent cost circuit breakers. Keep optional `agy acp` behind `AgentPolicyGate`, free from mandatory Google accounts.

---

## How Sharbh Surpasses or Uses This

### What Makes Google Antigravity Effective Today

* Sets a high bar for multi-surface cohesion (standalone IDE, desktop mission control, `agy` CLI, `agy acp`, Python SDK, and broad IDE extensions).
* Validates `/swarm` parallel execution, `/btw` side queries, artifact-oriented review, and integrated browser self-verification.

### How Sharbh Outperforms or Uses It

* **Open `Apache-2.0` pure-Rust multi-surface stack (`srxd` + `srx-ui` + `srx-tui` + `srx-web` + `srx-mobile`):** Matches multi-surface unity across Desktop, TUI, Web, Mobile, Tablet, and TV with `<50 MiB` idle RSS and zero proprietary cloud quotas (`ADR-0001`, `ADR-0002`, `ADR-0019`).
* **Transparent local cost governance:** Replaces opaque 5-hour quota pools with exact per-task token/dollar accounting, five hard circuit breakers, and offline local inference routing (`srx-llm`).
* **Auditable `Cedar` + `srx-oracle` verification:** Replaces closed browser/shell loops with OS-enforced `srx-sandbox`, cvc5-verifiable `Cedar` rules, and isolated blind-holdout `srx-oracle` tests.
* **Optional `ACP` coexistence:** Users with existing subscriptions can interoperate via `agy acp` behind `AgentPolicyGate` without tying Sharbh core to Google accounts. Core Sharbh code stays `Apache-2.0`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Opaque dynamic quota pools with unpublished token limits and custom-agent multipliers.
* Mandatory personal or Google Cloud account authentication for core local workflows.
* Closed-source Electron IDE stack blocking independent security audits.

---

## Primary Sources

* [Google Antigravity Official Site](https://antigravity.google)
* [Google Antigravity Documentation](https://antigravity.google/docs)
* [Google Antigravity — Wikipedia](https://en.wikipedia.org/wiki/Google_Antigravity)
* [Antigravity Pricing and Quotas Analysis](https://developersdigest.tech)

---

## Cross-References

* [Gemini CLI Dossier](../gemini-cli/README.md)
* [Cursor Dossier](../cursor/README.md)
* [Kiro Dossier](../kiro/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
