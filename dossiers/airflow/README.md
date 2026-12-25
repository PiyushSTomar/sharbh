# Apache Airflow

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/airflow](https://github.com/apache/airflow) *(`airflow.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** + **Go / Java / TypeScript SDKs** workflow orchestration platform (`.agents/`, `.claude/`, `airflow-core/`, `airflow-ctl/`, `chart/`, `clients/`, `constraints/`, `go-sdk/`, `java-sdk/`, `providers/`, `registry/`, `task-sdk/`, `ts-sdk/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Airflow** (`apache/airflow`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/airflow` | SPDX `Apache-2.0` | release `3.4.1` | stars `48,071` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `airflow` and dedicated `airflow-ctl/` remote control CLI. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Server/scheduler orchestration platform. |
| **IDE** | None | No official IDE extension in core repo. |
| **Web** | Full | Built-in web UI for DAGs, task runs, connections, and logs inside `airflow-core/`. |
| **Mobile** | None | No official mobile app. |
| **Tablet** | Partial | Responsive web interface. |
| **TV** | None | No dedicated wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-airflow` redirects on GitHub to `apache/airflow`.
* **Polyglot task SDKs (`2026-11`):** Ships `go-sdk/`, `task-sdk/`, plus `ts-sdk/1.0.0` and `java-sdk/1.0.0` released `2026-11-13`.
* **`3.4.1` connection-test hardening (`2026-12-14`):** `POST /api/v2/connections/test` tests either stored `connection_id` or request payload, never mixing stored passwords into caller fields.
* **Agent config directories:** Repo root includes `.agents/` and `.claude/` alongside `constraints/` and Helm `chart/`.

---

## Core Concepts and Technical Mechanisms

* **Core scheduler & API v2 (`airflow-core/`):** Separates DAG parsing, scheduling, and REST API v2 endpoints (`POST /api/v2/connections/test`) from task execution environments.
* **Isolated task SDKs (`task-sdk/`, `go-sdk/`, `java-sdk/`, `ts-sdk/`):** Decouples worker execution from core metadata DB access across Python, Go, Java `1.0.0`, and TypeScript `1.0.0` SDKs.
* **Remote control CLI (`airflow-ctl/`):** Manages deployments and DAG operations over HTTP APIs without direct database credentials.
* **Provider ecosystem (`providers/`, `registry/`):** Packages modular integrations for clouds, warehouses, and SaaS APIs separately from `airflow-core/`.
* **Connection-test boundary fix (`3.4.1`):** Prevents credential exfiltration by prohibiting `POST /api/v2/connections/test` from merging stored passwords into attacker-supplied hosts/fields.
* **Helm deployment chart (`chart/`):** Ships first-party Kubernetes deployment manifests directly inside the monorepo.
* **Dependency constraints (`constraints/`):** Pins reproducible Python wheel matrices across supported Python and provider combinations.
* **Client SDK generation (`clients/`):** Publishes generated API clients synced to the v2 OpenAPI surface.
* **GitHub Advisories API:** Returns `[]` on `apache/airflow`; ASF tracks Airflow security disclosures via mailing lists and release notes.
* **Python/scheduler footprint vs. Rust ADE:** Airflow coordinates batch data DAGs with database backends and Python workers, far outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh invokes Airflow strictly via external API/CLI contracts and audits `3.4.1+` connection-test hygiene, provider pins, and secret isolation inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    UI["Web UI and airflow-ctl"] --> Core["airflow-core 3.4.1 (Apache-2.0)"]
    Core --> API["API v2 (Isolated Conn Test)"]
    Core --> SDKs["task / go / java / ts SDK Workers"]
    Core --> Prov["providers and registry"]
    Core --> Srx["Sharbh srx-verify DAG Audit"]
```

---

## Release Notes and Feature Evolution

* **`3.4.1` (`2026-12-14`, pushed `2026-12-25`, `48,071` stars, `Apache-2.0`):** Tightens `POST /api/v2/connections/test` so it tests either stored `connection_id` or caller payload without mixing stored passwords into caller-controlled fields.
* **Polyglot SDK milestones (`2026-11-13`):** Released `ts-sdk/1.0.0` and `java-sdk/1.0.0` alongside existing `go-sdk/` and Python `task-sdk/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `airflow-core/`, `airflow-ctl/`, `chart/`, `clients/`, `constraints/`, `go-sdk/`, `java-sdk/`, `providers/`, `registry/`, `task-sdk/`, `ts-sdk/`.
* **Configuration surface:** `airflow.cfg` INI, `AIRFLOW__*` env overrides, `constraints/` lockfiles, Helm `chart/values.yaml`, and external secrets backends.
* **Keybindings:** Browser UI shortcuts inside `airflow-core/`.

---

## Developer Workflow Analysis

1. **Pin `3.4.1+` and constraint lockfiles:** Obtain the `POST /api/v2/connections/test` isolation fix and reproducible Python dependency sets.
2. **Keep workers off metadata DB:** Route jobs through `task-sdk/`, `go-sdk/`, `java-sdk/`, or `ts-sdk/` task execution APIs.
3. **Restrict connection test permissions:** Limit who can invoke connection test endpoints and store secrets in external vaults.
4. **Orchestrate externally from Sharbh:** Keep Python DAG workers outside Sharbh's pure-Rust `srxd` runtime (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `48,071` stars on `apache/airflow` (`Apache-2.0`), latest release `3.4.1`.
* **Scheduler latency, DAG parse time, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Connection-test secret boundary (`3.4.1`, `2026-12-14`):** Earlier behavior risked mixing stored passwords into caller-provided `POST /api/v2/connections/test` payloads.
* **GitHub Advisories API:** Returns `[]` on `apache/airflow` (security advisories ship through ASF channels and release notes).
* **User pain points:** Python dependency conflicts across `providers/`, heavy scheduler/DB overhead for small workflows, and historical dynamic DAG execution trust risks.

---

## Architectural Trade-offs and Limitations

* **Python DAG flexibility vs. execution isolation:** Arbitrary Python DAGs make data engineering expressive, yet require strict worker sandboxing and `task-sdk` separation to keep untrusted DAG code away from metadata secrets.
* **External orchestrator boundary:** Sharbh models Airflow as an external `Interop` data-pipeline engine, never embedding Python schedulers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Industry-standard `Apache-2.0` orchestrator (`48,071` stars, `3.4.1`) with huge `providers/` reach. | Heavy Python/DB/scheduler footprint and dependency matrix friction across providers. |
| New polyglot SDKs (`go-sdk/`, `java-sdk/1.0.0`, `ts-sdk/1.0.0`) decouple workers from DB. | Empty GitHub GHSA feed; connection-test credential mixing required `3.4.1` fix. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` batch pipeline target alongside [Dagster](../dagster/README.md) and [Prefect](../prefect/README.md). | Lighter Rust/Go orchestrators and SaaS data platforms compete on developer UX. |
| Polyglot `1.0.0` SDKs open non-Python task execution surfaces. | Complex upgrades across `airflow-core/` and third-party providers cause churn. |

* **Strategic takeaway:** Model Airflow strictly as an external `Apache-2.0` `Interop` target, enforcing `3.4.1+` connection-test isolation and external secrets hygiene in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache Airflow (`3.4.1`) | Dagster (`Interop`) | Prefect (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary language | Python + Go/Java/TS SDKs | Python | Python | Pure Rust |
| Worker isolation | `task-sdk` / API v2 | Asset runtime | Flow workers | Local/refinery worktrees |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for Postgres metadata DB, scheduler/worker compute, and Python provider maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants programmable DAGs, retries, and `providers/` connectors across warehouses and clouds.
* **Platform engineer:** Wants polyglot `go-sdk/`/`java-sdk/`/`ts-sdk/` workers isolated from the metadata DB (`airflow-ctl/`).
* **Security engineer:** Wants secret-safe connection testing (`3.4.1+`) and pinned `constraints/` lockfiles.
* **Switching costs and lock-in:** Low license lock-in, high workflow lock-in across custom Python DAGs and operator hooks; dependency upgrade friction pushes some teams toward [Dagster](../dagster/README.md) or [Prefect](../prefect/README.md).

---

## STRIDE Threat Model

| Category | Risk in Apache Airflow (`3.4.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen API/UI tokens invoking DAGs | Require external SSO/RBAC and short TTLs |
| **Tampering** | Malicious DAG files altering worker env | Enforce signed GitOps DAG promotion |
| **Repudiation** | Unlogged manual connection edits | Track changes in external audit sinks |
| **Information Disclosure** | Connection test mixing stored passwords | Pin `3.4.1+`; isolate vault secrets |
| **Denial of Service** | Runaway DAG parse loops starving scheduler | Enforce parse timeouts and worker quotas |
| **Elevation of Privilege** | Arbitrary Python DAG reaching DB creds | Enforce `task-sdk` DB-less workers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stored password exfil via conn test | High | Low | Secret disclosure to caller | Version audit | Upgrade to `3.4.1+`; rotate secrets |
| Provider wheel conflict breaks DAGs | Medium | High | Scheduler/worker import failures | CI lockfile check | Pin `constraints/` matrix per release |
| Scheduler parse loop stall | Medium | Medium | Delayed batch SLAs | Parse duration alert | Isolate heavy imports out of top-level DAG |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched API/UI flaw | ASF mailing list check | Subscribe to ASF advisories; patch fast |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineering teams, analytics platforms, and enterprises orchestrating scheduled batch pipelines. |
| **Positioning & Messaging** | Markets "a platform to programmatically author, schedule, and monitor workflows" (`airflow.apache.org`, `3.4.1`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `apache/airflow` (`48,071` stars), Helm `chart/`, and managed cloud offerings (MWAA, Composer, Astronomer). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); cloud providers and vendors monetize managed Airflow (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Massive Python data-engineering adoption converts organizations to managed control planes. |
| **Ecosystem, Partnerships & Moats** | Unmatched `providers/` breadth, ASF neutrality, Helm packaging, and new `ts-sdk`/`java-sdk`/`go-sdk` runtimes. |
| **Retention, Expansion & Risks** | Deep DAG/operator libraries anchor teams; upgrade friction and asset-centric rivals create churn pressure. |

### Sharbh Counter-GTM Playbook

* **Never mix stored secrets with caller payloads:** Mirror `3.4.1`'s `POST /api/v2/connections/test` lesson across every Sharbh tool/secret test endpoint (`srx-policy`, `ADR-0008`).
* **Keep Python orchestrators external:** Invoke Airflow over HTTP/CLI contracts; never embed Python interpreters inside `srxd`.
* **Track ASF advisories explicitly:** Do not treat an empty GitHub Advisories list as zero vulnerabilities.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Airflow Effective Today

* Leads `Apache-2.0` batch orchestration (`48,071` stars, `3.4.1`) with expansive `providers/`, Helm packaging, `airflow-ctl/`, and polyglot `go-sdk/`/`java-sdk/1.0.0`/`ts-sdk/1.0.0` workers.

### 2. How Sharbh Outperforms or Uses It

* **External DAG audit:** Checks pinned `3.4.1+` releases, `constraints/` lockfiles, and secret-backend configs inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Pure-Rust local task engine:** Executes Sharbh agent DAGs natively in Rust with zero Python venv overhead.
* **Strict credential-test isolation:** Prohibits mixing saved credentials into user-supplied endpoint URLs or test payloads.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing credential-test APIs to merge stored secrets into caller-controlled hosts (`< 3.4.1`).
* Requiring sprawling Python constraint files just to keep core scheduling functional.
* Relying on untrusted code files executed directly inside control-plane parser loops.

---

## Primary Sources

* [apache/airflow Repository (Apache-2.0)](https://github.com/apache/airflow)
* [Apache Airflow Official Site](https://airflow.apache.org/)
* [Apache Airflow `3.4.1` Release Notes](https://github.com/apache/airflow/releases/tag/3.4.1)

---

## Cross-References

* [Dagster Dossier](../dagster/README.md)
* [Prefect Dossier](../prefect/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [dbt OSS Dossier](../dbt-oss/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
