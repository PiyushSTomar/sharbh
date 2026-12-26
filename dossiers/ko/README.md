# ko

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ko-build/ko](https://github.com/ko-build/ko) *(`ko.build`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** Dockerfile-less OCI image builder (`cmd/`, `pkg/`, `internal/`, `test/`, `docs/`, `hack/`, `main.go`, `.ko.yaml`, `.goreleaser.yml`, `.golangci.yaml`, `ROADMAP.md`, `MAINTAINERS.md`, `mkdocs.yml`, `integration_test.sh`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ko** (`ko-build/ko`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ko-build/ko` | SPDX `Apache-2.0` | release `v0.19.2` | stars `8,613` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ko` Go CLI built from `main.go` and `cmd/` for building, publishing, and applying Go OCI images. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | Partial | Ships `.ko.yaml`, `docs/`, and Go library packages inside `pkg/`. |
| **Web** | None | No bundled web console. |
| **Mobile** | None | Server/container build CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `google/ko` redirects on GitHub to `ko-build/ko`.
* **Verified repository scale:** `8,613` stars, `471` forks, and `35` open issues on `ko-build/ko` (`main` branch).
* **Minimal footprint:** No Docker daemon requirement; builds directly from Go packages via `.ko.yaml`.
* **Release cadence:** Latest `v0.19.2` (`2026-12-15`), preceded by `v0.19.1` (`2026-06-29`) and `v0.19.0` (`2026-06-26`).

---

## Core Concepts and Technical Mechanisms

* **Dockerfile-less Go OCI builder (`pkg/`, `internal/`):** Compiles Go binaries and assembles OCI image layers directly without invoking a Docker daemon.
* **CLI command surface (`cmd/`, `main.go`):** Exposes build, resolve, apply, and publish workflows for Kubernetes and container registries.
* **Declarative config (`.ko.yaml`):** Configures base images, build flags, and per-import overrides declaratively inside repositories.
* **Test and integration suites (`test/`, `integration_test.sh`):** Validates image publishing, reproducibility, and CLI behavior.
* **Release automation (`.goreleaser.yml`, `.golangci.yaml`):** Ships cross-platform Go binaries under strict lint checks.
* **Governance docs (`ROADMAP.md`, `MAINTAINERS.md`, `code-of-conduct.md`, `CONTRIBUTING.md`):** Tracks community ownership and release direction.
* **Documentation site (`docs/`, `mkdocs.yml`, `CNAME`):** Publishes guides hosted at `ko.build`.
* **Maintenance scripts (`hack/`):** Supports repository verification and CI checks.
* **Woke lint config (`.wokeignore`):** Manages inclusive-language CI exceptions.
* **Ecosystem adoption:** Used directly inside peer supply-chain repositories (`chainguard-dev/apko` and `chainguard-dev/melange` both ship `.ko.yaml`).
* **Why Sharbh uses it as Interop:** Sharbh packages pure-Rust binaries via `cargo xtask` (`srx-xtask`). It interops optionally with **`Apache-2.0`** `ko` when external Go services build and publish OCI images without Dockerfiles (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-xtask (Pure Rust)"] --> GoRepo["External Go Repo (.ko.yaml)"]
    GoRepo --> CLI["ko cmd/ (No Docker Daemon)"]
    CLI --> Build["pkg/ Build + Layer Assembly"]
    Build --> Reg["OCI Registry (Digest-Pinned)"]
    Apko["apko / melange (.ko.yaml Users)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.19.2` (`2026-12-15`, pushed `2026-12-25`, `8,613` stars, `Apache-2.0`):** Latest patch release on the `v0.19.x` line (`ko-build/ko`).
* **`v0.19.1` (`2026-06-29`) and `v0.19.0` (`2026-06-26`):** Prior minor and quick patch releases.
* **Low open-issue backlog:** Only `35` open issues across `8,613` stars highlights focused scope and stability.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.ko.yaml`, `.goreleaser.yml`, `.golangci.yaml`, `go.mod`, `mkdocs.yml`, and `ROADMAP.md`.
* **Security controls:** Pin base image references by digest in `.ko.yaml`, store registry push credentials strictly in `srx-vault`, and verify published digests via `srx-verify`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh packaging pure Rust:** Build Sharbh binaries and packages with `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Detect `.ko.yaml` Go repos:** Invoke external `ko` inside `srx-sandbox` when Go services publish OCI images.
3. **Pin base images:** Audit `.ko.yaml` base image digests before publishing production artifacts.
4. **Vault registry tokens:** Store OCI push credentials strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,613` stars, `471` forks, and `35` open issues on `ko-build/ko` (`Apache-2.0`).
* **Image build time and layer push throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Published image size vs. Dockerfile:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Mutable base image tags:** Using unpinned base image tags inside `.ko.yaml` risks supply-chain drift across builds.
* **Registry credential exposure:** Misconfigured push tokens inside CI or agent shells expose container registries.
* **User pain points:** Go-only scope excludes Rust, C++, Python, and TypeScript builds; teams needing multi-language OCI builds pair it with `apko` or `pack`.

---

## Architectural Trade-offs and Limitations

* **Daemonless Go simplicity vs. single-language scope:** Eliminating Dockerfiles makes Go image builds fast and clean, yet covers Go only.
* **External Go CLI vs. pure-Rust packaging:** Sharbh keeps internal packaging in `srx-xtask` and treats `ko` strictly as an **`Interop`** target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** daemonless builder (`8,613` stars, `35` issues, `v0.19.2`). | Go-only scope; cannot package Rust or polyglot apps directly. |
| Trusted by `apko` and `melange`; zero Docker daemon required. | Unpinned `.ko.yaml` base images risk supply-chain drift. |

| Opportunities | Threats |
| :--- | :--- |
| Fits cleanly into zero-daemon hardened CI pipelines. | `apko`, `pack`, and `BuildKit` cover broader multi-language needs. |
| Digest-first OCI publishing matches Sharbh provenance goals. | Legacy `google/ko` links can point readers to outdated docs. |

* **Strategic takeaway:** Keep Sharbh packaging pure Rust (`srx-xtask`), and interop cleanly with **`Apache-2.0`** `ko` for external Go OCI builds.

---

## Competitive Positioning and TCO

| Dimension | ko (`v0.19.2`) | apko (`v1.5.26`) | pack (`v0.41.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Target input | Go source packages | APK packages (YAML) | Polyglot app source | Pure-Rust crates (`srx-xtask`) |
| Docker daemon needed | No | No | Yes (typically) | No |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund only Go build compute and OCI registry storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Go developer:** Wants fast, repeatable OCI images directly from Go packages without authoring Dockerfiles.
* **Platform engineer:** Wants daemonless container builds with minimal attack surface and clear `.ko.yaml` configs.
* **Security operator:** Wants digest-pinned outputs, low issue churn (`35` open issues), and clean **`Apache-2.0`** provenance.
* **Switching costs and lock-in:** Very low — standard OCI image outputs and minimal `.ko.yaml` config keep exit costs near zero.

---

## STRIDE Threat Model

| Category | Risk in ko (`v0.19.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stale `google/ko` redirect confusion | Normalize alias to `ko-build/ko` in `sources.md` |
| **Tampering** | Mutable base image tag inside `.ko.yaml` | Require digest-pinned base refs in `srx-verify` |
| **Repudiation** | Unrecorded image pushes | Track digests and signed commits cleanly |
| **Information Disclosure** | Leaked registry auth tokens in env | Store push creds strictly inside `srx-vault` |
| **Denial of Service** | Registry outage or slow remote push | Bound build/push timeouts inside `srx-sandbox` |
| **Elevation of Privilege** | Overbroad base image packages | Prefer minimal distroless/APK base images |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpinned base image mutated | High | Medium | Compromised runtime image | Digest audit in `srx-verify` | Pin digest and rebuild image |
| Registry credential leak | Critical | Low | Unauthorized image push | Secret scanner | Rotate token in `srx-vault` |
| Go module compile failure | Medium | Medium | Blocked image publish | CI build error | Fix dependency pin and retry |
| Legacy `google/ko` reference | Low | Low | Outdated doc/tool path | Alias check in `sources.md` | Update to `ko-build/ko` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Go-first cloud-native engineering teams and Kubernetes maintainers shipping minimal images. |
| **Positioning & Messaging** | Markets "Build and deploy Go applications." |
| **Distribution & Acquisition Channels** | Distributed via `ko-build/ko` (`8,613` stars), `ko.build`, and GoReleaser binaries. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-Dockerfile simplicity drives organic adoption inside Kubernetes and supply-chain tools. |
| **Ecosystem, Partnerships & Moats** | Used by `apko` and `melange`; clean **`Apache-2.0`** governance and `35` open issues. |
| **Retention, Expansion & Risks** | Simplicity retains Go teams; Go-only scope limits broader polyglot expansion. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust packaging:** Build Sharbh itself without Dockerfiles or Go CLIs via `cargo xtask` (`srx-xtask`, `ADR-0008`).
* **Digest-first interop:** Run `ko` for external Go repos inside `srx-sandbox` with registry secrets kept in `srx-vault`.
* **Complementary stack:** Pair `ko` with `apko` and `melange` when user pipelines require hardened APK/OCI outputs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ko Effective Today

* Delivers a focused **`Apache-2.0`** daemonless Go OCI builder (`8,613` stars, `v0.19.2`, `35` issues) trusted across modern supply-chain repos (`apko`, `melange`).

### 2. How Sharbh Outperforms or Uses It

* **Optional Go OCI interop:** Calls external `ko` inside `srx-sandbox` for Go services using `.ko.yaml` (`ADR-0008`).
* **Pure-Rust native packaging:** Uses `srx-xtask` for Sharbh's own builds with zero Go runtime dependency.
* **Vaulted registry hygiene:** Stores push credentials in `srx-vault` and enforces digest pinning via `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Single-language Go-only packaging scope for polyglot ADE workspaces.
* Accepting mutable unpinned base image tags without digest checks.
* Exposing registry credentials inside unisolated build shells.

---

## Primary Sources

* [ko-build/ko Repository (Apache-2.0)](https://github.com/ko-build/ko)
* [ko Official Site](https://ko.build)
* [ko `v0.19.2` Release Notes](https://github.com/ko-build/ko/releases/tag/v0.19.2)
* [ko `MAINTAINERS.md`](https://github.com/ko-build/ko/blob/main/MAINTAINERS.md)

---

## Cross-References

* [apko Dossier](../apko/README.md)
* [melange Dossier](../melange/README.md)
* [Cloud Native Buildpacks pack Dossier](../pack/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
