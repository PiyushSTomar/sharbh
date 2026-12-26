# apko

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [chainguard-dev/apko](https://github.com/chainguard-dev/apko) *(`apko.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** declarative APK-to-OCI image builder (`pkg/`, `internal/`, `config/`, `docs/`, `examples/`, `hack/`, `main.go`, `apk.md`, `NEWS.md`, `release.md`, `header.tmpl`, `.ko.yaml`, `.goreleaser.yaml`, `.golangci.yml`, `.chainguard/`, `.go-version`, `Makefile`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **apko** (`chainguard-dev/apko`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `chainguard-dev/apko` | SPDX `Apache-2.0` | release `v1.5.26` | stars `1,724` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `apko` Go CLI built from `main.go` and `pkg/` generating reproducible OCI images directly from YAML. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless image-assembly CLI. |
| **IDE** | Partial | Ships `config/`, `examples/`, and `docs/` for declarative YAML authoring. |
| **Web** | None | No bundled web console. |
| **Mobile** | None | Container build CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,724` stars, `247` forks, and `44` open issues on `chainguard-dev/apko` (`main` branch).
* **Self-builds with `ko`:** Root includes `.ko.yaml` alongside `.goreleaser.yaml` and `.chainguard/`.
* **APK contract docs:** Ships `apk.md` explaining APK package assembly mechanics.
* **Release cadence:** Latest `v1.5.26` (`2026-12-23`), preceded by `v1.5.25` (`2026-12-23`) and `v1.5.24` (`2026-12-21`).

---

## Core Concepts and Technical Mechanisms

* **Dockerfile-less APK-to-OCI builder (`pkg/`, `internal/`):** Assembles minimal, reproducible OCI container layers directly from signed APK packages without running shell scripts.
* **Declarative config schemas (`config/`, `examples/`):** Defines repositories, packages, accounts, entrypoints, and architectures in YAML files.
* **CLI entrypoint (`main.go`):** Invokes image building, locking, and publishing operations without requiring a Docker daemon.
* **APK design notes (`apk.md`):** Documents APK repository resolution, signatures, and layer layout semantics.
* **Package metadata headers (`header.tmpl`):** Templates license and source header conventions consistently.
* **Chainguard build hygiene (`.chainguard/`, `.go-version`, `.golangci.yml`):** Pins Go toolchains and repository CI checks.
* **Multi-path publishing (`.ko.yaml`, `.goreleaser.yaml`, `Makefile`):** Releases `apko` both as Go binaries and OCI images.
* **Release notes and history (`NEWS.md`, `release.md`):** Tracks rapid daily patch progression (`v1.5.24` -> `v1.5.26`).
* **Automation helpers (`hack/`):** Supports repo tests and developer workflows.
* **Companion pipeline (`melange`):** Consumes signed APK packages compiled from source by `chainguard-dev/melange` cleanly.
* **Why Sharbh uses it as Interop:** Sharbh keeps internal packaging pure Rust (`srx-xtask`). It interops optionally with **`Apache-2.0`** `apko` when downstream pipelines build minimal, reproducible APK-based OCI images (`ADR-0008`).

```mermaid
flowchart LR
    Melange["melange (Signed APKs)"] --> Config["apko YAML (config/ + examples/)"]
    Sharbh["Sharbh / srx-xtask (Pure Rust)"] --> Config
    Config --> CLI["apko (main.go + pkg/)"]
    CLI --> OCI["Reproducible Distroless OCI Image"]
    Verify["srx-verify Digest Check"] --> OCI
```

---

## Release Notes and Feature Evolution

* **`v1.5.26` (`2026-12-23`, pushed `2026-12-23`, `1,724` stars, `Apache-2.0`):** Latest patch release on the `v1.5.x` line (`chainguard-dev/apko`).
* **`v1.5.25` (`2026-12-23`) and `v1.5.24` (`2026-12-21`):** Rapid patch cadence keeping APK/OCI tooling current.
* **Low open-issue backlog:** Only `44` open issues across `1,724` stars reflects crisp operational focus.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `examples/`, `.ko.yaml`, `.goreleaser.yaml`, `.go-version`, `Makefile`, and `apk.md`.
* **Security controls:** Pin APK repository keys and package versions declaratively, store registry push credentials in `srx-vault`, and audit resulting OCI digests in `srx-verify`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh packaging pure Rust:** Build core workspace artifacts natively via `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Use `apko` for distroless OCI:** Run external `apko` inside `srx-sandbox` when projects ship APK-based containers.
3. **Pin APK keys and repos:** Verify cryptographic repository keys before assembling production images.
4. **Vault registry tokens:** Store container push credentials strictly inside `srx-vault`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,724` stars, `247` forks, and `44` open issues on `chainguard-dev/apko` (`Apache-2.0`).
* **Image build latency and layer size:** `Unmeasured` inside the Sharbh benchmark harness.
* **Cold-start reproducibility variance:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **APK keyring trust:** Adding untrusted APK repositories or missing signature verification defeats supply-chain guarantees.
* **Daily patch churn:** Rapid patch releases (`v1.5.24` -> `v1.5.26` in two days) demand pinned CI versions to avoid surprises.
* **User pain points:** Requires APK-formatted packages (often built via `melange`), limiting plug-and-play use for teams on Debian/Ubuntu APT packages.

---

## Architectural Trade-offs and Limitations

* **Reproducible distroless APK assembly vs. APK ecosystem lock:** Eliminating arbitrary Dockerfile shell commands hardens supply chains sharply, yet narrows input packages to APK repositories.
* **External Go CLI vs. pure-Rust packaging:** Sharbh keeps internal packaging in `srx-xtask` and treats `apko` strictly as an **`Interop`** tool.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** reproducible OCI builder (`1,724` stars, `44` issues). | Requires APK package feeds rather than arbitrary APT/RPM layers. |
| Zero Dockerfile shell execution; pairs cleanly with `melange` and `ko`. | Frequent patch releases require disciplined version pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for hardened, distroless supply-chain container pipelines. | `ko` covers pure Go; `pack` and `BuildKit` serve wider ecosystems. |
| Aligns naturally with Sharbh digest-first verification (`srx-verify`). | Untrusted APK repo keys undermine integrity if misconfigured. |

* **Strategic takeaway:** Use **`Apache-2.0`** `apko` as an optional hardened container **`Interop`** target while keeping Sharbh's own builds pure Rust (`srx-xtask`).

---

## Competitive Positioning and TCO

| Dimension | apko (`v1.5.26`) | melange (`v0.67.0`) | ko (`v0.19.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Primary role | APK-to-OCI assembly | Source-to-APK builds | Go-to-OCI builds | Pure-Rust ADE (`srx-xtask`) |
| Docker daemon needed | No | No | No | No |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund APK package feeds (or Chainguard/Wolfi ecosystems) and OCI registry storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants minimal, reproducible, shell-free OCI images assembled strictly from signed packages.
* **Build developer:** Wants declarative YAML image specs (`config/`) without debugging brittle Dockerfile layers.
* **Release operator:** Wants deterministic image digests and rapid patch availability (`v1.5.26`).
* **Switching costs and lock-in:** Low to moderate — YAML image specs are small, though migrating non-APK dependencies requires `melange` packaging.

---

## STRIDE Threat Model

| Category | Risk in apko (`v1.5.26`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue APK repository serves forged packages | Pin official APK public keys strictly |
| **Tampering** | Mutable package versions alter layers | Lock package versions and verify digests in `srx-verify` |
| **Repudiation** | Unrecorded image build provenance | Sign configs in Git and record image digests |
| **Information Disclosure** | Registry auth leaked in CLI env | Store push creds strictly inside `srx-vault` |
| **Denial of Service** | APK mirror outage stalls builds | Mirror pinned packages or fail closed cleanly |
| **Elevation of Privilege** | Image runs as root unintentionally | Declare non-root UID/GID inside `apko` YAML |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted APK signing key | Critical | Low | Compromised OCI image | Key fingerprint check | Remove key and rebuild all affected images |
| Upstream APK package missing | High | Medium | Build pipeline failure | `apko` resolution error | Mirror package or build with `melange` |
| Rapid patch regression | Low | Medium | CLI build failure | Pinned version in CI | Revert `apko` tag cleanly |
| Registry credential leak | Critical | Low | Unauthorized image push | Secret scanner | Rotate token in `srx-vault` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-focused platform and supply-chain teams shipping hardened minimal OCI containers. |
| **Positioning & Messaging** | Markets "Build OCI images from APK packages directly without Dockerfile." |
| **Distribution & Acquisition Channels** | Distributed via `chainguard-dev/apko` (`1,724` stars), `apko.dev`, GoReleaser, and `ko` images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Chainguard commercial image catalogs price separately (`Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | OSS `apko` + `melange` underpin Chainguard's hardened container ecosystem and enterprise subscriptions. |
| **Ecosystem, Partnerships & Moats** | Tight `melange` + `ko` integration, declarative reproducibility, and **`Apache-2.0`** governance. |
| **Retention, Expansion & Risks** | APK pipeline adoption retains teams; APT/RPM ecosystems and `BuildKit` compete broadly. |

### Sharbh Counter-GTM Playbook

* **Zero-container local core:** Keep Sharbh desktop/CLI packaging pure Rust inside `srx-xtask` (`ADR-0008`).
* **Hardened OCI interop:** Support **`Apache-2.0`** `apko` + `melange` cleanly inside `srx-sandbox` for teams shipping container workloads.
* **Vaulted supply-chain hygiene:** Keep registry tokens and signing keys strictly inside `srx-vault` and verify outputs in `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes apko Effective Today

* Builds minimal, reproducible, shell-free OCI images from signed APK packages (`1,724` stars, `v1.5.26`, `44` issues) under **`Apache-2.0`**.

### 2. How Sharbh Outperforms or Uses It

* **Optional supply-chain interop:** Runs external `apko` inside `srx-sandbox` when downstream services assemble APK-based OCI images (`ADR-0008`).
* **Pure-Rust self-hosting:** Keeps Sharbh's own builds and packaging pure Rust in `srx-xtask`.
* **Digest & key discipline:** Stores push credentials in `srx-vault` and enforces digest verification via `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring APK package repositories as the sole image-assembly format.
* Accepting rapid patch churn without pinned version constraints in CI.
* Delegating core local workspace packaging to an external Go CLI.

---

## Primary Sources

* [chainguard-dev/apko Repository (Apache-2.0)](https://github.com/chainguard-dev/apko)
* [apko Official Site](https://apko.dev)
* [apko `v1.5.26` Release Notes](https://github.com/chainguard-dev/apko/releases/tag/v1.5.26)
* [apko `apk.md`](https://github.com/chainguard-dev/apko/blob/main/apk.md)

---

## Cross-References

* [melange Dossier](../melange/README.md)
* [ko Dossier](../ko/README.md)
* [Cloud Native Buildpacks pack Dossier](../pack/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
