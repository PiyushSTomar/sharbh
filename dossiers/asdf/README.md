# asdf

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [asdf-vm/asdf](https://github.com/asdf-vm/asdf) *(`asdf-vm.com`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **Go** extendable runtime version manager (`cmd/`, `internal/`, `defaults/`, `docs/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `tools.go`, `.tool-versions`, `Makefile`, `staticcheck.conf`, `.release-please-manifest.json`, `release-please-config.json`, `ballad-of-asdf.md`, `SECURITY.md`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **asdf** (`asdf-vm/asdf`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `asdf-vm/asdf` | SPDX `MIT` | release `v0.20.3` | stars `25,717` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go `asdf` CLI built from `cmd/` and `internal/` managing runtime versions via `.tool-versions` and plugins. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless CLI version manager. |
| **IDE** | Partial | `.tool-versions` format widely recognized across editors and `mise`. |
| **Web** | None | No bundled web console inside `asdf-vm/asdf`. |
| **Mobile** | None | Workstation/CI CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `25,717` stars, `985` forks, and `129` open issues on `asdf-vm/asdf` (`master` branch).
* **Go rewrite architecture:** Core CLI now ships as a Go module (`cmd/`, `internal/`, `go.mod`, `go.sum`, `tools.go`) rather than legacy Bash scripts only.
* **Release cadence:** Latest `v0.20.3` (`2026-12-24`), preceded by `v0.20.2` (`2026-09-22`) and `v0.20.0` (`2026-07-07`), with pushes on `2026-12-26`.
* **Cross-tool standard:** `.tool-versions` is read natively by peer tools including `jdx/mise`.

---

## Core Concepts and Technical Mechanisms

* **Go CLI entrypoint (`cmd/`, `internal/`):** Implements plugin install, version resolution, shim generation, and exec routing cleanly in Go.
* **Standardized `.tool-versions` contract (`.tool-versions`):** Declares pinned language/runtime versions per directory cleanly in plain text.
* **Default configuration layer (`defaults/`):** Supplies baseline runtime and shim resolution settings.
* **Test and verification suite (`test/`):** Validates CLI subcommands, plugin handling, and `.tool-versions` parsing.
* **Static analysis (`staticcheck.conf`):** Checks Go source code for correctness and maintainability bugs.
* **Release automation (`.release-please-manifest.json`, `release-please-config.json`, `CHANGELOG.md`):** Tracks version bumps and release notes consistently.
* **Build and helper tooling (`Makefile`, `scripts/`, `tools.go`):** Manages local builds, code generation, and CI tasks.
* **Documentation and heritage (`docs/`, `ballad-of-asdf.md`, `CONTRIBUTING.md`):** Publishes user guides and plugin authoring references.
* **Security policy (`SECURITY.md`):** Provides vulnerability reporting procedures for the core Go CLI.
* **Plugin execution model:** Delegates language-specific downloads to third-party community plugin repositories.
* **Why Sharbh uses it as Interop:** Sharbh keeps core builds independent and pure Rust (`srx-xtask`, `srx-sandbox`). It parses `.tool-versions` metadata read-only and invokes external **`MIT`** `asdf` only inside `srx-sandbox` when user repos rely on it (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> TV["User Repo (.tool-versions)"]
    TV --> CLI["asdf cmd/ (Go, MIT)"]
    CLI --> Int["internal/ Version Resolver + Shims"]
    Int --> Def["defaults/ Config"]
    CLI --> Plug["External Community Plugins (Untrusted Gate)"]
    Peer["mise (Compatible .tool-versions)"] --> TV
```

---

## Release Notes and Feature Evolution

* **`v0.20.3` (`2026-12-24`, pushed `2026-12-26`, `25,717` stars, `MIT`):** Latest patch release on the Go-based `v0.20.x` line (`asdf-vm/asdf`).
* **`v0.20.2` (`2026-09-22`) and `v0.20.0` (`2026-07-07`):** Steady maintenance cadence following the Go rewrite.
* **Low open-issue backlog:** Only `129` open issues across `25,717` stars reflects mature scope.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.tool-versions`, `defaults/`, `Makefile`, `staticcheck.conf`, `go.mod`, and `SECURITY.md`.
* **Security controls:** Treat external community `asdf` plugins as untrusted arbitrary code inside `srx-sandbox`, pin exact plugin revisions, and keep private download tokens inside `srx-vault`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Read `.tool-versions` safely:** Detect user runtime versions read-only without auto-installing plugins.
2. **Quarantine plugin execution:** Run third-party `asdf` plugin installs strictly inside `srx-sandbox` with user approval.
3. **Prefer WASM/native alternatives when possible:** Consider pure-Rust **`MIT`** `proto` or `mise` for faster shim-free workflows.
4. **Keep Sharbh self-contained:** Run Sharbh builds solely with `cargo xtask` (`srx-xtask`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `25,717` stars, `985` forks, and `129` open issues on `asdf-vm/asdf` (`MIT`).
* **Shim dispatch latency and install speed:** `Unmeasured` inside the Sharbh benchmark harness.
* **Plugin install footprint:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Untrusted plugin supply chain:** Third-party plugins run arbitrary shell scripts during tool install and version lookup without OS-level sandboxing.
* **Shim overhead:** Historically shell-shim routing adds indirection compared to direct `PATH` activation or compiled Rust managers.
* **User pain points:** Plugin fragmentation, manual Git-URL plugin vetting, and migration friction to newer Rust managers (`mise`, `proto`).

---

## Architectural Trade-offs and Limitations

* **Universal `.tool-versions` standard vs. unsandboxed plugin model:** Simple plugin extensibility drove massive `25,717`-star adoption, yet trusts arbitrary external shell plugins.
* **External Go CLI vs. pure-Rust ADE:** Sharbh reads `.tool-versions` safely and isolates any external `asdf` invocation inside `srx-sandbox`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive **`MIT`** adoption (`25,717` stars, `129` issues, Go rewrite `v0.20.3`). | Community plugins execute unsandboxed arbitrary shell scripts. |
| Industry-standard `.tool-versions` file shared with `mise`. | External plugin sprawl requires manual vetting and pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Read-only `.tool-versions` detection improves user-repo DX instantly. | Rust rivals (`mise`, `proto`, `pixi`) win on speed and built-in plugins. |
| Go rewrite eliminates legacy pure-Bash runtime fragility. | Supply-chain attacks targeting popular third-party plugins. |

* **Strategic takeaway:** Respect `.tool-versions` across user repos, quarantine third-party `asdf` plugins inside `srx-sandbox`, and keep Sharbh pure Rust (`srx-xtask`).

---

## Competitive Positioning and TCO

| Dimension | asdf (`v0.20.3`) | moonrepo proto (`v0.65.2`) | Pixi (`v0.87.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`BSD-3-Clause`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + shell plugins | Pure Rust (WASM plugins) | Pure Rust | Pure Rust (`srx-sandbox`) |
| Plugin isolation | Unsandboxed shell | WASM PDK (`warpgate`) | Built-in backends | Fail-closed `srx-sandbox` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams absorb only plugin vetting and local disk caches for installed runtimes.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Polyglot developer:** Wants one `.tool-versions` file pinning Ruby, Node.js, Elixir, Erlang, and Go versions per repo.
* **Platform engineer:** Wants consistent runtime versions across workstations and CI pipelines.
* **Security operator:** Wants strict isolation and review around external community plugin scripts.
* **Switching costs and lock-in:** Very low — `.tool-versions` transfers directly into `mise` or other managers without rewriting repos.

---

## STRIDE Threat Model

| Category | Risk in asdf (`v0.20.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Lookalike third-party plugin repo URL | Pin verified plugin origins in `srx-verify` |
| **Tampering** | Malicious plugin modifies downloaded binaries | Run plugin installs strictly inside `srx-sandbox` |
| **Repudiation** | Unpinned plugin branch changes silently | Pin plugin commit/tag revisions explicitly |
| **Information Disclosure** | Tokens passed in plugin env vars | Store download tokens strictly inside `srx-vault` |
| **Denial of Service** | Slow runtime downloads stall setup | Enforce timeouts inside `srx-sandbox` |
| **Elevation of Privilege** | Plugin shell script runs with full user rights | Require explicit trust and `srx-policy` gating |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised community plugin | Critical | Medium | Full workstation compromise | `srx-sandbox` / trust gate | Remove plugin and rotate secrets in `srx-vault` |
| Missing runtime version on host | Low | High | Command fails to start | `.tool-versions` pre-flight | Prompt user to install pinned runtime |
| Broken plugin after upstream release | Medium | Medium | CI/local install failure | `test/` / CI check | Pin last working plugin commit |
| Shim shadowing unexpected binary | Medium | Medium | Wrong tool version executed | `PATH` diagnostic check | Verify active shim resolution cleanly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot developer teams managing multiple language runtimes across projects. |
| **Positioning & Messaging** | Markets "Extendable version manager with support for Ruby, Node.js, Elixir, Erlang & more." |
| **Distribution & Acquisition Channels** | Distributed via `asdf-vm/asdf` (`25,717` stars), `asdf-vm.com`, Homebrew, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Simple `.tool-versions` format and wide plugin catalog drove years of grassroots adoption. |
| **Ecosystem, Partnerships & Moats** | Ubiquitous `.tool-versions` convention, `25,717` stars, and clean **`MIT`** governance. |
| **Retention, Expansion & Risks** | Low lock-in helps users adopt `mise` or `proto` smoothly while keeping `.tool-versions`. |

### Sharbh Counter-GTM Playbook

* **Read-only detection first:** Parse `.tool-versions` cleanly without silently installing untrusted shell plugins.
* **Sandboxed execution:** Isolate any external `asdf` plugin install inside `srx-sandbox` (`ADR-0008`).
* **Modern Rust parity:** Support WASM-isolated **`MIT`** `proto` and `mise` seamlessly alongside `asdf`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes asdf Effective Today

* Established the ubiquitous `.tool-versions` convention (`25,717` stars, `v0.20.3`, `129` issues) and modernized its core CLI in Go under **`MIT`**.

### 2. How Sharbh Outperforms or Uses It

* **Optional `.tool-versions` interop:** Detects user runtime declarations safely and isolates external `asdf` calls inside `srx-sandbox` (`ADR-0008`).
* **Pure-Rust self-hosting:** Keeps Sharbh's own automation zero-Go via `srx-xtask`.
* **Vaulted & trust-gated plugins:** Refuses silent untrusted plugin execution and keeps download tokens inside `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Unsandboxed third-party shell plugins with full user host privileges.
* Silent plugin auto-execution triggered purely by opening a cloned repository.
* Fragmented plugin trust without cryptographic provenance checks.

---

## Primary Sources

* [asdf-vm/asdf Repository (MIT)](https://github.com/asdf-vm/asdf)
* [asdf Official Site](https://asdf-vm.com/)
* [asdf `v0.20.3` Release Notes](https://github.com/asdf-vm/asdf/releases/tag/v0.20.3)
* [asdf `SECURITY.md`](https://github.com/asdf-vm/asdf/blob/master/SECURITY.md)

---

## Cross-References

* [moonrepo proto Dossier](../proto/README.md)
* [Pixi Dossier](../pixi/README.md)
* [mise Dossier](../mise/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
