# OpenEBS

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [openebs/openebs](https://github.com/openebs/openebs) *(`openebs.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE.md` verified)
* **Language / Stack:** **Rust + Helm/YAML** container-native Kubernetes storage platform (`mayastor/`, `charts/`, `designs/`, `openebs-upgrade/`, `plugin/`, `nix/`, `scripts/`, `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `.krew.yaml`, `default.nix`, `shell.nix`, `GOVERNANCE.md`, `SECURITY.md`, `SECURITY_CONTACTS.md`, `NOTICE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenEBS** (`openebs/openebs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openebs/openebs` | SPDX `Apache-2.0` | release `v4.6.2` | stars `9,867` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rust `kubectl` plugin (`.krew.yaml`, `plugin/`) and `openebs-upgrade/` CLI utilities. |
| **TUI** | None | CLI commands, Helm charts, and Kubernetes CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor plugin inside the primary repository. |
| **Web** | None | Documentation site at `openebs.io`; no bundled web UI. |
| **Mobile** | None | Kubernetes cluster storage substrate only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,867` stars, `989` forks, and `35` open issues on `openebs/openebs` (`develop` branch).
* **Verified release cadence:** `v4.6.2` (`2026-10-07`), preceded by `v4.6.1` (`2026-09-10`) and `v4.6.0` (`2026-08-26`), pushed `2026-12-26`.
* **Rust workspace hygiene:** Root tracks `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `default.nix`, `shell.nix`, and `nix/`.
* **Storage plugin & security files:** Ships `.krew.yaml`, `SECURITY.md`, `SECURITY_CONTACTS.md`, `GOVERNANCE.md`, and `NOTICE.md`.

---

## Core Concepts and Technical Mechanisms

* **Mayastor NVMe-oF engine (`mayastor/`):** Anchors high-performance replicated block storage designed for stateful Kubernetes workloads.
* **Rust workspace (`Cargo.toml`, `Cargo.lock`, `clippy.toml`):** Builds the `kubectl` plugin and upgrade tooling in memory-safe Rust with strict lint checks.
* **Umbrella Helm charts (`charts/`):** Unifies local PV and replicated storage engine deployments behind versioned charts (`v4.6.2`).
* **Upgrade orchestration (`openebs-upgrade/`):** Automates safe schema and control-plane transitions across `v4.x` releases.
* **Kubectl plugin (`plugin/`, `.krew.yaml`):** Exposes operational diagnostics and pool inspection directly through `kubectl` Krew.
* **Architecture design docs (`designs/`):** Records technical RFCs and storage engine trade-offs inside the repository.
* **Reproducible Nix builds (`nix/`, `default.nix`, `shell.nix`):** Pins developer and CI toolchains reproducibly without host drift.
* **Pre-commit & hygiene gates (`.pre-commit-config.yaml`, `.codespell-ignores.txt`, `commitlint.config.js`):** Enforces formatting, spelling, and conventional commit discipline.
* **Security governance (`SECURITY.md`, `SECURITY_CONTACTS.md`, `GOVERNANCE.md`, `NOTICE.md`):** Publishes transparent CNCF disclosure contacts and attribution notices.
* **Why Sharbh uses it as Interop:** Sharbh keeps local workstation state in lightweight local files and Git worktrees, and integrates **`Apache-2.0`** `OpenEBS` strictly out-of-process as a Kubernetes storage **`Interop`** target when deploying stateful workloads (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Stateful Kubernetes Pods"] --> PVC["StorageClass / PVC + charts/ (v4.6.2, Apache-2.0)"]
    PVC --> Engine["OpenEBS Engines (mayastor/ + Local PV)"]
    Op["Operator (srx-policy)"] --> CLI["kubectl Plugin (.krew.yaml, Rust Cargo.toml)"]
    CLI --> Upg["openebs-upgrade/"]
    CLI --> Engine
```

---

## Release Notes and Feature Evolution

* **`v4.6.2` (`2026-10-07`, pushed `2026-12-26`, `9,867` stars, `Apache-2.0`):** Active maintenance across `v4.6.2`, `v4.6.1` (`2026-09-10`), and `v4.6.0` (`2026-08-26`).
* **Very low open backlog (`35` open issues, `989` forks):** Reflects tight umbrella-repo triage across `mayastor/` and `charts/`.
* **Rust-centric tooling shift:** Root `Cargo.toml`, `Cargo.lock`, and `clippy.toml` keep CLI and upgrade tooling cleanly aligned with Rust quality standards.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `charts/`, `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `.krew.yaml`, `default.nix`, `shell.nix`, and `nix/`.
* **Security scope:** Never grant autonomous agents raw block-device or PVC-delete privileges on production clusters; keep kubeconfigs in `srx-vault` and enforce confirmation via `srx-policy`.
* **Keybindings:** None; Kubernetes storage operator and `kubectl` plugin.

---

## Developer Workflow Analysis

1. **Inspect storage pools read-only:** Query pool health via the Rust `kubectl` plugin (`.krew.yaml`) using scoped creds in `srx-vault`.
2. **Validate Helm upgrades in staging:** Test `charts/` and `openebs-upgrade/` inside non-production clusters before touching live PVCs.
3. **Track `v4.6.x` digests:** Pin chart and image digests inside GitOps manifests checked by `srx-verify`.
4. **Keep ADE local:** Never install Kubernetes storage daemons on developer laptops solely to run Sharbh.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,867` stars, `989` forks, and `35` open issues on `openebs/openebs` (`Apache-2.0`).
* **Mayastor NVMe-oF IOPS and replication latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle node daemon RSS and hugepages usage:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY_CONTACTS.md`, and NVD for current CVEs (no CVEs invented).
* **Node storage privilege:** Container-native storage engines require privileged node access, hugepages, and direct disk attachment — elevating host blast radius if compromised.
* **Irreversible data-loss risk:** Destructive PVC or pool-delete commands risk permanent state loss without verified backups.
* **Hardware tuning overhead:** Replicated `mayastor/` NVMe-oF deployments demand dedicated CPU cores, hugepages, and fast node networking compared to simple local PV.

---

## Architectural Trade-offs and Limitations

* **NVMe-oF performance (`mayastor/`) vs. hardware demands:** Delivers low-latency replicated storage at the cost of dedicated hugepages and CPU cores on worker nodes.
* **Umbrella repo (`35` issues) vs. submodule complexity:** Keeps top-level triage crisp while spreading deep engine implementation across `mayastor/` submodules (`.gitmodules`).
* **Out-of-process `Interop` vs. embedded Rust:** Even though OpenEBS uses Rust (`Cargo.toml`), Sharbh keeps zero Kubernetes storage crates inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong **`Apache-2.0`** CNCF adoption (`9,867` stars, `35` issues, `v4.6.2`). | `mayastor/` demands hugepages, pinned CPUs, and fast networking. |
| Clean Rust CLI (`Cargo.toml`, `clippy.toml`, `.krew.yaml`) + Nix shells. | Destructive storage ops risk permanent stateful data loss. |

| Opportunities | Threats |
| :--- | :--- |
| High-performance storage backend for self-hosted CI and AI data pods. | `Rook`/`Ceph` and `Longhorn` compete tightly across K8s fleets. |
| Clean Rust tooling aligns nicely with Sharbh engineering norms. | Umbrella `.gitmodules` structure can obscure submodule CVE lag. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OpenEBS` strictly as a Kubernetes stateful-storage **`Interop`** option while protecting cluster PVCs with `srx-policy` and `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | OpenEBS (`v4.6.2`) | Longhorn (`longhorn`) | Rook (`rook`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`mayastor/`) + Helm | Go + engine | Go (Ceph operator) | Pure Rust (local FS/Git) |
| Data plane | Local PV + NVMe-oF | Replicated block | Ceph cluster | Local repo/worktree |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund worker-node NVMe disks, hugepages, CPU pinning, and backup storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants container-native local PV and replicated NVMe-oF storage managed via GitOps Helm `charts/`.
* **Database operator:** Wants low-latency persistent volumes for stateful Kubernetes databases without proprietary SAN lock-in.
* **Security engineer:** Needs strict RBAC guards preventing agents from deleting PVCs or modifying raw disk pools.
* **Switching costs and lock-in:** Medium — standard Kubernetes PVCs migrate via backup/restore, while replicated pool layouts require planned cutovers.

---

## STRIDE Threat Model

| Category | Risk in OpenEBS (`v4.6.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue node joins storage mesh | Enforce node mTLS and pin cluster creds in `srx-vault` |
| **Tampering** | Unauthorized chart or pool edit | Commit `charts/` in Git and verify via `srx-verify` |
| **Repudiation** | Unlogged PVC resize or deletion | Record destructive storage actions in `srx-verify` |
| **Information Disclosure** | Unencrypted volume data on disk | Enforce storage-class encryption and tight RBAC |
| **Denial of Service** | Disk pool exhaustion stalls pods | Monitor capacity alerts; block runaway writes |
| **Elevation of Privilege** | Privileged storage pod escapes host | Forbid agents from mutating storage daemon specs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental PVC/pool deletion | Critical | Low | Permanent data loss | `srx-policy` gate | Restore immediately from verified off-cluster backup |
| Hugepages misconfigured on node | Medium | Medium | `mayastor/` pod crashloop | Pod event log | Reserve hugepages cleanly per node spec |
| Umbrella vs. submodule version mismatch | Medium | Low | Failed upgrade | `openebs-upgrade/` check | Pin matching `v4.6.x` chart + image digests |
| Pool runs out of raw disk | High | Medium | Write stalls across PVCs | Capacity telemetry | Expand pool or prune unused snapshots |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams running stateful databases, queues, or AI data pipelines on bare metal or cloud VMs. |
| **Positioning & Messaging** | Markets "Open Source Container Native Storage platform for Stateful Persistent Applications on Kubernetes" (`openebs.io`). |
| **Distribution & Acquisition Channels** | Distributed via `openebs/openebs` (`9,867` stars), Helm `charts/`, and `.krew.yaml` `kubectl` plugin. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-friction Local PV installs onboard teams rapidly, expanding to `mayastor/` for replicated performance. |
| **Ecosystem, Partnerships & Moats** | CNCF status, Rust NVMe-oF data plane, and low `35`-issue umbrella maintenance. |
| **Retention, Expansion & Risks** | Stateful data gravity retains adopters; `Rook`/`Ceph` and `Longhorn` compete closely. |

### Sharbh Counter-GTM Playbook

* **Zero local storage daemons:** Keep Sharbh desktop/CLI state simple on native local filesystems and Git worktrees.
* **Read-only inspection default:** Expose `OpenEBS` pool diagnostics through `srx-vault` creds while blocking destructive PVC calls via `srx-policy`.
* **Verified upgrade discipline:** Pin `charts/` and `openebs-upgrade/` versions cleanly inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenEBS Effective Today

* Delivers a leading **`Apache-2.0`** CNCF storage platform (`9,867` stars, `35` issues, `v4.6.2`) combining `mayastor/` NVMe-oF performance, umbrella `charts/`, `openebs-upgrade/`, and clean Rust CLI tooling (`Cargo.toml`, `clippy.toml`, `.krew.yaml`).

### 2. How Sharbh Outperforms or Uses It

* **External stateful-storage `Interop`:** Keeps `srxd` free of Kubernetes storage dependencies while allowing operators to inspect pools safely (`ADR-0008`).
* **Destructive-action protection:** Blocks agents from executing PVC or pool deletions via fail-closed `srx-policy`.
* **Vaulted creds & upgrade receipts:** Stores kubeconfigs in `srx-vault` and logs chart digests in `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring hugepages, pinned CPUs, or privileged storage pods for local developer tooling.
* Allowing unguarded agent access to destructive storage-management APIs.
* Tracking complex `.gitmodules` engine states without unified digest receipts.

---

## Primary Sources

* [openebs/openebs Repository (Apache-2.0)](https://github.com/openebs/openebs)
* [OpenEBS Official Site](https://openebs.io)
* [OpenEBS `v4.6.2` Release Notes](https://github.com/openebs/openebs/releases/tag/v4.6.2)
* [OpenEBS `LICENSE` (Apache-2.0)](https://github.com/openebs/openebs/blob/develop/LICENSE)

---

## Cross-References

* [Longhorn Dossier](../longhorn/README.md)
* [Rook Dossier](../rook/README.md)
* [Harvester Dossier](../harvester/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
