# Cube

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [cube-js/cube](https://github.com/cube-js/cube) *(`cube.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** default with selected packages **`MIT`** (`LICENSE`; GitHub API returns `NOASSERTION` due to 4-line summary)
* **Language / Stack:** **Rust** + **TypeScript** semantic layer for AI, BI, and embedded analytics (`rust/`, `packages/`, `examples/`, `docs-mintlify/`, `lerna.json`, `package.json`, `yarn.lock`, `.claude/`, `.cursor/`, `CLAUDE.md`, `DCO.md`, `DEPRECATION.md`, `SECURITY.md`, `install-cli.sh`, `.oxlintrc.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cube** (`cube-js/cube`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cube-js/cube` | SPDX `NOASSERTION` | release `v1.8.47` | stars `21,790` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Cube CLI (`install-cli.sh`, `install-cli.ps1`) and workspace scripts (`lerna.json`, `package.json`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Semantic server and Cube Store runtime. |
| **IDE** | Partial | Ships `.claude/`, `.cursor/`, `CLAUDE.md`, and TypeScript schema definitions (`packages/`). |
| **Web** | Full | Developer playground and REST/GraphQL/SQL semantic APIs (`examples/`, `docs-mintlify/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `cube-js/cube.js` redirects on GitHub to `cube-js/cube`.
* **Verified repository scale:** `21,790` stars, `2,271` forks, and `1,587` open issues on `cube-js/cube`.
* **License nuance:** GitHub API returns `NOASSERTION`, yet root `LICENSE` explicitly grants `Apache-2.0` default with selected `MIT` packages.
* **LTS maintenance line:** `v1.6.80` LTS (`2026-12-23`) ships alongside `v1.8.47` (`2026-12-23`) and `v1.8.46` (`2026-12-21`).

---

## Core Concepts and Technical Mechanisms

* **Rust Cube Store engine (`rust/`):** Accelerates pre-aggregations and serves distributed SQL cache queries in native Rust.
* **TypeScript semantic layer (`packages/`):** Exposes REST, GraphQL, and SQL APIs backed by unified metric and dimension definitions.
* **Pinot, Dremio & JDBC SQLi (`GHSA-q3h3-j3ww-q67p`, `2026-12-23`):** High advisory disclosed SQL injection across Pinot, Dremio, and JDBC drivers via crafted requests.
* **Athena SQLi (`GHSA-2292-gf72-4xc6`, `2026-12-23`):** High advisory disclosed SQL injection inside the Athena driver.
* **Remote code execution (`GHSA-q52x-4825-g48q`, `2026-12-18`):** High advisory disclosed RCE via a specially crafted request.
* **GraphQL cache poisoning (`GHSA-xm7g-v6qf-7j45`, `2026-12-18`):** Low advisory disclosed GraphQL query conversion cache poisoning.
* **WebSocket DoS (`GHSA-p6ff-53r8-cwxp`, `2026-12-18`):** Medium advisory disclosed denial of service via crafted WebSocket messages.
* **Agent & editor files (`.claude/`, `.cursor/`, `CLAUDE.md`):** Documents AI coding conventions inside the monorepo.
* **Monorepo & lint setup (`lerna.json`, `yarn.lock`, `.oxlintrc.json`, `rollup.config.mjs`):** Coordinates multi-package JS/TS and Rust releases.
* **Governance & docs (`DCO.md`, `DEPRECATION.md`, `SECURITY.md`, `docs-mintlify/`):** Aligns DCO contribution policy and deprecation schedules.
* **Why Sharbh uses it as Interop:** Sharbh pins `v1.8.47+` (or `v1.6.80` LTS+), consumes Cube semantic SQL/REST/GraphQL read-only via `srx-mcp` and `srx-policy`, keeps read-only warehouse creds inside `srx-vault`, and audits `rust/` Cube Store ports (`srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-mcp"] --> API["Cube SQL / REST / GraphQL"]
    API --> Pkg["packages/ Semantic Layer (TS)"]
    Pkg --> Store["rust/ Cube Store Cache"]
    Pkg --> WH["Pinot / Athena / JDBC Sources"]
    Vault["srx-vault Read-Only Creds"] --> WH
```

---

## Release Notes and Feature Evolution

* **`v1.8.47` (`2026-12-23`, pushed `2026-12-25`, `21,790` stars, `Apache-2.0 / MIT`):** Latest release addressing December `2026` driver SQLi advisories.
* **`v1.6.80` LTS (`2026-12-23`):** Parallel LTS security release for conservative production estates.
* **`v1.8.46` (`2026-12-21`):** Preceded `v1.8.47` following the `2026-12-18` RCE, cache-poisoning, and WebSocket DoS disclosures.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `lerna.json`, `package.json`, `yarn.lock`, `tsconfig.json`, `.nvmrc`, and `.oxlintrc.json`.
* **Runtime boundary:** Bind Cube Store (`rust/`) ports privately; keep database credentials inside `srx-vault` and restrict tenant security contexts.
* **Installers:** Prefer pinned container/package versions over running `install-cli.sh` or `install-cli.ps1` blindly.
* **Keybindings:** Browser playground navigation only.

---

## Developer Workflow Analysis

1. **Pin patched version:** Require `v1.8.47+` or `v1.6.80` LTS+ inside `srx-verify` to remediate December `2026` advisories.
2. **Scope warehouse creds:** Attach read-only warehouse roles from `srx-vault` to every Cube driver.
3. **Restrict Cube Store ports:** Keep internal `rust/` Cube Store endpoints off public networks.
4. **Consume semantic APIs:** Query REST, GraphQL, or SQL read-only via `srx-mcp` and `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,790` stars, `2,271` forks, and `1,587` open issues on `cube-js/cube` (`Apache-2.0 / MIT`).
* **Pre-aggregation query latency and Cube Store RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-q3h3-j3ww-q67p` (High, `2026-12-23`, no CVE):** SQL injection in Pinot, Dremio, and JDBC drivers via a crafted request.
* **`GHSA-2292-gf72-4xc6` (High, `2026-12-23`, no CVE):** SQL injection in the Athena driver via a crafted request.
* **`GHSA-q52x-4825-g48q` (High, `2026-12-18`, no CVE):** Remote code execution via a crafted request.
* **`GHSA-xm7g-v6qf-7j45` (Low, `2026-12-18`, no CVE):** GraphQL query conversion cache poisoning.
* **`GHSA-p6ff-53r8-cwxp` (Medium, `2026-12-18`, no CVE):** Denial of service via a crafted WebSocket message.
* **User pain points:** Burst of five `2026-12` advisories spanning RCE and driver SQLi, large `1,587` open-issue backlog, and complex multi-driver configuration.

---

## Architectural Trade-offs and Limitations

* **Rust-accelerated semantic layer vs. multi-driver SQLi surface:** Combining `packages/` semantic modeling with `rust/` Cube Store delivers fast AI/BI metrics, yet broad driver adapters expanded critical SQLi and RCE exposure in December `2026`.
* **External semantic layer:** Sharbh keeps Cube strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0 / MIT` license (`21,790` stars, `v1.8.47`) with Rust `Cube Store`. | Five `2026-12` advisories including RCE and multi-driver SQL injection. |
| Unified REST, GraphQL, and SQL semantic APIs plus active LTS line (`v1.6.80`). | Large `1,587` open-issue backlog and complex multi-service operations. |

| Opportunities | Threats |
| :--- | :--- |
| Semantic metric contracts feed clean context to Sharbh agents via `srx-mcp`. | Warehouse-native semantic layers erode standalone server adoption. |
| `DCO.md` and `Apache-2.0` default align well with enterprise governance. | Burst of December `2026` CVEs/GHSAs slows security sign-off. |

* **Strategic takeaway:** Keep Cube as a pinned `v1.8.47+` (or `v1.6.80` LTS+) `Interop` semantic layer queried read-only via `srx-mcp`, backed by read-only `srx-vault` warehouse credentials.

---

## Competitive Positioning and TCO

| Dimension | Cube (`v1.8.47`) | Lightdash (`3.554.0`) | Evidence (`3.0.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0 / MIT` | `MIT` + source-available `ee/` | `MIT` | Clean-room `Apache-2.0` core |
| Primary focus | Semantic layer + Cube Store | Agentic BI web platform | BI as code (SQL + MD) | Multi-surface Rust ADE |
| Runtime | Rust + TypeScript | TypeScript | TypeScript + SQL | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS (`ee/` paid) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Cube API instances, Cube Store workers, caching storage, and optional Cube Cloud subscriptions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants governed metric definitions shared across AI agents, BI dashboards, and embedded apps.
* **Analytics developer:** Wants unified REST, GraphQL, and SQL endpoints accelerated by `rust/` Cube Store.
* **Security operator:** Wants patched SQL drivers (`>= v1.8.47`), private Cube Store ports, and read-only warehouse roles.
* **Switching costs and lock-in:** Low for raw warehouse SQL; moderate to high for custom cube schemas, pre-aggregation definitions, and multi-tenant security contexts.

---

## STRIDE Threat Model

| Category | Risk in Cube (`v1.8.47`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak JWT/security-context enforcement | Bind auth strictly; broker creds via `srx-vault` |
| **Tampering** | Driver SQLi (`GHSA-q3h3-j3ww-q67p`, `GHSA-2292-gf72-4xc6`) | Pin `v1.8.47+` / `v1.6.80+`; bind read-only DB roles |
| **Repudiation** | Unlogged semantic queries from agents | Audit queries inside `srx-telemetry` |
| **Information Disclosure** | GraphQL cache poisoning (`GHSA-xm7g-v6qf-7j45`) | Isolate cache per tenant; verify security context |
| **Denial of Service** | WebSocket message DoS (`GHSA-p6ff-53r8-cwxp`) | Disable unused WebSockets; rate-limit API proxy |
| **Elevation of Privilege** | Crafted-request RCE (`GHSA-q52x-4825-g48q`) | Pin patched release; isolate Cube containers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Driver SQLi (Pinot/Dremio/JDBC/Athena) | High | Medium | Cross-tenant read/query abuse | Version check (`< v1.8.47`) | Upgrade to `v1.8.47+` or `v1.6.80+` |
| Crafted-request RCE (`GHSA-q52x-4825-g48q`) | Critical | Low | API host compromise | Advisory scan | Patch immediately; rotate secrets |
| WebSocket DoS (`GHSA-p6ff-53r8-cwxp`) | Medium | Medium | Semantic API outage | Error/latency alert | Disable WS if unused; rate-limit ingress |
| Exposed internal Cube Store port | High | Low | Cache tampering or leak | Network port scan | Bind `rust/` store to private subnet |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data-engineering and AI product teams serving consistent metrics across BI and agent apps. |
| **Positioning & Messaging** | Markets "open-source semantic layer for AI, BI and embedded analytics" (`cube.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `cube-js/cube` (`21,790` stars), npm/Docker, and Cube Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0 / MIT` OSS (`$0`); Cube Cloud commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-hosted semantic API and Cube Store performance drive conversion to managed Cube Cloud. |
| **Ecosystem, Partnerships & Moats** | Large star base (`21,790`), `rust/` pre-aggregation engine, and multi-API surface. |
| **Retention, Expansion & Risks** | Metric definitions retain orgs; `2026-12` advisories and warehouse-native layers pressure wins. |

### Sharbh Counter-GTM Playbook

* **Zero driver SQLi exposure:** Keep `srx-mcp` connectors strictly parameterized and read-only (`ADR-0008`).
* **Advisory version gating:** Flag Cube instances below `v1.8.47` / `v1.6.80` automatically inside `srx-verify`.
* **Light local daemon:** Leave distributed semantic layers and Cube Store clusters outside `srxd`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cube Effective Today

* Combines a permissive `Apache-2.0 / MIT` license (`21,790` stars, `v1.8.47`), Rust-accelerated `Cube Store`, and REST/GraphQL/SQL semantic APIs.

### 2. How Sharbh Outperforms or Uses It

* **Gated semantic interop:** Queries Cube read-only via `srx-mcp` and `srx-policy` with warehouse credentials brokered by `srx-vault` (`ADR-0008`).
* **Automated patch checks:** Verifies `>= v1.8.47` (or `v1.6.80` LTS) and private `rust/` store ports in `srx-verify`.
* **Pure-Rust local core:** Keeps `srxd` lightweight without embedding Node/TypeScript semantic servers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* String-interpolated SQL driver adapters vulnerable to injection (`GHSA-q3h3-j3ww-q67p`, `GHSA-2292-gf72-4xc6`).
* Request handling paths vulnerable to RCE or WebSocket DoS (`GHSA-q52x-4825-g48q`, `GHSA-p6ff-53r8-cwxp`).
* Shared GraphQL conversion caches leaking across security contexts (`GHSA-xm7g-v6qf-7j45`).

---

## Primary Sources

* [cube-js/cube Repository (Apache-2.0 / MIT)](https://github.com/cube-js/cube)
* [Cube Official Site](https://cube.dev)
* [Cube `v1.8.47` Release Notes](https://github.com/cube-js/cube/releases/tag/v1.8.47)
* [Cube Root `LICENSE`](https://github.com/cube-js/cube/blob/master/LICENSE)
* [GHSA-q3h3-j3ww-q67p (Pinot/Dremio/JDBC SQLi)](https://github.com/cube-js/cube/security/advisories/GHSA-q3h3-j3ww-q67p)
* [GHSA-2292-gf72-4xc6 (Athena Driver SQLi)](https://github.com/cube-js/cube/security/advisories/GHSA-2292-gf72-4xc6)
* [GHSA-q52x-4825-g48q (Remote Code Execution)](https://github.com/cube-js/cube/security/advisories/GHSA-q52x-4825-g48q)
* [GHSA-xm7g-v6qf-7j45 (GraphQL Cache Poisoning)](https://github.com/cube-js/cube/security/advisories/GHSA-xm7g-v6qf-7j45)
* [GHSA-p6ff-53r8-cwxp (WebSocket DoS)](https://github.com/cube-js/cube/security/advisories/GHSA-p6ff-53r8-cwxp)

---

## Cross-References

* [Lightdash Dossier](../lightdash/README.md)
* [Evidence Dossier](../evidence/README.md)
* [Apache Pinot Dossier](../pinot/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
