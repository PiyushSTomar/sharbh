# Polars

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [pola-rs/polars](https://github.com/pola-rs/polars) *(`docs.polars.io`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **Rust** + **Python** bindings (`py-polars`, `pyo3-polars`) multi-threaded DataFrame and query engine (`.cargo/`, `.github/`, `crates/`, `docs/`, `examples/`, `py-polars/`, `pyo3-polars/`, `tools/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Polars** (`pola-rs/polars`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pola-rs/polars` | SPDX `MIT` | release `py-2.2.0` | stars `40,903` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Standalone `polars-cli` (`polars-cli-0.10.0`, `2026-12-01`) SQL/expression runner. |
| **TUI** | None | No built-in terminal UI (consumed inside [Nushell](../nushell/README.md) via `nu_plugin_polars`). |
| **Desktop GUI** | None | Embeddable Rust/Python DataFrame library and CLI. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web admin UI. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `ritchie46/polars` redirects on GitHub to `pola-rs/polars`.
* **Split release tracks (`2026-11` to `2026-12`):** Publishes `polars-cli-0.10.0` (`2026-12-01`), `py-2.2.0` (`2026-11-24`), `py-2.1.0` (`2026-10-25`), and Rust crate tags `rs-0.55.2`, `rs-0.55.1`, and `rs-0.54.4`.
* **Nushell plugin pairing:** Referenced by [Nushell](../nushell/README.md) (`nu_plugin_polars`) for typed structured-data pipelines.
* **GitHub Advisories API:** Returns `[]` on `pola-rs/polars`.

---

## Core Concepts and Technical Mechanisms

* **Multi-crate Rust DataFrame workspace (`crates/`, `Cargo.toml`):** Splits core logic across `polars`, `polars-arrow`, `polars-async`, `polars-compute`, `polars-core`, `polars-expr`, `polars-ffi`, `polars-io`, and `polars-io-ext-ffi`.
* **Iceberg & database host crates (`crates/polars-iceberg-host`, `py-polars/polars-iceberg`, `py-polars/polars-database`):** Connects DataFrames directly to [Apache Iceberg](../iceberg/README.md) tables and external SQL sources.
* **Python & PyO3 plugin layer (`py-polars/`, `pyo3-polars/`):** Ships Python runtime variants (`polars-runtime-32`, `polars-runtime-64`, `polars-runtime-compat`) plus expression plugin derivations.
* **Out-of-core joins (`py-2.2.0`, `#30679`):** Enables large relational joins that spill beyond physical memory cleanly.
* **Parallel streaming cumulative aggregations (`py-2.2.0`, `#31062`):** Accelerates streaming window and cumulative calculations across CPU cores.
* **Breaking expression API refinements (`py-2.2.0`, `#31026`, `#30914`):** Adds `Expr.bin.find(_many)`, switches `Expr.str.find(_many)` to character offsets, and validates scalar function arguments at plan time.
* **SQL `DELETE` semantics (`py-2.2.0`, `#30869`):** Updates SQL `DELETE` to mutate registered tables inside `SQLContext`.
* **Null-equal joins & timestamp units (`py-2.2.0`, `#29699`):** Adds null-equal join handling and assigns `Timestamp` units properly on ingest.
* **Rust `resolver = "2"` monorepo:** Compiles dozens of fine-grained crates, trading build weight for vectorized SIMD execution speed.
* **DataFrame API vs. Sharbh SQL core:** Excels at lazy expression pipelines, whereas Sharbh uses SQL inside `srx-index` (`MIT` [DuckDB](../duckdb/README.md)).
* **Why Sharbh uses it as Interop:** Sharbh invokes Polars externally via `polars-cli`, PyO3 scripts, or `nu_plugin_polars`, keeping its heavy Rust/Python workspace outside core `srxd` builds (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    API["Python / Rust / polars-cli"] --> Expr["polars-expr Lazy Plan"]
    Expr --> Exec["polars-compute + Streaming Engine"]
    Exec --> IO["polars-io + polars-iceberg-host"]
    IO --> Arrow["polars-arrow Memory Format"]
    API --> Srx["Sharbh srx-index External Interop"]
```

---

## Release Notes and Feature Evolution

* **`py-2.2.0` (`2026-11-24`, pushed `2026-12-25`, `40,903` stars, `MIT`):** Out-of-core joins (`#30679`), parallel streaming cumulative aggregations (`#31062`), `Expr.bin.find(_many)` / char offsets (`#31026`), plan-time scalar checks (`#30914`), and SQL `DELETE` mutation in `SQLContext` (`#30869`).
* **Companion tags:** `polars-cli-0.10.0` (`2026-12-01`), `py-2.1.0` (`2026-10-25`), and Rust tags `rs-0.55.2`, `rs-0.55.1`, `rs-0.54.4`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `resolver = "2"`, `crates/*`, `py-polars/*`, `pyo3-polars/*`, `LICENSE` (`MIT`).
* **Repository layout:** `.cargo/`, `crates/`, `docs/`, `examples/`, `py-polars/`, `pyo3-polars/`, `tools/`.
* **Configuration surface:** Environment variables (`POLARS_MAX_THREADS`, streaming chunk sizes, temp spill dirs), Python `pl.Config`, and `polars-cli` flags.
* **Keybindings:** Library/CLI only; no interactive UI keybindings.

---

## Developer Workflow Analysis

1. **Pin matching `py-*` and `rs-*` tags:** Separate Python (`py-2.2.0`) and Rust (`rs-0.55.2`) versioning avoids silent breaking changes (`#31026`, `#30869`).
2. **Audit `SQLContext` write queries:** Remember `SQL DELETE` mutates registered tables in `py-2.2.0+` (`#30869`).
3. **Bound temp spill directories:** Out-of-core joins (`#30679`) require monitored scratch disk space.
4. **Invoke externally from Sharbh:** Keep Polars' heavy crate graph out of `srxd` compilation (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `40,903` stars on `pola-rs/polars` (`MIT`), `py-2.2.0` / `rs-0.55.2` / `polars-cli-0.10.0`.
* **Execution latency, compile time, and RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `pola-rs/polars`.
* **FFI/extension surface (`polars-ffi`, `polars-io-ext-ffi`, `pyo3-polars`):** Dynamic IO/expression plugins execute native code outside Rust's borrow checker.
* **User pain points:** Long Rust cold compile times across `crates/*`, rapid breaking changes across `rs-0.5x` and `py-2.x`, and confusing multi-track release tags (`polars-cli-*`, `py-*`, `rs-*`).

---

## Architectural Trade-offs and Limitations

* **Blazing DataFrame speed vs. build weight and API velocity:** Custom Arrow kernels (`polars-arrow`, `polars-compute`) and out-of-core streaming deliver top single-node speed under `MIT`, yet bring heavy compile times and frequent breaking releases.
* **External analytics boundary:** Sharbh keeps `srxd` lean and calls Polars only as an external `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massively popular `MIT` Rust DataFrame engine (`40,903` stars, `py-2.2.0`, `rs-0.55.2`). | Heavy Rust compile times and frequent breaking changes across split `py-*`/`rs-*` tags. |
| Out-of-core joins (`#30679`), streaming aggregations, `SQLContext`, and Iceberg integration. | Less drop-in SQL breadth than [DuckDB](../duckdb/README.md); FFI plugins bypass Rust safety. |

| Opportunities | Threats |
| :--- | :--- |
| Cleanly pairs with [Nushell](../nushell/README.md) (`nu_plugin_polars`) and external Python workflows. | [DuckDB](../duckdb/README.md) and [Apache DataFusion](../datafusion/README.md) dominate pure SQL pipelines. |
| `polars-cli` enables lightweight shell analytics without Python environments. | Rapid version splits frustrate enterprise pin stability. |

* **Strategic takeaway:** Keep Polars as an `MIT` `Interop` analytics tool via `polars-cli` and external workflows without bloating Sharbh's core `Cargo.lock`.

---

## Competitive Positioning and TCO

| Dimension | Polars (`py-2.2.0` / `rs-0.55.2`) | Apache DataFusion (`57.0.0-dev`) | DuckDB (`Foundation`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `MIT` | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Primary interface | DataFrame + SQLContext | SQL + DataFrame | Embedded SQL OLAP | Multi-surface Rust ADE |
| Runtime | Rust + Python | Pure Rust (`1.95.0`) | C++ (`libduckdb-sys`) | Pure Rust (`1.92.0+`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; engineering spend covers upgrade migrations across fast `rs-*`/`py-*` releases and CI compile time.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data scientist/engineer:** Wants fast lazy DataFrames in Python/Rust with out-of-core joins (`#30679`) replacing slow single-threaded Pandas.
* **Shell power user:** Wants `polars-cli` or `nu_plugin_polars` inside [Nushell](../nushell/README.md) for typed table pipelines.
* **Platform team:** Wants permissive `MIT` analytics over [Apache Iceberg](../iceberg/README.md) without JVM clusters.
* **Switching costs and lock-in:** Low for Parquet/Arrow storage, moderate for custom Polars expression trees and `pyo3-polars` plugins; fast breaking releases create upgrade friction.

---

## STRIDE Threat Model

| Category | Risk in Polars (`py-2.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Remote IO cloud creds mishandled | Keep credentials scoped and redacted |
| **Tampering** | Untrusted `polars-io-ext-ffi` plugins | Block dynamic native IO plugins by default |
| **Repudiation** | Unlogged `SQLContext` mutations | Audit external query runs separately |
| **Information Disclosure** | Spill files on shared `/tmp` | Isolate scratch spill dirs per user |
| **Denial of Service** | Out-of-core join disk exhaustion | Cap spill size and `POLARS_MAX_THREADS` |
| **Elevation of Privilege** | Unsafe Python UDF / PyO3 plugins | Run untrusted scripts outside `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Breaking `py-2.2` / `rs-0.55` upgrade | Medium | High | Pipeline/query breakage | CI pin test | Lock exact version tags |
| Out-of-core join disk spill full | Medium | Medium | Failed job on host | Disk usage alert | Bound temp dir and partitions |
| Untrusted `polars-ffi` plugin load | High | Low | Arbitrary native code exec | Plugin allowlist | Disable unverified FFI plugins |
| Unexpected `SQL DELETE` mutation | Low | Medium | Modified registered table | Query review | Enforce read-only `SQLContext` policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python/Rust data engineers, ML teams, and analysts migrating off single-threaded Pandas. |
| **Positioning & Messaging** | Markets "blazingly fast DataFrames in Rust, Python, Node.js, R, and SQL" (`docs.polars.io`, `py-2.2.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, crates.io, `pola-rs/polars` (`40,903` stars), and Polars Cloud. |
| **Pricing, Packaging & Monetization** | Free `MIT` OSS (`$0`); Pola.rs Inc. sells distributed Polars Cloud (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Viral Pandas-replacement benchmarks drive bottom-up adoption into distributed cloud compute. |
| **Ecosystem, Partnerships & Moats** | Massive `40,903`-star community, multi-language bindings, SIMD Rust core, and Iceberg support. |
| **Retention, Expansion & Risks** | Expression ergonomics retain Python/Rust users; fast breaking releases test enterprise stability. |

### Sharbh Counter-GTM Playbook

* **Keep `srxd` compile time fast:** Never pull the full Polars workspace into Sharbh core crates (`ADR-0008`).
* **External CLI/shell integration:** Expose Polars cleanly inside external terminal workflows ([Nushell](../nushell/README.md), `polars-cli`).
* **Protect spill storage:** Isolate temp scratch dirs whenever out-of-core analytics run locally.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Polars Effective Today

* Combines `MIT` licensing, `40,903` stars, SIMD Rust execution, out-of-core joins (`py-2.2.0`), streaming aggregations, Iceberg support, and Python/CLI bindings.

### 2. How Sharbh Outperforms or Uses It

* **Lean external interop:** Pairs cleanly with [Nushell](../nushell/README.md) and `polars-cli` without inflating `srxd` build times (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Safe native boundaries:** Prohibits untrusted dynamic FFI plugins inside local ADE workflows.
* **SQL-first local index:** Keeps embedded workstation indexing on unified SQL traits inside `srx-index`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing `py-*`, `rs-*`, and `polars-cli-*` release streams in one ambiguous GitHub tag feed.
* Shipping frequent breaking expression changes without long-term stability branches.
* Leaving FFI extension boundaries unguarded against untrusted native plugins.

---

## Primary Sources

* [pola-rs/polars Repository (MIT)](https://github.com/pola-rs/polars)
* [Polars Official Documentation](https://docs.polars.io)
* [Polars `py-2.2.0` Release Notes](https://github.com/pola-rs/polars/releases/tag/py-2.2.0)
* [Polars `polars-cli-0.10.0` Release](https://github.com/pola-rs/polars/releases/tag/polars-cli-0.10.0)

---

## Cross-References

* [Apache DataFusion Dossier](../datafusion/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [Nushell Dossier](../nushell/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
