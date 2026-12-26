# Cloud Native Buildpacks pack

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [buildpacks/pack](https://github.com/buildpacks/pack) *(`buildpacks.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** Cloud Native Buildpacks CLI (`cmd/`, `pkg/`, `internal/`, `builder/`, `buildpackage/`, `registry/`, `acceptance/`, `benchmarks/`, `resources/`, `testdata/`, `testhelpers/`, `tools/`, `main.go`, `project.toml`, `Dockerfile`, `Makefile`, `DEVELOPMENT.md`, `RELEASE.md`, `golangci.yaml`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cloud Native Buildpacks pack** (`buildpacks/pack`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `buildpacks/pack` | SPDX `Apache-2.0` | release `v0.41.0` | stars `3,036` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `pack` Go CLI built from `main.go` and `cmd/` converting app source trees into OCI images via buildpacks. |
| **TUI** | None | No built-in full-screen terminal UI. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Ships `project.toml` descriptor conventions, `.gitpod.yml`, and Go library packages (`pkg/`). |
| **Web** | None | No bundled web console inside `buildpacks/pack`. |
| **Mobile** | None | Server/container build CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,036` stars, `382` forks, and `128` open issues on `buildpacks/pack` (`main` branch).
* **CNCF Buildpacks CLI:** Manages `builder/`, `buildpackage/`, and `registry/` workflows driven by `project.toml`.
* **Release cadence:** Latest `v0.41.0` (`2026-12-11`), preceded by `v0.41.0-rc2` (`2026-12-09`) and `v0.41.0-rc1` (`2026-12-04`).
* **Unverified CLI flags:** Specific undocumented flags or env vars are `Undisclosed` without inspecting the pinned `v0.41.0` binary `--help` output.

---

## Core Concepts and Technical Mechanisms

* **CLI command layer (`cmd/`, `main.go`):** Exposes build, builder, buildpack, extension, registry, and stack operations cleanly.
* **Core Go API (`pkg/`, `internal/`):** Implements lifecycle orchestration, image loading, caching, and daemon/registry publishing.
* **Builder specs (`builder/`):** Packages buildpacks, lifecycle binaries, and run images into reusable builder OCI images.
* **Buildpackage tooling (`buildpackage/`):** Bundles individual or composite buildpacks into portable distributable packages.
* **Buildpack registry client (`registry/`):** Resolves and indexes published buildpack references from remote registries.
* **Project descriptor (`project.toml`):** Declares buildpacks, env variables, include/exclude paths, and build metadata per app repo.
* **Acceptance test suite (`acceptance/`):** Verifies end-to-end buildpacks lifecycle execution against real containers and registries.
* **Benchmark harness (`benchmarks/`):** Tracks build performance regressions inside the repository.
* **Test fixtures and helpers (`testdata/`, `testhelpers/`, `resources/`, `tools/`):** Supplies mock registries, sample apps, and repo utilities.
* **Code quality configs (`golangci.yaml`, `codecov.yml`, `Makefile`, `DEVELOPMENT.md`, `RELEASE.md`):** Guides linting, coverage, and release automation.
* **Why Sharbh uses it as Interop:** Sharbh keeps internal packaging pure Rust (`srx-xtask`). It interops optionally with **`Apache-2.0`** `pack` when enterprise apps ship via Cloud Native Buildpacks (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-xtask (Pure Rust)"] --> App["User App (project.toml)"]
    App --> CLI["pack cmd/ (main.go)"]
    CLI --> Builder["builder/ + buildpackage/"]
    CLI --> Reg["registry/ Buildpack Resolution"]
    Builder --> Engine["pkg/ Lifecycle Orchestration"]
    Engine --> OCI["Published OCI Image"]
```

---

## Release Notes and Feature Evolution

* **`v0.41.0` (`2026-12-11`, pushed `2026-12-23`, `3,036` stars, `Apache-2.0`):** Latest stable minor release following two RCs.
* **`v0.41.0-rc2` (`2026-12-09`) and `v0.41.0-rc1` (`2026-12-04`):** Disciplined release-candidate validation cadence.
* **Prior series:** `v0.40.11` and `v0.40.10` reflect mature monthly maintenance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `project.toml`, `builder/`, `buildpackage/`, `Dockerfile`, `Makefile`, `golangci.yaml`, and `go.mod`.
* **Security controls:** Pin trusted builder images by digest, isolate untrusted app builds inside `srx-sandbox`, and store registry push creds inside `srx-vault`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh packaging pure Rust:** Build Sharbh binaries natively with `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Detect `project.toml` repos:** Invoke external `pack` inside `srx-sandbox` only when user apps configure Cloud Native Buildpacks.
3. **Pin builder images:** Verify builder digests and buildpack registry origins via `srx-verify`.
4. **Vault registry creds:** Store OCI push tokens strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,036` stars, `382` forks, and `128` open issues on `buildpacks/pack` (`Apache-2.0`).
* **Cold/warm build latency and image size:** `Unmeasured` inside the Sharbh benchmark harness.
* **Upstream `benchmarks/` results:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Untrusted builder risk:** Running an unverified third-party builder executes arbitrary buildpack code with container build privileges.
* **Docker daemon coupling:** Typical local `pack` flows depend on a running container daemon (such as Docker/Podman), widening the host trust boundary.
* **User pain points:** Heavier image-layer overhead and slower cold builds compared to targeted tools like `ko` (Go) or `apko` (APK), plus opaque lifecycle debugging.

---

## Architectural Trade-offs and Limitations

* **Polyglot zero-Dockerfile convenience vs. daemon/builder weight:** Standardizing builds across languages eases enterprise governance, yet adds builder maintenance and container-daemon coupling.
* **External Go CLI vs. pure-Rust packaging:** Sharbh keeps internal packaging in `srx-xtask` and treats `pack` strictly as an **`Interop`** tool.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** CNCF CLI (`3,036` stars, `v0.41.0`, `128` issues). | Usually requires Docker/Podman daemon and large builder images. |
| Broad polyglot `builder/` + `project.toml` + `registry/` ecosystem. | Less transparent debugging than minimal `ko` or `apko` specs. |

| Opportunities | Threats |
| :--- | :--- |
| Standardized enterprise app-to-OCI path without hand-written Dockerfiles. | `ko`, `apko`/`melange`, and `BuildKit` compete strongly on speed/size. |
| Clear `acceptance/` and `benchmarks/` suites support reliable releases. | Untrusted builders or unpinned digests weaken supply-chain integrity. |

* **Strategic takeaway:** Keep Sharbh packaging pure Rust (`srx-xtask`), and interop cleanly with **`Apache-2.0`** `pack` when user enterprises standardize on Cloud Native Buildpacks.

---

## Competitive Positioning and TCO

| Dimension | pack (`v0.41.0`) | ko (`v0.19.2`) | apko (`v1.5.26`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Target input | Polyglot app source | Go packages | Signed APK packages | Pure-Rust crates (`srx-xtask`) |
| Docker daemon needed | Typically Yes | No | No | No |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund container builders, registry storage, and CI runner compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized, repeatable polyglot OCI builds across enterprise teams without maintaining hundreds of Dockerfiles.
* **Application developer:** Wants push-button image builds declared via `project.toml`.
* **Security operator:** Wants centralized base-image rebasing and digest-pinned builders verified in `srx-verify`.
* **Switching costs and lock-in:** Low to moderate — standard OCI outputs and concise `project.toml` descriptors keep exit friction modest.

---

## STRIDE Threat Model

| Category | Risk in pack (`v0.41.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue buildpack registry impersonates official pack | Pin builder and buildpack digests explicitly |
| **Tampering** | Compromised builder injects malicious layers | Verify builder provenance inside `srx-verify` |
| **Repudiation** | Unrecorded lifecycle build metadata | Archive build digests and signed Git commits |
| **Information Disclosure** | Env secrets baked into image layers | Inject secrets at runtime via `srx-vault` |
| **Denial of Service** | Large builder downloads saturate CI/disk | Cache builders and bound runs in `srx-sandbox` |
| **Elevation of Privilege** | Privileged Docker socket access exposed | Avoid exposing Docker socket to agent sandboxes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unverified builder digest used | Critical | Medium | Compromised app OCI image | Digest audit in `srx-verify` | Pin verified digest and rebuild |
| Docker socket exposed to agent | Critical | Low | Full host root escape | `srx-sandbox` policy block | Revoke socket mount immediately |
| Buildpack resolution failure | Medium | Medium | CI build stall | `registry/` error log | Mirror buildpack or pin version |
| Large image layer bloat | Low | Medium | Slow deploys / registry cost | Image size check | Switch to slimmer builder or `apko` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams standardizing polyglot app-to-container builds (PaaS, Kubernetes). |
| **Positioning & Messaging** | Markets "CLI for building apps using Cloud Native Buildpacks." |
| **Distribution & Acquisition Channels** | Distributed via `buildpacks/pack` (`3,036` stars), `buildpacks.io`, Homebrew, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | PaaS ecosystems (Heroku/Paketo-style workflows) drive enterprise standardization onto Buildpacks. |
| **Ecosystem, Partnerships & Moats** | CNCF governance, `builder/` + `registry/` specs, and clean **`Apache-2.0`** license. |
| **Retention, Expansion & Risks** | Standard builder stacks retain enterprises; `ko`, `apko`, and `BuildKit` compete for smaller teams. |

### Sharbh Counter-GTM Playbook

* **Zero-daemon pure-Rust builds:** Keep Sharbh internal packaging strictly inside `srx-xtask` (`ADR-0008`).
* **Clean `Interop` boundary:** Invoke external `pack` for `project.toml` repos without mounting privileged Docker sockets into agents.
* **Vaulted registry creds:** Store push secrets inside `srx-vault` and verify builder digests in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cloud Native Buildpacks pack Effective Today

* Offers a mature **`Apache-2.0`** CNCF CLI (`3,036` stars, `v0.41.0`) with `builder/`, `buildpackage/`, `registry/`, `acceptance/`, and `benchmarks/`.

### 2. How Sharbh Outperforms or Uses It

* **Optional polyglot OCI interop:** Invokes external `pack` when user repositories define `project.toml` (`ADR-0008`).
* **Zero-daemon native builds:** Keeps Sharbh's own builds and packaging pure Rust inside `srx-xtask`.
* **Fail-closed sandbox hygiene:** Refuses to expose privileged Docker sockets to agent sandboxes (`srx-sandbox`, `srx-vault`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a privileged Docker daemon socket for typical local image builds.
* Opaque multi-layer lifecycle builders compared to minimal deterministic specs.
* Mixing external build secrets into container build-time environment variables.

---

## Primary Sources

* [buildpacks/pack Repository (Apache-2.0)](https://github.com/buildpacks/pack)
* [Cloud Native Buildpacks Official Site](https://buildpacks.io)
* [pack `v0.41.0` Release Notes](https://github.com/buildpacks/pack/releases/tag/v0.41.0)
* [pack `DEVELOPMENT.md`](https://github.com/buildpacks/pack/blob/main/DEVELOPMENT.md)

---

## Cross-References

* [ko Dossier](../ko/README.md)
* [apko Dossier](../apko/README.md)
* [melange Dossier](../melange/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
