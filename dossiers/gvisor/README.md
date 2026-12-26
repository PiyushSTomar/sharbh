# gVisor

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B — Container Sandboxes)
* **Source / Distribution:** [gvisor/gvisor](https://github.com/gvisor/gvisor) *(`gvisor.dev`; formerly `google/gvisor`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** user-space application kernel & OCI runtime (`runsc/`, `pkg/`, `shim/`, `sandboxexec/`, `vdso/`, `webhook/`, `test/`, `tools/`, `images/`, `examples/`, `g3doc/`, `debian/`, `governance/`, `MODULE.bazel`, `BUILD`, `buildbuddy.yaml`, `nogo.yaml`, `AGENTS.md`, `.agents/`, `.gemini/`, `SECURITY.md`, `GOVERNANCE.md`, `ADOPTERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **gVisor** (`gvisor/gvisor`, alias `google/gvisor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gvisor/gvisor` | SPDX `Apache-2.0` | release `release-20261226.0` | stars `20,422` | pushed `2026-12-26` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `runsc` OCI runtime binary (`runsc/`) integrates with containerd (`shim/`), Docker, and Kubernetes. |
| **TUI** | None | Headless container sandbox runtime. |
| **Desktop GUI** | None | No desktop interface. |
| **IDE** | Partial | Ships `AGENTS.md`, `.agents/`, and `.gemini/` contributor guidance. |
| **Web** | None | Documentation site at `gvisor.dev`; no bundled web console. |
| **Mobile** | None | Linux server/workstation runtime. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `20,422` stars, `2,168` forks, and `626` open issues on `gvisor/gvisor` (`master` branch).
* **Verified redirect alias:** `google/gvisor` redirects to `gvisor/gvisor`.
* **Daily release cadence:** `release-20261226.0` (`2026-12-26`), `release-20261225.0`, and `release-20261224.0`.
* **Runtime components:** `runsc/` (OCI runtime), `shim/` (containerd shim), `sandboxexec/`, `vdso/`, and `webhook/` (Kubernetes admission webhook).

---

## Core Concepts and Technical Mechanisms

* **User-space application kernel (`pkg/`, `runsc/`):** Implements a memory-safe Go kernel (Sentry) that intercepts Linux syscalls before they touch the host kernel.
* **OCI runtime entrypoint (`runsc/`):** Drop-in runtime replacing `runc` for containerd, Docker, and Kubernetes pod isolation.
* **Containerd shim integration (`shim/`):** Bridges Kubernetes CRI lifecycle events cleanly into `runsc` sandboxes.
* **Nested sandbox helper (`sandboxexec/`):** Supports constrained command execution workflows inside sandboxed contexts.
* **Virtual dynamic shared object (`vdso/`):** Accelerates hot syscall paths (such as clocks) inside user space without host kernel transitions.
* **Admission webhook (`webhook/`):** Automates runtime-class enforcement inside Kubernetes clusters.
* **Bazel build graph (`MODULE.bazel`, `BUILD`, `buildbuddy.yaml`):** Produces deterministic builds and remote-cached CI verification.
* **Static analysis guardrails (`nogo.yaml`):** Enforces custom Go static checks at compile time to eliminate memory and concurrency hazards.
* **Packaging & docs (`debian/`, `images/`, `examples/`, `g3doc/`):** Delivers APT packages, test container images, and thorough architecture guides.
* **Governance & security (`GOVERNANCE.md`, `ADOPTERS.md`, `SECURITY.md`, `governance/`):** Documents open multi-party governance and vulnerability disclosure policy.
* **Agent config metadata (`AGENTS.md`, `.agents/`, `.gemini/`):** Guides AI-assisted contributor workflows cleanly inside the repo.
* **Why Sharbh uses it as Interop:** Sharbh uses native lightweight OS sandboxing inside pure-Rust `srx-sandbox` (`Landlock`/`Seatbelt`), and offers **`Apache-2.0`** `gVisor` (`runsc`) as an optional high-isolation Linux **`Interop`** backend for untrusted multi-tenant agent workloads (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-sandbox (Pure Rust)"] --> K8s["Docker / containerd (shim/) / K8s (webhook/)"]
    K8s --> Runsc["runsc OCI Runtime (release-20261226.0, Apache-2.0)"]
    Runsc --> Sentry["Go User-Space Kernel (pkg/ + vdso/)"]
    Sentry --> Host["Filtered Host Linux Kernel"]
```

---

## Release Notes and Feature Evolution

* **`release-20261226.0` (`2026-12-26`, pushed `2026-12-26`, `20,422` stars, `Apache-2.0`):** Continuous daily release train (`release-20261226.0`, `release-20261225.0`, `release-20261224.0`).
* **Strong production footprint:** `2,168` forks, `ADOPTERS.md`, and `GOVERNANCE.md` reflect broad cloud-provider and Kubernetes usage.
* **Active AI-contributor hygiene:** Maintains `AGENTS.md`, `.agents/`, and `.gemini/` directly in `master`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `MODULE.bazel`, `BUILD`, `buildbuddy.yaml`, `nogo.yaml`, `debian/`, and `webhook/` manifests.
* **Security controls:** Enforce non-root execution, read-only rootfs where possible, and explicit network egress caps inside `srx-sandbox` and `srx-policy`.
* **Keybindings:** None; headless OCI sandbox runtime.

---

## Developer Workflow Analysis

1. **Keep local Sharbh fast:** Default to lightweight native `srx-sandbox` isolation for normal developer tasks.
2. **Select `runsc` for high-risk Linux workloads:** Invoke `gVisor` (`runsc`) as an **`Interop`** OCI runtime when executing untrusted agent code or multi-tenant CI jobs.
3. **Track daily releases:** Pin exact `release-YYYYMMDD.0` digests inside cluster manifests and verify via `srx-verify`.
4. **Enforce admission policy:** Apply `webhook/` runtime-class checks strictly on Kubernetes pools serving autonomous workers.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `20,422` stars, `2,168` forks, and `626` open issues on `gvisor/gvisor` (`Apache-2.0`).
* **Syscall interception & I/O overhead vs. `runc`/`kata`:** `Unmeasured` inside the Sharbh benchmark harness.
* **Cold sandbox startup latency & RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Strong syscall defense-in-depth:** Intercepting syscalls in a Go user-space kernel cuts host-kernel attack surface significantly compared to plain `runc`.
* **Syscall compatibility edge cases:** Niche Linux syscalls, GPU passthrough, or `io_uring`-heavy workloads can behave differently inside Sentry than bare Linux.
* **Large open backlog:** `626` open issues reflect deep kernel-emulation scope and active compatibility tuning.
* **Linux-only runtime:** Does not provide native macOS or Windows workstation isolation.

---

## Architectural Trade-offs and Limitations

* **Syscall-interception speed vs. VM hardware isolation:** Starts faster and uses less memory than microVMs (`kata-containers`), yet shares the host kernel through Go emulation rather than full VT-x/AMD-V virtualization.
* **High security vs. I/O overhead:** Heavy filesystem or network workloads can pay interception overhead relative to native `runc` containers.
* **External Go/Bazel runtime vs. embedded Rust:** Sharbh avoids compiling Go/Bazel into `srxd` and treats `runsc` cleanly as an **`Interop`** target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Battle-tested **`Apache-2.0`** user-space kernel (`20,422` stars, daily releases). | Higher syscall/I/O overhead than native `runc` on hot paths. |
| Strong syscall reduction + `shim/` + `webhook/` + `GOVERNANCE.md`. | Linux-only; occasional syscall compatibility gaps (`626` open issues). |

| Opportunities | Threats |
| :--- | :--- |
| Ideal optional sandbox backend for untrusted AI coding agents. | Hardware microVMs (`kata-containers`, Firecracker) offer stricter isolation. |
| Daily release cadence delivers fast fixes and security hardening. | Bazel + Go build chain deters lightweight single-binary embedding. |

* **Strategic takeaway:** Keep `srx-sandbox` native for low-latency dev loops, and offer **`Apache-2.0`** `gVisor` (`runsc`) as a first-class optional Linux **`Interop`** isolation tier for hostile or multi-tenant agent execution.

---

## Competitive Positioning and TCO

| Dimension | gVisor (`release-20261226.0`) | Kata Containers (`4.5.0`) | Sharbh Core (`srx-sandbox`) |
| --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (user-space kernel) | Rust (microVM VMM/runtime) | Pure Rust (OS primitives) |
| Isolation boundary | Syscall emulation (Sentry) | Hardware virtualization (VM) | OS sandbox (`Landlock`/`Seatbelt`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund compute overhead from syscall interception and pinned daily release maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants drop-in OCI sandboxing (`runsc`) for untrusted containers and multi-tenant Kubernetes pods.
* **Security operator:** Wants dramatically reduced host-kernel syscall exposure without booting full nested VMs everywhere.
* **AI agent developer:** Wants fast disposable sandboxes where untrusted generated tests cannot compromise the host.
* **Switching costs and lock-in:** Low — standard OCI (`runsc`, `shim/`) lets clusters swap between `runc`, `gVisor`, and `Kata Containers` cleanly.

---

## STRIDE Threat Model

| Category | Risk in gVisor (`release-20261226.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unverified `runsc` binary swapped on node | Pin release digest and verify via `srx-verify` |
| **Tampering** | Misconfigured runtime class reverts to `runc` | Enforce `webhook/` and fail-closed `srx-policy` |
| **Repudiation** | Missing record of sandbox execution profile | Log OCI runtime digest inside `srx-verify` |
| **Information Disclosure** | Host mounts or env vars passed into container | Block host secret mounts; broker via `srx-vault` |
| **Denial of Service** | Unbounded guest workload exhausts Sentry memory | Apply strict cgroup/policy caps in `srx-policy` |
| **Elevation of Privilege** | Sentry bug allows escape to host kernel | Pin daily patched builds + non-root host posture |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| App uses unsupported Linux syscall | Medium | Medium | Workload crash | `runsc` debug logs | Switch profile to `kata-containers` VM |
| I/O latency regression on file-heavy build | Low | Medium | Slower agent build | Benchmark metric | Tune filesystem mode or local cache |
| Daily release introduces regression | Medium | Low | Cluster pod failure | Canary rollout | Pin prior `release-YYYYMMDD.0` tag |
| RuntimeClass silently falls back to `runc` | High | Low | Weakened isolation | `webhook/` check | Fail closed inside `srx-policy` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud providers, Kubernetes platform teams, and AI sandbox operators running untrusted code on Linux. |
| **Positioning & Messaging** | Markets "An application kernel for containers" delivering strong isolation with standard OCI ergonomics (`gvisor.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `gvisor/gvisor` (`20,422` stars), `google/gvisor` redirect, APT `debian/` packages, and containerd `shim/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-rewrite OCI swap (`--runtime=runsc`) pulls security-sensitive teams into fast sandbox adoption. |
| **Ecosystem, Partnerships & Moats** | Deep Google Cloud heritage, daily release discipline, `ADOPTERS.md`, and `GOVERNANCE.md`. |
| **Retention, Expansion & Risks** | Production reliability retains Kubernetes fleets; microVMs compete for strict kernel-compatibility workloads. |

### Sharbh Counter-GTM Playbook

* **Tiered sandbox policy:** Default to fast native `srx-sandbox`, escalate untrusted Linux runs to **`Apache-2.0`** `gVisor`, and offer `Kata Containers` when full VM semantics matter.
* **Zero Go/Bazel core bloat:** Keep `srxd` pure Rust while invoking `runsc` strictly out-of-process (`ADR-0008`).
* **Receipt-backed runtime pinning:** Record exact `runsc` release tags and image digests inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes gVisor Effective Today

* Delivers a mature, **`Apache-2.0`** user-space Linux kernel (`20,422` stars, `2,168` forks, daily `release-20261226.0`) with drop-in `runsc` OCI support, `shim/`, and `webhook/`.

### 2. How Sharbh Outperforms or Uses It

* **Optional Linux high-isolation tier:** Invokes `runsc` via `srx-sandbox` for untrusted multi-tenant agent execution without pulling Go/Bazel into Sharbh core (`ADR-0008`).
* **Fail-closed runtime selection:** Prevents silent fallback to weak `runc` through `srx-policy` and logs digests in `srx-verify`.
* **Vaulted agent credentials:** Keeps API tokens outside container mounts inside `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a Go/Bazel build graph for core workstation ADE binaries.
* Linux-only isolation without cross-platform macOS/Windows native sandboxes.
* Syscall compatibility surprises on I/O-heavy builds without an explicit VM fallback tier.

---

## Primary Sources

* [gvisor/gvisor Repository (Apache-2.0)](https://github.com/gvisor/gvisor)
* [gVisor Official Site](https://gvisor.dev)
* [gVisor `release-20261226.0` Release Notes](https://github.com/gvisor/gvisor/releases/tag/release-20261226.0)
* [gVisor `LICENSE` (Apache-2.0)](https://github.com/gvisor/gvisor/blob/master/LICENSE)

---

## Cross-References

* [Kata Containers Dossier](../kata-containers/README.md)
* [Cloud Hypervisor Dossier](../cloud-hypervisor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
