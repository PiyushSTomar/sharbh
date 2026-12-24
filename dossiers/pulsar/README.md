# Apache Pulsar

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/pulsar](https://github.com/apache/pulsar) *(`pulsar.apache.org`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Java** core + **Go** (`pulsar-function-go/`) + **C++** (`pulsar-client-cpp/`) distributed pub-sub messaging platform (`bin/`, `conf/`, `deployment/`, `managed-ledger/`, `pip/`, `pulsar-broker/`, `pulsar-broker-auth-oidc/`, `pulsar-client/`, `pulsar-client-v5/`, `pulsar-client-cpp/`, `pulsar-function-go/`, `pulsar-functions/`, `pulsar-io/`, `pulsar-metadata/`, `pulsar-opentelemetry/`, `pulsar-proxy/`, `pulsar-transaction/`, `pulsar-websocket/`, `tiered-storage/`, `wireshark/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Pulsar** (`apache/pulsar`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/pulsar` | SPDX `Apache-2.0` | release `v5.0.2` | stars `15,403` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `pulsar`, `pulsar-admin`, `pulsar-client`, and broker/proxy tooling under `bin/` and `pulsar-client-tools/`. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless distributed messaging broker. |
| **IDE** | Partial | Repository includes `.idea/` project files; no official IDE extension. |
| **Web** | Partial | Exposes HTTP Admin API and `pulsar-websocket/`; web dashboards live externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Hostname verification default (`v5.0.2`, `PIP-273`, `#20453`):** Enables TLS hostname verification by default — verify broker certs carry matching SAN entries before upgrading.
* **Three active lines (`2026-12-22`):** Upstream released `v5.0.2`, `v4.2.6`, and `v4.0.15` simultaneously.
* **Wire-dissector tooling (`wireshark/`):** Repository ships a Wireshark dissector directory for inspecting binary broker frames.
* **External ASF advisory channel:** GitHub Security Advisories returns `[]` (`0` published GHSAs); Apache Software Foundation publishes CVEs at `pulsar.apache.org/security/`.

---

## Core Concepts and Technical Mechanisms

* **Separated compute and storage (`pulsar-broker/`, `managed-ledger/`):** Decouples stateless serving brokers from Apache BookKeeper log storage and `tiered-storage/`.
* **Multi-tenancy and geo-replication:** Isolates topics by tenant/namespace with built-in cross-cluster replication and `pulsar-proxy/` routing.
* **Functions, IO, and transactions (`pulsar-functions/`, `pulsar-io/`, `pulsar-transaction/`):** Supports lightweight stream transforms, connectors, and multi-topic transactions.
* **Polyglot clients (`pulsar-client-v5/`, `pulsar-client-cpp/`, `pulsar-function-go/`):** Ships Java v5, C++, and Go Function runtimes inside one repository.
* **Default TLS hostname verification (`v5.0.2`, `PIP-273`, `#20453`):** Hardens client-to-broker TLS against certificate mismatch spoofing.
* **Subscription-scoped internal stats (`v5.0.2`, `PIP-497`, `#27014`):** Exposes granular stats per subscription for persistent topics.
* **Request-frame memory accounting (`v5.0.2`, `PIP-499`, `#27155`):** Tracks inbound request-frame memory for broker backpressure and OOM prevention.
* **Scheduled delivery metadata (`v5.0.2`, `PIP-501`, `#27287`):** Propagates scheduled delivery metadata into Java Functions and IO records.
* **Replication observability and latency tracing (`v5.0.2`, `PIP-502`, `PIP-505`):** Adds Admin API replication observability (`#27472`) and per-`SEND` broker publish latency tracing (`#27795`).
* **Go Function security bumps (`v5.0.2`):** Updates `go-jose/v4` to `4.1.6` (`#27142`) and `klauspost/compress` to `1.20.2` (`#28008`) in `pulsar-function-go/`.
* **Why Sharbh uses it as Interop:** Sharbh checks TLS hostname verification (`PIP-273`), OIDC auth configs (`pulsar-broker-auth-oidc/`), and backpressure limits read-only inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`), keeping JVM/BookKeeper clusters external.

```mermaid
flowchart LR
    Pub["Producers / Consumers"] --> Proxy["pulsar-proxy / broker (v5.0.2, PIP-273)"]
    Proxy --> BK["managed-ledger (BookKeeper) + tiered-storage"]
    Proxy --> Srx["Sharbh srx-verify TLS and Policy Audit"]
```

---

## Release Notes and Feature Evolution

* **`v5.0.2` (`2026-12-22`, pushed `2026-12-24`, `15,403` stars, `Apache-2.0`):** Landed `PIP-273` default TLS hostname verification (`#20453`), `PIP-497` subscription stats (`#27014`), `PIP-499` request-frame memory accounting (`#27155`), `PIP-501` scheduled delivery metadata (`#27287`), `PIP-502` replication observability (`#27472`), `PIP-505` per-`SEND` publish latency tracing (`#27795`), and `pulsar-function-go` bumps (`go-jose/v4` `4.1.6`, `klauspost/compress` `1.20.2`).
* **Coordinated maintenance lines:** `v4.2.6` and `v4.0.15` also shipped on `2026-12-22`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `bin/`, `conf/`, `deployment/`, `managed-ledger/`, `pip/`, `pulsar-broker/`, `pulsar-broker-auth-oidc/`, `pulsar-client-v5/`, `pulsar-client-cpp/`, `pulsar-function-go/`, `pulsar-functions/`, `pulsar-io/`, `pulsar-metadata/`, `pulsar-opentelemetry/`, `pulsar-proxy/`, `pulsar-transaction/`, `tiered-storage/`, `LICENSE` (`Apache-2.0`).
* **Key settings:** TLS hostname verification (`PIP-273`), request-frame memory limits (`PIP-499`), OIDC/Athenz/SASL auth plugins, and tiered-storage S3 sinks (such as [RustFS](../rustfs/README.md)).
* **Keybindings:** None (CLI, Admin HTTP API, and binary wire protocol).

---

## Developer Workflow Analysis

1. **Audit broker TLS SANs before `v5.0.2`:** `PIP-273` enables hostname verification by default (`#20453`), breaking mismatched self-signed certs.
2. **Track backpressure memory budgets:** Enable `PIP-499` request-frame accounting (`#27155`) to prevent broker OOM spikes.
3. **Wire OpenTelemetry metrics:** Collect `pulsar-opentelemetry/` exports via [OpenTelemetry Operator](../opentelemetry-operator/README.md) or Prometheus.
4. **Check ASF security page explicitly:** GitHub Advisories stays empty (`[]`), so verify CVEs on `pulsar.apache.org/security/`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `15,403` stars on `apache/pulsar` (`Apache-2.0`), active `v5.0.2`, `v4.2.6`, and `v4.0.15` lines.
* **Broker throughput and BookKeeper tail latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs on GitHub; ASF coordinates CVEs externally at `pulsar.apache.org/security/`).
* **`v5.0.2` security hardening:** `PIP-273` enables TLS hostname verification by default (`#20453`); `pulsar-function-go` updates `go-jose/v4` `4.1.6` (`#27142`) and `klauspost/compress` `1.20.2` (`#28008`).
* **User pain points:** Multi-tier operational complexity (Brokers + BookKeeper + metadata store), JVM tuning, and cert migration when adopting `PIP-273`.

---

## Architectural Trade-offs and Limitations

* **Tiered multi-tenant storage vs. multi-component ops:** Decoupling brokers from BookKeeper yields elastic storage and geo-replication, yet demands more moving parts than single-binary brokers or [RabbitMQ](../rabbitmq/README.md).
* **External target only:** Sharbh embeds zero JVM or BookKeeper services inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` messaging platform (`15,403` stars, `v5.0.2`) separating compute from BookKeeper storage. | Higher operational topology cost (broker + BookKeeper + metadata + proxy) than single-tier brokers. |
| Strong `v5.0.2` hardening: default TLS hostname check (`PIP-273`) and frame memory backpressure (`PIP-499`). | GitHub Advisories API stays empty (`[]`), requiring external ASF security page checks. |

| Opportunities | Threats |
| :--- | :--- |
| Tiered storage pairs cleanly with `Apache-2.0` [RustFS](../rustfs/README.md) for long-retention streams. | [Strimzi](../strimzi/README.md) (Kafka KRaft) removes ZooKeeper and owns larger mindshare. |
| Multi-tenancy and `pulsar-opentelemetry/` fit regulated enterprise event backbones. | Teams exiting [Redpanda](../redpanda/README.md) (`BSL-1.1`) may pick Kafka/Strimzi over Pulsar complexity. |

* **Strategic takeaway:** Keep Apache Pulsar strictly as external `Apache-2.0` `Interop`, enforcing `PIP-273` TLS verification and `PIP-499` memory bounds in `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Apache Pulsar (`v5.0.2`) | Strimzi / Kafka (`Interop`) | RabbitMQ (`v4.4.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MPL-2.0` (external) | Clean-room `Apache-2.0` core |
| Storage model | Broker + BookKeeper + tiered | KRaft log brokers | Raft quorum queues | Local append-only store |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; BookKeeper, metadata clusters, and JVM ops raise footprint compared to lean brokers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Streaming platform engineer:** Wants multi-tenant pub-sub, queued + streaming consumption, and tiered object storage.
* **Security operator:** Wants default TLS hostname verification (`PIP-273`) and OIDC auth (`pulsar-broker-auth-oidc/`).
* **SRE team:** Wants request-frame backpressure (`PIP-499`) and per-`SEND` latency tracing (`PIP-505`).
* **Switching costs and lock-in:** High once BookKeeper layouts, Pulsar Functions, and custom wire protocols ship; multi-component ops churn drives teams toward KRaft Kafka ([Strimzi](../strimzi/README.md)) or [RabbitMQ](../rabbitmq/README.md).

---

## STRIDE Threat Model

| Category | Risk in Apache Pulsar (`v5.0.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Disabled hostname check (`< PIP-273`) | Require `v5.0.2+` default verification (`#20453`) |
| **Tampering** | Unvalidated JWT/JOSE tokens in Go Functions | Pin `go-jose/v4` `4.1.6+` (`#27142`) |
| **Repudiation** | Unlogged cross-cluster replication changes | Track Admin API policies in Git PRs |
| **Information Disclosure** | Over-broad tenant/namespace ACLs | Audit OIDC and tenant isolation in `srx-policy` |
| **Denial of Service** | Inbound frame OOM (`< PIP-499`) | Enforce `PIP-499` frame accounting (`#27155`) |
| **Elevation of Privilege** | Outdated `klauspost/compress` (`pulsar-function-go`) | Pin `v5.0.2+` (`#28008`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mismatched broker TLS SANs (`PIP-273`) | High | Medium | Client disconnect on upgrade | TLS handshake errors | Issue certs with valid SANs before upgrade |
| Inbound frame broker OOM (`< PIP-499`) | High | Medium | Broker restart loop | Heap/OOM metrics | Upgrade to `v5.0.2+` and tune budgets |
| Missed ASF CVE (empty GHSA feed) | Medium | Low | Unpatched broker exposure | ASF security feed check | Monitor `pulsar.apache.org/security/` |
| BookKeeper metadata drift | High | Low | Partition unavailability | Replication alerts (`PIP-502`) | Restore metadata and verify ledgers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Large enterprises needing multi-tenant streaming, queuing, and geo-replication under `Apache-2.0`. |
| **Positioning & Messaging** | Markets "distributed pub-sub messaging system" (`pulsar.apache.org`, `v5.0.2`) under ASF `Apache-2.0`. |
| **Distribution & Acquisition Channels** | Distributed via `apache/pulsar` (`15,403` stars), Maven, Helm, Docker, and ASF mirrors. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); third-party vendors sell managed clouds (`Undisclosed` project ARR). |
| **Sales Motion & Adoption Loop** | Technical evaluation: teams needing both Kafka-style logs and RabbitMQ-style queues consolidate on Pulsar. |
| **Ecosystem, Partnerships & Moats** | ASF governance, separated BookKeeper architecture, and polyglot client suite. |
| **Retention, Expansion & Risks** | Multi-tenant isolation retains fleets; ops weight and Kafka KRaft competition remain risks. |

### Sharbh Counter-GTM Playbook

* **External messaging target:** Audit `PIP-273` TLS, `PIP-499` backpressure, and OIDC auth configs read-only in `srx-verify`.
* **Zero JVM runtime coupling:** Keep brokers, proxies, and BookKeeper outside `srxd` (`ADR-0008`).
* **Transparent security tracking:** Check ASF advisories explicitly rather than relying only on GitHub GHSAs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Pulsar Effective Today

* Combines multi-tenant pub-sub, queued messaging, and BookKeeper tiered storage under `Apache-2.0` (`v5.0.2`, `15,403` stars).

### 2. How Sharbh Outperforms or Uses It

* **Default-strict TLS lesson:** Sharbh enables TLS hostname verification from day one (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), matching `PIP-273`.
* **Frame-level backpressure:** Mirrors `PIP-499` request-frame memory accounting inside Rust daemon RPC queues.
* **External interop only:** Connects as an optional enterprise event sink without bundling JVM/BookKeeper stacks.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping with TLS hostname verification disabled by default before `PIP-273` (`#20453`).
* Allowing unbounded inbound request frames to exhaust broker heap (`#27155`).
* Requiring four coupled server tiers (broker, proxy, BookKeeper, metadata) for local development.

---

## Primary Sources

* [apache/pulsar Repository (Apache-2.0)](https://github.com/apache/pulsar)
* [Apache Pulsar Official Website](https://pulsar.apache.org/)
* [Apache Pulsar `v5.0.2` Release Notes](https://github.com/apache/pulsar/releases/tag/v5.0.2)
* [Apache Pulsar Security Advisories](https://pulsar.apache.org/security/)

---

## Cross-References

* [Strimzi Dossier](../strimzi/README.md)
* [RabbitMQ Dossier](../rabbitmq/README.md)
* [Redpanda Dossier](../redpanda/README.md)
* [RustFS Dossier](../rustfs/README.md)
* [OpenTelemetry Operator Dossier](../opentelemetry-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
