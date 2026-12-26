# Pixi

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [prefix-dev/pixi](https://github.com/prefix-dev/pixi) *(`pixi.sh`)*
* **Access & License:** Open-source permissive, **`BSD-3-Clause`** (`LICENSE`, prefix.dev GmbH)
* **Language / Stack:** **Rust** cross-platform Conda/PyPI package manager (`crates/`, `pixi-build-backends/`, `schema/`, `trampoline/`, `install/`, `docs/`, `examples/`, `tests/`, `scripts/`, `patches/`, `Cargo.toml`, `Cargo.lock`, `pixi.toml`, `pixi.lock`, `pyproject.toml`, `deny.toml`, `clippy.toml`, `cliff.toml`, `lefthook.yaml`, `CITATION.cff`, `AGENTS.md`, `RELEASE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Pixi** (`prefix-dev/pixi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prefix-dev/pixi` | SPDX `BSD-3-Clause` | release `v0.87.0` | stars `8,091` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Pure-Rust `pixi` CLI built from `crates/` and `Cargo.toml` managing Linux, macOS, and Windows environments. |
| **TUI** | Partial | Interactive progress bars and task output rendered in terminals. |
| **Desktop GUI** | None | CLI-first package and environment manager. |
| **IDE** | Partial | Ships JSON `schema/`, `AGENTS.md`, `examples/`, and `CITATION.cff`. |
| **Web** | None | No bundled web console inside the repo (`zensical.toml` builds static docs). |
| **Mobile** | None | Desktop/server package manager only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,091` stars, `617` forks, and `569` open issues on `prefix-dev/pixi` (`main` branch).
* **Build backend ecosystem:** Ships `pixi-build-backends/` with independent component tags (`pixi-build-python-v0.8.10`, `pixi-build-mojo-v0.3.0`, `pixi-build-ros-v0.8.2`).
* **Supply-chain discipline:** Root includes `deny.toml`, `clippy.toml`, `rust-toolchain`, `trampoline/`, and `schema/`.
* **Release cadence:** Latest `v0.87.0` (`2026-12-14`), preceded by `v0.86.0` (`2026-12-03`) and `v0.85.0` (`2026-11-25`).

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust workspace (`crates/`, `Cargo.toml`, `Cargo.lock`):** Implements Conda/PyPI resolution, environment installation, task execution, and CLI subcommands natively without Python bootstrap.
* **Declarative manifest and lockfile (`pixi.toml`, `pixi.lock`, `schema/`):** Pins cross-platform Conda and PyPI dependencies reproducibly with JSON Schema validation.
* **Build backend plugins (`pixi-build-backends/`):** Builds source packages across Python, Mojo, and ROS ecosystems (`pixi-build-python-v0.8.10`, `pixi-build-mojo-v0.3.0`, `pixi-build-ros-v0.8.2`).
* **Trampoline launcher (`trampoline/`):** Handles fast cross-platform environment binary shim execution cleanly.
* **PyPI compatibility (`pyproject.toml`):** Supports hybrid Conda + Python workflows directly inside existing Python repositories.
* **License and lint auditing (`deny.toml`, `clippy.toml`, `tombi.toml`, `typos.toml`, `.dprint.jsonc`):** Enforces crate license compliance and formatting rules automatically.
* **Installers and automation (`install/`, `scripts/`, `lefthook.yaml`, `cliff.toml`, `RELEASE.md`):** Drives cross-OS binary distribution and changelog releases.
* **Tests and patches (`tests/`, `patches/`, `examples/`):** Verifies solver behavior, lockfile determinism, and platform edge cases.
* **Academic citation and docs (`CITATION.cff`, `docs/`, `zensical.toml`):** Publishes guides and formal citation metadata.
* **Agent config metadata (`AGENTS.md`, `.envrc`):** Documents AI-assisted contributor workflows.
* **Why Sharbh uses it as Interop:** Sharbh keeps its own workspace builds pure Rust via `cargo xtask` (`srx-xtask`). It interops cleanly with **`BSD-3-Clause`** `pixi` inside `srx-sandbox` when Python, ML, ROS, or Conda user repositories ship `pixi.toml` + `pixi.lock` (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> Manifest["User Repo (pixi.toml + pixi.lock)"]
    Manifest --> CLI["pixi crates/ (Rust, BSD-3-Clause)"]
    CLI --> Back["pixi-build-backends/ (Python / Mojo / ROS)"]
    CLI --> Shim["trampoline/ Binary Launch"]
    CLI --> Schema["schema/ + deny.toml Hygiene"]
    Back --> Env["Cross-OS Conda / PyPI Env"]
```

---

## Release Notes and Feature Evolution

* **`v0.87.0` (`2026-12-14`, pushed `2026-12-25`, `8,091` stars, `BSD-3-Clause`):** Latest minor release on the rapid `0.x` series (`prefix-dev/pixi`).
* **`v0.86.0` (`2026-12-03`) and `v0.85.0` (`2026-11-25`):** Active biweekly minor cadence.
* **Component releases:** `pixi-build-python-v0.8.10`, `pixi-build-mojo-v0.3.0`, and `pixi-build-ros-v0.8.2` advance independently.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `pixi.toml`, `pixi.lock`, `schema/`, `pyproject.toml`, `deny.toml`, `rust-toolchain`, and `Cargo.toml`.
* **Security controls:** Validate `pixi.toml` against `schema/`, quarantine untrusted task scripts inside `srx-sandbox`, verify channel trust, and keep registry tokens inside `srx-vault`.
* **Keybindings:** None; headless CLI with terminal progress output.

---

## Developer Workflow Analysis

1. **Keep Sharbh native:** Build Sharbh itself strictly with `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Detect `pixi.toml` repos:** Run external `pixi` inside `srx-sandbox` when Python/Conda/data-science projects ship `pixi.toml` + `pixi.lock`.
3. **Validate manifests:** Check `pixi.toml` against `schema/` and pin locked installs in CI.
4. **Vault channel credentials:** Store private Conda/PyPI channel tokens strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,091` stars, `617` forks, and `569` open issues on `prefix-dev/pixi` (`BSD-3-Clause`).
* **Solver latency and environment disk footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Cross-OS install speed vs. Conda/Nix:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Untrusted `pixi` tasks:** Running tasks declared inside untrusted `pixi.toml` files executes arbitrary host commands unless isolated inside `srx-sandbox`.
* **Channel supply-chain risk:** Third-party Conda/PyPI channels require explicit pinning and integrity verification (`pixi.lock`).
* **User pain points:** Rapid pre-1.0 releases (`v0.85 -> v0.87`), `569` open issues, and ecosystem split between Conda/PyPI and Nix/system toolchains.

---

## Architectural Trade-offs and Limitations

* **Zero-Nix Windows/macOS/Linux Rust UX vs. Conda/PyPI scope:** Removing Nix gives great Windows support and fast ML onboarding, yet targets Conda/PyPI rather than arbitrary OS derivations.
* **External Rust CLI vs. embedded core:** Sharbh keeps workspace automation lean inside `srx-xtask` and treats `pixi` as an **`Interop`** target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`BSD-3-Clause`** pure-Rust tool (`8,091` stars, `deny.toml`, `v0.87.0`). | Pre-1.0 rapid churn (`v0.85 -> v0.87`) and `569` open issues. |
| True Linux/macOS/Windows support with zero Nix daemon needed. | Ecosystem centers on Conda/PyPI/ROS/Mojo rather than all OS pkgs. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal permissive ML/data-science `Interop` inside Sharbh. | `uv` competes sharply on pure-PyPI speed; `devenv`/`Devbox` own Nix. |
| `pixi-build-backends/` unlocks growing polyglot source builds. | Untrusted repo tasks or channels risk supply-chain drift. |

* **Strategic takeaway:** Standardize permissive Conda/ML/ROS environment **`Interop`** on **`BSD-3-Clause`** `prefix-dev/pixi` inside `srx-sandbox`, avoiding copyleft `Flox`.

---

## Competitive Positioning and TCO

| Dimension | Pixi (`v0.87.0`) | Flox (`v1.21.1`) | proto (`v0.65.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`BSD-3-Clause`** | **`GPL-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Disqualified`** | **`Interop`** | Core platform |
| Implementation lang | Pure Rust | Rust (+ Nix) | Pure Rust (WASM) | Pure Rust (`srx-xtask`) |
| Windows native | Yes | No (WSL/Linux) | Yes | Yes |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund only CI compute, local env disk space, and optional private channel hosting.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML / data engineer:** Wants reproducible cross-OS Conda + PyPI + CUDA environments without legacy slow Conda solvers.
* **Python developer:** Wants one Rust CLI (`pixi`) managing dependencies, tasks, and lockfiles (`pixi.lock`).
* **Security operator:** Wants `deny.toml` crate hygiene, `BSD-3-Clause` licensing, and `schema/` validation.
* **Switching costs and lock-in:** Low — `pixi.toml` maps cleanly to `pyproject.toml`, Conda specs, and standard lockfiles.

---

## STRIDE Threat Model

| Category | Risk in Pixi (`v0.87.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue Conda/PyPI mirror serves forged wheels | Pin official channels and lock hashes in `pixi.lock` |
| **Tampering** | Untrusted `pixi.toml` task executes malicious code | Gate tasks strictly inside `srx-sandbox` |
| **Repudiation** | Unlocked installs drift across machines | Require `pixi.lock` committed and signed |
| **Information Disclosure** | Private channel tokens exposed in CLI args | Store tokens strictly inside `srx-vault` |
| **Denial of Service** | Heavy ML package downloads exhaust disk | Bound cache budgets inside `srx-sandbox` |
| **Elevation of Privilege** | Build backend scripts run outside workspace scope | Enforce fail-closed `srx-policy` limits |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted task script runs | Critical | Medium | Workspace compromise | `srx-sandbox` gate | Block task and audit `pixi.toml` |
| Channel hash mismatch | High | Low | Supply-chain block | `pixi.lock` check | Abort install and verify upstream channel |
| Pre-1.0 schema drift | Medium | Medium | Broken CI installs | `schema/` check | Pin tested `pixi` version in CI |
| Disk exhaustion from envs | Low | Medium | Failed installs | Disk usage alert | Prune unused cached environments |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python, data-science, ML, robotics (ROS), and scientific teams needing fast cross-OS environments. |
| **Positioning & Messaging** | Markets "Powerful system-level package manager for Linux, macOS and Windows written in Rust – building on top of the Conda ecosystem." |
| **Distribution & Acquisition Channels** | Distributed via `prefix-dev/pixi` (`8,091` stars), `pixi.sh`, installers, and OS package managers. |
| **Pricing, Packaging & Monetization** | Free **`BSD-3-Clause`** OSS (`$0`); optional prefix.dev commercial channel hosting is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Fast Rust UX replaces slow Conda workflows bottom-up, leading teams into private channel services. |
| **Ecosystem, Partnerships & Moats** | Pure Rust speed, Windows native support, `pixi-build-backends/`, and `CITATION.cff` academic reach. |
| **Retention, Expansion & Risks** | Lockfiles and ROS/Mojo/ML backends retain teams; `uv` competes sharply on pure-Python projects. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust native core:** Keep Sharbh internal automation independent of Conda/PyPI via `srx-xtask` (`ADR-0008`).
* **Preferred ML/Conda interop:** Choose **`BSD-3-Clause`** `pixi` over **`GPL-2.0`** `Flox` inside `srx-sandbox`.
* **Vaulted channel hygiene:** Store private registry tokens inside `srx-vault` and verify locks in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Pixi Effective Today

* Ships a fast **`BSD-3-Clause`** pure-Rust Conda/PyPI manager (`8,091` stars, `v0.87.0`) with `pixi.lock`, `schema/`, `deny.toml`, and `pixi-build-backends/`.

### 2. How Sharbh Outperforms or Uses It

* **Optional Conda/ML interop:** Runs external `pixi` inside `srx-sandbox` when user repos contain `pixi.toml` + `pixi.lock` (`ADR-0008`).
* **Zero Conda coupling in core:** Keeps Sharbh itself built purely with `cargo xtask` (`srx-xtask`).
* **Fail-closed task & token hygiene:** Quarantines untrusted tasks and stores private channel creds inside `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Pre-1.0 rapid minor-version churn requiring strict CI pinning.
* Executing untrusted manifest tasks outside a fail-closed OS sandbox.
* Depending on external Conda channels for local ADE runtime operation.

---

## Primary Sources

* [prefix-dev/pixi Repository (BSD-3-Clause)](https://github.com/prefix-dev/pixi)
* [Pixi Official Site](https://pixi.sh)
* [Pixi `v0.87.0` Release Notes](https://github.com/prefix-dev/pixi/releases/tag/v0.87.0)
* [Pixi `LICENSE`](https://github.com/prefix-dev/pixi/blob/main/LICENSE)

---

## Cross-References

* [Flox Dossier](../flox/README.md)
* [asdf Dossier](../asdf/README.md)
* [moonrepo proto Dossier](../proto/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
