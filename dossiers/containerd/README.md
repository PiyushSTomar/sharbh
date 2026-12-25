# containerd

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [containerd/containerd](https://github.com/containerd/containerd) *(`containerd.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0` in `go.mod`) industry-standard container runtime daemon (`.devcontainer/`, `.github/`, `api/`, `client/`, `cluster/`, `cmd/`, `contrib/`, `core/`, `defaults/`, `docs/`, `integration/`, `internal/`, `pkg/`, `plugins/`, `releases/`, `script/`, `test/`, `vendor/`, `version/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **containerd** (`containerd/containerd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/containerd` | SPDX `Apache-2.0` | release `v2.4.4` | stars `21,658` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ctr` low-level debug CLI and `containerd` daemon (`cmd/`, `client/`, `api/`). Also paired externally with `crictl` and `nerdctl`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless container runtime daemon. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Non-alias redirect warning:** `docker/containerd` redirects to `docker-archive/containerd`, not `containerd/containerd`. Do not register it as an alias.
* **Three active release lines (`2026-12-22`):** Upstream ships `v2.4.4` alongside LTS maintenance releases `v2.3.9` and `v2.0.15`.
* **Checkpoint restore advisory cluster (`2026-09` through `2026-12`):** Multiple advisories target CRI checkpoint restore security contexts, arbitrary host binary execution, and mount/snapshot cleanup leaks.
* **Deprecated `registry.mirrors` race (`#14808`):** `v2.4.4` fixes a concurrent image-pull data race when deprecated `registry.mirrors` config entries remain active.

---

## Core Concepts and Technical Mechanisms

* **Modular plugin runtime (`plugins/`, `core/`):** Runs image pulling, content storage, snapshotters, metadata BoltDB, and CRI service inside one extensible Go daemon.
* **Versioned gRPC contract (`api/`):** Pulls `github.com/containerd/containerd/api v1.12.0` and exposes stable client bindings (`client/`) plus OCI shim lifecycles.
* **Platform dependencies (`go.mod`):** Integrates `Microsoft/hcsshim v0.15.0` (Windows), `checkpoint-restore/go-criu/v7 v7.2.0` (CRIU), `containerd/cgroups/v3 v3.1.3`, and `containerd/go-cni v1.1.15`.
* **`v2.4.4` security fixes (`2026-12-22`):** Patches `CVE-2026-53490` (`GHSA-f8w3-6xjc-xvf6`), `CVE-2026-156993`, and `CVE-2026-156994` in one coordinated maintenance release.
* **Annotation forwarding fix (`v2.4.4`):** Restores missing `pod_annotations` and sandbox annotation forwarding paths alongside the `registry.mirrors` race fix (`#14808`).
* **Checkpoint restore host execution (`CVE-2026-156993`):** High advisory (`GHSA-mg9q-2m7w-vv47`, `2026-12-22`) allows arbitrary host binary execution during checkpoint restore.
* **Destination security-context bypass (`CVE-2026-95837`):** Critical advisory (`GHSA-p7v4-vr35-mj6f`, `2026-09-01`) reports CRI checkpoint restore bypasses destination security context enforcement.
* **Manifest DoS vectors (`CVE-2026-156994`, `CVE-2026-95839`, `CVE-2026-154490`):** Medium advisories cover repetitive manifest exhaustion, malformed digest crashes, and crafted `Content-Length` daemon crashes.
* **Failed restore leak (`CVE-2026-154488`):** Medium advisory (`GHSA-5p7c-hggf-c748`, `2026-10-13`) leaks mounts and snapshots when checkpoint restore fails.
* **Go daemon vs. Rust ADE boundary:** `containerd` manages host OS containers over privileged root sockets, while Sharbh runs isolated user-space agent worktrees with `Apache-2.0` crates.
* **Why Sharbh uses it as Interop:** Sharbh targets external `containerd` runtimes via Kubernetes/OCI APIs and audits pinned patch versions and CRI restore flags inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Kubelet["Kubelet CRI Client"] --> Daemon["containerd v2.4.4 (Apache-2.0)"]
    Daemon --> Snap["Snapshotters and Content Store"]
    Daemon --> Shim["OCI Shim and Cgroups v3"]
    Daemon --> CRIU["go-criu v7 Checkpoint Path"]
    Daemon --> Srx["Sharbh srx-verify Runtime Audit"]
```

---

## Release Notes and Feature Evolution

* **`v2.4.4` (`2026-12-22`, pushed `2026-12-25`, `21,658` stars, `Apache-2.0`):** Patches `CVE-2026-53490` (`GHSA-f8w3-6xjc-xvf6`), `CVE-2026-156993`, and `CVE-2026-156994`; fixes concurrent pull race on deprecated `registry.mirrors` (`#14808`) and missing `pod_annotations` / sandbox annotation forwarding.
* **Companion LTS releases:** `v2.3.9` and `v2.0.15` (`2026-12-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/containerd/containerd/v2`, `go 1.27.0`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `api/`, `client/`, `cluster/`, `cmd/`, `core/`, `defaults/`, `internal/`, `pkg/`, `plugins/`, `releases/`, `version/`.
* **Configuration surface:** TOML daemon config (`/etc/containerd/config.toml`), snapshotter drivers, CRI plugin settings, registry mirror/hosts config, and sandbox runtime handlers.
* **Keybindings:** Headless daemon and `ctr` CLI; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin `v2.4.4+`, `v2.3.9+`, or `v2.0.15+`:** Close `CVE-2026-156993`, `CVE-2026-156994`, and `CVE-2026-53490`.
2. **Disable untrusted checkpoint restore:** Block unverified checkpoint archives against `CVE-2026-95837` and `CVE-2026-154488`.
3. **Migrate off deprecated `registry.mirrors`:** Eliminate legacy race surfaces fixed in `#14808` and verify `pod_annotations` forwarding.
4. **Consume via OCI/CRI externally:** Keep privileged container daemon logic outside Sharbh's pure-Rust `srxd` process (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,658` stars on `containerd/containerd` (`Apache-2.0`), latest release `v2.4.4`.
* **Pull latency, cold-start time, and daemon RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-95837` / `GHSA-p7v4-vr35-mj6f` (Critical, `2026-09-01`):** CRI checkpoint restore bypasses destination security context checks.
* **`CVE-2026-156993` / `GHSA-mg9q-2m7w-vv47` (High, `2026-12-22`):** Arbitrary host binary execution during checkpoint restore.
* **`CVE-2026-156994` / `GHSA-pg7v-24wh-2qrv` (Medium, `2026-12-22`):** Repetitive manifests cause resource exhaustion.
* **`CVE-2026-154490` / `GHSA-8647-2jxj-p2rc` (Medium, `2026-10-13`):** Daemon crash from crafted `Content-Length` header.
* **`CVE-2026-95839` / `GHSA-vwhp-8p66-mq4f` (Medium, `2026-10-13`):** Daemon crash from malformed manifest digest.
* **`CVE-2026-154488` / `GHSA-5p7c-hggf-c748` (Medium, `2026-10-13`):** Mount and snapshot leak on failed checkpoint restore.
* **User pain points:** Complex TOML config migrations across `v2.x`, recurring checkpoint-restore CVEs, and subtle `registry.mirrors` race bugs.

---

## Architectural Trade-offs and Limitations

* **Modular privileged daemon vs. security blast radius:** Centralizing CRI, image pull, snapshotters, and CRIU restore in one privileged Go daemon simplifies Kubernetes integration, yet manifest crashes and checkpoint flaws affect every pod on the node.
* **External runtime boundary:** Sharbh treats `containerd` strictly as an external `Interop` target over standard OCI/CRI contracts.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-graduated `Apache-2.0` runtime (`21,658` stars, `v2.4.4`) with `go 1.27.0` and multi-OS shims. | Six `2026-09` to `2026-12` advisories spanning checkpoint restore RCE, DoS crashes, and resource leaks. |
| Three maintained release branches (`v2.4.4`, `v2.3.9`, `v2.0.15`) and mature plugin architecture. | Root-privileged daemon concentrates blast radius; deprecated `registry.mirrors` adds config debt. |

| Opportunities | Threats |
| :--- | :--- |
| Clean integration with [Talos Linux](../talos/README.md), [k0s](../k0s/README.md), and [Cluster API](../cluster-api/README.md). | [CRI-O](../cri-o/README.md) and microVM stacks like [Cloud Hypervisor](../cloud-hypervisor/README.md) compete on narrower threat surfaces. |
| Standardized OCI/CRI APIs let Sharbh audit nodes without custom agents. | Repeated CRIU checkpoint CVEs erode operator trust in stateful restore features. |

* **Strategic takeaway:** Model `containerd` as an external `Apache-2.0` `Interop` target, enforcing patch baselines (`v2.4.4+`) and checkpoint-restore policy gates in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | containerd (`v2.4.4`) | CRI-O (`v1.37.5`) | Cloud Hypervisor (`v55.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` / `BSD-3-Clause` | Clean-room `Apache-2.0` core |
| Isolation boundary | Host namespaces + cgroups | Host namespaces + cgroups | Hardware KVM microVM | User-space worktree + policy |
| Language | Go (`go 1.27.0`) | Go (`go 1.27.3`) | Rust | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` license cost; operational spend covers version patching, TOML migration hygiene, and registry mirror governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Cluster operator:** Wants a stable `Apache-2.0` OCI/CRI daemon powering Kubernetes nodes across Linux and Windows.
* **Security engineer:** Wants fast patches for checkpoint restore (`CVE-2026-156993`, `CVE-2026-95837`) and bounded manifest parsing.
* **Platform team:** Wants pluggable snapshotters and `pod_annotations` fidelity across [Talos Linux](../talos/README.md) and cloud nodes.
* **Switching costs and lock-in:** Low for standard OCI workloads, moderate for custom snapshotter plugins and `/etc/containerd/config.toml` automation; checkpoint CVEs create churn toward strict restore-off defaults or [CRI-O](../cri-o/README.md).

---

## STRIDE Threat Model

| Category | Risk in containerd (`v2.4.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Forged checkpoint archives bypassing context | Restrict restore endpoints and verify digests |
| **Tampering** | Malformed manifest digests (`CVE-2026-95839`) | Validate OCI digests before runtime load |
| **Repudiation** | Missing `pod_annotations` breaking audit links | Enforce `v2.4.4+` annotation forwarding |
| **Information Disclosure** | Host file exposure via bad restore mounts | Audit CRI security contexts in `srx-verify` |
| **Denial of Service** | Repetitive manifests / `Content-Length` crash | Patch to `v2.4.4+`; enforce registry limits |
| **Elevation of Privilege** | Host binary exec on restore (`CVE-2026-156993`) | Disable untrusted CRIU restore by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Checkpoint restore host exec (`CVE-2026-156993`) | Critical | Low | Full node compromise | Version + policy scan | Upgrade to `v2.4.4+` and block untrusted restore |
| Manifest crash (`CVE-2026-154490`, `CVE-2026-95839`) | Medium | Low | Node daemon restart | Daemon crash metric | Patch to `v2.4.4+`; restrict registries |
| Snapshot/mount leak (`CVE-2026-154488`) | Medium | Medium | Disk exhaustion on node | Disk/mount alert | Upgrade and prune leaked snapshots |
| `registry.mirrors` pull race (`#14808`) | Low | Medium | Intermittent image pulls | Pull failure telemetry | Migrate to `config_path` hosts format |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud providers, enterprise platform teams, and Kubernetes distributions needing a neutral OCI/CRI runtime. |
| **Positioning & Messaging** | Markets "an industry-standard container runtime with an emphasis on simplicity, robustness, and portability" (`containerd.io`, `v2.4.4`). |
| **Distribution & Acquisition Channels** | Distributed via `containerd/containerd` (`21,658` stars), CNCF ecosystem, and default inclusion in Linux distros and [Talos Linux](../talos/README.md). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial support sold via cloud vendors and distro maintainers (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Embedded default beneath Kubernetes, Docker, and edge distros drives organic fleet adoption. |
| **Ecosystem, Partnerships & Moats** | Deep CNCF backing, `Microsoft/hcsshim` Windows support, and broad snapshotter plugin ecosystem. |
| **Retention, Expansion & Risks** | Node config standardization retains users; repeated CRIU advisories test security confidence. |

### Sharbh Counter-GTM Playbook

* **Read-only audit posture:** Never embed privileged container daemons inside `srxd`; verify external `containerd` versions and restore policies via `srx-verify` (`srx-policy`, `ADR-0008`).
* **Fail-closed restore defaults:** Mirror the `CVE-2026-156993` lesson by disabling arbitrary state restoration unless cryptographically signed and policy-approved.
* **Pure-Rust `Apache-2.0` core:** Keep Sharbh runtime tooling free of Go daemon complexity and root sockets.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes containerd Effective Today

* Delivers a widely deployed `Apache-2.0` OCI/CRI runtime (`21,658` stars, `v2.4.4`) with multi-branch LTS patches (`v2.3.9`, `v2.0.15`) and Windows `hcsshim` support.

### 2. How Sharbh Outperforms or Uses It

* **External runtime audits:** Verifies pinned `containerd` releases, `registry.mirrors` migration hygiene, and annotation forwarding inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Strict state-restore gating:** Rejects unsigned restore bundles and malformed manifest inputs before dispatch.
* **Zero root daemon inside ADE:** Keeps local Sharbh workflows in unprivileged `Apache-2.0` Rust crates.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing open on destination security contexts during stateful restore (`CVE-2026-95837`).
* Crashing the shared daemon on crafted `Content-Length` headers or malformed manifest digests (`CVE-2026-154490`, `CVE-2026-95839`).
* Leaking host mounts and snapshots when restore operations abort (`CVE-2026-154488`).

---

## Primary Sources

* [containerd/containerd Repository (Apache-2.0)](https://github.com/containerd/containerd)
* [containerd Official Site](https://containerd.io)
* [containerd `v2.4.4` Release Notes](https://github.com/containerd/containerd/releases/tag/v2.4.4)
* [GHSA-p7v4-vr35-mj6f (`CVE-2026-95837` Checkpoint Security Context)](https://github.com/containerd/containerd/security/advisories/GHSA-p7v4-vr35-mj6f)
* [GHSA-mg9q-2m7w-vv47 (`CVE-2026-156993` Host Binary Exec)](https://github.com/containerd/containerd/security/advisories/GHSA-mg9q-2m7w-vv47)
* [GHSA-pg7v-24wh-2qrv (`CVE-2026-156994` Repetitive Manifests)](https://github.com/containerd/containerd/security/advisories/GHSA-pg7v-24wh-2qrv)
* [GHSA-8647-2jxj-p2rc (`CVE-2026-154490` Crafted `Content-Length`)](https://github.com/containerd/containerd/security/advisories/GHSA-8647-2jxj-p2rc)
* [GHSA-vwhp-8p66-mq4f (`CVE-2026-95839` Malformed Digest)](https://github.com/containerd/containerd/security/advisories/GHSA-vwhp-8p66-mq4f)
* [GHSA-5p7c-hggf-c748 (`CVE-2026-154488` Mount/Snapshot Leak)](https://github.com/containerd/containerd/security/advisories/GHSA-5p7c-hggf-c748)

---

## Cross-References

* [CRI-O Dossier](../cri-o/README.md)
* [Cloud Hypervisor Dossier](../cloud-hypervisor/README.md)
* [Talos Linux Dossier](../talos/README.md)
* [k0s Dossier](../k0s/README.md)
* [cAdvisor Dossier](../cadvisor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
