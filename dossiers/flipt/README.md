# Flipt

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [flipt-io/flipt](https://github.com/flipt-io/flipt) *(`flipt.io`)*
* **Access & License:** Source-available, **`FCL-1.0-MIT`** (`LICENSE`, `NOASSERTION` — Fair Core License v1.0 with 2-year delayed MIT conversion)
* **Language / Stack:** **Go** + web UI Git-native feature management (`cmd/`, `core/`, `internal/`, `rpc/`, `sdk/`, `ui/`, `config/`, `errors/`, `build/`, `bin/`, `buf.yaml`, `buf.lock`, `cosign.pub`, `dagger.json`, `devenv.nix`, `devenv.yaml`, `docker-compose.yml`, `.flipt.yml`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `DEPRECATIONS.md`, `RELEASE.md`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Flipt** (`flipt-io/flipt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `flipt-io/flipt` | SPDX `FCL-1.0-MIT` (`NOASSERTION`) | release `v2.14.3` | stars `4,973` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Go `flipt` server and CLI binaries built from `cmd/` (`v2` default branch). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered web UI bundled inside the server. |
| **IDE** | Partial | Ships `rpc/`, `buf.yaml`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, and `.devcontainer/`. |
| **Web** | Full | Built-in management console inside `ui/` for flags, segments, and Git-backed environments. |
| **Mobile** | None | No native mobile app inside the repository. |
| **Tablet** | Partial | Responsive browser access to the web console. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `markphelps/flipt` redirects on GitHub to `flipt-io/flipt`.
* **Verified repository scale:** `4,973` stars, `330` forks, and `39` open issues on `flipt-io/flipt` (`v2` default branch).
* **Source-available license block:** Root `LICENSE` enforces **`FCL-1.0-MIT`** (Fair Core License v1.0, copyright 2025 Flipt Software, Inc., 2-year delayed MIT conversion), which `AGENTS.md` Section 1 excludes from Sharbh's **`Apache-2.0`** workspace.
* **Release cadence:** Latest `v2.14.3` (`2026-12-14`), alongside `v1.62.2` (`2026-12-19`) and `v2.14.2` (`2026-11-18`).

---

## Core Concepts and Technical Mechanisms

* **Source-available license gate (`LICENSE`):** **`FCL-1.0-MIT`** restricts competitive commercial use for two years before converting to `MIT`, disqualifying current code, proto, and template reuse in Sharbh.
* **Server CLI and entrypoint (`cmd/`):** Hosts the `flipt` server binary and management subcommands on the `v2` branch.
* **Core and internal packages (`core/`, `internal/`, `errors/`):** Implements Git-native flag evaluation, storage, and structured error handling.
* **RPC contracts (`rpc/`, `buf.yaml`, `buf.lock`):** Defines typed gRPC and API definitions managed via Buf.
* **SDK layer (`sdk/`):** Supplies Go SDK utilities for interacting with Flipt services.
* **Web management UI (`ui/`):** Ships a browser console for managing flags, segments, and rollout rules.
* **Configuration assets (`config/`, `.flipt.yml`, `docker-compose.yml`):** Configures local runs, storage modes, and repository flag metadata.
* **Supply-chain signing (`cosign.pub`):** Publishes Cosign public keys for verifying released artifacts.
* **Reproducible build tooling (`dagger.json`, `devenv.nix`, `devenv.yaml`, `build/`, `bin/`, `.goreleaser.yml`):** Drives multi-OS builds (`.goreleaser.darwin.yml`, `.goreleaser.linux.yml`, `.goreleaser.nightly.yml`).
* **Agent config metadata (`AGENTS.md`, `CLAUDE.md`, `.agents/`):** Guides AI-assisted workflows inside the repository.
* **Why Sharbh marks it Disqualified:** **`FCL-1.0-MIT`** is a source-available license excluded by `AGENTS.md` Section 1; Sharbh routes OpenFeature runtime flag interop to **`Apache-2.0`** `open-feature/flagd` and keeps internal policy pure Rust (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["Flipt v2.14.3 (FCL-1.0-MIT)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (Source-Available Excluded)"]
    Sharbh["Sharbh / srx-policy (Apache-2.0 Rust)"] --> Flag["OpenFeature Boundary"]
    Flag --> Alt["flagd (Apache-2.0 Interop)"]
```

---

## Release Notes and Feature Evolution

* **`v2.14.3` (`2026-12-14`, pushed `2026-12-25`, `4,973` stars, `FCL-1.0-MIT`):** Latest `v2` patch release on the `v2` default branch.
* **`v1.62.2` (`2026-12-19`):** Maintained parallel `v1` release line alongside `v2`.
* **`v2.14.2` (`2026-11-18`):** Prior monthly patch release (`DEPRECATIONS.md`, `RELEASE.md`).
* **Legacy repo alias:** Historical `markphelps/flipt` URLs redirect on GitHub to `flipt-io/flipt`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.flipt.yml`, `config/`, `buf.yaml`, `dagger.json`, `devenv.nix`, `.goreleaser.yml`, and `docker-compose.yml`.
* **Sharbh integration rule:** Zero installation, code copying, proto borrowing, or runtime linkage inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream `ui/` web console manages its own controls.

---

## Developer Workflow Analysis

1. **Enforce license allowlist:** Reject **`FCL-1.0-MIT`** artifacts during `srx-verify` dependency and clean-room reviews.
2. **Respect the 2-year window:** Do not copy current `v2` code assuming future `MIT` conversion; verify historical tags only if formally audited.
3. **Prefer `Apache-2.0` `flagd`:** Route external OpenFeature feature-flag needs to `open-feature/flagd` (`Interop`).
4. **Keep Sharbh policy pure Rust:** Enforce workspace and agent capabilities in `cedar-policy` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,973` stars, `330` forks, and `39` open issues on `flipt-io/flipt` (`FCL-1.0-MIT`).
* **Flag check latency and daemon RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Git-sync throughput:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Source-available compliance trap:** `NOASSERTION` SPDX metadata hides **`FCL-1.0-MIT`** non-compete terms until the root `LICENSE` file is read directly.
* **Dual-branch maintenance:** Parallel `v1.62.x` and `v2.14.x` releases increase upgrade confusion for operators.
* **User pain points:** Relicense from permissive OSS to **`FCL-1.0-MIT`** blocks strict `Apache-2.0` embedding and commercial hosting.

---

## Architectural Trade-offs and Limitations

* **Git-native flag UX vs. source-available restrictions:** Storing flags in Git aligns cleanly with DevOps workflows, yet **`FCL-1.0-MIT`** excludes reuse inside Sharbh.
* **Clean-room separation:** Sharbh keeps zero code, proto, or UI lineage from `flipt-io/flipt`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Git-native feature management (`4,973` stars, `cosign.pub`, `v2.14.3`). | **`FCL-1.0-MIT`** source-available license excludes reuse in Sharbh. |
| Clean `rpc/` (`buf.yaml`), `ui/`, and reproducible `devenv.nix` tooling. | Dual `v1`/`v2` release lines split operator attention. |

| Opportunities | Threats |
| :--- | :--- |
| Validates Git-native declarative feature-flag workflows. | **`Apache-2.0`** `open-feature/flagd` captures strict OSS teams. |
| Cosign signing (`cosign.pub`) sets good artifact-verification habits. | Source-available relicensing reduces trust with permissive ecosystems. |

* **Strategic takeaway:** Keep `Flipt` **`Disqualified`** under **`FCL-1.0-MIT`**, and standardize optional OpenFeature interop on **`Apache-2.0`** `flagd`.

---

## Competitive Positioning and TCO

| Dimension | Flipt (`v2.14.3`) | OpenFeature flagd (`v0.20.0`) | Unleash (`v8.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`FCL-1.0-MIT`** | **`Apache-2.0`** | **`AGPL-3.0`** + `CLA.md` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Disqualified`** | Core platform |
| Runtime | Go + web UI | Go daemon + proxy | TypeScript + Postgres | Pure Rust (`srx-policy`) |
| Pricing / cost | `$0` FCL / paid | `$0` OSS | `$0` AGPL / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` self-host under `FCL-1.0-MIT` non-compete limits; commercial rights and cloud pricing are `Undisclosed` in the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants Git-tracked feature flags with a built-in web UI and Cosign-signed binaries.
* **Application developer:** Wants fast local flag evaluation and typed gRPC APIs (`rpc/`).
* **Compliance operator:** Wants strict license allowlist enforcement — **`FCL-1.0-MIT`** triggers disqualification under `AGENTS.md` Section 1.
* **Switching costs and lock-in:** Low to moderate for declarative Git flag files; OpenFeature reduces SDK migration cost.

---

## STRIDE Threat Model

| Category | Risk in Flipt (`v2.14.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stale `markphelps/flipt` redirect confusion | Normalize alias to `flipt-io/flipt` in `sources.md` |
| **Tampering** | **`FCL-1.0-MIT`** code or proto enters Sharbh | Block via `srx-verify` license and clean-room gates |
| **Repudiation** | `NOASSERTION` hides delayed-MIT source-available terms | Read root `LICENSE` headers explicitly |
| **Information Disclosure** | Exposed admin `ui/` leaks rollout targets | Route optional interop to `flagd` behind auth |
| **Denial of Service** | Dual `v1`/`v2` upgrades cause config drift | Keep Sharbh internal flags static and pure Rust |
| **Elevation of Privilege** | License non-compliance or flag/policy conflation | Enforce security strictly in `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FCL-1.0-MIT` artifact enters Sharbh | Critical | Low | Workspace license violation | Root `LICENSE` header audit | Revert commit and keep clean-room |
| `v1` vs `v2` branch confusion | Medium | Medium | Incompatible config format | Release tracker check | Keep external reference strictly informational |
| Legacy `markphelps/flipt` URL | Low | Low | Stale catalog metadata | Alias map in `dossiers/sources.md` | Normalize to `flipt-io/flipt` |
| Feature-flag outage | Medium | Low | Default fallback behavior | Health check alert | Keep local ADE gates zero-network |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps and GitOps engineering teams seeking Git-native feature flag management. |
| **Positioning & Messaging** | Markets "Enterprise-ready, Git native feature management solution." |
| **Distribution & Acquisition Channels** | Distributed via `flipt-io/flipt` (`4,973` stars), `flipt.io`, GoReleaser, and Cosign-signed builds. |
| **Pricing, Packaging & Monetization** | **`FCL-1.0-MIT`** source-available OSS plus commercial tiers (`Undisclosed` exact pricing in repo). |
| **Sales Motion & Adoption Loop** | Git-native developer UX attracts teams before commercial feature/support expansion. |
| **Ecosystem, Partnerships & Moats** | Cosign signing (`cosign.pub`), clean `rpc/` contracts, and strong GitOps branding. |
| **Retention, Expansion & Risks** | Git workflows retain teams; **`FCL-1.0-MIT`** pushes strict permissive adopters to `flagd`. |

### Sharbh Counter-GTM Playbook

* **True `Apache-2.0` forever:** Keep Sharbh core strictly **`Apache-2.0`** DCO-only with zero delayed-source-available licenses.
* **Preferred permissive interop:** Recommend **`Apache-2.0`** `open-feature/flagd` for OpenFeature runtime flag evaluation.
* **Declarative local Rust config:** Implement zero-daemon workspace gates directly inside `srx-core` and `srx-policy` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flipt Effective Today

* Offers a polished `4,973`-star Git-native feature management platform (`v2.14.3`) with `rpc/` (`buf.yaml`), `ui/`, and Cosign artifact signing (`cosign.pub`).

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, proto, UI, or runtime linkage enters Sharbh due to **`FCL-1.0-MIT`**.
* **Permissive alternative:** Uses **`Apache-2.0`** `open-feature/flagd` for optional OpenFeature interop (`ADR-0008`).
* **Pure-Rust local gates:** Keeps Sharbh capability and feature enforcement local inside `srx-policy` (`cedar-policy`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`FCL-1.0-MIT`** source-available licensing disguised under `NOASSERTION` SPDX metadata.
* Split `v1` and `v2` maintenance lines inside one repository.
* Coupling local developer feature flags to an external server and web console.

---

## Primary Sources

* [flipt-io/flipt Repository (FCL-1.0-MIT)](https://github.com/flipt-io/flipt)
* [Flipt Official Site](https://flipt.io)
* [Flipt `v2.14.3` Release Notes](https://github.com/flipt-io/flipt/releases/tag/v2.14.3)
* [Flipt `LICENSE` (FCL-1.0-MIT)](https://github.com/flipt-io/flipt/blob/v2/LICENSE)

---

## Cross-References

* [OpenFeature flagd Dossier](../flagd/README.md)
* [Unleash Dossier](../unleash/README.md)
* [GrowthBook Dossier](../growthbook/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
