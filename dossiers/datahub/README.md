# DataHub

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [datahub-project/datahub](https://github.com/datahub-project/datahub) *(`datahub.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** + **Java / Gradle** + **React** metadata platform and data catalog (`.agent-skills/`, `.claude/`, `.cursor/`, `.github/`, `buildSrc/`, `contrib/`, `datahub-actions/`, `datahub-agent-context/`, `datahub-frontend/`, `datahub-graphql-core/`, `datahub-kubernetes/`, `datahub-upgrade/`, `datahub-web-react/`, `docker/`, `docs-website/`, `docs/`, `e2e-test/`, `entity-registry/`, `env/`, `gradle/`, `ingestion-scheduler/`, `li-utils/`, `metadata-auth/`, `metadata-dao-impl/`, `metadata-events/`, `metadata-ingestion-modules/`, `metadata-ingestion/`, `metadata-integration/`, `metadata-io/`, `metadata-jobs/`, `metadata-models-custom/`, `metadata-models-validator/`, `metadata-models/`, `metadata-operation-context/`, `metadata-service/`, `metadata-utils/`, `mock-entity-registry/`, `packages/`, `perf-test/`, `python-build/`, `scripts/`, `smoke-test/`, `test-models/`, `vendor/`, `wiring-coverage/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DataHub** (`datahub-project/datahub`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `datahub-project/datahub` | SPDX `Apache-2.0` | release `v1.10.0` | stars `13,152` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `datahub` ingestion and admin CLI (`CLI / Python SDK 1.9.0.3` in `v1.10.0`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Multi-container server and web catalog. |
| **IDE** | Partial | Ships built-in `/mcp` server ON by default in `v1.10.0` (`http://localhost:9002/mcp`) for Claude, ChatGPT, and Cursor. |
| **Web** | Full | React metadata catalog, lineage graph, and governance portal (`datahub-web-react/`, `datahub-frontend/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive web interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `linkedin/datahub` redirects on GitHub to `datahub-project/datahub`.
* **`v1.10.0` default-ON MCP server (`2026-12-11`):** Exposes `/mcp` directly on the UI origin (`http://localhost:9002/mcp` in quickstart), backed by a new `datahub-ai-service` container.
* **Agent directories:** Repo root includes `.agent-skills/`, `.claude/`, `.cursor/`, and `datahub-agent-context/`.
* **Version pairing (`v1.10.0`):** Requires CLI / Python SDK `1.9.0.3` and Helm chart `1.1.16`.

---

## Core Concepts and Technical Mechanisms

* **Event-driven metadata graph (`metadata-events/`, `metadata-service/`, `metadata-io/`):** Tracks datasets, schemas, lineage, ownership, and governance tags across warehouses and streaming platforms.
* **Default-ON MCP server (`v1.10.0`):** Runs a new `datahub-ai-service` container exposing `/mcp` on the UI address (`http://localhost:9002/mcp`) for AI coding/chat clients.
* **Agent context & skills (`datahub-agent-context/`, `.agent-skills/`):** Packages structured metadata context helpers for LLM tool workflows.
* **Ingestion framework (`metadata-ingestion/`, `metadata-ingestion-modules/`, `ingestion-scheduler/`):** Extracts schema and lineage metadata from dozens of external databases and BI tools.
* **GraphQL & React frontend (`datahub-graphql-core/`, `datahub-frontend/`, `datahub-web-react/`):** Serves search, lineage graphs, and governance actions over HTTP.
* **LDAP TLS downgrade MITM (`CVE-2026-25644` / `GHSA-j34h-x7qg-4qw5`, `2026-02-04`):** High advisory exposes LDAP ingestion sources to MITM attacks via TLS downgrade.
* **OIDC cookie deserialization (`CVE-2026-44501` / `GHSA-rjf9-p49v-42c4`, `2026-04-30`):** Medium advisory covers unsafe OIDC `REDIRECT_URL` cookie deserialization.
* **Open redirect fixes (`GHSA-3p57-xxv6-6wqp`, `GHSA-phm8-vwjg-f442`):** Medium `2026-02` and `2026-05` advisories targeting `redirect_uri` and `BasePathRedirectFilter`.
* **Stored XSS (`GHSA-8v62-ch9g-mvw9`, `2025-05-29`):** Low advisory covering stored XSS inside UI v1 sidebar descriptions.
* **Heavy multi-container stack vs. Rust ADE:** Ships dozens of Java/Python/React modules plus `datahub-ai-service`, far outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh connects optionally to external DataHub `/mcp` or GraphQL endpoints as read-only metadata sources, auditing default-ON `/mcp` exposure, TLS downgrade, and redirect hygiene inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    AI["Sharbh / AI MCP Client"] --> MCP["DataHub v1.10.0 /mcp (ON Default)"]
    MCP --> AISvc["datahub-ai-service Container"]
    AISvc --> GMS["metadata-service + GraphQL Core"]
    UI["datahub-web-react Portal"] --> GMS
    Ingest["metadata-ingestion (LDAP / DBs)"] --> GMS
```

---

## Release Notes and Feature Evolution

* **`v1.10.0` (`2026-12-11`, pushed `2026-12-25`, `13,152` stars, `Apache-2.0`):** Ships built-in MCP server ON by default at `/mcp` (`http://localhost:9002/mcp` on quickstart) with new `datahub-ai-service` container. Pairs with CLI/Python SDK `1.9.0.3` and Helm chart `1.1.16`.
* **Preceding tags:** `v1.10.0rc2` (`2026-12-09`), `v1.10.0rc1` (`2026-11-26`), and `v1.9.1`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `datahub-actions/`, `datahub-agent-context/`, `datahub-frontend/`, `datahub-graphql-core/`, `datahub-kubernetes/`, `datahub-web-react/`, `entity-registry/`, `ingestion-scheduler/`, `metadata-auth/`, `metadata-events/`, `metadata-ingestion/`, `metadata-models/`, `metadata-service/`.
* **Configuration surface:** Env vars, Helm chart `1.1.16` `values.yaml`, ingestion YAML recipes, `metadata-auth/` OIDC/LDAP configs, and `/mcp` access controls.
* **Keybindings:** Browser catalog search and lineage navigation shortcuts.

---

## Developer Workflow Analysis

1. **Audit `/mcp` exposure after `v1.10.0` upgrade:** Verify authentication and read/write scopes on the newly default-ON `datahub-ai-service` endpoint.
2. **Disable LDAP TLS downgrade:** Pin fixes for `CVE-2026-25644` and enforce strict LDAPS certificate checks.
3. **Match SDK and Helm versions:** Align CLI/Python SDK `1.9.0.3` and Helm `1.1.16` with `v1.10.0`.
4. **Consume `/mcp` read-only from Sharbh:** Keep multi-container metadata catalogs outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,152` stars on `datahub-project/datahub` (`Apache-2.0`), latest release `v1.10.0`.
* **GraphQL/MCP latency and stack RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2026-25644` / `GHSA-j34h-x7qg-4qw5` (High, `2026-02-04`):** LDAP ingestion source vulnerable to MITM via TLS downgrade.
* **`CVE-2026-44501` / `GHSA-rjf9-p49v-42c4` (Medium, `2026-04-30`):** OIDC `REDIRECT_URL` cookie deserialization vulnerability.
* **`GHSA-3p57-xxv6-6wqp` (Medium, `2026-05-19`):** Open redirect vulnerability (`redirect_uri`).
* **`GHSA-phm8-vwjg-f442` (Medium, `2026-02-20`):** Open redirect vulnerability (`BasePathRedirectFilter`).
* **`GHSA-8v62-ch9g-mvw9` (Low, `2025-05-29`):** Stored XSS in UI v1 sidebar description.
* **User pain points:** Heavy multi-service deployment footprint, breaking upgrades requiring matching SDK/Helm matrices, and new default-ON `/mcp` surface to secure in `v1.10.0`.

---

## Architectural Trade-offs and Limitations

* **Full-featured metadata graph + MCP vs. heavy footprint:** Shipping lineage, GraphQL, React UI, ingestion scheduler, and default-ON `datahub-ai-service` (`/mcp`) makes AI catalog integration turnkey, yet expands the auth/redirect/deserialization attack surface and demands substantial cluster resources.
* **External catalog boundary:** Sharbh consumes DataHub strictly as an external `Interop` MCP/metadata target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` metadata platform (`13,152` stars, `v1.10.0`) with default-ON `/mcp` AI server. | Heavy Java/Python/React multi-container stack and breaking SDK/Helm version matrices. |
| Rich `metadata-ingestion/`, `datahub-agent-context/`, and GraphQL lineage depth. | Five `2025–2026` advisories (LDAP TLS downgrade, OIDC cookie deserialization, open redirects, XSS). |

| Opportunities | Threats |
| :--- | :--- |
| Native `/mcp` endpoint lets Sharbh agents inspect lineage and schemas cleanly. | Lighter catalog tools and built-in warehouse catalogs erode standalone deployment demand. |
| Open `Apache-2.0` governance attracts regulated enterprises needing data lineage. | Default-ON `/mcp` write tools risk overbroad AI exposure if left misconfigured. |

* **Strategic takeaway:** Keep DataHub as an external `Apache-2.0` `Interop` metadata/MCP provider, enforcing read-only `/mcp` scopes, LDAPS integrity, and strict OIDC redirect checks inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | DataHub (`v1.10.0`) | Backstage (`v1.58.0`) | Apache Iceberg (`1.12.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Data catalog + lineage + MCP | Software service IDP | Open table format | Multi-surface Rust ADE |
| AI / MCP native | `/mcp` ON default (`v1.10.0`) | Plugin-based | Via external engines | First-class MCP Apps |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for multi-container hosting (GMS, frontend, `datahub-ai-service`, search, broker, DB) and ongoing upgrade ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data governance lead:** Wants automated column-level lineage, ownership tags, and schema search across warehouses.
* **AI agent builder:** Wants turnkey `/mcp` metadata discovery (`v1.10.0`) feeding schema context to coding agents.
* **Security engineer:** Wants strict OIDC redirect checks, LDAPS enforcement (`CVE-2026-25644`), and gated write tools on `/mcp`.
* **Switching costs and lock-in:** Low for raw source metadata, high for curated glossary tags, ownership graphs, and custom `metadata-ingestion` recipes; multi-service ops weight creates churn toward managed SaaS catalogs.

---

## STRIDE Threat Model

| Category | Risk in DataHub (`v1.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | LDAP TLS downgrade (`CVE-2026-25644`) | Enforce strict LDAPS + cert verification |
| **Tampering** | OIDC cookie deserialization | Keep cookies signed/typed; patch `v1.10.0+` |
| **Repudiation** | Unlogged AI `/mcp` writes | Audit MCP calls in `srx-telemetry` |
| **Information Disclosure** | Unscoped `/mcp` schema exposure | Bind `/mcp` read-only with strict auth |
| **Denial of Service** | Heavy ingestion/GraphQL spikes | Rate-limit GraphQL and ingestion jobs |
| **Elevation of Privilege** | Open redirects + write MCP tools | Restrict redirect allowlists & write scopes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Default-ON `/mcp` unauth/write exposure | High | Medium | Metadata tampering / schema leak | Endpoint auth probe | Gate `/mcp` behind auth; disable writes |
| LDAP TLS downgrade MITM (`CVE-2026-25644`) | High | Low | Credential theft | TLS config scan | Patch past `2026-02-04`; require LDAPS |
| OIDC cookie deserialization | Medium | Low | Session/auth bypass | Version check | Patch past `2026-04-30`; rotate keys |
| SDK/Helm/server version skew | Medium | High | Broken ingestion/UI | Release matrix check | Pin `v1.10.0` + SDK `1.9.0.3` + Helm `1.1.16` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises, data-platform teams, and AI orgs centralizing metadata, lineage, and governance. |
| **Positioning & Messaging** | Markets "the metadata platform for the modern data stack" (`datahub.com`, `v1.10.0`). |
| **Distribution & Acquisition Channels** | Distributed via `datahub-project/datahub` (`13,152` stars), PyPI, Helm, and Acryl Data cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Acryl Data sells managed DataHub Cloud (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Lineage quickstarts and new default-ON `/mcp` server pull teams into managed cloud tiers. |
| **Ecosystem, Partnerships & Moats** | Deep LinkedIn heritage, broad `metadata-ingestion/` connectors, and early default-ON MCP adoption. |
| **Retention, Expansion & Risks** | Curated governance graphs retain orgs; multi-container ops weight drives managed adoption. |

### Sharbh Counter-GTM Playbook

* **Read-only MCP by default:** Contrast Sharbh's fail-closed MCP scoping against enabling read/write `/mcp` tools automatically on upgrade (`v1.10.0`, `srx-policy`, `ADR-0008`).
* **Zero cookie deserialization:** Keep Sharbh auth sessions typed and signed without unsafe object deserializers (`CVE-2026-44501`).
* **Lightweight local index:** Use `srx-index` for local repo context; query DataHub only for enterprise warehouse lineage.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes DataHub Effective Today

* Leads `Apache-2.0` enterprise metadata/lineage (`13,152` stars, `v1.10.0`) and now ships a built-in `/mcp` server (`datahub-ai-service`) ON by default.

### 2. How Sharbh Outperforms or Uses It

* **External MCP consumer:** Connects read-only to `/mcp` when agents need warehouse lineage while auditing auth, LDAPS, and redirect safety inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Fail-closed tool defaults:** Never flips write-capable AI endpoints ON automatically without explicit policy opt-in.
* **Pure-Rust lightweight core:** Avoids deploying multi-container Java/React catalogs for local coding sessions.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling read/write AI `/mcp` surfaces ON by default during minor upgrades (`v1.10.0`).
* Deserializing untrusted HTTP/OIDC cookies or permitting open redirects (`CVE-2026-44501`, `GHSA-3p57-xxv6-6wqp`).
* Allowing LDAP ingestion sources to silently downgrade TLS (`CVE-2026-25644`).

---

## Primary Sources

* [datahub-project/datahub Repository (Apache-2.0)](https://github.com/datahub-project/datahub)
* [DataHub Official Site](https://datahub.com)
* [DataHub `v1.10.0` Release Notes](https://github.com/datahub-project/datahub/releases/tag/v1.10.0)
* [GHSA-j34h-x7qg-4qw5 (`CVE-2026-25644` LDAP TLS Downgrade)](https://github.com/datahub-project/datahub/security/advisories/GHSA-j34h-x7qg-4qw5)
* [GHSA-rjf9-p49v-42c4 (`CVE-2026-44501` OIDC Cookie Deserialization)](https://github.com/datahub-project/datahub/security/advisories/GHSA-rjf9-p49v-42c4)
* [GHSA-3p57-xxv6-6wqp (Open Redirect `redirect_uri`)](https://github.com/datahub-project/datahub/security/advisories/GHSA-3p57-xxv6-6wqp)
* [GHSA-phm8-vwjg-f442 (Open Redirect `BasePathRedirectFilter`)](https://github.com/datahub-project/datahub/security/advisories/GHSA-phm8-vwjg-f442)
* [GHSA-8v62-ch9g-mvw9 (UI v1 Stored XSS)](https://github.com/datahub-project/datahub/security/advisories/GHSA-8v62-ch9g-mvw9)

---

## Cross-References

* [Backstage Dossier](../backstage/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
