# Skopeo

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [podman-container-tools/skopeo](https://github.com/podman-container-tools/skopeo) *(formerly `containers/skopeo`, `projectatomic/skopeo`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** daemonless OCI image registry CLI (`cmd/`, `contrib/`, `default-policy.json`, `default.yaml`, `docs/`, `docs-experimental/`, `integration/`, `systemtest/`, `rpm/`, `vendor/`, `version/`, `go.mod`, `go.sum`, `GOVERNANCE.md`, `LLM_POLICY.md`, `ROADMAP.md`, `SECURITY.md`, `SUPPORT.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Skopeo** (`podman-container-tools/skopeo`, aliases `containers/skopeo`, `projectatomic/skopeo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `podman-container-tools/skopeo` | SPDX `Apache-2.0` | release `v1.25.2` | stars `11,495` | pushed `2026-12-19` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Daemonless `skopeo` Go CLI (`cmd/`) inspects, copies, syncs, and verifies remote OCI images. |
| **TUI** | None | Standard CLI flags and structured JSON output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | None | Docs stored in `docs/` and `docs-experimental/`. |
| **Mobile** | None | Linux/workstation/CI CLI tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `11,495` stars, `964` forks, and `49` open issues on `podman-container-tools/skopeo` (`main` branch).
* **Verified redirect aliases:** `containers/skopeo` and `projectatomic/skopeo` both redirect to `podman-container-tools/skopeo`.
* **Verified release cadence:** `v1.25.2` (`2026-11-16`), `v1.25.0` (`2026-11-11`), and `v1.22.4` (`2026-11-10`).
* **Policy and AI governance:** Root tracks `default-policy.json`, `default.yaml`, `LLM_POLICY.md`, and `GOVERNANCE.md`.

---

## Core Concepts and Technical Mechanisms

* **Daemonless registry CLI (`cmd/`, `vendor/`):** Inspects, copies, deletes, and verifies remote OCI/Docker images without running a local container daemon or pulling full layers.
* **Signature trust policy (`default-policy.json`, `default.yaml`):** Enforces explicit image-signature acceptance rules and transport defaults cleanly.
* **Offline-ready vendoring (`vendor/`, `go.mod`, `go.sum`):** Pins Go dependencies locally for reproducible distro and air-gapped builds.
* **Packaging recipes (`rpm/`, `.packit.yaml`, `Makefile`):** Automates RPM packaging and downstream Fedora/RHEL distribution builds.
* **Multi-tier verification (`integration/`, `systemtest/`, `.fmf/`, `plans/`):** Validates copy, sync, inspect, and policy rejection paths thoroughly.
* **Contributor governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `SUPPORT.md`):** Documents multi-org stewardship and support expectations.
* **AI contribution rules (`LLM_POLICY.md`):** Declares explicit disclosure and quality standards for LLM-assisted patches.
* **Experimental documentation (`docs-experimental/`, `docs/`):** Separates stable CLI contracts from evolving image-signing guides.
* **Static analysis gates (`.golangci.yml`, `hack/`):** Keeps Go code hygiene tight across `964` forks and only `49` open issues.
* **Security posture (`SECURITY.md`, `LICENSE`):** Publishes vulnerability reporting procedures under verified **`Apache-2.0`** licensing.
* **Why Sharbh uses it as Interop:** Sharbh keeps core binaries pure Rust with zero container-daemon deps, and invokes **`Apache-2.0`** `skopeo` strictly out-of-process for daemonless OCI inspection, mirroring, and signature verification (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-verify (Pure Rust)"] --> CLI["skopeo CLI (cmd/, v1.25.2, Apache-2.0)"]
    CLI --> Pol["default-policy.json + default.yaml"]
    CLI --> Src["Remote Registry / OCI Layout"]
    CLI --> Dst["Target Mirror / Local Archive"]
```

---

## Release Notes and Feature Evolution

* **`v1.25.2` (`2026-11-16`, pushed `2026-12-19`, `11,495` stars, `Apache-2.0`):** Active maintenance across both `v1.25.x` (`v1.25.0` `2026-11-11`) and `v1.22.x` (`v1.22.4` `2026-11-10`).
* **Org transfer continuity:** Redirects from both `containers/skopeo` and `projectatomic/skopeo` resolve cleanly to `podman-container-tools/skopeo`.
* **Tiny open backlog (`49` open issues):** Reflects mature, disciplined engineering over a broad install base.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config files:** `default-policy.json`, `default.yaml`, `go.mod`, `.packit.yaml`, and `.golangci.yml`.
* **Security scope:** Never weaken `default-policy.json` to unrestricted `insecureAcceptAnything` on production pipelines; keep registry passwords exclusively inside `srx-vault`.
* **Keybindings:** None; headless CLI utility.

---

## Developer Workflow Analysis

1. **Inspect remote image without pull:** Query digests and architectures via `skopeo` using read-only creds from `srx-vault`.
2. **Enforce signature policy:** Verify pulled or mirrored images against strict `default-policy.json` trust rules.
3. **Sync air-gap mirrors:** Copy pinned image digests directly between registries without touching Docker sockets.
4. **Record receipts:** Archive inspected image digests and copy outcomes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,495` stars, `964` forks, and `49` open issues on `podman-container-tools/skopeo` (`Apache-2.0`).
* **Remote manifest inspection latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Registry-to-registry sync throughput:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Overly permissive policy risk:** Copying default examples that skip signature verification weakens supply-chain guarantees silently.
* **Authfile exposure:** Writing long-lived registry credentials into plaintext auth JSON files exposes tokens to local processes unless vaulted.
* **CLI-only ergonomics:** Lacks built-in web UIs or SBOM indexing compared to full registries like `zot`.

---

## Architectural Trade-offs and Limitations

* **Daemonless single binary vs. full registry server:** Eliminates Docker socket exposure and speeds CI mirroring, while relying on external registries (`zot`, `distribution`) for storage.
* **Strict signature policy vs. setup friction:** `default-policy.json` raises security rigor at the cost of explicit key configuration.
* **External Go CLI vs. embedded Rust:** Sharbh avoids pulling Go image libraries into `srxd` and calls `skopeo` out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** daemonless OCI CLI (`11,495` stars, `49` issues, `v1.25.2`). | CLI-only; no registry server or UI. |
| Explicit `default-policy.json`, `vendor/`, `LLM_POLICY.md`, dual branches. | Plaintext authfile risk if creds stay outside OS vault. |

| Opportunities | Threats |
| :--- | :--- |
| Prime tool for air-gapped CI image mirroring and digest pinning. | `oras` and `crane` compete on lightweight Go registry CLIs. |
| Org redirects (`containers/`, `projectatomic/`) keep ecosystem links green. | Misconfigured trust policies bypass verification quietly. |

* **Strategic takeaway:** Prefer daemonless **`Apache-2.0`** `skopeo` as a clean OCI **`Interop`** helper inside `srx-verify` pipelines without ever exposing Docker sockets.

---

## Competitive Positioning and TCO

| Dimension | Skopeo (`v1.25.2`) | Buildah (`v1.46.1`) | zot (`v2.1.24`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (daemonless CLI) | Go (OCI builder) | Go (OCI registry) | Pure Rust (`srx-verify`) |
| Requires daemon | No | No | Yes (server) | Local `srxd` only |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license cost; teams fund only CI runner compute and upstream registry storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants daemonless registry inspection and air-gap mirroring without privileged Docker sockets.
* **Security operator:** Wants strict signature verification (`default-policy.json`) before promoting images across environments.
* **Developer:** Wants fast remote tag and multi-arch digest checks without pulling gigabytes of image layers locally.
* **Switching costs and lock-in:** Low — standard OCI transports and **`Apache-2.0`** licensing swap cleanly with `crane`, `oras`, or `buildah`.

---

## STRIDE Threat Model

| Category | Risk in Skopeo (`v1.25.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned registry tag swapped maliciously | Require strict `default-policy.json` signatures |
| **Tampering** | Mutable tag copied instead of SHA digest | Pin immutable SHA-256 digests in `srx-verify` |
| **Repudiation** | Unrecorded mirror sync or delete op | Log copy/delete receipts inside `srx-verify` |
| **Information Disclosure** | Registry token stored in plaintext authfile | Inject ephemeral creds strictly from `srx-vault` |
| **Denial of Service** | Mirror loop saturates CI egress | Rate-limit sync jobs inside `srx-policy` |
| **Elevation of Privilege** | Overbroad creds allow deleting prod tags | Scope registry tokens to read/mirror repos only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Policy weakened to accept unsigned image | High | Low | Supply-chain bypass | `srx-policy` lint | Restore strict signature policy immediately |
| Registry auth token expires in CI | Low | Medium | Copy/inspect fails | Exit code check | Rotate token inside `srx-vault` |
| Wrong arch manifest selected | Medium | Low | Runtime exec error | Digest/arch check | Specify explicit platform flag |
| Legacy `containers/skopeo` link drifts | Low | Low | Broken automation | Alias audit | Reference `podman-container-tools/skopeo` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux distro maintainers, DevSecOps teams, and air-gapped CI operators managing OCI registries. |
| **Positioning & Messaging** | Markets daemonless remote image operations: inspecting, copying, and signing content cleanly. |
| **Distribution & Acquisition Channels** | Distributed via `podman-container-tools/skopeo` (`11,495` stars), Fedora/RHEL RPMs, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-daemon portability drives rapid adoption across CI scripts and container build pipelines. |
| **Ecosystem, Partnerships & Moats** | Deep Podman/Red Hat ecosystem trust, `49`-issue maturity, and strict `default-policy.json`. |
| **Retention, Expansion & Risks** | Universal OCI utility retains ops teams; `crane` and `oras` compete on minimal Go binaries. |

### Sharbh Counter-GTM Playbook

* **Zero daemon dependency:** Pair `skopeo` digest inspection with pure-Rust `srx-verify` receipts and zero Docker socket access.
* **Vaulted registry auth:** Replace plaintext auth JSON files with ephemeral creds brokered by `srx-vault`.
* **Strict policy defaults:** Reject `insecureAcceptAnything` defaults via `srx-policy` gates.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Skopeo Effective Today

* Provides an authoritative **`Apache-2.0`** daemonless OCI CLI (`11,495` stars, `49` issues, `v1.25.2`) featuring `default-policy.json`, `vendor/` reproducibility, and `LLM_POLICY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Daemonless OCI `Interop`:** Calls `skopeo` out-of-process for remote digest inspection and mirroring while keeping `srxd` pure Rust (`ADR-0008`).
* **Ephemeral vaulted creds:** Brokers registry tokens strictly through `srx-vault`.
* **Immutable receipts:** Archives verified image digests and policy outcomes inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Plaintext local authfile credential habits outside OS vaults.
* Permissive unsigned image-acceptance policies in starter examples.
* Running unverified mutable tags without SHA-256 receipt pinning.

---

## Primary Sources

* [podman-container-tools/skopeo Repository (Apache-2.0)](https://github.com/podman-container-tools/skopeo)
* [Skopeo `v1.25.2` Release Notes](https://github.com/podman-container-tools/skopeo/releases/tag/v1.25.2)
* [Skopeo `LICENSE` (Apache-2.0)](https://github.com/podman-container-tools/skopeo/blob/main/LICENSE)
* [Skopeo `default-policy.json`](https://github.com/podman-container-tools/skopeo/blob/main/default-policy.json)

---

## Cross-References

* [Buildah Dossier](../buildah/README.md)
* [zot Dossier](../zot/README.md)
* [Distribution Dossier](../distribution/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
