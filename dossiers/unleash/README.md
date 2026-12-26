# Unleash

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [Unleash/unleash](https://github.com/Unleash/unleash) *(`getunleash.io`)*
* **Access & License:** Copyleft + CLA, **`AGPL-3.0`** (`LICENSE`, `CLA.md`)
* **Language / Stack:** **TypeScript** feature management platform (`src/`, `frontend/`, `docker/`, `scripts/`, `test-migrations/`, `patches/`, `contributing/`, `CLA.md`, `LICENSE`, `AGENTS.md`, `CLAUDE.md`, `USERS.md`, `biome.json`, `cliff.toml`, `docker-bake.hcl`, `docker-compose.yml`, `docker-compose.postgres.yml`, `docker-compose-enterprise.yml`, `pnpm-workspace.yaml`, `vitest.config.ts`, `dictionary-objects.grit`, `floating-label.grit`, `tracking-shape.grit`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Unleash** (`Unleash/unleash`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Unleash/unleash` | SPDX `AGPL-3.0` | release `v8.4.0` | stars `14,410` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Node/TypeScript server scripts and migration helpers in `src/` and `scripts/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered web management console. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.vscode/`, and GritQL rules (`*.grit`). |
| **Web** | Full | Bundled `frontend/` console for toggles, strategies, and environments. |
| **Mobile** | None | Server-side platform only (client SDKs live externally). |
| **Tablet** | Partial | Responsive browser console access. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `14,410` stars, `937` forks, and `17` open issues on `Unleash/unleash` (`main` branch).
* **Copyleft + CLA block:** Root enforces **`AGPL-3.0`** (`LICENSE`) and `CLA.md`, plus `docker-compose-enterprise.yml` — strictly **`Disqualified`** under `AGENTS.md` Section 1.
* **Release cadence:** Latest `v8.4.0` (`2026-12-10`), preceded by `v8.3.1` (`2026-10-29`) and `v8.3.0` (`2026-10-27`).
* **Static analysis tooling:** Root contains `biome.json`, `vitest.config.ts`, and custom GritQL rules (`dictionary-objects.grit`, `floating-label.grit`, `tracking-shape.grit`).

---

## Core Concepts and Technical Mechanisms

* **Copyleft and CLA gate (`LICENSE`, `CLA.md`):** **`AGPL-3.0`** network-copyleft terms plus contributor CLA bar code, schema, and runtime linkage inside Sharbh.
* **Backend TypeScript server (`src/`):** Implements feature management APIs, strategy storage, and client polling endpoints.
* **Web admin frontend (`frontend/`):** Delivers the browser dashboard for managing toggles, projects, and activation rules.
* **PostgreSQL persistence (`docker-compose.postgres.yml`, `test-migrations/`):** Stores toggle state and validates schema migrations against PostgreSQL.
* **Enterprise compose split (`docker-compose-enterprise.yml`, `docker-compose.yml`):** Distinguishes community OSS deployments from enterprise stacks.
* **Container build orchestration (`Dockerfile`, `docker/`, `docker-bake.hcl`):** Packages server and frontend images cleanly.
* **Workspace tooling (`pnpm-workspace.yaml`, `package.json`, `tsconfig.json`, `patches/`):** Manages TypeScript monorepo dependencies and patches.
* **Quality and changelog automation (`biome.json`, `vitest.config.ts`, `cliff.toml`, `.mergify.yml`, `.husky/`):** Runs Biome lints, Vitest tests, and changelog generation.
* **Custom GritQL rules (`dictionary-objects.grit`, `floating-label.grit`, `tracking-shape.grit`):** Enforces repository-specific TypeScript coding patterns.
* **Agent config files (`AGENTS.md`, `CLAUDE.md`, `USERS.md`):** Documents AI-assisted contributor workflows and adopter references.
* **Why Sharbh marks it Disqualified:** **`AGPL-3.0`** + `CLA.md` are strictly excluded by `AGENTS.md` Section 1; Sharbh routes optional OpenFeature flag interop to **`Apache-2.0`** `open-feature/flagd` and keeps local gating pure Rust (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["Unleash v8.4.0 (AGPL-3.0 + CLA)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (AGPL-3.0 / CLA Excluded)"]
    Sharbh["Sharbh / srx-policy (Apache-2.0 Rust)"] --> Flag["OpenFeature Boundary"]
    Flag --> Alt["flagd (Apache-2.0 Interop)"]
```

---

## Release Notes and Feature Evolution

* **`v8.4.0` (`2026-12-10`, pushed `2026-12-24`, `14,410` stars, `AGPL-3.0`):** Latest minor release on the `v8.x` line (`Unleash/unleash`).
* **`v8.3.1` (`2026-10-29`) and `v8.3.0` (`2026-10-27`):** Prior minor and quick patch releases showing disciplined release management.
* **Low open-issue backlog:** Only `17` open issues tracked against `14,410` stars.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `docker-compose.yml`, `docker-compose.postgres.yml`, `docker-compose-enterprise.yml`, `app.json`, `biome.json`, `pnpm-workspace.yaml`, and `cliff.toml`.
* **Sharbh integration rule:** Zero installation, code copying, migration borrowing, or runtime linkage inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream `frontend/` console manages its own browser shortcuts.

---

## Developer Workflow Analysis

1. **Enforce clean-room license gate:** Reject `Unleash/unleash` code, schemas, and templates during `srx-verify` checks.
2. **Use `Apache-2.0` `flagd` for interop:** Route optional OpenFeature runtime flag evaluation to `open-feature/flagd` (`Interop`).
3. **Keep Sharbh gating pure Rust:** Author workspace and agent policy natively inside `srx-policy` (`cedar-policy`, `ADR-0008`).
4. **Learn lint hygiene only:** Note public practice of repo-level GritQL checks (`*.grit`) without copying proprietary templates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,410` stars, `937` forks, and `17` open issues on `Unleash/unleash` (`AGPL-3.0`).
* **Evaluation latency, PostgreSQL load, and Node RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Migration runtime (`test-migrations/`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Copyleft + CLA risk:** **`AGPL-3.0`** network-copyleft triggers disclosure obligations for modified or linked network services; `CLA.md` adds asymmetric relicensing rights.
* **Open-core boundary:** Separate `docker-compose-enterprise.yml` splits paid enterprise controls from community self-hosting.
* **User pain points:** Node.js + PostgreSQL operational footprint for simple toggles, plus **`AGPL-3.0`** barriers for permissive embedding.

---

## Architectural Trade-offs and Limitations

* **Mature enterprise feature platform vs. `AGPL-3.0` + Node/PG stack:** Low issue count (`17`) and polished `frontend/` reflect maturity, yet **`AGPL-3.0`** + `CLA.md` exclude reuse in Sharbh.
* **Clean-room separation:** Sharbh keeps zero code, schema, or frontend lineage from `Unleash/unleash`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `14,410`-star platform (`v8.4.0`) with only `17` open issues. | **`AGPL-3.0`** + `CLA.md` bar reuse inside `Apache-2.0` Sharbh. |
| Strong `biome.json`, `vitest.config.ts`, `*.grit`, and `test-migrations/` hygiene. | Heavy Node.js + PostgreSQL runtime for local feature flags. |

| Opportunities | Threats |
| :--- | :--- |
| Strong enterprise brand validates centralized feature management demand. | **`Apache-2.0`** `open-feature/flagd` wins minimal zero-DB stacks. |
| Clean TypeScript tooling sets quality expectations for admin UIs. | **`AGPL-3.0`** and enterprise splits deter permissive embedders. |

* **Strategic takeaway:** Keep `Unleash` **`Disqualified`** under **`AGPL-3.0`** + `CLA.md`, and keep optional OpenFeature interop on **`Apache-2.0`** `flagd`.

---

## Competitive Positioning and TCO

| Dimension | Unleash (`v8.4.0`) | OpenFeature flagd (`v0.20.0`) | GrowthBook (`v5.2.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`AGPL-3.0`** + `CLA.md` | **`Apache-2.0`** | Split `MIT` / Enterprise | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Disqualified`** | Core platform |
| Runtime | TypeScript + Postgres | Go daemon + proxy | TypeScript (`pnpm`) | Pure Rust (`srx-policy`) |
| Pricing / cost | `$0` AGPL / paid | `$0` OSS | `$0` OSS / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` AGPL self-host license; enterprise cloud and self-hosted license pricing are `Undisclosed` from the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Product engineer:** Wants controlled rollouts, toggle history, and a polished `frontend/` console.
* **Backend developer:** Wants predictable SDK polling and PostgreSQL-backed toggle storage.
* **Compliance operator:** Wants strict license isolation — **`AGPL-3.0`** + `CLA.md` triggers immediate disqualification in `Apache-2.0` products.
* **Switching costs and lock-in:** Moderate to high for large toggle inventories and activation strategies tied to Unleash APIs.

---

## STRIDE Threat Model

| Category | Risk in Unleash (`v8.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Forged API tokens access toggle endpoints | Store any external flag creds strictly in `srx-vault` |
| **Tampering** | **`AGPL-3.0`** code or migration copied into Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | Unaudited flag changes in production | Track local Sharbh gates via signed Git commits |
| **Information Disclosure** | Admin console or strategy payloads leak rules | Isolate optional flag UIs away from agent sandboxes |
| **Denial of Service** | PostgreSQL outage disrupts toggle management | Keep Sharbh core policy local and zero-DB |
| **Elevation of Privilege** | License contamination or enterprise gate bypass | Enforce fail-closed `cedar-policy` defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL-3.0` artifact enters Sharbh | Critical | Low | Workspace license violation | `srx-verify` license check | Revert commit and keep clean-room |
| Postgres DB outage | High | Low | Toggle updates halt | DB health alert | Serve cached SDK defaults cleanly |
| Migration regression (`v8.x`) | Medium | Low | Admin UI / API downtime | `test-migrations/` check | Restore DB snapshot and pin version |
| Conflicting open-core expectation | Low | Medium | Missing paid enterprise controls | Feature audit gate | Use permissive `flagd` / `srx-policy` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Mid-market and enterprise engineering orgs standardizing feature management and controlled rollouts. |
| **Positioning & Messaging** | Markets "Open-source feature management platform." |
| **Distribution & Acquisition Channels** | Distributed via `Unleash/unleash` (`14,410` stars), `getunleash.io`, Docker, and Helm charts. |
| **Pricing, Packaging & Monetization** | **`AGPL-3.0`** OSS plus enterprise tiers (`docker-compose-enterprise.yml`; exact pricing `Undisclosed` in repo). |
| **Sales Motion & Adoption Loop** | Self-hosted OSS traction converts regulated enterprises needing commercial license relief and SSO/RBAC. |
| **Ecosystem, Partnerships & Moats** | Mature `v8.4.0` stability, low `17` open issues, and broad SDK ecosystem. |
| **Retention, Expansion & Risks** | Toggle sprawl retains buyers; **`AGPL-3.0`** + `CLA.md` deter strict permissive projects. |

### Sharbh Counter-GTM Playbook

* **DCO-only `Apache-2.0`:** Zero **`AGPL-3.0`**, zero `CLA.md`, and zero enterprise compose paywall inside `srx` (`ADR-0008`).
* **Zero-DB local gating:** Keep internal Sharbh flags lightweight and deterministic in pure Rust (`srx-core`, `srx-policy`).
* **Permissive OpenFeature interop:** Point runtime feature-flag workloads directly to **`Apache-2.0`** `flagd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Unleash Effective Today

* Ships a mature `14,410`-star feature management platform (`v8.4.0`, `17` open issues) with strong TypeScript tooling (`biome.json`, `*.grit`, `test-migrations/`).

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, schema, frontend, or runtime linkage enters Sharbh due to **`AGPL-3.0`** and `CLA.md`.
* **Permissive alternative:** Standardizes optional OpenFeature runtime flag interop on **`Apache-2.0`** `open-feature/flagd` (`ADR-0008`).
* **Local Rust policy:** Keeps security and capability gating pure Rust via `cedar-policy` (`srx-policy`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* **`AGPL-3.0`** network-copyleft plus `CLA.md` relicensing requirements.
* Heavy Node.js + PostgreSQL runtime for local feature flags.
* Open-core enterprise split (`docker-compose-enterprise.yml`).

---

## Primary Sources

* [Unleash/unleash Repository (AGPL-3.0)](https://github.com/Unleash/unleash)
* [Unleash Official Site](https://www.getunleash.io)
* [Unleash `v8.4.0` Release Notes](https://github.com/Unleash/unleash/releases/tag/v8.4.0)
* [Unleash `CLA.md`](https://github.com/Unleash/unleash/blob/main/CLA.md)

---

## Cross-References

* [OpenFeature flagd Dossier](../flagd/README.md)
* [Flipt Dossier](../flipt/README.md)
* [GrowthBook Dossier](../growthbook/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
