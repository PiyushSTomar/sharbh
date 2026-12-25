# Evidence

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [evidence-dev/evidence](https://github.com/evidence-dev/evidence) *(`evidence.dev`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **TypeScript** BI-as-code framework (`cli/`, `core/`, `docs/`, `patches/`, `package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `vitest.config.ts`, `.npmrc`, `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Evidence** (`evidence-dev/evidence`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `evidence-dev/evidence` | SPDX `MIT` | release `@evidence-dev/evidence@40.1.8` | stars `7,226` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cli/` builds, previews, and exports static SQL + Markdown analytics sites. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-rendered static BI application. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, and Markdown + SQL code-first authoring. |
| **Web** | Full | Compiles interactive charts, tables, and DuckDB-WASM client queries (`core/`). |
| **Mobile** | Partial | Responsive static HTML dashboards work in mobile browsers. |
| **Tablet** | Partial | Responsive browser viewing across tablet viewports. |
| **TV** | Partial | Static generated dashboards suit wallboard displays cleanly. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,226` stars, `476` forks, and `64` open issues on `evidence-dev/evidence`.
* **Monorepo package releases:** Ships scoped npm releases such as `@evidence-dev/universal-sql@3.0.1`, `@evidence-dev/trino@1.0.11`, and `@evidence-dev/tailwind@3.1.4` (`2026-02-06`; repo pushed `2026-12-24`).
* **Static data-leak trap:** Build-time SQL embeds Parquet/Arrow data directly into generated static bundles; private warehouse tables become readable by anyone accessing the hosted site.
* **Agent instructions:** Root ships `AGENTS.md` and `CLAUDE.md` alongside `pnpm-lock.yaml`.

---

## Core Concepts and Technical Mechanisms

* **BI-as-code core (`core/`):** Compiles Markdown documents with embedded SQL queries into fast interactive web reports.
* **Universal SQL engine (`@evidence-dev/universal-sql@3.0.1`):** Runs client-side analytical queries in browser memory over pre-built static Parquet assets.
* **Build CLI (`cli/`):** Executes source connectors at build time, materializes snapshots, and bundles static site artifacts.
* **Connector packages (`@evidence-dev/trino@1.0.11`):** Links SQL warehouses and Trino endpoints during report generation.
* **Static bundle exposure risk:** Exporting unredacted warehouse rows into public static sites leaks private data to any browser client.
* **Tailwind styling (`@evidence-dev/tailwind@3.1.4`):** Provides consistent responsive chart and report layouts.
* **Workspace management (`package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, `.npmrc`):** Pins JS/TS dependencies deterministically.
* **Patches directory (`patches/`):** Tracks local upstream package fixes applied during `pnpm` installs.
* **Testing harness (`vitest.config.ts`):** Runs unit and rendering checks across Evidence packages.
* **Agent & contributor docs (`AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `docs/`):** Guides human and AI contributors editing reports.
* **Why Sharbh uses it as Interop:** Sharbh runs Evidence BI-as-code builds inside `srx-sandbox` using read-only warehouse credentials from `srx-vault`, scanning generated static bundles inside `srx-verify` so private tables are never published unintentionally (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["SQL + Markdown Reports (Git)"] --> Build["cli/ Build (srx-sandbox)"]
    Vault["srx-vault Read-Only Creds"] --> Build
    Build --> WH["External Warehouse / Trino"]
    Build --> Static["Static HTML + Parquet Bundle"]
    Static --> Scan["srx-verify Leak Scan"]
```

---

## Release Notes and Feature Evolution

* **`@evidence-dev/universal-sql@3.0.1` (`2026-02-06`, pushed `2026-12-24`, `7,226` stars, `MIT`):** Latest scoped package release alongside `@evidence-dev/trino@1.0.11` and `@evidence-dev/tailwind@3.1.4`.
* **Active main branch:** Commits continue through `2026-12-24` with a compact `64` open-issue backlog.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.npmrc`, and `vitest.config.ts`.
* **Trust scope:** Enforce strictly read-only warehouse roles during build-time extraction and never deploy sensitive Parquet bundles to public CDNs.
* **Keybindings:** None; Markdown/SQL files edited inside any IDE or Sharbh editor.

---

## Developer Workflow Analysis

1. **Author report:** Write Markdown pages and SQL queries in Git-tracked files (`srx-vcs`).
2. **Build inside sandbox:** Run `cli/` generation inside `srx-sandbox` with read-only warehouse credentials from `srx-vault`.
3. **Scan static output:** Inspect embedded Parquet/JS bundles via `srx-verify` before publishing to catch PII or private rows.
4. **Serve privately:** Host compiled static reports behind SSO/private ACLs rather than open buckets (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,226` stars, `476` forks, and `64` open issues on `evidence-dev/evidence` (`MIT`).
* **Build duration, bundle size, and browser WASM RAM:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on the `evidence-dev/evidence` GitHub repository endpoint as of `2026-12-26`.
* **Static data embedding leak:** Pre-materialized Parquet/SQL outputs inside static bundles expose every queried row to anyone who can download the site assets.
* **`pnpm` dependency supply-chain surface:** JavaScript build toolchains pull large transitive npm trees that require lockfile review.
* **User pain points:** Build-time snapshot freshness lags real-time OLAP, large datasets bloat client WASM downloads, and lack of native row-level security inside pure static builds.

---

## Architectural Trade-offs and Limitations

* **Git-native `MIT` static BI vs. bundle size & RLS:** Precomputing SQL into static sites eliminates always-on BI servers and `ee/` licensing, yet breaks real-time freshness and embeds raw query results in client artifacts.
* **External static BI tool:** Sharbh keeps Evidence strictly outside `srxd` as an `Interop` build target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `MIT` license (`7,226` stars, `64` open issues) with pure Git/SQL/Markdown DX. | Static Parquet bundling lacks built-in row-level security and leaks queried rows if public. |
| Zero always-on BI server needed; works cleanly with `Trino` and static hosting. | Heavy npm/`pnpm` build graph and slow client downloads for large datasets. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs naturally with `srx-vcs` code review and `srx-verify` bundle leak scans. | `Apache Superset` and `Redash` serve live ad-hoc SQL with dynamic auth. |
| `AGENTS.md` / `CLAUDE.md` support agent-authored analytics reports. | Public static deploys risk accidental PII exposure without strict ACL gating. |

* **Strategic takeaway:** Use Evidence (`MIT`) over `Disqualified` `Lightdash` for code-reviewed static BI reports, built inside `srx-sandbox` and scanned by `srx-verify` before private hosting.

---

## Competitive Positioning and TCO

| Dimension | Evidence (`3.0.1`) | Lightdash (`3.554.0`) | Cube (`v1.8.47`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` | `MIT` + source-available `ee/` | `Apache-2.0 / MIT` | Clean-room `Apache-2.0` core |
| Primary focus | Static BI as code (SQL + MD) | Agentic dbt-first BI | Semantic layer + Cube Store | Multi-surface Rust ADE |
| Runtime | TypeScript + static WASM | TypeScript server | Rust + TypeScript | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` CE / paid `ee/` | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; static hosting is inexpensive, shifting costs toward CI build compute, warehouse extraction scans, and SSO proxy hosting.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Analytics engineer:** Wants Git-reviewed Markdown + SQL reports with clean pull-request diffs.
* **Frontend developer:** Wants fast static analytics dashboards without running Flask or Java BI servers.
* **Security operator:** Wants build-time read-only credentials and leak checks preventing PII inside public bundles.
* **Switching costs and lock-in:** Very low; reports stay plain SQL and Markdown files in Git.

---

## STRIDE Threat Model

| Category | Risk in Evidence (`3.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Warehouse creds hardcoded in source config | Inject read-only creds via `srx-vault` |
| **Tampering** | Compromised transitive npm dependency | Enforce `pnpm-lock.yaml` + build in `srx-sandbox` |
| **Repudiation** | Unrecorded static report publishes | Audit deploys inside `srx-telemetry` |
| **Information Disclosure** | Static Parquet bundle leaks private PII | Scan outputs in `srx-verify`; host behind SSO |
| **Denial of Service** | Oversized Parquet downloads stall browsers | Cap query row limits and paginate sources |
| **Elevation of Privilege** | Build script reads ambient host env secrets | Strip unrelated env vars inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Private PII embedded in public static bundle | Critical | Medium | Full dataset disclosure | `srx-verify` output scan | Takedown bundle; put site behind SSO |
| Stale build-time metrics look current | Medium | High | Misleading analytics decision | Timestamp badge check | Schedule frequent CI rebuilds |
| Oversized Parquet crashes browser tab | Medium | Medium | Broken dashboard view | Bundle-size budget check | Pre-aggregate SQL before export |
| Transitive npm build compromise | High | Low | Build-host secret leak | Lockfile & sandbox audit | Build in `srx-sandbox`; rotate creds |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineers and product teams preferring code-first Markdown/SQL reporting over drag-and-drop BI. |
| **Positioning & Messaging** | Markets "Business intelligence as code: build fast, interactive data visualizations in SQL and markdown" (`evidence.dev`). |
| **Distribution & Acquisition Channels** | Distributed via npm, `evidence-dev/evidence` (`7,226` stars), Git templates, and Evidence Cloud. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS (`$0`); Evidence Cloud commercial pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Zero-server Git quickstarts pull teams into private managed hosting and auth tiers. |
| **Ecosystem, Partnerships & Moats** | Clean `MIT` license, low issue backlog (`64`), and developer-loved Markdown + SQL DX. |
| **Retention, Expansion & Risks** | Git-native reports retain devs; real-time/RLS enterprise BI needs push teams to `Superset`. |

### Sharbh Counter-GTM Playbook

* **Zero accidental public bundles:** Gate static analytics outputs with `srx-verify` PII scans before deploy (`ADR-0008`).
* **Pure-Rust workspace tools:** Keep `srxd` free of Node/npm runtime requirements.
* **Vaulted read-only extraction:** Inject build-time SQL credentials via `srx-vault` only.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Evidence Effective Today

* Offers a clean `MIT` BI-as-code workflow (`7,226` stars, `64` open issues) combining SQL, Markdown, Git PR reviews, and zero always-on BI servers.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed static builds:** Runs Evidence builds inside `srx-sandbox` with read-only `srx-vault` credentials and `srx-verify` output leak checks (`ADR-0008`).
* **Permissive BI option:** Preferred over `Disqualified` `Lightdash` (`ee/LICENSE`) for code-first reporting.
* **No Node runtime in `srxd`:** Keeps Sharbh's desktop/CLI core pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Publishing raw query outputs inside unauthenticated static web bundles.
* Pulling heavy transitive npm/`pnpm` toolchains into local ADE binaries.
* Missing native row-level security for multi-tenant static artifacts.

---

## Primary Sources

* [evidence-dev/evidence Repository (MIT)](https://github.com/evidence-dev/evidence)
* [Evidence Official Site](https://evidence.dev)
* [Evidence `universal-sql@3.0.1` Release](https://github.com/evidence-dev/evidence/releases/tag/%40evidence-dev%2Funiversal-sql%403.0.1)
* [Evidence Root `LICENSE` (`MIT`)](https://github.com/evidence-dev/evidence/blob/main/LICENSE)

---

## Cross-References

* [Lightdash Dossier](../lightdash/README.md)
* [Cube Dossier](../cube/README.md)
* [Apache Trino Dossier](../trino/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
