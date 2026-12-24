# OpenSearch

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [opensearch-project/OpenSearch](https://github.com/opensearch-project/OpenSearch) *(`opensearch.org`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Java** (bundled JDK `25.0.5.1+2` in `3.10.1`) distributed RESTful Lucene search and analytics engine (`.ci/`, `.github/`, `.idea/`, `benchmarks/`, `buildSrc/`, `client/`, `dev-tools/`, `distribution/`, `doc-tools/`, `docs/`, `formal-models/`, `gradle/`, `libs/`, `licenses/`, `modules/`, `plugins/`, `qa/`, `release-notes/`, `rest-api-spec/`, `sandbox/`, `scripts/`, `server/`, `test/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenSearch** (`opensearch-project/OpenSearch`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `opensearch-project/OpenSearch` | SPDX `Apache-2.0` | release `2.19.9` | stars `14,189` | pushed `2026-12-23` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `opensearch` server binary, plugin manager, and Gradle/dev-tools build workflow (`distribution/`, `dev-tools/`). |
| **TUI** | None | No built-in terminal UI; REST API is queried via HTTP clients. |
| **Desktop GUI** | None | Headless JVM search server. |
| **IDE** | Partial | Repository includes `.idea/` project metadata; no official IDE plugin. |
| **Web** | Partial | Ships REST API (`rest-api-spec/`); browser UI lives in separate OpenSearch Dashboards repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dual active release tracks:** Upstream published `2.19.9` (`2026-12-16`) after `3.10.1` (`2026-11-24`), keeping both `2.x` and `3.x` active.
* **Bucket cap guardrail (`2.19.9`, `#23721`):** Counts predicted `serial_diff` and `moving_avg` buckets against `search.max_buckets` to prevent OOM allocations.
* **Slow-log pattern hardening (`2.19.9`, `#23766`):** Stops `{}` inside request or document payloads from being parsed as log4j pattern placeholders.
* **Formal models and sandbox dirs:** Tree includes `formal-models/` and `sandbox/` alongside `rest-api-spec/` and `benchmarks/`.

---

## Core Concepts and Technical Mechanisms

* **Distributed Lucene engine (`server/`, `modules/`, `libs/`):** Shards, replicates, and queries full-text, structured, aggregation, and vector indexes over REST.
* **Plugin architecture (`plugins/`):** Extends core search with analyzers, snapshots, security, and ML modules under `Apache-2.0`.
* **Pipeline aggregation cap (`2.19.9`, `#23721`):** Caps `serial_diff` and `moving_avg` allocations to actual bucket count and enforces `search.max_buckets`.
* **Geo-distance null-field fix (`2.19.9`, `#23802`):** Disables index-point pruning in the custom geo-distance sort comparator to avoid querying null field names.
* **Slow-log log4j placeholder fix (`2.19.9`, `#23766`):** Escapes `{}` tokens in logged slow-request payloads so log4j does not misinterpret them.
* **Compound-segment script fix (`3.10.1`, `#23692`):** Fixes scripted source reads failing when Java agent policies deny file open on compound segments.
* **Reactor and JDK refresh (`3.10.1`, `#23689`, `#23684`, `#23732`):** Bumps Reactor Netty to `1.3.9`, Project Reactor to `3.8.9`, and bundled JDK to `25.0.5.1+2`.
* **Zstd decompression DoS (`GHSA-68xw-fqpj-h922`, `2026-10-22`):** Medium-severity advisory covers denial of service inside zstd decompression paths.
* **StackOverflow DoS (`CVE-2023-31419`, `GHSA-6g3j-p5g6-992f`):** Medium-severity `2023-11-30` advisory documents stack exhaustion vulnerability.
* **Partial REST file read (`CVE-2022-41917`, `GHSA-w3rx-m34v-wrqx`):** Medium-severity `2022-11-15` advisory notes error handling exposed partial file reads over REST.
* **Why Sharbh uses it as Interop:** Sharbh keeps JVM search clusters outside `srxd` and connects only as an external `Apache-2.0` log/search backend (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), validating `search.max_buckets` and decompression limits.

```mermaid
flowchart LR
    Ingest["Logs / Traces / Docs (REST)"] --> OS["OpenSearch 2.19.9 / 3.10.1 (Apache-2.0)"]
    OS --> Shard["Sharded Lucene + Snapshots"]
    OS --> Srx["Sharbh srx-verify Query and Limit Audit"]
```

---

## Release Notes and Feature Evolution

* **`2.19.9` (`2026-12-16`, pushed `2026-12-23`, `14,188` stars, `Apache-2.0`):** Capped `serial_diff` and `moving_avg` allocations against `search.max_buckets` (`#23721`), fixed null-field point pruning in geo-distance sort (`#23802`), and hardened slow-log `{}` handling (`#23766`).
* **`3.10.1` (`2026-11-24`):** Fixed scripted source reads on compound segments (`#23692`), updated Reactor Netty `1.3.9` and Project Reactor `3.8.9` (`#23689`), and bumped bundled JDK to `25.0.5.1+2` (`#23684`, `#23732`).
* **Earlier release:** `2.19.8` (`2026-11-24`) preceded `2.19.9`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Build layout:** `gradle/`, `buildSrc/`, `server/`, `modules/`, `plugins/`, `rest-api-spec/`, `formal-models/`, `sandbox/`, `licenses/`, `LICENSE` (`Apache-2.0`).
* **Key settings:** `search.max_buckets` (`#23721`), slow-log thresholds, shard/replica counts, and snapshot repositories (such as S3-compatible [RustFS](../rustfs/README.md)).
* **Version pairing:** Pair OpenSearch `2.19.9` or `3.10.1` strictly with matching OpenSearch Dashboards versions.
* **Keybindings:** None (REST API server).

---

## Developer Workflow Analysis

1. **Select `2.19.9` or `3.10.1` deliberately:** Pin matching OpenSearch and Dashboards versions across upgrades.
2. **Enforce `search.max_buckets`:** Bound pipeline aggregation memory (`#23721`) before exposing queries to teams.
3. **Cap compressed payloads:** Guard ingress against zstd decompression amplification (`GHSA-68xw-fqpj-h922`).
4. **Use read-only external queries from Sharbh:** Keep Java/Lucene clusters outside local Rust ADE memory budgets (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,188` stars on `opensearch-project/OpenSearch` (`Apache-2.0`), active `2.19.9` and `3.10.1` branches.
* **Indexing throughput and JVM RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-68xw-fqpj-h922` (Medium, `2026-10-22`):** Denial of service in zstd decompression.
* **`CVE-2023-31419` / `GHSA-6g3j-p5g6-992f` (Medium, `2023-11-30`):** OpenSearch StackOverflow vulnerability.
* **`CVE-2022-41917` / `GHSA-w3rx-m34v-wrqx` (Medium, `2022-11-15`):** Incorrect error handling allowed partial file reads over REST API.
* **User pain points:** Large JVM heap footprint, `2.x` vs. `3.x` plugin compatibility splits, and shard/bucket tuning complexity.

---

## Architectural Trade-offs and Limitations

* **Rich Lucene full-text and plugin ecosystem vs. JVM footprint:** Excels at distributed full-text search and aggregations under `Apache-2.0`, yet requires multi-GB JVM tuning and complex shard management compared to columnar log stores like [ClickHouse](../clickhouse/README.md).
* **External service only:** Sharbh embeds zero JVM processes inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Unencumbered `Apache-2.0` distributed search engine (`14,188` stars) with `formal-models/` and `rest-api-spec/`. | Heavy JVM heap and shard-management operational footprint. |
| Dual-branch support (`2.19.9` and `3.10.1`) with JDK `25.0.5.1+2` and rapid memory/log4j fixes. | Separate Dashboards repo and `2.x`/`3.x` plugin compatibility splits raise upgrade friction. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with [RustFS](../rustfs/README.md) snapshots and [OpenTelemetry Operator](../opentelemetry-operator/README.md) log pipelines. | Columnar engines ([ClickHouse](../clickhouse/README.md)) challenge log-analytics TCO and compression. |
| Active `Apache-2.0` governance attracts teams exiting source-available search licenses. | Decompression DoS (`GHSA-68xw-fqpj-h922`) and heavy ops burden push smaller teams to embedded indexes. |

* **Strategic takeaway:** Keep OpenSearch strictly as external `Apache-2.0` `Interop`, enforcing `search.max_buckets` and bounded decompression on every Sharbh integration.

---

## Competitive Positioning and TCO

| Dimension | OpenSearch (`2.19.9` / `3.10.1`) | ClickHouse (`Interop`) | Sharbh Index (`srx-index`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Storage model | Lucene inverted index | Columnar merge-tree | Local code/symbol index |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |
| Extensibility | Java plugins + REST | SQL engines + UDFs | Rust traits + `SCIP`/`LSP` |

* **Operational TCO:** `$0` OSS license cost; JVM cluster sizing, shard rebalancing, and JDK/plugin upgrades dominate TCO.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants distributed `Apache-2.0` full-text search and log retention without license lock-in.
* **Security operator:** Wants safe slow-log formatting (`#23766`), bounded aggregations (`#23721`), and patched zstd parsing (`GHSA-68xw-fqpj-h922`).
* **Data team:** Wants stable REST query specs (`rest-api-spec/`) and S3 snapshot restore flows.
* **Switching costs and lock-in:** Moderate for REST DSL queries and custom Java plugins; `2.x`-to-`3.x` plugin churn and JVM TCO motivate evaluation of [ClickHouse](../clickhouse/README.md) for pure log analytics.

---

## STRIDE Threat Model

| Category | Risk in OpenSearch (`2.19.9`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured REST auth plugins | Enforce TLS and least-privilege API keys |
| **Tampering** | Slow-log `{}` log4j pattern confusion (`#23766`) | Pin `2.19.9+` and sanitize log sinks |
| **Repudiation** | Unaudited index/alias mutations | Track index templates in Git PRs |
| **Information Disclosure** | Error-path partial file read (`CVE-2022-41917`) | Patch past `2022-11-15`; restrict REST ingress |
| **Denial of Service** | Zstd DoS (`GHSA-68xw-fqpj-h922`), bucket OOM | Cap compressed inputs and `search.max_buckets` |
| **Elevation of Privilege** | Over-broad Java plugin or agent policy | Audit sandbox policies (`#23692`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded pipeline buckets (`< 2.19.9`) | High | Medium | Node JVM OOM | Heap/GC alerts | Upgrade to `2.19.9+`; cap `search.max_buckets` |
| Zstd decompression DoS (`GHSA-68xw-fqpj-h922`) | High | Low | Cluster node crash | Node crash/CPU spike | Patch release; limit HTTP body size |
| Slow-log `{}` placeholder bug (`< 2.19.9`) | Medium | Low | Corrupted or misleading logs | Log parser alerts | Upgrade to `2.19.9+` (`#23766`) |
| Compound-segment read denial (`< 3.10.1`) | Medium | Low | Failing scripted queries | Query error logs | Upgrade to `3.10.1+` (`#23692`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises migrating log, observability, and search workloads onto `Apache-2.0` infrastructure. |
| **Positioning & Messaging** | Markets "Open source distributed and RESTful search engine" (`opensearch.org`, `2.19.9` / `3.10.1`). |
| **Distribution & Acquisition Channels** | Distributed via `opensearch-project/OpenSearch` (`14,188` stars), Docker, Helm, and managed cloud providers. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); cloud providers monetize managed clusters (`Undisclosed` project ARR). |
| **Sales Motion & Adoption Loop** | Ecosystem migration: teams leave source-available search stacks for `Apache-2.0` governance. |
| **Ecosystem, Partnerships & Moats** | Linux Foundation governance, OpenSearch Dashboards ecosystem, and REST DSL compatibility. |
| **Retention, Expansion & Risks** | Plugin/DSL investments retain clusters; columnar analytics ([ClickHouse](../clickhouse/README.md)) competes on log cost. |

### Sharbh Counter-GTM Playbook

* **Read-only external sink:** Query external OpenSearch clusters safely without embedding JVM runtimes in Sharbh.
* **Bounded-memory discipline:** Apply OpenSearch's `search.max_buckets` lesson (`#23721`) inside `srx-index` and `srx-verify` (`ADR-0008`).
* **Clean license alignment:** Pure `Apache-2.0` pairing avoids legal friction common in source-available search forks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenSearch Effective Today

* Delivers distributed `Apache-2.0` full-text search, aggregations, and vector indexing (`14,188` stars, `2.19.9` and `3.10.1`).

### 2. How Sharbh Outperforms or Uses It

* **External log/search target:** Connects optionally over TLS REST while keeping JVM heaps outside `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Local-first code search:** `srx-index` runs pure-Rust sub-second code indexing without Java, Lucene shards, or Dashboards containers.
* **Hard decompression and bucket caps:** Mirrors `#23721` and `GHSA-68xw-fqpj-h922` lessons across every Sharbh parser.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Unbounded aggregation bucket allocation without hard caps (`#23721`).
* Log formatting that treats raw user payloads as format placeholders (`#23766`).
* Decompressing untrusted zstd streams without strict output limits (`GHSA-68xw-fqpj-h922`).

---

## Primary Sources

* [opensearch-project/OpenSearch Repository (Apache-2.0)](https://github.com/opensearch-project/OpenSearch)
* [OpenSearch Official Documentation](https://opensearch.org/docs/latest/opensearch/index/)
* [OpenSearch `2.19.9` Release Notes](https://github.com/opensearch-project/OpenSearch/releases/tag/2.19.9)
* [OpenSearch `3.10.1` Release Notes](https://github.com/opensearch-project/OpenSearch/releases/tag/3.10.1)
* [GHSA-68xw-fqpj-h922 (Zstd Decompression DoS)](https://github.com/opensearch-project/OpenSearch/security/advisories/GHSA-68xw-fqpj-h922)
* [GHSA-6g3j-p5g6-992f (`CVE-2023-31419`)](https://github.com/opensearch-project/OpenSearch/security/advisories/GHSA-6g3j-p5g6-992f)
* [GHSA-w3rx-m34v-wrqx (`CVE-2022-41917`)](https://github.com/opensearch-project/OpenSearch/security/advisories/GHSA-w3rx-m34v-wrqx)

---

## Cross-References

* [ClickHouse Dossier](../clickhouse/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [OpenTelemetry Operator Dossier](../opentelemetry-operator/README.md)
* [SigNoz Dossier](../signoz/README.md)
* [RustFS Dossier](../rustfs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
