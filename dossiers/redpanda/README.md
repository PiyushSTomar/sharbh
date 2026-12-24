# Redpanda

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [redpanda-data/redpanda](https://github.com/redpanda-data/redpanda) *(`redpanda.com`, archived)*
* **Access & License:** Source-available, **`BSL-1.1`** + `RCL` (`licenses/bsl.md`, `licenses/rcl.md`, **archived read-only**)
* **Language / Stack:** **C++ / Seastar + Bazel** Kafka-compatible streaming data platform (`.buildkite/`, `.claude/`, `.github/`, `.vim/`, `bazel/`, `conf/`, `docs/`, `licenses/`, `proto/`, `src/`, `tests/`, `tools/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Redpanda** (`redpanda-data/redpanda`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `redpanda-data/redpanda` | release `v26.2.2` | stars `12,662` | pushed `2026-11-12` | status `ARCHIVED` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rpk` CLI and C++ broker binary; GitHub repo is now **archived read-only**. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless broker daemon. |
| **IDE** | Partial | Repository includes `.claude/` contributor metadata; no official IDE plugin. |
| **Web** | None | Redpanda Console runs externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `vectorizedio/redpanda` redirects to `redpanda-data/redpanda` on GitHub.
* **Archived GitHub repository:** Marked `archived: true` (last pushed `2026-11-12`); `v26.2.2` release notes state it is the last Redpanda release published on GitHub.
* **`BSL-1.1` Additional Use Grant (`licenses/bsl.md`):** Prohibits offering Redpanda as a third-party "Streaming or Queuing Service" alongside `RCL` (`licenses/rcl.md`).
* **Sanitizer & Bazel tooling:** Root tracks `MODULE.bazel`, `lsan_suppressions.txt`, `ubsan_suppressions.txt`, and `CLAUDE.md`.

---

## Core Concepts and Technical Mechanisms

* **Kafka-API C++/Seastar engine (`src/`):** Re-implemented Kafka wire compatibility in thread-per-core C++ without ZooKeeper or a JVM.
* **Non-OSI `BSL-1.1` + `RCL` licensing (`licenses/`):** Prohibits using the Licensed Work to provide a commercial "Streaming or Queuing Service" to third parties.
* **Bazel and Protobuf build (`MODULE.bazel`, `proto/`):** Uses Bazel, `buf.gen.openapi.yaml`, and sanitizer suppressions (`lsan_suppressions.txt`, `ubsan_suppressions.txt`).
* **Final GitHub release (`v26.2.2`, `2026-08-22`):** Notes explicitly that releases after `v26.2.2` moved off GitHub to vendor docs.
* **Diagnostics and dashboards (`v26.2.2`):** Added `rpk sql debug bundle` (`#31078`), `operations-stretch` (`#31641`), and `load-factor` (`#31555`) dashboards.
* **Schema Registry auth abort fix (`v26.2.2`, `#31590`):** Stopped broker aborts when requests failed before deferred authorization with `schema_registry_enable_authorization`.
* **Storage and ENOSPC fixes (`v26.2.2`):** Fixed snapshot full-disk crash (`#31277`), corrupted storage CRC reporting (`#31389`), and `DescribeLogDirs` crash (`#31173`).
* **SASL and control-batch fixes (`v26.2.2`):** Fixed SASL pre-auth race (`#31273`), transient controller-snapshot auth failures (`#31435`), and rejected client-produced control batches (`#31605`).
* **Cloud topics and Iceberg fixes (`v26.2.2`):** Fixed `last_offset_delta` omission (`#31364`), timequery offset errors (`#31417`, `#31424`), L0 GC (`#31390`), and Iceberg backpressure CPU (`#31583`).
* **Dual disqualification:** Both **`BSL-1.1`/`RCL` source-available restrictions** and **archived GitHub distribution** disqualify Redpanda from Sharbh.
* **Why Sharbh disqualifies it:** Sharbh excludes Redpanda completely (`ADR-0008`), routing Kafka-ecosystem `Interop` strictly to `Apache-2.0` [Strimzi](../strimzi/README.md) or lightweight `Apache-2.0` [NATS Server](../nats-server/README.md).

```mermaid
flowchart LR
    RP["Redpanda v26.2.2 (BSL-1.1 + RCL + Archived)"] --> Block["Disqualified in Sharbh"]
    Srx["Sharbh Event Interop (Apache-2.0 Core)"] --> Alt["Strimzi Kafka or NATS Server (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v26.2.2` (`2026-08-22`, last pushed `2026-11-12`, `12,662` stars, `816` forks, `BSL-1.1` / `RCL`, `archived`):** Last GitHub release; added `rpk sql debug bundle` (`#31078`), `operations-stretch`/`load-factor` dashboards (`#31641`, `#31555`), Shadow Link role sync (`#31625`), and fixed Schema Registry abort (`#31590`), ENOSPC crash (`#31277`), SASL race (`#31273`), CRC bug (`#31389`), and client control-batch rejection (`#31605`).
* **Previous line:** `v26.1.17` (`2026-08-20`) preceded `v26.2.2` before GitHub archival.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifests:** `licenses/bsl.md`, `licenses/rcl.md`, `licenses/third_party.md` (GitHub API reports `license: null`).
* **Repository layout:** `.buildkite/`, `.claude/`, `.github/`, `.vim/`, `bazel/`, `conf/`, `docs/`, `licenses/`, `proto/`, `src/`, `tests/`, `tools/`.
* **Configuration surface:** YAML broker configs, `rpk shadow update --config-file`, and `schema_registry_enable_authorization` (documented for exclusion audit only).
* **Keybindings:** None (CLI and headless broker).

---

## Developer Workflow Analysis

1. **Block `BSL-1.1` / `RCL` code reuse:** Do not copy Redpanda C++ code, Protobuf schemas, or `rpk` logic into Sharbh.
2. **Note GitHub archival:** Automated GitHub release monitoring ends at `v26.2.2` (`2026-08-22`).
3. **Use `Apache-2.0` alternatives:** Route Kafka `Interop` to [Strimzi](../strimzi/README.md) or lightweight messaging to [NATS Server](../nats-server/README.md) (`ADR-0008`).
4. **Study control-plane invariants cleanly:** Mirror `#31605` (reject client-produced control records) and `#31273` (no pre-auth RPC pipelining) in Sharbh protocols.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,662` stars and `816` forks on `redpanda-data/redpanda` (`BSL-1.1` + `RCL`, archived read-only).
* **Broker throughput and tail latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub advisories:** Zero published GHSAs on `redpanda-data/redpanda` as of `2026-12-24` (new releases moved off GitHub).
* **License restriction risk:** `BSL-1.1` prohibits offering third-party Streaming or Queuing Services; `RCL` adds non-OSI terms.
* **Protocol/auth bugs fixed in `v26.2.2`:** Schema Registry pre-auth abort (`#31590`), SASL pre-auth race (`#31273`), client-produced control batches (`#31605`), and corrupted CRC omission (`#31389`).
* **User pain points:** Closed/off-GitHub release transition, non-OSI license reviews, and C++/Seastar debugging complexity.

---

## Architectural Trade-offs and Limitations

* **JVM-free C++ throughput vs. source-available lock-in:** Redpanda eliminated ZooKeeper/JVM overhead, yet `BSL-1.1`/`RCL` restrictions and GitHub archival disqualify it from open-source Sharbh integration.
* **Strict clean-room exclusion:** Sharbh never links C++ brokers or non-OSI streaming servers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast JVM-free Kafka-API C++/Seastar engine (`12,662` stars, `816` forks) with Iceberg and Shadow Link support. | **`BSL-1.1` + `RCL` non-OSI licenses** and **archived GitHub repository** (`v26.2.2` final GitHub tag). |
| Eliminated ZooKeeper operational burden before shifting releases off GitHub. | Heavy C++/Bazel build footprint and opaque post-`v26.2.2` off-GitHub advisory tracking. |

| Opportunities | Threats |
| :--- | :--- |
| Clean-room lessons (strict SASL sequencing, rejecting client control batches) strengthen Sharbh IPC protocols. | Apache Kafka `4.x` KRaft via [Strimzi](../strimzi/README.md) removed ZooKeeper under pure `Apache-2.0`. |
| Teams leaving `BSL-1.1` seek open-licensed alternatives like `Strimzi` or `NATS Server`. | Non-OSI licensing and GitHub archival dampen community contributions and auditability. |

* **Strategic takeaway:** Keep Redpanda strictly `Disqualified` (`BSL-1.1` + `RCL` + archived) and steer streaming `Interop` to `Apache-2.0` [Strimzi](../strimzi/README.md) or [NATS Server](../nats-server/README.md).

---

## Competitive Positioning and TCO

| Dimension | Redpanda (`v26.2.2`, archived) | Strimzi / Kafka (`1.4.0`) | Sharbh IPC (`srxd`) |
| --- | --- | --- | --- |
| Primary license | `BSL-1.1` + `RCL` (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| GitHub status | **Archived read-only** | Actively maintained | Active |
| Focus | C++ Kafka-API broker | Apache Kafka `4.4.0` K8s op | Local-first ADE messaging |
| Pricing / cost | Commercial / restricted | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Restricted | Supported | Fail-closed local-first default |

* **Operational TCO:** Legal review, commercial licensing, and off-GitHub patch tracking raise TCO over `Apache-2.0` Strimzi or NATS.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data streaming engineer:** Wants low-latency Kafka-compatible brokers without ZooKeeper operations.
* **Platform SRE:** Wants transparent release tracking, open-source auditing, and predictable upgrades.
* **Legal / compliance team:** Rejects `BSL-1.1` Streaming/Queuing prohibitions and `RCL` terms.
* **Switching costs and lock-in:** Moderate for basic Kafka-wire producers/consumers, higher for Redpanda-specific Shadow Link or `rpk` tooling; `BSL-1.1` limits and GitHub archival trigger migration and churn toward `Apache-2.0` Apache Kafka or NATS.

---

## STRIDE Threat Model

| Category | Risk in Redpanda (`v26.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | SASL pre-auth request race (`#31273`) | Ban Redpanda linkage; sequence auth strictly |
| **Tampering** | Client-produced control batches (`#31605`) | Reject privileged frame types from clients |
| **Repudiation** | Off-GitHub release/advisory opacity | Rely on openly audited `Apache-2.0` targets |
| **Information Disclosure** | `BSL-1.1` / `RCL` license ambiguity | Zero Redpanda code/schemas in Sharbh |
| **Denial of Service** | Schema Registry abort / ENOSPC crash (`#31590`, `#31277`) | Surface I/O errors cleanly without panics |
| **Elevation of Privilege** | Transient snapshot auth errors (`#31435`) | Fail closed on missing auth state |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `BSL-1.1` / `RCL` license contamination | High | Low | Legal/commercial breach | `cargo xtask` check | Remove any copied artifact immediately |
| Unmonitored post-`v26.2.2` CVEs | High | Medium | Unpatched streaming fleet | Repo archival check | Migrate to `Apache-2.0` Strimzi/NATS |
| Client-produced control batch (`#31605`) | High | Low | Stream metadata corruption | Protocol gate | Reject control frames at parser |
| Disk-full ENOSPC abort (`#31277`) | Medium | Low | Broker outage | Disk/I/O alerts | Return recoverable I/O errors |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Streaming platform teams outgrowing ZooKeeper-era Kafka and willing to adopt commercial/source-available licensing. |
| **Positioning & Messaging** | Markets "Kafka API compatible. 10x faster. No ZooKeeper. No JVM!" (`redpanda.com`). |
| **Distribution & Acquisition Channels** | Historically `redpanda-data/redpanda` (`12,662` stars); post-`v26.2.2` releases moved off GitHub to vendor docs. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1`/`RCL` + commercial Cloud/Enterprise; revenue/ARR reported `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Performance-led developer pull converting into commercial Cloud and Enterprise contracts. |
| **Ecosystem, Partnerships & Moats** | Kafka-API compatibility, Iceberg integration, and Seastar C++ latency pedigree. |
| **Retention, Expansion & Risks** | Kafka `4.x` KRaft eliminates ZooKeeper under `Apache-2.0`, narrowing Redpanda's moat as GitHub archives. |

### Sharbh Counter-GTM Playbook

* **OSI-only event streaming positioning:** Route Sharbh `Interop` to `Apache-2.0` [Strimzi](../strimzi/README.md) or [NATS Server](../nats-server/README.md).
* **Transparent open governance:** Maintain public GitHub releases and reproducible pure-Rust builds rather than closing repos.
* **Clean-room boundary:** Zero Redpanda code, schemas, or `BSL-1.1`/`RCL` components enter Sharbh (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Redpanda Effective Today

* Showed high-speed JVM-free Kafka-wire streaming (`12,662` stars), though now `BSL-1.1`/`RCL` and **archived on GitHub** after `v26.2.2`.

### 2. How Sharbh Outperforms or Uses It

* **Strict `Apache-2.0` compliance:** Rejects `BSL-1.1`/`RCL` and archived streaming code completely (`srx-policy`, `srxd`, `ADR-0008`).
* **Open `Interop` targets:** Pairs with actively maintained `Apache-2.0` [Strimzi](../strimzi/README.md) and [NATS Server](../nats-server/README.md).
* **Protocol safety lessons:** Sequences auth before pipelining (`#31273`) and blocks client control frames (`#31605`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* `BSL-1.1` / `RCL` source-available restrictions blocking permissive reuse.
* Archiving public GitHub releases and moving security tracking behind closed vendor docs.
* Aborting processes on disk-full (`ENOSPC`) or deferred auth failures (`#31277`, `#31590`).

---

## Primary Sources

* [redpanda-data/redpanda Repository (BSL-1.1 + RCL, Archived)](https://github.com/redpanda-data/redpanda)
* [Redpanda Official Website](https://redpanda.com)
* [Redpanda `v26.2.2` Release Notes (Final GitHub Release)](https://github.com/redpanda-data/redpanda/releases/tag/v26.2.2)
* [Redpanda `licenses/bsl.md`](https://github.com/redpanda-data/redpanda/blob/dev/licenses/bsl.md)

---

## Cross-References

* [Strimzi Dossier](../strimzi/README.md)
* [Vitess Dossier](../vitess/README.md)
* [NATS Server Dossier](../nats-server/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
