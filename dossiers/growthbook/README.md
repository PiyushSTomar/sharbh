# GrowthBook

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [growthbook/growthbook](https://github.com/growthbook/growthbook) *(`growthbook.io`)*
* **Access & License:** Mixed / split proprietary, **`MIT` + GrowthBook Enterprise License** (`LICENSE`, `NOASSERTION`)
* **Language / Stack:** **TypeScript** feature flagging and experimentation platform (`packages/`, `bin/`, `charts/`, `config/`, `docs/`, `eslint-rules/`, `patches/`, `plop-templates/`, `preview/`, `scripts/`, `skills-src/`, `docker-compose.yml`, `docker-compose.proxy.yml`, `ecosystem.config.js`, `pnpm-workspace.yaml`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, `.cursor/`, `SECURITY.md`, `LICENSE`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **GrowthBook** (`growthbook/growthbook`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `growthbook/growthbook` | SPDX `MIT` + Enterprise (`NOASSERTION`) | release `v5.2.2` | stars `8,754` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Scripts and runtime launchers inside `bin/`, `scripts/`, and `ecosystem.config.js`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered web platform. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, `.cursor/`, and `skills-src/`. |
| **Web** | Full | Full TypeScript feature-flag, experimentation, and analytics web monorepo (`packages/`). |
| **Mobile** | None | Server/web platform only (SDKs target mobile externally). |
| **Tablet** | Partial | Responsive web dashboard viewing. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,754` stars, `951` forks, and `553` open issues on `growthbook/growthbook` (`main` branch).
* **Split proprietary license block:** Root `LICENSE` declares `NOASSERTION` and assigns designated directories to the proprietary **GrowthBook Enterprise License** (copyright 2025 GrowthBook, Inc.) — strictly **`Disqualified`** under `AGENTS.md` Section 1.
* **Edge proxy & Helm assets:** Root includes `docker-compose.proxy.yml`, `charts/`, and `preview-pr-fly.toml`.
* **Release cadence:** Latest `v5.2.2` (`2026-12-16`), preceded by `v5.2.1` (`2026-11-16`) and `v5.2.0` (`2026-11-03`).

---

## Core Concepts and Technical Mechanisms

* **Split-license gate (`LICENSE`):** Root `LICENSE` places selected directories under the proprietary **GrowthBook Enterprise License**, barring unsegregated reuse inside Sharbh's `Apache-2.0` workspace.
* **Monorepo packages (`packages/`, `pnpm-workspace.yaml`, `package.json`, `patches/`):** Organizes API, frontend, SDK, and experimentation modules under one pnpm workspace.
* **Edge proxy compose (`docker-compose.proxy.yml`, `docker-compose.yml`):** Configures local caching/streaming proxy services alongside the main server.
* **Helm charts (`charts/`):** Supplies Kubernetes deployment charts for self-hosted clusters.
* **Configuration layer (`config/`, `ecosystem.config.js`):** Centralizes runtime configuration and PM2 process definitions.
* **Custom lint rules (`eslint-rules/`, `eslint.config.mjs`, `eslint-suppressions.json`):** Tracks repository-specific static checks and baseline suppressions.
* **Scaffolding templates (`plop-templates/`, `plopfile.js`):** Generates boilerplate modules inside the monorepo.
* **Preview environments (`preview/`, `preview-pr-fly.toml`):** Supports ephemeral PR preview deployments.
* **Agent skills and docs (`skills-src/`, `docs/`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, `.cursor/`):** Documents AI workflows and product guides.
* **Security metadata (`SECURITY.md`):** Publishes vulnerability reporting instructions for the repository.
* **Why Sharbh marks it Disqualified:** In-repo proprietary **GrowthBook Enterprise License** directories violate `AGENTS.md` Section 1; Sharbh routes optional feature-flag interop to **`Apache-2.0`** `open-feature/flagd` and emits analytics telemetry over open `OTLP` (`srx-telemetry`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["GrowthBook v5.2.2 (MIT + Enterprise License)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (Proprietary Enterprise Split)"]
    Sharbh["Sharbh / srx-policy (Apache-2.0 Rust)"] --> Flag["OpenFeature Boundary"]
    Flag --> Alt["flagd (Apache-2.0 Interop)"]
```

---

## Release Notes and Feature Evolution

* **`v5.2.2` (`2026-12-16`, pushed `2026-12-24`, `8,754` stars, split `MIT`/Enterprise):** Latest patch release on the `v5.2.x` line.
* **`v5.2.1` (`2026-11-16`) and `v5.2.0` (`2026-11-03`):** Steady monthly feature and patch delivery cadence.
* **Active AI metadata:** Ships `skills-src/`, `.agents/`, `.claude/`, and `.cursor/` directly in root.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `charts/`, `docker-compose.yml`, `docker-compose.proxy.yml`, `ecosystem.config.js`, `pnpm-workspace.yaml`, and `eslint.config.mjs`.
* **Sharbh integration rule:** Zero installation, code copying, chart borrowing, or runtime linkage inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream web app manages its own UI controls.

---

## Developer Workflow Analysis

1. **Inspect root `LICENSE` headers:** Do not assume `MIT` when SPDX reports `NOASSERTION`; catch split enterprise directories inside `srx-verify`.
2. **Route flags to `flagd`:** Use **`Apache-2.0`** `open-feature/flagd` (`Interop`) when apps need runtime OpenFeature flags.
3. **Emit open telemetry:** Send Sharbh metrics over `OTLP` (`srx-telemetry`) into permissive backends like `HyperDX`/`ClickStack` (`MIT`).
4. **Keep Sharbh policy pure Rust:** Enforce workspace and agent capabilities in `cedar-policy` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,754` stars, `951` forks, and `553` open issues on `growthbook/growthbook` (split `MIT`/Enterprise).
* **Experiment query speed and Node RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Proxy cache hit ratio (`docker-compose.proxy.yml`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Split-license contamination risk:** Copying files blindly from a `NOASSERTION` monorepo risks pulling proprietary **GrowthBook Enterprise License** code into Sharbh.
* **Growing issue backlog:** `553` open issues reflect broad scope across flags, experimentation, and warehouse analytics.
* **User pain points:** Enterprise feature gating inside the monorepo and heavy TypeScript/Node deployment compared to minimal Go/Rust daemons.

---

## Architectural Trade-offs and Limitations

* **Flags + experimentation suite vs. proprietary enterprise split:** Combining feature flags and product experimentation attracts product teams, yet in-repo proprietary licensing blocks reuse in Sharbh.
* **Clean-room separation:** Sharbh keeps zero code, template, or Helm chart lineage from `growthbook/growthbook`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong `8,754`-star flags + experimentation platform (`v5.2.2`). | In-repo proprietary **GrowthBook Enterprise License** split (`NOASSERTION`). |
| Includes `charts/`, `docker-compose.proxy.yml`, and active releases. | Large `553` open issue count and heavy Node monorepo footprint. |

| Opportunities | Threats |
| :--- | :--- |
| Validates demand for integrated experimentation and flag workflows. | `PostHog` competes on all-in-one analytics; `flagd` wins minimal OSS flags. |
| Warehouse-native positioning appeals to data engineering teams. | Proprietary split licensing deters strict `Apache-2.0` embedders. |

* **Strategic takeaway:** Keep `GrowthBook` **`Disqualified`** due to its split proprietary enterprise license, and use **`Apache-2.0`** `flagd` plus open `OTLP` pipelines.

---

## Competitive Positioning and TCO

| Dimension | GrowthBook (`v5.2.2`) | OpenFeature flagd (`v0.20.0`) | Unleash (`v8.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `MIT` / Enterprise | **`Apache-2.0`** | **`AGPL-3.0`** + `CLA.md` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Disqualified`** | Core platform |
| Runtime | TypeScript (`pnpm`) | Go daemon + proxy | TypeScript + Postgres | Pure Rust (`srx-policy`) |
| Pricing / cost | `$0` OSS / paid | `$0` OSS | `$0` AGPL / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` community subset; enterprise license pricing and hosted cloud tiers are `Undisclosed` from the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Product engineer:** Wants unified feature flags and A/B experimentation inside one web UI.
* **Data developer:** Wants warehouse-friendly experimentation metrics without duplicating raw event pipelines.
* **Compliance operator:** Wants clean single-license clarity — in-repo proprietary **GrowthBook Enterprise License** directories trigger disqualification.
* **Switching costs and lock-in:** Moderate to high for experimentation metric definitions and enterprise-gated features.

---

## STRIDE Threat Model

| Category | Risk in GrowthBook (`v5.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Forged proxy or API keys reach flag endpoints | Store any external credentials strictly in `srx-vault` |
| **Tampering** | Proprietary enterprise file copied into Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | `NOASSERTION` hides proprietary enterprise license | Inspect root `LICENSE` headers explicitly |
| **Information Disclosure** | Experiment payloads expose user/tenant data | Emit scoped `OTLP` telemetry via `srx-telemetry` |
| **Denial of Service** | Monorepo runtime or proxy outage stalls flags | Keep Sharbh internal gating local and zero-network |
| **Elevation of Privilege** | License non-compliance or flag/policy conflation | Keep security policy strictly in `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Proprietary directory copied | Critical | Low | Workspace license breach | Root `LICENSE` header audit | Revert commit and keep clean-room |
| Proxy cache drift | Medium | Medium | Stale experiment assignments | Proxy health check | Invalidate cache and resync config |
| Upgrade regression (`v5.2.x`) | Medium | Low | Dashboard / API downtime | Release notes monitor | Roll back Helm chart revision |
| Unbounded issue/patch churn | Low | Medium | Delayed upstream fixes | Dependency audit | Use permissive `flagd` / `srx-policy` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Growth, product, and data teams running feature flags and A/B experiments against existing data warehouses. |
| **Positioning & Messaging** | Markets "Open Source Feature Flags, Experimentation, and Product Analytics." |
| **Distribution & Acquisition Channels** | Distributed via `growthbook/growthbook` (`8,754` stars), `growthbook.io`, Docker, and Helm `charts/`. |
| **Pricing, Packaging & Monetization** | Split `MIT` + proprietary **GrowthBook Enterprise License** (`Undisclosed` exact pricing in repo). |
| **Sales Motion & Adoption Loop** | Self-hosted OSS attracts data teams before commercial enterprise feature upgrades. |
| **Ecosystem, Partnerships & Moats** | Integrated flags + stats + `charts/` deployment story with strong `8,754`-star reach. |
| **Retention, Expansion & Risks** | Experiment history retains users; split proprietary licensing and `PostHog` compete hard. |

### Sharbh Counter-GTM Playbook

* **100% open `Apache-2.0`:** Zero proprietary enterprise directory splits anywhere inside `srx` (`ADR-0008`).
* **Open standards only:** Combine **`Apache-2.0`** `flagd` interop with open `OTLP` (`srx-telemetry`) instead of split-license monoliths.
* **Lightweight Rust core:** Avoid heavy Node/pnpm server stacks for local developer workspaces.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes GrowthBook Effective Today

* Unites feature flags, experimentation, and analytics (`8,754` stars, `v5.2.2`) with Helm `charts/` and `docker-compose.proxy.yml`.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, Helm chart, template, or runtime linkage enters Sharbh due to the in-repo proprietary **GrowthBook Enterprise License**.
* **Permissive alternative:** Uses **`Apache-2.0`** `open-feature/flagd` for optional flags and open `OTLP` (`srx-telemetry`) for telemetry (`ADR-0008`).
* **Native Rust policy:** Keeps local capability gating pure Rust inside `srx-policy` (`cedar-policy`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Split-license monorepo hiding proprietary enterprise directories behind `NOASSERTION`.
* Heavy Node.js + pnpm monorepo runtime footprint for developer tooling.
* Blending security-critical policy with product experimentation dashboards.

---

## Primary Sources

* [growthbook/growthbook Repository (Split MIT / Enterprise)](https://github.com/growthbook/growthbook)
* [GrowthBook Official Site](https://www.growthbook.io)
* [GrowthBook `v5.2.2` Release Notes](https://github.com/growthbook/growthbook/releases/tag/v5.2.2)
* [GrowthBook `LICENSE`](https://github.com/growthbook/growthbook/blob/main/LICENSE)
* [GrowthBook `SECURITY.md`](https://github.com/growthbook/growthbook/blob/main/SECURITY.md)

---

## Cross-References

* [OpenFeature flagd Dossier](../flagd/README.md)
* [Flipt Dossier](../flipt/README.md)
* [Unleash Dossier](../unleash/README.md)
* [PostHog Dossier](../posthog/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
