# GreptimeDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [GreptimeTeam/greptimedb](https://github.com/GreptimeTeam/greptimedb) *(`greptime.com/product/db`)*
* **Access & License:** Split open-core: core **`Apache-2.0`** (`LICENSE`); peripheral files **`GreptimeDB Enterprise License`** (`LICENSE-ENTERPRISE`, `licenserc-enterprise.toml`)
* **Language / Stack:** **Rust** unified observability database (`src/`, `config/`, `docker/`, `docs/`, `grafana/`, `tests/`, `tests-fuzz/`, `tests-integration/`, `scripts/`, `cyborg/`, `Cargo.toml`, `Cargo.lock`, `Cross.toml`, `LICENSE`, `LICENSE-ENTERPRISE`, `licenserc.toml`, `licenserc-enterprise.toml`, `SECURITY.md`, `AGENTS.md`, `CLAUDE.md`, `flake.nix`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **GreptimeDB** (`GreptimeTeam/greptimedb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GreptimeTeam/greptimedb` | SPDX `Apache-2.0 / Enterprise` | release `v1.3.3` | stars `6,921` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `greptime` Rust binary launched via CLI flags and TOML files (`config/`). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless database server exposing SQL/PromQL/OTLP APIs. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, and `flake.nix`. |
| **Web** | Partial | Ships `grafana/` dashboard templates and HTTP SQL/status endpoints. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,921` stars, `614` forks, and `264` open issues on `GreptimeTeam/greptimedb`.
* **Split-license trap (`LICENSE-ENTERPRISE`):** Default builds omit `--features enterprise`, yet proprietary-licensed source files live directly inside the repository gated by `licenserc-enterprise.toml`.
* **Beta & nightly track:** Ships `v1.3.3` (`2026-12-18`), `v1.4.0-beta.2` (`2026-12-21`), and `v1.4.0-nightly-20261223`.
* **Fuzz & Nix setup:** Root includes `tests-fuzz/`, `tests-integration/`, `Cross.toml`, `flake.nix`, and `flake.lock`.

---

## Core Concepts and Technical Mechanisms

* **Unified Rust columnar engine (`src/`):** Stores metrics, logs, and traces inside one object-storage-backed columnar architecture.
* **In-repo enterprise license (`LICENSE-ENTERPRISE`, `licenserc-enterprise.toml`):** Proprietary files gated behind the `enterprise` Cargo feature violate Sharbh's clean monorepo policy.
* **OSS license checker (`licenserc.toml`, `LICENSE`, `licenses/`):** Tracks `Apache-2.0` headers across non-enterprise crates separately.
* **Configuration surface (`config/`, `.env.example`):** Tunes frontend, datanode, metasrv, and flownode roles via TOML.
* **Fuzz & integration suites (`tests-fuzz/`, `tests-integration/`, `tests/`):** Exercises SQL/PromQL parsing, compaction, and distributed ingestion recovery.
* **Grafana & docs assets (`grafana/`, `docs/`):** Supplies dashboards and operational documentation for observability pipelines.
* **Cross-compile & Nix toolchain (`Cross.toml`, `flake.nix`, `flake.lock`, `rust-toolchain.toml`):** Supports reproducible multi-arch Rust builds.
* **Container & release scripts (`docker/`, `scripts/`, `cliff.toml`, `taplo.toml`, `typos.toml`):** Automates image publishing and changelog generation.
* **Agent & security files (`AGENTS.md`, `CLAUDE.md`, `SECURITY.md`, `.agents/`, `.claude/`):** Documents disclosure process and coding guidelines.
* **Cargo workspace (`Cargo.toml`, `Cargo.lock`, `Makefile`):** Coordinates dozens of internal Rust crates across single-node and distributed modes.
* **Why Sharbh marks it Disqualified:** In-repo **`LICENSE-ENTERPRISE`** proprietary source files bar clean monorepo linkage under Sharbh's `Apache-2.0` boundary (matching `Metabase`, `Lightdash`, and `YugabyteDB`); Sharbh routes observability and streaming storage to pure `Apache-2.0` **`RisingWave`**, `OpenTelemetry` (`OTLP`), `Prometheus`, or `Apache Pinot`/`Druid` (`ADR-0008`).

```mermaid
flowchart LR
    Repo["greptimedb (Apache-2.0 + Enterprise)"] --> Gate["Sharbh License Boundary"]
    Gate --> Ent["LICENSE-ENTERPRISE (feature=enterprise)"]
    Ent --> Reject["Disqualified Monorepo Linkage"]
    Gate --> Alt1["RisingWave (Pure Apache-2.0 Rust)"]
    Gate --> Alt2["OTLP / Prometheus / Pinot / Druid"]
```

---

## Release Notes and Feature Evolution

* **`v1.3.3` (`2026-12-18`, pushed `2026-12-25`, `6,921` stars, `Apache-2.0 / Enterprise`):** Latest stable patch release in the `1.3.x` series.
* **`v1.4.0-beta.2` (`2026-12-21`) and `v1.4.0-nightly-20261223`:** Preview builds ahead of the `1.4.0` minor release.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `Cargo.toml`, `Cargo.lock`, `Cross.toml`, `flake.nix`, `licenserc.toml`, and `licenserc-enterprise.toml`.
* **Runtime config:** TOML files under `config/` plus `.env.example` templates.
* **Trust scope:** Exclude `GreptimeDB` monorepo code and `enterprise` Cargo features strictly from Sharbh builds.
* **Keybindings:** None; headless database binary.

---

## Developer Workflow Analysis

1. **Check monorepo license gate:** Detect `LICENSE-ENTERPRISE` and flag `GreptimeTeam/greptimedb` as `Disqualified` for Sharbh linkage.
2. **Route permissive telemetry:** Emit Sharbh observability data over open **`OTLP`** (`srx-telemetry`) into pure `Apache-2.0` backends.
3. **Avoid accidental feature flips:** Never enable `--features enterprise` in open-source build pipelines.
4. **Evaluate alternatives:** Prefer pure `Apache-2.0` **`RisingWave`** (`risingwavelabs/risingwave`), `Apache Pinot`, or `Apache Druid` for streaming/OLAP (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,921` stars, `614` forks, and `264` open issues on `GreptimeTeam/greptimedb`.
* **Ingestion throughput, compression ratio, and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md` and NVD for current CVEs (no CVEs invented).
* **Open-core license drift risk:** In-repo `LICENSE-ENTERPRISE` files gated by a Cargo feature increase accidental commercial-license exposure for downstream Rust builders.
* **User pain points:** Split `Apache-2.0` vs. proprietary `enterprise` licensing inside one repo and fast beta churn (`v1.3.3` vs. `v1.4.0-beta.2`).

---

## Architectural Trade-offs and Limitations

* **Unified Rust observability engine vs. open-core repo split:** Consolidating metrics, logs, and traces on object storage in Rust is compelling, yet shipping `LICENSE-ENTERPRISE` files inside the same workspace breaks clean `Apache-2.0` reuse.
* **Hard disqualification:** Sharbh excludes the monorepo strictly from code, prompt, schema, and primary runtime linkage.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast Rust unified observability engine (`6,921` stars, `v1.3.3`) on object storage. | In-repo `LICENSE-ENTERPRISE` splits licensing via Cargo feature flag. |
| Strong `tests-fuzz/`, `flake.nix`, and `OTLP`/PromQL/SQL protocol support. | Commercial feature gating pushes advanced ops features out of `Apache-2.0`. |

| Opportunities | Threats |
| :--- | :--- |
| Validates demand for single-engine metrics/logs/traces in Rust. | Pure `Apache-2.0` `RisingWave`, `OpenTelemetry`, `Pinot`, and `Druid` avoid split licenses. |
| Managed GreptimeCloud simplifies ops for non-compliance-constrained teams. | Enterprise Cargo-feature accidents spark legal friction during audits. |

* **Strategic takeaway:** Keep `GreptimeDB` **`Disqualified`** due to in-repo `LICENSE-ENTERPRISE` files; route streaming/observability workloads to pure `Apache-2.0` `RisingWave`, `OTLP`, `Pinot`, or `Druid`.

---

## Competitive Positioning and TCO

| Dimension | GreptimeDB (`v1.3.3`) | RisingWave (`v3.1.2`) | Materialize (`v26.56.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` + `Enterprise` | `Apache-2.0` | `BSL` (`Disqualified`) | Clean-room `Apache-2.0` core |
| Primary focus | Unified observability DB | Streaming SQL in Rust | Live SQL views | Multi-surface Rust ADE |
| Runtime | Rust | Rust (+ Java conn) | Rust | Pure Rust |
| Pricing / cost | OSS `$0` / EE paid | `$0` OSS | Paid / `BSL` | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Default OSS builds cost `$0` to run, while enterprise features require Greptime commercial licenses plus object storage and distributed compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Observability engineer:** Wants metrics, logs, and traces stored cheaply on object storage inside one Rust engine.
* **Platform developer:** Wants SQL and PromQL queries over unified telemetry without running separate stacks.
* **Security operator:** Wants unambiguous `Apache-2.0` license compliance without hidden `enterprise` Cargo features.
* **Switching costs and lock-in:** Low for standard `OTLP` ingestion; moderate to high for custom pipeline configs and `enterprise`-gated operational features.

---

## STRIDE Threat Model

| Category | Risk in GreptimeDB (`v1.3.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed unauthenticated ingestion HTTP ports | Emit `OTLP` over authenticated TLS only |
| **Tampering** | Proprietary `LICENSE-ENTERPRISE` code copied | Enforce `Disqualified` license gate |
| **Repudiation** | Unlogged admin SQL or schema drops | Audit external telemetry endpoints in `srx-telemetry` |
| **Information Disclosure** | Multi-tenant telemetry mixed in shared tables | Isolate tenants via `srx-policy` and auth |
| **Denial of Service** | High-cardinality log/metric ingestion spikes | Bound export batch sizes in `srx-telemetry` |
| **Elevation of Privilege** | Accidental `--features enterprise` build flag | Block repo from workspace dependency tree |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `LICENSE-ENTERPRISE` contamination | High | Low | Legal/license breach | Cargo license audit | Remove crate/code; route to `RisingWave`/`OTLP` |
| Unbounded cardinality memory spike | Medium | High | Node OOM or dropped logs | Metrics cardinality alert | Cap labels and export rate |
| Beta-to-GA schema drift (`v1.3 -> v1.4`) | Medium | Medium | Broken ingestion | Staging test | Stay on pinned pure `Apache-2.0` backend |
| Object-storage auth misconfig | High | Low | Telemetry data exposure | Bucket policy audit | Restrict IAM + vault keys |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native SRE and observability teams consolidating metrics, logs, and traces. |
| **Positioning & Messaging** | Markets "The open-source observability database" on object storage (`greptime.com`). |
| **Distribution & Acquisition Channels** | Distributed via `GreptimeTeam/greptimedb` (`6,921` stars), Docker, Helm, and GreptimeCloud. |
| **Pricing, Packaging & Monetization** | Split `Apache-2.0` core (`$0`) + commercial `LICENSE-ENTERPRISE` / Cloud (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Unified single-binary trials draw teams into distributed enterprise/cloud upgrades. |
| **Ecosystem, Partnerships & Moats** | Rust object-storage efficiency and native `OTLP`/PromQL/SQL breadth. |
| **Retention, Expansion & Risks** | Stored telemetry retains orgs; split licensing invites pure-`Apache-2.0` competition. |

### Sharbh Counter-GTM Playbook

* **Single `Apache-2.0` license:** Sharbh ships zero hidden `LICENSE-ENTERPRISE` source files or feature-gated proprietary traps (`ADR-0008`).
* **Open `OTLP` egress:** Emit telemetry strictly via open `OTLP` so operators pick any permissive backend freely (`srx-telemetry`).
* **Prefer pure-OSS Rust peers:** Route streaming Rust database needs to pure `Apache-2.0` `RisingWave`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes GreptimeDB Effective Today

* Demonstrates clean Rust unified storage for metrics, logs, and traces over object storage (`6,921` stars, `v1.3.3`).

### 2. How Sharbh Outperforms or Uses It

* **Hard monorepo exclusion:** Marks `GreptimeDB` **`Disqualified`** due to in-repo `LICENSE-ENTERPRISE` files (`ADR-0008`).
* **Open telemetry posture:** Emits Sharbh traces/metrics over open **`OTLP`** (`srx-telemetry`).
* **Pure `Apache-2.0` routing:** Recommends `RisingWave`, `Prometheus`, `Apache Pinot`, or `Apache Druid`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing `LICENSE-ENTERPRISE` proprietary source files inside an `Apache-2.0` Rust workspace behind a Cargo feature flag.
* Creating license-compliance ambiguity for downstream Rust packagers.
* Requiring heavy distributed observability servers for local developer sessions.

---

## Primary Sources

* [GreptimeTeam/greptimedb Repository (Split License)](https://github.com/GreptimeTeam/greptimedb)
* [GreptimeDB Official Site](https://greptime.com/product/db)
* [GreptimeDB `LICENSE-ENTERPRISE`](https://github.com/GreptimeTeam/greptimedb/blob/main/LICENSE-ENTERPRISE)
* [GreptimeDB `v1.3.3` Release Notes](https://github.com/GreptimeTeam/greptimedb/releases/tag/v1.3.3)

---

## Cross-References

* [RisingWave Dossier](../risingwave/README.md)
* [Materialize Dossier](../materialize/README.md)
* [Sentry Dossier](../sentry/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
