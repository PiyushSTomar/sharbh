# Cloud Hypervisor

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [cloud-hypervisor/cloud-hypervisor](https://github.com/cloud-hypervisor/cloud-hypervisor) *(`www.cloudhypervisor.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** / **`BSD-3-Clause`** (`LICENSES/`, docs **`CC-BY-4.0.txt`**; GitHub API reports `null` due to REUSE layout)
* **Language / Stack:** **Rust** workspace (`lto=true`, `codegen-units=1`, `opt-level="s"`; `virtio-devices`/`vm-memory` `opt-level=3`) virtual machine monitor (`.config/`, `.github/`, `.reuse/`, `LICENSES/`, `api_client/`, `arch/`, `block/`, `cloud-hypervisor/`, `devices/`, `docs/`, `event_monitor/`, `fuzz/`, `hypervisor/`, `net_util/`, `offload_daemon/`, `option_parser/`, `pci/`, `performance-metrics/`, `rate_limiter/`, `resources/`, `scripts/`, `serial_buffer/`, `test_data/`, `test_infra/`, `tests/`, `tpm/`, `tracer/`, `util/`, `vhost_user_block/`, `vhost_user_net/`, `virtio-devices/`, `vm-allocator/`, `vm-device/`, `vm-migration/`, `vm-virtio/`, `vmm/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cloud Hypervisor** (`cloud-hypervisor/cloud-hypervisor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cloud-hypervisor/cloud-hypervisor` | release `v55.0` | stars `6,696` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cloud-hypervisor`, `ch-remote`, and `api_client/` REST-over-Unix-socket control plane (`cloud-hypervisor/`, `option_parser/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless cloud microVM monitor. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `intel/cloud-hypervisor` redirects on GitHub to `cloud-hypervisor/cloud-hypervisor`.
* **REUSE license layout:** GitHub API returns SPDX `null` because licenses live in `LICENSES/` (`Apache-2.0`, `BSD-3-Clause`, and `CC-BY-4.0.txt` for docs).
* **AArch64 nested virtualization (`v55.0`):** Adds `--cpus nested=on` using `FEAT_NV2` and `kvm-arm.mode=nested` (`#8921`).
* **Parallel maintenance tracks:** Ships `v55.0` (`2026-11-19`) plus security maintenance tags `v54.2` (`2026-12-15`) and `v53.1` (`2026-11-11`).

---

## Core Concepts and Technical Mechanisms

* **Rust-VMM microVM monitor (`vmm/`, `hypervisor/`):** Runs modern cloud Linux and Windows guests on KVM/MSHV with minimal emulated legacy hardware and strict Rust workspace crate splits.
* **Build optimization profile (`Cargo.toml`):** Compiles release binaries with `lto=true`, `codegen-units=1`, and `opt-level="s"`, while raising `virtio-devices` and `vm-memory` to `opt-level=3`.
* **Device & storage crates (`block/`, `virtio-devices/`, `vhost_user_block/`, `vhost_user_net/`):** Implements paravirtualized block, network, console, TPM (`tpm/`), and live migration (`vm-migration/`).
* **Dedicated API client (`api_client/`):** Exposes Unix-socket HTTP control operations for VM boot, snapshot, hotplug, and shutdown.
* **AArch64 nested virtualization (`v55.0`, `#8921`):** Enables nested guest execution via `--cpus nested=on` (`FEAT_NV2`, `kvm-arm.mode=nested`).
* **`virtio-pmem` shutdown UAF fix (`v55.0`, `#9326`):** Resolves `GHSA-3r3x-6hgg-2m38` (`2026-11-11`, High) use-after-free during device shutdown.
* **QCOW2 metadata corruption exfil (`CVE-2026-149223`):** High advisory (`GHSA-v7p5-939x-236r`, `2026-12-15`) reports host file exfiltration via crafted QCOW2 metadata.
* **QCOW backing-file exfil (`CVE-2026-27211`):** High advisory (`GHSA-jmr4-g2hv-mjj6`, `2026-02-20`) allows untrusted QCOW backing files to disclose host files.
* **`virtio-block` async I/O UAF (`CVE-2026-45782`):** High advisory (`GHSA-f47p-p25q-83rh`, `2026-05-14`) covers use-after-free in async block I/O paths.
* **HTTP FD close bug (`CVE-2023-30612`):** Historical Medium advisory (`GHSA-g6mw-f26h-4jgp`, `2023-04-19`) where malicious HTTP inputs closed arbitrary file descriptors.
* **Why Sharbh uses it as Interop:** Sharbh invokes Cloud Hypervisor strictly as an optional external microVM sandbox target via `api_client`/CLI sockets, keeping VMM hypervisor dependencies outside core `srxd` builds while enforcing patch floors (`v54.2+`/`v55.0+`) in `srx-verify` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Host["Sharbh srx-verify / Orchestrator"] --> API["api_client Unix Socket"]
    API --> VMM["Cloud Hypervisor v55.0 (Rust)"]
    VMM --> VirtIO["virtio-devices and vm-memory (opt-level 3)"]
    VMM --> Block["block / QCOW2 and vhost-user"]
    VMM --> KVM["KVM / MSHV Hardware Guest"]
```

---

## Release Notes and Feature Evolution

* **`v55.0` (`2026-11-19`, pushed `2026-12-25`, `6,696` stars):** Adds AArch64 nested virtualization (`--cpus nested=on`, `FEAT_NV2`, `kvm-arm.mode=nested`, `#8921`) and fixes `virtio-pmem` shutdown UAF (`#9326`, `GHSA-3r3x-6hgg-2m38`).
* **Maintenance patches:** `v54.2` (`2026-12-15`, QCOW2 fix `CVE-2026-149223`) and `v53.1` (`2026-11-11`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace layout:** `api_client/`, `arch/`, `block/`, `cloud-hypervisor/`, `devices/`, `hypervisor/`, `net_util/`, `offload_daemon/`, `option_parser/`, `pci/`, `rate_limiter/`, `tpm/`, `virtio-devices/`, `vm-migration/`, `vmm/`.
* **License layout:** REUSE-compliant `LICENSES/` containing `Apache-2.0`, `BSD-3-Clause`, and `CC-BY-4.0.txt` (docs).
* **Configuration surface:** CLI flags (`--cpus nested=on`, `--disk`, `--net`, `--api-socket`) and JSON payloads sent to the REST API socket.
* **Keybindings:** Headless VMM; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin `v54.2+` or patched `v55.x` releases:** Verify coverage for `CVE-2026-149223` (`2026-12-15`) and `GHSA-3r3x-6hgg-2m38` (`2026-11-11`).
2. **Reject untrusted QCOW2 images:** Prefer raw read-only or verified images to block backing-file and metadata exfiltration (`CVE-2026-27211`, `CVE-2026-149223`).
3. **Isolate control sockets per tenant:** Restrict Unix socket permissions and avoid exposing HTTP APIs to untrusted guests.
4. **Target externally from Sharbh:** Keep KVM hypervisor privileges outside core `Apache-2.0` Sharbh crates (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,696` stars on `cloud-hypervisor/cloud-hypervisor` (`Apache-2.0` / `BSD-3-Clause`), release `v55.0`.
* **Boot latency, throughput, and VMM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-149223` / `GHSA-v7p5-939x-236r` (High, `2026-12-15`):** Host file exfiltration via QCOW2 metadata corruption.
* **`GHSA-3r3x-6hgg-2m38` (High, `2026-11-11`):** `virtio-pmem` shutdown use-after-free (fixed in `v55.0`, `#9326`).
* **`CVE-2026-45782` / `GHSA-f47p-p25q-83rh` (High, `2026-05-14`):** `virtio-block` async I/O use-after-free.
* **`CVE-2026-27211` / `GHSA-jmr4-g2hv-mjj6` (High, `2026-02-20`):** QCOW backing-file host file exfiltration.
* **`CVE-2023-30612` / `GHSA-g6mw-f26h-4jgp` (Medium, `2023-04-19`):** Malicious HTTP requests closing arbitrary file descriptors.
* **User pain points:** GitHub API returns `null` SPDX requiring manual `LICENSES/` verification, and three `2026` High advisories cluster in disk/QCOW2 and async VirtIO paths.

---

## Architectural Trade-offs and Limitations

* **Rust-VMM safety vs. `unsafe` VirtIO/QCOW2 boundaries:** Memory-safe Rust eliminates most classic C parser bugs, yet DMA, async I/O, and QCOW2 backing-file handling still produced High advisories in `2026`.
* **Hardware virt dependency:** Requires KVM/MSHV access unavailable inside unprivileged containers without nested virtualization.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive Rust VMM (`6,696` stars, `v55.0`) with AArch64 nested virt and `opt-level=3` hot crates. | Three High `2026` advisories (`QCOW2` exfil, `virtio-block` UAF, `virtio-pmem` UAF). |
| Clean `LICENSES/` REUSE layout (`Apache-2.0` / `BSD-3-Clause`) and fuzzing harness (`fuzz/`). | GitHub API reports `null` SPDX; requires KVM/MSHV host privileges. |

| Opportunities | Threats |
| :--- | :--- |
| Strong microVM sandbox target for high-risk agent tool runs outside `srxd`. | [Firecracker](../firecracker/README.md) dominates serverless microVM mindshare. |
| Raw read-only disk images bypass QCOW2 metadata attack surface cleanly. | Subtle `unsafe` DMA/block bugs remain costly to audit across architectures. |

* **Strategic takeaway:** Keep Cloud Hypervisor as an optional `Interop` microVM backend, disallowing untrusted QCOW2 inputs and verifying patched `v54.2+` / `v55.x` releases in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Cloud Hypervisor (`v55.0`) | Firecracker (`Interop`) | containerd (`v2.4.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` / `BSD-3-Clause` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Isolation boundary | KVM / MSHV microVM | KVM microVM | Host namespaces + cgroups | User-space worktree + policy |
| Language | Rust | Rust | Go (`go 1.27.0`) | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay in bare-metal KVM capacity and kernel/VMM security maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cloud infra engineer:** Wants a fast Rust microVM monitor supporting both Linux and Windows cloud workloads with AArch64 nested virt (`v55.0`).
* **Sandbox security engineer:** Wants hardware KVM isolation stronger than host namespaces in [containerd](../containerd/README.md) or [CRI-O](../cri-o/README.md).
* **Platform team:** Wants live migration (`vm-migration/`) and `vhost-user` offloading in a permissive Rust workspace.
* **Switching costs and lock-in:** Low for standard cloud guest images, moderate for custom `api_client/` orchestration and `vhost-user` topologies; repeated QCOW2 advisories push security teams toward raw disk images or [Firecracker](../firecracker/README.md).

---

## STRIDE Threat Model

| Category | Risk in Cloud Hypervisor (`v55.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Unauthorized caller on Unix API socket | Scope socket perms strictly per tenant |
| **Tampering** | Crafted QCOW2 metadata (`CVE-2026-149223`) | Block untrusted QCOW2; prefer raw read-only |
| **Repudiation** | Missing VM lifecycle trace records | Log API commands in `srx-telemetry` |
| **Information Disclosure** | Backing-file host exfil (`CVE-2026-27211`) | Reject QCOW backing-file chains at gate |
| **Denial of Service** | Arbitrary FD close (`CVE-2023-30612`) | Keep API socket private; pin patched releases |
| **Elevation of Privilege** | `virtio-pmem`/`virtio-block` UAFs | Pin `v55.0+` / `v54.2+` and isolate host |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| QCOW2 metadata exfil (`CVE-2026-149223`) | High | Low | Host file disclosure | Disk format policy | Disable untrusted QCOW2; upgrade to `v54.2+` |
| `virtio-pmem` shutdown UAF (`GHSA-3r3x-6hgg-2m38`) | High | Low | Host VMM crash or exec | Version check | Upgrade to `v55.0+` (`#9326`) |
| `virtio-block` async UAF (`CVE-2026-45782`) | High | Low | Host VMM memory safety | Version + fuzz check | Pin patched build past `2026-05-14` |
| Backing-file escape (`CVE-2026-27211`) | High | Low | Host file read | Image validation | Reject backing-file headers before boot |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud providers, confidential-computing platforms, and CI sandbox operators needing modern Rust microVMs. |
| **Positioning & Messaging** | Markets "a Virtual Machine Monitor for modern Cloud workloads" (`www.cloudhypervisor.org`, `v55.0`). |
| **Distribution & Acquisition Channels** | Distributed via `cloud-hypervisor/cloud-hypervisor` (`6,696` stars), Linux Foundation hosting, and Rust-VMM ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` / `BSD-3-Clause` OSS (`$0`); enterprise backing via cloud and silicon vendors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Adopted directly by cloud platforms and Kubernetes sandbox projects such as Kata Containers. |
| **Ecosystem, Partnerships & Moats** | Rust-VMM shared crates, AArch64 nested virt (`FEAT_NV2`), MSHV support, and `vhost-user` offloading. |
| **Retention, Expansion & Risks** | Low-overhead Rust performance retains infra teams; QCOW2/VirtIO advisories demand disciplined upgrades. |

### Sharbh Counter-GTM Playbook

* **Optional external sandbox:** Invoke Cloud Hypervisor out of process only when hardware isolation is requested (`srx-policy`, `ADR-0008`).
* **Raw immutable disks by default:** Never pass untrusted QCOW2 backing chains into host VMM processes (`CVE-2026-149223`, `CVE-2026-27211`).
* **Explicit REUSE verification:** Audit `LICENSES/` directly whenever upstream GitHub API SPDX returns `null`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cloud Hypervisor Effective Today

* Combines Rust-VMM crates, `lto=true` release tuning, AArch64 nested virt (`v55.0`), and dual `Apache-2.0`/`BSD-3-Clause` licensing (`6,696` stars).

### 2. How Sharbh Outperforms or Uses It

* **Policy-gated external VMM:** Validates VMM patch levels and rejects QCOW2 backing chains inside `srx-verify` before booting optional guest sandboxes (`srx-policy`, `srxd`, `ADR-0008`).
* **Unprivileged core ADE:** Keeps normal Sharbh sessions free of KVM device permissions.
* **Pure-Rust alignment:** Shares ecosystem idioms with Sharbh without linking `vmm/` into `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting untrusted container or VM disk formats that reference arbitrary host backing paths (`CVE-2026-27211`).
* Relying on unverified metadata parsers across privilege boundaries (`CVE-2026-149223`).
* Assuming memory-safe Rust eliminates lifetime hazards in `unsafe` async I/O shutdown paths (`GHSA-3r3x-6hgg-2m38`).

---

## Primary Sources

* [cloud-hypervisor/cloud-hypervisor Repository](https://github.com/cloud-hypervisor/cloud-hypervisor)
* [Cloud Hypervisor Official Site](https://www.cloudhypervisor.org)
* [Cloud Hypervisor `v55.0` Release Notes](https://github.com/cloud-hypervisor/cloud-hypervisor/releases/tag/v55.0)
* [GHSA-v7p5-939x-236r (`CVE-2026-149223` QCOW2 Metadata Exfil)](https://github.com/cloud-hypervisor/cloud-hypervisor/security/advisories/GHSA-v7p5-939x-236r)
* [GHSA-3r3x-6hgg-2m38 (`virtio-pmem` Shutdown UAF)](https://github.com/cloud-hypervisor/cloud-hypervisor/security/advisories/GHSA-3r3x-6hgg-2m38)
* [GHSA-f47p-p25q-83rh (`CVE-2026-45782` `virtio-block` UAF)](https://github.com/cloud-hypervisor/cloud-hypervisor/security/advisories/GHSA-f47p-p25q-83rh)
* [GHSA-jmr4-g2hv-mjj6 (`CVE-2026-27211` QCOW Backing-File Exfil)](https://github.com/cloud-hypervisor/cloud-hypervisor/security/advisories/GHSA-jmr4-g2hv-mjj6)
* [GHSA-g6mw-f26h-4jgp (`CVE-2023-30612` HTTP FD Close)](https://github.com/cloud-hypervisor/cloud-hypervisor/security/advisories/GHSA-g6mw-f26h-4jgp)

---

## Cross-References

* [Firecracker Dossier](../firecracker/README.md)
* [containerd Dossier](../containerd/README.md)
* [CRI-O Dossier](../cri-o/README.md)
* [KubeVirt Dossier](../kubevirt/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
