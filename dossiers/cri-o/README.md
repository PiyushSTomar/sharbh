# CRI-O

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [cri-o/cri-o](https://github.com/cri-o/cri-o) *(`cri-o.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.3`, toolchain `go1.27.4` in `go.mod`) Kubernetes-focused OCI container runtime (`.github/`, `.muse/`, `cmd/`, `completions/`, `contrib/`, `docs/`, `hack/`, `internal/`, `logo/`, `nix/`, `pinns/`, `pkg/`, `scripts/`, `security/`, `server/`, `test/`, `tutorials/`, `utils/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CRI-O** (`cri-o/cri-o`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cri-o/cri-o` | SPDX `Apache-2.0` | release `v1.37.5` | stars `5,714` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `crio` daemon, `pinns` C helper, shell completions, and status flags (`cmd/`, `pinns/`, `completions/`). Managed externally via `crictl`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless Kubernetes CRI daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect aliases:** `kubernetes-sigs/cri-o` and `kubernetes-incubator/cri-o` both redirect on GitHub to `cri-o/cri-o`.
* **Signed SPDX 3 release artifacts (`v1.37.5`):** Static GCS release tarballs ship with SHA-256 digests, Cosign `.bundle` proofs, and signed SPDX 3 `.spdx.json` SBOM files.
* **Three maintained branches (`2026-12`):** Upstream publishes `v1.37.5` (`2026-12-02`) alongside `v1.36.10` and `v1.35.13`.
* **`pinns` helper (`pinns/`):** Bundles a dedicated low-level C namespace-pinning helper alongside the Go CRI server.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes-only CRI runtime (`server/`, `internal/`):** Implements the Kubernetes Container Runtime Interface directly over OCI runtimes without general-purpose Docker CLI compatibility layers.
* **Core Go dependencies (`go.mod`):** Pins `go-criu/v8 v8.5.0`, `containerd/nri v0.12.5`, `containernetworking/cni v1.3.1`, and `containernetworking/plugins v1.10.0`.
* **Supply-chain provenance (`v1.37.5`):** Signs static GCS release bundles with Cosign `.bundle` signatures, SHA-256 checksums, and SPDX 3 `.spdx.json` SBOMs.
* **Critical checkpoint security-context bypass (`CVE-2026-92574`):** Advisory `GHSA-pgj4-7h26-2r47` (`2026-09-21`) allows checkpoint restore to bypass destination security contexts to host root.
* **Critical checkpoint arbitrary root write (`CVE-2026-15801`):** Advisory `GHSA-399r-2whw-f7gg` (`2026-09-21`) permits arbitrary file writes as root during checkpoint restore.
* **Critical socket exposure (`CVE-2026-62146`):** Advisory `GHSA-6wmc-5877-hgc9` (`2026-08-24`) reports sandbox state poisoning exposing `crio.sock` to workloads.
* **High `LinkLogs` bind redirect (`CVE-2026-106096`):** Advisory `GHSA-pw8r-75cr-c993` (`2026-11-16`) lets writable `LinkLogs` binds redirect `conmon` appends to arbitrary host files.
* **Medium symlink escape (`CVE-2026-76061`):** Advisory `GHSA-7j23-xcrq-2xff` (`2026-09-21`) bypasses `bind_mount_prefix` checks via symlinks.
* **Medium image crash (`CVE-2026-17113`):** Advisory `GHSA-v5pw-cc82-qrf6` (`2026-08-24`) crashes the daemon on crafted OCI images.
* **C helper and Go runtime boundary:** CRI-O pairs Go (`go 1.27.3`) with `pinns/` C code on privileged host nodes, outside Sharbh's pure-Rust workspace.
* **Why Sharbh uses it as Interop:** Sharbh treats CRI-O as an external Kubernetes node runtime and verifies Cosign/SPDX 3 proofs plus patch versions inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Kubelet["Kubelet CRI"] --> CRIO["CRI-O v1.37.5 (Apache-2.0)"]
    CRIO --> NRI["NRI v0.12.5 and CNI v1.3.1"]
    CRIO --> Pinns["pinns Helper and OCI Runtime"]
    CRIO --> CRIU["go-criu v8 Checkpoint Path"]
    CRIO --> Srx["Sharbh srx-verify SBOM and Policy Audit"]
```

---

## Release Notes and Feature Evolution

* **`v1.37.5` (`2026-12-02`, pushed `2026-12-25`, `5,714` stars, `Apache-2.0`):** Ships static GCS tarballs with SHA-256 checksums, Cosign `.bundle` proofs, and signed SPDX 3 `.spdx.json` SBOMs.
* **Companion branches:** `v1.36.10` and `v1.35.13`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/cri-o/cri-o`, `go 1.27.3`, toolchain `go1.27.4`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `cmd/`, `completions/`, `docs/`, `internal/`, `nix/`, `pinns/`, `pkg/`, `security/`, `server/`, `utils/`.
* **Configuration surface:** TOML drop-in configs (`/etc/crio/crio.conf`, `crio.conf.d/`), `bind_mount_prefix`, NRI plugins, CNI paths, and `LinkLogs` settings.
* **Keybindings:** Headless daemon; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin `v1.37.5+`, `v1.36.10+`, or `v1.35.13+`:** Remediate the `2026-08` to `2026-11` Critical/High advisory cluster.
2. **Verify Cosign and SPDX 3 bundles:** Validate `.bundle` and `.spdx.json` signatures before node image promotion.
3. **Lock down `bind_mount_prefix` and `LinkLogs`:** Prevent host-file append redirects (`CVE-2026-106096`) and symlink bypasses (`CVE-2026-76061`).
4. **Audit externally from Sharbh:** Keep root CRI sockets and `pinns/` C code outside Sharbh's `srxd` runtime (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,714` stars on `cri-o/cri-o` (`Apache-2.0`), latest release `v1.37.5`.
* **Pod launch latency and daemon RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-92574` / `GHSA-pgj4-7h26-2r47` (Critical, `2026-09-21`):** Checkpoint destination security-context bypass leads to host root.
* **`CVE-2026-15801` / `GHSA-399r-2whw-f7gg` (Critical, `2026-09-21`):** Arbitrary file write as root via checkpoint restore.
* **`CVE-2026-62146` / `GHSA-6wmc-5877-hgc9` (Critical, `2026-08-24`):** Sandbox state poisoning exposes `crio.sock`.
* **`CVE-2026-106096` / `GHSA-pw8r-75cr-c993` (High, `2026-11-16`):** Writable `LinkLogs` bind redirects `conmon` appends to arbitrary host files.
* **`CVE-2026-76061` / `GHSA-7j23-xcrq-2xff` (Medium, `2026-09-21`):** `bind_mount_prefix` symlink bypass.
* **`CVE-2026-17113` / `GHSA-v5pw-cc82-qrf6` (Medium, `2026-08-24`):** Daemon crash on crafted OCI image.
* **User pain points:** Three Critical advisories in late `2026`, complex drop-in TOML precedence, and Kubernetes-only scope requiring separate tools (`buildah`/`podman`) for image builds.

---

## Architectural Trade-offs and Limitations

* **Kubernetes-only simplicity vs. host-socket and CRIU exposure:** Dropping non-Kubernetes APIs narrows product scope relative to `containerd`, yet checkpoint restore, `LinkLogs`, and `crio.sock` bugs still produced three Critical node-compromise advisories in `2026`.
* **External runtime boundary:** Sharbh consumes CRI-O strictly as an external `Interop` target over Kubernetes APIs.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Tight Kubernetes-scoped `Apache-2.0` runtime (`5,714` stars, `v1.37.5`) with Go `1.27.3` and NRI `v0.12.5`. | Three Critical and one High advisory between `2026-08` and `2026-11` (`crio.sock`, checkpoint, `LinkLogs`). |
| Strong supply-chain hygiene: Cosign `.bundle`, SHA-256, and signed SPDX 3 SBOMs per release. | Smaller contributor/star base than [containerd](../containerd/README.md); includes `pinns/` C code. |

| Opportunities | Threats |
| :--- | :--- |
| Signed SPDX 3 SBOMs fit Sharbh `srx-verify` provenance checks cleanly. | [containerd](../containerd/README.md) dominates default cloud Kubernetes fleets. |
| Cleanly aligns Kubernetes minor-version support (`v1.35`, `v1.36`, `v1.37`). | MicroVM isolation in [Cloud Hypervisor](../cloud-hypervisor/README.md) reduces host-root escape risk. |

* **Strategic takeaway:** Treat CRI-O as an external `Apache-2.0` `Interop` node runtime, reusing its Cosign/SPDX 3 release model as a reference while enforcing strict patch checks in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | CRI-O (`v1.37.5`) | containerd (`v2.4.4`) | Cloud Hypervisor (`v55.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` / `BSD-3-Clause` | Clean-room `Apache-2.0` core |
| Signed SBOM release | Cosign + SPDX 3 | Standard tarballs | GitHub release assets | Pure-Rust provenance goals |
| Scope | Kubernetes CRI only | General OCI + CRI | KVM microVMs | Multi-surface Rust ADE |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; maintenance centers on K8s minor-version alignment and prompt security patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **OpenShift/Kubernetes operator:** Wants a CRI runtime aligned one-to-one with Kubernetes minor versions.
* **Supply-chain engineer:** Wants signed Cosign `.bundle` proofs and SPDX 3 SBOMs attached to every release tarball.
* **Security engineer:** Wants fast remediation for `crio.sock` exposure (`CVE-2026-62146`) and `LinkLogs` redirects (`CVE-2026-106096`).
* **Switching costs and lock-in:** Low for standard Kubernetes pods, moderate for drop-in `crio.conf.d/` policies and `pinns/` tuning; Critical advisory churn pushes some teams toward [containerd](../containerd/README.md) or [Talos Linux](../talos/README.md).

---

## STRIDE Threat Model

| Category | Risk in CRI-O (`v1.37.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Poisoned sandbox state masking caller | Enforce `v1.37.5+` and isolate control sockets |
| **Tampering** | Root write via restore (`CVE-2026-15801`) | Verify Cosign bundles; disable untrusted restore |
| **Repudiation** | Redirected `conmon` logs (`CVE-2026-106096`) | Lock `LinkLogs` mounts; emit immutable telemetry |
| **Information Disclosure** | Exposed `crio.sock` (`CVE-2026-62146`) | Audit socket perms and hostPath policies |
| **Denial of Service** | Crafted OCI image crash (`CVE-2026-17113`) | Restrict registries and pin patched builds |
| **Elevation of Privilege** | Symlink/context bypass (`CVE-2026-92574`) | Canonicalize paths; deny unsafe host binds |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `crio.sock` exposure (`CVE-2026-62146`) | Critical | Low | Full node takeover | Socket mount policy | Upgrade to `v1.37.5+`; restrict sandboxes |
| Checkpoint root write (`CVE-2026-15801`) | Critical | Low | Host root compromise | Version + policy gate | Upgrade and block untrusted restore |
| `LinkLogs` host append (`CVE-2026-106096`) | High | Low | Host file corruption | Write-path audit | Patch past `2026-11-16`; isolate log dirs |
| Crafted OCI image crash (`CVE-2026-17113`) | Medium | Low | Daemon restart | Restart alert | Patch and enforce signed registries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams, OpenShift operators, and security teams valuing SPDX 3 signed runtime builds. |
| **Positioning & Messaging** | Markets "a lightweight container runtime for Kubernetes" (`cri-o.io`, `v1.37.5`). |
| **Distribution & Acquisition Channels** | Distributed via `cri-o/cri-o` (`5,714` stars), CNCF ecosystem, GCS signed tarballs, and Linux distributions. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise backing bundled inside OpenShift/RHEL subscriptions (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Enterprise Kubernetes distro defaults drive fleet adoption alongside direct CNCF users. |
| **Ecosystem, Partnerships & Moats** | Strong CNCF alignment, Red Hat/OpenShift backing, `go-criu/v8`, and SPDX 3 signed release pipeline. |
| **Retention, Expansion & Risks** | K8s minor-version lockstep retains users; `2026` Critical advisories require rigorous patch response. |

### Sharbh Counter-GTM Playbook

* **Verify signed artifacts first:** Adopt CRI-O's Cosign `.bundle` + SPDX 3 SBOM release discipline inside Sharbh release checks (`srx-verify`).
* **Eliminate symlink and bind escapes:** Canonicalize paths strictly in Rust (`srx-policy`, `ADR-0008`) to avoid `CVE-2026-76061` and `CVE-2026-106096` classes.
* **Keep host CRI out of core:** Treat `cri-o` strictly as an external `Interop` target, never linked into `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CRI-O Effective Today

* Offers a Kubernetes-scoped `Apache-2.0` CRI runtime (`5,714` stars, `v1.37.5`) shipping Cosign-signed SPDX 3 SBOM bundles across three minor branches.

### 2. How Sharbh Outperforms or Uses It

* **External provenance audit:** Verifies CRI-O release signatures, SPDX 3 SBOMs, and advisory floors inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Log-sink isolation:** Never lets writable guest paths redirect host daemon log appends (`CVE-2026-106096`).
* **Memory-safe core:** Avoids C namespace helpers (`pinns/`) and privileged sockets inside Sharbh's `Apache-2.0` crates.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing daemon control sockets through poisoned sandbox state (`CVE-2026-62146`).
* Allowing symlinks to bypass prefix allowlists (`CVE-2026-76061`).
* Failing to lock checkpoint security contexts before restore (`CVE-2026-92574`).

---

## Primary Sources

* [cri-o/cri-o Repository (Apache-2.0)](https://github.com/cri-o/cri-o)
* [CRI-O Official Site](https://cri-o.io)
* [CRI-O `v1.37.5` Release Notes](https://github.com/cri-o/cri-o/releases/tag/v1.37.5)
* [GHSA-pgj4-7h26-2r47 (`CVE-2026-92574` Security Context Bypass)](https://github.com/cri-o/cri-o/security/advisories/GHSA-pgj4-7h26-2r47)
* [GHSA-399r-2whw-f7gg (`CVE-2026-15801` Checkpoint Root Write)](https://github.com/cri-o/cri-o/security/advisories/GHSA-399r-2whw-f7gg)
* [GHSA-6wmc-5877-hgc9 (`CVE-2026-62146` `crio.sock` Exposure)](https://github.com/cri-o/cri-o/security/advisories/GHSA-6wmc-5877-hgc9)
* [GHSA-pw8r-75cr-c993 (`CVE-2026-106096` `LinkLogs` Redirect)](https://github.com/cri-o/cri-o/security/advisories/GHSA-pw8r-75cr-c993)
* [GHSA-7j23-xcrq-2xff (`CVE-2026-76061` Symlink Bypass)](https://github.com/cri-o/cri-o/security/advisories/GHSA-7j23-xcrq-2xff)
* [GHSA-v5pw-cc82-qrf6 (`CVE-2026-17113` Crafted OCI Crash)](https://github.com/cri-o/cri-o/security/advisories/GHSA-v5pw-cc82-qrf6)

---

## Cross-References

* [containerd Dossier](../containerd/README.md)
* [Cloud Hypervisor Dossier](../cloud-hypervisor/README.md)
* [Talos Linux Dossier](../talos/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
