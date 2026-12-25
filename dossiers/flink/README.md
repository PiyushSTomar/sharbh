# Apache Flink

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/flink](https://github.com/apache/flink) *(`flink.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** stateful stream-processing engine (tag-only GitHub releases; `.github/`, `.idea/`, `.mvn/`, `docs/`, `flink-annotations/`, `flink-architecture-tests/`, `flink-clients/`, `flink-connectors/`, `flink-container/`, `flink-core-api/`, `flink-core/`, `flink-datastream-api/`, `flink-datastream/`, `flink-dist-scala/`, `flink-dist/`, `flink-docs/`, `flink-dstl/`, `flink-end-to-end-tests/`, `flink-examples/`, `flink-external-resources/`, `flink-filesystems/`, `flink-formats/`, `flink-fs-tests/`, `flink-kubernetes/`, `flink-libraries/`, `flink-metrics/`, `flink-models/`, `flink-python/`, `flink-quickstart/`, `flink-rpc/`, `flink-runtime-web/`, `flink-runtime/`, `flink-state-backends/`, `flink-streaming-java/`, `flink-table/`, `flink-test-utils-parent/`, `flink-tests-java17/`, `flink-tests/`, `flink-walkthroughs/`, `flink-yarn-tests/`, `flink-yarn/`, `licenses/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Flink** (`apache/flink`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/flink` | SPDX `Apache-2.0` | release `v0.4-rc1` | stars `26,543` | pushed `2026-12-24` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `flink` job submission CLI, SQL Client, and cluster scripts (`flink-clients/`, `flink-table/`). |
| **TUI** | Partial | Interactive Flink SQL Client terminal REPL. |
| **Desktop GUI** | None | Headless distributed JVM stream-processing engine. |
| **IDE** | None | No official IDE extension (`.idea/` holds repo dev settings only). |
| **Web** | Full | Built-in JobManager dashboard (`flink-runtime-web/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive read-only JobManager Web UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/incubator-flink` redirects on GitHub to `apache/flink`.
* **Tag-only GitHub releases:** GitHub Releases API returns `[]`; latest stable tag is `release-2.4.0` alongside `release-2.3.1` (tags list also contains legacy `v0.4-rc1`).
* **GitHub Advisories API:** Returns `[]` on `apache/flink`; ASF tracks Flink CVEs outside GitHub GHSAs.
* **Built-in AI/ML & K8s modules:** Repo ships `flink-models/`, `flink-kubernetes/`, `flink-python/`, and `flink-dstl/` (changelog state backend).

---

## Core Concepts and Technical Mechanisms

* **Stateful stream runtime (`flink-runtime/`, `flink-streaming-java/`, `flink-core-api/`):** Executes continuous event-time pipelines with exactly-once checkpointing and distributed recovery.
* **DataStream & Table/SQL APIs (`flink-datastream/`, `flink-datastream-api/`, `flink-table/`):** Supports both imperative Java/Scala stream graphs and declarative streaming SQL.
* **State backends & DSTL (`flink-state-backends/`, `flink-dstl/`):** Persists large keyed state across checkpoints and changelog-based durability layers.
* **Model inference hooks (`flink-models/`):** Houses first-party model-integration interfaces inside the core Flink repository.
* **PyFlink bridge (`flink-python/`):** Exposes Python authoring over JVM execution workers.
* **Kubernetes & YARN deployment (`flink-kubernetes/`, `flink-yarn/`, `flink-container/`):** Runs native cluster sessions and application jobs across Kubernetes and YARN schedulers.
* **Connectors, formats & filesystems (`flink-connectors/`, `flink-formats/`, `flink-filesystems/`):** Abstracts external streaming sources, sinks, and cloud object stores.
* **JobManager Web UI (`flink-runtime-web/`):** Serves job topologies, checkpoint metrics, exceptions, and task manager logs over HTTP.
* **Architecture & Java 17 tests (`flink-architecture-tests/`, `flink-tests-java17/`):** Enforces module boundaries and JDK compatibility inside CI.
* **JVM cluster footprint vs. Rust ADE:** Targets high-throughput distributed stream fleets, outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh submits or audits external Flink jobs strictly via REST/CLI boundaries while checking ASF advisories and `flink-runtime-web/` auth inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Src["Kafka / Pulsar / Streams"] --> JM["Flink 2.4.0 JobManager (Apache-2.0)"]
    JM --> TM["TaskManagers (Streaming / Table / Python)"]
    TM --> State["flink-state-backends and flink-dstl"]
    JM --> Web["flink-runtime-web Dashboard"]
    JM --> Srx["Sharbh srx-verify Job Audit"]
```

---

## Release Notes and Feature Evolution

* **`release-2.4.0` (latest stable Git tag, pushed `2026-12-24`, `26,543` stars, `Apache-2.0`):** GitHub Releases API returns `[]`; tracks `release-2.4.0` alongside `release-2.3.1` and candidate tags (`release-2.4.0-rc2`, `release-2.4.0-rc1`).
* **Modules highlighted:** `flink-models/`, `flink-dstl/`, `flink-kubernetes/`, `flink-python/`, `flink-table/`, and `flink-runtime-web/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `flink-clients/`, `flink-connectors/`, `flink-core/`, `flink-datastream/`, `flink-dstl/`, `flink-filesystems/`, `flink-formats/`, `flink-kubernetes/`, `flink-metrics/`, `flink-models/`, `flink-python/`, `flink-rpc/`, `flink-runtime-web/`, `flink-runtime/`, `flink-state-backends/`, `flink-table/`, `flink-yarn/`.
* **Configuration surface:** YAML cluster config (`config.yaml`), checkpoint/savepoint storage URIs, REST/Web UI TLS settings, and connector credentials.
* **Keybindings:** SQL Client terminal REPL shortcuts only.

---

## Developer Workflow Analysis

1. **Pin stable tags (`release-2.4.0` / `release-2.3.1`):** Track ASF security bulletins directly because GitHub Releases and Advisories APIs return `[]`.
2. **Disable unauthenticated JAR uploads on `flink-runtime-web/`:** Prevent arbitrary code execution through exposed JobManager dashboards.
3. **Encrypt checkpoints and savepoints:** Protect stateful snapshots containing sensitive stream payloads.
4. **Integrate externally from Sharbh:** Keep JVM stream processors outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,543` stars on `apache/flink` (`Apache-2.0`), stable Git tag `release-2.4.0`.
* **Checkpoint latency and TaskManager RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/flink` (ASF tracks CVEs externally on project security pages and mailing lists).
* **JobManager JAR upload risk:** Exposing `flink-runtime-web/` without authentication/network ACLs permits remote code submission by design.
* **User pain points:** Complex checkpoint/savepoint state upgrades, JVM/RocksDB memory tuning, and empty GitHub Releases/Advisories APIs.

---

## Architectural Trade-offs and Limitations

* **True event-time stateful streaming vs. ops complexity:** Exactly-once checkpoints and low-latency windowing make Flink a streaming leader, yet demand tuned JVM/state backends, careful savepoint migrations, and strict firewalling around JobManager REST endpoints.
* **External stream engine boundary:** Sharbh never embeds Flink; it models it strictly as an external `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Leading `Apache-2.0` stateful stream engine (`26,543` stars, tag `release-2.4.0`) with `flink-table/` and `flink-models/`. | Heavy JVM/checkpoint ops burden and empty GitHub Releases/Advisories APIs. |
| Rich module split (`flink-dstl/`, `flink-kubernetes/`, `flink-python/`, `flink-runtime-web/`). | Unauthenticated JobManager REST UI allows arbitrary JAR submission if exposed. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Apache-2.0` streaming peer alongside [Apache Kafka](../kafka/README.md) and [Apache Spark](../spark/README.md). | Lighter Rust/SQL streaming engines compete on lower ops overhead. |
| `flink-models/` opens streaming ML enrichment use cases outside ADE core. | Savepoint upgrade friction pushes simpler ETL teams to batch [Apache Spark](../spark/README.md) or [DuckDB](../duckdb/README.md). |

* **Strategic takeaway:** Keep Apache Flink as an external `Apache-2.0` `Interop` stream processor, enforcing JobManager REST isolation and ASF CVE tracking in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache Flink (`release-2.4.0`) | Apache Spark (`v4.3.0`) | Apache Kafka (`4.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary workload | Event-time stateful streaming | Unified batch + micro-batch | Durable commit log | Multi-surface Rust ADE |
| Runtime | Java JVM (+ PyFlink) | Scala / Java (+ PySpark) | Java / Scala `2.13.18` | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for always-on TaskManager RAM/CPU, checkpoint object storage, and streaming SRE ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Streaming data engineer:** Wants sub-second stateful windows, event-time watermarks, and exactly-once sinks over [Apache Kafka](../kafka/README.md).
* **ML/platform engineer:** Wants continuous feature pipelines and `flink-models/` integration on Kubernetes (`flink-kubernetes/`).
* **Security engineer:** Wants locked-down `flink-runtime-web/` REST endpoints and timely ASF advisory tracking.
* **Switching costs and lock-in:** Low for ANSI streaming SQL, high for custom `DataStream` state graphs and savepoint formats; operational friction drives simpler jobs toward [Apache Spark](../spark/README.md) or serverless SQL.

---

## STRIDE Threat Model

| Category | Risk in Apache Flink (`release-2.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauth JobManager REST access | Enforce mTLS/auth proxy before Web UI |
| **Tampering** | Malicious JAR upload to cluster | Disable web uploads in production |
| **Repudiation** | Unlogged job cancellations | Record job submission metadata externally |
| **Information Disclosure** | Unencrypted checkpoint snapshots | Enforce encryption on state buckets |
| **Denial of Service** | Unbounded keyed state growth | Audit state TTLs and backpressure alerts |
| **Elevation of Privilege** | Arbitrary PyFlink / UDF exec | Sandbox worker pods in `flink-kubernetes/` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed JobManager JAR upload | Critical | Low | Full cluster code execution | REST port/auth scan | Disable uploads; isolate behind auth proxy |
| Missed ASF CVE (empty GHSA API) | High | Medium | Unpatched runtime exposure | ASF bulletin watch | Upgrade to latest `2.4.x` / `2.3.x` tag |
| Checkpoint timeout / state explosion | High | Medium | Recovery stall / OOM | Checkpoint duration alert | Add state TTLs; tune `flink-dstl/` |
| Incompatible savepoint upgrade | Medium | Medium | Blocked release rollout | Staging restore test | Keep savepoint schema compatible |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Real-time fintech, fraud, telemetry, and enterprise streaming-platform teams. |
| **Positioning & Messaging** | Markets "stateful computations over data streams" (`flink.apache.org`, `release-2.4.0`). |
| **Distribution & Acquisition Channels** | Distributed via ASF mirrors, `apache/flink` (`26,543` stars), Docker, and Flink Kubernetes Operator. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); cloud providers and Ververica/Confluent monetize managed Flink (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Kafka-to-Flink streaming architectures feed enterprise managed-platform spend. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral ASF governance, event-time engine maturity, and PyFlink/`flink-table/` reach. |
| **Retention, Expansion & Risks** | Critical real-time pipelines retain teams; ops complexity drives managed-service migration. |

### Sharbh Counter-GTM Playbook

* **Disable unsafe web uploads:** Mirror `flink-runtime-web/` lessons by disabling arbitrary executable uploads on UI endpoints by default (`srx-policy`, `ADR-0008`).
* **External stream engine only:** Never embed JVM streaming runtimes inside `srxd`.
* **Advisory feed discipline:** Check ASF security bulletins directly when GitHub Advisories API returns `[]`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Flink Effective Today

* Sets the `Apache-2.0` stateful stream-processing benchmark (`26,543` stars, tag `release-2.4.0`) with `flink-table/`, `flink-dstl/`, `flink-kubernetes/`, `flink-python/`, and `flink-models/`.

### 2. How Sharbh Outperforms or Uses It

* **External streaming target:** Audits JobManager REST isolation, checkpoint encryption, and ASF advisory currency inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-JVM ADE core:** Keeps Sharbh event routing lightweight and pure Rust.
* **No empty-GHSA blind spot:** Flags off-GitHub ASF advisory tracking explicitly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving web dashboards capable of accepting unauthenticated executable JAR submissions.
* Shipping empty GitHub Releases and Advisories APIs that break automated scanners.
* Requiring heavy JVM/state-backend tuning for modest local data flows.

---

## Primary Sources

* [apache/flink Repository (Apache-2.0)](https://github.com/apache/flink)
* [Apache Flink Official Site](https://flink.apache.org/)
* [Apache Flink `release-2.4.0` Git Tag](https://github.com/apache/flink/releases/tag/release-2.4.0)

---

## Cross-References

* [Apache Spark Dossier](../spark/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [Apache Pulsar Dossier](../pulsar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
