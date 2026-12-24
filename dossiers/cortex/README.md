# Cortex

* **Category:** Section 9. Observability, Tracing, Profiling & Benchmark Tooling
* **Source / Distribution:** [cortexproject/cortex](https://github.com/cortexproject/cortex) *(`cortexmetrics.io`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0` in `go.mod`, built with Go `1.27.3`) horizontally scalable, multi-tenant Prometheus TSDB (`.github/`, `build-image/`, `cmd/`, `development/`, `docs/`, `images/`, `integration/`, `packaging/`, `pkg/`, `schemas/`, `tools/`, `vendor/`, `website/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cortex** (`cortexproject/cortex`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cortexproject/cortex` | SPDX `Apache-2.0` | release `v1.22.0` | stars `5,887` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cortex` Go binary (`cmd/`) supporting microservices or single-binary target modes via YAML config and flags. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless multi-tenant TSDB cluster. |
| **IDE** | None | No official IDE extension. |
| **Web** | Partial | Embedded ring status, config, and parquet-converter status HTTP pages. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | Dashboards are served externally. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `weaveworks/cortex` redirects to `cortexproject/cortex` on GitHub.
* **Strict startup config checks (`v1.22.0`):** Removed `-ruler.evaluation-delay-duration`, `-querier.ingester-metadata-streaming`, `-<prefix>.fifocache.size`, and `8` no-op flags (`#7790`, `#7791`, `#7792`); leftover keys stop startup.
* **Cluster gossip isolation (`v1.22.0`):** Adds `-memberlist.cluster-label` to stop accidental cross-cluster gossip joins.
* **Experimental Remote Write 2.0:** Adds `-distributor.enable-start-timestamp` and `active_series_trackers` (`#7476`) in runtime overrides.

---

## Core Concepts and Technical Mechanisms

* **Multi-tenant Prometheus backend (`pkg/`, `cmd/`):** Separates `distributor`, `ingester`, `querier`, `store-gateway`, `compactor`, `ruler`, and `alertmanager` modules.
* **GA native histograms (`v1.22.0`):** Graduates `-blocks-storage.tsdb.enable-native-histograms` out of experimental status with native and classic formats.
* **Sharded Parquet conversion (`v1.22.0`):** Adds sharded Parquet conversion/querying, `-parquet-converter.max-num-columns`, row-ranges cache, and a ring status page.
* **Resource-based query protection (`v1.22.0`):** Throttles querier requests by resource use and cancels the heaviest query past CPU or heap thresholds.
* **Per-tenant query limits (`v1.22.0`):** Moves `query_ingesters_within`, `query_store_after`, `shuffle_sharding_ingesters_lookback_period`, and `-distributor.ha-tracker.failover-timeout` to per-tenant `limits`.
* **Object storage expansion (`v1.22.0`):** Adds Oracle Cloud Infrastructure (`backend: oci`, `-<prefix>.oci.*`) alongside AWS S3, GCS, and Azure Blob.
* **Efficient data structures (`go.mod`):** Pulls `RoaringBitmap/roaring/v2` (`v2.30.0`), `VictoriaMetrics/fastcache` (`v1.13.3`), `axiomhq/hyperloglog` (`v0.2.6`), and `cortexproject/promqlsmith`.
* **Query timeout classification (`v1.22.0`):** Returns `422 Unprocessable Entity` instead of `503` when timeouts happen during PromQL evaluation.
* **Distroless `v1.22.0` stack:** Built on Go `1.27.3`, Prometheus `v3.9.1`, Alertmanager `v0.33.0`, and gRPC `v1.79.3` on distroless container images.
* **Historical Alertmanager advisory (`GHSA-cq2g-pw6q-hf7j` / `CVE-2022-23536`):** Medium-severity `2022` flaw allowed local file disclosure through crafted Alertmanager config; fixed upstream.
* **Why Sharbh uses it as Interop:** Sharbh exports bounded-label loopback `/metrics` and `OTLP` telemetry (`srx-telemetry`, `srx-verify`, `srxd`, `ADR-0008`), treating Cortex strictly as an optional `Apache-2.0` alternative to `AGPL-3.0` [Mimir](../mimir/README.md).

```mermaid
flowchart LR
    Prom["Prometheus Remote Write"] --> Dist["Cortex v1.22.0 Distributor (Apache-2.0)"]
    Dist --> Obj["S3 / GCS / Azure / OCI Blocks + Parquet"]
    Obj --> Qry["Cortex Querier (Resource Eviction)"]
    Srx["Sharbh srx-telemetry (Bounded /metrics)"] --> Prom
```

---

## Release Notes and Feature Evolution

* **`v1.22.0` (`2026-11-20`, pushed `2026-12-24`, `5,887` stars, `909` forks, `Apache-2.0`):** `245` PRs from `30` contributors; removed deprecated flags (`#7790`–`#7792`), graduated native histograms, added sharded Parquet, OCI storage, resource-based query eviction, `active_series_trackers` (`#7476`), `-memberlist.cluster-label`, and upgraded to Go `1.27.3`, Prometheus `v3.9.1`, Alertmanager `v0.33.0`, gRPC `v1.79.3`, and distroless images.
* **Migration window:** Legacy `1.21` `querier` field names keep working until `v1.24.0` with warnings.

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/cortexproject/cortex`, `go 1.27.0` (built with `1.27.3`), `roaring/v2 v2.30.0`, `fastcache v1.13.3`, `promqlsmith`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.github/`, `build-image/`, `cmd/`, `development/`, `docs/`, `images/`, `integration/`, `packaging/`, `pkg/`, `schemas/`, `tools/`, `vendor/`, `website/`.
* **Configuration surface:** Strict YAML config + runtime overrides (`active_series_trackers`, `limits`, `ruler_query_offset`, `backend: oci`, `-memberlist.cluster-label`).
* **Keybindings:** None (daemon and HTTP/gRPC API).

---

## Developer Workflow Analysis

1. **Audit removed flags before upgrading to `v1.22.0`:** Run `grep -r ruler_evaluation_delay_duration` over runtime configs so strict decoding does not fail startup (`#7792`).
2. **Enforce `query_ingesters_within` invariant:** Set `query_ingesters_within` strictly lower than `-blocks-storage.tsdb.close-idle-tsdb-timeout`.
3. **Set `-memberlist.cluster-label`:** Isolate gossip rings so test and production clusters cannot merge accidentally.
4. **Emit fixed-enum labels from Sharbh:** Keep `srx-telemetry` cardinality bounded when scraping into Cortex (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,887` stars and `909` forks on `cortexproject/cortex` (`Apache-2.0`), release `v1.22.0`.
* **Ingestion rate, Parquet query speedup, and pod RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-cq2g-pw6q-hf7j` / `CVE-2022-23536` (Medium, `2022-12-19`):** Historical Alertmanager config flaw allowing local file exposure; fixed upstream.
* **Hardening in `v1.22.0`:** Upgrades to Go `1.27.3`, gRPC `v1.79.3`, distroless base images, `-memberlist.cluster-label`, and CPU/heap query eviction.
* **Multi-tenant operational risk:** Missing tenant header authentication or loose Alertmanager configs expose cross-tenant metrics or secrets.
* **User pain points:** Strict upgrade flag removals breaking startup, complex distributed tuning, and mindshare split with `AGPL-3.0` [Mimir](../mimir/README.md).

---

## Architectural Trade-offs and Limitations

* **Permissive `Apache-2.0` multi-tenant TSDB vs. operational complexity:** Cortex delivers `Apache-2.0` horizontal Prometheus storage without Grafana's `AGPL-3.0` copyleft, yet demands tuning many components and strict config migrations.
* **External backend boundary:** Sharbh never embeds distributed TSDB services inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-incubating `Apache-2.0` multi-tenant Prometheus backend (`5,887` stars, `909` forks) with zero `AGPL-3.0` copyleft. | Complex multi-component ops and strict flag removals (`#7790`–`#7792`) that break unmigrated configs at startup. |
| `v1.22.0` ships GA native histograms, sharded Parquet, OCI storage, resource query eviction, and distroless images. | Smaller mindshare than [Thanos](../thanos/README.md) (`14,317` stars) after the Grafana Mimir fork. |

| Opportunities | Threats |
| :--- | :--- |
| Primary permissive alternative for teams leaving `AGPL-3.0` [Mimir](../mimir/README.md). | [Thanos](../thanos/README.md) and [VictoriaMetrics](../victoriametrics/README.md) compete strongly for `Apache-2.0` Prometheus retention. |
| Sharded Parquet storage opens direct analytical queries across historical metrics. | Managed cloud Prometheus absorbs cluster operations for enterprises. |

* **Strategic takeaway:** Recommend Cortex (`Apache-2.0`) or [Thanos](../thanos/README.md) over `AGPL-3.0` [Mimir](../mimir/README.md) for optional external Sharbh metrics storage.

---

## Competitive Positioning and TCO

| Dimension | Cortex (`v1.22.0`) | Grafana Mimir (`mimir-3.2.7`) | Sharbh Telemetry (`srx-telemetry`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `AGPL-3.0` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Focus | Multi-tenant Prometheus + Parquet | Multi-tenant Prometheus TSDB | Local bounded `/metrics` + OTLP |
| Pricing / cost | `$0` OSS | `$0` OSS (copyleft obligations) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported with local object store | Supported | Fail-closed local-first default |
| Extensibility | Per-tenant limits + Parquet + mixins | Per-tenant limits | Rust traits + `OTLP` |

* **Operational TCO:** `$0` OSS license cost with permissive `Apache-2.0` compliance; object storage and SRE tuning dominate cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-tenant platform team:** Wants isolated Prometheus storage across business units without `AGPL-3.0` obligations.
* **Observability SRE:** Wants GA native histograms, Parquet compaction, and CPU/heap query eviction (`v1.22.0`).
* **Sharbh operator:** Wants optional remote metrics export while keeping local developer hosts lean.
* **Switching costs:** High once multi-tenant remote-write pipelines, recording rules, and historical blocks accumulate.

---

## STRIDE Threat Model

| Category | Risk in Cortex (`v1.22.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Cross-cluster memberlist gossip merge | Require `-memberlist.cluster-label` |
| **Tampering** | Unauthenticated remote-write tenant headers | Terminate behind mTLS authenticating gateway |
| **Repudiation** | Unaudited runtime-config overrides | Manage overrides strictly via Git PRs |
| **Information Disclosure** | Alertmanager local file read (`CVE-2022-23536`) | Pin `v1.22.0+` and restrict Alertmanager configs |
| **Denial of Service** | Heavy PromQL queries exhaust heap/CPU | Enable resource-based query eviction (`v1.22.0`) |
| **Elevation of Privilege** | Broad object-store IAM keys | Scope S3/GCS/OCI buckets strictly by prefix |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Leftover removed flag (`#7792`) | High | High | Startup exit / pinned reloads | Pre-upgrade `grep` | Remove legacy fields before `v1.22.0` |
| Equal `query_ingesters_within` / idle timeout | Medium | Medium | Startup failure | Config lint | Set `query_ingesters_within` strictly lower |
| Heavy query OOMs querier | Medium | High | `503`/`422` query spikes | Eviction metrics | Enable resource throttling and cap labels |
| Cross-cluster gossip join | High | Low | Corrupted ring ownership | Memberlist alert | Set unique `-memberlist.cluster-label` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams needing CNCF-governed, `Apache-2.0` multi-tenant long-term Prometheus storage. |
| **Positioning & Messaging** | Markets "horizontally scalable, highly available, multi-tenant, long term Prometheus" (`cortexmetrics.io`, `v1.22.0`). |
| **Distribution & Acquisition Channels** | Distributed via `cortexproject/cortex` (`5,887` stars), CNCF community, and distroless container images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no standalone vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | License-safe adoption pull: teams seeking permissive alternatives to `AGPL-3.0` Mimir deploy Cortex. |
| **Ecosystem, Partnerships & Moats** | CNCF incubation, GA native histograms, Parquet support, and OCI/AWS/GCP/Azure storage parity. |
| **Retention, Expansion & Risks** | Multi-year metric stores anchor users; competes with Thanos, VictoriaMetrics, and hosted Mimir. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Expose bounded Prometheus `/metrics` and `OTLP` endpoints compatible with Cortex (`Apache-2.0`).
* **Zero-lock-in land-and-expand path:** Run Sharbh standalone locally and connect enterprise fleets to existing Cortex clusters.
* **Boundary messaging:** Prefer `Apache-2.0` Cortex or Thanos over `AGPL-3.0` Mimir, require `v1.22.0+`, and isolate TSDB daemons outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cortex Effective Today

* Provides CNCF `Apache-2.0` multi-tenant Prometheus storage (`5,887` stars, `v1.22.0`) with GA native histograms, sharded Parquet, and resource-based query eviction.

### 2. How Sharbh Outperforms or Uses It

* **License-clean `Interop` pairing:** Routes enterprise metric archival toward `Apache-2.0` Cortex instead of `AGPL-3.0` Mimir (`srx-telemetry`, `srx-verify`, `ADR-0008`).
* **Bounded-label emission:** Protects remote queriers from cardinality explosions using fixed enum labels.
* **Zero TSDB bloat:** Keeps distributed Go services completely outside Sharbh's Rust ADE.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring multi-service rings and gossip clusters just to read local telemetry.
* Accepting dead no-op config flags silently across multiple minor versions before breaking startup (`#7790`–`#7792`).
* Allowing unthrottled queries to starve co-located workloads without eviction thresholds.

---

## Primary Sources

* [cortexproject/cortex Repository (Apache-2.0)](https://github.com/cortexproject/cortex)
* [Cortex Official Website](https://cortexmetrics.io/)
* [Cortex `v1.22.0` Release Notes](https://github.com/cortexproject/cortex/releases/tag/v1.22.0)
* [GHSA-cq2g-pw6q-hf7j (`CVE-2022-23536`)](https://github.com/cortexproject/cortex/security/advisories/GHSA-cq2g-pw6q-hf7j)

---

## Cross-References

* [Thanos Dossier](../thanos/README.md)
* [Grafana Mimir Dossier](../mimir/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
