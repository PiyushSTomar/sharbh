# Kestra

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [kestra-io/kestra](https://github.com/kestra-io/kestra) *(`go.kestra.io/home`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** declarative YAML workflow orchestration engine (`.devcontainer/`, `.github/`, `.oss-scanner/`, `charts/`, `cli/`, `core/`, `dev-tools/`, `docker/`, `docs/`, `e2e/`, `executor/`, `gradle/`, `indexer/`, `jdbc-h2/`, `jdbc-mysql/`, `jdbc-postgres/`, `jdbc/`, `jmh-benchmarks/`, `model/`, `platform/`, `plugins/`, `processor/`, `queue-jdbc/`, `queue/`, `repository-memory/`, `runner-memory/`, `scheduler/`, `script/`, `storage-local/`, `tests/`, `ui/`, `webserver/`, `worker-controller/`, `worker/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kestra** (`kestra-io/kestra`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kestra-io/kestra` | SPDX `Apache-2.0` | release `v2.1.2` | stars `30,603` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kestra` server/worker/flow CLI (`cli/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Self-hosted JVM server and web UI. |
| **IDE** | None | No official IDE extension in core repo. |
| **Web** | Full | Built-in YAML flow editor, execution DAG viewer, blueprints, and admin UI (`ui/`, `webserver/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive browser interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Three parallel releases (`2026-12-22`):** Simultaneously shipped `v2.1.2`, `v2.0.17`, and `v1.3.53`.
* **Security hardening in `v2.1.2`:** Bounds values produced by the `jq` filter (`7394b56`) and restricts webserver listing to verified community blueprints (`9219606`).
* **Six `2026-11` to `2026-12` advisories:** Cover unauth webhook multipart OOM, CSRF bypass via cached Basic Auth, orphan webhook files, `1.3` LTS `FILE` input host-file copy, JDBC `OR` tenant leak, and MySQL collation bypass.
* **OSS scanner dir (`.oss-scanner/`):** Tracks security scanning directly in the repo root alongside `charts/` and `jmh-benchmarks/`.

---

## Core Concepts and Technical Mechanisms

* **Declarative YAML orchestrator (`core/`, `model/`, `executor/`, `scheduler/`):** Defines multi-language workflows in YAML rather than Python DAGs, dispatching jobs across workers (`worker/`, `worker-controller/`).
* **Pluggable queues & storage (`queue/`, `queue-jdbc/`, `jdbc-postgres/`, `jdbc-mysql/`, `jdbc-h2/`, `storage-local/`):** Supports standalone memory/H2 quickstarts and distributed JDBC/Postgres/MySQL deployments.
* **Built-in UI & blueprints (`ui/`, `webserver/`):** Ships an interactive YAML flow editor and lists verified community blueprints only in `v2.1.2` (`9219606`).
* **`v2.1.2` feature & safety updates (`2026-12-22`):** Adds `isLastDayOfMonth()` and `loopOutputs()` expressions, expression support for Approval users/groups, graceful-shutdown taskrun/trigger ID logging, and bounded `jq` filter outputs (`7394b56`).
* **Script & plugin execution (`script/`, `plugins/`):** Runs Python, Node, shell, and SQL tasks across modular connector plugins.
* **Webhook multipart OOM (`GHSA-2355-646m-8m98`, `2026-11-12`):** High advisory lets unauthenticated multipart webhook requests exhaust webserver memory.
* **CSRF Basic Auth bypass (`GHSA-pwf9-5wqv-vc68`, `2026-12-02`):** Medium advisory bypasses CSRF via browser-cached HTTP Basic Auth credentials in `CsrfTokenFilter`.
* **Orphan webhook files (`GHSA-xqpv-549c-545c`, `2026-12-02`):** Medium advisory leaves persistent orphan files on valid-key multipart webhook failures (`2.0.10`).
* **`1.3` LTS `FILE` input bypass (`GHSA-wv8g-gfwp-cj9w`, `2026-11-12`):** Medium advisory reports sending a `FILE` input as text copies arbitrary host files into executions, bypassing `allowed-paths`.
* **Tenant & collation isolation bugs (`GHSA-v3p3-qrvf-jgmr`, `GHSA-4cpw-cp2h-qh6q`, `2026-11-03`):** Medium advisories cover JDBC dashboard `OR` filters returning other tenants' rows (`1.3.x`) and MySQL case-insensitive collation conflating namespaces/flows/KV keys.
* **Why Sharbh uses it as Interop:** Sharbh runs local agent DAGs in pure Rust and triggers external Kestra flows over HTTP/webhooks while auditing `v2.1.2+` patches, multipart limits, and collation settings inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    UI["Web YAML Editor / Webhook"] --> Web["Kestra v2.1.2 Webserver (Apache-2.0)"]
    Web --> Sched["scheduler + executor + queue-jdbc"]
    Sched --> Work["worker and plugins (script / SQL)"]
    Web --> Store["jdbc-postgres / storage-local"]
    Web --> Srx["Sharbh srx-verify Webhook Audit"]
```

---

## Release Notes and Feature Evolution

* **`v2.1.2` (`2026-12-22`, pushed `2026-12-25`, `30,603` stars, `Apache-2.0`):** Adds `isLastDayOfMonth()` and `loopOutputs()` expressions (`7250bfc`), expressions for Approval users/groups (`ea001f9`), verified-only community blueprints (`9219606`), remaining taskrun/trigger ID shutdown logs (`b0d05f8`), and bounded `jq` filter output (`7394b56`).
* **Parallel maintenance releases (`2026-12-22`):** `v2.0.17` and `v1.3.53`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `charts/`, `cli/`, `core/`, `docker/`, `executor/`, `gradle/`, `indexer/`, `jdbc/`, `jdbc-mysql/`, `jdbc-postgres/`, `model/`, `platform/`, `plugins/`, `processor/`, `queue/`, `scheduler/`, `script/`, `storage-local/`, `ui/`, `webserver/`, `worker/`.
* **Configuration surface:** YAML `application.yml`, Helm `charts/`, `allowed-paths`, JDBC backend config (use case-sensitive collation), webhook keys, and HTTP Basic/CSRF settings.
* **Keybindings:** Browser YAML editor shortcuts inside `ui/`.

---

## Developer Workflow Analysis

1. **Pin `v2.1.2+`, `v2.0.17+`, or `v1.3.53+`:** Remediate the `2026-11` to `2026-12` advisory cluster.
2. **Use Postgres or case-sensitive collation:** Avoid MySQL case-insensitive namespace/KV collisions (`GHSA-4cpw-cp2h-qh6q`).
3. **Cap unauth webhook body sizes at ingress:** Protect webserver memory and disk from multipart floods/orphans (`GHSA-2355-646m-8m98`, `GHSA-xqpv-549c-545c`).
4. **Integrate externally from Sharbh:** Keep JVM workflow servers outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `30,603` stars on `kestra-io/kestra` (`Apache-2.0`), latest release `v2.1.2`.
* **Workflow dispatch latency and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-2355-646m-8m98` (High, `2026-11-12`):** Unauthenticated webhook multipart requests exhaust webserver memory.
* **`GHSA-pwf9-5wqv-vc68` (Medium, `2026-12-02`):** CSRF bypass via browser-cached HTTP Basic Auth in `CsrfTokenFilter`.
* **`GHSA-xqpv-549c-545c` (Medium, `2026-12-02`):** Valid-key multipart webhook failure leaves persistent orphan files (`2.0.10`).
* **`GHSA-wv8g-gfwp-cj9w` (Medium, `2026-11-12`):** `1.3` LTS `FILE` input as text copies arbitrary host files bypassing `allowed-paths`.
* **`GHSA-v3p3-qrvf-jgmr` (Medium, `2026-11-03`):** JDBC dashboard `OR` filter returns other tenants' rows on `1.3.x`.
* **`GHSA-4cpw-cp2h-qh6q` (Medium, `2026-11-03`):** MySQL case-insensitive collation conflates namespaces, flows, and KV keys.
* **User pain points:** Six `2026-11`/`2026-12` advisories across multi-tenancy/webhooks/backports (`1.3` LTS missed EE fix), JVM resource usage, and YAML debugging verbosity.

---

## Architectural Trade-offs and Limitations

* **Declarative YAML UX vs. tenant/webhook surface:** Browser-based YAML authoring and broad plugins made Kestra explode to `30,603` stars, yet webhook multipart handling, `FILE` inputs, and SQL collation assumptions created real isolation flaws in late `2026`.
* **External orchestrator boundary:** Sharbh never embeds Kestra; it models it strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast-growing `Apache-2.0` YAML orchestrator (`30,603` stars, `v2.1.2`) with built-in editor and `charts/`. | Six `2026-11`/`2026-12` advisories spanning webhook OOM, CSRF, `FILE` bypass, and tenant leaks. |
| Three maintained branches (`v2.1.2`, `v2.0.17`, `v1.3.53`) and bounded `jq` filter (`7394b56`). | Heavy JVM/JDBC runtime; `1.3` LTS backport gap flagged on `GHSA-wv8g-gfwp-cj9w`. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` declarative peer to Python-heavy [Apache Airflow](../airflow/README.md). | [Apache Airflow](../airflow/README.md) (`48,071` stars) dominates enterprise DAG ecosystems. |
| Webhook/HTTP APIs integrate smoothly with external Sharbh triggers. | Multi-tenant isolation bugs challenge enterprise OSS adoption. |

* **Strategic takeaway:** Keep Kestra as an external `Apache-2.0` `Interop` YAML orchestrator, requiring `v2.1.2+`, case-sensitive DB collation, and ingress webhook size caps in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Kestra (`v2.1.2`) | Apache Airflow (`3.4.1`) | Airbyte (`v2.0.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `ELv2` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Flow syntax | Declarative YAML + UI | Python DAGs | Low-code YAML/UI | Pure-Rust DAG |
| Runtime | Java JVM + JDBC | Python + Go/Java/TS SDKs | Docker connector pods | Pure Rust |
| Pricing / cost | `$0` OSS / paid EE | `$0` OSS | Restricted `ELv2` | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for JVM webserver/worker/scheduler compute, Postgres storage, and EE licensing if full RBAC/multi-tenancy is needed.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data/platform engineer:** Wants declarative YAML workflows with a built-in browser editor replacing verbose Python DAGs.
* **Ops team:** Wants `Apache-2.0` orchestration with `charts/` Helm packaging and plugin breadth (`plugins/`).
* **Security engineer:** Wants fixed `FILE` path guards (`GHSA-wv8g-gfwp-cj9w`), webhook body caps, and strict tenant/collation separation.
* **Switching costs and lock-in:** Low for underlying script/SQL steps, high for Kestra-specific YAML expressions and UI triggers; `1.3` LTS backport gaps push operators to stay close to `v2.1+`.

---

## STRIDE Threat Model

| Category | Risk in Kestra (`v2.1.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Cached Basic Auth CSRF bypass | Avoid Basic Auth; use modern token auth |
| **Tampering** | Unverified blueprints / `jq` abuse | List verified blueprints only (`v2.1.2`) |
| **Repudiation** | Lost shutdown task state | Log remaining taskrun IDs (`b0d05f8`) |
| **Information Disclosure** | `FILE` bypass / tenant `OR` leak | Canonicalize paths; scope tenant queries |
| **Denial of Service** | Unauth multipart webhook OOM/orphans | Cap upload bytes & clean failed temp files |
| **Elevation of Privilege** | MySQL collation namespace collision | Mandate case-sensitive DB collation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauth multipart webhook OOM | High | Medium | Webserver outage | Memory/HTTP alert | Cap ingress body size; upgrade `v2.1.2+` |
| `FILE` input host-file copy (`1.3` LTS) | Medium | Low | Host file read | Version + path audit | Upgrade to `v1.3.53+` / `v2.1.2+` |
| MySQL collation namespace collision | Medium | Low | Cross-namespace KV/flow mix | DB collation check | Use Postgres or binary collation |
| Cross-tenant dashboard `OR` leak | Medium | Low | Tenant row disclosure | Multi-tenant tests | Patch past `2026-11-03`; audit SQL filters |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data, DevOps, and platform teams seeking language-agnostic YAML orchestration with a modern UI. |
| **Positioning & Messaging** | Markets "event-driven declarative orchestration" (`go.kestra.io/home`, `v2.1.2`). |
| **Distribution & Acquisition Channels** | Distributed via `kestra-io/kestra` (`30,603` stars), Docker, Helm `charts/`, and verified blueprints. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Kestra Enterprise sells SSO/RBAC/HA (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Low-friction YAML quickstarts and rich UI blueprints convert teams to Enterprise licenses. |
| **Ecosystem, Partnerships & Moats** | Explosive `30,603`-star growth, language-agnostic plugins, and polished browser DX. |
| **Retention, Expansion & Risks** | Workflow catalogs retain teams; late-`2026` OSS/EE backport gaps risk trust friction. |

### Sharbh Counter-GTM Playbook

* **Close `FILE`-as-text and temp-orphan bugs:** Mirror `GHSA-wv8g-gfwp-cj9w` and `GHSA-xqpv-549c-545c` by validating input types strictly and cleaning failed uploads atomically (`srx-policy`, `ADR-0008`).
* **Bound expression evaluation:** Adopt `v2.1.2`'s bounded `jq` lesson (`7394b56`) across Sharbh template/filter helpers.
* **Keep orchestration lean:** Run local task graphs in pure Rust, calling Kestra only externally.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kestra Effective Today

* Combines `Apache-2.0` licensing, `30,603` stars, declarative YAML authoring, a polished web editor, Helm `charts/`, and verified blueprints (`v2.1.2`).

### 2. How Sharbh Outperforms or Uses It

* **External orchestrator interop:** Triggers flows over HTTP/webhooks and audits `v2.1.2+` patches, DB collation, and webhook limits inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Atomic temp cleanup:** Never leaves orphan files behind on failed multipart or streaming requests.
* **No silent type coercion:** Rejects raw text masquerading as host `FILE` paths.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unbounded unauthenticated multipart webhook uploads into webserver RAM (`GHSA-2355-646m-8m98`).
* Leaving tenant/namespace identifiers vulnerable to case-insensitive DB collations (`GHSA-4cpw-cp2h-qh6q`).
* Delaying security fixes between Enterprise and OSS LTS branches (`GHSA-wv8g-gfwp-cj9w`).

---

## Primary Sources

* [kestra-io/kestra Repository (Apache-2.0)](https://github.com/kestra-io/kestra)
* [Kestra Official Site](https://go.kestra.io/home)
* [Kestra `v2.1.2` Release Notes](https://github.com/kestra-io/kestra/releases/tag/v2.1.2)
* [GHSA-2355-646m-8m98 (Unauth Webhook Multipart OOM)](https://github.com/kestra-io/kestra/security/advisories/GHSA-2355-646m-8m98)
* [GHSA-pwf9-5wqv-vc68 (Basic Auth CSRF Bypass)](https://github.com/kestra-io/kestra/security/advisories/GHSA-pwf9-5wqv-vc68)
* [GHSA-xqpv-549c-545c (Webhook Orphan Files)](https://github.com/kestra-io/kestra/security/advisories/GHSA-xqpv-549c-545c)
* [GHSA-wv8g-gfwp-cj9w (`FILE` Input Host Copy)](https://github.com/kestra-io/kestra/security/advisories/GHSA-wv8g-gfwp-cj9w)
* [GHSA-v3p3-qrvf-jgmr (JDBC Dashboard `OR` Tenant Leak)](https://github.com/kestra-io/kestra/security/advisories/GHSA-v3p3-qrvf-jgmr)
* [GHSA-4cpw-cp2h-qh6q (MySQL Collation Collision)](https://github.com/kestra-io/kestra/security/advisories/GHSA-4cpw-cp2h-qh6q)

---

## Cross-References

* [Apache Airflow Dossier](../airflow/README.md)
* [Airbyte Dossier](../airbyte/README.md)
* [Debezium Dossier](../debezium/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
