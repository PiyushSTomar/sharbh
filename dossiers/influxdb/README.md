# InfluxDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [influxdata/influxdb](https://github.com/influxdata/influxdb) *(`influxdata.com`)*
* **Access & License:** Open-source, **Apache-2.0** (dual **`MIT`** / **`Apache-2.0`** via `LICENSE-MIT` and `LICENSE-APACHE`)
* **Language / Stack:** **Rust** workspace time-series and real-time analytics datastore (`.cargo/`, `.claude/`, `cli_types/`, `core/`, `docker/`, `influxdb3/`, `influxdb3_authz/`, `influxdb3_cache/`, `influxdb3_catalog/`, `influxdb3_processing_engine/`, `influxdb3_py_api/`, `influxdb3_query_executor/`, `influxdb3_server/`, `influxdb3_wal/`, `influxdb3_write/`, `object_store_limit/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **InfluxDB** (`influxdata/influxdb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `influxdata/influxdb` | SPDX `Apache-2.0` | release `v3.12.4` | stars `31,910` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `influxdb3` Rust server and CLI commands (`influxdb3/`, `influxdb3_commands/`, `influxdb3_client/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Headless time-series server. |
| **IDE** | Partial | Repository includes `.claude/` contributor metadata; no official IDE extension. |
| **Web** | None | HTTP/SQL/Flight APIs only; browser UIs run externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `influxdb/influxdb` redirects on GitHub to `influxdata/influxdb`.
* **`HEAD` S3 credential reload fix (`v3.12.4`):** With `--aws-credentials-file`, `HEAD` requests returning `400` now reload expired credentials and retry once (matching `GET`/`PUT`).
* **Dual `Core` / `Enterprise` release notes:** Release bodies cover open-source `InfluxDB 3 Core` alongside commercial `Enterprise` flags such as `--compacted-data-max-generation-detail-size`.
* **Three maintained lines (`2026-12`):** Upstream released `v3.12.4` and `v3.11.11` (`2026-12-21`) alongside legacy `v2.10.3` (`2026-12-08`).

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust v3 workspace (`Cargo.toml`):** Splits server crates across `influxdb3`, `influxdb3_authz`, `influxdb3_cache`, `influxdb3_catalog`, `influxdb3_query_executor`, `influxdb3_server`, `influxdb3_wal`, and `influxdb3_write`.
* **Object-store-native durability (`object_store_limit/`, `object_store_utils/`):** Stores columnar Parquet files on local disk or S3-compatible stores like [RustFS](../rustfs/README.md).
* **Embedded processing engine (`influxdb3_processing_engine/`, `influxdb3_py_api/`):** Supports programmable triggers and Python API bindings for real-time transforms.
* **Catalog and system tables (`influxdb3_catalog/`, `influxdb3_system_tables/`):** Exposes operational metadata through queryable SQL system tables.
* **Authz crate boundary (`influxdb3_authz/`):** Isolates authentication and authorization checks inside a dedicated Rust crate.
* **S3 `HEAD` credential retry (`v3.12.4`):** Reloads `--aws-credentials-file` and retries once when S3 rejects a `HEAD` request with `400`.
* **Parquet index memory cap (Enterprise note, `v3.12.4`):** Adds `--compacted-data-max-generation-detail-size` to bound file index memory.
* **Dual permissive license:** Ships `MIT` (`LICENSE-MIT`) and `Apache-2.0` (`LICENSE-APACHE`), aligning cleanly with Sharbh's allowlist.
* **Agentic contributor metadata:** Tracks `.claude/` inside the workspace root.
* **Security advisory status:** GitHub Security Advisories returns `[]` (`0` published GHSAs as of `2026-12-25`).
* **Why Sharbh uses it as Interop:** Sharbh keeps separate time-series database servers outside `srxd` and targets `InfluxDB 3 Core` optionally over HTTP/SQL (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`), avoiding [TimescaleDB](../timescaledb/README.md)'s `TSL` tree.

```mermaid
flowchart LR
    Ingest["Metrics / Events (HTTP Line / OTLP)"] --> IDB["InfluxDB 3 Core v3.12.4 (Rust, Apache-2.0)"]
    IDB --> WAL["influxdb3_wal + Parquet"]
    WAL --> S3["Local Disk / RustFS S3"]
    IDB --> Srx["Sharbh srx-verify Endpoint Audit"]
```

---

## Release Notes and Feature Evolution

* **`v3.12.4` (`2026-12-21`, pushed `2026-12-23`, `31,910` stars, dual `MIT`/`Apache-2.0`):** Fixed expired `--aws-credentials-file` reloads on S3 `HEAD` `400` responses; Enterprise release notes added `--compacted-data-max-generation-detail-size`.
* **Parallel maintenance lines:** `v3.11.11` (`2026-12-21`) and legacy `v2.10.3` (`2026-12-08`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** Rust crates `influxdb3*`, `object_store_limit`, `object_store_utils`, `LICENSE-MIT`, `LICENSE-APACHE`.
* **Configuration surface:** `influxdb3` CLI flags, `--aws-credentials-file`, object-store backend URIs, and auth token flags.
* **Keybindings:** None (CLI server and HTTP/SQL API).

---

## Developer Workflow Analysis

1. **Pin `v3.12.4+` for S3 deployments:** Avoid `HEAD` `400` failures when rotating `--aws-credentials-file` tokens.
2. **Pair with `Apache-2.0` object storage:** Back `InfluxDB 3 Core` with local disk or [RustFS](../rustfs/README.md).
3. **Scope tokens via `influxdb3_authz`:** Apply least-privilege read/write tokens per bucket/database.
4. **Keep DB servers external to Sharbh:** Query optionally over HTTP/SQL from `srx-verify` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `31,910` stars on `influxdata/influxdb` (dual `MIT`/`Apache-2.0`), release `v3.12.4`.
* **Ingest throughput, query latency, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** `[]` (`0` published GHSAs as of `2026-12-25`).
* **User pain points:** Feature separation between OSS `Core` and commercial `Enterprise` (clustering/index memory flags), `v2`-to-`v3` migration friction, and embedded Python engine (`influxdb3_py_api`) attack-surface considerations.

---

## Architectural Trade-offs and Limitations

* **Modern Rust/Parquet object-store design vs. Core/Enterprise feature split:** Eliminates JVM/Go GC pauses and uses permissive dual `MIT`/`Apache-2.0`, yet reserves enterprise scale features and index bounds like `--compacted-data-max-generation-detail-size` for paid Enterprise builds.
* **External database target:** Sharbh keeps time-series databases outside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive dual `MIT`/`Apache-2.0` **Rust** workspace (`31,910` stars, `v3.12.4`) backed by Parquet/object stores. | Key enterprise features (clustering, index memory flag) sit in paid Enterprise rather than OSS Core. |
| Cleanly separates `influxdb3_authz`, `influxdb3_wal`, and `object_store_limit`; zero GHSAs. | Major `v2.x` -> `v3.x` architecture shift creates migration work for legacy users. |

| Opportunities | Threats |
| :--- | :--- |
| Strong permissive replacement for source-available [TimescaleDB](../timescaledb/README.md) (`TSL`) setups. | [ClickHouse](../clickhouse/README.md) and [VictoriaMetrics](../victoriametrics/README.md) compete fiercely on OSS analytics scale. |
| Pairs natively with `Apache-2.0` [RustFS](../rustfs/README.md) S3 storage. | Embedded Python engine (`influxdb3_py_api`) introduces scripting sandbox risks if enabled blindly. |

* **Strategic takeaway:** Model InfluxDB 3 Core strictly as external dual `MIT`/`Apache-2.0` `Interop`, avoiding Enterprise lock-in while benefiting from Rust/Parquet durability.

---

## Competitive Positioning and TCO

| Dimension | InfluxDB 3 Core (`v3.12.4`) | VictoriaMetrics (`Interop`) | TimescaleDB (`2.32.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Dual `MIT`/`Apache-2.0` | `Apache-2.0` | Split `Apache-2.0`/`TSL` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Runtime | Rust + Parquet | Go | C PostgreSQL ext | Pure Rust |
| Storage | Object store / local disk | Custom TSDB | PG heap + chunks | Local append-only store |
| Pricing / cost | `$0` Core (Enterprise paid) | `$0` OSS | `$0` OSS/TSL (cloud paid) | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS Core license cost; object-store I/O and optional Enterprise licensing shape larger cluster TCO.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Observability/IoT engineer:** Wants fast Rust time-series ingestion backed by durable Parquet object storage.
* **Platform operator:** Wants reliable S3 credential rotation (`v3.12.4`) and clean `MIT`/`Apache-2.0` licensing.
* **Data team:** Wants SQL queries over time-series data without [TimescaleDB](../timescaledb/README.md)'s `TSL` restrictions.
* **Switching costs and lock-in:** Low for open Parquet files on S3, moderate for `influxdb3_processing_engine` Python triggers and `v2`-to-`v3` migrations.

---

## STRIDE Threat Model

| Category | Risk in InfluxDB (`v3.12.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Stale/leaked S3 credentials file | Short-lived IAM roles + `v3.12.4+` reload fix |
| **Tampering** | Untrusted Python trigger scripts | Disable `influxdb3_py_api` unless audited |
| **Repudiation** | Unlogged auth token changes | Track DB configs and token rotation in CI |
| **Information Disclosure** | Over-broad read tokens | Scope tokens strictly via `influxdb3_authz` |
| **Denial of Service** | Unbounded Parquet index memory (Core) | Bound retention windows + query limits |
| **Elevation of Privilege** | Admin token reuse across services | Use least-privilege per-service tokens |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Expired S3 token on `HEAD` (`< v3.12.4`) | Medium | Medium | Object-store read failures | HTTP `400` S3 logs | Upgrade to `v3.12.4+` |
| Unbounded query/index RAM | High | Low | Server OOM restart | Memory alert | Narrow query window / retention |
| Legacy `v2` -> `v3` incompatibility | Medium | High | Broken legacy Flux/CLI scripts | Upgrade audit | Pin `v2.10.3` or migrate queries |
| Unsafe Python trigger code | High | Low | Server-side code execution | Code review | Keep triggers disabled or sandboxed |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | IoT, telemetry, and real-time analytics teams adopting Rust/Parquet time-series engines. |
| **Positioning & Messaging** | Markets "Scalable datastore for metrics, events, and real-time analytics" (`influxdata.com`, `v3.12.4`). |
| **Distribution & Acquisition Channels** | Distributed via `influxdata/influxdb` (`31,910` stars), Docker, Cargo, and InfluxData Cloud/Enterprise. |
| **Pricing, Packaging & Monetization** | Free dual `MIT`/`Apache-2.0` Core + paid Enterprise/Cloud (`Undisclosed` exact ARR). |
| **Sales Motion & Adoption Loop** | Open-core funnel: teams adopt Core locally and upgrade to Enterprise for scale/HA controls. |
| **Ecosystem, Partnerships & Moats** | Strong `31,910`-star brand, Parquet interoperability, and `Apache Arrow`/DataFusion lineage. |
| **Retention, Expansion & Risks** | Parquet openness reduces lock-in; [ClickHouse](../clickhouse/README.md) and [VictoriaMetrics](../victoriametrics/README.md) compete strongly. |

### Sharbh Counter-GTM Playbook

* **Parquet and `Apache-2.0` alignment:** Connect optionally to `InfluxDB 3 Core` with zero license conflict (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Credential-reload discipline:** Mirror `v3.12.4`'s rule — reload expiring credentials identically across `GET`, `PUT`, and `HEAD`.
* **External DB boundary:** Keep time-series servers outside `srxd` memory budgets.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes InfluxDB Effective Today

* Rebuilds time-series storage in pure **Rust** over Parquet and object stores under dual `MIT`/`Apache-2.0` (`31,910` stars, `v3.12.4`).

### 2. How Sharbh Outperforms or Uses It

* **Consistent credential reload:** Mirrors `v3.12.4`'s `HEAD`/`GET`/`PUT` retry symmetry across HTTP clients (`srx-verify`, `srx-policy`, `srxd`, `ADR-0008`).
* **Pure `Apache-2.0` local core:** Avoids any `Core` vs. `Enterprise` feature wall inside Sharbh itself.
* **Clean optional interop:** Queries `InfluxDB 3 Core` externally over HTTP/SQL without bundling Python engines.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Reloading expiring credentials on `GET`/`PUT` while forgetting `HEAD` requests (`< v3.12.4`).
* Reserving core memory-bounding flags (`--compacted-data-max-generation-detail-size`) for paid Enterprise editions.
* Maintaining split major architectures (`v2` vs. `v3`) with breaking query-engine shifts.

---

## Primary Sources

* [influxdata/influxdb Repository (MIT / Apache-2.0)](https://github.com/influxdata/influxdb)
* [InfluxData Official Website](https://influxdata.com)
* [InfluxDB `v3.12.4` Release Notes](https://github.com/influxdata/influxdb/releases/tag/v3.12.4)
* [InfluxDB `Cargo.toml` Workspace](https://github.com/influxdata/influxdb/blob/main/Cargo.toml)

---

## Cross-References

* [VictoriaMetrics Dossier](../victoriametrics/README.md)
* [ClickHouse Dossier](../clickhouse/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [TimescaleDB Dossier](../timescaledb/README.md)
* [RustFS Dossier](../rustfs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
