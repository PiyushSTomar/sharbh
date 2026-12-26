# Nix

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [NixOS/nix](https://github.com/NixOS/nix) *(`nixos.org`)*
* **Access & License:** Copyleft, **`LGPL-2.1`** (`COPYING`)
* **Language / Stack:** **C++** purely functional package manager (`src/`, `tests/`, `doc/`, `ci/`, `contrib/`, `maintainers/`, `misc/`, `nix-meson-build-support/`, `packaging/`, `scripts/`, `meson.build`, `meson.options`, `meson.format`, `flake.nix`, `flake.lock`, `default.nix`, `shell.nix`, `docker.nix`, `COPYING`, `HACKING.md`, `CITATION.cff`, `.version`, `.clang-format`, `.clang-tidy`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Nix** (`NixOS/nix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NixOS/nix` | SPDX `LGPL-2.1` | tag `2.36.1` | stars `18,239` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `nix`, `nix-build`, `nix-shell`, `nix-store`, and related C++ CLI binaries built from `src/`. |
| **TUI** | None | No built-in full-screen terminal UI inside the core repository. |
| **Desktop GUI** | None | Headless package manager and daemon. |
| **IDE** | Partial | Ships `.dir-locals.el`, `flake.nix`, `shell.nix`, and `.editorconfig`. |
| **Web** | None | No bundled web console inside `NixOS/nix`. |
| **Mobile** | None | Desktop/server Unix package manager only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `18,239` stars, `2,117` forks, and `2,467` open issues on `NixOS/nix` (`master` branch).
* **Copyleft license block:** Root `COPYING` enforces **`LGPL-2.1`**, which `AGENTS.md` Section 1 excludes from code, library, template, schema, and primary runtime linkage inside Sharbh's **`Apache-2.0`** core.
* **Tag-only versioning:** GitHub GraphQL returned zero formal Releases (`latestRelease: null`); git tags track `2.36.1`, `2.36.0`, `2.35.6`, `2.35.5`, and `2.35.4`.
* **Build system:** Uses Meson (`meson.build`, `meson.options`, `nix-meson-build-support/`) alongside Nix expressions (`flake.nix`, `default.nix`, `docker.nix`).

---

## Core Concepts and Technical Mechanisms

* **Copyleft license gate (`COPYING`):** **`LGPL-2.1`** bars linking `NixOS/nix` C++ libraries or copying evaluator/store code into Sharbh's **`Apache-2.0`** workspace.
* **Core C++ source tree (`src/`):** Implements the functional evaluator, content-addressed store, derivation builder, and daemon protocol.
* **Meson build graph (`meson.build`, `meson.options`, `meson.format`, `nix-meson-build-support/`):** Compiles Nix libraries, binaries, and tests cleanly across platforms.
* **Flakes and expressions (`flake.nix`, `flake.lock`, `default.nix`, `shell.nix`, `docker.nix`):** Pins self-hosting build inputs, developer shells, and container outputs.
* **Verification suite (`tests/`):** Runs functional, CLI, store, and regression tests for package evaluation and builds.
* **Documentation and citations (`doc/`, `HACKING.md`, `CONTRIBUTING.md`, `CITATION.cff`):** Publishes manual sources, contributor rules, and academic citation metadata.
* **Packaging and CI (`packaging/`, `ci/`, `scripts/`, `.version`):** Automates distro packages, release tarballs, and cross-platform checks.
* **Community contributions (`contrib/`, `maintainers/`, `misc/`):** Holds maintainer metadata, editor helpers, and supplementary utilities.
* **Static hygiene (`.clang-format`, `.clang-tidy`, `.shellcheckrc`, `.typos.toml`):** Enforces C++ formatting, linting, and spelling checks.
* **External wrapper ecosystem:** Downstream **`Apache-2.0`** orchestrators (`Devbox`, `devenv`) invoke external Nix binaries without embedding `LGPL-2.1` libraries into Rust cores.
* **Why Sharbh marks it Disqualified:** **`LGPL-2.1`** is strictly excluded by `AGENTS.md` Section 1; Sharbh keeps its core workspace pure Rust **`Apache-2.0`** (`srx-sandbox`, `srx-verify`, `srx-xtask`) and allows optional external `Interop` with **`Apache-2.0`** dev-shell tools (`Devbox`, `devenv`) when user repositories depend on Nix (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Nix 2.36.1 (C++, LGPL-2.1)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (LGPL-2.1 Excluded)"]
    Sharbh["Sharbh / srx-sandbox (Apache-2.0 Rust)"] --> Shells["Optional External Dev-Shells"]
    Shells --> Alt["Devbox / devenv (Apache-2.0 Interop)"]
```

---

## Release Notes and Feature Evolution

* **`2.36.1` (`master` pushed `2026-12-25`, `18,239` stars, `LGPL-2.1`):** Latest git tag (`latestRelease` is null on GitHub; tracked via `refs/tags/`).
* **Prior tags:** `2.36.0`, `2.35.6`, `2.35.5`, and `2.35.4` demonstrate steady minor and patch maintenance.
* **Meson transition:** Repository centers builds on `meson.build` and `nix-meson-build-support/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `meson.build`, `meson.options`, `flake.nix`, `flake.lock`, `default.nix`, `shell.nix`, and `docker.nix`.
* **Sharbh integration rule:** Zero `LGPL-2.1` library linkage, C++ code copying, or primary runtime bundling inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None; headless CLI and daemon.

---

## Developer Workflow Analysis

1. **Enforce `LGPL-2.1` gate:** Reject `NixOS/nix` libraries and copyleft bindings during `srx-verify` license audits.
2. **Keep core builds pure Rust:** Run Sharbh builds, checks, and packaging via `cargo xtask` (`srx-xtask`, `ADR-0008`).
3. **Interop via `Apache-2.0` shells:** Respect external `devbox.json` (`Devbox`) or `devenv.yaml` (`devenv`) repos when users already install Nix externally.
4. **Keep sandboxes native:** Isolate agent executions in `srx-sandbox` without requiring a root Nix daemon.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `18,239` stars, `2,117` forks, and `2,467` open issues on `NixOS/nix` (`LGPL-2.1`).
* **Evaluation latency, store disk usage, and daemon RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Build cache hit rates:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **License compliance block:** **`LGPL-2.1`** is incompatible with Sharbh's strict permissive crate allowlist (`AGENTS.md` Section 1).
* **Operational complexity:** Multi-user `nix-daemon` privileges, steep learning curve, and `2,467` open issues challenge teams adopting Nix directly.
* **User pain points:** Cryptic error messages, experimental flakes governance debates, and large `/nix/store` disk footprints.

---

## Architectural Trade-offs and Limitations

* **Content-addressed reproducibility vs. `LGPL-2.1` + complexity:** Functional derivations deliver strong build reproducibility, yet C++ complexity, privileged daemon ops, and **`LGPL-2.1`** exclude direct embedding in Sharbh.
* **Clean-room separation:** Sharbh keeps zero code, library, or parser lineage from `NixOS/nix`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Gold-standard functional reproducibility (`18,239` stars, tag `2.36.1`). | **`LGPL-2.1`** bars library linkage and copying inside `Apache-2.0` Sharbh. |
| Rich ecosystem (`flake.nix`, `Devbox`, `devenv`, `CITATION.cff`). | High `2,467` open issues, privileged daemon, and steep learning curve. |

| Opportunities | Threats |
| :--- | :--- |
| Downstream wrappers (`Devbox`, `devenv`) simplify developer UX. | Pure-Rust tools (`cargo`, `pixi`, `srx-sandbox`) reduce Nix friction. |
| Content-addressed caching inspires clean-room build systems. | Governance splits and `LGPL-2.1` deter strict permissive ADE cores. |

* **Strategic takeaway:** Keep `Nix` **`Disqualified`** under **`LGPL-2.1`**, and support user Nix repos strictly via optional external `Apache-2.0` orchestrators (`Devbox`, `devenv`).

---

## Competitive Positioning and TCO

| Dimension | Nix (`2.36.1`) | Devbox (`0.23.2`) | devenv (`v2.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`LGPL-2.1`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Interop`** | Core platform |
| Language | C++ (Meson) | Go | Rust | Pure Rust (`srx-sandbox`) |
| Pricing / cost | `$0` LGPL OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` LGPL software cost; teams absorb onboarding time, binary-cache bandwidth, and disk management overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Build engineer:** Wants deterministic, content-addressed packages and reproducible CI builds across Linux and macOS.
* **Systems developer:** Wants isolated per-repo toolchains declared in `flake.nix` or `shell.nix`.
* **Compliance operator:** Wants strict license allowlist enforcement — **`LGPL-2.1`** triggers disqualification under `AGENTS.md` Section 1.
* **Switching costs and lock-in:** High for custom Nix expressions and internal overlays; wrappers like `Devbox` ease migration.

---

## STRIDE Threat Model

| Category | Risk in Nix (`2.36.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Untrusted binary cache serves tampered artifacts | Require signed caches and pin inputs in `srx-verify` |
| **Tampering** | **`LGPL-2.1`** code copied into Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | Unpinned flake inputs mutate silently | Lock hashes and commit changes with SSH signing |
| **Information Disclosure** | World-readable `/nix/store` leaks secrets | Never place secrets in derivations; use `srx-vault` |
| **Denial of Service** | Unbounded store growth exhausts disk | Bound workspace caches cleanly in `srx-sandbox` |
| **Elevation of Privilege** | Privileged build daemon misconfig | Never let untrusted repos alter `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `LGPL-2.1` lib linked into Sharbh | Critical | Low | Workspace license violation | `srx-verify` / `cargo deny` | Revert linkage and stay clean-room |
| Secret written to world-readable store | Critical | Medium | Credential leak on shared host | Secret scanner in `srx-verify` | Rotate secret in `srx-vault` and GC store |
| `/nix/store` disk exhaustion | Medium | High | Host build failures | Disk usage alert | Run garbage collection externally |
| Unresolved flake breakage | Medium | Medium | Dev shell fails to enter | CI lock check | Roll back `flake.lock` revision |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Infrastructure teams, systems engineers, and reproducibility-focused organizations. |
| **Positioning & Messaging** | Markets "Nix, the purely functional package manager." |
| **Distribution & Acquisition Channels** | Distributed via `NixOS/nix` (`18,239` stars), `nixos.org`, OS installers, and flake templates. |
| **Pricing, Packaging & Monetization** | Free **`LGPL-2.1`** OSS (`$0`); third-party binary caches monetize separately (`Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | Technical depth and reproducible CI builds drive organic adoption across DevOps communities. |
| **Ecosystem, Partnerships & Moats** | Unmatched reproducibility rigor, massive package graph, and `Devbox`/`devenv` wrappers. |
| **Retention, Expansion & Risks** | Deep expression lock-in retains orgs; **`LGPL-2.1`** and UX friction slow mainstream adoption. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust `Apache-2.0` core:** Keep Sharbh builds and sandboxes zero-daemon and free of **`LGPL-2.1`** (`srx-sandbox`, `srx-xtask`, `ADR-0008`).
* **Graceful user-repo interop:** Support external `Devbox`/`devenv` environments when developers already run Nix outside Sharbh.
* **Vaulted secret boundary:** Keep secrets strictly in `srx-vault`, never inside content-addressed build stores.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nix Effective Today

* Pioneered purely functional, content-addressed reproducible builds (`18,239` stars, tag `2.36.1`) with strong community adoption and academic rigor (`CITATION.cff`).

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero **`LGPL-2.1`** library linkage, C++ code copying, or primary runtime bundling inside Sharbh (`ADR-0008`).
* **Zero-daemon native sandboxes:** Isolates workspace tasks directly inside pure-Rust `srx-sandbox` under **`Apache-2.0`**.
* **External wrapper interop:** Works smoothly alongside user-managed `Apache-2.0` `Devbox` and `devenv` configurations.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`LGPL-2.1`** copyleft licensing incompatible with Sharbh's strict permissive allowlist.
* Privileged multi-user C++ daemon requirements and world-readable store secret pitfalls.
* Steep expression-language UX burden and `2,467` open-issue maintenance load.

---

## Primary Sources

* [NixOS/nix Repository (LGPL-2.1)](https://github.com/NixOS/nix)
* [NixOS Official Site](https://nixos.org/)
* [Nix `2.36.1` Git Tag](https://github.com/NixOS/nix/tree/2.36.1)
* [Nix `COPYING` (LGPL-2.1)](https://github.com/NixOS/nix/blob/master/COPYING)

---

## Cross-References

* [Devbox Dossier](../devbox/README.md)
* [devenv Dossier](../devenv/README.md)
* [Pants Build System Dossier](../pants/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
