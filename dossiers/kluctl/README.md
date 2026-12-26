# Kluctl

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kluctl/kluctl](https://github.com/kluctl/kluctl) *(`kluctl.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes deployment glue for Helm and Kustomize (`api/`, `cmd/`, `config/`, `pkg/`, `internal/`, `lib/`, `install/`, `e2e/`, `docs/`, `hack/`, `go.mod`, `go.sum`, `Dockerfile`, `.goreleaser.yaml`, `.golangci.yml`, `lychee.toml`, `PROJECT`, `MAINTAINERS.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kluctl** (`kluctl/kluctl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kluctl/kluctl` | SPDX `Apache-2.0` | release `v2.28.2` | stars `887` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kluctl` Go CLI (`cmd/`, `pkg/`) deploys, diffs, and prunes composed Helm + Kustomize Kubernetes apps. |
| **TUI** | Partial | Interactive CLI confirmation and structured diff output inside terminal runs. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No editor extension inside the repository. |
| **Web** | Partial | Docs hosted at `kluctl.io`; optional Web UI component ships separately. |
| **Mobile** | None | Operator/CI deployment tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `887` stars, `74` forks, and `63` open issues on `kluctl/kluctl` (`main` branch).
* **Verified release cadence:** `v2.28.2` (`2026-06-25`), `v2.28.1` (`2026-06-25`), and rolling pre-release `devel` (`kluctl-v2.29.0-devel`, `2026-12-14`), pushed `2026-12-22`.
* **GitOps & library design:** Exports reusable Go packages inside `lib/`, `pkg/`, and `api/`.
* **Quality gates:** Root enforces `.golangci.yml`, `.goreleaser.yaml`, `lychee.toml`, and `e2e/`.

---

## Core Concepts and Technical Mechanisms

* **Unified Helm + Kustomize glue (`cmd/`, `pkg/`, `internal/`):** Composes heterogeneous Helm charts, Kustomize overlays, and raw manifests into one tracked deployment graph.
* **Typed Kubernetes APIs (`api/`, `config/`, `PROJECT`):** Supports optional GitOps controller reconciliation beside imperative CLI runs.
* **Reusable Go library (`lib/`):** Allows downstream tooling to embed deployment rendering and diff logic cleanly.
* **Installation manifests (`install/`, `Dockerfile`):** Packages CLI container images and controller setup manifests reproducibly.
* **Multi-stage diffing & pruning:** Previews semantic YAML diffs before apply and tracks ownership labels to prune stale resources safely.
* **Automated E2E verification (`e2e/`, `hack/`):** Validates composed Helm/Kustomize deployments continuously inside live test clusters.
* **Link & lint hygiene (`lychee.toml`, `.golangci.yml`, `.sv4git.yml`):** Enforces broken-link zeroing and strict Go code checks.
* **Multi-arch releases (`.goreleaser.yaml`):** Publishes cross-platform binaries reliably across `v2.28.x` and `devel`.
* **Documentation & governance (`docs/`, `MAINTAINERS.md`, `DEVELOPMENT.md`, `LICENSE`):** Documents clear deployment patterns under **`Apache-2.0`**.
* **Why Sharbh uses it as Interop:** Sharbh executes local authoring in pure Rust with zero cluster requirements, and invokes **`Apache-2.0`** `kluctl` strictly out-of-process when teams manage large composed Helm/Kustomize repos (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Git Repo (Helm + Kustomize + Raw YAML)"] --> CLI["kluctl CLI (cmd/ + pkg/, v2.28.2, Apache-2.0)"]
    CLI --> Diff["Semantic Diff + Ownership Check"]
    Diff --> K8s["Target Kubernetes Cluster"]
    Sharbh["Sharbh / srx-vault"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v2.28.2` (`2026-06-25`, pushed `2026-12-22`, `887` stars, `Apache-2.0`):** Latest stable patch beside `kluctl-v2.29.0-devel` (`2026-12-14`).
* **Six-month gap to `v2.29.0`:** Active commits on `main` keep `devel` advancing steadily through `2026-12-22`.
* **Manageable backlog (`63` open issues, `74` forks):** Clean small-team focus on deployment correctness.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `config/`, `install/`, `.goreleaser.yaml`, `.golangci.yml`, `lychee.toml`, and `go.mod`.
* **Security scope:** Store kubeconfigs, SOPS decryption keys, and Git credentials strictly inside `srx-vault`; require human diff review before `kluctl` apply or prune operations.
* **Keybindings:** None; headless CLI and optional controller.

---

## Developer Workflow Analysis

1. **Render semantic diff first:** Run `kluctl` diff against target staging context before applying mutations.
2. **Vault decryption & cluster keys:** Inject kubeconfigs and secret keys strictly from `srx-vault`.
3. **Review prune targets:** Inspect stale resource deletions carefully under `srx-policy` before confirming.
4. **Archive deploy receipts:** Record `v2.28.2` and target commit SHA inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `887` stars, `74` forks, and `63` open issues on `kluctl/kluctl` (`Apache-2.0`).
* **Large multi-chart diff latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Memory footprint during Helm render:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Destructive prune blast radius:** Misconfigured ownership labels or target selection can prune active Kubernetes resources unexpectedly if diff review is skipped.
* **Small-community bus factor:** At `887` stars and `74` forks, external audit breadth is narrower than `Flux` or `ArgoCD`.
* **Secret templating risk:** Rendering SOPS/vaulted secrets through template pipelines demands strict redaction inside CI logs.

---

## Architectural Trade-offs and Limitations

* **Composed multi-tool glue vs. pure single-format tools:** Solves messy real-world Helm+Kustomize mixes cleanly, though adds another YAML layer above raw `kubectl`.
* **CLI + optional controller vs. pull-only GitOps:** Flexible for both push CI and pull clusters, yet splits mental models slightly.
* **External Go CLI vs. embedded Rust:** Sharbh avoids pulling Go deployment stacks into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** Helm+Kustomize glue (`887` stars, `63` issues). | Smaller community (`74` forks) and bus-factor risk. |
| Semantic diffing, ownership pruning, reusable `lib/`, `lychee.toml`. | Six-month gap between `v2.28.2` and `v2.29.0`. |

| Opportunities | Threats |
| :--- | :--- |
| Fits teams juggling legacy Helm charts alongside Kustomize overlays. | `kapp`, `ArgoCD`, and `Flux` own larger mindshare. |
| Optional controller eases gradual CLI-to-GitOps migration. | Aggressive pruning risks outages on mislabeled resources. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kluctl` as an optional **`Interop`** tool for composed Helm/Kustomize repos while gating prune/apply steps behind `srx-policy` diff review.

---

## Competitive Positioning and TCO

| Dimension | Kluctl (`v2.28.2`) | kapp (`v0.66.3`) | Timoni (`v0.38.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go | Go | Go (CUE) | Pure Rust (`srx-xtask`) |
| Primary strength | Helm+Kustomize glue | Explicit label-scoped apply | CUE typed modules | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund only CI compute and cluster ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one cohesive CLI to manage multi-chart Helm and Kustomize deployments cleanly.
* **Developer:** Wants readable semantic diffs before applying multi-environment cluster updates.
* **Security operator:** Needs redacted secret rendering and explicit confirmation before destructive pruning.
* **Switching costs and lock-in:** Low — underlying Helm charts and Kustomize overlays stay completely standard.

---

## STRIDE Threat Model

| Category | Risk in Kluctl (`v2.28.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig context targeted | Vault scoped contexts strictly in `srx-vault` |
| **Tampering** | Untrusted Helm chart fetched mutable | Pin chart versions/hashes inside `srx-verify` |
| **Repudiation** | Unrecorded manual prune/apply | Drive applies from reviewed Git SHAs in `srx-verify` |
| **Information Disclosure** | Rendered diff prints secret values | Scrub diff output and enforce `srx-vault` |
| **Denial of Service** | Mis-scoped prune deletes live workload | Require human diff sign-off via `srx-policy` |
| **Elevation of Privilege** | Overbroad CI token mutates prod | Restrict tokens strictly to target namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Prune deletes shared cluster resource | Critical | Low | Service outage | Semantic diff preview | Restore from Git manifest and tighten labels |
| Secret leaked inside CLI diff log | High | Medium | Credential exposure | Log scrubber | Rotate secret immediately in `srx-vault` |
| `v2.29.0-devel` used accidentally in CI | Medium | Low | Unstable behavior | Version pin check | Lock CI to `v2.28.2` stable release |
| Helm chart repo outage blocks render | Medium | Low | Deploy stall | Fetch timeout | Cache pinned chart archives locally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams wrangling large composed Helm, Kustomize, and raw Kubernetes deployments. |
| **Positioning & Messaging** | Markets "the missing glue" unifying large multi-part Kubernetes deployments (`kluctl.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kluctl/kluctl` (`887` stars), `.goreleaser.yaml`, and Homebrew/docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Zero-rewrite wrapping of existing Helm/Kustomize folders drives pragmatic bottom-up adoption. |
| **Ecosystem, Partnerships & Moats** | Clean diffing UX, `lib/` embedding, and optional controller bridge. |
| **Retention, Expansion & Risks** | Low exit friction helps adoption yet leaves it competing closely with `kapp` and `ArgoCD`. |

### Sharbh Counter-GTM Playbook

* **Safe diff-first ops:** Gate `kluctl` applies and prunes explicitly through `srx-policy` review.
* **Vaulted rendering keys:** Keep kubeconfigs and decryption keys strictly inside `srx-vault`.
* **Pinned provenance:** Archive `v2.28.2` and target commit SHAs inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kluctl Effective Today

* Provides a crisp **`Apache-2.0`** Go deployment tool (`887` stars, `63` issues, `v2.28.2`) unifying Helm, Kustomize, semantic diffing, ownership pruning, and `lib/` reuse.

### 2. How Sharbh Outperforms or Uses It

* **External deployment `Interop`:** Keeps `srxd` pure Rust while calling `kluctl` safely out-of-process (`ADR-0008`).
* **Prune & secret safety:** Requires `srx-policy` approval for destructive prunes and stores decryption keys inside `srx-vault`.
* **Immutable audit trails:** Records exact release pins and diffs inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running unreviewed automated resource pruning on production clusters.
* Printing unredacted secret diffs into CI logs.
* Relying on floating `devel` prereleases in production pipelines.

---

## Primary Sources

* [kluctl/kluctl Repository (Apache-2.0)](https://github.com/kluctl/kluctl)
* [Kluctl Official Site](https://kluctl.io)
* [Kluctl `v2.28.2` Release Notes](https://github.com/kluctl/kluctl/releases/tag/v2.28.2)
* [Kluctl `LICENSE` (Apache-2.0)](https://github.com/kluctl/kluctl/blob/main/LICENSE)

---

## Cross-References

* [kapp Dossier](../kapp/README.md)
* [ytt Dossier](../ytt/README.md)
* [Timoni Dossier](../timoni/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
