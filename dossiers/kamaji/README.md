# Kamaji

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [clastix/kamaji](https://github.com/clastix/kamaji) *(`kamaji.clastix.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** hosted control-plane manager for Kubernetes (`api/`, `cmd/`, `controllers/`, `indexers/`, `internal/`, `charts/`, `config/`, `deploy/`, `e2e/`, `docs/`, `hack/`, `main.go`, `go.mod`, `go.sum`, `.ko.yaml`, `.goreleaser.yaml`, `tilt-provider.yaml`, `ADOPTERS.md`, `AGENTS.md`, `SECURITY.md`, `NOTICE`, `PROJECT`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kamaji** (`clastix/kamaji`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `clastix/kamaji` | SPDX `Apache-2.0` | release `26.12.4-edge` | stars `2,124` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Driven via Kubernetes CRDs (`TenantControlPlane`), Helm (`charts/`), and `Cluster API` providers. |
| **TUI** | None | Headless Kubernetes operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` and `tilt-provider.yaml` developer metadata. |
| **Web** | None | Docs hosted at `kamaji.clastix.io`; no bundled web console. |
| **Mobile** | None | Datacenter/cloud Kubernetes platform operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,124` stars, `257` forks, and `15` open issues on `clastix/kamaji` (`master` branch).
* **CalVer edge release cadence:** `26.12.4-edge` (`2026-12-21`), `26.12.3-edge` (`2026-12-15`), and `26.12.2-edge` (`2026-12-07`), pushed `2026-12-26`.
* **Container & build hygiene:** Root tracks `.ko.yaml`, `.goreleaser.yaml`, `tilt-provider.yaml`, `PROJECT`, and `NOTICE`.
* **Low open backlog (`15` open issues):** Tight engineering discipline across `257` forks.

---

## Core Concepts and Technical Mechanisms

* **Hosted control-plane operator (`api/`, `controllers/`, `main.go`):** Runs tenant Kubernetes control planes (API server, controller-manager, scheduler) directly as Pods inside a management cluster.
* **Shared datastore multi-tenancy (`indexers/`, `internal/`):** Multiplexes tenant control planes over shared HA datastore backends rather than dedicating full VMs per cluster.
* **CLI & bootstrap entrypoints (`cmd/`):** Packages operator flags and maintenance utilities cleanly.
* **Helm charts & manifests (`charts/`, `config/`, `deploy/`):** Standardizes CRD installation, RBAC, and webhook setup reproducibly.
* **Minimalist container builds (`.ko.yaml`, `.goreleaser.yaml`):** Produces small Go container images via `ko` without bloated Dockerfile layers.
* **Local dev integration (`tilt-provider.yaml`, `hack/`):** Speeds operator debugging against local clusters cleanly.
* **End-to-end verification (`e2e/`):** Exercises tenant control-plane lifecycle, upgrades, and datastore isolation continuously.
* **Ecosystem transparency (`ADOPTERS.md`, `SECURITY.md`, `NOTICE`, `LICENSE`):** Documents production users and **`Apache-2.0`** attribution.
* **Agent config metadata (`AGENTS.md`):** Guides AI-assisted contributor workflows directly inside `master`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer loops pure Rust with zero cluster control planes, and integrates **`Apache-2.0`** `Kamaji` strictly out-of-process for hosted Kubernetes control-plane fleets (`ADR-0008`).

```mermaid
flowchart LR
    Mgmt["Management Cluster"] --> Op["Kamaji Operator (controllers/, 26.12.4-edge, Apache-2.0)"]
    Op --> TCP1["Tenant Control Plane A (Pods)"]
    Op --> TCP2["Tenant Control Plane B (Pods)"]
    TCP1 --> DS["Shared HA Datastore (etcd / SQL)"]
    TCP2 --> DS
    Sharbh["Sharbh / srx-vault"] --> Op
```

---

## Release Notes and Feature Evolution

* **`26.12.4-edge` (`2026-12-21`, pushed `2026-12-26`, `2,124` stars, `Apache-2.0`):** Rapid weekly CalVer edge release train (`26.12.4-edge`, `26.12.3-edge`, `26.12.2-edge`).
* **Ultra-low open backlog (`15` open issues, `257` forks):** Crisp stewardship by Clastix alongside `ADOPTERS.md` production deployments.
* **Clean `ko`-based builds (`.ko.yaml`):** Eliminates unnecessary OS shells inside operator images.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `charts/`, `config/`, `deploy/`, `.ko.yaml`, `tilt-provider.yaml`, and `go.mod`.
* **Security scope:** Protect management-cluster kubeconfigs, datastore credentials, and generated tenant admin certs strictly inside `srx-vault`; isolate tenant namespaces rigorously to prevent cross-tenant datastore exposure.
* **Keybindings:** None; Kubernetes CRD operator.

---

## Developer Workflow Analysis

1. **Pin release explicitly:** Choose a tested `26.12.x` release tag rather than floating `latest` edge builds.
2. **Vault datastore & tenant certs:** Store etcd/DB credentials and admin kubeconfigs inside `srx-vault`.
3. **Audit tenant RBAC & network:** Verify tenant Pods cannot reach sibling control-plane endpoints or shared datastores.
4. **Record version receipts:** Track operator digests and tenant K8s versions inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,124` stars, `257` forks, and `15` open issues on `clastix/kamaji` (`Apache-2.0`).
* **Control-plane density & startup latency vs. `vcluster`:** `Unmeasured` inside the Sharbh benchmark harness.
* **Shared datastore failover overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Management-cluster blast radius:** Concentrating many tenant control planes inside one management cluster raises the impact of any management-cluster compromise.
* **Shared datastore isolation:** Misconfigured etcd/SQL prefixes or network policies can expose sibling tenant state if not strictly encrypted and segmented.
* **CalVer edge cadence (`26.12.4-edge`):** Weekly edge tags accelerate fixes yet require explicit staging validation before production upgrades.

---

## Architectural Trade-offs and Limitations

* **Pod-hosted control planes vs. dedicated VM planes:** Slashes infrastructure cost and boot latency, yet shares the management cluster kernel and datastore failure domain.
* **Control plane only vs. worker provisioning:** Focuses tightly on hosted control planes and pairs with `Cluster API` for worker nodes.
* **External `Interop` vs. embedded Rust:** Sharbh keeps `srxd` cluster-free and never embeds Go Kubernetes operators (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** operator (`2,124` stars, `15` issues, `.ko.yaml`). | Management-cluster compromise impacts all hosted tenants. |
| High control-plane density + `Cluster API` synergy. | `-edge` weekly CalVer cadence requires staging pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal companion to `Capsule` and `Cluster API` for K8s-as-a-Service. | `vcluster` and `kcp` compete across multi-tenant planes. |
| `ko` distroless images reduce CVE scan surface cleanly. | Shared datastore outages hit multiple tenants together. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kamaji` as a disciplined **`Interop`** backend for hosted control-plane platforms while protecting management-cluster creds inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Kamaji (`26.12.4-edge`) | Capsule (`v0.16.1`) | kcp (`v0.34.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`.ko.yaml`) | Go (`.ko.yaml`) | Go (API server) | Pure Rust (`srxd`) |
| Multi-tenant unit | Hosted K8s CP Pods | Tenant namespaces | Logical API workspaces | Local repo/worktree |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams save VM costs over dedicated control planes while funding HA datastore ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants dozens of lightweight, full Kubernetes control planes running as Pods inside one management cluster.
* **Cloud/MSP operator:** Wants multi-tenant K8s-as-a-Service paired cleanly with `Cluster API` and `Capsule`.
* **Security engineer:** Needs strict datastore encryption, isolated tenant PKI, and vaulted management credentials.
* **Switching costs and lock-in:** Low-to-medium — tenant worker nodes stay standard Kubernetes, while datastore migration requires backup/restore procedures.

---

## STRIDE Threat Model

| Category | Risk in Kamaji (`26.12.4-edge`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen management kubeconfig accesses tenants | Vault admin creds strictly inside `srx-vault` |
| **Tampering** | Datastore key prefix collision alters tenant | Isolate datastore certs/RBAC and verify in `srx-verify` |
| **Repudiation** | Unrecorded tenant control-plane upgrade | Log versions & manifests inside `srx-verify` |
| **Information Disclosure** | Shared etcd unencrypted exposes tenant Secrets | Enforce TLS + KMS encryption at rest |
| **Denial of Service** | Noisy tenant API exhausts management node | Enforce Pod resource limits & APF quotas |
| **Elevation of Privilege** | Tenant escapes Pod CP into management cluster | Enforce hard RBAC + `NetworkPolicy` isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Shared datastore outage | Critical | Low | All tenant CPs halt | Datastore probe | Fail over HA datastore and restore snapshot |
| Weekly `-edge` tag breaks CRD | Medium | Medium | Operator reconcile fail | Staging canary | Revert pin to prior verified `26.12.x` tag |
| Tenant cert expires unexpectedly | High | Low | Tenant API down | Cert expiry monitor | Trigger rotation cleanly via operator |
| Management cluster runs out of RAM | High | Medium | CP Pod evictions | Node telemetry | Autoscale management pool and cap tenant size |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | MSPs, telcos, and enterprise platform teams operating large fleets of tenant Kubernetes clusters. |
| **Positioning & Messaging** | Markets "the Hosted Control Plane Manager for Kubernetes" (`kamaji.clastix.io`). |
| **Distribution & Acquisition Channels** | Distributed via `clastix/kamaji` (`2,124` stars), Helm `charts/`, `.ko.yaml`, and `Cluster API`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); optional commercial support from Clastix. |
| **Sales Motion & Adoption Loop** | Dramatic infra savings over VM control planes drive fast PoCs into production MSP fleets. |
| **Ecosystem, Partnerships & Moats** | Tight `Cluster API` + `Capsule` synergy, `.ko.yaml` hygiene, and `15`-issue responsiveness. |
| **Retention, Expansion & Risks** | Multi-tenant CP fleets retain users; `vcluster` and cloud-managed control planes compete directly. |

### Sharbh Counter-GTM Playbook

* **Zero local management plane:** Keep Sharbh workstations lightweight pure Rust with zero cluster control planes.
* **Vaulted tenant & DB creds:** Isolate all management kubeconfigs and datastore secrets inside `srx-vault`.
* **Verified pin discipline:** Track exact `26.12.x` release digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kamaji Effective Today

* Ships a sharp **`Apache-2.0`** hosted control-plane manager (`2,124` stars, `15` issues, `26.12.4-edge`) with `ko` builds (`.ko.yaml`), `ADOPTERS.md`, `AGENTS.md`, and `Cluster API` synergy.

### 2. How Sharbh Outperforms or Uses It

* **External hosted-CP `Interop`:** Keeps `srxd` cluster-free while interoperating cleanly with Kamaji-managed platforms (`ADR-0008`).
* **Vaulted management safety:** Keeps management kubeconfigs and datastore creds inside `srx-vault` and blocks unapproved edits via `srx-policy`.
* **Receipt-backed pins:** Tracks verified `26.12.x` versions inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Floating `-edge` weekly releases inside production clusters without staging gates.
* Exposing management-cluster kubeconfigs inside developer or agent workspaces.
* Sharing unencrypted datastore prefixes across independent tenant clusters.

---

## Primary Sources

* [clastix/kamaji Repository (Apache-2.0)](https://github.com/clastix/kamaji)
* [Kamaji Official Site](https://kamaji.clastix.io)
* [Kamaji `26.12.4-edge` Release Notes](https://github.com/clastix/kamaji/releases/tag/26.12.4-edge)
* [Kamaji `LICENSE` (Apache-2.0)](https://github.com/clastix/kamaji/blob/master/LICENSE)

---

## Cross-References

* [Capsule Dossier](../capsule/README.md)
* [kcp Dossier](../kcp/README.md)
* [vcluster Dossier](../vcluster/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
