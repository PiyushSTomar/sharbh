# Flox

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [flox/flox](https://github.com/flox/flox) *(`flox.dev`)*
* **Access & License:** Copyleft, **`GPL-2.0`** (`LICENSE`)
* **Language / Stack:** **Rust** + Nix deterministic environment manager (`cli/`, `buildenv/`, `resolver/`, `pkgs/`, `modules/`, `package-builder/`, `mkContainer/`, `ld-floxlib/`, `nix-plugins/`, `shells/`, `checks/`, `docs/`, `test_data/`, `Cargo.toml`, `Cargo.lock`, `Justfile`, `flake.nix`, `flake.lock`, `default.nix`, `secret_scanning.yml`, `AGENTS.md`, `.agents/`, `.claude/`, `LICENSE`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Flox** (`flox/flox`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `flox/flox` | SPDX `GPL-2.0` | release `v1.21.1` | stars `4,235` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust `flox` CLI built from `cli/` and `Cargo.toml` managing deterministic environments and containers. |
| **TUI** | None | No dedicated full-screen terminal UI inside the repository. |
| **Desktop GUI** | None | CLI-first developer environment tool. |
| **IDE** | Partial | Ships `AGENTS.md`, `.agents/`, `.claude/`, `.helix/`, and `.envrc`. |
| **Web** | None | No bundled web console inside `flox/flox`. |
| **Mobile** | None | Developer workstation and server CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,235` stars, `149` forks, and `378` open issues on `flox/flox` (`main` branch).
* **Copyleft license block:** Root `LICENSE` enforces **`GPL-2.0`**, which `AGENTS.md` Section 1 excludes from Sharbh's **`Apache-2.0`** workspace despite being written in Rust.
* **Deep Nix coupling:** Root includes `ld-floxlib/`, `nix-plugins/`, `buildenv/`, `package-builder/`, and `mkContainer/`.
* **Release cadence:** Latest `v1.21.1` (`2026-12-16`), preceded by `v1.21.0` (`2026-12-01`) and `v1.20.0` (`2026-11-17`).

---

## Core Concepts and Technical Mechanisms

* **Copyleft license gate (`LICENSE`):** **`GPL-2.0`** bars Rust crate linkage, source copying, and schema borrowing inside Sharbh's **`Apache-2.0`** core.
* **Rust CLI workspace (`cli/`, `Cargo.toml`, `Cargo.lock`, `VERSION`):** Implements environment lifecycle commands and manifest operations.
* **Environment builder (`buildenv/`, `shells/`):** Assembles reproducible development shells from declarative manifests.
* **Dependency resolver (`resolver/`):** Resolves package versions and compatibility constraints across platforms.
* **Nix plugins and dynamic linker (`nix-plugins/`, `ld-floxlib/`):** Extends Nix evaluation and runtime library loading directly.
* **Package and container builders (`package-builder/`, `mkContainer/`, `pkgs/`, `modules/`):** Packages artifacts and builds container images from environment definitions.
* **Flakes and recipes (`flake.nix`, `flake.lock`, `default.nix`, `Justfile`, `Procfile`):** Drives repository builds, checks, and local workflows.
* **Verification suites (`checks/`, `test_data/`, `codecov.yml`):** Tests package resolution, shell activation, and build invariants.
* **Security & format hygiene (`secret_scanning.yml`, `treefmt.toml`, `yamlfmt.yml`):** Automates secret scanning and repository formatting.
* **Agent config metadata (`AGENTS.md`, `.agents/`, `.claude/`):** Documents AI-assisted contributor workflows.
* **Why Sharbh marks it Disqualified:** Even though Flox is written in Rust, **`GPL-2.0`** is strictly excluded by `AGENTS.md` Section 1; Sharbh keeps native sandboxes pure Rust **`Apache-2.0`** (`srx-sandbox`) and interops optionally with permissive tools (`Devbox` `Apache-2.0`, `devenv` `Apache-2.0`, `Pixi` `BSD-3-Clause`, `proto` `MIT`) (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Flox v1.21.1 (Rust, GPL-2.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (GPL-2.0 Excluded)"]
    Sharbh["Sharbh / srx-sandbox (Apache-2.0 Rust)"] --> Alt["Permissive Interop"]
    Alt --> Tools["Devbox / devenv (Apache-2.0) / Pixi (BSD-3) / proto (MIT)"]
```

---

## Release Notes and Feature Evolution

* **`v1.21.1` (`2026-12-16`, pushed `2026-12-23`, `4,235` stars, `GPL-2.0`):** Latest patch release on the `v1.21.x` line (`flox/flox`).
* **`v1.21.0` (`2026-12-01`) and `v1.20.0` (`2026-11-17`):** Consistent biweekly minor-release cadence.
* **Self-contained versioning:** Tracks repository version in root `VERSION` alongside Cargo workspace pins.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `Cargo.toml`, `Justfile`, `flake.nix`, `default.nix`, `Procfile`, `secret_scanning.yml`, and `treefmt.toml`.
* **Sharbh integration rule:** Zero crate dependency, code copying, plugin borrowing, or runtime linkage inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream CLI drives its own commands.

---

## Developer Workflow Analysis

1. **Block `GPL-2.0` crates:** Reject `flox/flox` dependencies and transitive `GPL-2.0` crates inside `srx-verify` / `cargo deny`.
2. **Keep sandboxes native:** Isolate agent executions in pure-Rust `srx-sandbox` (`Apache-2.0`, `ADR-0008`).
3. **Prefer permissive wrappers:** Route external environment interop to **`Apache-2.0`** `Devbox` / `devenv`, **`BSD-3-Clause`** `Pixi`, or **`MIT`** `proto`.
4. **Never link `nix-plugins/`:** Keep Sharbh free of copyleft C++/Nix plugin linkage.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,235` stars, `149` forks, and `378` open issues on `flox/flox` (`GPL-2.0`).
* **Activation latency, container size, and CLI RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Resolver benchmark (`resolver/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Copyleft contamination risk:** Because Flox is written in Rust, developers could accidentally import a `flox` crate — **`GPL-2.0`** triggers Sharbh's strict excluded-license gate.
* **Dynamic linker complexity:** `ld-floxlib/` and `nix-plugins/` modify library loading behavior, increasing audit surface.
* **User pain points:** **`GPL-2.0`** restrictions for permissive embedders, Nix runtime dependencies, and `378` open issues.

---

## Architectural Trade-offs and Limitations

* **Tight Nix integration vs. `GPL-2.0` restriction:** Building deep `nix-plugins/` and `ld-floxlib/` unlocks strong integration, yet **`GPL-2.0`** excludes reuse inside Sharbh.
* **Clean-room separation:** Sharbh keeps zero crate, code, or schema lineage from `flox/flox`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast Rust CLI UX over Nix (`4,235` stars, `v1.21.1`). | **`GPL-2.0`** bars crate linkage and copying inside `Apache-2.0` Sharbh. |
| Includes `resolver/`, `package-builder/`, and `mkContainer/`. | Heavy `nix-plugins/` + `ld-floxlib/` complexity and `378` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Validates demand for deterministic Rust-driven SDLC environments. | **`Apache-2.0`** `devenv` (`Rust`) and `Devbox` (`Go`) capture permissive teams. |
| Biweekly release cadence keeps features advancing quickly. | **`GPL-2.0`** deters commercial permissive ADE embedding. |

* **Strategic takeaway:** Respect **`GPL-2.0`** strictly — keep `Flox` **`Disqualified`**, and rely on `srx-sandbox` plus permissive `Interop` tools (`Devbox`, `devenv`, `Pixi`, `proto`).

---

## Competitive Positioning and TCO

| Dimension | Flox (`v1.21.1`) | devenv (`v2.4.0`) | Devbox (`0.23.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`GPL-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (+ Nix) | Rust (+ external Nix) | Go (+ external Nix) | Pure Rust (`srx-sandbox`) |
| Pricing / cost | `$0` GPL / paid | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` GPL self-use; commercial Flox Hub/enterprise pricing is `Undisclosed` from the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants deterministic dev-to-prod environments with container export (`mkContainer/`).
* **Rust developer:** Wants snappy CLI ergonomics over Nix without raw expression syntax.
* **Compliance operator:** Wants strict permissive allowlists — **`GPL-2.0`** triggers immediate disqualification under `AGENTS.md` Section 1.
* **Switching costs and lock-in:** Moderate for custom Flox manifests, plugins, and Nix derivations.

---

## STRIDE Threat Model

| Category | Risk in Flox (`v1.21.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Untrusted package catalog serves forged artifacts | Pin hashes and audit sources via `srx-verify` |
| **Tampering** | Accidental **`GPL-2.0`** crate added to `Cargo.toml` | Block via `srx-verify` / `cargo deny` license gates |
| **Repudiation** | Unrecorded license exception waivers | Zero copyleft waivers allowed in Sharbh core |
| **Information Disclosure** | Secrets placed inside declarative manifests | Keep secrets strictly inside `srx-vault` |
| **Denial of Service** | Unbounded Nix store growth exhausts disk | Bound workspace caches cleanly in `srx-sandbox` |
| **Elevation of Privilege** | Dynamic `ld-floxlib/` alters shared library load | Isolate execution strictly under `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GPL-2.0` crate enters `Cargo.lock` | Critical | Medium | License allowlist CI failure | `srx-verify` / `cargo deny` | Remove crate and switch to permissive tool |
| `nix-plugins/` version mismatch | High | Medium | Broken shell evaluation | CLI version check | Pin compatible external tool version |
| Secret committed to manifest | Critical | Low | Credential leak | `secret_scanning.yml` / scanner | Rotate secret inside `srx-vault` |
| Cold cache slowdown | Low | Medium | Delayed developer startup | Timing probe | Use local native Rust toolchain |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises and DevOps teams adopting deterministic, Nix-backed developer environments. |
| **Positioning & Messaging** | Markets "The Deterministic Foundation for your SDLC." |
| **Distribution & Acquisition Channels** | Distributed via `flox/flox` (`4,235` stars), `flox.dev`, OS installers, and Nix flakes. |
| **Pricing, Packaging & Monetization** | **`GPL-2.0`** CLI OSS plus commercial platform tiers (`Undisclosed` exact pricing in repo). |
| **Sales Motion & Adoption Loop** | Polished CLI UX bridges individual devs into enterprise Flox Hub and catalog subscriptions. |
| **Ecosystem, Partnerships & Moats** | Rust CLI speed, `mkContainer/`, `ld-floxlib/`, and strong Nix engineering depth. |
| **Retention, Expansion & Risks** | Manifests retain orgs; **`Apache-2.0`** `devenv`/`Devbox` compete without **`GPL-2.0`**. |

### Sharbh Counter-GTM Playbook

* **True `Apache-2.0` core:** Keep every Sharbh crate strictly permissive and DCO-only (`ADR-0008`).
* **Permissive environment interop:** Support **`Apache-2.0`** `devenv`/`Devbox`, **`BSD-3-Clause`** `Pixi`, and **`MIT`** `proto`.
* **Zero copyleft plugins:** Avoid `ld-floxlib/`-style dynamic linker hooks inside agent sandboxes (`srx-sandbox`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flox Effective Today

* Pairs a responsive Rust CLI (`4,235` stars, `v1.21.1`) with deep Nix integration (`resolver/`, `ld-floxlib/`, `mkContainer/`).

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero Rust crate linkage, source copying, or runtime bundling enters Sharbh due to **`GPL-2.0`**.
* **Permissive alternatives:** Interops cleanly with **`Apache-2.0`** `devenv`/`Devbox`, **`BSD-3-Clause`** `Pixi`, and **`MIT`** `proto` (`ADR-0008`).
* **Pure-Rust native sandbox:** Isolates workspace execution directly in **`Apache-2.0`** `srx-sandbox`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`GPL-2.0`** copyleft licensing inside a Rust workspace.
* Deep `nix-plugins/` and `ld-floxlib/` runtime coupling that enlarges security review scope.
* Requiring an external `/nix/store` daemon for local agent workspaces.

---

## Primary Sources

* [flox/flox Repository (GPL-2.0)](https://github.com/flox/flox)
* [Flox Official Site](https://flox.dev)
* [Flox `v1.21.1` Release Notes](https://github.com/flox/flox/releases/tag/v1.21.1)
* [Flox `LICENSE` (GPL-2.0)](https://github.com/flox/flox/blob/main/LICENSE)

---

## Cross-References

* [Pixi Dossier](../pixi/README.md)
* [devenv Dossier](../devenv/README.md)
* [Devbox Dossier](../devbox/README.md)
* [Nix Dossier](../nix/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
