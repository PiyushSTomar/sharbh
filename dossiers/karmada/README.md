# Karmada

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [karmada-io/karmada](https://github.com/karmada-io/karmada) *(`karmada.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF multi-cloud, multi-cluster Kubernetes orchestration (`api/`, `cmd/`, `pkg/`, `operator/`, `charts/`, `cluster/`, `artifacts/`, `examples/`, `samples/`, `test/`, `docs/`, `vendor/`, `third_party/`, `go.mod`, `go.sum`, `.krew.yaml`, `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `ADOPTERS.md`, `ROADMAP.md`, `.claude/`, `.gemini/`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Karmada** (`karmada-io/karmada`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `karmada-io/karmada` | SPDX `Apache-2.0` | release `v1.19.2` | stars `5,798` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `karmadactl` (`cmd/`, `.krew.yaml`) manages multi-cluster registration, propagation, and inspection. |
| **TUI** | None | Standard CLI commands and Kubernetes API responses only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.claude/` and `.gemini/` contributor guidance. |
| **Web** | None | Documentation hosted at `karmada.io`; dashboard lives outside the core repo. |
| **Mobile** | None | Multi-cluster control plane only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,798` stars, `1,301` forks, and `593` open issues on `karmada-io/karmada` (`master` branch).
* **Verified release cadence:** `v1.19.2` (`2026-11-30`), pre-release `v1.20.0-rc.0` (`2026-11-30`), and LTS patch `v1.17.8` (`2026-11-30`), pushed `2026-12-26`.
* **Security & OpenSSF metadata:** Ships `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `ADOPTERS.md`, and `ROADMAP.md`.
* **Operator & charts:** Root bundles `operator/`, `charts/`, `.krew.yaml`, `vendor/`, and `third_party/`.

---

## Core Concepts and Technical Mechanisms

* **Multi-cluster control plane (`api/`, `cmd/`, `pkg/`):** Exposes Kubernetes-compatible APIs that schedule unmodified workloads across federated member clusters.
* **Lifecycle operator (`operator/`, `charts/`):** Automates installation, upgrades, and HA control-plane reconciliation via Helm and CRDs.
* **Propagation & override policies (`examples/`, `samples/`):** Separates placement rules from per-cluster manifest overrides cleanly without duplicating YAML.
* **Kubectl Krew plugin (`.krew.yaml`):** Surfaces `karmadactl` directly inside standard `kubectl` workflows.
* **Cluster bootstrap helpers (`cluster/`, `artifacts/`):** Automates local multi-cluster dev setups and release artifact packaging.
* **Vendored dependencies (`vendor/`, `third_party/`, `go.mod`, `go.sum`):** Pins Go deps locally for reproducible offline and CI builds.
* **Verification suite (`test/`, `hack/`, `.codecov.yml`):** Exercises scheduling, failover, and override semantics across member clusters.
* **CNCF security transparency (`SECURITY-INSIGHTS.yml`, `SECURITY.md`):** Publishes machine-readable OpenSSF security posture metadata.
* **Agent config metadata (`.claude/`, `.gemini/`):** Guides AI-assisted contributor reviews inside `master`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer execution pure Rust with zero cluster federation, and integrates **`Apache-2.0`** `Karmada` strictly out-of-process for multi-cloud Kubernetes fleet orchestration (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator (srx-policy)"] --> CP["Karmada Control Plane (api/ + pkg/, v1.19.2, Apache-2.0)"]
    CP --> Kctl["karmadactl (.krew.yaml)"]
    CP --> C1["Member Cluster A"]
    CP --> C2["Member Cluster B"]
    Sharbh["Sharbh / srx-vault"] --> CP
```

---

## Release Notes and Feature Evolution

* **`v1.19.2` (`2026-11-30`, pushed `2026-12-26`, `5,798` stars, `Apache-2.0`):** Synchronized release day covering `v1.19.2`, `v1.20.0-rc.0`, and `v1.17.8`.
* **Broad multi-org traction:** `1,301` forks and `ADOPTERS.md` reflect strong enterprise multi-cloud adoption.
* **Active AI-contributor hygiene:** Ships `.claude/` and `.gemini/` configs alongside `SECURITY-INSIGHTS.yml`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `charts/`, `operator/`, `.krew.yaml`, `SECURITY-INSIGHTS.yml`, `.golangci.yml`, and `go.mod`.
* **Security scope:** Protect Karmada control-plane kubeconfigs and member-cluster join credentials strictly inside `srx-vault`; compromise of the federation control plane reaches every joined cluster.
* **Keybindings:** None; Kubernetes API server extension and `karmadactl` CLI.

---

## Developer Workflow Analysis

1. **Validate propagation policies in Git:** Review placement and override specs before applying to the federation plane.
2. **Vault multi-cluster kubeconfigs:** Keep control-plane and member credentials isolated inside `srx-vault`.
3. **Dry-run via `karmadactl`:** Inspect placement schedules safely under read-only `srx-policy` rules.
4. **Archive rollout receipts:** Record `v1.19.x` control-plane versions and cluster outcomes in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,798` stars, `1,301` forks, and `593` open issues on `karmada-io/karmada` (`Apache-2.0`).
* **Cross-cluster failover latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Control-plane memory footprint:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and NVD for current CVEs (no CVEs invented).
* **High-value federation blast radius:** Because Karmada propagates specs to every joined member cluster, an overbroad override policy or leaked control-plane kubeconfig impacts the entire fleet simultaneously.
* **Operational complexity:** `593` open issues reflect nontrivial multi-cluster drift, scheduler edge cases, and version-skew challenges across cloud vendors.
* **Pull vs. push registration risk:** Push-mode member credentials held inside the federation cluster demand tight encryption at rest and short rotation cycles.

---

## Architectural Trade-offs and Limitations

* **Unmodified K8s API portability vs. control-plane complexity:** Keeps existing app manifests intact while adding another HA API server and scheduler tier to operate.
* **Push vs. pull member clusters:** Push mode simplifies setup while concentrating credentials centrally; pull mode reduces exposure at higher agent setup cost.
* **External `Interop` vs. embedded Rust:** Sharbh keeps `srxd` cluster-free and never embeds Go federation controllers (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CNCF federation (`5,798` stars, `1,301` forks, `v1.19.2`). | Adds another HA control plane; `593` open issues. |
| Supports unmodified K8s manifests + `operator/` + `SECURITY-INSIGHTS.yml`. | Central federation creds widen fleet blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Strong multi-cloud disaster recovery and burst orchestration. | `kcp` and GitOps (`ArgoCD` ApplicationSets) offer lighter patterns. |
| Dual `v1.19`/`v1.17` LTS + `v1.20-rc` cadence serves enterprises well. | Cloud-provider fleet managers compete directly. |

* **Strategic takeaway:** Integrate **`Apache-2.0`** `Karmada` strictly as an external multi-cloud **`Interop`** target with vaulted federation credentials and reviewed Git policies.

---

## Competitive Positioning and TCO

| Dimension | Karmada (`v1.19.2`) | kcp (`v0.34.1`) | Cluster API (`v1.15.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (federation API) | Go (logical K8s planes) | Go (cluster lifecycle) | Pure Rust (`srxd`) |
| Primary focus | Workload scheduling | Multi-tenant workspaces | Infra cluster provisioning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund HA control-plane compute and multi-cluster SRE ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative multi-cloud workload placement without rewriting standard Kubernetes manifests.
* **SRE / fleet operator:** Wants automated cross-region failover across heterogeneous Kubernetes clusters.
* **Security engineer:** Needs strict RBAC isolation preventing leaked federation tokens from mutating all member clusters.
* **Switching costs and lock-in:** Low-to-medium — app manifests stay standard Kubernetes YAML, while `PropagationPolicy` rules adapt if migrating to GitOps ApplicationSets.

---

## STRIDE Threat Model

| Category | Risk in Karmada (`v1.19.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen federation kubeconfig targets fleet | Store credentials strictly inside `srx-vault` |
| **Tampering** | Poisoned override policy mutates all clusters | Require Git review and `srx-policy` gates |
| **Repudiation** | Unrecorded cross-cluster failover | Log placement receipts inside `srx-verify` |
| **Information Disclosure** | Push-mode member secrets exposed centrally | Prefer pull mode and scoped `srx-vault` certs |
| **Denial of Service** | Bad scheduler rule floods member cluster | Enforce namespace/cluster allowlists in `srx-policy` |
| **Elevation of Privilege** | Over-privileged agent edits `PropagationPolicy` | Keep agents read-only on federation planes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Bad override hits every member cluster | Critical | Low | Fleet-wide outage | Canary cluster selector | Revert Git policy and verify rollout |
| Member cluster K8s skew breaks sync | Medium | Medium | Sync stall | Version matrix check | Pin compatible member + `v1.19.x` releases |
| Push-mode member token expires | Medium | Medium | Cluster disconnected | Health probe | Rotate token via `srx-vault` |
| Control-plane etcd fills disk | High | Low | API outage | Metrics alert | Compact etcd and prune stale events |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-cloud enterprises, telcos, and large platform teams federating tens to thousands of clusters. |
| **Positioning & Messaging** | Markets "Open, Multi-Cloud, Multi-Cluster Kubernetes Orchestration" (`karmada.io`). |
| **Distribution & Acquisition Channels** | Distributed via `karmada-io/karmada` (`5,798` stars), Helm `charts/`, `operator/`, and `.krew.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-rewrite workload compatibility speeds multi-cloud PoCs into production fleets. |
| **Ecosystem, Partnerships & Moats** | CNCF status, `1,301` forks, `SECURITY-INSIGHTS.yml`, and active `v1.17`/`v1.19`/`v1.20` tracks. |
| **Retention, Expansion & Risks** | Policy investment retains large fleets; GitOps fleets and `kcp` compete on complexity trade-offs. |

### Sharbh Counter-GTM Playbook

* **Zero local federation overhead:** Keep Sharbh purely local-first while offering clean remote `Interop`.
* **Vaulted fleet credentials:** Guard federation kubeconfigs and join certs strictly inside `srx-vault`.
* **Reviewed Git propagation:** Gate policy edits with `srx-policy` and record placement receipts inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Karmada Effective Today

* Provides a leading **`Apache-2.0`** CNCF multi-cluster orchestrator (`5,798` stars, `1,301` forks, `v1.19.2`) supporting unmodified Kubernetes APIs, `operator/`, `charts/`, `.krew.yaml`, and `SECURITY-INSIGHTS.yml`.

### 2. How Sharbh Outperforms or Uses It

* **External fleet `Interop`:** Keeps `srxd` free of Go/K8s federation stacks while supporting safe read-only auditing (`ADR-0008`).
* **Blast-radius defense:** Vaults federation credentials inside `srx-vault` and blocks unapproved `PropagationPolicy` writes via `srx-policy`.
* **Immutable policy receipts:** Tracks approved placement versions inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Centralizing push-mode admin credentials across entire multi-cloud fleets without tight isolation.
* Allowing autonomous agents to edit fleet-wide override policies unchecked.
* Adding HA federation control planes for single-machine development workflows.

---

## Primary Sources

* [karmada-io/karmada Repository (Apache-2.0)](https://github.com/karmada-io/karmada)
* [Karmada Official Site](https://karmada.io)
* [Karmada `v1.19.2` Release Notes](https://github.com/karmada-io/karmada/releases/tag/v1.19.2)
* [Karmada `LICENSE` (Apache-2.0)](https://github.com/karmada-io/karmada/blob/master/LICENSE)

---

## Cross-References

* [Submariner Dossier](../submariner/README.md)
* [kcp Dossier](../kcp/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
