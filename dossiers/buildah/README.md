# Buildah

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [podman-container-tools/buildah](https://github.com/podman-container-tools/buildah) *(`buildah.io`; formerly `containers/buildah`, `projectatomic/buildah`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** daemonless OCI image builder (`cmd/`, `imagebuildah/`, `pkg/`, `internal/`, `chroot/`, `copier/`, `define/`, `manifests/`, `bind/`, `seccomp.go`, `selinux.go`, `run_linux.go`, `run_freebsd.go`, `scan.go`, `tests/`, `docs/`, `vendor/`, `go.mod`, `go.sum`, `GOVERNANCE.md`, `LLM_POLICY.md`, `SECURITY.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Buildah** (`podman-container-tools/buildah`, aliases `containers/buildah`, `projectatomic/buildah`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `podman-container-tools/buildah` | SPDX `Apache-2.0` | release `v1.46.1` | stars `9,237` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Daemonless `buildah` Go CLI (`cmd/`, `buildah.go`) builds OCI and Docker-format images without a background daemon. |
| **TUI** | None | Standard CLI flags and build step output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | None | Site docs at `buildah.io` and Markdown inside `docs/`. |
| **Mobile** | None | Linux/FreeBSD/CI image-build CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,237` stars, `961` forks, and `210` open issues on `podman-container-tools/buildah` (`main` branch).
* **Verified redirect aliases:** `containers/buildah` and `projectatomic/buildah` both redirect to `podman-container-tools/buildah`.
* **Verified release cadence:** `v1.46.1` (`2026-11-11`), `v1.43.6` (`2026-11-11`), and `v1.46.0` (`2026-10-21`), pushed `2026-12-22`.
* **OS isolation & portability files:** Root tracks `seccomp.go`, `selinux.go`, `run_linux.go`, `run_freebsd.go`, `chroot/`, and `copier/`.

---

## Core Concepts and Technical Mechanisms

* **Daemonless OCI builder (`cmd/`, `buildah.go`, `imagebuildah/`):** Builds standard OCI images from `Containerfile`/`Dockerfile` specs or scripted step commands without a root Docker daemon.
* **Hardened isolation primitives (`seccomp.go`, `selinux.go`, `chroot/`):** Applies seccomp filters, SELinux labels, and chroot isolation during `RUN` build steps.
* **Safe file copy engine (`copier/`, `bind/`):** Handles bind mounts and archive extraction cleanly across rootless and rootful builds.
* **Multi-arch manifest support (`manifests/`, `convertcw.go`):** Assembles and converts multi-architecture manifest lists directly inside the CLI.
* **Cross-platform run backends (`run_linux.go`, `run_freebsd.go`, `run_unix.go`):** Extends build execution abstractions beyond Linux to FreeBSD targets.
* **Image lifecycle helpers (`pull.go`, `push.go`, `commit.go`, `mount.go`, `digester.go`, `scan.go`):** Covers complete image creation, digest computation, and scanning workflows.
* **Offline-ready vendoring (`vendor/`, `go.mod`, `go.sum`):** Pins Go dependencies locally for deterministic distro and air-gapped CI builds.
* **Comprehensive tests (`tests/`, `*_test.go`, `.fmf/`, `plans/`):** Validates build steps, rootless mode, and OCI compliance continuously.
* **Governance & AI policy (`GOVERNANCE.md`, `LLM_POLICY.md`, `ROADMAP.md`, `SECURITY.md`):** Documents transparent stewardship and contribution rules.
* **Why Sharbh uses it as Interop:** Sharbh builds its own pure-Rust binaries via `cargo xtask` with zero container daemon, and invokes **`Apache-2.0`** `buildah` strictly out-of-process inside CI when packaging OCI images rootlessly (`ADR-0008`).

```mermaid
flowchart LR
    CI["CI / srx-sandbox (Pure Rust)"] --> CLI["buildah CLI (cmd/ + imagebuildah/, v1.46.1, Apache-2.0)"]
    CLI --> Iso["chroot/ + seccomp.go + selinux.go"]
    CLI --> Cop["copier/ + bind/ + manifests/"]
    CLI --> Reg["OCI Archive / Registry (via skopeo)"]
```

---

## Release Notes and Feature Evolution

* **`v1.46.1` (`2026-11-11`, pushed `2026-12-22`, `9,237` stars, `Apache-2.0`):** Active dual-track maintenance alongside `v1.43.6` (`2026-11-11`) and `v1.46.0` (`2026-10-21`).
* **Org transfer continuity:** Redirects from `containers/buildah` and `projectatomic/buildah` resolve cleanly to `podman-container-tools/buildah`.
* **Rich contributor activity:** `961` forks and `210` open issues across Linux, FreeBSD, and rootless OCI workflows.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `go.mod`, `vendor/`, `seccomp.go`, `selinux.go`, `.golangci.yml`, and `.packit.yaml`.
* **Security scope:** Prefer rootless builds, keep registry push tokens exclusively inside `srx-vault`, and never pass raw host secrets into build args (`ARG`/`ENV`) where image layers retain them permanently.
* **Keybindings:** None; headless CLI image builder.

---

## Developer Workflow Analysis

1. **Prefer rootless CI builds:** Run `buildah` inside isolated CI runners without mounting `/var/run/docker.sock`.
2. **Pass secrets ephemerally:** Mount short-lived build secrets outside committed layers rather than `ENV`/`ARG`.
3. **Verify outputs via `skopeo`:** Inspect final manifest digests and push receipts cleanly inside `srx-verify`.
4. **Keep local ADE clean:** Build Sharbh itself strictly with `cargo xtask` (`srx-xtask`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,237` stars, `961` forks, and `210` open issues on `podman-container-tools/buildah` (`Apache-2.0`).
* **Cold OCI layer build latency vs. BuildKit/`ko`:** `Unmeasured` inside the Sharbh benchmark harness.
* **Rootless build peak RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Build-step secret leakage:** Passing API keys inside `Containerfile` `ARG`/`ENV` persists credentials in image history unless ephemeral mounts are enforced.
* **Symlink/copy hazards (`copier/`):** Extracting untrusted build contexts requires hardened path canonicalization (`copier/`) and strict `chroot/` boundaries.
* **Linux-first runtime:** Full container `RUN` execution targets Linux/FreeBSD; macOS/Windows developers rely on remote/VM Linux builders.

---

## Architectural Trade-offs and Limitations

* **Daemonless rootless builds vs. BuildKit cache ecosystem:** Eliminates privileged Docker daemons cleanly while offering different distributed caching ergonomics than BuildKit.
* **Full `Containerfile` generality vs. distroless `ko`/`apko`:** Supports arbitrary polyglot builds at the cost of larger attack surfaces than shell-free `apko` images.
* **External Go CLI vs. embedded Rust:** Sharbh avoids pulling Go OCI builders into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** daemonless builder (`9,237` stars, `v1.46.1`). | Linux/FreeBSD execution; macOS requires VM builder. |
| Hardened `seccomp.go`, `selinux.go`, `chroot/`, `copier/`, `LLM_POLICY.md`. | `210` open issues; `ARG`/`ENV` secret-leak footgun remains. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs seamlessly with `skopeo` for rootless secure CI pipelines. | `ko`, `apko`, and BuildKit compete strongly on specialized builds. |
| Dual `v1.46`/`v1.43` branches serve enterprise Linux distros. | Complex rootless UID/GID mapping frustrates new users. |

* **Strategic takeaway:** Recommend rootless **`Apache-2.0`** `buildah` + `skopeo` as a clean daemonless CI **`Interop`** stack, keeping secrets strictly out of image layers via `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Buildah (`v1.46.1`) | Skopeo (`v1.25.2`) | apko (`v1.5.26`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (daemonless) | Go (daemonless) | Go (APK-to-OCI) | Pure Rust (`srx-xtask`) |
| Build generality | Full `Containerfile` | Copy/inspect only | Shell-free APK | Cargo native |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund only CI compute and registry storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CI/CD engineer:** Wants daemonless, rootless OCI builds inside unprivileged Kubernetes pods or Linux runners.
* **Security operator:** Wants seccomp/SELinux-hardened `RUN` isolation and zero Docker socket exposure.
* **Developer:** Wants familiar `Containerfile`/`Dockerfile` syntax with multi-arch `manifests/` support.
* **Switching costs and lock-in:** Low — standard `Containerfile` specs and OCI output move freely across `buildah`, BuildKit, and `podman`.

---

## STRIDE Threat Model

| Category | Risk in Buildah (`v1.46.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Poisoned base image tag pulled mutable | Pin base image SHA-256 digests in `srx-verify` |
| **Tampering** | Malicious symlink escapes `copier/` | Enforce rootless `chroot/` + strict `srx-sandbox` |
| **Repudiation** | Unrecorded CI image build inputs | Archive build receipts & digests in `srx-verify` |
| **Information Disclosure** | Secret leaked inside `ENV`/`ARG` layer | Block secret args; inject ephemeral `srx-vault` mounts |
| **Denial of Service** | Runaway `RUN` build fills CI disk | Apply disk/time quotas via `srx-policy` |
| **Elevation of Privilege** | Rootful build escapes container step | Require rootless mode + `seccomp.go` defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Build secret baked into layer | Critical | Medium | Credential leak | Secret scanner | Rotate key in `srx-vault` and rebuild cleanly |
| Rootless UID mapping error | Medium | Medium | Build step fails | Exit code log | Adjust subuid/subgid runner configuration |
| Base image digest drift | High | Low | Non-reproducible build | Digest check | Pin exact SHA-256 digest in `Containerfile` |
| Disk full during multi-arch build | Medium | Medium | CI job failure | Runner telemetry | Prune intermediate build caches |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Linux, Kubernetes CI, and DevSecOps teams replacing privileged Docker-in-Docker builds. |
| **Positioning & Messaging** | Markets "A tool that facilitates building OCI images" daemonlessly (`buildah.io`). |
| **Distribution & Acquisition Channels** | Distributed via `podman-container-tools/buildah` (`9,237` stars), Fedora/RHEL RPMs, and docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-daemon security compliance drives drop-in replacement of privileged Docker CI jobs. |
| **Ecosystem, Partnerships & Moats** | Deep Podman/OpenShift heritage, `seccomp`/`selinux` hardening, and `v1.46`/`v1.43` stability. |
| **Retention, Expansion & Risks** | Universal `Containerfile` compatibility retains users; `apko`/`ko` win narrow distroless niches. |

### Sharbh Counter-GTM Playbook

* **Daemonless CI defaults:** Pair `buildah` and `skopeo` out-of-process with pure-Rust `srx-verify` receipts.
* **Zero layered secrets:** Enforce ephemeral `srx-vault` secret injection and reject `ENV`/`ARG` credentials via `srx-policy`.
* **Pinned base images:** Require SHA-256 base-image digests tracked inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Buildah Effective Today

* Ships a proven **`Apache-2.0`** daemonless OCI image builder (`9,237` stars, `961` forks, `v1.46.1`) with `seccomp.go`, `selinux.go`, `copier/`, `manifests/`, and FreeBSD backends.

### 2. How Sharbh Outperforms or Uses It

* **Rootless CI `Interop`:** Executes `buildah` strictly out-of-process inside isolated CI runners without Docker sockets (`ADR-0008`).
* **Layer-safe secret policy:** Blocks `ENV`/`ARG` credentials and keeps push tokens inside `srx-vault`.
* **Digest-backed verification:** Tracks final OCI digests and scan results inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring privileged Docker-in-Docker daemons inside developer or CI environments.
* Baking secrets permanently into container image layer metadata.
* Pulling mutable unpinned base image tags across builds.

---

## Primary Sources

* [podman-container-tools/buildah Repository (Apache-2.0)](https://github.com/podman-container-tools/buildah)
* [Buildah Official Site](https://buildah.io)
* [Buildah `v1.46.1` Release Notes](https://github.com/podman-container-tools/buildah/releases/tag/v1.46.1)
* [Buildah `LICENSE` (Apache-2.0)](https://github.com/podman-container-tools/buildah/blob/main/LICENSE)

---

## Cross-References

* [Skopeo Dossier](../skopeo/README.md)
* [apko Dossier](../apko/README.md)
* [ko Dossier](../ko/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
