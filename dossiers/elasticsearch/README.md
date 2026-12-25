# Elasticsearch

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [elastic/elasticsearch](https://github.com/elastic/elasticsearch) *(`elastic.co/products/elasticsearch`)*
* **Access & License:** **Triple-licensed copyleft / source-available**, **`AGPL-3.0-only`** / **`SSPL-1.0`** / **`ELv2`** (`LICENSE.txt`; `x-pack/` solely **`ELv2`**)
* **Language / Stack:** **Java** distributed RESTful Lucene search, analytics, and vector engine (`.buildkite/`, `.ci/`, `.github/`, `.idea/`, `.libra/`, `benchmarks/`, `build-conventions/`, `build-tools-internal/`, `build-tools/`, `client/`, `dev-tools/`, `distribution/`, `docs/`, `gradle/`, `libs/`, `licenses/`, `modules/`, `plugins/`, `qa/`, `rest-api-spec/`, `server/`, `test/`, `x-pack/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Elasticsearch** (`elastic/elasticsearch`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `elastic/elasticsearch` | SPDX `NOASSERTION` | release `v9.6.0` | stars `79,597` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `elasticsearch` server binary, plugin CLI, and Gradle build (`distribution/`, `server/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless JVM search server; browser UI ships separately in [Kibana](../kibana/README.md). |
| **IDE** | Partial | Repository includes `.idea/` project files; no official IDE extension. |
| **Web** | Partial | Exposes REST API (`rest-api-spec/`); browser dashboard lives in [Kibana](../kibana/README.md). |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Triple-license default (`LICENSE.txt`):** Repository defaults to triple-licensing under `AGPL-3.0-only`, `SSPL-1.0`, and `Elastic License 2.0` (`ELv2`) — all three excluded by Sharbh's license policy.
* **`x-pack/` strictly `ELv2` (`LICENSE.txt`):** Code inside `x-pack/` is licensed solely under source-available `Elastic License 2.0`.
* **Verified redirect alias:** `elasticsearch/elasticsearch` redirects on GitHub to `elastic/elasticsearch`.
* **External security advisory channel:** GitHub Security Advisories returns `[]`; Elastic publishes ESA advisories externally.

---

## Core Concepts and Technical Mechanisms

* **Distributed Lucene engine (`server/`, `modules/`, `libs/`):** Shards, replicates, and executes full-text, aggregation, and vector queries over HTTP REST.
* **Commercial extension tree (`x-pack/`):** Houses security, alerting, ML, and SQL modules solely under source-available `ELv2`.
* **Triple excluded license (`LICENSE.txt`):** Grants code under `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` — every single option is excluded from Sharbh (`AGENTS.md`).
* **Active dual major lines (`2026-12`):** Latest release `v9.6.0` (`2026-12-07`) runs alongside maintenance releases `v9.5.9` and `v8.19.27` (`2026-12-22`).
* **Sparse GitHub release bodies:** Release notes redirect externally to `elastic.co/docs/release-notes/elasticsearch`.
* **REST API contract (`rest-api-spec/`):** Documents HTTP/JSON endpoints consumed by polyglot clients (`client/`) and [Kibana](../kibana/README.md).
* **Build and benchmark tooling (`gradle/`, `benchmarks/`):** Uses Gradle conventions (`build-conventions/`, `build-tools/`) and Buildkite CI (`.buildkite/`).
* **External security feed:** GitHub Advisories stays empty (`[]`); Elastic Security Advisories (ESA) live outside GitHub.
* **Verified repo rename:** `elasticsearch/elasticsearch` redirects permanently to `elastic/elasticsearch`.
* **Clean `Apache-2.0` alternative:** [OpenSearch](../opensearch/README.md) (`14,189` stars) delivers permissive distributed Lucene search under `Apache-2.0`.
* **Why Sharbh disqualifies it:** Sharbh excludes Elasticsearch strictly because `AGPL-3.0-only`, `SSPL-1.0`, and `ELv2` are all prohibited under Sharbh's `Apache-2.0` clean-room policy (`ADR-0008`), routing search `Interop` to [OpenSearch](../opensearch/README.md).

```mermaid
flowchart LR
    ES["Elasticsearch v9.6.0 (AGPL-3.0 / SSPL-1.0 / ELv2)"] --> XPack["x-pack/ (Solely ELv2)"]
    XPack --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-policy (Apache-2.0 Boundary)"] --> OS["OpenSearch (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`v9.6.0` (`2026-12-07`, pushed `2026-12-25`, `79,597` stars, `AGPL-3.0-only`/`SSPL-1.0`/`ELv2`):** Latest GitHub release linking externally to Elastic documentation.
* **Maintenance releases (`2026-12-22`):** `v9.5.9` and `v8.19.27` shipped concurrently.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifest (`LICENSE.txt`):** Triple license (`AGPL-3.0-only` / `SSPL-1.0` / `ELv2`); `x-pack/` solely `ELv2`.
* **Repository layout:** `.buildkite/`, `benchmarks/`, `build-conventions/`, `client/`, `distribution/`, `docs/`, `gradle/`, `libs/`, `licenses/`, `modules/`, `plugins/`, `qa/`, `rest-api-spec/`, `server/`, `test/`, `x-pack/`.
* **Keybindings:** None (documented for exclusion review only).

---

## Developer Workflow Analysis

1. **Enforce strict license block:** Do not copy Elasticsearch code, schemas, plugins, or `x-pack/` assets into Sharbh (`ADR-0008`).
2. **Route permissive search `Interop` to [OpenSearch](../opensearch/README.md):** Stay strictly inside `Apache-2.0`.
3. **Evaluate columnar logs with [ClickHouse](../clickhouse/README.md):** Cut JVM heap footprint for structured log analytics.
4. **Track Elastic advisories externally if used downstream:** GitHub GHSAs return `[]`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `79,597` stars on `elastic/elasticsearch` (triple `AGPL-3.0-only`/`SSPL-1.0`/`ELv2`), release `v9.6.0`.
* **Indexing throughput and JVM heap RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs; Elastic tracks CVEs via external ESA notices).
* **User pain points:** Repeated license churn (`Apache-2.0` -> `SSPL-1.0`/`ELv2` -> triple `AGPL-3.0-only`/`SSPL-1.0`/`ELv2`), `x-pack/` proprietary gating, heavy JVM tuning, and split ecosystem incompatibility with [OpenSearch](../opensearch/README.md).

---

## Architectural Trade-offs and Limitations

* **Huge enterprise search ecosystem vs. excluded triple license:** Offers deep vector, SIEM, and observability breadth (`79,597` stars), yet locks code under `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` (`x-pack/` solely `ELv2`) — disqualifying any Sharbh linkage or reuse.
* **Cleaner `Apache-2.0` peer:** [OpenSearch](../opensearch/README.md) keeps distributed Lucene search fully under `Apache-2.0`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant search mindshare (`79,597` stars, `v9.6.0`) with active `8.x` and `9.x` maintenance lines. | **Excluded triple license** (`AGPL-3.0-only` / `SSPL-1.0` / `ELv2`; `x-pack/` solely `ELv2`) disqualifies Sharbh reuse. |
| Rich `x-pack/` security, ML, and [Kibana](../kibana/README.md) integration breadth. | Repeated re-licensing history erodes trust and fragments client/plugin ecosystems. |

| Opportunities | Threats |
| :--- | :--- |
| Public REST search ideas stay studyable purely at the black-box UX level. | `Apache-2.0` [OpenSearch](../opensearch/README.md) captures OSS-first and cloud-provider deployments. |
| Enterprise accounts keep deep Elastic Stack investments. | Columnar engines ([ClickHouse](../clickhouse/README.md)) and [Loki](../loki/README.md) challenge log-analytics TCO. |

* **Strategic takeaway:** Keep Elasticsearch strictly `Disqualified` under `AGPL-3.0-only` / `SSPL-1.0` / `ELv2` and route search `Interop` to `Apache-2.0` [OpenSearch](../opensearch/README.md).

---

## Competitive Positioning and TCO

| Dimension | Elasticsearch (`v9.6.0`) | OpenSearch (`2.19.9` / `3.10.1`) | ClickHouse (`Interop`) | Sharbh Index (`srx-index`) |
| --- | --- | --- | --- | --- |
| Primary license | `AGPL-3.0`/`SSPL-1.0`/`ELv2` (`Disqualified`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Storage model | Lucene inverted index | Lucene inverted index | Columnar merge-tree | Local code/symbol index |
| Pricing / cost | Tiered commercial (`Undisclosed`) | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported (licensed) | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** Commercial `x-pack/` subscriptions, legal license audits, and heavy JVM clusters raise TCO above `Apache-2.0` [OpenSearch](../opensearch/README.md).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise search engineer:** Wants mature full-text, vector, and alerting features inside one vendor stack.
* **Platform operator:** Wants predictable JVM shard scaling and timely `v8.19`/`v9.5`/`v9.6` patches.
* **Legal and compliance team:** Rejects `AGPL-3.0-only`, `SSPL-1.0`, and `ELv2` restrictions inside permissive products.
* **Switching costs and lock-in:** High due to `x-pack/` features, [Kibana](../kibana/README.md) dashboards, and client forks; license churn drives migration toward `Apache-2.0` [OpenSearch](../opensearch/README.md).

---

## STRIDE Threat Model

| Category | Risk in Elasticsearch (`v9.6.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Misconfigured cluster auth when unlicensed | Ban Elasticsearch linkage in Sharbh |
| **Tampering** | Copyleft/ELv2 license contamination | Enforce `cargo xtask` license allowlist |
| **Repudiation** | Sparse GitHub release/GHSA audit trails | Track permissive OSS feeds directly |
| **Information Disclosure** | External-only security disclosure lag | Route search `Interop` to [OpenSearch](../opensearch/README.md) |
| **Denial of Service** | Unbounded JVM query/bucket spikes | Apply `search.max_buckets` lessons in `srx` |
| **Elevation of Privilege** | Over-broad `x-pack/` role inheritance | Never bundle Elasticsearch binaries/code |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AGPL`/`SSPL`/`ELv2` contamination | Critical | Low | Core license violation | `cargo xtask` audit | Remove copied artifacts immediately |
| License-tier drift across forks | High | Medium | Client/plugin incompatibility | Legal review | Standardize on `Apache-2.0` [OpenSearch](../opensearch/README.md) |
| Missed external ESA advisory | High | Low | Unpatched cluster CVE | External ESA watch | Patch `v8.19.x`/`v9.5.x`/`v9.6.x` |
| Heavy JVM heap pressure | Medium | Medium | Node OOM / GC pauses | Heap telemetry | Tune shards or shift logs to [ClickHouse](../clickhouse/README.md) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises standardizing search, observability, and SIEM on Elastic Stack. |
| **Positioning & Messaging** | Markets "Free and Open Source, Distributed, RESTful Search Engine" (`elastic.co`, `v9.6.0`). |
| **Distribution & Acquisition Channels** | Distributed via `elastic/elasticsearch` (`79,597` stars), Elastic Cloud, and enterprise sales. |
| **Pricing, Packaging & Monetization** | Triple `AGPL`/`SSPL`/`ELv2` + paid `x-pack/` subscriptions and Elastic Cloud (`Undisclosed` exact standalone ARR). |
| **Sales Motion & Adoption Loop** | Open-source awareness converting into paid Elastic Cloud and `x-pack/` security tiers. |
| **Ecosystem, Partnerships & Moats** | Deep `79,597`-star mindshare, Beats/Logstash/[Kibana](../kibana/README.md) stack inertia, and SIEM breadth. |
| **Retention, Expansion & Risks** | Stack coupling retains enterprises; `Apache-2.0` [OpenSearch](../opensearch/README.md) captures OSS-sensitive buyers. |

### Sharbh Counter-GTM Playbook

* **Unencumbered `Apache-2.0` routing:** Recommend [OpenSearch](../opensearch/README.md) and [ClickHouse](../clickhouse/README.md) instead of triple-licensed forks.
* **Pure-Rust local index:** `srx-index` serves sub-second local code search without JVM stacks (`srxd`, `ADR-0008`).
* **Zero license ambiguity:** Never re-license or layer `ELv2` / `SSPL-1.0` / `AGPL-3.0-only` terms over Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Elasticsearch Effective Today

* Sets the historical benchmark for distributed Lucene search and RESTful analytics (`79,597` stars, `v9.6.0`).

### 2. How Sharbh Outperforms or Uses It

* **Clean `Apache-2.0` license:** Avoids `AGPL-3.0-only`, `SSPL-1.0`, and `ELv2` restrictions entirely (`srx-policy`, `srxd`, `ADR-0008`).
* **Sub-second local indexing:** `srx-index` runs pure Rust locally without multi-GB JVM heaps or `x-pack/` gates.
* **Permissive peer selection:** Routes distributed search `Interop` strictly to `Apache-2.0` [OpenSearch](../opensearch/README.md).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Triple-licensing core code under excluded copyleft and source-available terms (`LICENSE.txt`).
* Gating core security and operational features behind a source-available `x-pack/` tree (`ELv2`).
* Requiring multi-GB JVM clusters and external release-note/advisory silos.

---

## Primary Sources

* [elastic/elasticsearch Repository (AGPL-3.0 / SSPL-1.0 / ELv2)](https://github.com/elastic/elasticsearch)
* [Elastic Official Product Page](https://www.elastic.co/products/elasticsearch)
* [Elasticsearch `LICENSE.txt`](https://github.com/elastic/elasticsearch/blob/main/LICENSE.txt)
* [Elasticsearch `v9.6.0` Release](https://github.com/elastic/elasticsearch/releases/tag/v9.6.0)

---

## Cross-References

* [OpenSearch Dossier](../opensearch/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [SigNoz Dossier](../signoz/README.md)
* [Loki Dossier](../loki/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
