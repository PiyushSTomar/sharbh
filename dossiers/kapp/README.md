# Carvel kapp

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/kapp](https://github.com/carvel-dev/kapp) *(`carvel.dev/kapp`; formerly `vmware-tanzu/carvel-kapp`, `k14s/kapp`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CNCF Kubernetes application deploy CLI (`cmd/`, `pkg/`, `examples/`, `docs/`, `test/`, `hack/`, `vendor/`, `go.mod`, `go.sum`, `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, `NOTICE`, `.goreleaser.yml`, `.golangci.yml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kapp** (`carvel-dev/kapp`, aliases `vmware-tanzu/carvel-kapp`, `k14s/kapp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/kapp` | SPDX `Apache-2.0` | release `v0.66.3` | stars `1,103` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kapp` Go CLI (`cmd/`, `pkg/`) deploys, diffs, inspects, and deletes label-grouped Kubernetes applications. |
| **TUI** | Partial | Clear tabular change summaries and interactive diff confirmations inside terminal runs. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | None | Documentation hosted at `carvel.dev/kapp`. |
| **Mobile** | None | Workstation/CI Kubernetes deploy CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,103` stars, `141` forks, and `104` open issues on `carvel-dev/kapp` (`develop` branch).
* **Verified redirect aliases:** `vmware-tanzu/carvel-kapp` and `k14s/kapp` both redirect to `carvel-dev/kapp`.
* **Verified release cadence:** `v0.66.3` (`2026-12-04`), preceded by `v0.66.2` (`2026-11-12`) and `v0.65.5` (`2026-10-15`), pushed `2026-12-25`.
* **CNCF suite governance:** Ships `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, `NOTICE`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Label-grouped app model (`cmd/`, `pkg/`):** Treats any set of Kubernetes resources sharing a label as one atomic application without requiring proprietary CRDs.
* **Explicit change calculation & wait logic:** Computes full diffs across CRDs, ConfigMaps, and Deployments, then orders applies and waits for convergence cleanly.
* **Zero cluster-side daemon requirement:** Operates purely client-side over standard Kubernetes APIs with ConfigMap-backed history tracking.
* **Composable Carvel pipeline:** Pairs seamlessly with `ytt` (`carvel-dev/ytt`) for structured YAML templating upstream of deployment.
* **Offline-ready vendoring (`vendor/`, `go.mod`, `go.sum`):** Pins Go dependencies locally for deterministic air-gapped CI builds.
* **Example workflows (`examples/`, `docs/`):** Documents ordering rules, change groups, and versioned ConfigMap mechanics clearly.
* **Verification suites (`test/`, `hack/`):** Tests diffing, resource waiting, and ownership safety across live Kubernetes clusters.
* **Automated releases (`.goreleaser.yml`, `.golangci.yml`):** Ships static multi-arch binaries reliably on monthly patches.
* **CNCF open governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `SECURITY.md`, `NOTICE`):** Protects neutrality after transitioning from `k14s` and `vmware-tanzu`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer builds pure Rust with zero cluster requirements, and invokes **`Apache-2.0`** `kapp` strictly out-of-process for deterministic label-scoped Kubernetes deploys (`ADR-0008`).

```mermaid
flowchart LR
    Src["YAML / ytt Output"] --> CLI["kapp CLI (cmd/ + pkg/, v0.66.3, Apache-2.0)"]
    CLI --> Plan["Explicit Diff + Ordering Plan"]
    Plan --> K8s["Kubernetes API (Label-Grouped App)"]
    Sharbh["Sharbh / srx-policy"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.66.3` (`2026-12-04`, pushed `2026-12-25`, `1,103` stars, `Apache-2.0`):** Steady monthly maintenance across `v0.66.x` and `v0.65.x` (`v0.65.5` `2026-10-15`).
* **Redirect continuity:** Historical links from `vmware-tanzu/carvel-kapp` and `k14s/kapp` resolve cleanly to `carvel-dev/kapp`.
* **CNCF Carvel stability:** `141` forks and `104` open issues across mature deployment primitives.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `go.mod`, `vendor/`, `examples/`, `.goreleaser.yml`, `.golangci.yml`, and `NOTICE`.
* **Security scope:** Store kubeconfigs strictly inside `srx-vault`, require diff review before non-dry-run applies (`srx-policy`), and redact sensitive ConfigMap/Secret diffs in CI logs.
* **Keybindings:** None; headless CLI deployment tool.

---

## Developer Workflow Analysis

1. **Render manifests via `ytt` or Kustomize:** Keep template inputs versioned cleanly inside Git.
2. **Preview explicit `kapp` diff:** Verify resource creations, updates, and deletions before mutating cluster state.
3. **Vault target kubeconfigs:** Inject credentials strictly from `srx-vault`.
4. **Archive apply receipts:** Record `v0.66.3` and commit SHA inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,103` stars, `141` forks, and `104` open issues on `carvel-dev/kapp` (`Apache-2.0`).
* **Diff calculation latency on 500+ resources:** `Unmeasured` inside the Sharbh benchmark harness.
* **CLI peak RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Secret exposure in diff output:** Improperly masked Secret diffs inside CI logs can leak credentials unless redacted strictly.
* **ConfigMap history clutter:** Storing app state ConfigMaps requires tight RBAC so unauthorized users cannot alter ownership metadata.
* **Pre-1.0 long tail (`v0.66.3`):** Still carries `0.x` versioning despite years of stable production use.

---

## Architectural Trade-offs and Limitations

* **Client-side simplicity vs. continuous drift repair:** Zero cluster-side controllers cut ops overhead, yet `kapp` CLI alone does not continuously revert out-of-band drift without `kapp-controller`.
* **Unix-philosophy tool composition (`ytt` + `kapp`) vs. all-in-one suites:** Keeps each binary focused and auditable at the cost of chaining commands.
* **External Go CLI vs. embedded Rust:** Sharbh avoids embedding Go Kubernetes deploy tools inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** CNCF deploy CLI (`1,103` stars, `v0.66.3`). | Still `0.x`; no continuous drift loop without controller. |
| Zero cluster daemons, clear diffing, ordering, `vendor/`. | Secret diffs require careful log redaction. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal Unix-style pair with `ytt` in hardened CI pipelines. | `ArgoCD`, `Flux`, and `Helm` hold far larger install bases. |
| Clear diff/wait semantics inspire reliable agent deploy flows. | Legacy `k14s`/`vmware-tanzu` refs require alias tracking. |

* **Strategic takeaway:** Favor **`Apache-2.0`** `kapp` + `ytt` as a minimalist, daemon-free Kubernetes **`Interop`** pipeline gated by `srx-policy` diffs and `srx-vault` creds.

---

## Competitive Positioning and TCO

| Dimension | kapp (`v0.66.3`) | Kluctl (`v2.28.2`) | ytt (`v0.56.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (client CLI) | Go (CLI/controller) | Go (template CLI) | Pure Rust (`srx-xtask`) |
| Cluster daemon needed | No | Optional | No | No (`srxd` local) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund only CI compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants deterministic resource ordering, waiting, and label-scoped deletes without installing cluster controllers.
* **Developer:** Wants concise, readable diffs before applying raw or `ytt`-rendered Kubernetes YAML.
* **Security operator:** Needs clean RBAC scoping, secret-safe diff logs, and zero privileged cluster agents.
* **Switching costs and lock-in:** Very low — standard Kubernetes labels mean zero custom CRD lock-in.

---

## STRIDE Threat Model

| Category | Risk in kapp (`v0.66.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig targets prod cluster | Vault scoped contexts strictly inside `srx-vault` |
| **Tampering** | Ownership ConfigMap modified maliciously | Restrict ConfigMap RBAC via cluster policy |
| **Repudiation** | Unrecorded manual `kapp` apply | Drive deploys from reviewed Git commits in `srx-verify` |
| **Information Disclosure** | Diff prints unmasked Secret fields | Scrub diff logs and keep secrets inside `srx-vault` |
| **Denial of Service** | Mis-scoped delete removes live app | Require human diff approval via `srx-policy` |
| **Elevation of Privilege** | Overbroad CI kubeconfig mutates cluster | Scope CI ServiceAccount strictly per namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Secret leaked in CI diff log | High | Medium | Credential exposure | Log scrubber | Rotate key immediately in `srx-vault` |
| App wait hangs on bad probe | Medium | Medium | CI deploy timeout | Wait summary log | Inspect pod events and revert Git SHA |
| Orphaned label skips deletion | Low | Medium | Stale resource | Diff review | Align label selector and re-run deploy |
| Legacy `k14s` link breaks script | Low | Low | Broken fetch | Alias check | Update URL to `carvel-dev/kapp` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers favoring composable Unix-style CLI tools over monolithic platforms. |
| **Positioning & Messaging** | Markets "simple deployment tool focused on the concept of Kubernetes application" (`carvel.dev/kapp`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/kapp` (`1,103` stars), `.goreleaser.yml`, Homebrew, and redirects. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral CNCF governance with no proprietary paywall. |
| **Sales Motion & Adoption Loop** | Zero cluster-daemon friction lets teams replace `kubectl apply` immediately in CI. |
| **Ecosystem, Partnerships & Moats** | Carvel suite integration (`ytt`), CNCF stewardship, and clean ordering/wait logic. |
| **Retention, Expansion & Risks** | Simplicity retains pragmatists; full GitOps controllers absorb larger enterprise footprints. |

### Sharbh Counter-GTM Playbook

* **Explicit plan-then-apply UX:** Mirror `kapp`'s crisp diff/wait discipline inside Sharbh's `srx-policy` approval flows.
* **Vaulted cluster auth:** Keep kubeconfigs strictly inside `srx-vault`.
* **Receipt-backed deploys:** Archive `v0.66.x` versions and commit SHAs inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel kapp Effective Today

* Provides a crisp **`Apache-2.0`** CNCF client-side deploy CLI (`1,103` stars, `141` forks, `v0.66.3`) with deterministic ordering, waiting, diffing, `vendor/`, and zero cluster daemons.

### 2. How Sharbh Outperforms or Uses It

* **Daemon-free deploy `Interop`:** Calls `kapp` out-of-process for label-scoped Kubernetes deploys while keeping `srxd` pure Rust (`ADR-0008`).
* **Vaulted creds & scrubbed logs:** Stores kubeconfigs in `srx-vault` and enforces human diff approval via `srx-policy`.
* **Immutable audit receipts:** Tracks `v0.66.3` and deployed Git SHAs inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Printing unredacted Secret diffs inside CI terminal output.
* Running unreviewed cluster deletions without explicit diff approval.
* Carrying outdated `k14s` or `vmware-tanzu` repository URLs.

---

## Primary Sources

* [carvel-dev/kapp Repository (Apache-2.0)](https://github.com/carvel-dev/kapp)
* [Carvel kapp Official Docs](https://carvel.dev/kapp)
* [kapp `v0.66.3` Release Notes](https://github.com/carvel-dev/kapp/releases/tag/v0.66.3)
* [kapp `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/kapp/blob/develop/LICENSE)

---

## Cross-References

* [Carvel ytt Dossier](../ytt/README.md)
* [Kluctl Dossier](../kluctl/README.md)
* [Kustomize Dossier](../kustomize/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
