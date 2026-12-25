# Harvester

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [harvester/harvester](https://github.com/harvester/harvester) *(`harvesterhci.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.26.4`, module `github.com/harvester/harvester` in `go.mod`) cloud-native HCI platform built on Kubernetes (`.github/`, `addons/`, `api/`, `ci/`, `cmd/`, `deploy/`, `docs/`, `enhancements/`, `hack/`, `misc/`, `package/`, `pkg/`, `scripts/`, `suse-virtualization/`, `tests/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Harvester** (`harvester/harvester`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `harvester/harvester` | SPDX `Apache-2.0` | release `v1.9.1` | stars `5,268` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Kubernetes CRD controllers, installer, and `harvester` API binaries (`cmd/`, `api/`, `pkg/`). Managed externally via `kubectl` and API. |
| **TUI** | Partial | Interactive bare-metal ISO installer console. |
| **Desktop GUI** | None | Headless HCI cluster platform. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Web management console integrated with [Rancher](../rancher/README.md) multi-cluster dashboards. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive management UI via Rancher integration. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `rancher/harvester` redirects on GitHub to `harvester/harvester`.
* **Multiple active release branches (`2026-11` to `2026-12`):** Stable `v1.9.1` (`2026-11-10`), maintenance `v1.8.3` (`2026-12-08`), and prerelease `v1.10.0-rc6` (`2026-12-21`).
* **Vendor `go.mod` `replace` pins:** Overrides `containerd v1.7.35`, `opencontainers/runc v1.1.14`, `cyphar/filepath-securejoin v0.3.6`, and `rancher/lasso v0.2.5`.
* **SUSE Virtualization lineage (`suse-virtualization/`):** Shares registration and installer code paths tied to `CVE-2025-71261` and `CVE-2025-62877`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes-native HCI stack (`api/`, `pkg/`, `addons/`):** Orchestrates bare-metal VMs and containers together over [KubeVirt](../kubevirt/README.md) and [Longhorn](../longhorn/README.md) storage CRDs.
* **Module toolchain (`go.mod`):** Declares `github.com/harvester/harvester` on `go 1.26.4` with `harvester/harvester-network-controller v1.10.0-rc5`.
* **Pinned runtime replaces (`go.mod`):** Carries explicit `replace` directives for `rancher/rancher`, `rancher/lasso v0.2.5`, `containerd v1.7.35`, `opencontainers/runc v1.1.14`, and `cyphar/filepath-securejoin v0.3.6`.
* **Add-ons & packaging (`addons/`, `deploy/`, `package/`):** Ships bundled networking, monitoring, and ISO artifact builders inside the repo.
* **SUSE Virtualization integration (`suse-virtualization/`):** Maintains enterprise registration hooks alongside upstream open-source HCI components.
* **VM action authz bypass (`CVE-2026-109910`):** High advisory (`GHSA-8p3v-4qq4-6rgf`, `2026-11-18`) lets read-only users perform VM lifecycle actions due to missing authorization checks.
* **Image clone webhook bypass (`CVE-2026-94289`):** High advisory (`GHSA-p8xv-g9x4-cfxj`, `2026-11-18`) allows cross-namespace VM image cloning and decryption due to missing webhook authorization.
* **Registration client MITM/DoS (`CVE-2025-71261`):** High advisory (`GHSA-pgh9-mpwc-8jjf`, `2026-04-28`) flags MITM and DoS flaws in the SUSE Virtualization Registration Client.
* **Default SSH password exposure (`CVE-2025-62877`):** Critical advisory (`GHSA-6g8q-hp2j-gvwv`, `2026-01-05`) reports OS default SSH login password exposure via the interactive installer.
* **Bare-metal ISO footprint vs. Rust ADE:** Targets dedicated server fleets running KVM, storage clusters, and OS images, far outside Sharbh's lightweight local daemon.
* **Why Sharbh uses it as Interop:** Sharbh targets external Harvester clusters strictly via Kubernetes/API contracts and audits `v1.9.1+` RBAC, webhook authz, and installer SSH hygiene inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Op["Operator / Rancher UI"] --> API["Harvester v1.9.1 API (Apache-2.0)"]
    API --> KV["KubeVirt VM Lifecycle"]
    API --> LH["Longhorn Storage and Webhooks"]
    API --> Net["harvester-network-controller"]
    API --> Srx["Sharbh srx-verify RBAC Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.9.1` (`2026-11-10`, pushed `2026-12-25`, `5,268` stars, `Apache-2.0`):** Latest stable `1.9.x` release publishing `amd64` ISO, `vmlinuz`, and rootfs artifacts on `releases.rancher.com`.
* **Parallel tracks:** Maintenance `v1.8.3` (`2026-12-08`) and prerelease `v1.10.0-rc6` (`2026-12-21`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/harvester/harvester`, `go 1.26.4`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `addons/`, `api/`, `cmd/`, `deploy/`, `enhancements/`, `misc/`, `package/`, `pkg/`, `suse-virtualization/`, `tests/`, `vendor/`.
* **Configuration surface:** Kubernetes CRDs, Harvester ISO installer answers, VM network configs, Longhorn volume settings, and Rancher RBAC bindings.
* **Keybindings:** Installer TUI navigation and Rancher web console shortcuts.

---

## Developer Workflow Analysis

1. **Pin patched releases (`v1.9.1+` / `v1.8.3+`):** Address `CVE-2026-109910`, `CVE-2026-94289`, `CVE-2025-71261`, and `CVE-2025-62877`.
2. **Audit read-only RBAC on VM actions:** Confirm read-only roles cannot mutate VM lifecycle APIs (`CVE-2026-109910`).
3. **Restrict cross-namespace image cloning:** Lock down encrypted VM image clone webhooks (`CVE-2026-94289`).
4. **Consume via external APIs from Sharbh:** Keep bare-metal hypervisor dependencies outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,268` stars on `harvester/harvester` (`Apache-2.0`), latest stable release `v1.9.1`.
* **VM boot latency, storage IOPS, and host RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2025-62877` / `GHSA-6g8q-hp2j-gvwv` (Critical, `2026-01-05`):** OS default SSH login password exposed via SUSE Virtualization interactive installer.
* **`CVE-2026-109910` / `GHSA-8p3v-4qq4-6rgf` (High, `2026-11-18`):** Missing authorization on VM action API allows read-only users to run VM lifecycle operations.
* **`CVE-2026-94289` / `GHSA-p8xv-g9x4-cfxj` (High, `2026-11-18`):** Missing authorization in VM image clone webhook allows cross-namespace cloning and decryption.
* **`CVE-2025-71261` / `GHSA-pgh9-mpwc-8jjf` (High, `2026-04-28`):** SUSE Virtualization Registration Client vulnerable to MITM and DoS.
* **User pain points:** Heavy `go.mod` `replace` matrix pinning older `containerd v1.7.35` / `runc v1.1.14`, upgrade coupling with Rancher/Longhorn, and two `2026-11-18` missing-authz CVEs.

---

## Architectural Trade-offs and Limitations

* **Turnkey Kubernetes HCI vs. dependency lag:** Bundling KVM, KubeVirt, Longhorn, and Rancher into one ISO lowers bare-metal setup effort, yet `go.mod` replaces freeze core dependencies (`containerd v1.7.35`, `runc v1.1.14`) behind standalone upstream releases.
* **External infra boundary:** Sharbh never embeds Harvester; it audits external HCI clusters strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` bare-metal HCI (`5,268` stars, `v1.9.1`) unifying VMs and containers on K8s. | Two `2026-11-18` High missing-authz CVEs plus Critical installer SSH exposure (`CVE-2025-62877`). |
| Tight integration with [Rancher](../rancher/README.md), [KubeVirt](../kubevirt/README.md), and [Longhorn](../longhorn/README.md). | Heavy `go.mod` `replace` pins freeze `containerd v1.7.35` and `runc v1.1.14` behind upstream. |

| Opportunities | Threats |
| :--- | :--- |
| Open-source alternative to proprietary bare-metal virtualization suites. | Direct [KubeVirt](../kubevirt/README.md) + [Talos Linux](../talos/README.md) stacks trim coupling and pinned-dep lag. |
| Declarative VM/storage CRDs map cleanly onto `srx-verify` cluster audits. | Repeated missing-authz bugs erode multi-tenant virtualization trust. |

* **Strategic takeaway:** Keep Harvester as an external `Apache-2.0` `Interop` HCI target, auditing action-API authz, image-clone webhooks, and installer SSH defaults inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Harvester (`v1.9.1`) | KubeVirt (`v1.10.0`) | Talos Linux (`v1.15.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external OS) | Clean-room `Apache-2.0` core |
| Layer | Full HCI ISO + UI | K8s VM CRD operator | Immutable K8s OS | Pure-Rust ADE daemon |
| Storage bundled | Longhorn integration | External CSI | Minimal host | Local workspace |
| Pricing / cost | `$0` OSS / SUSE support | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for bare-metal NVMe/RAM hardware, cluster upgrades, and optional SUSE Virtualization support.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data-center operator:** Wants an `Apache-2.0` bare-metal HCI appliance replacing legacy hypervisors while unifying VMs and Kubernetes.
* **Platform engineer:** Wants declarative VM, network, and Longhorn storage CRDs managed from [Rancher](../rancher/README.md).
* **Security engineer:** Wants strict authorization on VM actions (`CVE-2026-109910`) and encrypted image clone webhooks (`CVE-2026-94289`).
* **Switching costs and lock-in:** Low for standard K8s containers, high for bare-metal VM disk layouts and Rancher/Longhorn coupling; upgrade and authz friction can drive churn toward direct [KubeVirt](../kubevirt/README.md) or [Talos Linux](../talos/README.md) stacks.

---

## STRIDE Threat Model

| Category | Risk in Harvester (`v1.9.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | MITM on registration client (`CVE-2025-71261`) | Require pinned TLS and verify endpoints |
| **Tampering** | Cross-namespace image clone (`CVE-2026-94289`) | Restrict clone webhooks and namespace RBAC |
| **Repudiation** | Unlogged VM lifecycle actions | Emit external K8s audit events |
| **Information Disclosure** | Default SSH password / decrypted images | Rotate installer creds; lock encryption keys |
| **Denial of Service** | Registration DoS or unauthorized VM stops | Restrict read-only roles (`CVE-2026-109910`) |
| **Elevation of Privilege** | Read-only user triggers VM mutations | Enforce explicit action-level authz checks |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Installer default SSH exposure (`CVE-2025-62877`) | Critical | Low | Full bare-metal host login | Host SSH/config audit | Disable password SSH; rotate creds; patch |
| Read-only VM action authz (`CVE-2026-109910`) | High | Medium | Unauthorized VM power/ops | RBAC probe test | Upgrade to patched build; tighten RBAC |
| Cross-ns image clone (`CVE-2026-94289`) | High | Low | Encrypted VM image leak | Webhook policy audit | Patch webhook authz; scope secrets |
| Pinned `containerd v1.7.35` lag | Medium | Medium | Inherited runtime CVEs | SBOM / `go.mod` check | Track upstream HCI patch releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, edge operators, and IT teams replacing proprietary VM hypervisors on bare metal. |
| **Positioning & Messaging** | Markets "open source hyperconverged infrastructure (HCI) software built on Kubernetes" (`harvesterhci.io`, `v1.9.1`). |
| **Distribution & Acquisition Channels** | Distributed via `harvester/harvester` (`5,268` stars), ISO downloads on `releases.rancher.com`, and SUSE ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); SUSE Virtualization sells enterprise support (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bare-metal VMware-replacement evaluations drive Rancher + Harvester bundle adoption. |
| **Ecosystem, Partnerships & Moats** | Deep Rancher/SUSE/Longhorn/KubeVirt integration and turnkey ISO UX. |
| **Retention, Expansion & Risks** | Bare-metal VM storage retains fleets; `2026-11-18` authz CVEs and pinned deps test security teams. |

### Sharbh Counter-GTM Playbook

* **Fail-closed action authorization:** Mirror `CVE-2026-109910` and `CVE-2026-94289` by checking explicit action permissions on every mutation and webhook (`srx-policy`, `ADR-0008`).
* **Zero default passwords:** Never generate or display hardcoded installer login passwords (`CVE-2025-62877`).
* **Fresh dependency posture:** Keep Sharbh free of years-old `replace` pins that lag runtime security fixes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Harvester Effective Today

* Packages KubeVirt, Longhorn, networking, and Rancher dashboards into an `Apache-2.0` bare-metal HCI appliance (`5,268` stars, `v1.9.1`).

### 2. How Sharbh Outperforms or Uses It

* **External HCI audit:** Checks VM action RBAC, clone webhook authz, and patch floors inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Strict verb-level policy:** Rejects read-only identities attempting lifecycle mutations or cross-namespace reads.
* **Lightweight core:** Keeps bare-metal virtualization infrastructure strictly external to Sharbh's pure-Rust ADE.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Missing authorization checks on mutation subresources and clone webhooks (`CVE-2026-109910`, `CVE-2026-94289`).
* Exposing default SSH login credentials during interactive setup (`CVE-2025-62877`).
* Carrying long-lived `go.mod` `replace` pins behind upstream runtime patch lines (`containerd v1.7.35`, `runc v1.1.14`).

---

## Primary Sources

* [harvester/harvester Repository (Apache-2.0)](https://github.com/harvester/harvester)
* [Harvester Official Site](https://harvesterhci.io/)
* [Harvester `v1.9.1` Release Notes](https://github.com/harvester/harvester/releases/tag/v1.9.1)
* [GHSA-8p3v-4qq4-6rgf (`CVE-2026-109910` VM Action API Authz)](https://github.com/harvester/harvester/security/advisories/GHSA-8p3v-4qq4-6rgf)
* [GHSA-p8xv-g9x4-cfxj (`CVE-2026-94289` Image Clone Webhook)](https://github.com/harvester/harvester/security/advisories/GHSA-p8xv-g9x4-cfxj)
* [GHSA-pgh9-mpwc-8jjf (`CVE-2025-71261` Registration MITM/DoS)](https://github.com/harvester/harvester/security/advisories/GHSA-pgh9-mpwc-8jjf)
* [GHSA-6g8q-hp2j-gvwv (`CVE-2025-62877` Default SSH Password)](https://github.com/harvester/harvester/security/advisories/GHSA-6g8q-hp2j-gvwv)

---

## Cross-References

* [Rancher Dossier](../rancher/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [Longhorn Dossier](../longhorn/README.md)
* [Talos Linux Dossier](../talos/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
