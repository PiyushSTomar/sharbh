# kcp

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kcp-dev/kcp](https://github.com/kcp-dev/kcp) *(`kcp.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `DCO` verified)
* **Language / Stack:** **Go** Kubernetes-like multi-tenant control planes (`cmd/`, `pkg/`, `staging/`, `config/`, `contrib/`, `docs/`, `hack/`, `test/`, `bin/`, `go.mod`, `go.sum`, `Dockerfile`, `.goreleaser.yaml`, `.golangci.yaml`, `.typos.toml`, `DCO`, `GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, `FAQ.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kcp** (`kcp-dev/kcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kcp-dev/kcp` | SPDX `Apache-2.0` | release `v0.34.1` | stars `2,866` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kcp` server and workspace CLI tools (`cmd/`, `bin/`) expose logical Kubernetes-like control planes. |
| **TUI** | None | Standard CLI commands and API server interactions only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor plugin inside the repository. |
| **Web** | None | Documentation hosted at `kcp.io`; no bundled web UI. |
| **Mobile** | None | Server control-plane infrastructure only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,866` stars, `487` forks, and `153` open issues on `kcp-dev/kcp` (`main` branch).
* **Verified release cadence:** `v0.34.1` (`2026-12-09`), alongside maintenance branch `v0.33.8` (`2026-12-09`) and `v0.33.7` (`2026-12-02`), pushed `2026-12-24`.
* **Governance & DCO posture:** Root explicitly ships `DCO`, `GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, and `FAQ.md`.
* **Modular staging layout:** Includes `staging/` library packages alongside `.goreleaser.yaml`, `.golangci.yaml`, and `.typos.toml`.

---

## Core Concepts and Technical Mechanisms

* **Multi-tenant logical workspaces (`cmd/`, `pkg/`):** Runs thousands of lightweight isolated Kubernetes-style API workspaces on shared control-plane infrastructure without container runtime assumptions.
* **Reusable library packages (`staging/`):** Publishes decoupled Kubernetes-like API machinery cleanly for downstream platform builders.
* **Declarative API configs (`config/`, `contrib/`):** Defines bootstrap CRDs, RBAC defaults, and integration examples cleanly.
* **Pre-1.0 dual-track maintenance (`v0.34.1`, `v0.33.8`):** Sustains patch updates for prior minors alongside active feature releases.
* **Automated Go release & lint pipeline (`.goreleaser.yaml`, `.golangci.yaml`, `.typos.toml`):** Standardizes cross-platform binary releases, linting, and spelling hygiene.
* **Prow CI & test suites (`.prow.yaml`, `test/`, `hack/`):** Runs unit, integration, and multi-workspace conformance tests continuously.
* **Container packaging (`Dockerfile`, `Makefile`):** Ships reproducible container images and local build targets.
* **Clear governance & DCO (`GOVERNANCE.md`, `DCO`, `ADOPTERS.md`, `OWNERS_ALIASES`):** Matches Sharbh's zero-CLA DCO-only open-source philosophy cleanly.
* **Documentation & FAQ (`docs/`, `FAQ.md`, `SECURITY.md`):** Clarifies design boundaries beyond container-only Kubernetes workloads.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer loops pure Rust without control-plane servers, and treats **`Apache-2.0`** `kcp` strictly as an optional external **`Interop`** platform API target (`ADR-0008`).

```mermaid
flowchart LR
    TenantA["Tenant / Service A"] --> WS["kcp Logical Workspaces (pkg/ + staging/, v0.34.1, Apache-2.0)"]
    TenantB["Tenant / Service B"] --> WS
    Op["Platform Engineer (srx-policy)"] --> API["kcp API Server (cmd/)"]
    API --> WS
    Sharbh["Sharbh / srx-vault"] --> API
```

---

## Release Notes and Feature Evolution

* **`v0.34.1` (`2026-12-09`, pushed `2026-12-24`, `2,866` stars, `Apache-2.0`):** Parallel patch releases `v0.34.1` and `v0.33.8` shipped on `2026-12-09`.
* **Steady post-pivot community traction:** `487` forks and `153` open issues backed by `ADOPTERS.md` and `GOVERNANCE.md`.
* **DCO-only open posture:** Explicit `DCO` file matches Sharbh's clean-room **`Apache-2.0`** contribution model.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `config/`, `staging/`, `.goreleaser.yaml`, `.golangci.yaml`, `.prow.yaml`, `go.mod`, and `DCO`.
* **Security scope:** Isolate per-workspace kubeconfigs and OIDC tokens strictly inside `srx-vault`; validate cross-workspace `APIExport` bindings carefully under `srx-policy` to avoid tenant leakage.
* **Keybindings:** None; headless Kubernetes-like API control plane.

---

## Developer Workflow Analysis

1. **Pin pre-1.0 minor:** Lock platform integrations to exact `v0.34.x` or `v0.33.x` tags.
2. **Scope workspace kubeconfigs:** Keep separate tenant tokens vaulted inside `srx-vault`.
3. **Audit `APIExport` bindings:** Verify tenant isolation boundaries before exposing shared APIs.
4. **Track API receipts:** Log control-plane versions and workspace configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,866` stars, `487` forks, and `153` open issues on `kcp-dev/kcp` (`Apache-2.0`).
* **Logical workspace density and memory per workspace:** `Unmeasured` inside the Sharbh benchmark harness.
* **API watch fanout latency:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Cross-tenant boundary risk:** Misconfigured `APIExport` or root-workspace RBAC can expose metadata or mutate objects across logically isolated tenant workspaces.
* **Pre-1.0 churn (`v0.34.1`):** Rapid minor API evolution demands careful staging tests before upgrading production platform planes.
* **Conceptual learning curve:** Logical workspaces without built-in pod scheduling surprise teams expecting full standard Kubernetes out of the box.

---

## Architectural Trade-offs and Limitations

* **Containerless generic control planes vs. turnkey K8s:** Ideal for SaaS APIs and multi-tenant control planes, yet requires separate compute adapters if running pods.
* **Pre-1.0 innovation vs. ecosystem maturity:** Smaller install base (`2,866` stars) than full Kubernetes or `Karmada` (`5,798` stars).
* **External `Interop` vs. embedded Rust:** Sharbh keeps zero Go control-plane dependencies inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** + `DCO` multi-tenant plane (`2,866` stars, `v0.34.1`). | Pre-1.0 API churn (`v0.33.x`/`v0.34.x`). |
| Lightweight logical workspaces + reusable `staging/` Go packages. | No built-in pod runtime; smaller ecosystem than K8s. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for multi-tenant IDP and SaaS control-plane builders. | `vcluster` and `Karmada` capture traditional K8s multi-tenancy. |
| Dual-branch patch hygiene builds platform-team confidence. | Misconfigured `APIExport` RBAC risks cross-tenant leaks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kcp` as a focused **`Interop`** target for multi-tenant platform APIs while isolating per-workspace credentials inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | kcp (`v0.34.1`) | Karmada (`v1.19.2`) | vcluster (`vcluster`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (API server) | Go (federation) | Go (virtual K8s) | Pure Rust (`srxd`) |
| Multi-tenant unit | Logical workspace | Member clusters | Virtual control plane | Local repo/worktree |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund API-server/etcd infra and platform engineering maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants Kubernetes-style declarative APIs across thousands of lightweight tenants without running thousands of etcd clusters.
* **SaaS developer:** Wants familiar CRD/reconciler tooling decoupled from container scheduling.
* **Security operator:** Needs airtight workspace isolation, scoped OIDC tokens, and audited `APIExport` bindings.
* **Switching costs and lock-in:** Medium — standard CRD definitions stay reusable, while logical-workspace routing requires adaptation if moving to full Kubernetes clusters.

---

## STRIDE Threat Model

| Category | Risk in kcp (`v0.34.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen workspace token accesses sibling tenant | Store scoped OIDC tokens strictly in `srx-vault` |
| **Tampering** | Misconfigured `APIExport` mutates tenant CRDs | Require Git review and `srx-policy` gates |
| **Repudiation** | Unrecorded cross-workspace API binding | Log bindings & versions inside `srx-verify` |
| **Information Disclosure** | Root RBAC leaks tenant workspace listing | Enforce least-privilege RBAC per workspace |
| **Denial of Service** | Noisy tenant saturates shared API server | Apply API priority/fairness and rate limits |
| **Elevation of Privilege** | Agent accesses root logical workspace | Block root kubeconfigs from `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross-tenant RBAC leak | Critical | Low | Multi-tenant exposure | RBAC audit | Revoke binding and rotate tokens in `srx-vault` |
| Pre-1.0 minor breaks CRD schema | Medium | Medium | Reconciler halt | Staging conformance | Pin `v0.33.8` / `v0.34.1` cleanly |
| Noisy neighbor starves shared etcd | High | Low | API latency spike | APF metrics | Throttle offending workspace quota |
| Expectation mismatch (no pod scheduler) | Low | Medium | App fails to run | `FAQ.md` review | Attach target runtime cluster or `Karmada` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud platform builders, SaaS infra teams, and CNCF operator authors needing massive multi-tenancy. |
| **Positioning & Messaging** | Markets "Kubernetes-like control planes for form-factors and use-cases beyond Kubernetes" (`kcp.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kcp-dev/kcp` (`2,866` stars), `.goreleaser.yaml`, and Go `staging/` libraries. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); DCO-only open governance with no proprietary paywall. |
| **Sales Motion & Adoption Loop** | Platform teams embed `staging/` API machinery directly to cut multi-cluster etcd sprawl. |
| **Ecosystem, Partnerships & Moats** | Clean `DCO` + `GOVERNANCE.md`, unique workspace density, and dual-branch patch support. |
| **Retention, Expansion & Risks** | Deep custom API investment retains builders; pre-1.0 churn and smaller community slow mainstream adoption. |

### Sharbh Counter-GTM Playbook

* **Local-first simplicity:** Avoid imposing multi-tenant API servers on solo or local-first ADE workflows.
* **Vaulted tenant separation:** Store per-workspace kubeconfigs strictly inside `srx-vault`.
* **Receipt-backed API governance:** Verify `APIExport` changes in Git and log versions in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kcp Effective Today

* Offers a focused **`Apache-2.0`** + `DCO` platform (`2,866` stars, `487` forks, `v0.34.1`) enabling lightweight logical Kubernetes-like workspaces and reusable `staging/` packages.

### 2. How Sharbh Outperforms or Uses It

* **Optional platform `Interop`:** Keeps `srxd` pure Rust and cluster-free while supporting scoped remote workspace interaction (`ADR-0008`).
* **Strict tenant-token hygiene:** Keeps workspace creds inside `srx-vault` and blocks root-workspace writes via `srx-policy`.
* **Pinned version receipts:** Records exact `v0.34.x` / `v0.33.x` versions inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-tenant API servers for local developer workstations.
* Exposing root logical-workspace credentials to autonomous agents.
* Shipping pre-1.0 breaking churn without strict version pinning and staging conformance.

---

## Primary Sources

* [kcp-dev/kcp Repository (Apache-2.0)](https://github.com/kcp-dev/kcp)
* [kcp Official Site](https://kcp.io)
* [kcp `v0.34.1` Release Notes](https://github.com/kcp-dev/kcp/releases/tag/v0.34.1)
* [kcp `LICENSE` (Apache-2.0)](https://github.com/kcp-dev/kcp/blob/main/LICENSE)

---

## Cross-References

* [Karmada Dossier](../karmada/README.md)
* [vcluster Dossier](../vcluster/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
