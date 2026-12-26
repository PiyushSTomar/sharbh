# AtomCode

* **Category:** Section 4. CLI, TUI & Desktop Coding Agents (ECC `#install-ecc` Target)
* **Source / Distribution:** [atomgit-atomcode/atomcode](https://github.com/atomgit-atomcode/atomcode) *(`atomcode.atomgit.com`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`, Copyright 2026 Yubang Xu)
* **Language / Stack:** **Rust** coding agent workspace (`crates/`, `webui/`, `extensions/`, `gates/`, `evals/`, `integrations/`, `packages/`, `docker/`, `docs/`, `examples/`, `scripts/`, `site/`, `vendor/`, 15 `android-*` dirs, `Cargo.toml`, `Cargo.lock`, `.mcp.json.example`, `AGENTS.md`, `CONTEXT.md`, `latest.json`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **AtomCode** (`atomgit-atomcode/atomcode`, ECC `--target atomcode`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `atomgit-atomcode/atomcode` | SPDX `MIT` | release `v5.3.1` | stars `248` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust workspace (`crates/`, `Cargo.toml`) deployed via AtomCode CLI and ECC `--target atomcode` (`~/.atomcode/`). |
| **TUI** | Full | Terminal coding-agent workflow backed by Rust crates and `CONTEXT.md` session state. |
| **Desktop GUI** | Partial | Bundled web/desktop assets (`webui/`, `packages/`, `extensions/`) and release metadata (`latest.json`). |
| **IDE** | Partial | Ships `extensions/`, `.mcp.json.example`, and `AGENTS.md` for editor and agent interop. |
| **Web** | Full | Dedicated `webui/` frontend and documentation `site/` inside the monorepo. |
| **Mobile** | Full | Unusual 15 `android-*` cross-compile dirs (`android/`, `android-bash/`, `android-clang/`, `android-cmake/`, `android-go/`, `android-ninja/`, `android-node/`, `android-openssh/`, `android-perl/`, `android-pkgconf/`, `android-rsync/`, `android-tar/`, `android-tools/`, `android-unzip/`, `android-zig/`). |
| **Tablet** | Partial | Inherits `webui/` and Android packaging assets. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `248` stars, `44` forks, and `12` open issues on `atomgit-atomcode/atomcode` (`main` branch).
* **Release tagging pattern:** Latest SemVer tag `v5.3.1` plus rapid timestamp tags such as `快速发布-atomcode-release-20261225120400`.
* **ECC target path:** ECC `--target atomcode` installs configuration into `~/.atomcode/`.
* **MCP configuration template:** Root includes `.mcp.json.example` for external tool server declarations.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust core workspace (`crates/`, `Cargo.toml`, `Cargo.lock`):** Organizes agent runtime logic, tool execution, and CLI surfaces in modular Rust crates.
* **Web UI companion (`webui/`):** Ships a dedicated browser frontend coupled to the Rust agent backend.
* **Extension layer (`extensions/`, `integrations/`, `packages/`):** Separates add-on adapters, external integrations, and distributable packages.
* **Quality and evaluation harness (`gates/`, `evals/`):** Embeds policy gates and benchmark evaluation suites directly inside the primary repo.
* **Containerized packaging (`docker/`):** Provides container recipes for isolated runtime execution and CI testing.
* **Android native toolchain bundle (15 `android-*` dirs):** Bundles `android-bash/`, `android-clang/`, `android-cmake/`, `android-go/`, `android-ninja/`, `android-node/`, `android-openssh/`, `android-perl/`, `android-pkgconf/`, `android-rsync/`, `android-tar/`, `android-tools/`, `android-unzip/`, and `android-zig/`.
* **Context and agent instructions (`AGENTS.md`, `CONTEXT.md`):** Documents repository conventions and persistent context guidance at the root.
* **MCP template (`.mcp.json.example`):** Supplies sample configuration for Model Context Protocol server wiring.
* **Vendored dependencies and scripts (`vendor/`, `scripts/`):** Carries local vendored assets and automation helpers inside the monorepo.
* **Update manifest (`latest.json`):** Publishes release metadata for auto-update checks alongside timestamp tags.
* **Documentation and landing site (`docs/`, `examples/`, `site/`):** Co-locates guides, usage examples, and static marketing pages.
* **Why Sharbh supersedes it:** AtomCode uses **`MIT`** Rust and shares strong engineering instincts (`crates/`, `gates/`, `evals/`), yet ships a sprawling Android-bundled monorepo (`vendor/`, `scripts/`, timestamp tags). Sharbh keeps core ADE crates modular, pure Rust, zero-vendor-bloat, and **`Apache-2.0`** (`srxd`, `srx-agent`, `srx-sandbox`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    User["Developer (Desktop / Android)"] --> CLI["AtomCode Rust CLI (crates/, v5.3.1, MIT)"]
    User --> Web["webui/ Frontend"]
    CLI --> Ctx["AGENTS.md + CONTEXT.md + ~/.atomcode/"]
    CLI --> MCP[".mcp.json.example (MCP Servers)"]
    CLI --> Gates["gates/ + evals/"]
    CLI --> Ext["extensions/ + integrations/ + packages/"]
    Ext --> Android["15 android-* Toolchain Dirs"]
```

---

## Release Notes and Feature Evolution

* **`v5.3.1` & timestamp tag `快速发布-atomcode-release-20261225120400` (`pushed 2026-12-26`, `248` stars, `MIT`):** Active rapid-release cadence mixing SemVer tags with timestamped fast-release tags.
* **Low open-issue backlog (`12` open issues, `44` forks):** Reflects tight maintainer iteration under AtomGit sponsorship (`atomgit-atomcode`).
* **Multi-surface expansion (`webui/`, `15 android-*` dirs):** Extended beyond desktop CLI into browser UI and self-contained Android developer environments.

---

## Application Settings, Keybindings, and Configuration Schema

* **Primary workspace files:** `~/.atomcode/` (ECC target), `.mcp.json.example`, `AGENTS.md`, `CONTEXT.md`, `Cargo.toml`, and `latest.json`.
* **Security scope:** Treat bundled `android-*` binaries, `scripts/`, and `.mcp.json` servers as external execution surfaces; Sharbh isolates untrusted MCP tools inside `srx-sandbox`.
* **Keybindings:** Terminal and `webui/` defaults; exact shortcut matrix `Undisclosed` in root metadata.

---

## Developer Workflow Analysis

1. **Install ECC target:** Configure `~/.atomcode/` via ECC `--target atomcode` to load shared skills and rules.
2. **Wire MCP servers:** Copy `.mcp.json.example` to activate external tool integrations.
3. **Run Rust agent with gates:** Execute tasks across CLI or `webui/` while validating behavior against `gates/` and `evals/`.
4. **Cross-platform mobile option:** Package toolchains from the 15 `android-*` dirs for on-device Android coding workflows.
5. **Contrast with Sharbh:** Sharbh separates ADE core (`srxd`), sandbox (`srx-sandbox`), and verification (`srx-verify`) without carrying 15 bundled binary toolchain directories inside the core repo.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `248` stars, `44` forks, and `12` open issues on `atomgit-atomcode/atomcode` (`MIT`).
* **Idle RAM and cold-start latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Evaluation suite pass rates (`evals/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Supply-chain footprint of 15 `android-*` dirs:** Bundling `android-openssh/`, `android-clang/`, `android-node/`, `android-perl/`, `android-go/`, and `android-zig/` widens patch and audit scope dramatically.
* **Mixed release tagging:** Timestamp tags (`快速发布-atomcode-release-...`) alongside `v5.3.1` complicate deterministic SemVer pinning and automated upgrade checks.
* **Small community scale:** At `248` stars, independent third-party security audits remain limited compared to larger Rust peers.

---

## Architectural Trade-offs and Limitations

* **All-in-one Android bundle vs. lean core repo:** Co-locating 15 `android-*` directories simplifies mobile packaging but bloats repository maintenance and SBOM auditing.
* **Rapid timestamp releases vs. SemVer stability:** Fast releases ship fixes daily yet weaken reproducibility for regulated teams.
* **Single-vendor AtomGit focus vs. neutral governance:** Clean **`MIT`** code reduces license friction, though roadmap direction centers on AtomGit (`atomcode.atomgit.com`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** Rust workspace with `gates/`, `evals/`, and `webui/`. | Bloated repo scope from 15 `android-*` dirs and `vendor/`. |
| Rare native Android toolchain ambition plus active `2026-12-26` commits. | Small star base (`248` stars) and non-ASCII timestamp release tags. |

| Opportunities | Threats |
| :--- | :--- |
| ECC `--target atomcode` exposes `~/.atomcode/` to a massive skill ecosystem. | Larger Rust coding agents (`codex-cli`, `goose`, `sharbh`) draw broader audits. |
| `gates/` and `evals/` set a strong discipline for verified agent workflows. | Heavy bundled toolchain maintenance risks CVE lag on Android binaries. |

* **Strategic takeaway:** Respect AtomCode's **`MIT`** Rust core, `gates/`, and `evals/` layout, but supersede its sprawling bundled Android monorepo with a clean, modular **`Apache-2.0`** ADE core.

---

## Competitive Positioning and TCO

| Dimension | AtomCode (`v5.3.1`) | OpenCode (`opencode.ai`) | Goose (`block/goose`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | Rust + `webui/` + 15 `android-*` | TypeScript/Bun | Rust | Pure Rust (`srx-agent`) |
| Release cadence | SemVer + timestamp tags | Frequent SemVer | Frequent SemVer | Strict SemVer (`VERSION`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license cost; teams absorb model API spend, Android SBOM scanning, and release-pinning overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust CLI developer:** Wants a fast, **`MIT`**-licensed Rust coding agent with `gates/` and `.mcp.json` extensibility.
* **Mobile/on-device engineer:** Wants bundled Android native toolchains (`android-clang`, `android-go`, `android-zig`, `android-node`) for portable builds.
* **Security operator:** Wants clean SBOM boundaries without unpinned timestamp tags or 15 vendored toolchain directories.
* **Switching costs and lock-in:** Low — **`MIT`** licensing, `~/.atomcode/`, `AGENTS.md`, and `.mcp.json.example` migrate cleanly across ECC targets.

---

## STRIDE Threat Model

| Category | Risk in AtomCode (`v5.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered `latest.json` update manifest | Verify SSH-signed tags and hashes in `srx-verify` |
| **Tampering** | Compromised binary inside `android-*` or `vendor/` | Keep zero vendored toolchains; verify crates via Cargo |
| **Repudiation** | Timestamp tags obscure exact source revision | Enforce strict SemVer tags signed with SSH |
| **Information Disclosure** | Unscoped MCP servers read repo secrets | Isolate MCP servers in `srx-sandbox` with `srx-vault` |
| **Denial of Service** | Unbounded eval or script run consumes host RAM | Cap worker limits inside `srx-policy` |
| **Elevation of Privilege** | Bundled `android-openssh`/`scripts/` run unsandboxed | Execute external commands strictly in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale CVE in bundled `android-*` binary | High | Medium | On-device host compromise | SBOM / `osv-scanner` | Rebuild from pinned upstream toolchains |
| Timestamp tag breaks CI version pin | Medium | Medium | Reproducibility failure | CI tag matcher | Pin explicit commit SHA or SemVer tag |
| `.mcp.json` server exposes local env | High | Low | Secret leakage | `srx-policy` check | Strip env vars and inject via `srx-vault` |
| `webui/` drift from Rust CLI crate | Medium | Low | Broken UI actions | `evals/` + `gates/` | Rebuild matching release tag |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AtomGit developers, Rust agent builders, and Android on-device coding enthusiasts. |
| **Positioning & Messaging** | Markets a fast Rust coding agent with `webui/`, `gates/`, `evals/`, and native Android support (`atomcode.atomgit.com`). |
| **Distribution & Acquisition Channels** | Distributed via `atomgit-atomcode/atomcode` (`248` stars), `latest.json` updates, `docker/`, and ECC `--target atomcode`. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Rapid timestamp releases and ECC `~/.atomcode/` compatibility pull in early adopters. |
| **Ecosystem, Partnerships & Moats** | AtomGit ecosystem ties, Rust `crates/` core, and unusually complete 15-dir Android bundle. |
| **Retention, Expansion & Risks** | On-device Android workflows create a niche moat; small community (`248` stars) limits enterprise pull. |

### Sharbh Counter-GTM Playbook

* **Clean modular crates:** Ship a lean pure-Rust **`Apache-2.0`** ADE without 15 bundled toolchain directories inside the core repo.
* **Strict SemVer governance:** Enforce SSH-signed `VERSION`-driven releases rather than mixed timestamp tags.
* **Built-in `srx-verify` gates:** Elevate `gates/` and `evals/` concepts into first-class fail-closed ADE verification receipts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes AtomCode Effective Today

* Delivers an active **`MIT`** Rust agent workspace (`248` stars, `12` issues, `v5.3.1`, pushed `2026-12-26`) combining `crates/`, `webui/`, `gates/`, `evals/`, `.mcp.json.example`, and 15 `android-*` dirs.

### 2. How Sharbh Outperforms or Uses It

* **Zero toolchain bloat:** Replaces AtomCode's 15 bundled `android-*` dirs and `vendor/` weight with clean Cargo dependencies and optional `srx-sandbox` interop (`ADR-0008`).
* **Auditable release discipline:** Uses strict SSH-signed SemVer tags (`VERSION`) instead of mixed timestamp release tags.
* **First-party verification core:** Supersedes repo-local `gates/`/`evals/` with unified `srx-verify`, `srx-policy`, and `srx-vault` guarantees under **`Apache-2.0`**.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Bundling 15 binary/native Android toolchain directories inside the primary agent repository.
* Mixing non-ASCII timestamp tags with SemVer release numbers.
* Relying on root `scripts/` and `vendor/` trees rather than pure-Rust `srx-xtask` automation.

---

## Primary Sources

* [atomgit-atomcode/atomcode Repository (MIT)](https://github.com/atomgit-atomcode/atomcode)
* [AtomCode Official Site](https://atomcode.atomgit.com/)
* [AtomCode `LICENSE` (MIT)](https://github.com/atomgit-atomcode/atomcode/blob/main/LICENSE)
* [AtomCode `v5.3.1` Tag](https://github.com/atomgit-atomcode/atomcode/releases/tag/v5.3.1)

---

## Cross-References

* [Qoder Dossier](../qoder/README.md)
* [CodeBuddy Dossier](../codebuddy/README.md)
* [JoyCode Dossier](../joycode/README.md)
* [ECC Dossier](../ecc/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
