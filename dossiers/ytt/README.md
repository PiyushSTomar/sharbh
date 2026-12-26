# Carvel ytt

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/ytt](https://github.com/carvel-dev/ytt) *(`carvel.dev/ytt`; formerly `vmware-tanzu/carvel-ytt`, `k14s/ytt`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CNCF structured YAML templating tool (`cmd/`, `pkg/`, `proposals/`, `examples/`, `docs/`, `test/`, `hack/`, `vendor/`, `go.mod`, `go.sum`, `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, `NOTICE`, `.goreleaser.yml`, `.golangci.yml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ytt** (`carvel-dev/ytt`, aliases `vmware-tanzu/carvel-ytt`, `k14s/ytt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/ytt` | SPDX `Apache-2.0` | release `v0.56.0` | stars `1,892` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ytt` Go CLI (`cmd/`, `pkg/`) templates and overlays YAML structures using Starlark. |
| **TUI** | None | Standard CLI flags and rendered YAML stdout only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | None | Docs hosted at `carvel.dev/ytt`. |
| **Mobile** | None | Workstation/CI templating CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,892` stars, `180` forks, and `138` open issues on `carvel-dev/ytt` (`develop` branch).
* **Verified redirect aliases:** `vmware-tanzu/carvel-ytt` and `k14s/ytt` both redirect to `carvel-dev/ytt`.
* **Verified release cadence:** `v0.56.0` (`2026-11-16`), preceded by `v0.55.4` (`2026-10-19`) and `v0.55.3` (`2026-09-23`), pushed `2026-12-25`.
* **CNCF suite governance:** Ships `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, `NOTICE`, `proposals/`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **YAML-AST templating (`cmd/`, `pkg/`):** Parses YAML into structural syntax trees rather than fragile raw text streams, eliminating indentation bugs.
* **Embedded Starlark evaluator:** Runs deterministic, side-effect-free Python-like logic without shell calls, network I/O, or arbitrary host filesystem access.
* **Declarative overlays & data values:** Patches third-party manifests cleanly without forking upstream YAML charts.
* **Schema validation proposals (`proposals/`):** Drives typed values-schema checks before rendering production deployment outputs.
* **Carvel pipeline synergy:** Feeds rendered manifests directly into `kapp` (`carvel-dev/kapp`) for ordered label-grouped deploys.
* **Offline-ready vendoring (`vendor/`, `go.mod`, `go.sum`):** Pins Go deps locally for reproducible air-gapped CI builds.
* **Examples & documentation (`examples/`, `docs/`):** Teaches overlays, schemas, and library composition through runnable samples.
* **Verification suites (`test/`, `hack/`):** Validates YAML tree transformations, error reporting, and schema validation deterministically.
* **Release hygiene (`.goreleaser.yml`, `.golangci.yml`):** Ships static cross-platform binaries reliably across monthly releases.
* **Why Sharbh uses it as Interop:** Sharbh keeps core templating native in Rust/YAML, and invokes **`Apache-2.0`** `ytt` strictly out-of-process for Starlark YAML-AST Kubernetes overlays (`ADR-0008`).

```mermaid
flowchart LR
    Src["Base YAML + Overlays + Data Values"] --> CLI["ytt CLI (cmd/ + pkg/, v0.56.0, Apache-2.0)"]
    CLI --> Star["Deterministic Starlark Evaluator (No I/O)"]
    Star --> Out["Validated YAML Output"]
    Out --> Kapp["kapp / GitOps Pipeline"]
```

---

## Release Notes and Feature Evolution

* **`v0.56.0` (`2026-11-16`, pushed `2026-12-25`, `1,892` stars, `Apache-2.0`):** Active monthly delivery alongside `v0.55.4` (`2026-10-19`) and `v0.55.3` (`2026-09-23`).
* **Redirect continuity:** Historical links from `vmware-tanzu/carvel-ytt` and `k14s/ytt` resolve cleanly to `carvel-dev/ytt`.
* **Steady Carvel stewardship:** `180` forks and `138` open issues backed by CNCF governance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `go.mod`, `vendor/`, `proposals/`, `examples/`, `.goreleaser.yml`, and `NOTICE`.
* **Security scope:** Never pass raw plaintext secrets inside data-values files committed to Git; inject secrets post-render via `srx-vault` or cluster-side secret stores.
* **Keybindings:** None; headless YAML templating CLI.

---

## Developer Workflow Analysis

1. **Validate values with schemas:** Check data values and overlays strictly inside CI before rendering.
2. **Pipe directly into `kapp`:** Keep template evaluation deterministic with zero network side effects.
3. **Keep secrets out of rendered YAML:** Store credentials strictly in `srx-vault`.
4. **Archive render digests:** Record `v0.56.0` and source SHA hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,892` stars, `180` forks, and `138` open issues on `carvel-dev/ytt` (`Apache-2.0`).
* **Template render latency on large overlay trees:** `Unmeasured` inside the Sharbh benchmark harness.
* **Memory footprint per eval:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Hermetic evaluation strength:** Starlark blocks arbitrary host shell execution and network requests, sharply limiting template-injection attacks relative to ad-hoc scripts.
* **Plaintext values risk:** Operators still risk leaking secrets if rendered stdout lands unredacted in CI logs.
* **Unbounded overlay complexity:** Deeply nested Starlark overlays can grow hard to trace when debugging unexpected final YAML fields.

---

## Architectural Trade-offs and Limitations

* **Structural YAML AST + Starlark vs. Helm Go-templates:** Eliminates whitespace corruption and unsafe text injection cleanly, while adding a smaller ecosystem than Helm charts.
* **Pure renderer vs. deploy engine:** Requires pairing with `kapp` or GitOps tools to actually apply cluster updates.
* **External Go CLI vs. embedded Rust:** Sharbh avoids pulling Go/Starlark evaluators into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Hermetic **`Apache-2.0`** YAML-AST + Starlark (`1,892` stars, `v0.56.0`). | Smaller ecosystem than Helm; complex overlays get opaque. |
| Pairs seamlessly with `kapp`; CNCF governance, `vendor/`. | Still `0.x`; requires separate deploy runner. |

| Opportunities | Threats |
| :--- | :--- |
| Deterministic Starlark fits AI-generated manifest pipelines safely. | `Timoni` (CUE) and `Kustomize` compete strongly on typed/overlay UX. |
| Redirect preservation keeps `k14s`/`vmware-tanzu` scripts working. | Teams avoid adding another YAML templating DSL. |

* **Strategic takeaway:** Respect `ytt`'s hermetic Starlark evaluation model as an **`Apache-2.0`** **`Interop`** option for safe structured YAML overlays (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ytt (`v0.56.0`) | kapp (`v0.66.3`) | Timoni (`v0.38.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + Starlark | Go | Go + CUE | Pure Rust (`srx-xtask`) |
| Safety property | Hermetic (no I/O) | Plan-then-apply | Typed CUE schemas | Fail-closed `srx-sandbox` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund only CI compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants safe, deterministic YAML overlays across multi-environment Kubernetes manifests without fork sprawl.
* **Developer:** Wants readable structural template errors instead of broken indentation failures at apply time.
* **Security operator:** Needs hermetic template evaluation with zero shell/network escape paths.
* **Switching costs and lock-in:** Low-to-medium — output is plain standard Kubernetes YAML, while Starlark overlay authoring translates if moving to `Kustomize` or `Timoni`.

---

## STRIDE Threat Model

| Category | Risk in ytt (`v0.56.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned overlay library fetched externally | Pin Git SHAs and verify digests in `srx-verify` |
| **Tampering** | Malicious overlay weakens pod securityContext | Run policy checks on rendered YAML via `srx-policy` |
| **Repudiation** | Unrecorded rendered output applied manually | Tie outputs to Git SHAs inside `srx-verify` |
| **Information Disclosure** | Secret values passed directly into stdout | Keep secrets in `srx-vault` and scrub CI logs |
| **Denial of Service** | Heavy Starlark loop stalls CI render | Enforce execution timeout caps in `srx-policy` |
| **Elevation of Privilege** | Overlay removes read-only/non-root fields | Block weakened manifests via policy-as-code |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overlay strips security field silently | High | Low | Weakened workload | Post-render policy scan | Reject manifest and fix overlay selector |
| Rendered Secret printed to CI log | High | Medium | Credential exposure | Log scrubber | Rotate key immediately via `srx-vault` |
| Deep Starlark logic fails to trace | Low | Medium | Debug delay | Schema error output | Simplify overlay and unit-test fixtures |
| Legacy `k14s` URL breaks CI script | Low | Low | Fetch failure | Alias audit | Switch URL to `carvel-dev/ytt` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers maintaining multi-env YAML without Helm Go-template fragility. |
| **Positioning & Messaging** | Markets "YAML templating tool that works on YAML structure instead of text" (`carvel.dev/ytt`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/ytt` (`1,892` stars), `.goreleaser.yml`, Homebrew, and redirects. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral CNCF governance with no proprietary paywall. |
| **Sales Motion & Adoption Loop** | Zero-daemon single binary installs fast next to `kapp` and `kubectl`. |
| **Ecosystem, Partnerships & Moats** | Hermetic Starlark safety, Carvel suite synergy, and CNCF neutrality. |
| **Retention, Expansion & Risks** | Clean overlay composition retains platform teams; `Kustomize` and CUE (`Timoni`) compete tightly. |

### Sharbh Counter-GTM Playbook

* **Hermetic generation discipline:** Mirror `ytt`'s side-effect-free determinism inside Sharbh's `srx-xtask` config renderers.
* **Post-render policy gate:** Scan generated manifests strictly with `srx-policy` before apply.
* **Vaulted values:** Keep secret material strictly out of YAML value files inside `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel ytt Effective Today

* Provides an active **`Apache-2.0`** CNCF templating CLI (`1,892` stars, `180` forks, `v0.56.0`) combining YAML-AST parsing, hermetic Starlark evaluation, overlays, `proposals/`, and `vendor/`.

### 2. How Sharbh Outperforms or Uses It

* **Hermetic templating `Interop`:** Calls `ytt` out-of-process for structured YAML overlays while keeping `srxd` pure Rust (`ADR-0008`).
* **Secret & policy guardrails:** Keeps credentials out of rendered stdout via `srx-vault` and enforces post-render policy checks via `srx-policy`.
* **Pinned provenance:** Records exact `v0.56.0` render receipts inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Unredacted Secret values flowing through YAML template stdout.
* Applying unverified overlay outputs that silently relax security defaults.
* Depending on stale `k14s`/`vmware-tanzu` URLs instead of canonical `carvel-dev/ytt`.

---

## Primary Sources

* [carvel-dev/ytt Repository (Apache-2.0)](https://github.com/carvel-dev/ytt)
* [Carvel ytt Official Docs](https://carvel.dev/ytt)
* [ytt `v0.56.0` Release Notes](https://github.com/carvel-dev/ytt/releases/tag/v0.56.0)
* [ytt `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/ytt/blob/develop/LICENSE)

---

## Cross-References

* [Carvel kapp Dossier](../kapp/README.md)
* [Timoni Dossier](../timoni/README.md)
* [Kluctl Dossier](../kluctl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
