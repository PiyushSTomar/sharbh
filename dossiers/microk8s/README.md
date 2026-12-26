# MicroK8s

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [canonical/microk8s](https://github.com/canonical/microk8s) *(`microk8s.io`; formerly `ubuntu/microk8s`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Python** snap-packaged Kubernetes distribution (`snap/`, `microk8s-resources/`, `installer/`, `build-scripts/`, `upgrade-scripts/`, `scripts/`, `tests/`, `docs/`, `pyproject.toml`, `tox.ini`, `CONTRIBUTING.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MicroK8s** (`canonical/microk8s`, alias `ubuntu/microk8s`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `canonical/microk8s` | SPDX `Apache-2.0` | release `v1.37` | stars `9,396` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `microk8s` CLI packaged via `snap/` and `installer/` manages single-node and HA clusters. |
| **TUI** | None | Standard CLI commands and status summaries only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor plugin inside the repository. |
| **Web** | Partial | Optional dashboard addon enabled via CLI; docs hosted at `microk8s.io`. |
| **Mobile** | None | Edge/datacenter/workstation Kubernetes package only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,396` stars, `832` forks, and `126` open issues on `canonical/microk8s` (`master` branch).
* **Verified redirect alias:** `ubuntu/microk8s` redirects to `canonical/microk8s`.
* **Verified release cadence:** `v1.37` (`2026-12-15`), preceded by `v1.36` (`2026-05-25`) and `v1.35` (`2025-12-19`), pushed `2026-12-24`.
* **Packaging & tooling:** Root tracks `snap/`, `microk8s-resources/`, `installer/`, `upgrade-scripts/`, `pyproject.toml`, and `tox.ini`.

---

## Core Concepts and Technical Mechanisms

* **Single-package snap delivery (`snap/`, `build-scripts/`):** Bundles Kubernetes control plane, runtime, and core addons inside one self-contained snap artifact for Ubuntu/Linux.
* **Curated cluster resources (`microk8s-resources/`):** Ships manifests and scripts powering DNS, storage, ingress, and optional dashboard addons.
* **Cross-platform installer wrapper (`installer/`):** Provides Python installer tooling (`pyproject.toml`, `tox.ini`) for non-Linux workstation onboarding via VM backends.
* **In-place upgrade scripts (`upgrade-scripts/`):** Automates schema and service migrations cleanly across minor Kubernetes tracks (`v1.35` to `v1.37`).
* **Operational helper scripts (`scripts/`):** Implements CLI lifecycle commands, inspection checks, and HA cluster join workflows.
* **Integration test harness (`tests/`):** Validates snap builds, addons, and upgrades continuously in CI.
* **Upstream version alignment (`v1.37`, `v1.36`, `v1.35`):** Tracks Kubernetes minor releases on a predictable ~6-month cadence.
* **Redirect continuity (`ubuntu/microk8s`):** Preserves historical repo links cleanly under `canonical/microk8s`.
* **Documentation & contribution guides (`docs/`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`):** Standardizes onboarding under **`Apache-2.0`**.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer workstations lightweight without snap daemons or VM wrappers, and interacts with **`Apache-2.0`** `MicroK8s` strictly out-of-process for edge or Ubuntu-standardized Kubernetes clusters (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator (srx-policy)"] --> CLI["microk8s CLI (snap/ + scripts/, v1.37, Apache-2.0)"]
    CLI --> Res["microk8s-resources/ (Core Addons)"]
    CLI --> Upg["upgrade-scripts/"]
    CLI --> Node["Single-Node / HA Edge Cluster"]
    Sharbh["Sharbh / srx-vault"] --> Node
```

---

## Release Notes and Feature Evolution

* **`v1.37` (`2026-12-15`, pushed `2026-12-24`, `9,396` stars, `Apache-2.0`):** Latest minor release aligning with upstream Kubernetes `1.37`.
* **`v1.36` (`2026-05-25`) and `v1.35` (`2025-12-19`):** Steady ~6-month delivery cadence with `126` open issues.
* **Broad Ubuntu/edge footprint:** `832` forks reflect strong IoT, edge, and CI/developer adoption.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `snap/`, `microk8s-resources/`, `installer/`, `upgrade-scripts/`, `pyproject.toml`, and `tox.ini`.
* **Security scope:** Keep exported kubeconfigs strictly inside `srx-vault`, restrict `microk8s` host group membership (root-equivalent), and pin explicit snap channels rather than silent auto-refresh.
* **Keybindings:** None; headless CLI and snap service.

---

## Developer Workflow Analysis

1. **Pin snap channel explicitly:** Track a fixed `1.37/stable` track to avoid surprise major updates during active testing.
2. **Enable minimal addons:** Activate only needed `microk8s-resources/` modules to keep edge RAM lean.
3. **Vault exported kubeconfigs:** Store generated credentials strictly inside `srx-vault` and avoid committing them to Git.
4. **Gate cluster mutations:** Require explicit `srx-policy` approval before agent-driven `microk8s` operations.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,396` stars, `832` forks, and `126` open issues on `canonical/microk8s` (`Apache-2.0`).
* **Snap cold-start time and idle daemon RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **HA failover latency:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Snap auto-refresh surprise:** Default snap refresh behavior can restart or update components unexpectedly unless channels and holds are configured explicitly.
* **Privileged host group:** Adding users or agents to the `microk8s` group grants root-equivalent cluster/host authority.
* **Ubuntu/snap coupling:** Non-snap Linux distros and macOS/Windows workstations add friction compared to static single binaries like `k0s`.

---

## Architectural Trade-offs and Limitations

* **Turnkey snap + addons vs. static binary portability:** Fast setup on Ubuntu/edge hosts at the cost of snapd dependency.
* **Python installer/scripts vs. pure Go/Rust:** Simplifies distro glue while pulling Python tooling (`pyproject.toml`, `tox.ini`) into build workflows.
* **External `Interop` vs. embedded Rust:** Sharbh avoids snapd or VM wrappers inside workstation `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Popular **`Apache-2.0`** single-package K8s (`9,396` stars, `v1.37`). | Tied tightly to `snap/` on Linux hosts. |
| Rich `microk8s-resources/` addons + `upgrade-scripts/`. | Auto-refresh surprises and root-equivalent group permissions. |

| Opportunities | Threats |
| :--- | :--- |
| Strong edge/IoT and Ubuntu developer mindshare. | Static single binaries (`k0s`, `k3s`) avoid snapd friction. |
| Predictable 6-month Kubernetes alignment (`v1.35`–`v1.37`). | `ubuntu/microk8s` redirects must stay maintained across docs. |

* **Strategic takeaway:** Treat **`Apache-2.0`** `MicroK8s` as an optional external **`Interop`** target for Ubuntu/edge Kubernetes fleets while enforcing explicit channel pinning and `srx-vault` credential isolation.

---

## Competitive Positioning and TCO

| Dimension | MicroK8s (`v1.37`) | RKE2 (`v1.37.4+rke2r1`) | k0s (`v1.37.4+k0s.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** (docs `CC-BY-SA-4.0`) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Packaging | `snap/` + Python installer | Static Go + air-gap `bundle/` | Single Go binary | Pure Rust (`srxd`) |
| Target focus | Edge / Ubuntu / dev | Hardened enterprise | Minimal portable K8s | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; optional Canonical enterprise support sold separately.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge/IoT operator:** Wants single-command HA Kubernetes packaged cleanly on Ubuntu appliances.
* **Developer:** Wants quick local addons (`microk8s-resources/`) without stitching Helm charts manually.
* **Security engineer:** Needs strict snap-refresh holds, scoped RBAC, and isolated kubeconfigs.
* **Switching costs and lock-in:** Low — standard Kubernetes manifests move cleanly to `RKE2`, `k0s`, or `k3d`.

---

## STRIDE Threat Model

| Category | Risk in MicroK8s (`v1.37`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Exported kubeconfig stolen locally | Store kubeconfigs exclusively inside `srx-vault` |
| **Tampering** | Unpinned snap auto-refresh changes runtime | Pin explicit channel and verify in `srx-verify` |
| **Repudiation** | Unlogged addon enable/disable mutations | Record cluster changes inside `srx-verify` |
| **Information Disclosure** | Optional dashboard exposed publicly | Keep dashboard internal/VPN-only via `srx-policy` |
| **Denial of Service** | Heavy addon mix exhausts edge RAM | Limit enabled addons and enforce quotas |
| **Elevation of Privilege** | `microk8s` group exposed to coding agent | Keep agent sandboxes out of host admin groups |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unwanted snap refresh restarts node | High | Medium | Transient pod outage | Version check | Hold snap refresh and pin `1.37/stable` |
| `upgrade-scripts/` stalls on dirty state | Medium | Low | Control-plane halt | Pre-upgrade backup | Restore datastore snapshot cleanly |
| Non-Ubuntu host lacks snapd | Low | Medium | Install blocked | Pre-flight check | Use `k0s` or `k3d` on non-snap hosts |
| Dashboard addon exposed unauth | High | Low | Cluster takeover | Port scan | Disable addon or require SSO/port-forward |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Ubuntu developers, edge/IoT fleet operators, and SMB teams adopting lightweight HA Kubernetes. |
| **Positioning & Messaging** | Markets "a small, fast, single-package Kubernetes for datacenters and the edge" (`microk8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via Snap Store, `canonical/microk8s` (`9,396` stars), and `ubuntu/microk8s` redirect. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); commercial support bundled via Canonical Ubuntu Pro. |
| **Sales Motion & Adoption Loop** | Zero-effort `snap install` pulls Ubuntu users into edge production fleets. |
| **Ecosystem, Partnerships & Moats** | Canonical/Ubuntu default reach, curated addons, and predictable 6-month K8s parity. |
| **Retention, Expansion & Risks** | Edge convenience retains Ubuntu shops; snap skepticism drives others to `k3s`/`k0s`. |

### Sharbh Counter-GTM Playbook

* **Zero snapd coupling:** Keep Sharbh self-contained pure Rust with zero OS package-manager daemon dependency.
* **Vaulted kubeconfigs:** Isolate exported cluster tokens strictly inside `srx-vault`.
* **Pinned channel discipline:** Require explicit release tracking inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MicroK8s Effective Today

* Offers a widely adopted **`Apache-2.0`** single-package Kubernetes distribution (`9,396` stars, `832` forks, `v1.37`) with curated `microk8s-resources/` addons and `upgrade-scripts/`.

### 2. How Sharbh Outperforms or Uses It

* **External Ubuntu/edge `Interop`:** Keeps `srxd` snap-free while supporting safe remote interaction (`ADR-0008`).
* **Credential & channel hygiene:** Stores kubeconfigs inside `srx-vault` and tracks pinned versions in `srx-verify`.
* **Least-privilege gate:** Blocks coding agents from joining root-equivalent `microk8s` groups via `srx-policy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on OS-specific `snapd` daemons and silent auto-refreshes for core workflows.
* Granting root-equivalent local group membership to interactive tools or agents.
* Wrapping Python installer glue around core runtime packaging.

---

## Primary Sources

* [canonical/microk8s Repository (Apache-2.0)](https://github.com/canonical/microk8s)
* [MicroK8s Official Site](https://microk8s.io)
* [MicroK8s `v1.37` Release Notes](https://github.com/canonical/microk8s/releases/tag/v1.37)
* [MicroK8s `LICENSE` (Apache-2.0)](https://github.com/canonical/microk8s/blob/master/LICENSE)

---

## Cross-References

* [RKE2 Dossier](../rke2/README.md)
* [k0s Dossier](../k0s/README.md)
* [k3d Dossier](../k3d/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
