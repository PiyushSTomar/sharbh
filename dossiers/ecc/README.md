# ECC (Everything Claude Code)

* **Category:** Section 4. CLI, TUI & Desktop Coding Agents (Cross-Harness Config Distribution)
* **Source / Distribution:** [affaan-m/ECC](https://github.com/affaan-m/ECC) *(`ecc.tools`; formerly `affaan-m/everything-claude-code`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`, Copyright 2026 Affaan Mustafa)
* **Language / Stack:** **JavaScript / Node.js** cross-harness agent kit (`agents/`, `skills/`, `commands/`, `legacy-command-shims/`, `rules/`, `hooks/`, `mcp-configs/`, `manifests/`, `plugins/`, `scaffolds/`, `schemas/`, `scripts/`, `src/`, `tests/`, `workflows/`, `contexts/`, `ecc2/`, `ecc_dashboard.py`, `install.sh`, `install.ps1`, `agent.yaml`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **ECC** (`affaan-m/ECC`, alias `affaan-m/everything-claude-code`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `affaan-m/ECC` | SPDX `MIT` | release `v2.2.3` | stars `329,084` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `install.sh` / `install.ps1` and JS scripts render configs across 19 harness targets (`--target`). |
| **TUI** | Partial | Terminal-oriented hooks, commands, and `legacy-command-shims/` inside host CLIs. |
| **Desktop GUI** | None | Ships plugin adapters for desktop IDEs rather than a standalone native GUI. |
| **IDE** | Full | Adapters for `.cursor/`, `.zed/`, `.qoder-plugin/`, `.antigravity-plugin/`, `.codebuddy/`, `.kiro/`, and `.trae/`. |
| **Web** | Partial | Companion `ecc_dashboard.py` dashboard and site docs at `ecc.tools`. |
| **Mobile** | None | Workstation harness installer only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `329,084` stars, `47,964` forks, and `122` open issues on `affaan-m/ECC` (`main` branch).
* **Verified redirect alias:** `affaan-m/everything-claude-code` redirects to `affaan-m/ECC`.
* **Harness adapter directories:** `.claude-plugin/`, `.codex-plugin/`, `.qoder-plugin/`, `.antigravity-plugin/`, `.grok-plugin/`, `.cursor/`, `.gemini/`, `.opencode/`, `.zed/`, `.codebuddy/`, `.hermes/`, `.kimi/`, `.kiro/`, `.openclaw/`, `.qwen/`, and `.trae/`.
* **Verified release cadence:** `v2.2.3` (`2026-10-01`), preceded by `v2.2.2` (`2026-09-30`) and `v2.2.1` (`2026-09-08`).

---

## Core Concepts and Technical Mechanisms

* **Multi-harness adapter architecture (19 `#install-ecc` targets):** Distributes unified instructions, hooks, and MCP configs across heterogeneous coding agents from one **`MIT`** repository.
* **Core instruction trees (`agents/`, `skills/`, `commands/`, `rules/`):** Separates role prompts, reusable skills, slash commands, and policy rules into modular Markdown directories.
* **Hook and MCP registries (`hooks/`, `mcp-configs/`):** Centralizes pre/post-tool scripts and baseline Model Context Protocol server definitions.
* **Manifest and schema validation (`manifests/`, `schemas/`, `agent.yaml`):** Validates target definitions and installer metadata before file generation.
* **Backward compatibility layer (`legacy-command-shims/`):** Preserves older command invocations during migrations to skill-first layouts.
* **Cross-platform installers (`install.sh`, `install.ps1`, `scripts/`):** Automates rendering across POSIX shells and PowerShell environments.
* **Plugin packaging (`plugins/`, `scaffolds/`, `.claude-plugin/`, `.codex-plugin/`, `.qoder-plugin/`, `.antigravity-plugin/`, `.grok-plugin/`):** Bundles native manifests per vendor plugin store.
* **Next-gen workspace (`ecc2/`, `workflows/`, `contexts/`):** Houses experimental orchestration flows and role-specific context profiles.
* **Dashboard companion (`ecc_dashboard.py`):** Adds a standalone Python inspection utility outside the Node/JS installer.
* **Source guides (`the-longform-guide.md`, `the-security-guide.md`, `SECURITY.md`):** Documents security practices and deep harness customization patterns.
* **Verification harness (`src/`, `tests/`):** Exercises installer rendering and hook behavior across supported targets.
* **Why Sharbh supersedes it:** ECC proves massive developer demand (`329,084` stars) for canonical agent config rendering across runtimes. Sharbh replaces ECC's JS/shell/Python bundle (`install.sh`, `install.ps1`, `ecc_dashboard.py`) with pure-Rust zero-drift rendering (`cargo xtask flow agents render` / `check`) backed by `srx-policy` and `srx-sandbox` under **`Apache-2.0`** (`ADR-0008`).

```mermaid
flowchart LR
    Src["affaan-m/ECC (agents, skills, rules, hooks, mcp-configs)"] --> Val["manifests/ + schemas/ + agent.yaml"]
    Val --> Inst["install.sh / install.ps1 / scripts/"]
    Inst --> P1["Plugins (.claude, .codex, .qoder, .antigravity, .grok)"]
    Inst --> P2["IDE/CLI (.cursor, .gemini, .opencode, .zed, .codebuddy)"]
    Inst --> P3["Peers (.hermes, .kimi, .kiro, .openclaw, .qwen, .trae)"]
    Src --> Dash["ecc_dashboard.py + ecc2/"]
```

---

## Release Notes and Feature Evolution

* **`v2.2.3` (`2026-10-01`, pushed `2026-12-23`, `329,084` stars, `MIT`):** Latest stable release capping rapid `v2.2.x` polish across multi-target plugin manifests.
* **`v2.2.2` (`2026-09-30`) and `v2.2.1` (`2026-09-08`):** Tight patch cadence addressing harness drift, schemas, and cross-platform installer compatibility.
* **Post-release momentum:** Repository continued active pushes through `2026-12-23` covering `.qoder-plugin/`, `.antigravity-plugin/`, `.grok-plugin/`, and 19 `#install-ecc` targets.

---

## Application Settings, Keybindings, and Configuration Schema

* **Canonical files:** `agent.yaml`, `manifests/`, `schemas/`, `rules/`, `hooks/`, `mcp-configs/`, and per-target dot-directories.
* **Runtime prerequisites:** POSIX shell (`install.sh`) or PowerShell (`install.ps1`), Node 18+ for JS hooks/scripts, and Python for `ecc_dashboard.py`.
* **Security scope:** Treat rendered `hooks/` and `mcp-configs/` as executable code; Sharbh renders canonical `.agents/` rules via pure-Rust `cargo xtask flow agents render` and gates hook scripts inside `srx-sandbox`.
* **Keybindings:** Delegated entirely to host editors and CLIs.

---

## Developer Workflow Analysis

1. **Clone or install ECC:** Run `install.sh` / `install.ps1` with `--target` flags matching installed agent harnesses.
2. **Load skills, agents, and rules:** Sync `agents/`, `skills/`, `commands/`, and `rules/` into target config directories.
3. **Wire hooks and MCP:** Enable `hooks/` and `mcp-configs/` entries after manual review against `the-security-guide.md`.
4. **Monitor updates and drift:** Re-run installer after upstream `v2.2.x` updates or inspect via `ecc_dashboard.py`.
5. **Contrast with Sharbh:** Sharbh stores canonical doors, rules, skills, and hooks inside `.agents/` and enforces zero drift mechanically via `cargo xtask flow agents check` inside `.githooks/pre-commit` with zero Node/Python runtime overhead.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `329,084` stars, `47,964` forks, and `122` open issues on `affaan-m/ECC` (`MIT`) — the dominant open-source multi-harness config kit verified on `2026-12-26`.
* **Hook execution latency across 19 targets:** `Unmeasured` inside the Sharbh benchmark harness.
* **Context-token overhead per rendered rule set:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Hook execution blast radius:** Multi-target `hooks/` scripts run across user shells and rely on Node 18+ rather than an OS sandbox by default.
* **Multi-language runtime sprawl:** Combining JS/Node scripts, `install.sh`, `install.ps1`, and `ecc_dashboard.py` enlarges local tooling dependencies and audit surface.
* **Cross-harness drift:** Host CLIs evolve plugin schemas rapidly (such as `SessionStart`-only hooks in Qoder), forcing frequent shim updates (`legacy-command-shims/`).
* **Repo-scale supply-chain target:** At `329,084` stars, compromised PRs or copied third-party MCP definitions affect massive downstream fleets unless pinned and verified.

---

## Architectural Trade-offs and Limitations

* **Config-layer portability vs. native runtime control:** Rendering files into 19 external harnesses delivers huge reach immediately, yet cannot enforce OS sandboxing or memory budgets inside closed hosts.
* **Shell + JS + Python polyglot vs. single binary:** Keeps scripts easy to hack for contributors while trading away pure-Rust reproducibility and zero-dependency guarantees.
* **One-size rules vs. per-harness limits:** Shared Markdown rules must degrade cleanly for hosts with partial hook lifecycles.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive **`MIT`** adoption (`329,084` stars, `47,964` forks, `19` harness targets). | Polyglot runtime sprawl (`install.sh`, `install.ps1`, Node JS, `ecc_dashboard.py`). |
| Rich battle-tested library (`agents/`, `skills/`, `rules/`, `the-security-guide.md`). | Relies on host runtimes for sandboxing, key storage, and hook enforcement. |

| Opportunities | Threats |
| :--- | :--- |
| `ecc2/` and `schemas/` mature toward declarative cross-vendor standards. | Native ADEs bundle policy, memory, and agent rendering into one binary. |
| Broad plugin coverage anchors community skill authoring. | Rapid vendor schema churn breaks adapters and inflates maintenance burden. |

* **Strategic takeaway:** Keep full conceptual parity with ECC's canonical multi-harness rendering model inside Sharbh's pure-Rust `.agents/` -> `cargo xtask flow agents render` pipeline, while superseding polyglot shell/Node/Python installers with fail-closed **`Apache-2.0`** ADE guarantees.

---

## Competitive Positioning and TCO

| Dimension | ECC (`v2.2.3`) | CCG Workflow (`v3.8.5`) | Sharbh Core (`cargo xtask` / `srxd`) |
| --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | JS/Node + shell + Python | TypeScript + `codeagent-wrapper/` | Pure Rust (`srx-xtask` + `srx-agent`) |
| Harness coverage | `19` `#install-ecc` targets | Claude/Codex/Gemini multi-model | Core 6 rendered + native `srx` |
| Idle RAM / footprint | `Unmeasured` (host-dependent) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license cost; teams absorb Node/Python maintenance, manual MCP auditing, and upstream schema churn across 19 targets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-tool developer:** Wants one canonical set of `agents/`, `skills/`, and `rules/` synced across Cursor, Claude Code, Codex, Qoder, AtomCode, CodeBuddy, and JoyCode.
* **Platform engineer:** Wants schema-validated `manifests/` and reusable `mcp-configs/` distributed reproducibly across engineering teams.
* **Security operator:** Wants audited hooks and zero-trust secret isolation beyond advisory Markdown guides (`the-security-guide.md`).
* **Switching costs and lock-in:** Low — plain Markdown, YAML (`agent.yaml`), and **`MIT`** licensing make migration to pure-Rust `.agents/` straightforward.

---

## STRIDE Threat Model

| Category | Risk in ECC (`v2.2.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Malicious fork or modified `install.sh` pipe | Verify SSH-signed tags and pure-Rust `srx-verify` |
| **Tampering** | Compromised MCP config or hook script | Enforce `srx-sandbox` and `cargo xtask flow agents check` |
| **Repudiation** | Unlogged hook decisions across 19 hosts | Record immutable tool receipts inside `srx-verify` |
| **Information Disclosure** | Host hooks read plaintext `.env` secrets | Keep credentials isolated strictly inside `srx-vault` |
| **Denial of Service** | Recursive hook triggers stall host CLI | Bound hook runtime and retries inside `srx-policy` |
| **Elevation of Privilege** | Unsandboxed shell/Node hook executes freely | Execute external tools fail-closed inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Upstream harness breaks plugin schema | Medium | High | Broken hooks/rules on target | `tests/` + CI drift check | Regenerate via `cargo xtask flow agents render` |
| Untrusted MCP server copied unreviewed | High | Medium | Repo or secret exposure | `the-security-guide.md` / `srx-policy` | Sandbox MCP inside `srx-sandbox` |
| Missing Node/Python runtime breaks script | Medium | Medium | Hook or dashboard fails | Pre-flight check | Replace with pure-Rust `srx` subcommands |
| Drift between `.agents/` and target dirs | Low | High | Stale agent rules | `cargo xtask flow agents check` | Re-render cleanly and commit |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power users and engineering teams juggling multiple AI coding CLIs and IDEs simultaneously. |
| **Positioning & Messaging** | Markets the comprehensive cross-harness collection of agents, skills, rules, hooks, and MCP configs (`ecc.tools`). |
| **Distribution & Acquisition Channels** | Viral GitHub growth (`329,084` stars), `affaan-m/everything-claude-code` redirect, `install.sh`/`install.ps1`, and native plugin directories. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Developers drop in battle-tested rules and hooks in minutes, then contribute new target adapters back upstream. |
| **Ecosystem, Partnerships & Moats** | Unmatched `329,084`-star network effect and breadth across 19 harness targets. |
| **Retention, Expansion & Risks** | Multi-harness convenience keeps teams returning; closed vendor hosts copying features erode external adapter demand. |

### Sharbh Counter-GTM Playbook

* **Zero-interpreter rendering:** Replace `install.sh`/`install.ps1`/Node/`ecc_dashboard.py` with pure-Rust `cargo xtask flow agents render` and `check`.
* **Runtime enforcement, not just Markdown:** Pair canonical `.agents/` rules with real kernel/sandbox `srx-policy` enforcement and `srx-vault` secrets.
* **First-party multi-surface ADE:** Eliminate the need to synchronize 19 divergent third-party harnesses by uniting CLI, TUI, and GUI over `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ECC Effective Today

* Sets the ecosystem benchmark (`329,084` stars, `47,964` forks, **`MIT`**, `v2.2.3`) for canonical cross-harness agent instructions, `skills/`, `rules/`, `hooks/`, `mcp-configs/`, and 19 `#install-ecc` targets.

### 2. How Sharbh Outperforms or Uses It

* **Pure-Rust canonical renderer:** Replaces polyglot JS/shell/Python scripts with `cargo xtask flow agents render` and `check` over `.agents/` under **`Apache-2.0`** (`ADR-0008`).
* **Fail-closed runtime hooks:** Upgrades advisory host scripts into sandboxed `srx-policy` gates inside `srx-sandbox` with `srx-vault` secrets.
* **Full ecosystem audit:** Sharbh now catalogs all 19/19 `#install-ecc` harness targets inside `./dossiers/`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing shell installers (`install.sh`, `install.ps1`), Node JS hooks, and Python dashboards (`ecc_dashboard.py`).
* Relying on external host CLIs for sandboxing, secret isolation, and hook integrity.
* Maintaining fragile `legacy-command-shims/` without a single unified daemon runtime.

---

## Primary Sources

* [affaan-m/ECC Repository (MIT)](https://github.com/affaan-m/ECC)
* [ECC Official Site](https://ecc.tools)
* [ECC `v2.2.3` Release Notes](https://github.com/affaan-m/ECC/releases/tag/v2.2.3)
* [ECC `LICENSE` (MIT)](https://github.com/affaan-m/ECC/blob/main/LICENSE)

---

## Cross-References

* [CCG Workflow Dossier](../ccg-workflow/README.md)
* [Qoder Dossier](../qoder/README.md)
* [AtomCode Dossier](../atomcode/README.md)
* [CodeBuddy Dossier](../codebuddy/README.md)
* [JoyCode Dossier](../joycode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
