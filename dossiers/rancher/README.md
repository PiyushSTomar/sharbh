# Rancher

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [rancher/rancher](https://github.com/rancher/rancher) *(`rancher.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.5`) multi-cluster Kubernetes management platform (`.github/`, `chart/`, `cleanup/`, `cmd/`, `dev-scripts/`, `docs/`, `gotools/`, `hack/`, `internal/`, `package/`, `pkg/`, `scripts/`, `tests/`, `updatecli/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rancher** (`rancher/rancher`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rancher/rancher` | SPDX `Apache-2.0` | release `v2.16.0` | stars `26,493` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Rancher server binary (`cmd/`, `pkg/`), Helm chart installer (`chart/`), and Kubernetes API/kubeconfig access. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Server platform; separate Rancher Desktop app lives outside this repo. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Full browser-based multi-cluster management console and auth/RBAC dashboard. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | Partial | Responsive web console; desktop-first layout. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **AD FS upgrade hazard (`v2.16.0`, `#48655`):** Upgrading to `v2.10.1+` breaks AD FS metadata signature cert refresh automatically — operators must update Relying Party Trust manually.
* **Three active lines (`2026-11`–`2026-12`):** Latest GitHub release is `v2.16.0` (`2026-11-30`), alongside maintenance patches `v2.15.5` (`2026-12-17`) and `v2.14.9` (`2026-12-16`).
* **Maintained dependency forks (`go.mod`):** Replaces `crewjam/saml` with `rancher/saml v0.4.14-rancher3`, `knative/pkg` with `rancher/pkg`, and `gopkg.in/yaml` with `go.yaml.in/yaml`.
* **2026 security advisory burst:** Six advisories landed between `2026-08-28` and `2026-10-29`, including Critical stored XSS (`CVE-2026-88804`).

---

## Core Concepts and Technical Mechanisms

* **Multi-cluster control plane (`pkg/apis/`, `pkg/client/`, `pkg/plan/`):** Centralizes auth, RBAC, provisioning, and Helm catalog operations across downstream Kubernetes clusters.
* **Management-cluster shell and proxy:** Exposes authenticated browser shell endpoints and a metadata proxy to managed clusters.
* **Go `1.27.5` baseline (`go.mod`):** Replaces legacy `gopkg.in/yaml.v2`/`.v3` with `go.yaml.in/yaml` and uses local replaces for `./pkg/apis`, `./pkg/client`, and `./pkg/plan`.
* **Unauthenticated stored XSS (`CVE-2026-88804`, `GHSA-992f-xh8r-jg2f`):** Critical `2026-09-23` flaw allowed unauthenticated updates to public UI settings leading to stored XSS.
* **Meta proxy SSRF (`CVE-2026-88809`, `GHSA-f9gf-wh3x-jx3v`):** High-severity `2026-10-29` flaw bypassed the Rancher meta proxy allowlist for SSRF.
* **Credential leak via meta proxy (`CVE-2026-88811`, `GHSA-x82x-2qj6-5rm2`):** High-severity `2026-10-29` flaw disclosed Rancher credentials to third-party hosts.
* **Unrevoked logout sessions (`CVE-2026-88805`, `GHSA-6vpq-mf48-9794`):** High-severity `2026-09-23` flaw failed to revoke sessions server-side on logout.
* **Cross-user token disclosure (`CVE-2026-75035`, `GHSA-h923-rr66-g2w5`):** High-severity `2026-08-28` flaw bypassed label selectors inside the ext Token API.
* **Local cluster shell bypass (`CVE-2026-104623`, `GHSA-8x6f-2v58-x6p7`):** Medium-severity `2026-10-29` flaw let unauthorized users spawn a shell pod on the management cluster.
* **AD FS metadata issue (`#48655`):** `v2.16.0` flags manual Relying Party Trust certificate updates for AD FS users.
* **Why Sharbh uses it as Interop:** Sharbh targets external Rancher-managed clusters read-only (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), auditing RBAC, logout revocation, and meta-proxy exposure without embedding Go management planes.

```mermaid
flowchart LR
    Admin["Browser / CLI Admin"] --> Rancher["Rancher v2.16.0 (Apache-2.0)"]
    Rancher --> Clusters["Downstream K8s Clusters (k3s / CAPI)"]
    Rancher --> Srx["Sharbh srx-verify RBAC and CVE Audit"]
```

---

## Release Notes and Feature Evolution

* **`v2.16.0` (`2026-11-30`, pushed `2026-12-25`, `26,493` stars, `Apache-2.0`):** Latest minor community release with explicit AD FS upgrade guidance (`#48655`).
* **Maintenance patches (`2026-12`):** `v2.15.5` (`2026-12-17`) and `v2.14.9` (`2026-12-16`) maintain supported prior minors.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/rancher/rancher`, `go 1.27.5`, forks `rancher/saml`, `rancher/pkg`, `go.yaml.in/yaml`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `chart/`, `cleanup/`, `cmd/`, `dev-scripts/`, `docs/`, `gotools/`, `hack/`, `internal/`, `package/`, `pkg/`, `scripts/`, `tests/`, `updatecli/`.
* **Configuration surface:** Helm `chart/` values, auth provider settings (AD FS/OIDC/SAML), ext Token API policies, and meta proxy allowlists.
* **Keybindings:** Browser admin console only.

---

## Developer Workflow Analysis

1. **Pin patched `2026-11+` releases:** Confirm upgrades close `CVE-2026-88804` through `CVE-2026-104623`.
2. **Validate AD FS Relying Party Trust (`#48655`):** Manually verify signing certs after upgrading from pre-`v2.10.1`.
3. **Restrict management-cluster shell access:** Lock down shell-pod RBAC on the local management cluster (`CVE-2026-104623`).
4. **Keep Rancher external to Sharbh:** Inspect downstream kubeconfigs and RBAC read-only via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,493` stars on `rancher/rancher` (`Apache-2.0`), release `v2.16.0`.
* **Management cluster RSS and sync latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-88804` / `GHSA-992f-xh8r-jg2f` (Critical, `2026-09-23`):** Unauthenticated update of public UI settings leading to stored XSS.
* **`CVE-2026-88809` / `GHSA-f9gf-wh3x-jx3v` (High, `2026-10-29`):** Meta proxy allowlist bypass leading to SSRF.
* **`CVE-2026-88811` / `GHSA-x82x-2qj6-5rm2` (High, `2026-10-29`):** Credentials disclosed to third-party hosts by meta proxy.
* **`CVE-2026-88805` / `GHSA-6vpq-mf48-9794` (High, `2026-09-23`):** Session not revoked server-side on logout.
* **`CVE-2026-75035` / `GHSA-h923-rr66-g2w5` (High, `2026-08-28`):** Cross-user token disclosure via ext Token API label-selector bypass.
* **`CVE-2026-104623` / `GHSA-8x6f-2v58-x6p7` (Medium, `2026-10-29`):** Local cluster shell endpoint authz bypass.
* **User pain points:** Broad central blast radius across managed clusters, frequent high-severity `2026` auth/proxy CVEs, and manual AD FS upgrade steps (`#48655`).

---

## Architectural Trade-offs and Limitations

* **Turnkey multi-cluster web console vs. central blast radius:** Simplifies RBAC and Helm fleet ops across [k3s](../k3s/README.md) and [Cluster API](../cluster-api/README.md) fleets, yet concentrates admin tokens behind a large surface hit by six `2026` advisories.
* **External platform only:** Sharbh embeds zero Go management planes inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` multi-cluster manager (`26,493` stars, `v2.16.0`) with polished web UX and Helm catalogs. | Six `2026` advisories (1 Critical XSS, 4 High SSRF/cred/logout/token flaws, 1 Medium shell bypass). |
| Active parallel maintenance (`v2.16.0`, `v2.15.5`, `v2.14.9`) paired tightly with [k3s](../k3s/README.md). | Heavy Go replace-fork maintenance (`go.mod`) and manual AD FS upgrade steps (`#48655`). |

| Opportunities | Threats |
| :--- | :--- |
| Natural UI layer over [k3s](../k3s/README.md), [k0s](../k0s/README.md), and [KubeVirt](../kubevirt/README.md) clusters. | Declarative GitOps + [Cluster API](../cluster-api/README.md) avoids centralized web-proxy blast radius. |
| Strong enterprise RBAC adoption fuels self-hosted Kubernetes fleets. | Recurring auth/proxy CVEs push security-strict teams toward CLI/GitOps-only ops. |

* **Strategic takeaway:** Keep Rancher strictly as external `Apache-2.0` `Interop`, enforcing patched releases, logout revocation checks, and shell RBAC audits in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Rancher (`v2.16.0`) | Cluster API (`v1.15.1`) | k3s (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Focus | Multi-cluster UI + RBAC | Declarative lifecycle CRDs | Single-node/edge K8s | Pure-Rust ADE daemon |
| Built-in Web UI | Full | None | None | Local-first native UI |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; management cluster sizing, SAML/AD FS care, and rapid CVE patching dominate ops effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineering team:** Wants a single browser console managing RBAC and Helm apps across dozens of clusters.
* **Security operator:** Wants server-side logout revocation (`CVE-2026-88805`), strict meta-proxy allowlists (`CVE-2026-88809`), and shell isolation (`CVE-2026-104623`).
* **Identity admin:** Wants reliable AD FS/SAML upgrades without manual cert re-import (`#48655`).
* **Switching costs and lock-in:** Low for standard workload manifests, moderate for Rancher Projects/RBAC wrappers; `2026` CVE churn motivates shifts toward pure [Cluster API](../cluster-api/README.md) GitOps.

---

## STRIDE Threat Model

| Category | Risk in Rancher (`v2.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unrevoked logout sessions (`CVE-2026-88805`) | Enforce server-side session revocation |
| **Tampering** | Public UI setting stored XSS (`CVE-2026-88804`) | Require auth on every mutable setting |
| **Repudiation** | Untracked shell-pod execution | Audit cluster shell access in `srx-verify` |
| **Information Disclosure** | Token label bypass, proxy cred leak | Never forward creds across untrusted hosts |
| **Denial of Service** | Meta proxy SSRF abuse (`CVE-2026-88809`) | Enforce strict egress allowlists |
| **Elevation of Privilege** | Management shell bypass (`CVE-2026-104623`) | Deny unauthorized shell RBAC strictly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Public UI XSS (`CVE-2026-88804`) | Critical | Medium | Management admin takeover | Version + advisory audit | Upgrade past `2026-09-23`; rotate tokens |
| Meta proxy cred leak (`CVE-2026-88811`) | High | Low | Credential theft | Egress + proxy audit | Patch; rotate exposed credentials |
| Token selector bypass (`CVE-2026-75035`) | High | Low | Cross-user token read | API audit logs | Upgrade past `2026-08-28`; revoke tokens |
| Broken AD FS cert refresh (`#48655`) | Medium | Medium | SSO login outage | Auth error logs | Update Relying Party Trust cert manually |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises running multi-cluster Kubernetes needing turnkey RBAC, SSO, and browser management. |
| **Positioning & Messaging** | Markets "Complete container management platform" (`rancher.com`, `v2.16.0`) under `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `rancher/rancher` (`26,493` stars), Helm charts, and commercial SUSE/Rancher Prime. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise support contracts undisclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption paired with [k3s](../k3s/README.md) converting into commercial enterprise support. |
| **Ecosystem, Partnerships & Moats** | Broad multi-cloud management UI, [k3s](../k3s/README.md) pairing, and Helm app catalog. |
| **Retention, Expansion & Risks** | Project/RBAC ergonomics retain fleets; `2026` CVE volume and GitOps-only peers add risk. |

### Sharbh Counter-GTM Playbook

* **Session-and-proxy lessons:** Enforce server-side logout revocation and never forward auth headers to third-party hosts (`srx-policy`, `srxd`, `ADR-0008`).
* **External read-only audit:** Validate Rancher versions, shell RBAC, and cluster configs in `srx-verify`.
* **Zero control-plane bloat:** Keep Go management UIs outside Sharbh workstations.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Rancher Effective Today

* Centralizes multi-cluster Kubernetes RBAC, Helm catalogs, and SSO behind one `Apache-2.0` console (`26,493` stars, `v2.16.0`).

### 2. How Sharbh Outperforms or Uses It

* **Fail-closed session hygiene:** Revokes sessions server-side on logout and blocks unauthenticated writes to settings (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Credential-stripping proxy rule:** Never leaks auth headers across arbitrary proxy targets (`CVE-2026-88811`).
* **External cluster target:** Audits downstream clusters without bundling Rancher into `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing unauthenticated writes to public UI configuration endpoints (`CVE-2026-88804`).
* Leaving logged-out session tokens valid server-side (`CVE-2026-88805`).
* Bypassing API access checks via caller-controlled label selectors (`CVE-2026-75035`).

---

## Primary Sources

* [rancher/rancher Repository (Apache-2.0)](https://github.com/rancher/rancher)
* [Rancher Official Website](http://rancher.com)
* [Rancher `v2.16.0` Release Notes](https://github.com/rancher/rancher/releases/tag/v2.16.0)
* [GHSA-992f-xh8r-jg2f (`CVE-2026-88804`)](https://github.com/rancher/rancher/security/advisories/GHSA-992f-xh8r-jg2f)
* [GHSA-f9gf-wh3x-jx3v (`CVE-2026-88809`)](https://github.com/rancher/rancher/security/advisories/GHSA-f9gf-wh3x-jx3v)
* [GHSA-x82x-2qj6-5rm2 (`CVE-2026-88811`)](https://github.com/rancher/rancher/security/advisories/GHSA-x82x-2qj6-5rm2)
* [GHSA-6vpq-mf48-9794 (`CVE-2026-88805`)](https://github.com/rancher/rancher/security/advisories/GHSA-6vpq-mf48-9794)
* [GHSA-h923-rr66-g2w5 (`CVE-2026-75035`)](https://github.com/rancher/rancher/security/advisories/GHSA-h923-rr66-g2w5)
* [GHSA-8x6f-2v58-x6p7 (`CVE-2026-104623`)](https://github.com/rancher/rancher/security/advisories/GHSA-8x6f-2v58-x6p7)

---

## Cross-References

* [k3s Dossier](../k3s/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [k0s Dossier](../k0s/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [Velero Dossier](../velero/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
