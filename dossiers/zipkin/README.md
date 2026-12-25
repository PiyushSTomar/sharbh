# Zipkin

* **Category:** Section 9. Telemetry, Logging & Observability Backends
* **Source / Distribution:** [openzipkin/zipkin](https://github.com/openzipkin/zipkin) *(`zipkin.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** distributed tracing backend and collector (`.github/`, `.mvn/`, `benchmarks/`, `build-bin/`, `docker/`, `src/`, `zipkin-collector/`, `zipkin-junit5/`, `zipkin-lens/`, `zipkin-server/`, `zipkin-storage/`, `zipkin-tests/`, `zipkin/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zipkin** (`openzipkin/zipkin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openzipkin/zipkin` | SPDX `Apache-2.0` | release `3.6.1` | stars `17,478` | pushed `2026-12-05` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Executable `zipkin-server` JAR and Docker launcher (`zipkin-server/`, `docker/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless JVM trace collector and web server. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in `zipkin-lens/` React trace search and dependency-graph web UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive `zipkin-lens/` web view. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `twitter/zipkin` redirects on GitHub to `openzipkin/zipkin`.
* **Slow steady release cadence:** `3.6.1` (`2026-04-08`), `3.6.0` (`2026-03-23`), and `3.5.1` (`2025-04-27`).
* **Dependency refresh (`3.6.1`):** Updates Netty to `4.2.12.Final` (`#3831`), updates Armeria, adds `flatten-maven-plugin` (`#3825`), and refreshes Docker images (`#3824`).
* **GitHub Advisories API:** Returns `[]` on `openzipkin/zipkin`.

---

## Core Concepts and Technical Mechanisms

* **Core trace model (`zipkin/`):** Defines classic Zipkin JSON/Thrift/Protobuf span schemas and lightweight Java data structures with low dependency overhead.
* **Collector transports (`zipkin-collector/`):** Accepts spans over HTTP, Kafka, RabbitMQ, and ActiveMQ backends with asynchronous batching.
* **Pluggable storage (`zipkin-storage/`):** Supports in-memory testing plus external [Apache Cassandra](../cassandra/README.md) and search backends.
* **Armeria/Netty server (`zipkin-server/`):** Bundles collector endpoints, query API, and UI serving into one self-contained JAR (`Netty 4.2.12.Final` in `3.6.1`).
* **Zipkin Lens UI (`zipkin-lens/`):** Ships an integrated web interface for trace timelines, latency filters, and service-dependency graphs.
* **JUnit 5 test harness (`zipkin-junit5/`, `zipkin-tests/`):** Provides drop-in mock collector rules for automated integration tests.
* **Benchmarks & packaging (`benchmarks/`, `build-bin/`, `docker/`):** Tracks span-decoding performance and publishes container images.
* **OpenTelemetry interop:** Receives traces exported from OTel Collectors via Zipkin exporters, though OpenTelemetry (`OTLP`) has largely overtaken Zipkin's native instrumentation.
* **Maven Central modernization (`3.6.1`, `#3825`):** Adds `flatten-maven-plugin` for Sonatype Central Portal publishing and cleans stale BOM warnings (`#3826`).
* **JVM backend vs. Rust telemetry:** Runs as a dedicated external tracing server outside Sharbh's lightweight `Apache-2.0` local daemon.
* **Why Sharbh uses it as Interop:** Sharbh emits vendor-neutral `OTLP` from `srx-telemetry`, treating external Zipkin servers strictly as optional downstream `Interop` trace sinks (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Apps["OTel Collector / B3 Clients"] --> Col["zipkin-collector 3.6.1 (Apache-2.0)"]
    Col --> Srv["zipkin-server (Netty 4.2.12.Final)"]
    Srv --> Store["zipkin-storage (Memory / Cassandra)"]
    Srv --> UI["zipkin-lens Web UI"]
    OTLP["Sharbh srx-telemetry (OTLP)"] --> Apps
```

---

## Release Notes and Feature Evolution

* **`3.6.1` (`2026-04-08`, pushed `2026-12-05`, `17,478` stars, `Apache-2.0`):** Updates Netty to `4.2.12.Final` (`#3831`), updates Armeria, adds `flatten-maven-plugin` for Sonatype Central Portal (`#3825`), removes stale BOM warning (`#3826`), and switches to updated Docker images (`#3824`).
* **Preceding releases:** `3.6.0` (`2026-03-23`) and `3.5.1` (`2025-04-27`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `benchmarks/`, `build-bin/`, `docker/`, `src/`, `zipkin/`, `zipkin-collector/`, `zipkin-junit5/`, `zipkin-lens/`, `zipkin-server/`, `zipkin-storage/`, `zipkin-tests/`.
* **Configuration surface:** Environment variables (`STORAGE_TYPE`, `QUERY_ENABLED`, `COLLECTOR_*`, `MEM_MAX_SPANS`) and JVM heap flags.
* **Keybindings:** Browser `zipkin-lens/` search and filter shortcuts only.

---

## Developer Workflow Analysis

1. **Pin `3.6.1+`:** Pull updated `Netty 4.2.12.Final`, Armeria, and base Docker images.
2. **Bridge via OTel Collector (`OTLP`):** Keep application instrumentation on neutral `OTLP` instead of Zipkin-only SDKs.
3. **Restrict query UI and ingestion ports:** Add external TLS/auth proxies because `zipkin-server` ships minimal built-in auth.
4. **Keep JVM collectors external:** Never embed `zipkin-server` inside Sharbh (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,478` stars on `openzipkin/zipkin` (`Apache-2.0`), latest release `3.6.1`.
* **Span ingest rate and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `openzipkin/zipkin`.
* **Minimal built-in auth:** Expects external reverse proxies/mTLS to protect `zipkin-lens/` and span-ingest endpoints.
* **User pain points:** Slower feature velocity than [Jaeger](../jaeger/README.md) or OTel-native stacks, traces-only scope (no metrics/logs), and JVM memory overhead.

---

## Architectural Trade-offs and Limitations

* **Simple single-JAR tracer vs. observability breadth:** Packing collector, query API, and `zipkin-lens/` into one Java server makes tracing easy to stand up, yet offers traces only (no metrics/logs/profiles) and lags OTLP-first backends in active ecosystem velocity.
* **External sink boundary:** Sharbh never embeds Zipkin; `srx-telemetry` emits neutral `OTLP`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature, zero-bloat `Apache-2.0` single-JAR tracer (`17,478` stars, `3.6.1`) with `zipkin-lens/`. | Traces-only scope, slower release cadence (`2025-04` to `2026-04`), and minimal built-in auth. |
| Broad B3 header legacy adoption and clean `zipkin-junit5/` test support. | JVM heap overhead; OTLP-native backends dominate new observability deployments. |

| Opportunities | Threats |
| :--- | :--- |
| Seamless read/sink target for teams running legacy B3 tracing via OTel Collector bridges. | [Jaeger](../jaeger/README.md), [Grafana Alloy](../alloy/README.md), and OTLP-native suites absorb new installs. |
| Cleanly keeps `srx-telemetry` vendor-neutral across legacy and modern trace sinks. | Aging Netty/JVM maintenance cadence risks security lag if maintainers slow further. |

* **Strategic takeaway:** Keep Zipkin as an optional `Apache-2.0` `Interop` downstream trace sink fed via neutral `OTLP` bridges, never linking Zipkin SDKs into Sharbh core.

---

## Competitive Positioning and TCO

| Dimension | Zipkin (`3.6.1`) | Jaeger (`Interop`) | Grafana Alloy (`v1.23.0`) | Sharbh Core (`srx-telemetry`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Telemetry pillars | Traces only | Traces (+ OTLP) | Metrics/logs/traces | Neutral OTLP emitter |
| Runtime | Java (Netty/Armeria) | Go | Go (`go 1.27.5`) | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for JVM hosting, storage backends (`Cassandra`), and external auth proxies.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Legacy microservices team:** Wants a simple single-JAR `Apache-2.0` trace collector matching existing B3 header propagation.
* **QA/backend engineer:** Wants `zipkin-junit5/` mock trace assertions in CI suites.
* **Observability architect:** Wants to route existing Zipkin UIs alongside modern OTLP pipelines with minimal migration friction.
* **Switching costs and lock-in:** Low when emitting `OTLP` through an OTel Collector, moderate for codebases hardcoded to B3/Zipkin SDKs; traces-only scope drives churn toward [Jaeger](../jaeger/README.md) or unified OTel stacks.

---

## STRIDE Threat Model

| Category | Risk in Zipkin (`3.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated span ingestion | Place behind mTLS/auth reverse proxy |
| **Tampering** | Forged trace spans on open port | Isolate collector inside private VPC |
| **Repudiation** | Dropped spans under heap pressure | Emit structured local logs in `srx-telemetry` |
| **Information Disclosure** | Exposed `zipkin-lens/` trace payloads | Redact tokens before emitting spans |
| **Denial of Service** | Unbounded `MEM_MAX_SPANS` / spam | Bound retention and ingress rate limits |
| **Elevation of Privilege** | Outdated Netty/JVM dependencies | Pin `3.6.1+` (`Netty 4.2.12.Final`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed `zipkin-lens/` without auth | High | Medium | Sensitive span/URL leak | Ingress auth scan | Place behind SSO/mTLS proxy |
| In-memory span loss on restart | Medium | High | Missing trace history | Storage config check | Use external durable storage (`Cassandra`) |
| Collector OOM on trace spike | Medium | Medium | Dropped telemetry spans | Heap/GC alert | Cap `MEM_MAX_SPANS` and sample traces |
| Stale Netty/Armeria dependency | Medium | Low | Network parser exposure | SBOM scan | Upgrade to `3.6.1+` and monitor releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Java/Spring teams and legacy B3-instrumented organizations running lightweight tracing. |
| **Positioning & Messaging** | Markets "a distributed tracing system" (`zipkin.io`, `3.6.1`). |
| **Distribution & Acquisition Channels** | Distributed via `openzipkin/zipkin` (`17,478` stars), Docker Hub, and Maven Central. |
| **Pricing, Packaging & Monetization** | Pure community `Apache-2.0` OSS (`$0`); no single commercial SaaS gatekeeper. |
| **Sales Motion & Adoption Loop** | Spring/Brave ecosystem defaults and single-JAR simplicity sustain legacy installs. |
| **Ecosystem, Partnerships & Moats** | Historic Twitter lineage, B3 propagation ubiquity, and `zipkin-junit5/` convenience. |
| **Retention, Expansion & Risks** | Low maintenance cost retains legacy apps; OpenTelemetry (`OTLP`) absorbs greenfield growth. |

### Sharbh Counter-GTM Playbook

* **OTLP-first telemetry:** Emit standard `OTLP` from `srx-telemetry` so operators bridge to Zipkin, [Jaeger](../jaeger/README.md), or [Grafana Alloy](../alloy/README.md) freely (`ADR-0008`).
* **Zero secrets in spans:** Redact bearer tokens and local paths before exporting any trace span.
* **Pure-Rust emission:** Keep tracing lightweight with zero JVM dependency inside Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Zipkin Effective Today

* Offers a straightforward, single-JAR `Apache-2.0` distributed tracer (`17,478` stars, `3.6.1`) with `zipkin-lens/` and `zipkin-junit5/`.

### 2. How Sharbh Outperforms or Uses It

* **Neutral `OTLP` output:** Targets external Zipkin servers optionally via OTel Collector translation with zero Zipkin SDK coupling (`srx-telemetry`, `srx-policy`, `ADR-0008`).
* **Redacted local spans:** Strips credentials and PII before any trace exits `srxd`.
* **Full multi-pillar future:** Avoids traces-only silo limitations by keeping telemetry schema-neutral.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping network-exposed trace query UIs with minimal default authentication.
* Coupling instrumentation to legacy vendor-specific formats instead of `OTLP`.
* Running a JVM server for workstation-scale trace inspection.

---

## Primary Sources

* [openzipkin/zipkin Repository (Apache-2.0)](https://github.com/openzipkin/zipkin)
* [Zipkin Official Site](https://zipkin.io/)
* [Zipkin `3.6.1` Release Notes](https://github.com/openzipkin/zipkin/releases/tag/3.6.1)

---

## Cross-References

* [Jaeger Dossier](../jaeger/README.md)
* [Grafana Alloy Dossier](../alloy/README.md)
* [Logstash Dossier](../logstash/README.md)
* [Apache Cassandra Dossier](../cassandra/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
