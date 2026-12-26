# melange

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [chainguard-dev/melange](https://github.com/chainguard-dev/melange)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** declarative source-to-APK package builder (`pkg/`, `internal/`, `docs/`, `e2e-tests/`, `examples/`, `hack/`, `main.go`, `melange.yaml`, `NEWS.md`, `RELEASE.md`, `AGENTS.md`, `.ko.yaml`, `.goreleaser.yaml`, `.golangci.yml`, `.actionlint.yaml`, `.chainguard/`, `.pre-commit-config.yaml`, `Makefile`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **melange** (`chainguard-dev/melange`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `chainguard-dev/melange` | SPDX `Apache-2.0` | release `v0.67.0` | stars `636` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `melange` Go CLI built from `main.go` and `pkg/` compiling source trees into signed APK packages. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless build-pipeline CLI. |
| **IDE** | Partial | Ships `melange.yaml`, `examples/`, `docs/`, and `AGENTS.md`. |
| **Web** | None | No bundled web console. |
| **Mobile** | None | Package build CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `636` stars, `194` forks, and `176` open issues on `chainguard-dev/melange` (`main` branch).
* **Self-builds with `ko`:** Root includes `.ko.yaml` alongside `.goreleaser.yaml` and `.chainguard/`.
* **CI & lint configs:** Ships `.actionlint.yaml`, `.yam.yaml`, `.golangci.yml`, and `.pre-commit-config.yaml`.
* **Release cadence:** Latest `v0.67.0` (`2026-12-21`), preceded by `v0.66.4` (`2026-12-15`) and `v0.66.3` (`2026-12-14`).

---

## Core Concepts and Technical Mechanisms

* **Declarative APK pipeline (`pkg/`, `internal/`):** Compiles source archives into reproducible, signed APK packages from structured YAML definitions.
* **CLI entrypoint (`main.go`):** Exposes keygen, build, compile, index, and signing subcommands for supply-chain pipelines.
* **Self-describing recipe (`melange.yaml`):** Demonstrates declarative package definitions directly inside the repository root.
* **End-to-end verification (`e2e-tests/`):** Tests full APK build, signing, and packaging workflows cleanly.
* **Example recipes (`examples/`):** Provides reference YAML pipelines for packaging diverse upstream languages.
* **Chainguard CI hygiene (`.chainguard/`, `.actionlint.yaml`, `.yam.yaml`, `.pre-commit-config.yaml`):** Checks workflows, YAML style, and Go lints.
* **Multi-format publishing (`.ko.yaml`, `.goreleaser.yaml`, `Makefile`):** Ships `melange` both as standalone binaries and `ko`-built OCI images.
* **Release history (`NEWS.md`, `RELEASE.md`):** Documents rapid `0.66.x -> 0.67.0` evolution and maintainer procedures.
* **Maintenance scripts (`hack/`):** Supports build automation and verification helpers.
* **Upstream feed to `apko`:** Produces signed APK packages consumed directly by `chainguard-dev/apko` to assemble distroless OCI images.
* **Why Sharbh uses it as Interop:** Sharbh builds pure-Rust binaries and packages via `cargo xtask` (`srx-xtask`). It interops optionally with **`Apache-2.0`** `melange` when downstream teams compile source trees into signed APK feeds for `apko` (`ADR-0008`).

```mermaid
flowchart LR
    Src["Upstream Source Archives"] --> Recipe["melange.yaml Pipeline"]
    Sharbh["Sharbh / srx-xtask (Pure Rust)"] --> Recipe
    Recipe --> CLI["melange (main.go + pkg/)"]
    CLI --> APK["Signed APK Package Feed"]
    APK --> Apko["apko (Distroless OCI Image)"]
    Vault["srx-vault Signing Keys"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.67.0` (`2026-12-21`, pushed `2026-12-22`, `636` stars, `Apache-2.0`):** Latest minor release on the `v0.x` line (`chainguard-dev/melange`).
* **`v0.66.4` (`2026-12-15`) and `v0.66.3` (`2026-12-14`):** Rapid weekly cadence feeding Wolfi/Chainguard APK ecosystems.
* **Agent config present:** Root includes `AGENTS.md` alongside `.chainguard/` CI metadata.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `melange.yaml`, `examples/`, `.ko.yaml`, `.goreleaser.yaml`, `.actionlint.yaml`, `.yam.yaml`, and `Makefile`.
* **Security controls:** Keep APK signing private keys strictly inside `srx-vault`, verify fetched source archive hashes, and isolate untrusted package builds inside `srx-sandbox`.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Keep Sharbh packaging pure Rust:** Compile and bundle Sharbh artifacts natively via `cargo xtask` (`srx-xtask`, `ADR-0008`).
2. **Author `melange.yaml` for APK feeds:** Invoke external `melange` inside `srx-sandbox` only when downstream containers need signed APKs.
3. **Verify source digests:** Check expected hashes on every fetched upstream tarball inside `srx-verify`.
4. **Feed signed APKs into `apko`:** Pair `melange` outputs with `apko` YAML specs for shell-free distroless OCI images.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `636` stars, `194` forks, and `176` open issues on `chainguard-dev/melange` (`Apache-2.0`).
* **Build execution latency and runner RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **APK signature overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Build-pipeline execution:** Arbitrary shell commands inside untrusted `melange.yaml` pipelines run code during package builds unless sandboxed.
* **Signing key protection:** Exposure of APK private signing keys allows forging trusted packages for downstream `apko` consumers.
* **User pain points:** Pre-1.0 rapid minor/patch churn (`v0.66.x -> v0.67.0`), APK-specific target format, and higher `176` open issues relative to `636` stars.

---

## Architectural Trade-offs and Limitations

* **Declarative supply-chain APK pipelines vs. pre-1.0 churn:** Pairing `melange` with `apko` produces clean signed packages, yet requires tracking fast `0.x` releases and APK tooling.
* **External Go CLI vs. pure-Rust packaging:** Sharbh keeps internal packaging in `srx-xtask` and treats `melange` strictly as an **`Interop`** tool.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** declarative APK builder (`636` stars, `v0.67.0`). | Rapid pre-1.0 churn (`v0.66 -> v0.67`) and `176` open issues. |
| Pairs seamlessly with `apko` and `ko` for reproducible supply chains. | Output format targets APK feeds only (not DEB/RPM/Nix). |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for hardened Wolfi/Chainguard-style container builds. | Conventional `BuildKit` and distro packagers hold larger user bases. |
| Declarative YAML pipelines align well with automated `srx-verify` audits. | Untrusted `melange.yaml` recipes risk build-time execution escapes. |

* **Strategic takeaway:** Keep Sharbh packaging pure Rust (`srx-xtask`), and interop cleanly with **`Apache-2.0`** `melange` + `apko` for external hardened APK/OCI pipelines.

---

## Competitive Positioning and TCO

| Dimension | melange (`v0.67.0`) | apko (`v1.5.26`) | ko (`v0.19.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Primary role | Source-to-APK builds | APK-to-OCI assembly | Go-to-OCI builds | Pure-Rust ADE (`srx-xtask`) |
| Maturity signal | Pre-1.0 (`v0.67.0`) | Stable (`v1.5.26`) | Stable (`v0.19.2`) | Pre-GA (`0.0.1`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund build runners, APK signing key management, and package mirror storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Supply-chain engineer:** Wants declarative YAML pipelines building reproducible, signed APK packages from upstream sources.
* **Package developer:** Wants clear `examples/` and `e2e-tests/` templates to maintain custom package recipes cleanly.
* **Release operator:** Wants deterministic package outputs feeding straight into `apko` image builds.
* **Switching costs and lock-in:** Low to moderate — YAML recipes are concise and portable across APK-compatible ecosystems.

---

## STRIDE Threat Model

| Category | Risk in melange (`v0.67.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged source tarball replaces upstream code | Verify cryptographic source digests in `srx-verify` |
| **Tampering** | Untrusted `melange.yaml` pipeline alters build | Run untrusted builds strictly inside `srx-sandbox` |
| **Repudiation** | Unsigned package recipes or missing provenance | Require SSH-signed Git commits for recipes |
| **Information Disclosure** | APK signing key leaked into CI logs | Isolate signing keys strictly inside `srx-vault` |
| **Denial of Service** | Slow upstream fetch or runner disk exhaustion | Bound timeouts and cache sizes in `srx-sandbox` |
| **Elevation of Privilege** | Build script escapes intended isolation | Enforce fail-closed `srx-policy` limits |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| APK signing key leaked | Critical | Low | Compromised package feed | Secret scanner | Revoke key, rotate in `srx-vault`, rebuild APKs |
| Pre-1.0 recipe schema break | Medium | Medium | Broken CI package builds | `e2e-tests/` CI gate | Pin tested `melange` tag and migrate recipe |
| Source tarball hash mismatch | High | Low | Supply-chain alert / block | Digest check | Abort build and verify upstream release |
| Runner disk exhaustion | Medium | Medium | Build failure | Disk usage alert | Clean build cache cleanly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform security teams building minimal, zero-CVE-oriented APK package ecosystems. |
| **Positioning & Messaging** | Markets "build APKs from source code." |
| **Distribution & Acquisition Channels** | Distributed via `chainguard-dev/melange` (`636` stars), GoReleaser, and `ko` container images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Chainguard commercial catalogs price separately (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Powers upstream Wolfi/Chainguard packaging and pairs directly with `apko` adoption. |
| **Ecosystem, Partnerships & Moats** | Tight `apko` + `ko` workflow integration and clean **`Apache-2.0`** licensing. |
| **Retention, Expansion & Risks** | Recipe catalogs retain users; pre-1.0 churn and APK-only scope narrow total reach. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust self-hosting:** Keep Sharbh internal builds and packaging zero-Go via `cargo xtask` (`srx-xtask`, `ADR-0008`).
* **Sandboxed APK interop:** Run external `melange` pipelines inside `srx-sandbox` with signing keys protected inside `srx-vault`.
* **Digest-first verification:** Verify upstream source tarballs and published APK indexes inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes melange Effective Today

* Provides an **`Apache-2.0`** declarative source-to-APK pipeline (`636` stars, `v0.67.0`) that pairs cleanly with `apko` and `ko`.

### 2. How Sharbh Outperforms or Uses It

* **Optional supply-chain interop:** Runs external `melange` inside `srx-sandbox` when downstream teams maintain signed APK feeds (`ADR-0008`).
* **Pure-Rust native packaging:** Builds Sharbh itself inside `srx-xtask` without Go or APK dependencies.
* **Vaulted signing boundary:** Keeps private signing keys in `srx-vault` and checks digests in `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Pre-1.0 rapid release churn breaking recipe schemas unexpectedly.
* Executing untrusted build pipelines outside a fail-closed OS sandbox.
* Limiting package output strictly to APK feeds for multi-OS ADE releases.

---

## Primary Sources

* [chainguard-dev/melange Repository (Apache-2.0)](https://github.com/chainguard-dev/melange)
* [melange `v0.67.0` Release Notes](https://github.com/chainguard-dev/melange/releases/tag/v0.67.0)
* [melange `NEWS.md`](https://github.com/chainguard-dev/melange/blob/main/NEWS.md)

---

## Cross-References

* [apko Dossier](../apko/README.md)
* [ko Dossier](../ko/README.md)
* [Cloud Native Buildpacks pack Dossier](../pack/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
