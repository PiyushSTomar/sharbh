# RabbitMQ

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [rabbitmq/rabbitmq-server](https://github.com/rabbitmq/rabbitmq-server) *(`www.rabbitmq.com`)*
* **Access & License:** Open-source copyleft, **`MPL-2.0`** (`LICENSE`, `LICENSE-MPL-RabbitMQ`; OCF files `Apache-2.0`, external server only)
* **Language / Stack:** **Erlang/OTP `27.0+`** message broker supporting AMQP `0-9-1`, AMQP `1.0`, MQTT, STOMP, and Streams (`.github/`, `.oss-scanner/`, `deps/`, `docs/`, `mk/`, `packaging/`, `release-notes/`, `scripts/`, `selenium/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RabbitMQ** (`rabbitmq/rabbitmq-server`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rabbitmq/rabbitmq-server` | SPDX `NOASSERTION` | release `v4.4.2` | stars `14,025` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rabbitmq-server`, `rabbitmqctl`, `rabbitmq-diagnostics`, and `rabbitmqadmin` tools (`packaging/`). |
| **TUI** | None | CLI tables and structured JSON diagnostics only. |
| **Desktop GUI** | None | Headless broker with browser management plugin. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in management plugin UI and HTTP API for queues, vhosts, policies, and connections. |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive management UI; desktop-oriented UX. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict Erlang/OTP floor (`v4.4.2`):** Requires Erlang/OTP `27.0+`; nodes fail to start on older Erlang releases.
* **Maintenance branch:** Upstream maintains `v4.3.9` (`2026-12-14`) alongside `v4.4.2` (`2026-12-14`).
* **`MPL-2.0` external-only boundary:** Core broker and tier-1 plugins use `MPL-2.0` (`LICENSE-MPL-RabbitMQ`); Sharbh uses zero linked code and treats RabbitMQ strictly as an external network broker.
* **GitHub `language` quirk:** GitHub classifies the umbrella repo as JavaScript from web/selenium assets, while the broker runtime is Erlang/OTP.

---

## Core Concepts and Technical Mechanisms

* **Multi-protocol Erlang/OTP broker (`deps/`):** Runs AMQP `0-9-1`, AMQP `1.0`, MQTT, STOMP, and Streams on Erlang/OTP `27.0+` lightweight processes.
* **Quorum queues and Raft replication:** Replicates durable queues using Raft state machines for high availability and linearizable safety.
* **Mixed-version quorum fix (`v4.4.2`, `#18328`):** Stops new quorum queues from starting unsupported Raft machine versions or picking unelectable leaders during rolling upgrades.
* **Auto-delete exchange recovery fix (`v4.4.2`, `#18393`, `#18409`):** Removes orphaned auto-delete exchange metadata during vhost recovery on node boot.
* **Built-in management HTTP API:** Exposes REST administration, publish, and Prometheus metrics endpoints via tier-1 plugins.
* **LDAP negated-restriction flaw (`GHSA-v767-q3pr-7ccx`, `2026-12-16`):** Medium-severity advisory reports LDAP query errors can grant access when a restriction is negated (fail-open bug).
* **HTTP API short-string crash (`GHSA-gp2g-v9wg-cxqx`, `2026-12-16`):** Medium-severity advisory reports HTTP API publish accepts `>255`-byte short-string properties that disconnect AMQP `0-9-1` consumers.
* **MQTT retained-message leak (`GHSA-5hxc-xjfv-3864`, `2026-12-16`):** Low-severity advisory reports MQTT retained messages survive vhost deletion and reappear in recreated vhosts.
* **Format-string and partition crash advisories (`2026-12-16`):** Covers stream redeclaration log format string (`GHSA-f56v-99rr-97cx`) and non-integer `x-stream-partition-order` lookup crash (`GHSA-rg7m-hxq6-3xmr`).
* **`MPL-2.0` file-level copyleft:** Excluded from linking inside Sharbh's `Apache-2.0` core; allowed strictly as an out-of-process wire-protocol `Interop` target.
* **Why Sharbh uses it as Interop:** Sharbh communicates with external RabbitMQ brokers strictly over standard wire protocols (`AMQP`/`MQTT`) when teams already run them, keeping Erlang/OTP and `MPL-2.0` code outside Sharbh (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    App["App / External Worker"] --> RMQ["RabbitMQ v4.4.2 (Erlang 27+, MPL-2.0 External)"]
    RMQ --> Q["Quorum Queues / Streams / AMQP / MQTT"]
    Srx["Sharbh srx-verify (Config and Auth Audit)"] -. Wire / Audit Only .-> RMQ
```

---

## Release Notes and Feature Evolution

* **`v4.4.2` (`2026-12-14`, pushed `2026-12-24`, `14,025` stars, `4,040` forks, `MPL-2.0`):** Requires Erlang/OTP `27.0+`; fixed auto-delete exchange metadata recovery (`#18393`, `#18409`), mixed-version quorum-queue Raft machine versions (`#18328`), and unelectable leader picks.
* **Maintenance branch:** `v4.3.9` (`2026-12-14`) services `4.3.x` clusters.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifests:** `LICENSE` (points to `LICENSE-MPL-RabbitMQ` `MPL-2.0` and `LICENSE-APACHE2` for OCF files).
* **Repository layout:** `.github/`, `.oss-scanner/`, `deps/`, `docs/`, `mk/`, `packaging/`, `release-notes/`, `scripts/`, `selenium/`.
* **Configuration surface:** `rabbitmq.conf` (sysctl-style), `advanced.config` (Erlang terms), `enabled_plugins`, LDAP auth backends, and TLS listener options.
* **Keybindings:** Management web UI only; CLI has none.

---

## Developer Workflow Analysis

1. **Confirm Erlang/OTP `27.0+` before upgrading:** Older Erlang releases fail startup on `v4.4.2`.
2. **Avoid fail-open negated LDAP restrictions:** Audit LDAP rules against `GHSA-v767-q3pr-7ccx` and validate access policies fail-closed.
3. **Restrict HTTP API publish permissions:** Enforce `<=255`-byte short-string bounds or isolate management APIs (`GHSA-gp2g-v9wg-cxqx`).
4. **Keep RabbitMQ strictly out-of-process:** Never bundle `MPL-2.0` broker code or plugins inside Sharbh (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,025` stars and `4,040` forks on `rabbitmq/rabbitmq-server` (`MPL-2.0`), release `v4.4.2`.
* **Message throughput, p99 latency, and BEAM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-v767-q3pr-7ccx` (Medium, `2026-12-16`):** LDAP query errors can grant access when a restriction is negated.
* **`GHSA-gp2g-v9wg-cxqx` (Medium, `2026-12-16`):** HTTP API publish accepts `>255`-byte short-string properties disconnecting AMQP `0-9-1` consumers.
* **`GHSA-5hxc-xjfv-3864` (Low, `2026-12-16`):** MQTT retained messages survive vhost deletion and reappear in recreated vhosts.
* **`GHSA-f56v-99rr-97cx` (Low, `2026-12-16`):** Stream redeclaration errors reused as log format string.
* **`GHSA-rg7m-hxq6-3xmr` (Low, `2026-12-16`):** Non-integer `x-stream-partition-order` crashes super stream lookup.
* **User pain points:** Erlang/OTP version upgrades, Raft quorum tuning during rolling upgrades, and `MPL-2.0` compliance review for derivative builds.

---

## Architectural Trade-offs and Limitations

* **Rich multi-protocol routing vs. BEAM & `MPL-2.0` boundary:** RabbitMQ excels at complex exchange routing (`AMQP`, `MQTT`, `STOMP`, `Streams`), yet requires Erlang/OTP `27.0+` and carries `MPL-2.0` copyleft outside Sharbh's `Apache-2.0` allowlist.
* **Strict wire-protocol `Interop`:** Sharbh never links or embeds RabbitMQ components inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature, widely deployed multi-protocol broker (`14,025` stars, `4,040` forks) supporting AMQP `0-9-1`/`1.0`, MQTT, STOMP, and Raft quorum queues. | **`MPL-2.0` copyleft** bars code/crate linkage inside Sharbh's `Apache-2.0` core. |
| Active `v4.4.2`/`v4.3.9` maintenance fixing mixed-version Raft upgrades (`#18328`) and recovery bugs. | Five `2026-12-16` advisories including fail-open LDAP negation (`GHSA-v767-q3pr-7ccx`) and HTTP-to-AMQP disconnect. |

| Opportunities | Threats |
| :--- | :--- |
| Standard AMQP/MQTT wire compatibility integrates with legacy enterprise worker queues. | [NATS Server](../nats-server/README.md) (`Apache-2.0`) and [Strimzi](../strimzi/README.md) (`Apache-2.0`) avoid `MPL-2.0` and Erlang ops. |
| Quorum queues and Streams modernize durability without abandoning AMQP clients. | Cloud-managed queue services reduce self-hosted broker demand. |

* **Strategic takeaway:** Keep RabbitMQ strictly as out-of-process `MPL-2.0` `Interop` over standard wire protocols; prefer `Apache-2.0` [NATS Server](../nats-server/README.md) or [Strimzi](../strimzi/README.md) for greenfield stacks.

---

## Competitive Positioning and TCO

| Dimension | RabbitMQ (`v4.4.2`) | NATS Server (`v2.15.4`) | Sharbh Local IPC (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `MPL-2.0` (external only) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime | Erlang/OTP `27.0+` | Go single binary | Pure Rust |
| Focus | AMQP/MQTT/STOMP/Streams | Cloud/edge messaging + JetStream | Local ADE RPC/events |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** `$0` OSS license cost; Erlang/OTP upgrades, `MPL-2.0` separation checks, and quorum-queue ops govern TCO.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants reliable task-queue exchanges, dead-letter routing, and AMQP/MQTT interoperability.
* **SRE operator:** Wants safe rolling upgrades across mixed Raft machine versions (`#18328`) and clear recovery behavior.
* **Security engineer:** Wants fail-closed LDAP authorization without `GHSA-v767-q3pr-7ccx` error bypasses.
* **Switching costs and lock-in:** Moderate to high once topologies rely on custom RabbitMQ exchange bindings and quorum policies; churn triggers include `MPL-2.0` policy limits, Erlang ops burden, or high-throughput streaming needs.

---

## STRIDE Threat Model

| Category | Risk in RabbitMQ (`v4.4.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | LDAP query error grants access (`GHSA-v767-q3pr-7ccx`) | Avoid negated LDAP rules; use fail-closed auth |
| **Tampering** | MQTT retained messages cross vhost delete (`GHSA-5hxc-xjfv-3864`) | Purge retained state before reusing vhost names |
| **Repudiation** | Format-string log bug (`GHSA-f56v-99rr-97cx`) | Sanitize inputs and pin patched builds |
| **Information Disclosure** | Recreated vhost exposes prior MQTT messages | Isolate tenant vhosts with unique IDs |
| **Denial of Service** | `>255`-byte HTTP publish disconnects AMQP / crash | Restrict HTTP API publish; validate headers |
| **Elevation of Privilege** | Over-broad management plugin access | Keep management UI private behind mTLS/VPN |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Fail-open LDAP negation (`GHSA-v767-q3pr-7ccx`) | High | Low | Unauthorized queue access | Auth policy audit | Remove negated LDAP rules; patch |
| HTTP publish drops AMQP consumers | Medium | Medium | Consumer reconnect storm | Disconnect metrics | Validate short-string length `<= 255` |
| Mixed Raft version stall (`< v4.4.2`) | High | Low | Quorum queue failure | Upgrade preflight | Upgrade to `v4.4.2+` / `v4.3.9+` |
| Recreated vhost leaks MQTT retained | Low | Low | Cross-tenant message leak | Vhost lifecycle test | Purge retained store on delete |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise backend, fintech, and IoT teams needing durable AMQP/MQTT task queues and complex exchange routing. |
| **Positioning & Messaging** | Markets "Open source RabbitMQ: core server and tier 1 (built-in) plugins" (`www.rabbitmq.com`, `v4.4.2`). |
| **Distribution & Acquisition Channels** | Distributed via `rabbitmq/rabbitmq-server` (`14,025` stars), OS packages, Docker Hub, and Kubernetes operator. |
| **Pricing, Packaging & Monetization** | Free `MPL-2.0` OSS (`$0`); commercial Tanzu/CloudAMQP revenue reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Decades-old enterprise standard pull: teams deploy RabbitMQ for reliable background jobs and RPC. |
| **Ecosystem, Partnerships & Moats** | Deep AMQP/MQTT client library ecosystem across every language and `4,040` forks. |
| **Retention, Expansion & Risks** | Complex routing topologies anchor deployments; `NATS`, `Kafka`, and managed SQS pressure greenfield share. |

### Sharbh Counter-GTM Playbook

* **Out-of-process wire compatibility:** Connect externally via standard AMQP/MQTT without linking `MPL-2.0` code (`ADR-0008`).
* **Permissive greenfield guidance:** Steer new Sharbh-adjacent streaming deployments to `Apache-2.0` [NATS Server](../nats-server/README.md) or [Strimzi](../strimzi/README.md).
* **Fail-closed lesson:** Reject LDAP-error fail-open logic (`GHSA-v767-q3pr-7ccx`) inside Sharbh's `srx-policy`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RabbitMQ Effective Today

* Leads multi-protocol enterprise message brokering (`14,025` stars, `v4.4.2`) across AMQP `0-9-1`/`1.0`, MQTT, STOMP, and Streams.

### 2. How Sharbh Outperforms or Uses It

* **Zero `MPL-2.0` linkage:** Keeps Sharbh strictly `Apache-2.0` with zero Erlang/OTP or `MPL-2.0` dependencies (`srxd`, `ADR-0008`).
* **Fail-closed policy invariant:** Never permits auth/policy errors to fall open to allow (`GHSA-v767-q3pr-7ccx`, `srx-policy`).
* **Clean protocol hygiene:** Rejects oversized framing inputs at ingress before downstream consumers disconnect.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing open on authorization lookup errors when restrictions are negated (`GHSA-v767-q3pr-7ccx`).
* Allowing HTTP APIs to accept protocol-breaking payloads that disconnect AMQP clients (`GHSA-gp2g-v9wg-cxqx`).
* Retaining deleted-tenant state across recreated namespaces (`GHSA-5hxc-xjfv-3864`).

---

## Primary Sources

* [rabbitmq/rabbitmq-server Repository (MPL-2.0)](https://github.com/rabbitmq/rabbitmq-server)
* [RabbitMQ Official Website](https://www.rabbitmq.com/)
* [RabbitMQ `v4.4.2` Release Notes](https://github.com/rabbitmq/rabbitmq-server/releases/tag/v4.4.2)
* [GHSA-v767-q3pr-7ccx (LDAP Negated Error Bypass)](https://github.com/rabbitmq/rabbitmq-server/security/advisories/GHSA-v767-q3pr-7ccx)
* [GHSA-gp2g-v9wg-cxqx (HTTP Short-String AMQP Disconnect)](https://github.com/rabbitmq/rabbitmq-server/security/advisories/GHSA-gp2g-v9wg-cxqx)
* [GHSA-5hxc-xjfv-3864 (MQTT Retained Vhost Leak)](https://github.com/rabbitmq/rabbitmq-server/security/advisories/GHSA-5hxc-xjfv-3864)
* [GHSA-f56v-99rr-97cx (Stream Redeclaration Format String)](https://github.com/rabbitmq/rabbitmq-server/security/advisories/GHSA-f56v-99rr-97cx)
* [GHSA-rg7m-hxq6-3xmr (Super Stream Lookup Crash)](https://github.com/rabbitmq/rabbitmq-server/security/advisories/GHSA-rg7m-hxq6-3xmr)

---

## Cross-References

* [NATS Server Dossier](../nats-server/README.md)
* [Strimzi Dossier](../strimzi/README.md)
* [Redpanda Dossier](../redpanda/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
