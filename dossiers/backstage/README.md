# Backstage

* **Category:** Section 16B. Cloud-Native Container, Orchestration & Infrastructure Targets
* **Source / Distribution:** [backstage/backstage](https://github.com/backstage/backstage) *(`backstage.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **TypeScript** internal developer portal framework (`.agents/`, `.changeset/`, `.claude/`, `.devcontainer/`, `.github/`, `.husky/`, `.lighthouseci/`, `.patches/`, `.storybook/`, `.yarn/`, `beps/`, `contrib/`, `docs-ui/`, `docs/`, `microsite/`, `packages/`, `plugins/`, `scripts/`, `workspaces/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Backstage** (`backstage/backstage`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `backstage/backstage` | SPDX `Apache-2.0` | release `v1.58.0` | stars `35,123` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@backstage/cli` scaffolding, build, test, and repo maintenance tooling (`packages/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Web-hosted Node.js/TypeScript portal framework. |
| **IDE** | None | No official IDE extension in core repo. |
| **Web** | Full | Primary React/TypeScript software catalog, TechDocs, and Scaffolder web portal (`packages/`, `plugins/`). |
| **Mobile** | None | No official mobile app. |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `spotify/backstage` redirects on GitHub to `backstage/backstage`.
* **`v1.58.0` breaking backend logging change (`2026-12-15`):** Default backend and dynamic plugin loggers drop direct Winston dependency; `DefaultRootLoggerService` and `DefaultRootAuditorService` replace Winston-named classes (deprecated aliases remain; custom Winston 3 transports still supported).
* **Agent config directories:** Repo root ships `.agents/` and `.claude/` alongside `beps/` (Backstage Enhancement Proposals) and `workspaces/`.
* **Six `2026-11-27` advisories:** Cover Scaffolder `.git` workspace file reads, conditional action authz bypass, Bitbucket encoded path traversal, GitHub App fallback, Azure DevOps branch override, and OIDC case-insensitive redirect matching.

---

## Core Concepts and Technical Mechanisms

* **Modular portal monorepo (`packages/`, `plugins/`, `workspaces/`):** Provides software catalog, Scaffolder templates, TechDocs, auth backends, and plugin SDKs across a Yarn/TypeScript monorepo.
* **Backend logging decoupling (`v1.58.0`):** Introduces `DefaultRootLoggerService` and `DefaultRootAuditorService`, removing direct Winston coupling while keeping deprecated aliases for custom Winston 3 transports.
* **Design governance (`beps/`, `docs-ui/`, `.storybook/`):** Tracks architectural specs in Backstage Enhancement Proposals (`beps/`) and UI components in Storybook.
* **Scaffolder `.git` backend file read (`GHSA-mqjf-2jm2-cfw3`, `2026-11-27`):** Medium advisory lets crafted template content render `.git` structures into task workspaces, causing unconfined backend file reads leaked via task event logs.
* **Scaffolder action authz bypass (`GHSA-pwpw-w423-mv45`, `2026-11-27`):** Medium advisory bypasses conditional action authorization via array-typed action inputs.
* **Bitbucket URL traversal (`GHSA-47r7-q689-8c58`, `2026-11-27`):** Medium advisory redirects credentialed URL-reader requests to arbitrary Bitbucket API endpoints via encoded path traversal.
* **GitHub App fallback scope leak (`GHSA-m4cw-xvcq-f98w`, `2026-11-27`):** Medium advisory in `@backstage/integration` issues tokens from installations outside `allowedInstallationOwners`.
* **Azure DevOps branch override (`GHSA-gvwj-g4r2-8846`, `2026-11-27`):** Low advisory lets crafted Code Search filenames override the configured branch in location URLs.
* **OIDC redirect case bug (`GHSA-jgm7-mr82-hcvj`, `2026-11-27`):** Low advisory matches OIDC redirect URI allowlist paths case-insensitively.
* **Heavy Node.js/TypeScript portal vs. Rust ADE:** Targets enterprise web portals rather than local low-RSS multi-surface Rust development workspaces.
* **Why Sharbh uses it as Interop:** Sharbh consumes external Backstage software catalogs via REST/YAML metadata and audits Scaffolder, URL-reader, and OIDC allowlist posture inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer Browser"] --> Portal["Backstage v1.58.0 (Apache-2.0 TS)"]
    Portal --> Cat["Catalog + TechDocs + Plugins"]
    Portal --> Scaff["Scaffolder Workspaces"]
    Portal --> Int["@backstage/integration URL Readers"]
    Portal --> Srx["Sharbh srx-verify Catalog Interop"]
```

---

## Release Notes and Feature Evolution

* **`v1.58.0` (`2026-12-15`, pushed `2026-12-25`, `35,123` stars, `Apache-2.0`):** Breaking logging update replacing Winston-named defaults with `DefaultRootLoggerService` and `DefaultRootAuditorService` (deprecated aliases kept; custom Winston 3 transports still work).
* **Next prerelease:** `v1.59.0-next.0` (`2026-12-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `beps/`, `contrib/`, `docs-ui/`, `docs/`, `microsite/`, `packages/`, `plugins/`, `scripts/`, `workspaces/`.
* **Configuration surface:** `app-config.yaml` / `app-config.production.yaml`, `catalog-info.yaml` entity descriptors, `allowedInstallationOwners`, OIDC redirect allowlists, and Scaffolder template permissions.
* **Keybindings:** Browser UI search and navigation shortcuts.

---

## Developer Workflow Analysis

1. **Upgrade to `v1.58.0+` and migrate logger imports:** Adopt `DefaultRootLoggerService` and patch all six `2026-11-27` advisories.
2. **Sandbox Scaffolder template inputs:** Reject `.git` file generation and array-type policy bypasses (`GHSA-mqjf-2jm2-cfw3`, `GHSA-pwpw-w423-mv45`).
3. **Validate URL-reader paths strictly:** Canonicalize encoded traversals (`GHSA-47r7-q689-8c58`) and lock `allowedInstallationOwners` (`GHSA-m4cw-xvcq-f98w`).
4. **Consume `catalog-info.yaml` read-only from Sharbh:** Keep Node.js portal servers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `35,123` stars on `backstage/backstage` (`Apache-2.0`), latest stable release `v1.58.0`.
* **Portal build time and Node.js backend RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-mqjf-2jm2-cfw3` (Medium, `2026-11-27`):** Crafted Scaffolder template renders `.git` structures driving unconfined backend file reads into task logs.
* **`GHSA-pwpw-w423-mv45` (Medium, `2026-11-27`):** Scaffolder conditional action authorization bypass via array-typed inputs.
* **`GHSA-47r7-q689-8c58` (Medium, `2026-11-27`):** Encoded traversal in Bitbucket location URL redirects credentialed lookups to arbitrary API endpoints.
* **`GHSA-m4cw-xvcq-f98w` (Medium, `2026-11-27`):** GitHub App public-access fallback issues tokens outside `allowedInstallationOwners`.
* **`GHSA-gvwj-g4r2-8846` (Low, `2026-11-27`):** Azure DevOps catalog provider URL lets crafted filenames override configured branch.
* **`GHSA-jgm7-mr82-hcvj` (Low, `2026-11-27`):** Case-insensitive OIDC redirect URI allowlist matching.
* **User pain points:** Heavy TypeScript/Yarn upgrade fatigue across `packages/` and `plugins/`, steep initial portal engineering cost, and recurring Scaffolder/URL-reader security fixes.

---

## Architectural Trade-offs and Limitations

* **Extensible portal framework vs. maintenance cost:** Offering a customizable React/Node framework lets enterprises build bespoke IDPs, yet demands dedicated platform teams to maintain Yarn upgrades, custom plugins, and breaking changes like `v1.58.0` logging.
* **External portal boundary:** Sharbh never embeds Backstage or Node.js web portals inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant CNCF `Apache-2.0` IDP framework (`35,123` stars, `v1.58.0`) with broad plugin ecosystem and `beps/`. | Six `2026-11-27` advisories across Scaffolder, URL readers, GitHub App fallback, and OIDC allowlists. |
| Flexible `catalog-info.yaml` schema and decoupled `DefaultRootLoggerService` (`v1.58.0`). | High TypeScript/Yarn maintenance cost and Node.js backend footprint. |

| Opportunities | Threats |
| :--- | :--- |
| Sharbh can ingest `catalog-info.yaml` metadata cleanly without adopting Node.js portals. | Turnkey SaaS IDPs and lighter developer portals compete on lower platform-team cost. |
| Clear `beps/` governance sustains strong enterprise contributor momentum. | Upgrade fatigue pushes smaller orgs to static docs or Git-native catalogs. |

* **Strategic takeaway:** Model Backstage as an external `Apache-2.0` `Interop` IDP, consuming `catalog-info.yaml` read-only and mirroring its `2026-11-27` Scaffolder and URL-reader security lessons in `srx-policy`.

---

## Competitive Positioning and TCO

| Dimension | Backstage (`v1.58.0`) | Gitea (`v28.5.0`) | Woodpecker CI (`v3.21.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | Internal developer portal | Self-hosted Git forge | Container CI engine | Multi-surface Rust ADE |
| Runtime | TypeScript / Node.js | Go single binary | Go server + agents | Pure Rust |
| Pricing / cost | `$0` OSS / high eng cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; enterprise teams typically invest substantial ongoing engineering headcount to upgrade, customize, and secure plugins.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineering team:** Wants one extensible `Apache-2.0` portal unifying service catalogs, TechDocs, and scaffolding templates.
* **Enterprise architect:** Wants standardized `catalog-info.yaml` ownership metadata across hundreds of repositories.
* **Security engineer:** Wants hardened Scaffolder workspaces (`GHSA-mqjf-2jm2-cfw3`), strict URL canonicalization, and exact OIDC redirect matching.
* **Switching costs and lock-in:** Low for `catalog-info.yaml` metadata files, very high for custom React/Node plugins and internal Scaffolder templates; upgrade friction drives churn toward managed IDPs at smaller firms.

---

## STRIDE Threat Model

| Category | Risk in Backstage (`v1.58.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Case-insensitive OIDC redirect match | Enforce exact case-sensitive URI checks |
| **Tampering** | Crafted `.git` in template workspace | Reject `.git` writes inside template sandboxes |
| **Repudiation** | Legacy logger coupling breaks audits | Emit structured `srx-telemetry` audit events |
| **Information Disclosure** | Unconfined backend file read / URL path | Canonicalize encoded paths; drop creds on drift |
| **Denial of Service** | Unbounded plugin/Yarn build footprint | Keep Node.js portals out of `srxd` |
| **Elevation of Privilege** | Array-type action authz / App fallback | Fail closed on unexpected input types & owners |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Scaffolder `.git` file read (`GHSA-mqjf-2jm2-cfw3`) | Medium | Low | Backend secret disclosure | Template lint/scan | Patch past `2026-11-27`; scrub task logs |
| Action authz array bypass (`GHSA-pwpw-w423-mv45`) | Medium | Low | Unauthorized template run | Input-type policy test | Upgrade; enforce strict schema typing |
| Bitbucket encoded path traversal | Medium | Low | Credentialed API SSRF | URL canonicalize test | Patch URL readers; reject `%2f`/`..` |
| `v1.58.0` logger breaking upgrade | Low | High | Build/runtime failure | CI plugin check | Migrate to `DefaultRootLoggerService` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Mid-to-large enterprises and platform teams standardizing microservice ownership and golden paths. |
| **Positioning & Messaging** | Markets "an open platform for building developer portals" (`backstage.io`, `v1.58.0`). |
| **Distribution & Acquisition Channels** | Distributed via `backstage/backstage` (`35,123` stars), CNCF Graduated status, npm/Yarn packages, and Spotify brand. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); ecosystem vendors sell hosted Backstage and plugins (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Bottom-up platform team POCs grow into company-wide portals with commercial plugin add-ons. |
| **Ecosystem, Partnerships & Moats** | Massive `35,123`-star community, CNCF Graduated status, and de-facto `catalog-info.yaml` format. |
| **Retention, Expansion & Risks** | Custom plugins anchor enterprises; upgrade overhead creates demand for turnkey SaaS IDPs. |

### Sharbh Counter-GTM Playbook

* **Read `catalog-info.yaml` natively:** Interoperate with Backstage's open entity metadata inside `srx-index` without requiring a Node.js portal (`ADR-0008`).
* **Strict typed policy inputs:** Mirror `GHSA-pwpw-w423-mv45` by rejecting array-typed or untyped bypasses inside `srx-policy`.
* **Exact URL and `.git` guards:** Block encoded path traversals and refuse `.git` writes inside untrusted template renderers (`GHSA-47r7-q689-8c58`, `GHSA-mqjf-2jm2-cfw3`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Backstage Effective Today

* Sets the `Apache-2.0` internal developer portal standard (`35,123` stars, `v1.58.0`) with a massive plugin catalog, TechDocs, Scaffolder, and `catalog-info.yaml`.

### 2. How Sharbh Outperforms or Uses It

* **Zero-Node.js catalog interop:** Parses external `catalog-info.yaml` descriptors read-only and verifies Scaffolder/OIDC posture inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Strict template sandboxing:** Blocks `.git` file injection and backend file reads during code generation.
* **Typed low-RSS workspace:** Delivers local developer navigation in pure Rust without heavy Yarn monorepos.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting template engines emit `.git` metadata that triggers unconfined host file reads (`GHSA-mqjf-2jm2-cfw3`).
* Evaluating authorization policies loosely enough for array-typed inputs to bypass checks (`GHSA-pwpw-w423-mv45`).
* Matching OIDC redirect allowlists case-insensitively (`GHSA-jgm7-mr82-hcvj`).

---

## Primary Sources

* [backstage/backstage Repository (Apache-2.0)](https://github.com/backstage/backstage)
* [Backstage Official Site](https://backstage.io/)
* [Backstage `v1.58.0` Release Notes](https://github.com/backstage/backstage/releases/tag/v1.58.0)
* [GHSA-mqjf-2jm2-cfw3 (Scaffolder `.git` Backend Read)](https://github.com/backstage/backstage/security/advisories/GHSA-mqjf-2jm2-cfw3)
* [GHSA-pwpw-w423-mv45 (Scaffolder Array Authz Bypass)](https://github.com/backstage/backstage/security/advisories/GHSA-pwpw-w423-mv45)
* [GHSA-47r7-q689-8c58 (Bitbucket Encoded Traversal)](https://github.com/backstage/backstage/security/advisories/GHSA-47r7-q689-8c58)
* [GHSA-m4cw-xvcq-f98w (GitHub App Owner Fallback)](https://github.com/backstage/backstage/security/advisories/GHSA-m4cw-xvcq-f98w)
* [GHSA-gvwj-g4r2-8846 (Azure DevOps Branch Override)](https://github.com/backstage/backstage/security/advisories/GHSA-gvwj-g4r2-8846)
* [GHSA-jgm7-mr82-hcvj (OIDC Case-Insensitive Redirect)](https://github.com/backstage/backstage/security/advisories/GHSA-jgm7-mr82-hcvj)

---

## Cross-References

* [Gitea Dossier](../gitea/README.md)
* [Woodpecker CI Dossier](../woodpecker/README.md)
* [Rancher Dossier](../rancher/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
