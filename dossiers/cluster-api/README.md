# Cluster API

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [kubernetes-sigs/cluster-api](https://github.com/kubernetes-sigs/cluster-api) *(`cluster-api.sigs.k8s.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0` in `go.mod`; `v1.15.1` notes Go `1.26.12` bump) declarative Kubernetes cluster lifecycle operator (`.github/`, `CHANGELOG/`, `api/`, `bootstrap/`, `cmd/`, `controllers/`, `controlplane/`, `core/`, `docs/`, `exp/`, `hack/`, `internal/`, `pkg/`, `test/`, `util/`, `utils/`, `version/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cluster API** (`kubernetes-sigs/cluster-api`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cluster-api` | SPDX `Apache-2.0` | release `v1.15.1` | stars `4,496` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `clusterctl` CLI and controller binaries (`cmd/`) managing declarative cluster lifecycle CRDs. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes SIG lifecycle operator. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in admin web dashboard. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Kubernetes version matrix (`v1.15.1`):** Supports Management Clusters `v1.34.x` through `v1.38.x` and Workload Clusters `v1.32.x` through `v1.38.x`.
* **Local `api/` module replace (`go.mod`):** Uses `replace sigs.k8s.io/cluster-api/api => ./api`.
* **Local repository devtools fix (`#14645`):** `v1.15.1` fixes `create-local-repository` for core path handling, error reporting, and Python `3.12`.
* **Experimental features dir (`exp/`):** Houses opt-in cluster lifecycle controllers separated from core stable APIs.

---

## Core Concepts and Technical Mechanisms

* **Declarative cluster CRDs (`api/`, `controllers/`):** Models infrastructure via `Cluster`, `Machine`, `MachineDeployment`, `MachineHealthCheck`, and `KubeadmControlPlane`.
* **Bootstrap and control-plane providers (`bootstrap/`, `controlplane/`):** Plugs cloud, bare-metal, or VM providers behind stable Kubernetes contract interfaces.
* **Fleet CLI (`cmd/`):** `clusterctl` initializes management clusters, moves cluster objects between managers, and plans upgrades.
* **CEL admission validation (`go.mod`):** Uses `cel.dev/cel-go` (`v0.33.2`) for declarative CRD field validation.
* **Ignition and CoreDNS helpers (`go.mod`):** Pulls `flatcar/ignition` (`v0.36.2`), `flatcar/container-linux-config-transpiler` (`v0.9.4`), and `coredns/corefile-migration` (`v1.0.36`).
* **Kubernetes `v1.38` support (`v1.15.1`, `#14649`):** Updates e2e test coverage to Kubernetes `v1.38.0` after `v1.38.0-rc.1` (`#14625`).
* **Dependency security bumps (`v1.15.1`):** Updates `golang.org/x/net` to `v0.64.0` (`#14635`), `golang.org/x/crypto` from `v0.58.0` to `v0.60.0`, and Go `1.26.12` (`#14621`).
* **Patch cadence (`2026-12`):** Published `v1.15.1` (`2026-12-17`) nine days after `v1.15.0` and `v1.14.5` (`2026-12-08`).
* **Experimental graduation path (`exp/`):** Isolates pre-GA lifecycle features before promoting them to `core/`.
* **Security advisory status:** GitHub Security Advisories returns `[]` (`0` published GHSAs; Kubernetes SIG Security manages disclosures externally).
* **Why Sharbh uses it as Interop:** Sharbh checks `Cluster` and `MachineDeployment` manifests read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping Kubernetes management operators outside developer workstations.

```mermaid
flowchart LR
    Mgmt["Management Cluster (v1.34-v1.38)"] --> CAPI["Cluster API v1.15.1 (Apache-2.0)"]
    CAPI --> WL["Workload Clusters (v1.32-v1.38)"]
    CAPI --> Srx["Sharbh srx-verify CRD and Matrix Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.15.1` (`2026-12-17`, pushed `2026-12-24`, `4,496` stars, `Apache-2.0`):** Supports management clusters `v1.34.x`–`v1.38.x` and workload clusters `v1.32.x`–`v1.38.x`. Bumped Go `1.26.12` (`#14621`), `golang.org/x/net` `v0.64.0` (`#14635`), `golang.org/x/crypto` `v0.60.0`, `create-local-repository` (`#14645`), and e2e K8s `v1.38.0` (`#14649`).
* **Earlier releases:** `v1.15.0` and `v1.14.5` (`2026-12-08`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `sigs.k8s.io/cluster-api`, `go 1.27.0`, `cel.dev/cel-go v0.33.2`, `flatcar/ignition v0.36.2`, `coredns/corefile-migration v1.0.36`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `CHANGELOG/`, `api/`, `bootstrap/`, `cmd/`, `controllers/`, `controlplane/`, `core/`, `docs/`, `exp/`, `hack/`, `internal/`, `pkg/`, `test/`, `util/`, `utils/`, `version/`.
* **Configuration surface:** `clusterctl.yaml`, `ClusterClass` templates, provider CRDs, and kubeconfig Secrets.
* **Keybindings:** None (Kubernetes CRDs and `clusterctl` CLI).

---

## Developer Workflow Analysis

1. **Check version skew matrix:** Verify management (`v1.34`–`v1.38`) and workload (`v1.32`–`v1.38`) cluster versions match `v1.15.1` support.
2. **Pin `v1.15.1+`:** Pick up `golang.org/x/net` `v0.64.0` (`#14635`) and `x/crypto` `v0.60.0` updates.
3. **Protect management-cluster kubeconfig Secrets:** Every workload cluster credential lives inside the management cluster.
4. **Audit manifests read-only in Sharbh:** Keep Go lifecycle controllers external via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,496` stars on `kubernetes-sigs/cluster-api` (`Apache-2.0`), release `v1.15.1`.
* **Cluster provisioning latency and controller RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`; disclosures flow through Kubernetes SIG Security).
* **High-value Secret concentration:** Management clusters store kubeconfigs and bootstrap tokens for every managed workload cluster.
* **User pain points:** Steep CRD/provider learning curve, complex `clusterctl` pivot/move workflows, and version-matrix coordination across third-party infra providers.

---

## Architectural Trade-offs and Limitations

* **Uniform multi-cloud cluster API vs. management-cluster overhead:** Standardizes fleet provisioning across clouds, bare metal, and [KubeVirt](../kubevirt/README.md), yet requires operating a dedicated management cluster and coordinating multiple provider versions.
* **External operator only:** Sharbh embeds zero lifecycle controllers inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official Kubernetes SIG `Apache-2.0` standard (`4,496` stars, `v1.15.1`) spanning `v1.32`–`v1.38` clusters. | Requires a dedicated management cluster storing sensitive kubeconfig Secrets for every fleet. |
| Pluggable provider contracts, `ClusterClass` reuse, and CEL CRD validation (`cel-go` `v0.33.2`). | Multi-provider version skew and complex upgrade matrices add operator burden. |

| Opportunities | Threats |
| :--- | :--- |
| Automates [k3s](../k3s/README.md), [KubeVirt](../kubevirt/README.md), and cloud fleets behind one GitOps API. | Managed Kubernetes control planes and Terraform/OpenTofu reduce demand for self-run management clusters. |
| Clean Kubernetes `v1.38` readiness (`#14649`) tracks upstream rapidly. | `clusterctl` pivot errors can strand workload-cluster ownership if unbacked-up ([Velero](../velero/README.md)). |

* **Strategic takeaway:** Keep Cluster API strictly as external `Apache-2.0` `Interop`, validating version matrices and Secret access policies inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Cluster API (`v1.15.1`) | Karpenter (`Interop`) | k0s (`v1.37.4+k0s.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` code | Clean-room `Apache-2.0` core |
| Scope | Whole-cluster lifecycle | Node autoscaling | Single-binary K8s distro | Pure-Rust ADE daemon |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported (mirrored) | Cloud-API dependent | Airgap bundle | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; management-cluster hosting and multi-provider upgrades drive TCO.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineering team:** Wants declarative GitOps creation and upgrades of dozens of Kubernetes clusters.
* **Infrastructure operator:** Wants safe `ClusterClass` templates and tested `v1.34`–`v1.38` compatibility matrices.
* **Security engineer:** Wants isolated management-cluster RBAC guarding stored workload kubeconfig Secrets.
* **Switching costs and lock-in:** Low for standard workload clusters themselves, high for management-cluster `ClusterClass` automation and provider CRDs; pivot friction keeps teams cautious during major upgrades.

---

## STRIDE Threat Model

| Category | Risk in Cluster API (`v1.15.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stolen management-cluster kubeconfig | Restrict management API + hardware MFA |
| **Tampering** | Unauthorized `ClusterClass` edit | Review manifests in Git PRs + `srx-verify` |
| **Repudiation** | Unlogged `clusterctl move` actions | Record fleet changes in GitOps CI |
| **Information Disclosure** | Exposed workload kubeconfig Secrets | Encrypt etcd + lock Secret RBAC in `srx-policy` |
| **Denial of Service** | Bad rollout drains workload nodes | Require `MachineHealthCheck` + disruption budgets |
| **Elevation of Privilege** | Over-broad infra-provider credentials | Scope provider IAM per cluster boundary |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised management-cluster Secrets | Critical | Low | Entire managed fleet | Secret RBAC audit | Rotate all kubeconfigs and CA keys |
| Version skew outside `v1.32`–`v1.38` | High | Medium | Failed upgrades or webhooks | Matrix audit | Align management/workload versions |
| Interrupted `clusterctl move` | High | Low | Split-brain ownership | Object owner audit | Restore backup ([Velero](../velero/README.md)) |
| Outdated provider `x/net`/`x/crypto` | Medium | Medium | Dependency CVE exposure | SBOM scan | Upgrade to `v1.15.1+` (`#14635`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises operating fleets of multi-cloud or bare-metal Kubernetes clusters via GitOps. |
| **Positioning & Messaging** | Markets declarative Kubernetes-style APIs for cluster lifecycle (`cluster-api.sigs.k8s.io`, `v1.15.1`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cluster-api` (`4,496` stars), `clusterctl`, and CNCF/SIG Cluster Lifecycle. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial management platforms report ARR separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Ecosystem pull: enterprises standardize disparate cluster scripts behind one K8s-native contract. |
| **Ecosystem, Partnerships & Moats** | Official SIG governance and broad provider adapter ecosystem (cloud, bare metal, VM). |
| **Retention, Expansion & Risks** | `ClusterClass` standardization retains fleets; IaC tools and managed clouds compete on simplicity. |

### Sharbh Counter-GTM Playbook

* **External manifest verification:** Audit `Cluster`, `ClusterClass`, and Kubernetes version matrices read-only inside `srx-verify`.
* **Least-privilege Secret posture:** Flag over-broad management-cluster Secret access (`srx-policy`, `ADR-0008`).
* **Zero operator bloat locally:** Keep Go lifecycle controllers outside Sharbh developer hosts (`srxd`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cluster API Effective Today

* Standardizes multi-cloud and bare-metal Kubernetes fleet lifecycles under `Apache-2.0` (`v1.15.1`, `4,496` stars).

### 2. How Sharbh Outperforms or Uses It

* **Read-only matrix audit:** `srx-verify` checks `v1.32`–`v1.38` compatibility and Secret RBAC (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero management-cluster coupling:** Sharbh operates cleanly with zero dependency on Cluster API controllers.
* **CEL-style declarative validation:** Aligns policy validation habits with `cel-go` (`v0.33.2`) and `Cedar` policies.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Concentrating credentials for every managed environment inside one single management cluster.
* Coordinating fragile version matrices across many decoupled provider repositories.
* Requiring heavy operator stacks just to bootstrap a local development cluster.

---

## Primary Sources

* [kubernetes-sigs/cluster-api Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cluster-api)
* [Cluster API Official Documentation](https://cluster-api.sigs.k8s.io)
* [Cluster API `v1.15.1` Release Notes](https://github.com/kubernetes-sigs/cluster-api/releases/tag/v1.15.1)
* [Cluster API `go.mod`](https://github.com/kubernetes-sigs/cluster-api/blob/main/go.mod)

---

## Cross-References

* [k3s Dossier](../k3s/README.md)
* [kind Dossier](../kind/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [Velero Dossier](../velero/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
