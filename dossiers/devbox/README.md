# Devbox

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [jetify-com/devbox](https://github.com/jetify-com/devbox) *(`jetify.com/devbox`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** portable isolated dev-shell orchestrator (`cmd/`, `pkg/`, `internal/`, `nix/`, `plugins/`, `specs/`, `examples/`, `testscripts/`, `vscode-extension/`, `assets/`, `scripts/`, `devbox.go`, `devbox.json`, `devbox.lock`, `devbox.md`, `NUSHELL.md`, `SEARCH_API.md`, `.schema/`, `flake.nix`, `flake.lock`, `.agents/`, `.claude/`, `.goreleaser.yaml`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Devbox** (`jetify-com/devbox`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jetify-com/devbox` | SPDX `Apache-2.0` | release `0.23.2` | stars `12,547` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `devbox` Go CLI built from `cmd/` and `devbox.go` managing isolated project shells and scripts. |
| **TUI** | None | No built-in full-screen terminal UI (shell integration includes `NUSHELL.md` and `.envrc`). |
| **Desktop GUI** | None | CLI-first dev-shell orchestrator. |
| **IDE** | Partial | Ships `vscode-extension/`, `.schema/`, `.agents/`, `.claude/`, and `.greptile/`. |
| **Web** | None | No bundled web console inside the repo (`SEARCH_API.md` documents remote search). |
| **Mobile** | None | Developer workstation CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `jetpack-io/devbox` redirects on GitHub to `jetify-com/devbox`.
* **Verified repository scale:** `12,547` stars, `384` forks, and `419` open issues on `jetify-com/devbox` (`main` branch).
* **External Nix runtime:** Root ships `nix/`, `flake.nix`, and `flake.lock`; delegates actual package materialization externally to Nix without linking `LGPL-2.1` C++ libraries into Go.
* **Release cadence:** Latest `0.23.2` (`2026-12-22`), preceded by `0.23.1` (`2026-12-15`) and `0.23.0` (`2026-11-23`).

---

## Core Concepts and Technical Mechanisms

* **Declarative dev-shell manifest (`devbox.json`, `devbox.lock`, `.schema/`):** Pins packages, scripts, and init hooks reproducibly per repository with schema validation.
* **Go CLI and library (`devbox.go`, `cmd/`, `pkg/`, `internal/`):** Orchestrates shell entry, script execution, lockfile updates, and service management.
* **External Nix bridge (`nix/`, `flake.nix`, `flake.lock`):** Translates JSON manifests into Nix evaluations externally without embedding Nix C++ libraries.
* **Plugin catalog (`plugins/`):** Supplies curated setup recipes for databases, runtimes, and language toolchains.
* **VS Code integration (`vscode-extension/`):** Syncs isolated Devbox environments directly into editor terminals and tasks.
* **Nushell & direnv support (`NUSHELL.md`, `.envrc`):** Extends shell activation beyond POSIX/Bash/Zsh cleanly.
* **Package search API docs (`SEARCH_API.md`):** Documents external package-version search integration.
* **Specs and examples (`specs/`, `examples/`, `devbox.md`):** Captures design specs and working starter projects.
* **Testscript suite (`testscripts/`):** Validates CLI shell workflows and lockfile determinism end to end.
* **Agent config metadata (`.agents/`, `.claude/`, `.greptile/`, `.goreleaser.yaml`, `typos.toml`):** Supports multi-OS release packaging and AI contributor guidance.
* **Why Sharbh uses it as Interop:** Sharbh isolates agent and workspace execution natively in pure Rust (`srx-sandbox`). It interops optionally with **`Apache-2.0`** `Devbox` when user repositories ship `devbox.json` + `devbox.lock` (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> Manifest["User Repo (devbox.json + devbox.lock)"]
    Manifest --> CLI["devbox cmd/ (Go, Apache-2.0)"]
    CLI --> Plugins["plugins/ + .schema/"]
    CLI --> Bridge["nix/ External Bridge"]
    Bridge --> Nix["External Nix CLI (Optional User Install)"]
    IDE["vscode-extension/ / .envrc"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`0.23.2` (`2026-12-22`, pushed `2026-12-24`, `12,547` stars, `Apache-2.0`):** Latest patch release on the `0.23.x` line (`jetify-com/devbox`).
* **`0.23.1` (`2026-12-15`) and `0.23.0` (`2026-11-23`):** Steady monthly feature and weekly patch cadence.
* **Legacy repo alias:** Historical `jetpack-io/devbox` URLs redirect on GitHub to `jetify-com/devbox`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `devbox.json`, `devbox.lock`, `.schema/`, `.envrc`, `plugins/`, `flake.nix`, and `SEARCH_API.md`.
* **Security controls:** Validate `devbox.json` against `.schema/`, treat `init_hook` scripts inside untrusted repos as arbitrary code inside `srx-sandbox`, and keep secrets inside `srx-vault`.
* **Keybindings:** None in Sharbh; CLI and optional `vscode-extension/` drive interactions.

---

## Developer Workflow Analysis

1. **Keep Sharbh sandboxes native:** Isolate agent commands with pure-Rust `srx-sandbox` (`ADR-0008`).
2. **Detect `devbox.json` repos:** Validate manifests against `.schema/` and run `devbox` only when users opt in.
3. **Quarantine `init_hook` scripts:** Never auto-execute untrusted repository `devbox.json` shell hooks outside `srx-sandbox`.
4. **Keep secrets vaulted:** Inject API tokens via `srx-vault`, never inside `devbox.json` env blocks.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,547` stars, `384` forks, and `419` open issues on `jetify-com/devbox` (`Apache-2.0`).
* **Shell cold-start latency and disk footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Search API round-trip latency (`SEARCH_API.md`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Untrusted `init_hook` execution:** Auto-entering a cloned repo via `.envrc` or `devbox` executes arbitrary shell hooks unless gated by user trust and `srx-sandbox`.
* **External Nix dependency:** Underlying package installation relies on external Nix (`LGPL-2.1`), inheriting `/nix/store` disk usage and multi-user daemon nuances.
* **User pain points:** External `SEARCH_API.md` network lookups during version resolution, `419` open issues, and slower shell entry on cold caches.

---

## Architectural Trade-offs and Limitations

* **Approachable JSON UX over Nix vs. external Nix runtime:** Hiding Nix syntax behind `devbox.json` improves onboarding drastically, yet still requires Nix installed externally on disk.
* **External Go CLI vs. pure-Rust ADE sandboxes:** Sharbh keeps workspace isolation zero-Nix and pure Rust (`srx-sandbox`), invoking `Devbox` strictly as an **`Interop`** target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular **`Apache-2.0`** UX wrapper (`12,547` stars, `0.23.2`). | Still requires external Nix installation and `/nix/store` disk space. |
| Clean `devbox.json`, `devbox.lock`, `.schema/`, `plugins/`, and `vscode-extension/`. | `init_hook` scripts run arbitrary shell code if untrusted. |

| Opportunities | Threats |
| :--- | :--- |
| High adoption inside developer repos makes `Interop` support valuable. | Pure-Rust `devenv` and `pixi` compete strongly on speed and UX. |
| `.schema/` validation pairs well with automated `srx-verify` checks. | Remote search API dependency can surprise air-gapped teams. |

* **Strategic takeaway:** Keep Sharbh sandboxes native in pure Rust (`srx-sandbox`), and interop cleanly with **`Apache-2.0`** `Devbox` for user repos carrying `devbox.json`.

---

## Competitive Positioning and TCO

| Dimension | Devbox (`0.23.2`) | devenv (`v2.4.0`) | Nix (`2.36.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`LGPL-2.1`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Config format | `devbox.json` + `.lock` | `devenv.yaml` + `.nix` | `flake.nix` / `.nix` | Pure-Rust `.srx/` |
| Implementation lang | Go (+ external Nix) | Rust (+ external Nix) | C++ (Meson) | Pure Rust (`srx-sandbox`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams absorb local `/nix/store` disk usage and optional cloud caching services.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Application developer:** Wants instant per-repo toolchains declared in JSON without learning Nix expression syntax.
* **Platform engineer:** Wants lockfile-pinned dev shells (`devbox.lock`) shared identically across macOS, Linux, and CI.
* **Security operator:** Wants `.schema/` validation and strict gating around untrusted `init_hook` and `.envrc` execution.
* **Switching costs and lock-in:** Low — `devbox.json` maps cleanly to standard package versions, `devenv`, or container images.

---

## STRIDE Threat Model

| Category | Risk in Devbox (`0.23.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stale `jetpack-io/devbox` redirect confusion | Normalize alias to `jetify-com/devbox` in `sources.md` |
| **Tampering** | Untrusted `init_hook` executes malicious shell code | Gate hooks behind explicit trust and `srx-sandbox` |
| **Repudiation** | Unpinned `devbox.json` mutates without lock diff | Require `devbox.lock` committed and signed |
| **Information Disclosure** | Secrets placed inside `devbox.json` env vars | Store secrets strictly inside `srx-vault` |
| **Denial of Service** | Cold `/nix/store` downloads exhaust disk | Bound cache budgets cleanly in `srx-sandbox` |
| **Elevation of Privilege** | Untrusted repo `.envrc` weakens host shell | Never let untrusted configs weaken `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Malicious `init_hook` runs | Critical | Medium | Workspace/host shell compromise | `srx-sandbox` trust gate | Block execution and inspect `devbox.json` |
| External Nix missing on host | Medium | High | Dev shell fails to launch | Pre-flight check | Fall back to native toolchain or prompt user |
| `SEARCH_API.md` offline error | Low | Medium | Package lookup fails air-gapped | Network timeout | Rely strictly on pinned `devbox.lock` |
| Legacy `jetpack-io/devbox` URL | Low | Low | Outdated docs/links | Alias map in `sources.md` | Update to `jetify-com/devbox` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot developer teams wanting Nix-level reproducibility with JSON-level simplicity. |
| **Positioning & Messaging** | Markets "Instant, easy, and predictable development environments." |
| **Distribution & Acquisition Channels** | Distributed via `jetify-com/devbox` (`12,547` stars), `jetify.com/devbox/`, install scripts, and VS Code extension. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); optional Jetify Cloud pricing is `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Zero-Nix-syntax developer UX drives fast bottom-up adoption into CI and team templates. |
| **Ecosystem, Partnerships & Moats** | Clean `devbox.json` UX, `12,547` stars, `plugins/`, and `vscode-extension/`. |
| **Retention, Expansion & Risks** | Lockfiles retain teams; `devenv` (`Rust`), `pixi`, and container dev-containers compete closely. |

### Sharbh Counter-GTM Playbook

* **Zero-Nix native sandboxes:** Deliver reproducible workspace isolation natively inside pure-Rust `srx-sandbox` (`ADR-0008`).
* **Clean `devbox.json` interop:** Support existing user Devbox projects safely with gated `init_hook` execution.
* **Vaulted secrets:** Keep API keys and tokens strictly in `srx-vault`, never inside `devbox.json`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Devbox Effective Today

* Makes reproducible dev shells accessible (`12,547` stars, `0.23.2`) through `devbox.json`, `devbox.lock`, `.schema/`, `plugins/`, and `vscode-extension/` under **`Apache-2.0`**.

### 2. How Sharbh Outperforms or Uses It

* **Optional dev-shell interop:** Launches external `devbox` safely inside `srx-sandbox` for user repos containing `devbox.json` (`ADR-0008`).
* **No external Nix required:** Keeps Sharbh's own development and agent sandboxes pure Rust (`srx-sandbox`, `srx-xtask`).
* **Fail-closed hook gating:** Quarantines untrusted `init_hook`/`.envrc` execution and stores secrets in `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Auto-executing untrusted `init_hook` scripts on directory entry.
* Depending on an external `LGPL-2.1` package daemon and `/nix/store` disk footprint.
* Relying on remote search APIs for offline/air-gapped developer setups.

---

## Primary Sources

* [jetify-com/devbox Repository (Apache-2.0)](https://github.com/jetify-com/devbox)
* [Devbox Official Site](https://www.jetify.com/devbox/)
* [Devbox `0.23.2` Release Notes](https://github.com/jetify-com/devbox/releases/tag/0.23.2)
* [Devbox `SEARCH_API.md`](https://github.com/jetify-com/devbox/blob/main/SEARCH_API.md)

---

## Cross-References

* [devenv Dossier](../devenv/README.md)
* [Nix Dossier](../nix/README.md)
* [Pants Build System Dossier](../pants/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
