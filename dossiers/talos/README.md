# Talos Linux

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [siderolabs/talos](https://github.com/siderolabs/talos) *(`siderolabs.com/talos-linux`)*
* **Access & License:** Open-source copyleft, **`MPL-2.0`** (`LICENSE`; external OS only, zero linked code)
* **Language / Stack:** **Go** (`go 1.27.0` in `go.mod`; built with `go 1.27.5` in `v1.15.0`) immutable API-driven Linux OS for Kubernetes (`.github/`, `api/`, `cmd/`, `hack/`, `internal/`, `pkg/`, `tools/`, `website/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Talos Linux** (`siderolabs/talos`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `siderolabs/talos` | SPDX `MPL-2.0` | release `v1.15.0` | stars `11,780` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `talosctl` gRPC API client and immutable OS control plane (`cmd/`, `api/`, `pkg/machinery/`). No SSH or shell. |
| **TUI** | Partial | `talosctl dashboard` terminal dashboard for live node status. |
| **Desktop GUI** | None | Headless API-driven operating system. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web UI inside the OS image. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `talos-systems/talos` redirects on GitHub to `siderolabs/talos`.
* **`MPL-2.0` external boundary:** Ships under `MPL-2.0` (`LICENSE`); Sharbh never links or embeds Talos source and targets it strictly as an external host OS.
* **CRI waits for TPM lock (`v1.15.0`):** Starts `containerd`/kubelet/pods only after `PCR 11` extends with `start-the-world` once `STATE`, `EPHEMERAL`, and TPM volumes are ready.
* **December `2026` advisory wave:** Six Medium advisories hit `2026-12-10` through `2026-12-23`, covering `os:reader` secret leaks, TPM unsealing races, offline `STATE` tampering, and maintenance-mode access.

---

## Core Concepts and Technical Mechanisms

* **Immutable API-driven OS (`api/`, `pkg/`):** Eliminates SSH, shell access, and mutable package managers; every mutation flows through mTLS gRPC (`talosctl`).
* **Nested machinery module (`go.mod`):** Exposes `github.com/siderolabs/talos/pkg/machinery` via local replace alongside custom forks (`siderolabs/ethtool`, `siderolabs/wgctrl-go`, `smira/siv-go`).
* **`v1.15.0` component stack (`2026-12-23`):** Bundles Linux `7.3.10`, Kubernetes `1.38.0`, containerd `2.3.9`, runc `1.6.1`, CoreDNS `1.15.0`, systemd-udevd `262`, etcd `3.7.5`, Flannel `0.29.0`, Kube-network-policies `1.1.3`, and CNI plugins `1.10.0`.
* **TPM `PCR 11` startup gate (`v1.15.0`):** Delays CRI and kubelet launch until TPM locks (`start-the-world`), closing workload unsealing windows.
* **Extra-manifest URL secret leak (`GHSA-3w6x-qqr2-7jqq`, `2026-12-23`):** Medium advisory reports `os:reader` clients could read credentials embedded in extra manifest URLs.
* **TPM unsealing race (`GHSA-89j5-9q59-6756`, `GHSA-2mxh-c9mh-w786`):** Medium `2026-12-18` and `2026-12-23` advisories let workloads unseal TPM-sealed disk encryption keys if a volume is not ready.
* **Maintenance-mode IPv6 access (`GHSA-xh6m-8rrq-vf9m`, `2026-12-10`):** Medium advisory reports maintenance mode granted admin access to clients using a SideroLink-like IPv6 address.
* **Registry TLS key leak (`GHSA-4mmx-xqw3-3368`, `2026-12-10`):** Medium advisory warns `os:reader` read registry TLS client keys and kubelet credential provider files in `v1.15.0` pre-releases.
* **Offline `STATE` tampering bypass (`2026-12`):** Medium advisory covers offline tampering against encrypted `STATE` partitions bypassing Talos disk encryption.
* **Active prerelease track:** `v1.16.0-alpha.0` (`2026-12-24`) followed `v1.15.0` (`2026-12-23`) by one day.
* **Why Sharbh uses it as Interop:** Sharbh keeps `MPL-2.0` OS trees completely separate, targeting external Talos clusters via Kubernetes APIs while auditing `os:reader` scopes and TPM lock state inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    TC["talosctl (mTLS gRPC)"] --> Talos["Talos v1.15.0 (MPL-2.0 External OS)"]
    Talos --> TPM["TPM PCR 11 Lock Gate"]
    TPM --> K8s["K8s 1.38.0 + containerd 2.3.9"]
    Talos --> Srx["Sharbh srx-verify OS and RBAC Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.15.0` (`2026-12-23`, pushed `2026-12-25`, `11,780` stars, `MPL-2.0`):** Built with Go `1.27.5`. Shipped Linux `7.3.10`, Kubernetes `1.38.0`, containerd `2.3.9`, runc `1.6.1`, CoreDNS `1.15.0`, etcd `3.7.5`, Flannel `0.29.0`, and TPM `PCR 11` CRI lock gate.
* **Next alpha:** `v1.16.0-alpha.0` (`2026-12-24`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/siderolabs/talos`, `go 1.27.0`, `pkg/machinery`, `LICENSE` (`MPL-2.0`).
* **Repository layout:** `api/`, `cmd/`, `hack/`, `internal/`, `pkg/`, `tools/`, `website/`.
* **Configuration surface:** Declarative machineconfig YAML (`talosctl apply-config`), `os:reader` vs. `os:admin` RBAC roles, TPM disk encryption rules, and extra manifest URLs.
* **Keybindings:** `talosctl dashboard` terminal view only.

---

## Developer Workflow Analysis

1. **Pin `v1.15.0+` (avoid pre-releases):** Close `GHSA-4mmx-xqw3-3368`, `GHSA-xh6m-8rrq-vf9m`, and TPM unsealing gaps (`GHSA-89j5-9q59-6756`).
2. **Keep secrets out of extra manifest URLs:** Mitigate `GHSA-3w6x-qqr2-7jqq` exposure to `os:reader` roles.
3. **Verify `STATE` volume encryption integrity:** Guard nodes against offline tampering in edge sites.
4. **Target Kubernetes externally from Sharbh:** Never link `MPL-2.0` Talos code into `Apache-2.0` Sharbh crates (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,780` stars on `siderolabs/talos` (`MPL-2.0`), release `v1.15.0`.
* **Boot-to-Ready latency and OS RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-3w6x-qqr2-7jqq` (Medium, `2026-12-23`):** `os:reader` clients can read credentials embedded in extra manifest URLs.
* **`GHSA-89j5-9q59-6756` (Medium, `2026-12-23`):** TPM-sealed disk encryption keys unsealable by workloads while TPM volume is not ready.
* **`GHSA-2mxh-c9mh-w786` (Medium, `2026-12-18`):** TPM-sealed keys unsealable after boot if any volume fails ready.
* **`GHSA-xh6m-8rrq-vf9m` (Medium, `2026-12-10`):** Maintenance mode grants admin access via SideroLink-like IPv6 address.
* **`GHSA-4mmx-xqw3-3368` (Medium, `2026-12-10`):** `os:reader` reads registry TLS client key and kubelet credential provider files in `v1.15.0` pre-releases.
* **Offline `STATE` tampering (`2026-12`, Medium):** Tampering with encrypted `STATE` partition can bypass disk encryption.
* **User pain points:** No SSH complicates emergency debugging, `MPL-2.0` excludes direct code reuse, and December `2026` TPM/RBAC advisories require fast upgrades.

---

## Architectural Trade-offs and Limitations

* **Immutable SSH-free OS vs. debugging friction and `MPL-2.0` boundary:** Slashes traditional Linux attack surface dramatically, yet forces mTLS API workflows for troubleshooting and keeps code outside Sharbh's `Apache-2.0` allowlist (`MPL-2.0` external target only).
* **Zero linked code:** Sharbh interacts exclusively with standard Kubernetes endpoints on top of Talos.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Minimal, immutable Kubernetes OS (`11,780` stars, `v1.15.0`) with zero SSH/shell and K8s `1.38.0`. | Six Medium `2026-12` advisories across TPM sealing, `os:reader` leaks, and maintenance mode. |
| Fast TPM `PCR 11` lock gate and curated Go `1.27.5` / Linux `7.3.10` component matrix. | **`MPL-2.0`** excludes direct source linkage; no SSH complicates incident triage. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs smoothly with [Cluster API](../cluster-api/README.md) and [KubeVirt](../kubevirt/README.md) fleets. | Immutable OS peers or minimal cloud nodes reduce custom OS maintenance. |
| Declarative machineconfigs match GitOps cluster audits closely. | Frequent pre-release and TPM edge-case advisories require disciplined patch ops. |

* **Strategic takeaway:** Model Talos strictly as external `MPL-2.0` `Interop` (zero linked code), auditing `os:reader` RBAC and TPM readiness inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Talos Linux (`v1.15.0`) | k0s (`v1.37.4+k0s.0`) | k3s (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MPL-2.0` (external OS) | `Apache-2.0` code | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Layer | Full immutable Linux OS | Single-binary K8s distro | Single-binary K8s distro | Pure-Rust ADE daemon |
| SSH / shell | Removed | Host OS dependent | Host OS dependent | N/A |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; immutable image pipelines reduce drift costs while `talosctl` training replaces SSH habits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bare-metal/edge operator:** Wants SSH-free immutable Kubernetes nodes upgraded atomically via API.
* **Security engineer:** Wants TPM `PCR 11` boot sealing (`v1.15.0`) and strict `os:reader` isolation (`GHSA-3w6x-qqr2-7jqq`).
* **Platform team:** Wants deterministic [Cluster API](../cluster-api/README.md) provisioning across edge sites.
* **Switching costs and lock-in:** Low for standard Kubernetes workloads, high for bare-metal OS machineconfigs and custom extensions; TPM/debugging friction can push small teams toward [k3s](../k3s/README.md) or [k0s](../k0s/README.md).

---

## STRIDE Threat Model

| Category | Risk in Talos Linux (`v1.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | SideroLink-like IPv6 maintenance access | Restrict maintenance network + pin `v1.15.0+` |
| **Tampering** | Offline encrypted `STATE` bypass | Enforce physical/attestation checks |
| **Repudiation** | Unaudited `talosctl` mutations | Manage machineconfigs via signed GitOps |
| **Information Disclosure** | `os:reader` leaks URL/TLS secrets | Strip creds from URLs; lock `os:reader` |
| **Denial of Service** | Volume init failure opens TPM window | Use `PCR 11` lock gate (`v1.15.0+`) |
| **Elevation of Privilege** | Premature TPM key unseal by workload | Pin `v1.15.0+` (`GHSA-89j5-9q59-6756`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TPM key unseal before ready (`GHSA-89j5-9q59-6756`) | High | Low | Disk key exposure to workload | Version + boot check | Upgrade to `v1.15.0+` (`PCR 11` gate) |
| `os:reader` secret leak (`GHSA-3w6x-qqr2-7jqq`) | Medium | Medium | Credential disclosure | Machineconfig URL audit | Move creds out of URLs; rotate |
| Maintenance IPv6 admin exposure | Medium | Low | Unauth node takeover in maint | Network audit | Patch past `2026-12-10` |
| Lost emergency debug path (no SSH) | Low | Medium | Slower node triage | Operator drill | Use `talosctl` console/support bundles |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Bare-metal, edge, and security-strict Kubernetes teams replacing mutable Linux node OSes. |
| **Positioning & Messaging** | Markets "secure, immutable, minimal OS for Kubernetes" (`siderolabs.com/talos-linux`, `v1.15.0`). |
| **Distribution & Acquisition Channels** | Distributed via `siderolabs/talos` (`11,780` stars), Image Factory, and [Cluster API](../cluster-api/README.md). |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` OS (`$0`); Sidero Labs sells Omni SaaS/enterprise (`Undisclosed` ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption converting into Omni fleet management subscriptions. |
| **Ecosystem, Partnerships & Moats** | Strong API-only brand, curated K8s `1.38.0` stack, and [Cluster API](../cluster-api/README.md) integration. |
| **Retention, Expansion & Risks** | Fleet machineconfig standardization retains users; `2026-12` advisories require active patch trust. |

### Sharbh Counter-GTM Playbook

* **External OS target only:** Zero `MPL-2.0` linkage or embedded Talos code inside Sharbh (`srx-policy`, `srxd`, `ADR-0008`).
* **URL-secret hygiene rule:** Never place bearer tokens or passwords inside manifest/config URLs (`GHSA-3w6x-qqr2-7jqq`).
* **Fail-closed startup gate:** Mirror `v1.15.0`'s `PCR 11` lesson — never start workloads before security sealing completes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Talos Linux Effective Today

* Ships an SSH-free, API-driven immutable OS (`11,780` stars, `v1.15.0`) integrating Linux `7.3.10`, K8s `1.38.0`, and TPM `PCR 11` locks.

### 2. How Sharbh Outperforms or Uses It

* **Read-only cluster posture:** Audits external Talos `os:reader` configs and URL secrets inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Fail-closed secret gating:** Never exposes encryption keys while dependent volumes remain unready (`GHSA-89j5-9q59-6756`).
* **Pure `Apache-2.0` core:** Keeps `MPL-2.0` code strictly outside Sharbh builds.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing open on secret/TPM locks when a storage volume fails readiness (`GHSA-2mxh-c9mh-w786`).
* Exposing embedded URL credentials to read-only inspection roles (`GHSA-3w6x-qqr2-7jqq`).
* Granting maintenance admin access based on spoofable IPv6 address prefixes (`GHSA-xh6m-8rrq-vf9m`).

---

## Primary Sources

* [siderolabs/talos Repository (MPL-2.0)](https://github.com/siderolabs/talos)
* [Talos Linux Official Page](https://siderolabs.com/talos-linux)
* [Talos `v1.15.0` Release Notes](https://github.com/siderolabs/talos/releases/tag/v1.15.0)
* [GHSA-3w6x-qqr2-7jqq (`os:reader` URL Creds)](https://github.com/siderolabs/talos/security/advisories/GHSA-3w6x-qqr2-7jqq)
* [GHSA-89j5-9q59-6756 (TPM Key Unseal Race)](https://github.com/siderolabs/talos/security/advisories/GHSA-89j5-9q59-6756)
* [GHSA-2mxh-c9mh-w786 (TPM Boot Unseal)](https://github.com/siderolabs/talos/security/advisories/GHSA-2mxh-c9mh-w786)
* [GHSA-xh6m-8rrq-vf9m (Maintenance IPv6 Access)](https://github.com/siderolabs/talos/security/advisories/GHSA-xh6m-8rrq-vf9m)
* [GHSA-4mmx-xqw3-3368 (Pre-release TLS Key Leak)](https://github.com/siderolabs/talos/security/advisories/GHSA-4mmx-xqw3-3368)

---

## Cross-References

* [k0s Dossier](../k0s/README.md)
* [k3s Dossier](../k3s/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [Velero Dossier](../velero/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
