# Debezium

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [debezium/debezium](https://github.com/debezium/debezium) *(`debezium.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Java** change-data-capture (CDC) platform (tag-only GitHub releases; `.fmf/`, `.github/`, `.mvn/`, `debezium-ai/`, `debezium-api/`, `debezium-bom/`, `debezium-common/`, `debezium-config/`, `debezium-connect-plugins/`, `debezium-connector-jdbc/`, `debezium-connector-mariadb/`, `debezium-connector-mongodb/`, `debezium-connector-mysql/`, `debezium-connector-oracle/`, `debezium-connector-postgres/`, `debezium-connector-sqlserver/`, `debezium-core/`, `debezium-ddl-parser/`, `debezium-embedded/`, `debezium-interceptor/`, `debezium-kafka-adapters/`, `debezium-openlineage/`, `debezium-quarkus-outbox/`, `debezium-schema-generator/`, `debezium-scripting/`, `debezium-server/`, `debezium-sink/`, `debezium-storage/`, `documentation/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Debezium** (`debezium/debezium`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `debezium/debezium` | SPDX `Apache-2.0` | release `v3.8.0.Final` | stars `13,453` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Standalone `debezium-server/` launcher and Kafka Connect plugin deployment (`debezium-connect-plugins/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless JVM CDC engine and connector suite. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web UI bundled in core repository. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Tag-only GitHub releases:** GitHub Releases API returns `[]`; latest stable tag is `v3.8.0.Final` following `CR1`, `Beta1`, `Alpha2`, and `Alpha1`.
* **GitHub Advisories API:** Returns `[]` on `debezium/debezium`.
* **Emerging AI & lineage modules:** Repo ships `debezium-ai/` and `debezium-openlineage/` alongside standalone `debezium-server/` and `debezium-quarkus-outbox/`.
* **Broad database connector matrix:** Bundles Postgres, MySQL, MariaDB, Oracle, SQL Server, MongoDB, JDBC, and binlog connectors in one Maven tree.

---

## Core Concepts and Technical Mechanisms

* **Log-based CDC core (`debezium-core/`, `debezium-api/`, `debezium-common/`):** Reads database transaction logs directly to emit ordered row-level change events with minimal query load on source databases.
* **Kafka Connect & standalone server (`debezium-kafka-adapters/`, `debezium-server/`, `debezium-embedded/`):** Runs inside [Apache Kafka](../kafka/README.md) Connect, as an embedded Java library, or as a standalone Quarkus server targeting multiple sinks (`debezium-sink/`).
* **Database connector modules (`debezium-connector-*`):** Covers `postgres`, `mysql`, `mariadb`, `oracle`, `sqlserver`, `mongodb`, `binlog`, and generic `jdbc`.
* **DDL parser & schema generator (`debezium-ddl-parser/`, `debezium-schema-generator/`):** Tracks schema evolution events across source tables automatically.
* **OpenLineage & AI integration (`debezium-openlineage/`, `debezium-ai/`):** Emits data-lineage metadata and adds AI/embedding-oriented CDC transformation hooks.
* **Outbox pattern support (`debezium-quarkus-outbox/`, `debezium-quarkus-outbox-reactive/`):** Supports transactional outbox event publishing cleanly without dual writes.
* **Scripting & interceptors (`debezium-scripting/`, `debezium-interceptor/`):** Runs custom transformation scripts over CDC streams (requires strict sandboxing when enabled).
* **Offset & schema history storage (`debezium-storage/`):** Persists replication offsets and DDL history externally across restarts.
* **Benchmarks & BOM (`debezium-e2e-benchmark/`, `debezium-bom/`):** Publishes Maven Bills of Materials and end-to-end CDC throughput benchmarks.
* **JVM CDC engine vs. Rust ADE:** Targets backend database replication pipelines, outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh never embeds Debezium inside `srxd`; it consumes external CDC events via broker contracts and checks `debezium-scripting/` and replication-slot permissions inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    DB["Postgres / MySQL / MongoDB WAL"] --> DBZ["Debezium v3.8.0.Final (Apache-2.0)"]
    DBZ --> Core["debezium-core + ddl-parser"]
    Core --> Server["debezium-server / Kafka Connect"]
    Server --> Sink["Kafka / Pulsar / OpenLineage / Sink"]
    DBZ --> Srx["Sharbh srx-verify CDC Audit"]
```

---

## Release Notes and Feature Evolution

* **`v3.8.0.Final` (latest stable Git tag, pushed `2026-12-23`, `13,453` stars, `Apache-2.0`):** GitHub Releases API returns `[]`; follows `v3.8.0.CR1`, `Beta1`, `Alpha2`, and `Alpha1`.
* **Notable modules:** `debezium-ai/`, `debezium-openlineage/`, `debezium-server/`, `debezium-quarkus-outbox/`, and `debezium-connector-*`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `debezium-ai/`, `debezium-api/`, `debezium-bom/`, `debezium-common/`, `debezium-config/`, `debezium-connect-plugins/`, `debezium-connector-*`, `debezium-core/`, `debezium-ddl-parser/`, `debezium-embedded/`, `debezium-openlineage/`, `debezium-quarkus-outbox/`, `debezium-scripting/`, `debezium-server/`, `debezium-sink/`, `debezium-storage/`.
* **Configuration surface:** Connector JSON/properties configs, `debezium-server` `application.properties`, replication slot names, TLS/auth settings, and offset/schema history stores.
* **Keybindings:** Headless daemon and Connect plugin; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Pin stable tags (`v3.8.0.Final`):** Track `debezium.io` announcements because GitHub Releases and Advisories APIs return `[]`.
2. **Disable `debezium-scripting/` on untrusted configs:** Prevent arbitrary script execution inside connector workers.
3. **Monitor WAL/replication-slot lag:** Prevent unconsumed Debezium slots from filling source database disks.
4. **Consume CDC streams externally from Sharbh:** Keep JVM connectors outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,453` stars on `debezium/debezium` (`Apache-2.0`), stable Git tag `v3.8.0.Final`.
* **CDC lag, throughput, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `debezium/debezium`.
* **Replication privilege & scripting risk:** Connectors require high-privilege DB WAL/binlog read roles, and optional `debezium-scripting/` transforms execute arbitrary code if exposed.
* **User pain points:** Complex Kafka Connect operations, WAL disk-bloat outages when connectors stall, and DDL schema-history drift across restarts.

---

## Architectural Trade-offs and Limitations

* **Log-based zero-query-load CDC vs. operational coupling:** Reading database WAL/binlogs captures deletes and ordering reliably, yet ties connector uptime directly to source DB disk retention and requires careful JVM/Connect operations.
* **External pipeline boundary:** Sharbh never embeds Debezium; it models it strictly as `Interop`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard `Apache-2.0` CDC platform (`13,453` stars, `v3.8.0.Final`) with broad DB connector coverage. | Empty GitHub Releases/Advisories APIs; heavy JVM/Connect ops and WAL-slot outage risk. |
| Standalone `debezium-server/`, `debezium-openlineage/`, and `debezium-ai/` expand non-Kafka use. | `debezium-scripting/` expands RCE surface if enabled for untrusted transforms. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` event-feed companion to [Apache Kafka](../kafka/README.md) and [Apache Pulsar](../pulsar/README.md). | Managed cloud CDC services absorb operational slot/Connect complexity. |
| `debezium-openlineage/` feeds enterprise governance cleanly outside Sharbh core. | Pure-DB logical replication streams reduce need for middleware JVMs in simple setups. |

* **Strategic takeaway:** Keep Debezium as an external `Apache-2.0` `Interop` CDC source, auditing WAL-slot health, DB role scoping, and `debezium-scripting/` off-defaults in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Debezium (`v3.8.0.Final`) | Apache Kafka (`4.4.0`) | Apache Flink (`release-2.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | Log-based CDC connectors | Durable event log | Stream processor | Multi-surface Rust ADE |
| Runtime | Java (Connect / Quarkus) | Java / Scala `2.13.18` | Java JVM | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for JVM worker compute, schema-history storage, and WAL retention monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants reliable log-based CDC streaming Postgres/MySQL/MongoDB changes into [Apache Kafka](../kafka/README.md) or [Apache Iceberg](../iceberg/README.md).
* **Backend platform team:** Wants the transactional outbox pattern (`debezium-quarkus-outbox/`) without fragile dual writes.
* **Security engineer:** Wants least-privilege replication roles and disabled `debezium-scripting/` execution paths.
* **Switching costs and lock-in:** Low license lock-in, moderate-to-high pipeline lock-in around canonical Debezium envelope schemas and offset/DDL history stores; WAL/Connect maintenance friction drives churn toward managed CDC services.

---

## STRIDE Threat Model

| Category | Risk in Debezium (`v3.8.0.Final`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen DB replication credentials | Scope dedicated TLS-only CDC roles |
| **Tampering** | Malicious `debezium-scripting/` transform | Disable scripting transforms by default |
| **Repudiation** | Missing lineage for changed schemas | Enable `debezium-openlineage/` externally |
| **Information Disclosure** | Full PII row changes in CDC topics | Filter columns and encrypt sink topics |
| **Denial of Service** | Stalled replication slot fills DB WAL | Alert on slot lag and max WAL bytes |
| **Elevation of Privilege** | Overbroad superuser CDC DB grant | Enforce minimal replication-only grants |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stalled WAL slot fills source DB disk | Critical | Medium | Primary database outage | WAL lag/disk alert | Drop or advance slot; restart connector |
| Scripting transform RCE | High | Low | Connect worker compromise | Config policy audit | Disable `debezium-scripting/` |
| Corrupted schema history topic | High | Low | Connector restart failure | Snapshot check | Rebuild schema history / re-snapshot |
| Missed upstream CVE (empty GHSA) | Medium | Medium | Unpatched connector | `debezium.io` watch | Pin latest `.Final` release tag |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise data-engineering teams syncing OLTP databases into analytics lakes and event buses. |
| **Positioning & Messaging** | Markets "open source distributed platform for change data capture" (`debezium.io`, `v3.8.0.Final`). |
| **Distribution & Acquisition Channels** | Distributed via `debezium/debezium` (`13,453` stars), Maven Central, Red Hat, and container images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); enterprise backing bundled by cloud/streaming vendors (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Kafka Connect ubiquity drives CDC adoption across regulated and enterprise estates. |
| **Ecosystem, Partnerships & Moats** | Deep connector breadth (`postgres`, `oracle`, `sqlserver`, `mongodb`), Red Hat backing, and OpenLineage. |
| **Retention, Expansion & Risks** | Envelope schemas anchor downstream consumers; managed CDC SaaS competes on ops simplicity. |

### Sharbh Counter-GTM Playbook

* **Read-only audit of CDC risk:** Check `debezium-scripting/` off-defaults, minimal WAL roles, and slot lag alerts inside `srx-verify` (`srx-policy`, `ADR-0008`).
* **Keep local event buses simple:** Use lightweight pure-Rust IPC inside Sharbh rather than JVM Connect clusters.
* **No silent empty-GHSA assumptions:** Flag off-GitHub advisory checks explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Debezium Effective Today

* Leads `Apache-2.0` log-based CDC (`13,453` stars, tag `v3.8.0.Final`) with broad DB connectors, standalone `debezium-server/`, `debezium-openlineage/`, and `debezium-ai/`.

### 2. How Sharbh Outperforms or Uses It

* **External CDC interop:** Consumes events strictly over broker boundaries while auditing slot/scripting security inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM ADE core:** Avoids Kafka Connect and Maven runtime overhead on developer machines.
* **Fail-closed transform posture:** Never enables arbitrary scripting hooks on untrusted event configs.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring privileged WAL replication slots whose stalls can bring down source OLTP databases.
* Bundling optional arbitrary scripting engines (`debezium-scripting/`) alongside sensitive row streams.
* Operating with empty GitHub Releases and Advisories APIs.

---

## Primary Sources

* [debezium/debezium Repository (Apache-2.0)](https://github.com/debezium/debezium)
* [Debezium Official Site](https://debezium.io)
* [Debezium `v3.8.0.Final` Git Tag](https://github.com/debezium/debezium/releases/tag/v3.8.0.Final)

---

## Cross-References

* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Flink Dossier](../flink/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
