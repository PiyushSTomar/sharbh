# Incus

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [lxc/incus](https://github.com/lxc/incus) *(`linuxcontainers.org/incus`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`COPYING` verified verbatim)
* **Language / Stack:** **Go** system container and virtual machine manager (`client/`, `cmd/`, `internal/`, `shared/`, `doc/`, `grafana/`, `po/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `shell.nix`, `staticcheck.conf`, `.golangci.yml`, `.goreleaser.yaml`, `.devcontainer/`, `AGENTS.md`, `COPYING`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Incus** (`lxc/incus`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lxc/incus` | SPDX `Apache-2.0` | release `v7.8.0` | stars `7,002` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `incus` CLI built from `cmd/` and `client/` manages system containers, VMs, networks, and storage pools. |
| **TUI** | Partial | Interactive console attach and tabular list views inside terminal sessions. |
| **Desktop GUI** | None | Core daemon ships CLI and REST API rather than a desktop app. |
| **IDE** | Partial | Ships `.devcontainer/`, `.vscode/`, and `AGENTS.md` contributor guidance. |
| **Web** | Partial | Exposes authenticated REST API consumed by external UIs plus `grafana/` dashboards. |
| **Mobile** | None | Linux host/cluster infrastructure daemon only. |
| **Tablet** | None | No native tablet client. |
| **TV** | None | No wallboard display surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,002` stars, `559` forks, and `40` open issues on `lxc/incus` (`main` branch).
* **Verified release cadence:** `v7.8.0` (`2026-12-18`), preceded by `v7.7.0` (`2026-11-27`) and `v7.6.0` (`2026-10-30`).
* **LTS track tags:** Active LTS tag lines such as `v6.0.7` and `v7.0.2` sit beside feature releases.
* **Go static hygiene:** Root enforces `.golangci.yml`, `staticcheck.conf`, `.goreleaser.yaml`, and `.oss-scanner`.

---

## Core Concepts and Technical Mechanisms

* **Unified system container & VM daemon (`cmd/`, `internal/`):** Orchestrates both lightweight Linux system containers and QEMU-backed VMs behind one Go REST daemon.
* **Go SDK & remote client (`client/`):** Provides a typed client library driving remote cluster operations over TLS-authenticated sockets.
* **Shared protocol primitives (`shared/`):** Centralizes API types, certificate helpers, and cross-component utilities cleanly.
* **Observability dashboards (`grafana/`):** Ships ready-to-import metrics dashboards for monitoring container and VM resource utilization.
* **Reproducible build & lint gates (`Makefile`, `shell.nix`, `staticcheck.conf`, `.golangci.yml`):** Standardizes builds, Nix shells, and strict Go static analysis.
* **Automated release pipeline (`.goreleaser.yaml`):** Produces multi-architecture binaries and signed distribution artifacts consistently.
* **Localization assets (`po/`):** Tracks community translations for CLI and error output strings.
* **Comprehensive verification suite (`test/`):** Exercises container lifecycle, storage, networking, and clustering workflows end to end.
* **Contributor and agent docs (`doc/`, `AGENTS.md`, `.devcontainer/`):** Documents REST endpoints, administration workflows, and AI-assisted development conventions.
* **Security posture files (`SECURITY.md`, `.oss-scanner`, `COPYING`):** Declares disclosure policy, automated scanner integration, and verified **`Apache-2.0`** licensing.
* **Why Sharbh uses it as Interop:** Sharbh keeps local agent isolation lightweight inside pure-Rust `srx-sandbox`, and invokes **`Apache-2.0`** `Incus` strictly out-of-process when operators manage system containers or VM labs on Linux (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> API["Incus Client SDK (client/, TLS)"]
    API --> Daemon["incusd Daemon (cmd/ + internal/, v7.8.0, Apache-2.0)"]
    Daemon --> CT["Linux System Containers"]
    Daemon --> VM["QEMU Virtual Machines"]
    Daemon --> Obs["Metrics (grafana/) + Storage/Net Pools"]
```

---

## Release Notes and Feature Evolution

* **`v7.8.0` (`2026-12-18`, pushed `2026-12-24`, `7,002` stars, `Apache-2.0`):** Latest monthly feature release with remarkably low `40` open issues.
* **`v7.7.0` (`2026-11-27`) and `v7.6.0` (`2026-10-30`):** Steady monthly delivery cadence backed by `v6.0.7` and `v7.0.2` LTS tags.
* **Tight quality gates:** Active `.oss-scanner`, `staticcheck.conf`, and `.golangci.yml` checks keep regressions low across `559` forks.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `go.mod`, `go.sum`, `Makefile`, `shell.nix`, `.golangci.yml`, `staticcheck.conf`, and `.goreleaser.yaml`.
* **Security scope:** Restrict access to the Incus Unix socket and TLS client certificates; store client keys strictly inside `srx-vault` and gate destructive cluster commands via `srx-policy`.
* **Keybindings:** None; headless daemon and CLI tool.

---

## Developer Workflow Analysis

1. **Keep local ADE native:** Run everyday coding agents inside pure-Rust `srx-sandbox` without installing a host hypervisor daemon.
2. **Connect to remote/lab Incus:** Authenticate `incus` CLI calls via `srx-vault` TLS certs when provisioning Linux system-container or VM testbeds.
3. **Inspect metrics:** Monitor guest CPU, RAM, and disk pressure using `grafana/` dashboards.
4. **Audit lifecycle receipts:** Log every VM/container creation and image fingerprint inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,002` stars, `559` forks, and `40` open issues on `lxc/incus` (`Apache-2.0`).
* **System-container vs. VM boot latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle daemon RSS (`incusd`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Privileged daemon exposure:** Granting unrestricted access to the `incus` admin group equates to host root access on Linux hosts.
* **TLS cert management:** Unprotected client keys for remote clusters create lateral-movement risk if left outside OS keychains.
* **Linux-only host requirement:** Requires Linux kernel primitives for `incusd`; macOS and Windows clients act only as remotes.

---

## Architectural Trade-offs and Limitations

* **Full OS system containers vs. OCI app containers:** Ideal for multi-process dev VMs and systemd environments, heavier than single-process OCI sandboxes.
* **Community governance vs. vendor backing:** Independent `linuxcontainers.org` stewardship avoids single-vendor lock-in (`40` open issues) while lacking massive enterprise sales armies.
* **External Go daemon vs. embedded Rust:** Sharbh avoids pulling Go/QEMU host dependencies into `srxd` and integrates strictly as **`Interop`**.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** Go daemon (`7,002` stars, `40` issues, `v7.8.0`). | Linux-only host daemon; admin socket equates to host root. |
| Unified system containers + VMs + LTS tracks (`v6.0.7`, `v7.0.2`). | No bundled native desktop GUI inside the core repo. |

| Opportunities | Threats |
| :--- | :--- |
| Strong open successor option for homelab and CI VM pools. | `KubeVirt` and `Harvester` dominate Kubernetes-native VM fleets. |
| Clean TLS client SDK (`client/`) fits agent lab automation well. | Misconfigured bridge/network ACLs can expose lab guests. |

* **Strategic takeaway:** Keep `srx-sandbox` native for local ADE work and integrate **`Apache-2.0`** `Incus` as a disciplined **`Interop`** backend for persistent Linux system-container and VM labs.

---

## Competitive Positioning and TCO

| Dimension | Incus (`v7.8.0`) | KubeVirt (`v1.10.0`) | Harvester (`v1.9.1`) | Sharbh Core (`srx-sandbox`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go | Go (K8s CRDs) | Go (K8s HCI) | Pure Rust (OS primitives) |
| Control plane | Standalone `incusd` | Kubernetes API | Kubernetes + Longhorn | Local `srxd` daemon |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund Linux host storage/RAM and TLS cert hygiene.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants clean **`Apache-2.0`** management of Linux system containers and VMs without heavy Kubernetes control planes.
* **Developer:** Wants persistent reproducible VM/container sandboxes managed through one `incus` CLI.
* **Security operator:** Needs TLS certificate isolation, scoped projects, and strict socket permissions.
* **Switching costs and lock-in:** Low — standard Linux images, **`Apache-2.0`** licensing, and REST APIs keep migration friction low.

---

## STRIDE Threat Model

| Category | Risk in Incus (`v7.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen remote TLS client certificate | Store client keys exclusively inside `srx-vault` |
| **Tampering** | Untrusted guest image modified pre-launch | Verify image fingerprints inside `srx-verify` |
| **Repudiation** | Unlogged instance deletes or exec calls | Record command receipts in `srx-verify` |
| **Information Disclosure** | Host disk shares expose `.ssh` or `.env` | Block sensitive mounts via `srx-policy` |
| **Denial of Service** | Runaway guest consumes host RAM/disk | Apply project quotas and limits in `srx-policy` |
| **Elevation of Privilege** | Privileged container escapes to host | Require unprivileged guests + fail-closed `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Admin group exposes root to agent | Critical | Low | Full host compromise | `srx-policy` audit | Isolate admin socket and restrict projects |
| Guest storage pool fills disk | High | Medium | Host I/O stall | `grafana/` metrics | Prune snapshots and enforce quotas |
| TLS client cert expires | Medium | Low | Remote lab unreachable | Pre-flight check | Rotate cert via `srx-vault` |
| Feature release introduces quirk | Low | Low | Lab script failure | CI test | Pin LTS line (`v6.0.7` / `v7.0.2`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux sysadmins, homelab operators, CI teams, and organizations migrating from vendor-controlled container managers. |
| **Positioning & Messaging** | Markets "Powerful system container and virtual machine manager" under neutral `linuxcontainers.org` governance. |
| **Distribution & Acquisition Channels** | Distributed via `lxc/incus` (`7,002` stars), distro packages, `.goreleaser.yaml`, and `linuxcontainers.org/incus`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Low-friction monthly releases (`v7.8.0`) and clean LTS tracks (`v6.0.7`, `v7.0.2`) drive community migrations. |
| **Ecosystem, Partnerships & Moats** | Neutral governance, tiny `40`-issue backlog, and unified container + VM experience. |
| **Retention, Expansion & Risks** | Simplicity beats full K8s stacks for small fleets; OCI/K8s tooling dominates cloud-native enterprise teams. |

### Sharbh Counter-GTM Playbook

* **Zero hypervisor bloat:** Keep Sharbh workstation core pure Rust inside `srxd` and `srx-sandbox`.
* **Vaulted lab automation:** Broker Incus remote TLS credentials strictly via `srx-vault` and gate destructive operations through `srx-policy`.
* **Verified guest provenance:** Log exact guest image digests and project profiles in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Incus Effective Today

* Provides an exceptionally clean **`Apache-2.0`** Go manager (`7,002` stars, `40` issues, `v7.8.0`) unifying Linux system containers, QEMU VMs, TLS client SDKs, and LTS tracks (`v6.0.7`, `v7.0.2`).

### 2. How Sharbh Outperforms or Uses It

* **External lab `Interop`:** Drives Incus out-of-process for persistent Linux VM/container testbeds without adding Go/QEMU dependencies to Sharbh core (`ADR-0008`).
* **Policy-gated socket safety:** Blocks unprivileged agents from touching root-equivalent admin sockets directly via `srx-policy`.
* **Vaulted TLS auth:** Stores client certificates inside `srx-vault` and logs lab receipts in `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing a root-equivalent local admin socket inside agent execution contexts.
* Requiring a Linux host kernel daemon for everyday local workstation isolation.
* Splitting CLI management from receipt-backed audit trails.

---

## Primary Sources

* [lxc/incus Repository (Apache-2.0)](https://github.com/lxc/incus)
* [Incus Official Site](https://linuxcontainers.org/incus)
* [Incus `v7.8.0` Release Notes](https://github.com/lxc/incus/releases/tag/v7.8.0)
* [Incus `COPYING` (Apache-2.0)](https://github.com/lxc/incus/blob/main/COPYING)

---

## Cross-References

* [Harvester Dossier](../harvester/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [Kata Containers Dossier](../kata-containers/README.md)
* [Portainer Dossier](../portainer/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
