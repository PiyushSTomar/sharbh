# Qoder

* **Category:** Section 4. CLI, TUI & Desktop Coding Agents (ECC `#install-ecc` Target)
* **Source / Distribution:** [qoder.com](https://qoder.com) *(Alibaba Cloud; no public core repo)*
* **Access & License:** **Proprietary** *(closed-source IDE, CLI, and cloud agent platform; evolved from Tongyi Lingma)*
* **Language / Stack:** Closed-source IDE + CLI + JetBrains/VS Code plugins + `QoderWake` cloud agents *(plugin spec uses `.qoder-plugin/`, `skills/`, `agents/`, `commands/`, `hooks/`, `scripts/`, `.mcp.json`, Node 18+ hooks)*
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Qoder** (`qoder.com`, ECC `.qoder-plugin/README.md`)
<!-- srx:research:start -->
* **Verified Snapshot:** site `qoder.com` | SPDX `Proprietary` | release `Undisclosed` | stars `N/A` (closed-source) | verified `2026-12-26` (`ecc-plugin-spec`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `qoder` CLI supports `qoder plugins validate . --strict`, `qoder plugins install .`, and `qoder plugins list`. |
| **TUI** | Partial | Interactive terminal prompts inside CLI agent sessions. |
| **Desktop GUI** | Full | Standalone Qoder IDE with Quest/Agent mode and `RepoWiki` workspace views. |
| **IDE** | Full | Extensions for VS Code and JetBrains plus IDE ZIP plugin uploads. |
| **Web** | Partial | `QoderWake` cloud-agent orchestration and account portal at `qoder.com`. |
| **Mobile** | None | No documented native mobile IDE client. |
| **Tablet** | None | No documented tablet client. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified plugin CLI commands:** `qoder plugins validate . --strict`, `qoder plugins install .`, and `qoder plugins list` per ECC `.qoder-plugin/README.md`.
* **Verified environment variable:** `QODER_PLUGIN_ROOT` resolves bundled hook scripts and plugin assets.
* **Hook surface restriction:** ECC `.qoder-plugin/README.md` documents `SessionStart`-only hook execution requiring Node 18+ runtime.
* **Community proxy ecosystem:** Unofficial wrappers include `shuishuipingan/qoder2api-hub` (`757` stars) and `NextAgentX/qoder-trae-workbuddy-switch` (`819` stars).

---

## Core Concepts and Technical Mechanisms

* **Proprietary multi-surface agent (`qoder.com`):** Combines desktop IDE, CLI, JetBrains plugin, and VS Code plugin under one Alibaba Cloud product family (evolved from Tongyi Lingma).
* **Repository knowledge wiki (`RepoWiki`):** Generates structured repository maps to supply high-level context to coding agents.
* **Quest and Agent modes:** Separates autonomous multi-step task execution (`Quest`) from interactive chat-assisted editing (`Agent`).
* **Cloud agent wake (`QoderWake`):** Offloads asynchronous coding tasks to remote cloud-hosted worker sessions.
* **Plugin manifest layout (`.qoder-plugin/`):** Packages `skills/`, `agents/`, `commands/`, `hooks/`, `scripts/`, and `.mcp.json` inside a strict ZIP or directory bundle.
* **Strict plugin validation (`qoder plugins validate . --strict`):** Checks manifest syntax and directory layout before installation.
* **Plugin lifecycle commands (`qoder plugins install .`, `qoder plugins list`):** Installs local plugin bundles and inspects active entries.
* **Hook runtime contract (`SessionStart`, `QODER_PLUGIN_ROOT`):** Triggers startup hooks only with Node 18+ and passes the root path via environment variable.
* **MCP integration (`.mcp.json`):** Declares external Model Context Protocol servers bundled inside plugins.
* **BYOK model routing (`Qwen`, `DeepSeek`, `GLM`, `Kimi`, `MiniMax`):** Supports Bring-Your-Own-Key routing across domestic and frontier model families.
* **Community compatibility wrappers (`qoder2api-hub`, `qoder-trae-workbuddy-switch`):** Third-party tools expose API bridges and multi-IDE account switching across Qoder and peers.
* **Why Sharbh supersedes it:** Sharbh replaces closed-source multi-surface agents with an auditable pure-Rust **`Apache-2.0`** ADE (`srxd`, `srx-agent`, `srx-sandbox`, `srx-ui`) supporting full hook events without Node 18+ runtime overhead (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer"] --> IDE["Qoder IDE / JetBrains / VS Code"]
    Dev --> CLI["qoder CLI (plugins validate/install/list)"]
    IDE --> Plug["Plugin Bundle (.qoder-plugin + .mcp.json)"]
    CLI --> Plug
    Plug --> Hook["SessionStart Hook (QODER_PLUGIN_ROOT, Node 18+)"]
    IDE --> Mode["Quest / Agent Mode + RepoWiki"]
    Mode --> Wake["QoderWake Cloud Agents"]
    Mode --> LLM["BYOK (Qwen / DeepSeek / GLM / Kimi / MiniMax)"]
```

---

## Release Notes and Feature Evolution

* **Evolution from Tongyi Lingma (`2025`–`2026`):** Rebranded and expanded Alibaba Cloud coding assistance into the multi-surface Qoder IDE, CLI, and `QoderWake` suite.
* **Closed-source release ledger (`Undisclosed`):** No public GitHub release feed exists for the core IDE or CLI binary; ECC `.qoder-plugin/README.md` (`2026-12-23`) documents current `qoder plugins` CLI contracts.
* **Community ecosystem growth (`2026`):** `NextAgentX/qoder-trae-workbuddy-switch` reached `819` stars and `shuishuipingan/qoder2api-hub` reached `757` stars, showing demand for portable API and account layers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Plugin bundle files:** `.qoder-plugin/`, `skills/`, `agents/`, `commands/`, `hooks/`, `scripts/`, and `.mcp.json`.
* **Environment variables:** `QODER_PLUGIN_ROOT` points hook scripts to the installed bundle directory.
* **Security scope:** Treat IDE ZIP uploads and `SessionStart` Node 18+ scripts as untrusted code; Sharbh quarantines all external scripts inside `srx-sandbox` and keeps keys in `srx-vault`.
* **Keybindings:** `Undisclosed` in public plugin specifications; IDE builds reuse VS Code and JetBrains default maps.

---

## Developer Workflow Analysis

1. **Validate ECC plugin bundle:** Run `qoder plugins validate . --strict` to verify `.qoder-plugin/`, `skills/`, `agents/`, `commands/`, `hooks/`, `scripts/`, and `.mcp.json`.
2. **Install locally or upload ZIP:** Run `qoder plugins install .` for CLI workflows or upload a ZIP archive inside Qoder IDE settings.
3. **Verify active plugins:** Execute `qoder plugins list` and confirm `SessionStart` runs cleanly with Node 18+.
4. **Delegate tasks via Quest or `QoderWake`:** Inspect `RepoWiki` context before running autonomous edits and review diffs before commit.
5. **Contrast with Sharbh:** `srx` replaces Node 18+ startup hooks and closed-source cloud routing with pure-Rust `srx-agent` lifecycles, `srx-policy` gates, and `srx-memory`.

---

## Empirical Metrics and Benchmarks

* **Community wrapper traction:** `NextAgentX/qoder-trae-workbuddy-switch` (`819` stars) and `shuishuipingan/qoder2api-hub` (`757` stars) verified via GitHub GraphQL on `2026-12-26`.
* **Core binary idle RAM and startup latency:** `Unmeasured` inside the Sharbh benchmark harness (closed-source proprietary runtime).
* **Quest task completion and SWE-bench score:** `Unmeasured` by Sharbh; vendor marketing claims remain unverified locally.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`, and Qoder core is closed-source without a public advisory feed (no CVEs invented).
* **Unofficial proxy risk:** Community bridges (`qoder2api-hub`, `qoder-trae-workbuddy-switch`) handle session credentials outside vendor support and increase account-revocation or token-leak exposure.
* **Limited hook lifecycle:** Supporting only `SessionStart` hooks removes pre-tool and post-tool guardrails that block destructive shell commands before execution.
* **Node 18+ hook dependency:** Running external JS hooks requires maintaining a Node 18+ runtime outside a self-contained sandbox.
* **Proprietary lock-in:** Closed-source IDE telemetry, `RepoWiki` indexes, and `QoderWake` cloud state cannot be audited locally under strict air-gap rules.

---

## Architectural Trade-offs and Limitations

* **Turnkey IDE + `QoderWake` vs. auditability:** Bundling IDE, `RepoWiki`, and cloud workers speeds onboarding but prevents clean-room inspection and offline air-gap assurance.
* **`SessionStart`-only hooks vs. full tool interception:** A minimal hook API keeps plugins simple but fails closed-loop policy enforcement on individual edits and commands.
* **BYOK flexibility vs. proprietary host:** Routing to `Qwen`/`DeepSeek`/`GLM`/`Kimi`/`MiniMax` helps model choice, yet users remain coupled to closed plugin packaging.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Broad surface footprint (IDE, CLI, VS Code, JetBrains, `QoderWake`). | Closed-source proprietary core with `Undisclosed` internals. |
| Structured plugin CLI (`validate --strict`, `install`, `list`) and `.mcp.json`. | `SessionStart`-only hook API lacks pre/post-tool policy gates. |

| Opportunities | Threats |
| :--- | :--- |
| BYOK support for `Qwen`, `DeepSeek`, `GLM`, `Kimi`, and `MiniMax` models. | Users demand open pure-Rust tools and portable configs (evidenced by proxy repos). |
| ECC plugin compatibility expands reusable agent skill libraries. | Rapid parity from open-source harnesses (`opencode`, `codex-cli`, `sharbh`). |

* **Strategic takeaway:** Study Qoder's `RepoWiki` onboarding and strict plugin validation UX, then supersede it cleanly in pure Rust with full hook events and zero proprietary lock-in.

---

## Competitive Positioning and TCO

| Dimension | Qoder (`qoder.com`) | CodeBuddy (`copilot.tencent.com`) | Cursor (`cursor.com`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **Proprietary** | **Proprietary** | **Proprietary** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | Closed-source + Node 18+ hooks | Closed-source + Node 18.20+ CLI | Closed-source (Electron) | Pure Rust (`srx-agent`) |
| Hook lifecycle | `SessionStart` only | `.codebuddy/` ECC target | Multi-hook IDE | Full pre/post-tool `srx-policy` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `Undisclosed` vendor pricing tiers for enterprise seats; teams also pay BYOK token spend plus maintenance for Node 18+ plugin runtimes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Full-stack developer:** Wants automated `RepoWiki` orientation and Quest/Agent edits inside VS Code or JetBrains.
* **Platform engineer:** Wants strict plugin validation (`qoder plugins validate . --strict`) and `.mcp.json` distribution across teams.
* **Security operator:** Needs deterministic pre-tool sandboxing, vaulted API keys, and auditable telemetry absent in closed-source IDE agents.
* **Switching costs and lock-in:** Medium — `.qoder-plugin/` skills and `.mcp.json` port partially to ECC peers, while `RepoWiki` indexes and `QoderWake` workflows lock teams inside Qoder cloud.

---

## STRIDE Threat Model

| Category | Risk in Qoder | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue community proxy spoofs client auth | Allow only official vaulted providers in `srx-vault` |
| **Tampering** | Malicious ZIP upload alters plugin `scripts/` | Verify signed manifests and run inside `srx-sandbox` |
| **Repudiation** | Unaudited `QoderWake` or Quest edits | Record immutable receipts in `srx-verify` |
| **Information Disclosure** | BYOK keys or code sent through third-party proxies | Keep secrets isolated inside `srx-vault` and fail closed |
| **Denial of Service** | Unbounded cloud worker loop or Node hook hang | Enforce timeouts and CPU/RAM caps in `srx-policy` |
| **Elevation of Privilege** | `SessionStart` script gains full host shell access | Drop privileges inside pure-Rust `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unofficial proxy revokes API session | High | Medium | Agent outage + token leak | HTTP 401/403 errors | Rotate keys in `srx-vault` and remove proxy |
| Missing Node 18+ blocks `SessionStart` hook | Medium | Medium | Plugin rules fail silently | `qoder plugins validate . --strict` | Replace JS hooks with pure-Rust `srx-agent` |
| Unsafe tool call bypasses `SessionStart`-only gate | High | Medium | Repo mutation outside policy | Git diff review | Require pre-tool `srx-policy` approval |
| Cloud `QoderWake` unavailable offline | Medium | Low | Async jobs stall | Timeout notice | Run local agents inside `srxd` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and APAC/global engineering teams using Alibaba Cloud, JetBrains, or VS Code. |
| **Positioning & Messaging** | Markets unified IDE, `RepoWiki`, Quest autonomous coding, and `QoderWake` cloud agents (evolved from Tongyi Lingma). |
| **Distribution & Acquisition Channels** | Distributed via `qoder.com`, VS Code/JetBrains marketplaces, CLI installer, and ECC `.qoder-plugin/` integration. |
| **Pricing, Packaging & Monetization** | **Proprietary** commercial SaaS; exact seat/usage tiers `Undisclosed` in public plugin specs. |
| **Sales Motion & Adoption Loop** | Free-to-try IDE + BYOK hooks drive bottom-up adoption, with cloud workers anchoring team upgrades. |
| **Ecosystem, Partnerships & Moats** | Alibaba Cloud distribution, multi-model Chinese/global BYOK, and `.qoder-plugin/` ZIP ecosystem. |
| **Retention, Expansion & Risks** | `RepoWiki` and `QoderWake` retain users; closed-source trust gaps push regulated teams to open pure-Rust ADEs. |

### Sharbh Counter-GTM Playbook

* **Open-source auditable ADE:** Offer clean-room `Apache-2.0` pure Rust (`srxd`, `srx-agent`) with zero telemetry surprises.
* **Complete hook coverage:** Replace `SessionStart`-only Node 18+ hooks with fast WASI/Rust pre-tool and post-tool `srx-policy` guards.
* **Zero proxy fragmentation:** Support first-class BYOK model routing inside `srx-vault` so developers never need unofficial account-switching proxies.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Qoder Effective Today

* Combines desktop IDE, CLI, JetBrains/VS Code plugins, `RepoWiki` context indexing, Quest/Agent modes, `QoderWake` cloud workers, and strict plugin validation (`qoder plugins validate . --strict`).

### 2. How Sharbh Outperforms or Uses It

* **First-party pure-Rust ADE:** Replaces closed-source multi-surface binaries with `srxd`, `srx-ui`, and `srx-agent` under **`Apache-2.0`** (`ADR-0008`).
* **Full fail-closed hook pipeline:** Supersedes `SessionStart`-only Node 18+ hooks with zero-runtime-overhead pre/post-tool `srx-policy` interception inside `srx-sandbox`.
* **Vaulted BYOK routing:** Stores keys strictly inside `srx-vault` without unofficial `qoder2api-hub` style proxies.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Proprietary closed-source core that blocks air-gapped security audits.
* `SessionStart`-only hook lifecycle with zero pre-tool command gating.
* Mandatory Node 18+ host dependency for plugin startup scripts.

---

## Primary Sources

* [Qoder Official Site](https://qoder.com)
* [ECC `.qoder-plugin/README.md` (Verified Plugin Spec)](https://github.com/affaan-m/ECC/blob/main/.qoder-plugin/README.md)
* [shuishuipingan/qoder2api-hub (Community Proxy Reference)](https://github.com/shuishuipingan/qoder2api-hub)
* [NextAgentX/qoder-trae-workbuddy-switch (Community Switcher Reference)](https://github.com/NextAgentX/qoder-trae-workbuddy-switch)

---

## Cross-References

* [CodeBuddy Dossier](../codebuddy/README.md)
* [AtomCode Dossier](../atomcode/README.md)
* [JoyCode Dossier](../joycode/README.md)
* [ECC Dossier](../ecc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
