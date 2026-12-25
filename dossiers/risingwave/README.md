# RisingWave

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [risingwavelabs/risingwave](https://github.com/risingwavelabs/risingwave) *(`go.risingwave.com/slack`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`, single `licenserc.toml`, zero enterprise license file)
* **Language / Stack:** **Rust** + **Java** streaming SQL database (`src/`, `standalone/`, `dashboard/`, `risedev/`, `proto/`, `java/`, `docker/`, `docs/`, `grafana/`, `e2e_test/`, `integration_tests/`, `scripts/`, `lints/`, `Cargo.toml`, `Cargo.lock`, `licenserc.toml`, `Makefile.toml`, `SECURITY.md`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.gemini/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RisingWave** (`risingwavelabs/risingwave`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `risingwavelabs/risingwave` | SPDX `Apache-2.0` | release `v3.1.2` | stars `9,477` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `risingwave` binary, `risedev/` local cluster orchestrator, and `standalone/` runner. |
| **TUI** | Partial | Interactive status output via `risedev` and standard `psql` wire-protocol clients. |
| **Desktop GUI** | None | Headless distributed streaming database. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.gemini/`, and `.vscode/`. |
| **Web** | Full | Ships built-in `dashboard/` console and `grafana/` monitoring templates. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `singularity-data/risingwave` redirects on GitHub to `risingwavelabs/risingwave`.
* **Verified repository scale:** `9,477` stars, `890` forks, and `1,559` open issues on `risingwavelabs/risingwave`.
* **Clean single license:** Ships pure `Apache-2.0` (`LICENSE`, `licenserc.toml`) with zero `LICENSE-ENTERPRISE` split — preferred over `BSL` `Materialize`.
* **Upcoming major minor:** `v3.2.0-rc.1` (`2026-12-15`) follows stable `v3.1.2` (`2026-11-23`) and `v3.0.6` (`2026-11-20`).

---

## Core Concepts and Technical Mechanisms

* **Streaming SQL engine (`src/`):** Incrementally maintains PostgreSQL-compatible materialized views over Kafka, CDC, and object-storage streams in Rust.
* **Standalone mode (`standalone/`):** Consolidates frontend, compute, meta, and compactor roles into a single process for lightweight testing.
* **Java connector bridge (`java/`):** Integrates JVM CDC and lakehouse connectors (Debezium, Iceberg, Hudi) alongside native Rust sources.
* **Built-in dashboard (`dashboard/`):** Visualizes streaming DAG fragments, backpressure, actor throughput, and cluster health.
* **Local dev orchestrator (`risedev/`, `risedev.yml`):** Spins up multi-component local topologies with Kafka, MinIO, and Prometheus.
* **Protobuf contracts (`proto/`):** Defines internal RPCs across meta, frontend, compute, and compactor nodes.
* **License enforcement (`licenserc.toml`, `LICENSE`):** Verifies uniform `Apache-2.0` compliance across repository files.
* **Verification suites (`e2e_test/`, `integration_tests/`, `lints/`):** Covers SQL correctness, recovery, sink delivery, and style rules.
* **Docker & Grafana (`docker/`, `grafana/`, `docs/`):** Packages production deployments and observability dashboards.
* **Agent guidance (`AGENTS.md`, `CLAUDE.md`, `.agents/`, `.gemini/`):** Aligns AI-assisted engineering workflows inside the repo.
* **Why Sharbh uses it as Interop:** Sharbh prefers pure `Apache-2.0` Rust **`RisingWave`** over `BSL` **`Materialize`**; it queries materialized views read-only over PostgreSQL wire protocol via `srx-mcp` and `srx-policy` with TLS and `srx-vault` creds, keeping distributed state outside `srxd` (`ADR-0008`).

```mermaid
flowchart LR
    Stream["Kafka / CDC / Iceberg Sources"] --> RW["RisingWave (src/ Pure Apache-2.0)"]
    RW --> MV["Incremental Materialized Views"]
    MV --> PG["PostgreSQL Wire Protocol (TLS)"]
    Agent["Sharbh / srx-mcp"] --> PG
    Vault["srx-vault Read-Only Creds"] --> PG
```

---

## Release Notes and Feature Evolution

* **`v3.1.2` (`2026-11-23`, pushed `2026-12-25`, `9,477` stars, `Apache-2.0`):** Latest stable release for real-time event streaming and agentic AI workloads.
* **`v3.2.0-rc.1` (`2026-12-15`):** Release candidate introducing the next minor series.
* **`v3.0.6` (`2026-11-20`):** Parallel maintenance release in the `3.0.x` line.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace & build config:** `Cargo.toml`, `Cargo.lock`, `Makefile.toml`, `clippy.toml`, `rustfmt.toml`, `rust-toolchain`, and `tomlfmt.toml`.
* **Dev & deploy config:** `risedev.yml`, `docker/`, `grafana/`, and `standalone/`.
* **Trust scope:** Enforce TLS and least-privilege PostgreSQL roles on frontend endpoints; isolate `java/` connector hosts and object-store creds in `srx-vault`.
* **Keybindings:** Standard `psql` editing when connecting via PostgreSQL clients.

---

## Developer Workflow Analysis

1. **Test locally:** Run `standalone/` mode inside `srx-sandbox` or isolated containers for fast SQL materialized-view iteration.
2. **Harden connectors:** Isolate `java/` CDC/source connectors with least-privilege database credentials from `srx-vault`.
3. **Query read-only:** Expose materialized views over TLS-secured PostgreSQL wire protocol gated by `srx-policy`.
4. **Consume from Sharbh:** Pull live derived views into agent context via `srx-mcp` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,477` stars, `890` forks, and `1,559` open issues on `risingwavelabs/risingwave` (`Apache-2.0`).
* **Materialized-view lag, throughput, and memory footprint:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md` and NVD for current CVEs (no CVEs invented).
* **Connector & dashboard exposure:** Unauthenticated `dashboard/` ports or broad `java/` CDC credentials expose streaming topologies and upstream databases.
* **User pain points:** Large `1,559` open-issue backlog, object-store/meta-node operational tuning at scale, and hybrid Rust + Java build requirements for external CDC connectors.

---

## Architectural Trade-offs and Limitations

* **Pure `Apache-2.0` Rust streaming SQL vs. distributed state ops:** Clean license and PostgreSQL-wire DX beat `BSL` `Materialize`, yet production clusters still require object storage, meta stores, and careful compaction tuning.
* **External streaming DB:** Sharbh keeps RisingWave strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure `Apache-2.0` Rust streaming SQL (`9,477` stars, `v3.1.2`) with zero EE split. | Large `1,559` open-issue backlog and hybrid `java/` connector dependency. |
| PostgreSQL wire compatibility, `standalone/` mode, and built-in `dashboard/`. | Production clusters need object storage, meta store, and compaction ops. |

| Opportunities | Threats |
| :--- | :--- |
| Direct permissive replacement for `BSL`-licensed **`Materialize`**. | `Apache Flink` and `Spark` Structured Streaming hold deeper enterprise share. |
| Clean live-data layer for agentic AI context via `srx-mcp`. | Unsecured `dashboard/` or CDC source creds expand attack surface. |

* **Strategic takeaway:** Route streaming SQL materialized views to pure `Apache-2.0` **`RisingWave`** over `Disqualified` `Materialize` (`BSL`), gating PostgreSQL endpoints read-only through `srx-policy`.

---

## Competitive Positioning and TCO

| Dimension | RisingWave (`v3.1.2`) | Materialize (`v26.56.0`) | GreptimeDB (`v1.3.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `BSL` (`Disqualified`) | `Apache-2.0` + `Enterprise` | Clean-room `Apache-2.0` core |
| Primary focus | Rust streaming SQL views | Live SQL views | Unified observability DB | Multi-surface Rust ADE |
| Runtime | Rust (+ Java conn) | Rust | Rust | Pure Rust |
| Pricing / cost | `$0` OSS | Paid / `BSL` | OSS `$0` / EE paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund compute/compactor nodes, object storage (S3/GCS/MinIO), meta store DBs, and optional RisingWave Cloud hosting.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants incremental SQL materialized views without writing stateful JVM streaming jobs.
* **AI agent developer:** Wants live, low-latency SQL views accessible via standard Postgres drivers and `srx-mcp`.
* **Security operator:** Wants pure `Apache-2.0` licensing, TLS PostgreSQL auth, and locked `dashboard/` ports.
* **Switching costs and lock-in:** Low for standard PostgreSQL SQL queries; moderate for custom CDC source definitions and sink pipelines.

---

## STRIDE Threat Model

| Category | Risk in RisingWave (`v3.1.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated PostgreSQL or `dashboard/` access | Require TLS + strong auth; creds in `srx-vault` |
| **Tampering** | Unauthorized sink/source SQL DDL changes | Give agents read-only roles via `srx-policy` |
| **Repudiation** | Unlogged view or sink modifications | Audit external SQL access in `srx-telemetry` |
| **Information Disclosure** | Broad CDC source credentials in DDL | Inject least-privilege tokens from `srx-vault` |
| **Denial of Service** | Unbounded streaming joins exhaust memory | Cap state TTLs and resource quotas |
| **Elevation of Privilege** | Over-scoped `java/` connector pod IAM | Isolate connector processes and IAM roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed `dashboard/` or meta port | High | Medium | Topology leak / admin risk | Network port scan | Bind privately behind SSO/VPN |
| State-table OOM on unbounded join | Medium | High | Compute actor restarts | `dashboard/` backpressure alert | Add watermark/window bounds |
| CDC source schema drift | Medium | Medium | Broken materialized view | Lag/error metric | Pin schema evolution + replay |
| `v3.1 -> v3.2` upgrade regression | Medium | Medium | Delayed recovery | Staging RC test | Stay on pinned `v3.1.2` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Real-time analytics, fintech, and agentic AI teams replacing heavy `Flink` or `BSL` `Materialize`. |
| **Positioning & Messaging** | Markets "Event streaming platform for agentic AI" with pure `Apache-2.0` licensing (`risingwave`). |
| **Distribution & Acquisition Channels** | Distributed via `risingwavelabs/risingwave` (`9,477` stars), Docker, Helm, and RisingWave Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); RisingWave Cloud commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | `standalone/` SQL quickstart converts teams into distributed clusters and managed cloud. |
| **Ecosystem, Partnerships & Moats** | Pure `Apache-2.0` Rust moat against `BSL` `Materialize` and strong Postgres wire compat. |
| **Retention, Expansion & Risks** | Live materialized-view pipelines retain teams; `Apache Flink` holds entrenched enterprise accounts. |

### Sharbh Counter-GTM Playbook

* **Preferred permissive target:** Route streaming SQL needs directly to pure `Apache-2.0` `RisingWave` over `Disqualified` `Materialize` (`ADR-0008`).
* **Read-only agent SQL:** Gate PostgreSQL-wire materialized views with `srx-policy` and `srx-vault`.
* **Light local daemon:** Keep `srxd` pure Rust without bundling streaming cluster runtimes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RisingWave Effective Today

* Offers a clean, pure **`Apache-2.0`** Rust streaming SQL database (`9,477` stars, `v3.1.2`) with PostgreSQL wire compatibility, `standalone/` mode, and built-in `dashboard/`.

### 2. How Sharbh Outperforms or Uses It

* **External streaming interop:** Queries materialized views read-only over TLS PostgreSQL wire protocol via `srx-mcp` and `srx-policy` (`ADR-0008`).
* **Vaulted credentials:** Brokers database and CDC tokens inside `srx-vault`.
* **Pure-Rust alignment:** Mirrors Sharbh's `Apache-2.0` single-license discipline cleanly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring distributed object storage, meta nodes, and JVM CDC bridges for local developer tooling.
* Leaving internal `dashboard/` or meta RPC endpoints accessible without authentication.
* Running unbounded stateful joins without strict timeout and memory limits.

---

## Primary Sources

* [risingwavelabs/risingwave Repository (Apache-2.0)](https://github.com/risingwavelabs/risingwave)
* [RisingWave `v3.1.2` Release Notes](https://github.com/risingwavelabs/risingwave/releases/tag/v3.1.2)
* [RisingWave `LICENSE` (`Apache-2.0`)](https://github.com/risingwavelabs/risingwave/blob/main/LICENSE)
* [RisingWave `SECURITY.md`](https://github.com/risingwavelabs/risingwave/blob/main/SECURITY.md)

---

## Cross-References

* [Materialize Dossier](../materialize/README.md)
* [GreptimeDB Dossier](../greptimedb/README.md)
* [Apache Flink Dossier](../flink/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
