# CCG Workflow

* **Category:** Section 4. CLI, TUI & Desktop Coding Agents (Multi-Model Orchestration Companion)
* **Source / Distribution:** [fengshao1227/ccg-workflow](https://github.com/fengshao1227/ccg-workflow) *(`ccg.fengshao1227.com`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`, Copyright 2025 fengshao1227)
* **Language / Stack:** **TypeScript** multi-model workflow CLI (`src/`, `bin/`, `codeagent-wrapper/`, `dsh-ccg/`, `templates/`, `assets/`, `.agents/`, `.claude-plugin/`, `build.config.ts`, `package.json`, `pnpm-lock.yaml`, `tsconfig.json`, `vitest.config.ts`, `CLAUDE.md`, `SECURITY.md`, `CHANGELOG.md`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **CCG Workflow** (`fengshao1227/ccg-workflow`, companion to `affaan-m/ECC`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fengshao1227/ccg-workflow` | SPDX `MIT` | release `v3.8.5` (tag; `preset` binary release `2026-12-08`) | stars `6,007` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `bin/` TypeScript CLI built with `pnpm` and `build.config.ts`, plus pre-built `codeagent-wrapper/` binaries. |
| **TUI** | Partial | Interactive workflow prompts and setup wizards run inside terminal sessions. |
| **Desktop GUI** | None | CLI/plugin orchestrator only. |
| **IDE** | Partial | Ships `.claude-plugin/` and `.agents/` definitions consumed inside Claude Code and peer editors. |
| **Web** | None | Documentation portal at `ccg.fengshao1227.com`; no bundled web app. |
| **Mobile** | None | Workstation CLI workflow only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,007` stars, `459` forks, and `1` open issue on `fengshao1227/ccg-workflow` (`main` branch).
* **Tag vs. binary release split:** Latest git tag is `v3.8.5` (preceded by `v3.8.4`–`v3.8.1`), while release `preset` (`2026-12-08`) distributes `Pre-built Binaries (codeagent-wrapper)`.
* **Plugin & agent trees:** Repository includes `.claude-plugin/`, `.agents/`, `dsh-ccg/`, and `templates/`.
* **Build and test stack:** `package.json`, `pnpm-lock.yaml`, `build.config.ts`, `tsconfig.json`, and `vitest.config.ts`.

---

## Core Concepts and Technical Mechanisms

* **Multi-model workflow orchestration (`src/`, `templates/`):** Coordinates complementary coding agents across planning, implementation, and review stages inside one workflow.
* **TypeScript CLI entrypoint (`bin/`, `build.config.ts`):** Packages interactive setup and command orchestration via `pnpm-lock.yaml` and `tsconfig.json`.
* **Native wrapper bridge (`codeagent-wrapper/`):** Ships pre-built helper binaries (`preset` release `2026-12-08`) to invoke external coding agent CLIs uniformly.
* **Sub-workflow module (`dsh-ccg/`):** Separates specialized shell or workflow integration templates from core TypeScript logic.
* **Claude plugin integration (`.claude-plugin/`):** Registers workflow commands and metadata cleanly inside Claude Code plugin loaders.
* **Canonical agent directory (`.agents/`):** Declares agent rules and prompts using open repository conventions alongside `CLAUDE.md`.
* **Prompt and asset library (`templates/`, `assets/`):** Centralizes reusable multi-agent workflow scaffolds and visual documentation assets.
* **Unit test suite (`vitest.config.ts`):** Verifies CLI logic and template generation with Vitest.
* **Release history ledger (`CHANGELOG.md`):** Documents rapid `v3.8.1`–`v3.8.5` iteration with very low backlog (`1` open issue).
* **Security disclosure doc (`SECURITY.md`):** Publishes maintainer reporting expectations alongside **`MIT`** licensing.
* **Companion ecosystem role:** Referenced beside `affaan-m/ECC` for delegating subtasks across external agent CLIs without locking into one model vendor.
* **Why Sharbh supersedes it:** CCG Workflow wraps external third-party agent CLIs through `codeagent-wrapper/` and TypeScript/pnpm scripts. Sharbh replaces wrapper chains with native pure-Rust multi-agent orchestration (`srxd`, `srx-agent`, `srx-router`, `srx-verify`) under **`Apache-2.0`** (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer"] --> CLI["CCG Workflow CLI (bin/, v3.8.5, MIT)"]
    CLI --> Tpl["templates/ + .claude-plugin/ + .agents/"]
    CLI --> Wrap["codeagent-wrapper/ (preset binaries)"]
    Wrap --> A1["External Agent CLI A"]
    Wrap --> A2["External Agent CLI B"]
    Wrap --> DSH["dsh-ccg/ Integration"]
```

---

## Release Notes and Feature Evolution

* **`v3.8.5` tag & `pushed 2026-12-25` (`6,007` stars, `459` forks, `1` open issue, `MIT`):** Active rapid iteration across `v3.8.1`–`v3.8.5` with remarkably tight issue triage.
* **`preset` release (`2026-12-08`):** Publishes `Pre-built Binaries (codeagent-wrapper)` separately from source semver tags.
* **Modern TS tooling:** Maintains `pnpm-lock.yaml`, `build.config.ts`, `tsconfig.json`, and `vitest.config.ts` cleanly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Project config files:** `package.json`, `pnpm-lock.yaml`, `build.config.ts`, `CLAUDE.md`, `.agents/`, `.claude-plugin/`, and `templates/`.
* **Runtime prerequisites:** Node.js/`pnpm` for CLI plus downloaded `codeagent-wrapper` binaries and underlying external agent CLIs.
* **Security scope:** Verify checksums on pre-built `codeagent-wrapper` binaries before execution; Sharbh runs zero external wrapper binaries outside `srx-sandbox`.
* **Keybindings:** None; CLI and slash-command workflow orchestration.

---

## Developer Workflow Analysis

1. **Install CCG CLI:** Build or install via `pnpm` and configure `.claude-plugin/` and `.agents/` templates.
2. **Fetch wrapper binary:** Obtain `codeagent-wrapper` from the `preset` (`2026-12-08`) release to bridge external agent CLIs.
3. **Run multi-model flow:** Route planning, editing, and review steps across separate vendor CLI agents using `templates/`.
4. **Test modifications:** Execute `vitest.config.ts` suites against `src/` logic.
5. **Contrast with Sharbh:** `srx` routes heterogeneous models directly through one pure-Rust `srx-router` over isolated Git worktrees without spawning wrapped vendor CLIs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,007` stars, `459` forks, and `1` open issue on `fengshao1227/ccg-workflow` (`MIT`), verified via GitHub GraphQL on `2026-12-26`.
* **Wrapper subprocess latency and RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Multi-model task success rate:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Decoupled binary release (`preset`):** Distributing `codeagent-wrapper` binaries under a rolling `preset` release tag weakens immutable version-to-binary provenance compared to signed per-version releases.
* **Wrapper subprocess trust:** Delegating prompts and diffs to multiple external CLIs expands secret-leakage surface across disparate vendor auth stores.
* **Single-maintainer bus factor:** Strong velocity (`1` open issue, `pushed 2026-12-25`), yet `fengshao1227` represents concentrated personal maintainership.

---

## Architectural Trade-offs and Limitations

* **Wrapping existing CLIs vs. native daemon:** Reusing installed vendor CLIs avoids rebuilding auth/tool loops, yet inherits subprocess startup lag and inconsistent sandboxing.
* **TypeScript + pre-built wrapper vs. pure Rust:** Ships quickly for JS ecosystems while forcing dual verification of npm deps and rolling `preset` binaries.
* **Lightweight template layer vs. verifiable DAG:** Great for prompt delegation, weaker than atomic CoW worktree verification and signed receipts.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** codebase (`6,007` stars, `1` open issue, `v3.8.5`). | Wraps external CLIs instead of owning sandboxed execution. |
| Active `.agents/`, `.claude-plugin/`, `vitest.config.ts`, and `CHANGELOG.md`. | Rolling `preset` binary release obscures exact tag provenance. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs naturally with `affaan-m/ECC` for multi-model routing workflows. | Native pure-Rust ADEs supersede subprocess wrapper chains directly. |
| Low issue backlog enables rapid adaptation to new host schemas. | Concentrated personal maintainership increases continuity risk. |

* **Strategic takeaway:** Keep CCG Workflow's practical multi-model stage decomposition (plan, code, review across distinct models) while superseding `codeagent-wrapper` subprocesses with pure-Rust `srx-router` and `srx-agent` worktrees.

---

## Competitive Positioning and TCO

| Dimension | CCG Workflow (`v3.8.5`) | ECC (`v2.2.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | TypeScript + `codeagent-wrapper` | JS/Node + shell + Python | Pure Rust (`srx-router` + `srx-agent`) |
| Orchestration model | External CLI subprocess wrapper | Config/skill/hook renderer | Native daemon + isolated worktrees |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license cost; teams pay API/subscription fees for every wrapped external CLI plus runtime verification of `codeagent-wrapper` binaries.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Solo developer:** Wants simple multi-model routing (combining distinct planning and coding CLIs) inside Claude Code.
* **Tech lead / engineer:** Wants repeatable `.agents/` and `.claude-plugin/` workflow templates verified by Vitest.
* **Security operator:** Needs verifiable per-version binary provenance and isolated per-agent credentials absent from rolling wrapper binaries.
* **Switching costs and lock-in:** Low — **`MIT`** licensing, Markdown templates, and `.agents/` migrate cleanly into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in CCG Workflow (`v3.8.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Swapped rolling `preset` `codeagent-wrapper` binary | Require SSH-signed per-version tags verified in `srx-verify` |
| **Tampering** | Malicious template or wrapper modifies repo | Run external agents inside `srx-sandbox` |
| **Repudiation** | Subprocess CLI calls lack unified audit log | Record model/diff receipts inside `srx-verify` |
| **Information Disclosure** | Prompts leak secrets across multiple CLI providers | Route via `srx-vault` and fail-closed redaction |
| **Denial of Service** | Hung external agent subprocess stalls pipeline | Enforce timeouts and cancellation in `srx-policy` |
| **Elevation of Privilege** | Wrapped CLI executes unrestricted host commands | Isolate each worker inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Rolling `preset` binary drifts from `v3.8.5` | Medium | Medium | Broken wrapper flags | Hash/tag check | Pin exact SHA or eliminate wrapper binary |
| External vendor CLI changes flags | Medium | High | Workflow stage aborts | Exit code check | Replace CLI wrapping with native `srx-router` |
| Multi-CLI prompt leaks credential | High | Low | Secret exposure | `srx-policy` scan | Rotate key and store strictly in `srx-vault` |
| Orphaned subprocess holds file lock | Low | Medium | Repo state blocked | Process timeout | Reap workers via `srxd` supervision |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Claude Code and multi-model CLI power users seeking automated cross-vendor coding workflows. |
| **Positioning & Messaging** | Markets lightweight multi-model workflow orchestration bridging external agent CLIs (`ccg.fengshao1227.com`). |
| **Distribution & Acquisition Channels** | Distributed via `fengshao1227/ccg-workflow` (`6,007` stars), `.claude-plugin/`, and `preset` binary releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); users bring existing vendor CLI accounts. |
| **Sales Motion & Adoption Loop** | Fast plugin drop-in next to `affaan-m/ECC` drives organic word-of-mouth adoption. |
| **Ecosystem, Partnerships & Moats** | Tight `dsh-ccg/` + `.claude-plugin/` ergonomics and ultra-responsive `1`-issue maintenance. |
| **Retention, Expansion & Risks** | Multi-model routing solves real vendor lock-in; native multi-model ADEs absorb the category directly. |

### Sharbh Counter-GTM Playbook

* **Direct multi-model routing:** Dispatch planning, coding, and review roles through pure-Rust `srx-router` without subprocess wrapper binaries.
* **Signed per-version releases:** Replace rolling `preset` binary releases with deterministic SSH-signed `VERSION` tags.
* **Zero-wrapper worktree isolation:** Run parallel specialist agents in isolated Git worktrees supervised directly by `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CCG Workflow Effective Today

* Offers a clean, actively maintained **`MIT`** TypeScript workflow layer (`6,007` stars, `1` open issue, `v3.8.5`, pushed `2026-12-25`) integrating `.claude-plugin/`, `.agents/`, `templates/`, and `codeagent-wrapper/` binaries.

### 2. How Sharbh Outperforms or Uses It

* **Native Rust orchestration:** Supersedes `codeagent-wrapper` subprocess chains and TypeScript glue with `srxd`, `srx-router`, and `srx-agent` under **`Apache-2.0`** (`ADR-0008`).
* **Unified credential & audit plane:** Keeps keys strictly inside `srx-vault` and writes immutable per-stage receipts inside `srx-verify`.
* **Atomic release provenance:** Ships version-locked signed binaries instead of rolling `preset` asset tags.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Spawning multiple third-party CLI subprocesses with mismatched auth and sandbox boundaries.
* Separating rolling pre-built helper binaries (`preset`) from SemVer source tags.
* Concentrated single-maintainer wrapper maintenance tied to external CLI flag drift.

---

## Primary Sources

* [fengshao1227/ccg-workflow Repository (MIT)](https://github.com/fengshao1227/ccg-workflow)
* [CCG Workflow Official Site](https://ccg.fengshao1227.com)
* [CCG `v3.8.5` Tag](https://github.com/fengshao1227/ccg-workflow/releases/tag/v3.8.5)
* [CCG `LICENSE` (MIT)](https://github.com/fengshao1227/ccg-workflow/blob/main/LICENSE)

---

## Cross-References

* [ECC Dossier](../ecc/README.md)
* [Qoder Dossier](../qoder/README.md)
* [AtomCode Dossier](../atomcode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
