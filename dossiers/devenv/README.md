# devenv

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [cachix/devenv](https://github.com/cachix/devenv) *(`devenv.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Rust** developer environment orchestrator (`devenv/`, `devenv-core/`, `devenv-tui/`, `devenv-tasks/`, `devenv-processes/`, `devenv-shell/`, `devenv-proxy/`, `devenv-reload/`, `devenv-eval-cache/`, `devenv-cache-core/`, `devenv-nix-backend/`, `devenv-event-sources/`, `devenv-activity/`, `devenv-mailbox/`, `devenv-run-tests/`, `nix-conf-parser/`, `tokio-shutdown/`, `xtask/`, `containers/`, `templates/`, `docs/`, `examples/`, `tests/`, `devenv.nix`, `devenv.yaml`, `devenv.lock`, `Cargo.toml`, `Cargo.lock`, `AGENTS.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **devenv** (`cachix/devenv`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cachix/devenv` | SPDX `Apache-2.0` | release `v2.4.0` | stars `7,912` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust `devenv` CLI built from `devenv/` and `Cargo.toml` managing shells, tasks, processes, and containers. |
| **TUI** | Full | Dedicated `devenv-tui/` Rust crate providing interactive task/process activity rendering. |
| **Desktop GUI** | None | CLI/TUI developer environment orchestrator. |
| **IDE** | Partial | Ships `.devcontainer/`, `.gitpod.yml`, `.envrc`, `templates/`, and `AGENTS.md`. |
| **Web** | None | No bundled web console inside the repo (`build_cloudflare.sh` serves static docs). |
| **Mobile** | None | Developer workstation tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,912` stars, `611` forks, and `344` open issues on `cachix/devenv` (`main` branch).
* **Modular pure-Rust workspace:** Decomposes into 15+ focused crates (`devenv-core/`, `devenv-tui/`, `devenv-tasks/`, `devenv-processes/`, `devenv-eval-cache/`, `devenv-nix-backend/`, `nix-conf-parser/`, `tokio-shutdown/`, `xtask/`).
* **External Nix backend:** Delegates package evaluation externally via `devenv-nix-backend/` and `nix/` (`flake-module.nix`).
* **Release cadence:** Latest `v2.4.0` (`2026-09-24`), preceded by `v2.3.1` (`2026-09-11`) and `v2.3` (`2026-09-07`), with active `main` commits pushed `2026-12-25`.

---

## Core Concepts and Technical Mechanisms

* **Core Rust orchestrator (`devenv/`, `devenv-core/`, `Cargo.toml`, `Cargo.lock`):** Coordinates declarative environment activation, caching, and CLI subcommands.
* **Interactive TUI crate (`devenv-tui/`, `devenv-activity/`, `devenv-mailbox/`):** Streams live evaluation, task, and process progress into a terminal interface.
* **Task and process runners (`devenv-tasks/`, `devenv-processes/`, `tokio-shutdown/`):** Orchestrates DAG tasks, background services, and graceful shutdown signals.
* **Shell and reload loop (`devenv-shell/`, `devenv-reload/`, `devenv-event-sources/`):** Manages isolated shells and file-triggered environment reloads.
* **Evaluation cache (`devenv-eval-cache/`, `devenv-cache-core/`):** Persists cached evaluation outputs to cut repeated shell startup latency.
* **Nix backend adapter (`devenv-nix-backend/`, `nix-conf-parser/`, `nix/`, `flake-module.nix`):** Parses Nix configs and shells out cleanly to external Nix evaluators.
* **Proxy and container builders (`devenv-proxy/`, `containers/`):** Exposes local proxy helpers and declarative container packaging paths.
* **Verification crate (`devenv-run-tests/`, `tests/`):** Executes automated integration and environment test suites.
* **Pure-Rust automation (`xtask/`):** Mirrors Sharbh's own `cargo xtask` automation pattern inside a Rust workspace.
* **Declarative config files (`devenv.nix`, `devenv.yaml`, `devenv.lock`, `templates/`, `examples/`):** Defines pinned inputs, services, and reusable project starters.
* **Why Sharbh uses it as Interop:** Sharbh owns native ADE shells, TUI, task DAGs, and sandboxing inside `srx` (`srx-sandbox`, `srx-xtask`). It interops optionally with **`Apache-2.0`** `devenv` for user repos using `devenv.yaml`/`devenv.nix` (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> Repo["User Repo (devenv.yaml + devenv.nix)"]
    Repo --> CLI["devenv/ + devenv-core/ (Rust)"]
    CLI --> Cache["devenv-eval-cache/ + devenv-cache-core/"]
    CLI --> Run["devenv-tasks/ + devenv-processes/"]
    CLI --> TUI["devenv-tui/ + devenv-activity/"]
    CLI --> Backend["devenv-nix-backend/ (External Nix)"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.0` (`2026-09-24`, pushed `2026-12-25`, `7,912` stars, `Apache-2.0`):** Latest minor release of the Rust developer environment orchestrator.
* **`v2.3.1` (`2026-09-11`) and `v2.3` (`2026-09-07`):** Rapid minor and patch evolution ahead of `v2.4.0`.
* **Active `main` branch:** Commits pushed `2026-12-25` keep crates, `devenv-tui/`, and caching modules advancing actively.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `devenv.nix`, `devenv.yaml`, `devenv.lock`, `.envrc`, `Cargo.toml`, `flake.nix`, and `flake-module.nix`.
* **Security controls:** Treat untrusted `devenv.nix` expressions and task scripts as arbitrary execution inside `srx-sandbox`, verify `devenv.lock` pins, and keep secrets inside `srx-vault`.
* **Keybindings:** Interactive controls live inside `devenv-tui/`; exact bindings are `Undisclosed` without inspecting the pinned binary/docs.

---

## Developer Workflow Analysis

1. **Keep Sharbh native:** Run Sharbh builds, tasks, and sandboxes natively in pure Rust (`srx-xtask`, `srx-sandbox`, `ADR-0008`).
2. **Detect `devenv.yaml` repos:** Run external `devenv` inside `srx-sandbox` only when user repositories opt in to `devenv`.
3. **Quarantine untrusted hooks:** Gate `.envrc`, `devenv-tasks/`, and `devenv-processes/` behind explicit trust checks.
4. **Keep secrets vaulted:** Store service and Cachix credentials strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,912` stars, `611` forks, and `344` open issues on `cachix/devenv` (`Apache-2.0`).
* **Evaluation cache speedup and TUI RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Container output size (`containers/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Untrusted `devenv.nix` / tasks:** Entering an untrusted repo via `.envrc` runs arbitrary tasks and process hooks unless sandboxed.
* **External Nix requirement:** Still depends on external Nix (`LGPL-2.1`) via `devenv-nix-backend/` for package evaluation.
* **User pain points:** Requires learning Nix syntax for custom `devenv.nix` rules (unlike `Devbox` JSON), plus `344` open issues across 15+ crates.

---

## Architectural Trade-offs and Limitations

* **Expressive Rust + Nix power vs. dual learning curve:** `devenv-tui/`, `devenv-tasks/`, and `devenv-eval-cache/` deliver great ergonomics, yet users still maintain Nix expressions and external Nix installs.
* **External orchestrator vs. native Sharbh ADE:** Sharbh owns its own TUI, tasks, and sandboxes natively in `srx` and interops cleanly with **`Apache-2.0`** `devenv`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean modular pure-Rust workspace (`7,912` stars, `xtask/`, `Apache-2.0`). | Still requires external Nix installation and `/nix/store` disk usage. |
| Built-in `devenv-tui/`, `devenv-tasks/`, `devenv-processes/`, and `devenv-eval-cache/`. | Nix syntax in `devenv.nix` raises onboarding bar vs. `Devbox` JSON. |

| Opportunities | Threats |
| :--- | :--- |
| Strong **`Apache-2.0`** Rust peer architecture validating `xtask/` + TUI tasks. | `Devbox` competes on simpler JSON UX; `pixi` avoids Nix entirely. |
| Clean crate modularity (`nix-conf-parser/`, `tokio-shutdown/`). | Untrusted `.envrc` / task scripts risk execution escapes if ungated. |

* **Strategic takeaway:** Keep Sharbh native in pure Rust (`srx-sandbox`, `srx-xtask`), and interop smoothly with **`Apache-2.0`** `devenv` repositories when users already maintain `devenv.yaml`/`devenv.nix`.

---

## Competitive Positioning and TCO

| Dimension | devenv (`v2.4.0`) | Devbox (`0.23.2`) | Nix (`2.36.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`LGPL-2.1`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Config format | `devenv.yaml` + `.nix` | `devbox.json` + `.lock` | `flake.nix` / `.nix` | Pure-Rust `.srx/` |
| Implementation lang | Rust (+ external Nix) | Go (+ external Nix) | C++ (Meson) | Pure Rust (`srx-sandbox`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund `/nix/store` disk usage and optional Cachix binary-cache subscriptions (`Undisclosed` in repo).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust/systems developer:** Wants fast, declarative dev shells with integrated tasks, background processes, and live TUI feedback (`devenv-tui/`).
* **Platform engineer:** Wants cached evaluations (`devenv-eval-cache/`), reproducible lockfiles (`devenv.lock`), and container outputs (`containers/`).
* **Security operator:** Wants explicit trust gating around `.envrc`, `devenv-tasks/`, and `devenv-processes/`.
* **Switching costs and lock-in:** Moderate for custom `devenv.nix` modules and task graphs; `Apache-2.0` keeps exit unrestricted.

---

## STRIDE Threat Model

| Category | Risk in devenv (`v2.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Untrusted binary cache serves altered packages | Verify cache signatures and `devenv.lock` |
| **Tampering** | Untrusted `devenv.nix` or tasks run malicious code | Gate hooks behind trust and `srx-sandbox` |
| **Repudiation** | Unaudited `devenv.lock` updates | Require SSH-signed Git commits |
| **Information Disclosure** | Secrets inside `devenv.nix` or process env | Store secrets strictly inside `srx-vault` |
| **Denial of Service** | Heavy Nix evals or runaway processes | Enforce limits in `srx-sandbox` + `tokio-shutdown/` |
| **Elevation of Privilege** | Repo `.envrc` alters host shell or policy | Never let untrusted configs weaken `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted task/hook runs | Critical | Medium | Workspace/host compromise | `srx-sandbox` trust gate | Quarantine repo and audit `devenv.nix` |
| External Nix missing/broken | Medium | High | Shell fails to enter | Pre-flight check | Fall back to native toolchain cleanly |
| Stale `devenv-eval-cache/` | Low | Medium | Outdated env variables | Cache invalidation check | Rebuild eval cache cleanly |
| Runaway local service process | Medium | Low | Port/CPU exhaustion | `devenv-processes/` health | Trigger graceful `tokio-shutdown/` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering teams and Rust/Nix adopters wanting fast declarative dev environments with built-in tasks and services. |
| **Positioning & Messaging** | Markets "Fast, Declarative, Reproducible, and Composable Developer Environments using Nix." |
| **Distribution & Acquisition Channels** | Distributed via `cachix/devenv` (`7,912` stars), `devenv.sh`, Cargo, and Nix packages. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); optional Cachix cloud caching prices separately (`Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | Developer-friendly Rust CLI/TUI UX funnels teams toward hosted Cachix binary caches. |
| **Ecosystem, Partnerships & Moats** | Clean modular Rust crates, `devenv-eval-cache/`, `devenv-tui/`, and strong Cachix backing. |
| **Retention, Expansion & Risks** | Task/service modules retain teams; `Devbox` JSON simplicity and Nix-free tools compete. |

### Sharbh Counter-GTM Playbook

* **Zero-Nix pure-Rust ADE:** Ship native shells, tasks, TUI, and sandboxing directly inside `srx` (`srx-sandbox`, `srx-xtask`, `ADR-0008`).
* **Clean `Apache-2.0` interop:** Pair smoothly with `devenv.yaml`/`devenv.nix` user repos without duplicating Nix internals.
* **Vaulted cache & env creds:** Store binary-cache and service tokens strictly inside `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes devenv Effective Today

* Combines a modular pure-Rust workspace (`7,912` stars, `v2.4.0`, `xtask/`) with `devenv-tui/`, `devenv-tasks/`, `devenv-processes/`, and `devenv-eval-cache/` under **`Apache-2.0`**.

### 2. How Sharbh Outperforms or Uses It

* **Optional dev-shell interop:** Runs external `devenv` safely inside `srx-sandbox` when user repositories configure `devenv.yaml`/`devenv.nix` (`ADR-0008`).
* **No external Nix required:** Keeps Sharbh's own ADE runtime, TUI, and task orchestration zero-Nix and pure Rust.
* **Fail-closed trust gating:** Quarantines untrusted `.envrc` and task scripts and stores secrets in `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Depending on an external `LGPL-2.1` Nix installation and `/nix/store` disk footprint.
* Requiring Nix expression literacy for basic developer environment setup.
* Auto-executing untrusted repository task hooks on shell entry.

---

## Primary Sources

* [cachix/devenv Repository (Apache-2.0)](https://github.com/cachix/devenv)
* [devenv Official Site](https://devenv.sh)
* [devenv `v2.4.0` Release Notes](https://github.com/cachix/devenv/releases/tag/v2.4.0)
* [devenv `SECURITY.md`](https://github.com/cachix/devenv/blob/main/SECURITY.md)

---

## Cross-References

* [Devbox Dossier](../devbox/README.md)
* [Nix Dossier](../nix/README.md)
* [Pants Build System Dossier](../pants/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
