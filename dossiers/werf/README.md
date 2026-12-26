# werf

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [werf/werf](https://github.com/werf/werf) *(`werf.io`; formerly `flant/werf`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF Kubernetes build-and-deploy CLI (`cmd/`, `pkg/`, `stapel/`, `schemas/`, `playground/`, `docs/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `trdl.yaml`, `trdl_channels.yaml`, `Taskfile.dist.yaml`, `release-please-config.json`, `security-insights.yml`, `ADOPTERS.md`, `SECURITY.md`, `.agents/`, `.claude/`, `AGENTS.md`, `CLAUDE.md`, `opencode.json`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **werf** (`werf/werf`, alias `flant/werf`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `werf/werf` | SPDX `Apache-2.0` | release `v3.15.0` (`[ea,stable]`; alpha `v3.17.1`) | stars `4,740` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `werf` Go CLI (`cmd/`, `pkg/`) unifies Git-driven image building, registry syncing, and Helm-based Kubernetes deploys. |
| **TUI** | Partial | Interactive deployment progress and resource-tracking output inside CI/terminal runs. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.agents/`, `.claude/`, `AGENTS.md`, `CLAUDE.md`, and `opencode.json`. |
| **Web** | None | Documentation hosted at `werf.io`; no bundled web UI. |
| **Mobile** | None | CI/CD Kubernetes delivery CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,740` stars, `242` forks, and `7` open issues on `werf/werf` (`main` branch).
* **Verified redirect alias:** `flant/werf` redirects to `werf/werf`.
* **Multi-channel release cadence:** Stable `v3.15.0 [ea,stable]` (`2026-12-04`), beta `v3.16.0 [beta]` (`2026-12-18`), and alpha `v3.17.1 [alpha]` (`2026-12-24`) managed via `trdl.yaml` and `trdl_channels.yaml`.
* **AI & security hygiene:** Root includes `security-insights.yml`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, and `opencode.json`.

---

## Core Concepts and Technical Mechanisms

* **Git-driven build & deploy CLI (`cmd/`, `pkg/`):** Links Git commits deterministically to content-based image builds and Kubernetes rollouts inside one binary.
* **Stapel builder engine (`stapel/`):** Supplies incremental Git-aware image building alongside standard `Dockerfile` workflows.
* **Formal config validation (`schemas/`):** Validates `werf.yaml` delivery definitions strictly before executing builds or deploys.
* **Channelized release delivery (`trdl.yaml`, `trdl_channels.yaml`, `release-please-config.json`):** Manages `alpha`, `beta`, `ea`, and `stable` tracks systematically with automated releases.
* **Task automation (`Taskfile.dist.yaml`, `scripts/`):** Standardizes build, lint, and test commands cleanly across contributors.
* **Security transparency (`security-insights.yml`, `SECURITY.md`, `ADOPTERS.md`):** Publishes machine-readable OpenSSF metadata and production adopter references.
* **Interactive playground (`playground/`):** Ships sample repositories for testing build caching and rollout tracking safely.
* **Verification suites (`test/`, `.golangci.yml`, `.prettierrc.yaml`):** Maintains extraordinary repo health (`7` open issues across `4,740` stars).
* **Multi-agent contributor config (`AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, `opencode.json`):** Aligns repository rules across multiple AI coding harnesses.
* **Why Sharbh uses it as Interop:** Sharbh builds native pure-Rust binaries via `cargo xtask`, and invokes **`Apache-2.0`** `werf` strictly out-of-process inside CI pipelines when teams standardize on Git-linked Helm/Stapel Kubernetes delivery (`ADR-0008`).

```mermaid
flowchart LR
    Git["Git Repo + schemas/"] --> CLI["werf CLI (cmd/ + stapel/, v3.15.0 stable, Apache-2.0)"]
    CLI --> Reg["OCI Registry (Content-Based Tags)"]
    CLI --> K8s["Kubernetes Cluster (Rollout + Tracking)"]
    CLI --> Ch["trdl_channels.yaml (alpha / beta / ea / stable)"]
    Sharbh["Sharbh / srx-vault"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v3.15.0` stable (`2026-12-04`, pushed `2026-12-24`, `4,740` stars, `Apache-2.0`):** Active multi-channel pipeline advancing through `v3.16.0 [beta]` (`2026-12-18`), `v3.17.0` (`2026-12-22`), and `v3.17.1 [alpha]` (`2026-12-24`).
* **Exceptionally tight triage (`7` open issues):** Reflects focused release engineering and disciplined automated PR workflows (`release-please-config.json`).
* **Modern multi-agent metadata:** Explicitly supports `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, and `opencode.json`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository files:** `schemas/`, `trdl.yaml`, `trdl_channels.yaml`, `Taskfile.dist.yaml`, `security-insights.yml`, and `go.mod`.
* **Security scope:** Store registry credentials, kubeconfigs, and Helm secret decryption keys strictly inside `srx-vault`; pin the `stable` channel rather than floating `alpha` inside production CI.
* **Keybindings:** None; headless CI/CD CLI.

---

## Developer Workflow Analysis

1. **Pin stable `trdl` channel:** Lock CI jobs onto `v3.15.0` (`stable`) rather than `v3.17.1 [alpha]`.
2. **Validate config schemas:** Check `werf.yaml` against `schemas/` before pushing CI commits.
3. **Vault deploy secrets:** Inject registry tokens and kubeconfigs dynamically from `srx-vault`.
4. **Archive deploy receipts:** Record built image tags and rollout outcomes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,740` stars, `242` forks, and `7` open issues on `werf/werf` (`Apache-2.0`).
* **Stapel incremental build speed vs. `buildah`/BuildKit:** `Unmeasured` inside the Sharbh benchmark harness.
* **Helm rollout tracking memory overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories, `SECURITY.md`, `security-insights.yml`, and NVD for current CVEs (no CVEs invented).
* **Combined build + deploy privilege:** Running image builds and Kubernetes cluster deploys inside one CI job increases blast radius if a build script reads deploy kubeconfigs.
* **Channel confusion risk:** Mixing `v3.17.1 [alpha]` tags with `v3.15.0 [ea,stable]` requires explicit channel pinning inside CI.
* **Docker/BuildKit coupling:** Some build modes still depend on underlying container build runtimes if not isolated cleanly.

---

## Architectural Trade-offs and Limitations

* **All-in-one build+deploy CLI vs. separated CI duties:** Simplifies pipeline YAML dramatically while pairing build and deploy privileges closely unless explicitly split.
* **Content-based Git caching vs. learning curve:** Fast incremental rebuilds require adopting `werf`'s conventions (`stapel/`, `trdl_channels.yaml`).
* **External Go CLI vs. embedded Rust:** Sharbh never embeds Go CI/CD delivery engines inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** CNCF tool (`4,740` stars, `7` issues, `v3.15.0`). | Combining build + deploy widens single-job CI privilege. |
| Disciplined `trdl_channels.yaml`, `schemas/`, `security-insights.yml`. | Fast `alpha`/`beta`/`stable` tracks need explicit CI pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for teams wanting Git-to-K8s convergence without extra controllers. | Pull-based GitOps (`ArgoCD`, `Flux`) dominate cluster-side standards. |
| `opencode.json` + `.agents/` signal modern AI-workflow readiness. | `flant/werf` redirects need consistent upkeep across docs. |

* **Strategic takeaway:** Support **`Apache-2.0`** `werf` cleanly as a CI **`Interop`** delivery option while separating build creds from cluster kubeconfigs inside `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | werf (`v3.15.0` stable) | KubeVela (`v1.12.0`) | Buildah (`v1.46.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (K8s controller) | Go (image builder) | Pure Rust (`srx-xtask`) |
| Deployment model | Push CI CLI (Git+Helm) | Cluster OAM controller | Image build only | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS cost; teams fund only CI compute and registry storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CI/CD engineer:** Wants one deterministic CLI uniting Git-linked builds, content tagging, and Kubernetes rollouts.
* **Developer:** Wants immediate CI feedback when deployments fail to converge rather than fire-and-forget `helm upgrade`.
* **Security operator:** Needs separated build vs. deploy credentials and pinned `stable` release channels.
* **Switching costs and lock-in:** Low-to-medium — Helm charts stay portable, while `stapel/` and `werf.yaml` specs require conversion to plain `Containerfile` / GitOps.

---

## STRIDE Threat Model

| Category | Risk in werf (`v3.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Floating `alpha` binary pulled into prod CI | Pin `v3.15.0` stable digest inside `srx-verify` |
| **Tampering** | Poisoned build script reads kubeconfig | Split build/deploy jobs; vault creds in `srx-vault` |
| **Repudiation** | Unrecorded manual `werf` rollout | Run deploys solely from reviewed Git commits |
| **Information Disclosure** | Secret key leaked via build logs | Scrub logs and broker secrets via `srx-vault` |
| **Denial of Service** | Unbounded cache growth fills registry | Schedule cleanup policies and budget caps |
| **Elevation of Privilege** | Overbroad CI token mutates unrelated namespaces | Scope kubeconfigs strictly via `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Build step leaks prod kubeconfig | Critical | Low | Cluster compromise | Secret scan | Split jobs and rotate tokens in `srx-vault` |
| Accidental `alpha` channel in prod CI | Medium | Medium | Unexpected CLI behavior | Channel check | Lock `trdl` pin strictly to `v3.15.0` stable |
| Rollout stalls on readiness probe | Medium | Low | Blocked deploy | Live tracker error | Roll back cleanly to previous Git SHA |
| Registry cleanup removes active image | High | Low | `ImagePullBackOff` | Cluster probe | Rebuild from Git SHA and tune retention |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps teams wanting fast Git-to-Kubernetes CI/CD convergence without heavy cluster controllers. |
| **Positioning & Messaging** | Markets efficient, consistent software delivery to Kubernetes (`werf.io`). |
| **Distribution & Acquisition Channels** | Distributed via `werf/werf` (`4,740` stars), `flant/werf` redirect, and `trdl` multi-channel updates. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no proprietary paywall inside the repository. |
| **Sales Motion & Adoption Loop** | Low `7`-issue count and simple Git+Helm integration convert teams migrating off brittle bash CI scripts. |
| **Ecosystem, Partnerships & Moats** | CNCF status, `stapel/` incremental builder, and `trdl_channels.yaml` discipline. |
| **Retention, Expansion & Risks** | Deep CI convergence retains adopters; pull-based GitOps controllers dominate large enterprises. |

### Sharbh Counter-GTM Playbook

* **Privilege-separated pipelines:** Split untrusted build steps from cluster deploy credentials inside `srx-vault` and `srx-policy`.
* **Stable channel pinning:** Track exact verified versions (`v3.15.0`) and receipts in `srx-verify`.
* **Pure-Rust local tooling:** Keep Sharbh internal automation inside `srx-xtask` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes werf Effective Today

* Offers a crisp **`Apache-2.0`** CNCF delivery CLI (`4,740` stars, `7` issues, `v3.15.0` stable) combining Git-aware `stapel/` builds, `schemas/`, `trdl_channels.yaml`, `security-insights.yml`, and `.agents/` metadata.

### 2. How Sharbh Outperforms or Uses It

* **External CI/CD `Interop`:** Keeps `srxd` pure Rust while interoperating cleanly with `werf`-based Kubernetes delivery pipelines (`ADR-0008`).
* **Split secret isolation:** Separates build secrets from deploy kubeconfigs inside `srx-vault`.
* **Verified release pinning:** Locks `stable` digests and records rollout outcomes inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing image-build execution and cluster-admin deployment credentials inside one job.
* Floating pre-release `alpha` channels inside production automation.
* Relying on bespoke YAML builders without strict SHA-256 receipt pinning.

---

## Primary Sources

* [werf/werf Repository (Apache-2.0)](https://github.com/werf/werf)
* [werf Official Site](https://werf.io)
* [werf `v3.15.0` Release Notes](https://github.com/werf/werf/releases/tag/v3.15.0)
* [werf `LICENSE` (Apache-2.0)](https://github.com/werf/werf/blob/main/LICENSE)

---

## Cross-References

* [KubeVela Dossier](../kubevela/README.md)
* [Buildah Dossier](../buildah/README.md)
* [Skopeo Dossier](../skopeo/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
