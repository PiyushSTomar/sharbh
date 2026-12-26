# Tencent CodeBuddy

* **Category:** Section 4. CLI, TUI & Desktop Coding Agents (ECC `#install-ecc` Target)
* **Source / Distribution:** [copilot.tencent.com](https://copilot.tencent.com) *(Homebrew tap [Tencent-CodeBuddy/homebrew-tap](https://github.com/Tencent-CodeBuddy/homebrew-tap))*
* **Access & License:** **Proprietary** *(closed-source IDE, plugins, and CLI; Homebrew tap is **`MIT`**, `2` stars, pushed `2026-12-25`)*
* **Language / Stack:** Closed-source IDE + VS Code/JetBrains/WeChat DevTools plugins + `@tencent-ai/codebuddy-code` (`codebuddy` / `cbc`, npm Node 18.20+ or beta native installer)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CodeBuddy** (`copilot.tencent.com`, ECC `--target codebuddy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Tencent-CodeBuddy/homebrew-tap` (tap only) | SPDX `Proprietary` (core) / `MIT` (tap) | release `Undisclosed` | stars `2` (tap) | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@tencent-ai/codebuddy-code` exposes `codebuddy` and `cbc` commands via npm (Node 18.20+) or beta native installer. |
| **TUI** | Full | Interactive terminal agent session reading `.codebuddy/` project configs and `~/.codebuddy/models.json`. |
| **Desktop GUI** | Full | Standalone CodeBuddy IDE paired with `WorkBuddy` (`workbuddy.ai`) workflows. |
| **IDE** | Full | Extensions for VS Code, JetBrains, and WeChat DevTools. |
| **Web** | Partial | Vendor portal and account console at `copilot.tencent.com`. |
| **Mobile** | None | No documented native mobile IDE client. |
| **Tablet** | None | No documented tablet client. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified npm package and aliases:** `@tencent-ai/codebuddy-code` installed globally provides `codebuddy` and `cbc`.
* **Verified installer endpoints:** Beta native installers hosted at `copilot.tencent.com/cli/install.sh` and `install.ps1`.
* **Verified CLI flag:** `--mcp-config ./mcp.json` loads external Model Context Protocol server definitions.
* **Verified config paths:** `~/.codebuddy/models.json` stores model definitions; `.codebuddy/` holds project rules and ECC `--target codebuddy` files.

---

## Core Concepts and Technical Mechanisms

* **Multi-surface Tencent Cloud suite (`copilot.tencent.com`):** Spans desktop IDE, VS Code, JetBrains, WeChat DevTools, and terminal CLI (`@tencent-ai/codebuddy-code`).
* **CLI command aliases (`codebuddy`, `cbc`):** Offers both full and short binaries backed by npm (Node 18.20+) or beta native binaries.
* **MCP server flag (`--mcp-config ./mcp.json`):** Wires external MCP tool servers per invocation without global config mutation.
* **Local model registry (`~/.codebuddy/models.json`):** Declares custom and region-specific LLM endpoints in JSON.
* **Workspace config directory (`.codebuddy/`):** Hosts repo-scoped rules, skills, and ECC `--target codebuddy` artifacts.
* **Dual-region routing (Intl vs. China/iOA):** Routes international users to Claude/GPT/Gemini and China/iOA enterprise users to Hunyuan and DeepSeek.
* **WeChat DevTools integration:** Targets mini-program developers inside Tencent's native developer ecosystem.
* **Companion workspace link (`WorkBuddy`, `workbuddy.ai`):** Connects coding workflows to broader knowledge-worker automation.
* **Homebrew tap distribution (`Tencent-CodeBuddy/homebrew-tap`):** Ships `Formula/` recipes under **`MIT`** (`2` stars, pushed `2026-12-25`).
* **Beta native installer (`install.sh` / `install.ps1`):** Transitions away from Node 18.20+ requirement toward standalone binaries.
* **ECC target compatibility (`--target codebuddy`):** Enables shared cross-harness skills and rules inside `.codebuddy/`.
* **Why Sharbh supersedes it:** Sharbh replaces closed-source dual-region CLI/IDE binaries and shell-script installers with a pure-Rust **`Apache-2.0`** ADE (`srxd`, `srx-agent`, `srx-sandbox`, `srx-vault`) featuring explicit local-first routing and zero proprietary lock-in (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer"] --> IDE["CodeBuddy IDE / VS Code / JetBrains / WeChat"]
    Dev --> CLI["codebuddy / cbc (@tencent-ai/codebuddy-code)"]
    CLI --> Cfg[".codebuddy/ + ~/.codebuddy/models.json"]
    CLI --> MCP["--mcp-config ./mcp.json"]
    CLI --> Region{"Dual-Region Router"}
    Region --> Intl["Intl: Claude / GPT / Gemini"]
    Region --> CN["China / iOA: Hunyuan / DeepSeek"]
    IDE --> WB["WorkBuddy (workbuddy.ai)"]
```

---

## Release Notes and Feature Evolution

* **Homebrew tap freshness (`2026-12-25`, `MIT`, `2` stars):** `Tencent-CodeBuddy/homebrew-tap` maintains active `Formula/` updates.
* **Beta native installer (`2026`):** Added `copilot.tencent.com/cli/install.sh` and `install.ps1` alongside `@tencent-ai/codebuddy-code` (Node 18.20+).
* **Closed-source core ledger (`Undisclosed`):** No public GitHub release notes exist for the proprietary IDE or CLI core.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `~/.codebuddy/models.json`, `.codebuddy/`, and ad-hoc `--mcp-config ./mcp.json`.
* **Runtime prerequisite:** Node 18.20+ for npm distribution, or beta native binary installer.
* **Security scope:** Keep API credentials out of plain `~/.codebuddy/models.json`; Sharbh stores all credentials strictly in `srx-vault` and runs MCP servers inside `srx-sandbox`.
* **Keybindings:** `Undisclosed` in public CLI docs; IDE plugins follow host editor defaults.

---

## Developer Workflow Analysis

1. **Install CLI:** Install `@tencent-ai/codebuddy-code` (Node 18.20+), use `Tencent-CodeBuddy/homebrew-tap`, or run the beta native installer.
2. **Load ECC target:** Run ECC installer with `--target codebuddy` to populate `.codebuddy/`.
3. **Configure models and MCP:** Edit `~/.codebuddy/models.json` and pass `--mcp-config ./mcp.json` when starting `codebuddy` or `cbc`.
4. **Switch surfaces:** Continue work inside VS Code, JetBrains, WeChat DevTools, or standalone IDE backed by dual-region routing.
5. **Contrast with Sharbh:** `srx` consolidates CLI, TUI, and GUI over one `srxd` daemon with pure-Rust `srx-vault` keys and fail-closed `srx-policy` controls.

---

## Empirical Metrics and Benchmarks

* **Tap adoption signal:** `Tencent-CodeBuddy/homebrew-tap` holds `2` stars and active `2026-12-25` pushes (`MIT`).
* **CLI cold-start and idle RAM (`codebuddy` / `cbc`):** `Unmeasured` inside the Sharbh benchmark harness.
* **Dual-region latency and task pass rate:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`, and CodeBuddy core is closed-source without a public advisory feed (no CVEs invented).
* **Remote curl/pipe installer risk:** Beta `install.sh` and `install.ps1` installers execute remote scripts without verifiable reproducible source builds.
* **Plaintext model config:** Storing endpoints or API tokens inside `~/.codebuddy/models.json` exposes secrets to any local process or agent.
* **Closed-source dual-region routing:** Switching between Intl (`Claude`/`GPT`/`Gemini`) and China/iOA (`Hunyuan`/`DeepSeek`) raises data-residency auditing burdens when routing internals are opaque.
* **Community switcher exposure:** Third-party tools like `NextAgentX/qoder-trae-workbuddy-switch` (`819` stars) touch credential stores outside vendor support.

---

## Architectural Trade-offs and Limitations

* **WeChat + dual-region reach vs. closed source:** Strong ecosystem fit for Tencent Cloud and WeChat teams, but impossible to audit for air-gapped or zero-trust shops.
* **npm Node 18.20+ CLI vs. native Rust binary:** Fast JS distribution lowers shipping friction while adding runtime overhead and dependency supply-chain risk.
* **Enterprise iOA coupling vs. portable ADE:** Tight corporate SSO helps internal Tencent/China adoption yet locks workflows into vendor endpoints.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Full IDE, WeChat DevTools, VS Code, JetBrains, and `codebuddy`/`cbc` CLI suite. | Closed-source proprietary core with `Undisclosed` internals. |
| Dual-region routing (Claude/GPT/Gemini and Hunyuan/DeepSeek) + `--mcp-config`. | Plain `~/.codebuddy/models.json` and Node 18.20+ npm runtime overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Beta native installer removes Node 18.20+ friction for CLI developers. | Open pure-Rust agents win regulated teams demanding full source auditability. |
| ECC `--target codebuddy` brings large reusable rule and skill libraries. | Unofficial switchers signal frustration with vendor-locked accounts. |

* **Strategic takeaway:** Match CodeBuddy's clean `--mcp-config` ergonomics and short `cbc` alias ergonomics inside Sharbh's `srx` CLI while superseding closed-source dual-region routing with transparent pure-Rust **`Apache-2.0`** infrastructure.

---

## Competitive Positioning and TCO

| Dimension | CodeBuddy (`copilot.tencent.com`) | Qoder (`qoder.com`) | JoyCode (`joycode.jd.com`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **Proprietary** | **Proprietary** | **Proprietary** IDE / **`MIT`** agent | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | Closed + Node 18.20+ npm | Closed + Node 18+ hooks | Closed IDE + Python agent | Pure Rust (`srx-agent`) |
| CLI distribution | npm / Homebrew tap / beta installer | IDE + `qoder` CLI | `cli.py` (agent only) | Single pure-Rust binary (`srx`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `Undisclosed` enterprise seat pricing; teams also carry Node 18.20+ lifecycle cost and dual-region compliance reviews.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Mini-program developer:** Wants AI coding tightly integrated inside WeChat DevTools, VS Code, and JetBrains.
* **Enterprise engineer:** Wants single-tool routing across Hunyuan/DeepSeek (China/iOA) or Claude/GPT/Gemini (Intl).
* **Security operator:** Needs deterministic data-residency guarantees, OS-keychain secret storage, and zero unverified remote shell installers.
* **Switching costs and lock-in:** Medium — `.codebuddy/` ECC files and `mcp.json` port easily, while iOA enterprise SSO and `WorkBuddy` links retain teams.

---

## STRIDE Threat Model

| Category | Risk in CodeBuddy | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered beta `install.sh` / `install.ps1` script | Ship signed Rust binaries verified in `srx-verify` |
| **Tampering** | Untrusted `--mcp-config` server modifies workspace | Run all MCP servers inside `srx-sandbox` |
| **Repudiation** | Opaque dual-region routing obscures model target | Log immutable region and model receipts in `srx-verify` |
| **Information Disclosure** | Keys leaked in `~/.codebuddy/models.json` | Store API credentials exclusively inside `srx-vault` |
| **Denial of Service** | Heavy npm transitive tree or stuck MCP server | Enforce pure-Rust timeouts in `srx-policy` |
| **Elevation of Privilege** | Unscoped CLI tool calls run directly on host | Require fail-closed `srx-policy` approvals |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Wrong region selected in dual-region router | High | Low | Data-residency violation | Audit log review | Pin explicit allowlisted endpoint in `srx-policy` |
| `~/.codebuddy/models.json` exposes API key | High | Medium | Credential compromise | Secret scanner | Rotate key and move into `srx-vault` |
| Node 18.20+ mismatch breaks `cbc` | Medium | Medium | CLI startup failure | Runtime check | Use native pure-Rust `srx` binary |
| Beta native installer fetch fails offline | Low | Medium | Provisioning stall | Network error | Keep offline-verified release archive |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | WeChat mini-program developers, Tencent Cloud customers, and dual-region China/global enterprises. |
| **Positioning & Messaging** | Markets unified IDE, plugin, and CLI coding assistance bridging global frontier models and Hunyuan/DeepSeek. |
| **Distribution & Acquisition Channels** | Distributed via `copilot.tencent.com`, npm `@tencent-ai/codebuddy-code`, `Tencent-CodeBuddy/homebrew-tap`, and ECC. |
| **Pricing, Packaging & Monetization** | **Proprietary** commercial SaaS; exact pricing `Undisclosed` in public CLI/tap repos. |
| **Sales Motion & Adoption Loop** | Zero-friction VS Code/WeChat plugin install feeds enterprise iOA and `WorkBuddy` expansion. |
| **Ecosystem, Partnerships & Moats** | Tencent Cloud, WeChat DevTools exclusivity, and dual-region model routing. |
| **Retention, Expansion & Risks** | Corporate iOA and `WorkBuddy` retain seats; closed-source binaries deter regulated open-source buyers. |

### Sharbh Counter-GTM Playbook

* **Explicit region-pinned routing:** Let operators lock exact local or cloud inference endpoints inside `srx-policy` with verifiable receipts.
* **Vaulted model definitions:** Replace plaintext `~/.codebuddy/models.json` with encrypted `srx-vault` storage.
* **Pure-Rust native binary:** Remove Node 18.20+ and `install.sh` beta risks with reproducible signed **`Apache-2.0`** Rust releases.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Tencent CodeBuddy Effective Today

* Offers broad IDE coverage (VS Code, JetBrains, WeChat DevTools, desktop IDE), short CLI aliases (`codebuddy` / `cbc`), `--mcp-config ./mcp.json`, and dual-region routing across Intl and China/iOA models.

### 2. How Sharbh Outperforms or Uses It

* **Single auditable pure-Rust core:** Replaces closed-source multi-surface binaries and Node 18.20+ npm runtime with `srxd`, `srx-ui`, and `srx-agent` under **`Apache-2.0`** (`ADR-0008`).
* **Encrypted & policy-gated config:** Replaces plaintext `~/.codebuddy/models.json` with `srx-vault` and enforces explicit data-residency locks in `srx-policy`.
* **Sandboxed MCP execution:** Isolates every external MCP server inside `srx-sandbox` with recorded `srx-verify` receipts.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Proprietary closed-source core with opaque dual-region routing internals.
* Plaintext credential configuration inside user home JSON files.
* Remote `install.sh`/`install.ps1` bootstrap scripts outside reproducible package verification.

---

## Primary Sources

* [CodeBuddy Official Site](https://copilot.tencent.com)
* [Tencent-CodeBuddy/homebrew-tap (MIT)](https://github.com/Tencent-CodeBuddy/homebrew-tap)
* [WorkBuddy Companion Site](https://workbuddy.ai)
* [NextAgentX/qoder-trae-workbuddy-switch (Community Reference)](https://github.com/NextAgentX/qoder-trae-workbuddy-switch)

---

## Cross-References

* [Qoder Dossier](../qoder/README.md)
* [AtomCode Dossier](../atomcode/README.md)
* [JoyCode Dossier](../joycode/README.md)
* [ECC Dossier](../ecc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
