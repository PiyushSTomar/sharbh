# OpenMetadata

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [open-metadata/OpenMetadata](https://github.com/open-metadata/OpenMetadata) *(`open-metadata.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** + **Python** + **TypeScript** open context and metadata platform (`openmetadata-service/`, `openmetadata-ui/`, `openmetadata-spec/`, `openmetadata-mcp/`, `openmetadata-k8s-operator/`, `openmetadata-sdk/`, `openmetadata-clients/`, `openmetadata-airflow-apis/`, `openmetadata-dist/`, `openmetadata-integration-tests/`, `openmetadata-shaded-deps/`, `openmetadata-ui-core-components/`, `ingestion/`, `common/`, `conf/`, `docker/`, `bootstrap/`, `openspec/`, `specs/`, `THREAT_MODEL.md`, `adr-incident-manager-governance-workflows.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenMetadata** (`open-metadata/OpenMetadata`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-metadata/OpenMetadata` | SPDX `Apache-2.0` | release `2.1.2-release` | stars `16,182` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Python `metadata` ingestion CLI inside `ingestion/` plus server scripts in `bin/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Multi-service server and web application. |
| **IDE** | Partial | Ships `openmetadata-mcp/` for AI assistants and agents plus `.agents/`, `.claude/`, and `AGENTS.md`. |
| **Web** | Full | TypeScript catalog, lineage, profiler, and governance UI (`openmetadata-ui/`, `openmetadata-ui-core-components/`). |
| **Mobile** | None | No native mobile client. |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `16,182` stars, `2,602` forks, and `847` open issues on `open-metadata/OpenMetadata`.
* **Built-in MCP & agent directories:** Repository root ships `openmetadata-mcp/`, `openspec/`, `skills/`, `.agents/`, `.claude/`, `AGENTS.md`, and `CLAUDE.md`.
* **Threat model docs:** Ships `THREAT_MODEL.md`, `INCIDENT_RESPONSE.md`, and `SECURITY.md` at repository root.
* **Airflow & Kubernetes wrappers:** Includes `openmetadata-airflow-apis/` and `openmetadata-k8s-operator/` for scheduled ingestion and cluster lifecycle.

---

## Core Concepts and Technical Mechanisms

* **Unified schema & context layer (`openmetadata-spec/`, `common/`):** Defines JSON Schema contracts for datasets, glossaries, owners, tests, and business semantics shared across Java and Python.
* **Core metadata server (`openmetadata-service/`):** Serves REST APIs, governance workflows, RBAC, and incident-manager logic (`adr-incident-manager-governance-workflows.md`).
* **MCP server (`openmetadata-mcp/`):** Exposes trusted data context to AI assistants and agents over the Model Context Protocol.
* **Ingestion framework (`ingestion/`, `openmetadata-airflow-apis/`):** Runs Python connectors to harvest schemas, usage, profiling stats, and lineage from warehouses and BI tools.
* **Web catalog (`openmetadata-ui/`):** Presents search, lineage graphs, data-quality assertions, and stewardship workflows.
* **Critical & high 2026 advisories:** Five verified GitHub advisories span FreeMarker SSTI RCE (`CVE-2026-22244`), leaky bot JWTs (`CVE-2026-26010`, `CVE-2026-46481`), SAML open redirect (`GHSA-3f34-r7gw-5f28`), and unauthenticated Admin PAT minting (`GHSA-gxpr-mwqj-gjmr`).
* **Heavy Java/Python/UI footprint vs. Rust ADE:** Requires multiple containers and search/database backends, far outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh queries external `openmetadata-mcp/` read-only through `srx-mcp` and `srx-policy` while stripping bot JWTs via `srx-vault` (`srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / AI Agent"] --> MCP["openmetadata-mcp (Read-Only Gate)"]
    MCP --> Svc["openmetadata-service (Java REST)"]
    UI["openmetadata-ui (Web Catalog)"] --> Svc
    Ingest["ingestion / airflow-apis (Python)"] --> Svc
    Svc --> Spec["openmetadata-spec (Schemas)"]
```

---

## Release Notes and Feature Evolution

* **`2.1.2-release` (`2026-12-16`, pushed `2026-12-25`, `16,182` stars, `Apache-2.0`):** Latest patch release in the `2.1.x` line for the open context layer.
* **Recent tags:** `2.0.11-release` (`2026-12-11`) and `1.12.15-release` (`2026-11-25`) maintain parallel release branches.
* **Security hardening cadence:** Patched critical FreeMarker SSTI (`CVE-2026-22244`), bot JWT leaks (`CVE-2026-26010`, `CVE-2026-46481`), SAML redirect leak (`GHSA-3f34-r7gw-5f28`), and Admin PAT minting (`GHSA-gxpr-mwqj-gjmr`) across `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Server YAML templates live in `conf/`, container wiring lives in `docker/`, and Kubernetes manifests use `openmetadata-k8s-operator/`.
* **Schema & SDK layout:** `openmetadata-spec/`, `openmetadata-sdk/`, `openmetadata-clients/`, and `ingestion/` hold typed settings and connector recipes.
* **Security files:** `THREAT_MODEL.md`, `SECURITY.md`, `.snyk`, and `INCIDENT_RESPONSE.md` document trust boundaries and disclosure rules.
* **Keybindings:** Browser navigation shortcuts inside `openmetadata-ui/`.

---

## Developer Workflow Analysis

1. **Bootstrap metadata server:** Deploy `openmetadata-service`, database, search index, and `openmetadata-ui` via `docker/` or `openmetadata-k8s-operator/`.
2. **Run schema ingestion:** Execute Python recipes from `ingestion/` or schedule them via `openmetadata-airflow-apis/`.
3. **Connect agents via MCP:** Bind `openmetadata-mcp/` with scoped read-only tokens and rotate bot JWTs.
4. **Consume from Sharbh:** Route catalog queries through `srx-mcp` and `srx-policy` while keeping credentials inside `srx-vault` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,182` stars, `2,602` forks, and `847` open issues on `open-metadata/OpenMetadata` (`Apache-2.0`).
* **Query latency, ingestion throughput, and idle RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-gxpr-mwqj-gjmr` (High, `2026-09-16`, no CVE):** Unauthenticated Admin PAT minting via self-bot promotion.
* **`GHSA-3f34-r7gw-5f28` (High, `2026-09-16`, no CVE):** Open redirect in SAML login leaks JWT to an external host.
* **`GHSA-9vmh-whc4-7phg` / `CVE-2026-46481` (High, `2026-05-14`):** `TEST_CONNECTION` workflow leaks ingestion-bot JWT and database password to a regular user.
* **`GHSA-pqqf-7hxm-rj5r` / `CVE-2026-26010` (High, `2026-02-11`):** Leaky JWTs expose high-privilege bot users.
* **`GHSA-5f29-2333-h9c7` / `CVE-2026-22244` (Critical, `2026-01-07`):** Server-side template injection in FreeMarker email templates causes RCE.
* **User pain points:** Recurring JWT and bot-privilege leaks in `2026`, complex multi-branch upgrade matrix (`1.12.x`, `2.0.x`, `2.1.x`), and heavy Java/Python operational overhead.

---

## Architectural Trade-offs and Limitations

* **Schema-first context graph vs. auth attack surface:** Rich JSON Schema specs, built-in `openmetadata-mcp/`, and Airflow integration make enterprise cataloging thorough, but bot JWT handling and server-side email templates expanded critical risk in `2026`.
* **External catalog boundary:** Sharbh consumes OpenMetadata strictly as an optional `Interop` context provider.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` platform (`16,182` stars, `2.1.2-release`) with schema-first specs and `openmetadata-mcp/`. | Five high/critical `2026` advisories including RCE (`CVE-2026-22244`) and unauthenticated Admin PAT minting. |
| Ships `THREAT_MODEL.md`, `openmetadata-k8s-operator/`, and broad Python `ingestion/` connectors. | Heavy multi-container Java/Python/UI footprint and `847` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Standardized `openmetadata-mcp/` feeds business semantics directly to Sharbh agents. | Competitors like `DataHub` (`v1.10.0`) ship default-ON `/mcp` and aggressive enterprise adoption. |
| Open `Apache-2.0` governance fits regulated teams avoiding proprietary catalogs. | Repeated auth/JWT CVEs erode security buyer trust without strict hardening. |

* **Strategic takeaway:** Consume OpenMetadata only as a gated, read-only `Interop` MCP target (`srx-mcp` + `srx-policy`), pinning `2.1.2-release+` and isolating bot credentials in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | OpenMetadata (`2.1.2-release`) | DataHub (`v1.10.0`) | Apache Iceberg (`1.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Data catalog & AI context layer | Data catalog & lineage | Open table format | Multi-surface Rust ADE |
| MCP server | `openmetadata-mcp/` | `/mcp` ON default | Via external engines | First-class MCP Apps |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Java service clusters, Python ingestion runners, database/search backends, and security patch cycles.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data platform engineer:** Wants schema-first catalog metadata, automated lineage, and profiler alerts across warehouses.
* **AI context developer:** Wants `openmetadata-mcp/` endpoints that supply verified table semantics to coding agents.
* **Security operator:** Wants strict bot-token isolation, patched FreeMarker/SAML paths, and read-only MCP policies.
* **Switching costs and lock-in:** Low for raw schemas, high for curated glossaries, incident workflows, and `ingestion/` pipelines; repeated `2026` JWT CVEs trigger audits and churn toward stricter alternatives.

---

## STRIDE Threat Model

| Category | Risk in OpenMetadata (`2.1.2-release`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | SAML open redirect leaks JWT (`GHSA-3f34-r7gw-5f28`) | Enforce exact callback allowlists; rotate JWTs |
| **Tampering** | FreeMarker SSTI RCE (`CVE-2026-22244`) | Pin `2.1.2-release+`; sandbox template rendering |
| **Repudiation** | Unaudited bot PAT usage | Log MCP requests inside `srx-telemetry` |
| **Information Disclosure** | `TEST_CONNECTION` leaks bot JWT and DB password (`CVE-2026-46481`) | Strip secrets via `srx-vault`; block raw token logs |
| **Denial of Service** | Unbounded ingestion or REST query load | Rate-limit external MCP and API requests |
| **Elevation of Privilege** | Unauthenticated Admin PAT minting (`GHSA-gxpr-mwqj-gjmr`) | Gate `openmetadata-mcp/` read-only with `srx-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthenticated Admin PAT minting (`GHSA-gxpr-mwqj-gjmr`) | Critical | Medium | Full catalog takeover | Auth audit & version check | Patch to `2.1.2-release+`; revoke PATs |
| FreeMarker SSTI RCE (`CVE-2026-22244`) | Critical | Low | Server host compromise | Advisory version scan | Patch immediately; restrict email templates |
| `TEST_CONNECTION` secret leak (`CVE-2026-46481`) | High | Medium | Bot JWT and DB credential theft | Response/log secret scan | Restrict `TEST_CONNECTION`; rotate secrets |
| Branch drift (`1.12.x` vs. `2.0.x` vs. `2.1.x`) | Medium | Medium | Broken ingestion or UI | Release pin verification | Align server, SDK, and CLI versions |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data-engineering teams, governance leads, and AI platform groups standardizing metadata context. |
| **Positioning & Messaging** | Markets "the Open Context Layer for Data and AI" for humans, assistants, and agents (`open-metadata.org`). |
| **Distribution & Acquisition Channels** | Distributed via `open-metadata/OpenMetadata` (`16,182` stars), Docker/Helm, Airflow plugins, and Collate cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial Collate offering pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Schema-first metadata quickstarts and `openmetadata-mcp/` feed adoption into managed governance tiers. |
| **Ecosystem, Partnerships & Moats** | Broad `ingestion/` connector matrix, JSON Schema standard, and dedicated `openmetadata-k8s-operator/`. |
| **Retention, Expansion & Risks** | Glossary and governance state retain orgs; `2026` auth/RCE CVEs create procurement friction. |

### Sharbh Counter-GTM Playbook

* **Zero bot-JWT sprawl:** Contrast `srx-vault` ephemeral secret brokering against long-lived privileged ingestion-bot JWTs (`CVE-2026-26010`, `CVE-2026-46481`).
* **Policy-gated MCP:** Enforce Cedar read-only policies inside `srx-policy` before any agent queries external metadata catalogs (`ADR-0008`).
* **No template-eval RCE:** Keep Sharbh notifications pure static rendering without FreeMarker-style server-side evaluation.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenMetadata Effective Today

* Combines schema-first `Apache-2.0` metadata contracts (`openmetadata-spec/`), rich Python ingestion, and native `openmetadata-mcp/` integration (`16,182` stars, `2.1.2-release`).

### 2. How Sharbh Outperforms or Uses It

* **Gated MCP interop:** Connects read-only to `openmetadata-mcp/` via `srx-mcp` and `srx-policy` while auditing version pins and secret hygiene in `srx-verify` (`srxd`, `ADR-0008`).
* **Vault-isolated credentials:** Brokers catalog tokens inside `srx-vault` so agent prompts never see ingestion-bot JWTs.
* **Lightweight local index:** Keeps `srx-index` for local code intelligence without deploying Java/Airflow infrastructure.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* High-privilege bot JWTs leaked by test workflows or REST endpoints (`CVE-2026-46481`, `CVE-2026-26010`).
* Self-bot promotion paths permitting unauthenticated Admin PAT minting (`GHSA-gxpr-mwqj-gjmr`).
* Server-side template evaluation in notification pipelines (`CVE-2026-22244`).

---

## Primary Sources

* [open-metadata/OpenMetadata Repository (Apache-2.0)](https://github.com/open-metadata/OpenMetadata)
* [OpenMetadata Official Site](https://open-metadata.org)
* [OpenMetadata `2.1.2-release` Notes](https://github.com/open-metadata/OpenMetadata/releases/tag/2.1.2-release)
* [GHSA-gxpr-mwqj-gjmr (Unauthenticated Admin PAT Minting)](https://github.com/open-metadata/OpenMetadata/security/advisories/GHSA-gxpr-mwqj-gjmr)
* [GHSA-3f34-r7gw-5f28 (SAML Login Open Redirect)](https://github.com/open-metadata/OpenMetadata/security/advisories/GHSA-3f34-r7gw-5f28)
* [GHSA-9vmh-whc4-7phg (`CVE-2026-46481` `TEST_CONNECTION` Leak)](https://github.com/open-metadata/OpenMetadata/security/advisories/GHSA-9vmh-whc4-7phg)
* [GHSA-pqqf-7hxm-rj5r (`CVE-2026-26010` Leaky Bot JWTs)](https://github.com/open-metadata/OpenMetadata/security/advisories/GHSA-pqqf-7hxm-rj5r)
* [GHSA-5f29-2333-h9c7 (`CVE-2026-22244` FreeMarker SSTI RCE)](https://github.com/open-metadata/OpenMetadata/security/advisories/GHSA-5f29-2333-h9c7)

---

## Cross-References

* [DataHub Dossier](../datahub/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
