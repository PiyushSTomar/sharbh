# RKE2

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [rancher/rke2](https://github.com/rancher/rke2) *(`docs.rke2.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** security-hardened Kubernetes distribution (`pkg/`, `bundle/`, `charts/`, `channels.yaml`, `windows/`, `Dockerfile`, `Dockerfile.windows`, `install.sh`, `install.ps1`, `main.go`, `go.mod`, `go.sum`, `updatecli/`, `tests/`, `docs/`, `developer-docs/`, `mkdocs.yml`, `BUILDING.md`, `Vagrantfile`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RKE2** (`rancher/rke2`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rancher/rke2` | SPDX `Apache-2.0` | release `v1.37.4+rke2r1` | stars `2,442` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rke2` Go binary (`main.go`, `pkg/`) deploys CIS/FIPS-oriented Kubernetes servers and agents. |
| **TUI** | None | Headless cluster daemon and installer scripts only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor plugin inside the repository. |
| **Web** | None | Documentation hosted at `docs.rke2.io`; UI pairing lives in `Rancher`. |
| **Mobile** | None | Server/edge Kubernetes distribution only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,442` stars, `361` forks, and `78` open issues on `rancher/rke2` (`master` branch).
* **Verified release cadence:** `v1.37.4+rke2r1` (`2026-12-17`), pre-releases `v1.38.0-rc2+rke2r1` (`2026-12-21`) and `v1.38.0-rc1+rke2r1` (`2026-12-18`), and LTS track `v1.35.12+rke2r1` (`2026-12-17`).
* **Cross-OS packaging:** Root carries both `Dockerfile`/`install.sh` and `Dockerfile.windows`/`install.ps1` plus `windows/`.
* **Channel automation:** Tracks supported release channels inside `channels.yaml` with `updatecli/` bump automation.

---

## Core Concepts and Technical Mechanisms

* **Hardened Kubernetes distro (`main.go`, `pkg/`):** Packages upstream Kubernetes with security-focused defaults tuned for regulated government and enterprise clusters.
* **Air-gap bundle support (`bundle/`, `charts/`):** Ships bundled control-plane manifests and Helm charts designed for disconnected datacenter installs.
* **Release channel matrix (`channels.yaml`, `updatecli/`):** Automates tracking across `v1.35`, `v1.37`, and `v1.38-rc` release lines reliably.
* **Linux & Windows worker parity (`windows/`, `Dockerfile`, `Dockerfile.windows`):** Supports mixed-OS node pools with matching `install.sh` and `install.ps1` installers.
* **Automated test harness (`tests/`, `Vagrantfile`):** Validates multi-node bootstrap, upgrades, and security hardening inside reproducible VMs.
* **Developer & operator docs (`docs/`, `developer-docs/`, `mkdocs.yml`, `BUILDING.md`):** Publishes deep installation, upgrade, and compliance guides.
* **Go lint discipline (`.golangci.json`, `.codespellignore`, `go.mod`, `go.sum`):** Enforces code quality cleanly across `361` forks.
* **Open governance metadata (`CODEOWNERS`, `MAINTAINERS`, `LICENSE`):** Tracks SUSE/Rancher maintainership under verified **`Apache-2.0`** licensing.
* **Low backlog (`78` open issues):** Tight focus on packaging, hardening, and Kubernetes version alignment.
* **Why Sharbh uses it as Interop:** Sharbh runs locally without Kubernetes clusters, and targets **`Apache-2.0`** `RKE2` strictly out-of-process as a hardened cluster **`Interop`** backend for regulated enterprise deployments (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator (srx-policy)"] --> Inst["rke2 Binary + channels.yaml (v1.37.4+rke2r1, Apache-2.0)"]
    Inst --> Srv["Hardened Control Plane (pkg/ + charts/)"]
    Srv --> Lin["Linux Nodes (bundle/)"]
    Srv --> Win["Windows Nodes (windows/)"]
    Sharbh["Sharbh / srx-vault"] --> Srv
```

---

## Release Notes and Feature Evolution

* **`v1.37.4+rke2r1` (`2026-12-17`, pushed `2026-12-24`, `2,442` stars, `Apache-2.0`):** Active multi-branch maintenance alongside `v1.35.12+rke2r1` (`2026-12-17`).
* **`v1.38.0-rc2+rke2r1` (`2026-12-21`):** Fast alignment with upstream Kubernetes release candidates.
* **Automated dependency tracking (`updatecli/`):** Keeps bundled images and charts current across channels.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `channels.yaml`, `charts/`, `bundle/`, `install.sh`, `install.ps1`, `go.mod`, and `updatecli/`.
* **Security scope:** Never store RKE2 join tokens or kubeconfigs inside plain workspace configs; vault them strictly inside `srx-vault` and verify air-gap bundle checksums inside `srx-verify`.
* **Keybindings:** None; headless Kubernetes distribution daemon.

---

## Developer Workflow Analysis

1. **Pin release channel:** Select an explicit version from `channels.yaml` rather than floating `latest`.
2. **Verify bundle checksums:** Validate downloaded air-gap `bundle/` archives via `srx-verify` before node bootstrap.
3. **Vault join tokens:** Store cluster join tokens and admin kubeconfigs strictly inside `srx-vault`.
4. **Audit read-only:** Inspect workloads and Helm releases safely under `srx-policy` gates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,442` stars, `361` forks, and `78` open issues on `rancher/rke2` (`Apache-2.0`).
* **Control-plane memory footprint and bootstrap time:** `Unmeasured` inside the Sharbh benchmark harness.
* **CIS benchmark scan score:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Remote installer scripts (`install.sh` / `install.ps1`):** Piping remote bootstrap scripts directly to root shells skips offline signature verification unless checksums are pinned.
* **Cluster join-token sensitivity:** Leaking the shared node join token lets rogue nodes join or impersonate cluster membership.
* **Heavier footprint than `k3s`:** Security hardening and bundled components consume more RAM and disk than minimal edge `k3s` or `k0s`.

---

## Architectural Trade-offs and Limitations

* **Hardened enterprise defaults vs. minimal footprint:** Stronger out-of-the-box compliance posture beats `k3s` for regulated workloads, yet feels heavier for small edge nodes.
* **Air-gap `bundle/` convenience vs. upgrade size:** Simplifies disconnected installs at the cost of large release artifacts.
* **External `Interop` vs. embedded Rust:** Sharbh never bundles Kubernetes control planes inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Hardened **`Apache-2.0`** distro (`2,442` stars, `78` issues, `v1.37.4+rke2r1`). | Heavier RAM/disk footprint than minimal `k3s` or `k0s`. |
| Linux + Windows parity, air-gap `bundle/`, `channels.yaml`, `updatecli/`. | Curl-pipe installers require checksum pinning for strict trust. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for air-gapped and regulated enterprise deployments. | `Talos Linux` and `k0s` compete on immutable/minimal simplicity. |
| Fast `v1.38.0-rc2+rke2r1` tracking aligns cleanly with upstream K8s. | SUSE/Rancher vendor coupling can concern neutral buyers. |

* **Strategic takeaway:** Support **`Apache-2.0`** `RKE2` strictly as a hardened external **`Interop`** Kubernetes target for regulated teams while keeping join tokens and kubeconfigs inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | RKE2 (`v1.37.4+rke2r1`) | MicroK8s (`v1.37`) | k0s (`v1.37.4+k0s.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** (docs `CC-BY-SA-4.0`) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go | Python/snap + K8s | Go (single binary) | Pure Rust (`srxd`) |
| Windows worker support | Yes (`windows/`) | Limited | Limited | Cross-platform ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; optional enterprise support sold separately by SUSE/Rancher.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise platform engineer:** Wants hardened, repeatable Kubernetes clusters across both Linux and Windows nodes.
* **Air-gap operator:** Wants bundled offline manifests (`bundle/`, `charts/`) with explicit `channels.yaml` tracks.
* **Developer:** Wants consistent Kubernetes API parity matching production compliance defaults.
* **Switching costs and lock-in:** Low-to-medium — standard Kubernetes APIs keep workloads portable, while `RKE2`-specific install scripts and addons adapt per distro.

---

## STRIDE Threat Model

| Category | Risk in RKE2 (`v1.37.4+rke2r1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen join token lets rogue node enroll | Store join tokens strictly inside `srx-vault` |
| **Tampering** | Altered `install.sh` / air-gap bundle | Verify SHA-256 checksums inside `srx-verify` |
| **Repudiation** | Unrecorded channel upgrade or node join | Log upgrade versions & digests in `srx-verify` |
| **Information Disclosure** | Admin kubeconfig leaked in repo | Block kubeconfigs from Git; vault in `srx-vault` |
| **Denial of Service** | Channel auto-upgrade disrupts nodes | Pin explicit tags from `channels.yaml` |
| **Elevation of Privilege** | Privileged agent mutates cluster RBAC | Enforce read-only default via `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpinned channel upgrades break CRD | High | Low | Cluster disruption | Staging canary | Roll back to prior pinned `v1.35`/`v1.37` tag |
| Missing air-gap image in `bundle/` | Medium | Medium | Pod `ImagePullBackOff` | Pre-flight inspect | Mirror missing digest via `skopeo` |
| Join token exposed in cloud-init | High | Low | Rogue node risk | Secret scan | Rotate token immediately via `srx-vault` |
| Windows node skew lags Linux server | Medium | Low | Mixed-OS scheduling fault | Version matrix | Pin matching `v1.37.x+rke2r1` across OSes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Government, defense, financial, and enterprise teams deploying hardened on-prem or air-gapped Kubernetes. |
| **Positioning & Messaging** | Markets security-hardened Kubernetes ("Rancher's next-generation Kubernetes distribution") at `docs.rke2.io`. |
| **Distribution & Acquisition Channels** | Distributed via `rancher/rke2` (`2,442` stars), `install.sh`/`install.ps1`, air-gap `bundle/`, and Rancher UI. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); optional commercial SUSE/Rancher support contracts. |
| **Sales Motion & Adoption Loop** | Compliance-driven buyers adopt RKE2 natively alongside `Rancher` fleet management. |
| **Ecosystem, Partnerships & Moats** | Tight `Rancher` synergy, air-gap maturity, Linux+Windows parity, and `updatecli/` cadence. |
| **Retention, Expansion & Risks** | Compliance audit investment retains fleets; `Talos Linux` and `k0s` challenge on simplicity. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster burden:** Keep Sharbh pure Rust with zero required Kubernetes control plane.
* **Vaulted cluster credentials:** Store RKE2 join tokens and kubeconfigs strictly inside `srx-vault`.
* **Verified offline bundles:** Validate air-gap archive checksums and `skopeo` mirrors in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RKE2 Effective Today

* Delivers a disciplined **`Apache-2.0`** hardened Kubernetes distribution (`2,442` stars, `78` issues, `v1.37.4+rke2r1`) with `channels.yaml`, `bundle/`, `charts/`, `updatecli/`, and Linux/Windows parity.

### 2. How Sharbh Outperforms or Uses It

* **External enterprise `Interop`:** Keeps `srxd` cluster-free while interoperating cleanly with hardened RKE2 fleets (`ADR-0008`).
* **Strict secret & bundle hygiene:** Vaults join tokens in `srx-vault` and verifies offline digests inside `srx-verify`.
* **Policy-gated ops:** Enforces explicit human approval before mutating cluster state via `srx-policy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Piping unverified remote `install.sh`/`install.ps1` bootstrap scripts to root shells.
* Running heavyweight compliance clusters on developer laptops for local code tasks.
* Storing node join tokens or kubeconfigs in plaintext workspace files.

---

## Primary Sources

* [rancher/rke2 Repository (Apache-2.0)](https://github.com/rancher/rke2)
* [RKE2 Official Docs](https://docs.rke2.io/)
* [RKE2 `v1.37.4+rke2r1` Release Notes](https://github.com/rancher/rke2/releases/tag/v1.37.4%2Brke2r1)
* [RKE2 `LICENSE` (Apache-2.0)](https://github.com/rancher/rke2/blob/master/LICENSE)

---

## Cross-References

* [MicroK8s Dossier](../microk8s/README.md)
* [k0s Dossier](../k0s/README.md)
* [k3d Dossier](../k3d/README.md)
* [Rancher Dossier](../rancher/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
