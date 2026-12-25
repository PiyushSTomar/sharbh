# Apache ActiveMQ

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/activemq](https://github.com/apache/activemq) *(`activemq.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Java** multi-protocol message broker (`activemq-broker/`, `activemq-client/`, `activemq-amqp/`, `activemq-mqtt/`, `activemq-stomp/`, `activemq-http/`, `activemq-jaas/`, `activemq-jaas-oauth2/`, `activemq-kahadb-store/`, `activemq-jdbc-store/`, `activemq-opentelemetry/`, `activemq-prometheus/`, `activemq-openwire-legacy/`, `activemq-web-console/`, `helm/`, `THREAT_MODEL.md`, `SECURITY.md`, `AGENTS.md`, `pom.xml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache ActiveMQ** (`apache/activemq`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/activemq` | SPDX `Apache-2.0` | release `activemq-6.4.1` | stars `2,464` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Broker startup, queue admin, and diagnostic CLI inside `assembly/` and `activemq-console/`. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless JVM message broker with web console. |
| **IDE** | Partial | Ships `AGENTS.md`, `pom.xml`, and standard JMS/AMQP client modules. |
| **Web** | Full | Ships `activemq-web-console/` and `activemq-web/` admin/REST interfaces. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | Admin console targets desktop browsers. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,464` stars, `1,608` forks, and `75` open issues on `apache/activemq` (ASF tracks primary backlog in Jira).
* **Dual active release lines:** Ships both `activemq-6.4.1` (`2026-12-20`) and `activemq-5.19.13` (`2026-12-20`) on the same day.
* **Explicit threat model:** Repository root ships `THREAT_MODEL.md` alongside `SECURITY.md`, `KEYS`, and `.ratignore`.
* **Modern observability modules:** Includes `activemq-opentelemetry/`, `activemq-prometheus/`, and `activemq-jaas-oauth2/`.

---

## Core Concepts and Technical Mechanisms

* **Core JMS broker (`activemq-broker/`, `activemq-client/`):** Routes queues, topics, selectors, and durable subscriptions across Java and polyglot clients.
* **Multi-protocol adapters (`activemq-amqp/`, `activemq-mqtt/`, `activemq-stomp/`, `activemq-http/`):** Bridges AMQP, MQTT, STOMP, and HTTP messaging over shared destinations.
* **Legacy OpenWire surface (`activemq-openwire-legacy/`, `activemq-openwire-generator/`):** Demands strict network isolation and deserialization allowlists to limit historical RCE risks.
* **Persistence engines (`activemq-kahadb-store/`, `activemq-jdbc-store/`):** Stores durable messages inside KahaDB journals or relational databases.
* **Auth & OAuth2 (`activemq-jaas/`, `activemq-jaas-oauth2/`, `activemq-shiro/`):** Enforces JAAS, OAuth2, and role-based destination ACLs.
* **Observability (`activemq-opentelemetry/`, `activemq-prometheus/`):** Exports broker queue depth, lag, and JVM metrics via OTel and Prometheus.
* **Web admin console (`activemq-web-console/`, `activemq-web-demo/`):** Provides queue inspection/purge UI; remove demo apps and lock down admin auth in production.
* **OSGi & pooling (`activemq-osgi/`, `activemq-karaf/`, `activemq-pool/`, `activemq-jms-pool/`):** Supports legacy enterprise Java containers and connection pooling.
* **Threat model & packaging (`THREAT_MODEL.md`, `helm/`, `bom/`, `assembly/`):** Documents trust assumptions, Kubernetes Helm charts, and Maven BOMs.
* **Security & agent docs (`SECURITY.md`, `AGENTS.md`, `NOTICE`, `pom.xml`):** Guides ASF disclosure and Maven multi-module builds.
* **Why Sharbh uses it as Interop:** Sharbh never embeds a JVM broker inside `srxd`; it interacts externally with pinned `6.4.1+` / `5.19.13+` brokers, disables legacy OpenWire exposure, locks down `activemq-web-console/`, enforces TLS + JAAS/OAuth2 auth, and keeps broker credentials inside `srx-vault` (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    Client["Sharbh / External Service"] --> TLS["TLS + JAAS / OAuth2 Gate"]
    TLS --> Broker["activemq-broker (AMQP / MQTT / STOMP)"]
    Broker --> Store["KahaDB / JDBC Store"]
    Legacy["openwire-legacy / web-console"] -.-> Lock["Isolated / Disabled"]
    Vault["srx-vault Broker Creds"] --> TLS
```

---

## Release Notes and Feature Evolution

* **`activemq-6.4.1` (`2026-12-20`, pushed `2026-12-25`, `2,464` stars, `Apache-2.0`):** Latest patch release in the Jakarta-aligned `6.x` line.
* **`activemq-5.19.13` (`2026-12-20`):** Parallel maintenance release for legacy `5.x` JMS estates.
* **`activemq-5.19.12` (`2026-10-22`):** Preceding patch in the `5.19.x` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config & deploy files:** `pom.xml`, `bom/`, `helm/`, `etc/`, and `activemq.xml` broker descriptors.
* **Security controls:** Enforce TLS on all transports, configure `activemq-jaas/` or `activemq-jaas-oauth2/`, remove `activemq-web-demo/`, and isolate OpenWire ports.
* **Keybindings:** Browser navigation inside `activemq-web-console/` only.

---

## Developer Workflow Analysis

1. **Pin current line:** Require `activemq-6.4.1+` (or `5.19.13+` for legacy JMS) inside `srx-verify`.
2. **Disable risky legacy paths:** Restrict OpenWire ports, remove `activemq-web-demo/`, and lock down `activemq-web-console/`.
3. **Enable TLS & OAuth2:** Turn on transport TLS with `activemq-jaas-oauth2/` and broker secrets stored in `srx-vault`.
4. **Monitor via OTel:** Collect broker metrics through `activemq-opentelemetry/` without embedding JVM runtimes in `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,464` stars, `1,608` forks, and `75` open GitHub issues on `apache/activemq` (`Apache-2.0`).
* **Queue throughput, KahaDB recovery time, and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `THREAT_MODEL.md`, `SECURITY.md`, ASF announcements (`security@apache.org`), and NVD for current CVEs (no CVEs invented).
* **OpenWire deserialization history:** ActiveMQ Classic ecosystems carry high scrutiny around OpenWire marshalling and `ObjectMessage` deserialization if exposed untrusted.
* **Web console & demo exposure:** Default or exposed `activemq-web-console/` / `activemq-web-demo/` routes allow unauthorized queue purging and message tampering.
* **User pain points:** Dual `5.x` vs. `6.x` Jakarta transition complexity, KahaDB journal compaction tuning, and heavy JVM footprint compared to lightweight C/Rust brokers.

---

## Architectural Trade-offs and Limitations

* **Broad legacy protocol compatibility vs. JVM & OpenWire risk:** Supporting JMS, OpenWire, AMQP, MQTT, and STOMP keeps enterprise estates running, yet expands deserialization and admin attack surfaces.
* **External message broker:** Sharbh keeps ActiveMQ strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature ASF `Apache-2.0` broker (`activemq-6.4.1`, `5.19.13`) with `THREAT_MODEL.md`. | Heavy JVM footprint and legacy OpenWire deserialization surface. |
| Ships `activemq-opentelemetry/`, `activemq-jaas-oauth2/`, and `helm/`. | Dual `5.x`/`6.x` branches and modest GitHub stars (`2,464`) vs. `RabbitMQ`/`Kafka`. |

| Opportunities | Threats |
| :--- | :--- |
| Supports enterprise JMS/AMQP estates modernizing onto `6.4.x` + OTel. | `RabbitMQ`, `Kafka`, `Pulsar`, and `NATS` capture most greenfield messaging. |
| Explicit `THREAT_MODEL.md` helps regulated security reviews. | Exposed OpenWire or web-console ports invite severe RCE/takeover incidents. |

* **Strategic takeaway:** Keep Apache ActiveMQ strictly as a hardened external `Interop` broker (`6.4.1+` / `5.19.13+`), isolating OpenWire, locking `activemq-web-console/`, and storing creds in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Apache ActiveMQ (`6.4.1`) | Mosquitto (`v2.1.4`) | Kuma (`v3.0.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `EPL-2.0 OR BSD-3-Clause` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Multi-protocol JMS broker | Lightweight C MQTT broker | Envoy service mesh | Multi-surface Rust ADE |
| Runtime | Java (JVM) | C | Go + Envoy | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund JVM broker HA pairs, shared/replicated KahaDB or JDBC storage, TLS/OAuth2 setup, and `5.x -> 6.x` migration labor.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise Java engineer:** Wants drop-in `Apache-2.0` JMS/AMQP/STOMP compatibility for existing Spring and Jakarta services.
* **Platform developer:** Wants unified MQTT + AMQP + OpenTelemetry support inside one broker.
* **Security operator:** Wants isolated OpenWire ports, removed demo apps, TLS, and JAAS/OAuth2 auth.
* **Switching costs and lock-in:** High for legacy JMS `ObjectMessage` clients and OpenWire topologies; standard AMQP/MQTT eases greenfield migrations.

---

## STRIDE Threat Model

| Category | Risk in Apache ActiveMQ (`6.4.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Anonymous broker or weak basic auth | Enforce TLS + `activemq-jaas-oauth2/` |
| **Tampering** | Exposed `activemq-web-console/` queue edits | Restrict admin UI to private SSO/VPN |
| **Repudiation** | Shared broker credentials across services | Issue per-client creds via `srx-vault` |
| **Information Disclosure** | Plaintext AMQP/MQTT/OpenWire traffic | Require TLS on every listener |
| **Denial of Service** | Slow consumers exhaust KahaDB/memory | Set memory/store limits and producer flow control |
| **Elevation of Privilege** | Legacy OpenWire deserialization abuse | Isolate OpenWire; ban untrusted `ObjectMessage` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed OpenWire deserialization RCE | Critical | Low | Broker JVM host compromise | Port/version audit | Isolate OpenWire; patch to `6.4.1+`/`5.19.13+` |
| Open `activemq-web-console/` or demo | High | Medium | Queue wipe or message spoof | HTTP auth scan | Remove demo; enforce SSO/RBAC |
| KahaDB journal corruption/fill | High | Medium | Broker stall / lost durability | Disk/store alerts | Tune limits and restore backup |
| `5.x -> 6.x` Jakarta API break | Medium | Medium | Client startup failure | Integration test | Migrate client deps to `jakarta.jms` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises operating legacy JMS, Karaf/OSGi, Spring, and hybrid AMQP/MQTT systems. |
| **Positioning & Messaging** | Markets mature multi-protocol `Apache-2.0` messaging (`activemq.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via ASF releases, `apache/activemq` (`2,464` stars), Maven, and Helm. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); third-party vendor support pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Existing Java enterprise estates drive maintenance upgrades across `5.19.x` and `6.4.x`. |
| **Ecosystem, Partnerships & Moats** | Deep JMS heritage, multi-protocol bridges, and clean ASF `Apache-2.0` governance. |
| **Retention, Expansion & Risks** | Legacy JMS lock-in retains estates; modern teams favor `Kafka`, `Pulsar`, or `NATS`. |

### Sharbh Counter-GTM Playbook

* **Zero unsafe deserialization:** Use typed JSON/Protobuf/Cap'n Proto messages inside Sharbh instead of Java `ObjectMessage` (`ADR-0008`).
* **Least-privilege broker creds:** Manage external messaging credentials strictly inside `srx-vault`.
* **Light pure-Rust IPC:** Keep local daemon messaging pure Rust without JVM broker overhead.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache ActiveMQ Effective Today

* Maintains mature `Apache-2.0` JMS, AMQP, MQTT, and STOMP support (`activemq-6.4.1`, `5.19.13`) plus `activemq-opentelemetry/` and `THREAT_MODEL.md`.

### 2. How Sharbh Outperforms or Uses It

* **Hardened external interop:** Connects only via TLS + JAAS/OAuth2 with broker creds in `srx-vault` and `srx-verify` checks on pinned releases (`ADR-0008`).
* **Legacy surface lockdown:** Audits isolated OpenWire ports and disabled `activemq-web-demo/` / locked `activemq-web-console/`.
* **Zero JVM broker in `srxd`:** Keeps Sharbh's core fast and pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Legacy OpenWire or Java `ObjectMessage` deserialization attack surfaces.
* Shipping demo web consoles alongside production broker binaries.
* Heavy JVM + KahaDB operational complexity for local developer IPC.

---

## Primary Sources

* [apache/activemq Repository (Apache-2.0)](https://github.com/apache/activemq)
* [Apache ActiveMQ Official Site](https://activemq.apache.org)
* [Apache ActiveMQ `activemq-6.4.1` Release](https://github.com/apache/activemq/releases/tag/activemq-6.4.1)
* [Apache ActiveMQ `THREAT_MODEL.md`](https://github.com/apache/activemq/blob/main/THREAT_MODEL.md)
* [Apache Security Advisories Overview](https://www.apache.org/security/)

---

## Cross-References

* [Mosquitto Dossier](../mosquitto/README.md)
* [Apache Kafka Dossier](../kafka/README.md)
* [RabbitMQ Dossier](../rabbitmq/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
