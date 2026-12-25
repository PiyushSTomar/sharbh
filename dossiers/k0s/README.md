# k0s

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [k0sproject/k0s](https://github.com/k0sproject/k0s) *(`docs.k0sproject.io`)*
* **Access & License:** Open-source, **Apache-2.0** (code; `docs/` under **`CC-BY-SA-4.0`** per `LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0` in `go.mod`; built with `go 1.27.5` in `v1.37.4+k0s.0`) single-binary Kubernetes distribution (`.github/`, `build/`, `cmd/`, `docs/`, `embedded-bins/`, `hack/`, `internal/`, `inttest/`, `pkg/`, `static/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **k0s** (`k0sproject/k0s`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k0sproject/k0s` | SPDX `NOASSERTION` | release `v1.37.4+k0s.0` | stars `6,653` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Single `k0s` binary (`cmd/`, `pkg/`) managing controller, worker, install, token, backup, and reset operations. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes distribution. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No bundled OSS admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Split `docs/` license (`LICENSE`):** Code outside `docs/` ships under `Apache-2.0`, while `docs/` content uses `CC-BY-SA-4.0` (causing GitHub to report `NOASSERTION`).
* **Embedded component binaries (`embedded-bins/`):** Packages runtime binaries directly inside the `k0s` single-binary distribution.
* **Three coordinated release lines (`2026-12-11`):** Upstream published `v1.37.4+k0s.0`, `v1.36.8+k0s.0`, and `v1.35.12+k0s.0` simultaneously.
* **Minimal base image layout (`#9064`):** `v1.37.4+k0s.0` builds the `k0s` container image from a minimal base layout.

---

## Core Concepts and Technical Mechanisms

* **Single-binary Kubernetes distribution (`cmd/`, `embedded-bins/`):** Bundles control-plane and worker components with zero host OS package dependencies.
* **Isolated control plane:** Runs API server, scheduler, and controller manager cleanly separated from worker workloads.
* **Runtime dependencies (`go.mod`):** Pulls `containerd/v2` (`v2.3.9`), `containerd/cgroups/v3` (`v3.1.3`), `cilium/ebpf` (`v0.22.0`), and `cloudflare/cfssl` (`v1.7.2`).
* **Go `1.27.5` security rebuild (`v1.37.4+k0s.0`, `#9053`):** Bumps Go to `v1.27.5` and `golang.org/x/crypto` to `0.59.0` (`#9039`).
* **Component image bumps (`v1.37.4+k0s.0`):** Updates Quay images for CoreDNS `v1.14.7-k0s.3` (`#9078`), kube-router `v2.11.2-iptables1.8.13-k0s.1` (`#9079`), envoy-distroless `v1.39.6-k0s.1` (`#9085`), and Traefik `v3.7.21-k0s.0`.
* **Minimal container layout (`v1.37.4+k0s.0`, `#9064`):** Trims unnecessary OS layers from published `k0s` container images.
* **Integration test harness (`inttest/`):** Validates multi-node clusters, upgrades, and network stacks automatically.
* **Arbitrary SAN kubelet cert flaw (`GHSA-qjgc-wmg7-3jc3`, `2026-09-19`):** High-severity advisory reports `k0s` issued kubelet serving certificates for arbitrary SANs to any node.
* **SSRF advisory (`GHSA-3588-pcxv-rx45`, `KLSA-00466`, `2026-08-31`):** Medium-severity advisory covers server-side request forgery in `k0s`.
* **Split license hygiene (`LICENSE`):** Code uses `Apache-2.0`; exclude `docs/` (`CC-BY-SA-4.0`) from code redistribution.
* **Why Sharbh uses it as Interop:** Sharbh targets external `k0s` clusters read-only (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), auditing certificate SAN issuance, version pins, and network exposure without bundling Kubernetes binaries.

```mermaid
flowchart LR
    Bin["k0s Single Binary (v1.37.4+k0s.0)"] --> CP["Control Plane + embedded-bins/"]
    Bin --> Wk["Worker (containerd v2.3.9 + kube-router)"]
    CP --> Srx["Sharbh srx-verify Cert and Cluster Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.37.4+k0s.0` (`2026-12-11`, pushed `2026-12-24`, `6,653` stars, `Apache-2.0` code / `CC-BY-SA-4.0` docs):** Bumped Go to `v1.27.5` (`#9053`), `golang.org/x/crypto` to `0.59.0` (`#9039`), minimal image base layout (`#9064`), CoreDNS `v1.14.7-k0s.3` (`#9078`), kube-router `v2.11.2-iptables1.8.13-k0s.1` (`#9079`), envoy-distroless `v1.39.6-k0s.1` (`#9085`), and Traefik `v3.7.21-k0s.0`.
* **Parallel maintenance lines:** `v1.36.8+k0s.0` and `v1.35.12+k0s.0` also shipped on `2026-12-11`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/k0sproject/k0s`, `go 1.27.0`, `containerd/v2 v2.3.9`, `cilium/ebpf v0.22.0`, `cloudflare/cfssl v1.7.2`, `LICENSE` (`Apache-2.0` code).
* **Repository layout:** `build/`, `cmd/`, `docs/`, `embedded-bins/`, `hack/`, `internal/`, `inttest/`, `pkg/`, `static/`.
* **Configuration surface:** `k0s.yaml` cluster config, join tokens, CoreDNS/kube-router/Traefik add-ons, and CSR certificate policies.
* **Keybindings:** None (CLI binary and Kubernetes API).

---

## Developer Workflow Analysis

1. **Pin `v1.37.4+k0s.0` (or `v1.36.8+`/`v1.35.12+`):** Pick up Go `1.27.5`, `x/crypto` `0.59.0`, and post-`2026-09` certificate fixes.
2. **Audit kubelet serving certificate SANs:** Verify nodes cannot request arbitrary SANs (`GHSA-qjgc-wmg7-3jc3`).
3. **Restrict outbound controller egress:** Reduce blast radius from SSRF issues (`GHSA-3588-pcxv-rx45`).
4. **Keep clusters external to Sharbh:** Target `k0s` beside [k3s](../k3s/README.md) or [kind](../kind/README.md) via `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,653` stars on `k0sproject/k0s` (`Apache-2.0` code), release `v1.37.4+k0s.0`.
* **Cluster bootstrap time and idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-qjgc-wmg7-3jc3` (High, `2026-09-19`):** `k0s` issues kubelet serving certificates for arbitrary SANs to any node.
* **`GHSA-3588-pcxv-rx45` / `KLSA-00466` (Medium, `2026-08-31`):** Server-side request forgery vulnerability in `k0s`.
* **User pain points:** Large single-binary footprint containing embedded runtimes, `CC-BY-SA-4.0` mixed `docs/` directory (`NOASSERTION` SPDX), and cert-signing authority hardening.

---

## Architectural Trade-offs and Limitations

* **Zero-dependency single binary vs. embedded binary maintenance:** Simplifies edge and bare-metal installs, yet bundles CoreDNS, containerd, kube-router, Envoy, and Traefik updates into every `k0s` patch cycle.
* **External target only:** Sharbh never embeds Kubernetes binaries inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` code base (`6,653` stars, `v1.37.4+k0s.0`) with zero OS package prerequisites. | High-severity `2026-09-19` arbitrary SAN cert-issuance flaw (`GHSA-qjgc-wmg7-3jc3`). |
| Active three-line maintenance (`1.37`, `1.36`, `1.35`) with minimal base images (`#9064`). | Mixed `docs/` (`CC-BY-SA-4.0`) triggers `NOASSERTION` SPDX scanners; smaller ecosystem than [k3s](../k3s/README.md). |

| Opportunities | Threats |
| :--- | :--- |
| Strong lightweight alternative to [k3s](../k3s/README.md) for running [KubeVirt](../kubevirt/README.md) or [Velero](../velero/README.md). | [k3s](../k3s/README.md) owns far larger mindshare and community tooling. |
| Minimal image layout (`#9064`) reduces container CVE surface. | Bundled sub-component bumps lag upstream if operators skip patch releases. |

* **Strategic takeaway:** Keep `k0s` strictly as external `Apache-2.0` `Interop`, enforcing post-`2026-09` releases and SAN-signing audits inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | k0s (`v1.37.4+k0s.0`) | k3s (`Interop`) | kind (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` code (`docs/` CC-BY-SA) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Distribution | Single binary + `embedded-bins/` | Single binary | Docker-in-Docker CLI | Pure-Rust ADE daemon |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Airgap bundle supported | Airgap supported | Preload images | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; binary/image mirror upgrades and cert lifecycle ops represent primary effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge and platform engineer:** Wants a single-binary Kubernetes distribution free of host distro package conflicts.
* **Security operator:** Wants strict node CSR SAN validation (`GHSA-qjgc-wmg7-3jc3`) and Go `1.27.5` builds (`#9053`).
* **CI/CD team:** Wants reproducible multi-node test clusters via `inttest/`-style automation.
* **Switching costs and lock-in:** Low for standard Kubernetes manifests; moderate for `k0s.yaml` config and upgrade automation compared to [k3s](../k3s/README.md).

---

## STRIDE Threat Model

| Category | Risk in k0s (`v1.37.4+k0s.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Arbitrary SAN kubelet certs (`GHSA-qjgc-wmg7-3jc3`) | Require patched `v1.37.4+k0s.0` + audit CSRs |
| **Tampering** | Compromised join tokens or manifests | Short token TTLs + Git-signed configs |
| **Repudiation** | Unaudited embedded-binary updates | Verify checksums and pinned Quay digests |
| **Information Disclosure** | SSRF metadata leak (`GHSA-3588-pcxv-rx45`) | Block controller egress to metadata IPs |
| **Denial of Service** | Unpatched `x/crypto` or kube-router bugs | Track `v1.37.4+k0s.0` (`#9039`, `#9079`) |
| **Elevation of Privilege** | Spoofed node serving certificate | Restrict node identity + enforce RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Arbitrary SAN cert issuance (`GHSA-qjgc-wmg7-3jc3`) | High | Medium | Node/API impersonation | CSR + version audit | Rotate certs; upgrade past `2026-09-19` |
| Controller SSRF (`GHSA-3588-pcxv-rx45`) | Medium | Low | Internal network probe | Egress policy alert | Upgrade + enforce egress firewall |
| Embedded sub-component CVE lag | Medium | Medium | Outdated Envoy/CoreDNS/Traefik | SBOM / image scan | Upgrade to latest `+k0s.0` patch |
| Mixed `docs/` license confusion | Low | Low | SPDX scanner warning | `cargo xtask` check | Exclude `docs/` from code artifacts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge, telco, and platform teams seeking minimal-friction Kubernetes with isolated control planes. |
| **Positioning & Messaging** | Markets "The Zero Friction Kubernetes" (`docs.k0sproject.io`, `v1.37.4+k0s.0`). |
| **Distribution & Acquisition Channels** | Distributed via `k0sproject/k0s` (`6,653` stars), CNCF ecosystem, and Quay images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial support ARR undisclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Technical evaluation: ops teams pick single-binary simplicity over multi-package kubeadm setups. |
| **Ecosystem, Partnerships & Moats** | Clean control-plane isolation and multi-branch LTS maintenance (`1.35`–`1.37`). |
| **Retention, Expansion & Risks** | Operational simplicity retains fleets; [k3s](../k3s/README.md) dominates mindshare. |

### Sharbh Counter-GTM Playbook

* **Cluster target neutrality:** Support external `k0s`, [k3s](../k3s/README.md), and [kind](../kind/README.md) clusters identically via `srx-verify`.
* **CSR SAN strictness:** Apply `GHSA-qjgc-wmg7-3jc3` lessons — validate exact node identity on every cert issuance (`srx-policy`, `ADR-0008`).
* **Zero bundled K8s runtime:** Keep `k0s` binaries outside Sharbh workstations (`srxd`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes k0s Effective Today

* Packages an isolated Kubernetes control plane into one `Apache-2.0` binary (`v1.37.4+k0s.0`, `6,653` stars) with minimal base images (`#9064`).

### 2. How Sharbh Outperforms or Uses It

* **Cert-SAN verification lesson:** `srx-verify` checks CSR policies and forbids arbitrary SAN grants (`srx-policy`, `srxd`, `ADR-0008`).
* **External target only:** Runs workloads remotely on `k0s` without inflating local ADE memory budgets.
* **Clean SPDX auditing:** Tracks mixed `docs/` (`CC-BY-SA-4.0`) boundaries explicitly so code stays pure `Apache-2.0`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Issuing serving certificates containing arbitrary caller-requested SANs (`GHSA-qjgc-wmg7-3jc3`).
* Bundling docs under `CC-BY-SA-4.0` inside a root repo without clean SPDX separation.
* Shipping large monolithic binaries embedding multiple third-party server runtimes.

---

## Primary Sources

* [k0sproject/k0s Repository (Apache-2.0 Code)](https://github.com/k0sproject/k0s)
* [k0s Official Documentation](https://docs.k0sproject.io)
* [k0s `v1.37.4+k0s.0` Release Notes](https://github.com/k0sproject/k0s/releases/tag/v1.37.4+k0s.0)
* [GHSA-qjgc-wmg7-3jc3 (Arbitrary SAN Kubelet Certs)](https://github.com/k0sproject/k0s/security/advisories/GHSA-qjgc-wmg7-3jc3)
* [GHSA-3588-pcxv-rx45 (`KLSA-00466` SSRF)](https://github.com/k0sproject/k0s/security/advisories/GHSA-3588-pcxv-rx45)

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
