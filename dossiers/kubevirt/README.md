# KubeVirt

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [kubevirt/kubevirt](https://github.com/kubevirt/kubevirt) *(`kubevirt.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`) Kubernetes virtualization API and VM runtime (`.github/`, `api/`, `assets/`, `automation/`, `bazel/`, `cmd/`, `containerimages/`, `docs/`, `examples/`, `hack/`, `images/`, `kubevirtci/`, `manifests/`, `pkg/`, `rpm/`, `staging/`, `tests/`, `tools/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeVirt** (`kubevirt/kubevirt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubevirt/kubevirt` | SPDX `Apache-2.0` | release `v1.10.0` | stars `7,315` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `virtctl` operator CLI, `virt-api`, `virt-controller`, `virt-handler`, and `virt-launcher` binaries (`cmd/`). |
| **TUI** | None | No built-in terminal UI; SSH or serial console attaches through `virtctl`. |
| **Desktop GUI** | None | Headless Kubernetes virtualization runtime; VNC connects via external clients. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No standalone OSS web UI in this repository. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Server-side apply mandate (`v1.10.0`, `#19980`):** `kubevirts.kubevirt.io` CRD exceeds the `256 KiB` client-side annotation limit; install `kubevirt-operator.yaml` with `kubectl apply --server-side` or `kubectl create`.
* **Signed release tag:** Upstream signs git tags and instructs operators to verify with `git tag -v v1.10.0`.
* **Quay container registry:** Pre-built container images ship under `quay.io/kubevirt/`.
* **IOMMU `ssidsize` fix (`#19862`):** Bumps `libvirtxml` to `v1.12007.0` so Grace `smmuv3` VMIs receive `ssidsize`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes VM CRDs (`api/`, `staging/`):** Models virtual machines as `VirtualMachine`, `VirtualMachineInstance`, and `VirtualMachineInstanceMigration` custom resources.
* **Control-plane split (`cmd/`, `pkg/`):** Separates API validation (`virt-api`), reconciliation (`virt-controller`), node daemon (`virt-handler`), and per-VM pod (`virt-launcher`).
* **Server-side apply requirement (`v1.10.0`, `#19980`):** `kubevirts.kubevirt.io` CRD surpasses `256 KiB`, breaking standard client-side `kubectl apply -f kubevirt-operator.yaml`.
* **Libvirt XML generation (`#19862`):** Uses `libvirtxml` `v1.12007.0` to configure QEMU/KVM devices and `smmuv3` IOMMU `ssidsize`.
* **eBPF and CNI integration (`go.mod`):** Pulls `cilium/ebpf` (`v0.17.3`) and `containernetworking/cni` (`v1.3.0`) plus `containernetworking/plugins` (`v1.7.1`) on `go 1.27.0`.
* **CEL admission validation (`go.mod`):** Pulls `google/cel-go` (`v0.29.2`) alongside `go-openapi/validate` (`v0.24.0`).
* **Build and test harness (`bazel/`, `kubevirtci/`):** Uses Bazel builds, `rpm/` packaging, and nested VM CI clusters under `kubevirtci/`.
* **Aggregation layer auth bypass (`CVE-2025-64432`, `GHSA-38jw-g2qx-4286`):** Medium-severity `2025-11-06` advisory reports authentication bypass in the Kubernetes aggregation layer.
* **Arbitrary container file read (`CVE-2025-64433`, `GHSA-qw6q-3pgr-5cwq`):** Medium-severity `2025-11-06` advisory covers unauthorized file reads inside containers.
* **TLS identity spoofing (`CVE-2025-64434`, `GHSA-ggp9-c99x-54gp`):** Medium-severity `2025-11-06` advisory notes improper TLS certificate management permitting API identity spoofing.
* **Why Sharbh uses it as Interop:** Sharbh checks `VirtualMachine` manifests, RBAC roles, and `--server-side` deploy steps read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping QEMU/libvirt workloads outside the Rust ADE.

```mermaid
flowchart LR
    CRD["VirtualMachine CRDs (v1.10.0)"] --> API["virt-api / virt-controller"]
    API --> Node["virt-handler / virt-launcher (KVM)"]
    CRD --> Srx["Sharbh srx-verify Manifest and RBAC Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.10.0` (`2026-11-18`, promoted from `v1.10.0-rc.1`, pushed `2026-12-24`, `7,315` stars, `Apache-2.0`):** Bundles `1,761` changes from `104` contributors across `4,048` files (`274,552` insertions, `202,926` deletions). Bumps `libvirtxml` to `v1.12007.0` (`#19862`) and mandates `kubectl apply --server-side` because `kubevirts.kubevirt.io` exceeds `256 KiB` (`#19980`).
* **Earlier releases:** `v1.9.1` preceded `v1.10.0-rc.0` (`2026-11-02`) and `v1.10.0-rc.1` (`2026-11-12`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `kubevirt.io/kubevirt`, `go 1.27.0`, `cilium/ebpf v0.17.3`, `containernetworking/cni v1.3.0`, `google/cel-go v0.29.2`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `api/`, `assets/`, `automation/`, `bazel/`, `cmd/`, `containerimages/`, `docs/`, `examples/`, `hack/`, `images/`, `kubevirtci/`, `manifests/`, `pkg/`, `rpm/`, `staging/`, `tests/`, `tools/`, `vendor/`.
* **Configuration surface:** `KubeVirt` operator CR, `VirtualMachine` YAML specs, `virtctl` flags, and Quay image pins (`quay.io/kubevirt/`).
* **Keybindings:** None (CLI and Kubernetes CRD workflow).

---

## Developer Workflow Analysis

1. **Verify signed release tags:** Run `git tag -v v1.10.0` before deploying manifests in regulated clusters.
2. **Apply operator CRD server-side:** Run `kubectl apply --server-side` on `kubevirt-operator.yaml` to avoid the `256 KiB` limit (`#19980`).
3. **Restrict migration RBAC roles:** Audit `VirtualMachineInstanceMigration` permissions to prevent unauthorized live migrations (`CVE-2025-64436`).
4. **Keep VM runtimes external to Sharbh:** Target [k3s](../k3s/README.md) or [kind](../kind/README.md) clusters externally via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,315` stars on `kubevirt/kubevirt` (`Apache-2.0`), release `v1.10.0` (`1,761` changes, `104` contributors).
* **VM boot latency and `virt-launcher` overhead:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2025-64432` / `GHSA-38jw-g2qx-4286` (Medium, `2025-11-06`):** Authentication bypass in Kubernetes aggregation layer.
* **`CVE-2025-64433` / `GHSA-qw6q-3pgr-5cwq` (Medium, `2025-11-06`):** Arbitrary container file read.
* **`CVE-2025-64434` / `GHSA-ggp9-c99x-54gp` (Medium, `2025-11-06`):** Improper TLS certificate management allowing API identity spoofing.
* **`CVE-2025-64435` / `GHSA-9m94-w2vq-hcf9` (Medium, `2025-11-06`):** VMI DoS via pod impersonation.
* **`CVE-2025-64436` / `GHSA-7xgm-5prm-v5gc` (Medium, `2025-11-06`):** Excessive role permissions enabling unauthorized VMI migrations.
* **`CVE-2025-64437` / `GHSA-2r4r-5x78-mvqf` (Medium, `2025-11-06`):** Isolation detection flaw allowing arbitrary file permission changes.
* **User pain points:** Large `>256 KiB` CRD apply failures, KVM hardware/IOMMU prerequisites, and multi-component RBAC tuning.

---

## Architectural Trade-offs and Limitations

* **Unified VM plus container control plane vs. KVM/RBAC complexity:** Running VMs beside pods simplifies Kubernetes ops, yet introduces QEMU, libvirt, CNI, and `6` coordinated `2025-11-06` advisories.
* **External infrastructure target:** Sharbh keeps virtualization outside `srxd` and validates manifests read-only.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature CNCF `Apache-2.0` Kubernetes VM runtime (`7,315` stars, `1,761` changes in `v1.10.0`) with signed tags. | `kubevirts.kubevirt.io` CRD exceeds `256 KiB`, breaking legacy client-side `kubectl apply` (`#19980`). |
| Unified API for legacy VMs alongside containers, autoscaling, and backups ([Velero](../velero/README.md)). | Six Medium advisories on `2025-11-06` covering auth bypass, TLS spoofing, file read, and RBAC over-grant. |

| Opportunities | Threats |
| :--- | :--- |
| Standard sandboxed VM target for legacy CI workloads beside [k3s](../k3s/README.md) and [Karpenter](../karpenter/README.md). | Lightweight microVM runners avoid full libvirt/QEMU pod overhead. |
| Server-side apply and CEL validation harden declarative fleet updates. | Strict Kubernetes clusters block nested virtualization or privileged `virt-handler` daemons. |

* **Strategic takeaway:** Keep KubeVirt as external `Apache-2.0` `Interop` and audit CRD size, TLS, and RBAC boundaries inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | KubeVirt (`v1.10.0`) | k3s (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Workload model | KVM VMs in K8s pods | Lightweight K8s cluster | Pure-Rust ADE daemon |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Mirror Quay images | Supported | Fail-closed local-first default |
| Extensibility | CRDs + `virtctl` + CNI | K8s API + Helm | Rust traits + `WASI` |

* **Operational TCO:** `$0` OSS license cost; KVM bare-metal hosts, Quay image mirroring, and libvirt/TLS upgrades drive ops cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one Kubernetes API to schedule legacy OS VMs beside container workloads.
* **Infrastructure operator:** Wants signed tags (`git tag -v v1.10.0`) and predictable server-side CRD upgrades (`#19980`).
* **Security team:** Wants least-privilege migration RBAC (`CVE-2025-64436`) and isolated `virt-launcher` pods.
* **Switching costs and lock-in:** Low for guest VM disk images, moderate for KubeVirt CRDs and live-migration policies; CRD breakages and RBAC friction trigger evaluation of dedicated hypervisors.

---

## STRIDE Threat Model

| Category | Risk in KubeVirt (`v1.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | TLS cert identity spoofing (`CVE-2025-64434`) | Pin patched `v1.10.0+`; enforce mTLS checks |
| **Tampering** | File permission changes (`CVE-2025-64437`) | Audit isolation settings in `srx-verify` |
| **Repudiation** | Unverified operator manifests | Verify `git tag -v v1.10.0` before apply |
| **Information Disclosure** | Arbitrary container file read (`CVE-2025-64433`) | Restrict `virt-handler` volume mounts |
| **Denial of Service** | Pod impersonation VMI DoS (`CVE-2025-64435`) | Enforce pod-identity policy in `srx-policy` |
| **Elevation of Privilege** | Auth bypass (`CVE-2025-64432`), migration RBAC | Deny wildcard migration roles in cluster audits |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Client-side CRD apply fails (`#19980`) | Medium | High | Blocked operator upgrade | `kubectl apply` error | Use `kubectl apply --server-side` |
| Aggregation auth bypass (`CVE-2025-64432`) | High | Low | Unauthorized API access | Version + advisory check | Upgrade past `2025-11-06` patches |
| Unauthorized VMI migration (`CVE-2025-64436`) | Medium | Low | Workload movement | RBAC audit | Tighten migration ClusterRoles |
| Missing `smmuv3` `ssidsize` (`< v1.10.0`) | Medium | Low | Broken Grace IOMMU VMIs | VMI boot failure | Upgrade to `v1.10.0+` (`#19862`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams running mixed Windows/Linux VMs and containers on Kubernetes. |
| **Positioning & Messaging** | Markets "Kubernetes Virtualization API and runtime" (`kubevirt.io`, `v1.10.0`) under CNCF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `kubevirt/kubevirt` (`7,315` stars), `quay.io/kubevirt/`, and CNCF ecosystems. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream commercial distributions disclose ARR separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ecosystem pull: Kubernetes teams consolidate legacy VM fleets onto one control plane. |
| **Ecosystem, Partnerships & Moats** | Deep libvirt/QEMU/CNI integration and broad CNCF vendor backing. |
| **Retention, Expansion & Risks** | Unified VM/pod ops retain fleets; CRD size growth and privileged node agents add ops risk. |

### Sharbh Counter-GTM Playbook

* **External target audit posture:** Inspect `VirtualMachine` manifests, RBAC roles, and server-side apply requirements read-only in `srx-verify`.
* **Zero virtualization bloat:** Keep QEMU, libvirt, and Go controllers strictly outside `srxd` (`ADR-0008`).
* **Least-privilege guardrail:** Flag over-broad migration RBAC (`CVE-2025-64436`) and outdated pre-`v1.10.0` images.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeVirt Effective Today

* Runs KVM virtual machines natively through Kubernetes CRDs under `Apache-2.0` (`v1.10.0`, `7,315` stars, signed tags).

### 2. How Sharbh Outperforms or Uses It

* **Read-only manifest verification:** `srx-verify` audits `kubevirt-operator.yaml` `--server-side` usage and `VirtualMachine` RBAC (`srx-policy`, `srxd`, `ADR-0008`).
* **Pure-Rust isolation boundary:** Sharbh avoids embedding libvirt, QEMU, or Go operator stacks on developer workstations.
* **Clean advisory hygiene:** Flags clusters running pre-`2025-11-06` vulnerable releases (`CVE-2025-64432` through `CVE-2025-64437`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Over-sized CRDs (`>256 KiB`) that silently fail standard client-side `kubectl apply` workflows (`#19980`).
* Excessive default RBAC enabling unauthorized live migrations (`CVE-2025-64436`).
* Weak TLS/aggregation identity checks inside cluster API extensions (`CVE-2025-64432`, `CVE-2025-64434`).

---

## Primary Sources

* [kubevirt/kubevirt Repository (Apache-2.0)](https://github.com/kubevirt/kubevirt)
* [KubeVirt Official Website](https://kubevirt.io)
* [KubeVirt `v1.10.0` Release Notes](https://github.com/kubevirt/kubevirt/releases/tag/v1.10.0)
* [GHSA-38jw-g2qx-4286 (`CVE-2025-64432`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-38jw-g2qx-4286)
* [GHSA-qw6q-3pgr-5cwq (`CVE-2025-64433`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-qw6q-3pgr-5cwq)
* [GHSA-ggp9-c99x-54gp (`CVE-2025-64434`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-ggp9-c99x-54gp)
* [GHSA-9m94-w2vq-hcf9 (`CVE-2025-64435`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-9m94-w2vq-hcf9)
* [GHSA-7xgm-5prm-v5gc (`CVE-2025-64436`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-7xgm-5prm-v5gc)
* [GHSA-2r4r-5x78-mvqf (`CVE-2025-64437`)](https://github.com/kubevirt/kubevirt/security/advisories/GHSA-2r4r-5x78-mvqf)

---

## Cross-References

* [k3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [Velero Dossier](../velero/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [KEDA Dossier](../keda/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
