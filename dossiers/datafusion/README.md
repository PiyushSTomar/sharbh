# Apache DataFusion

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/datafusion](https://github.com/apache/datafusion) *(`datafusion.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.95.0"`, workspace `version = "57.0.0-dev"` in `Cargo.toml`) extensible Arrow SQL query engine (`.ai/`, `.cargo/`, `.devcontainer/`, `.github/`, `benchmarks/`, `ci/`, `datafusion-cli/`, `datafusion-examples/`, `datafusion/`, `dev/`, `docs/`, `python/`, `test-utils/`, `xtask/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache DataFusion** (`apache/datafusion`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/datafusion` | SPDX `Apache-2.0` | release `python-0.4.0` | stars `9,839` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `datafusion-cli` interactive SQL REPL and batch query runner (`datafusion-cli/`). |
| **TUI** | Partial | Interactive `datafusion-cli` terminal REPL. |
| **Desktop GUI** | None | Embeddable Rust query-engine library and CLI. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web server or console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `apache/arrow-datafusion` redirects on GitHub to `apache/datafusion`.
* **Tag-only GitHub releases:** GitHub Releases API returns `[]`; top tags include legacy `python-0.4.0` and `ballista-0.7.0` while workspace `Cargo.toml` stands at `version = "57.0.0-dev"`.
* **MSRV gap vs. Sharbh:** Requires `rust-version = "1.95.0"` (`edition = "2024"`), above Sharbh's rolling MSRV floor `1.92.0+`.
* **GitHub Advisories API:** Returns `[]` on `apache/datafusion` (ASF tracks CVEs through ASF channels).

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust Arrow query engine (`datafusion/core`, `datafusion/common`):** Parses SQL and builds vectorized Apache Arrow execution plans entirely in Rust with zero C++ toolchain required.
* **Catalog & datasource crates (`datafusion/catalog`, `datafusion/catalog-listing`, `datafusion/datasource`):** Abstracts external tables across `datasource-parquet`, `datasource-arrow`, `datasource-avro`, `datasource-csv`, and `datasource-json`.
* **Logical & physical optimizer split (`datafusion/expr`, `datafusion/optimizer`, `datafusion/physical-expr`, `datafusion/physical-optimizer`):** Applies rule-based rewrites before scheduling multi-core vectorized operators (`datafusion/execution`).
* **Modular function packs (`datafusion/functions`, `functions-aggregate`, `functions-nested`, `functions-window`, `functions-table`):** Keeps scalar, aggregate, window, and table functions cleanly separated for custom embedding.
* **FFI & Python bindings (`datafusion/ffi`, `python/`):** Exposes C-ABI extension hooks for cross-language plugins alongside Python DataFrame APIs.
* **Fuzzing & benchmarks (`datafusion/fuzz`, `benchmarks/`, `test-utils/`):** Runs continuous SQL fuzzing and benchmark suites inside a pure-Rust `xtask/` workspace.
* **Zero-C++ alternative to DuckDB:** Eliminates the `1–5 min` cold C++ compilation cost of bundled `duckdb` (`libduckdb-sys`) and OpenSSL/rustls link risks.
* **MSRV consideration (`1.95.0` vs `1.92.0+`):** Currently exceeds Sharbh's rolling `1.92.0+` MSRV baseline, so it remains `Interop` / future evaluation rather than an active core dependency.
* **CLI & examples (`datafusion-cli/`, `datafusion-examples/`):** Ships standalone query execution tooling and developer integration guides.
* **Agent metadata directory (`.ai/`):** Maintains contributor AI workflow files directly at the repo root alongside `.devcontainer/`.
* **Why Sharbh uses it as Interop:** Sharbh keeps `MIT` [DuckDB](../duckdb/README.md) as the current `srx-index` `Foundation` engine while tracking pure-Rust `Apache-2.0` DataFusion as an optional external CLI or future zero-C++ SQL replacement (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    SQL["SQL / DataFrame Query"] --> Expr["datafusion expr and optimizer"]
    Expr --> Phys["physical-expr and physical-optimizer"]
    Phys --> Exec["execution (Arrow Vectorized)"]
    Exec --> DS["parquet / arrow / csv / json / avro"]
    Exec --> Srx["Sharbh srx-index Future Evaluation"]
```

---

## Release Notes and Feature Evolution

* **`57.0.0-dev` (workspace `Cargo.toml`, pushed `2026-12-25`, `9,839` stars, `Apache-2.0`):** Rust `edition = "2024"`, `rust-version = "1.95.0"`. GitHub Releases API returns `[]`; top legacy tags display `python-0.4.0` and `ballista-0.7.0`.
* **Notable workspace layout:** `datafusion/ffi`, `datafusion/fuzz`, `datafusion/functions-window`, `datafusion-cli/`, and `xtask/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace manifest (`Cargo.toml`):** `edition = "2024"`, `rust-version = "1.95.0"`, `version = "57.0.0-dev"`, `LICENSE.txt` (`Apache-2.0`).
* **Repository layout:** `.ai/`, `benchmarks/`, `ci/`, `datafusion/`, `datafusion-cli/`, `datafusion-examples/`, `dev/`, `docs/`, `python/`, `test-utils/`, `xtask/`.
* **Configuration surface:** `SessionConfig` Rust builder options (batch size, target partitions, memory pool, spill dir) and `datafusion-cli` startup flags/RC scripts.
* **Keybindings:** `datafusion-cli` readline shortcuts only.

---

## Developer Workflow Analysis

1. **Use `datafusion-cli` for ad-hoc pure-Rust Parquet queries:** Query local files without starting JVM or C++ daemons.
2. **Track MSRV alignment before embedding:** Align Sharbh's rolling MSRV (`1.92.0+`) with `rust-version = "1.95.0"` before promoting from `Interop` to `Foundation`.
3. **Cap memory pool and spill limits:** Bound untrusted analytical queries inside embedded sessions.
4. **Monitor ASF security advisories directly:** Empty GitHub Advisories API does not replace ASF mailing list checks (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,839` stars on `apache/datafusion` (`Apache-2.0`), workspace `57.0.0-dev`.
* **Query latency, peak RSS, and compile time:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/datafusion` (ASF publishes CVEs through ASF channels).
* **Pure-Rust memory-safety advantage:** Eliminates C++ buffer-safety exposure inside query parsing and Arrow operator kernels (outside explicit `datafusion/ffi` boundaries).
* **User pain points:** Rapid crate API churn across major versions (`50+`), higher MSRV (`1.95.0`), and fewer turnkey OLAP ergonomics out of the box than [DuckDB](../duckdb/README.md).

---

## Architectural Trade-offs and Limitations

* **Modular pure-Rust library vs. API churn & MSRV:** Breaking optimizer, execution, and datasource stages into composable Rust crates makes custom SQL engines practical with zero C++ builds, yet introduces frequent major-version upgrades and requires `rust-version = "1.95.0"`.
* **Current Sharbh posture:** Evaluated strictly as `Interop` (optional CLI/future pure-Rust option) while `MIT` [DuckDB](../duckdb/README.md) remains active in `srx-index`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Pure-Rust `Apache-2.0` Arrow SQL engine (`9,839` stars, `57.0.0-dev`) with `Edition 2024` and zero C++. | Frequent breaking crate upgrades and `rust-version = "1.95.0"` above Sharbh `1.92.0+` floor. |
| Rich modular workspace (`catalog`, `ffi`, `fuzz`, `functions-*`, `datasource-*`) under ASF governance. | Empty GitHub Releases/Advisories APIs; less turnkey SQL polish than [DuckDB](../duckdb/README.md). |

| Opportunities | Threats |
| :--- | :--- |
| Strong candidate to eliminate `libduckdb-sys` C++ cold builds in future `srx-index` releases. | [DuckDB](../duckdb/README.md) and [Polars](../polars/README.md) command larger analytical user bases. |
| Powers ecosystem engines like InfluxDB 3 and WrenAI, proving production Rust OLAP viability. | Fast release cadence raises downstream dependency maintenance cost. |

* **Strategic takeaway:** Track Apache DataFusion as an `Apache-2.0` pure-Rust `Interop` option, reconsidering `Foundation` promotion once Sharbh's MSRV floor reaches `1.95.0+`.

---

## Competitive Positioning and TCO

| Dimension | Apache DataFusion (`57.0.0-dev`) | DuckDB (`Foundation`) | Polars (`py-2.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` | `MIT` | Clean-room `Apache-2.0` core |
| Language | Pure Rust (`1.95.0`) | C++ (`libduckdb-sys`) | Rust + Python | Pure Rust (`1.92.0+`) |
| API focus | Extensible SQL engine | Turnkey embedded OLAP | DataFrame + SQL | Multi-surface Rust ADE |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; engineering spend covers major-version crate migrations and custom connector wiring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Rust systems engineer:** Wants a pure-Rust `Apache-2.0` SQL query engine over Parquet/Arrow with zero C++ toolchain friction.
* **Database builder:** Wants modular `optimizer`, `execution`, and `catalog` crates to construct custom analytical tools.
* **Data engineer:** Wants fast CLI queries (`datafusion-cli`) over local object-store formats.
* **Switching costs and lock-in:** Low for standard ANSI SQL and Parquet/Arrow data, moderate for custom physical plans and `functions-*` extensions; rapid major-version churn creates upgrade friction.

---

## STRIDE Threat Model

| Category | Risk in Apache DataFusion (`57.0.0-dev`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Remote object-store creds leaked in logs | Keep storage creds scoped and redacted |
| **Tampering** | Unsafe `datafusion/ffi` native plugins | Restrict dynamic FFI loading by default |
| **Repudiation** | Unlogged ad-hoc CLI SQL runs | Capture query audit trails in `srx-telemetry` |
| **Information Disclosure** | Local file path reads via SQL `COPY`/`SELECT` | Sandbox allowed filesystem prefixes |
| **Denial of Service** | Unbounded Arrow joins exhausting RAM | Set explicit memory pool and spill limits |
| **Elevation of Privilege** | Arbitrary file writes via external tables | Keep analytical sessions read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| MSRV build break (`1.95.0` vs `1.92.0+`) | Medium | High | Workspace compile failure | `cargo check` gate | Hold as `Interop` until MSRV aligns |
| Unbounded query OOM | Medium | Medium | Process crash | Memory pool limit | Enforce fair-spill memory pool |
| Breaking API bump (`56 -> 57`) | Low | High | Upgrade churn | CI compile check | Pin exact minor version in lockfile |
| Missed ASF CVE (empty GHSA API) | Low | Low | Unpatched parser/runtime | ASF bulletin check | Track `datafusion.apache.org` security |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust database builders, observability startups, and data-engine teams needing embeddable Arrow SQL. |
| **Positioning & Messaging** | Markets "an extensible query engine written in Rust that uses Apache Arrow" (`datafusion.apache.org`, `57.0.0-dev`). |
| **Distribution & Acquisition Channels** | Distributed via crates.io, PyPI, `apache/datafusion` (`9,839` stars), and ASF ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); downstream vendors (InfluxData, etc.) monetize products built atop it (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Library-first adoption inside Rust/Arrow products drives contributor momentum. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral ASF governance, Apache Arrow alignment, pure-Rust safety, and active `fuzz/` suite. |
| **Retention, Expansion & Risks** | Deep crate embedding retains builders; rapid API churn competes with [DuckDB](../duckdb/README.md) ergonomics. |

### Sharbh Counter-GTM Playbook

* **Zero-C++ future path:** Track DataFusion for replacing `libduckdb-sys` once Sharbh MSRV advances past `1.95.0` (`srx-index`, `ADR-0008`).
* **Keep memory pools bounded:** Enforce explicit RAM limits and read-only path allowlists on every analytical query.
* **Pure-Rust alignment:** Shares `Edition 2024` and `Apache-2.0` standards cleanly with Sharbh core.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache DataFusion Effective Today

* Offers a modular, pure-Rust `Apache-2.0` Arrow SQL engine (`9,839` stars, `57.0.0-dev`, `Edition 2024`) with `datafusion-cli`, `fuzz/`, and zero C++ build dependencies.

### 2. How Sharbh Outperforms or Uses It

* **External / future SQL option:** Tracks DataFusion cleanly as `Interop` while keeping `MIT` [DuckDB](../duckdb/README.md) behind `srx-index` traits (`srx-policy`, `srxd`, `ADR-0008`).
* **Read-only local sandboxing:** Restricts allowed local paths and bounds Arrow execution memory.
* **Pure-Rust ecosystem synergy:** Eliminates C++/OpenSSL link conflicts when MSRV aligns.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on aggressive major-version API churn that disrupts downstream embedders.
* Running analytical queries without bounded memory pools and filesystem path allowlists.
* Shipping empty GitHub Releases and Advisories APIs with stale tag ordering.

---

## Primary Sources

* [apache/datafusion Repository (Apache-2.0)](https://github.com/apache/datafusion)
* [Apache DataFusion Official Site](https://datafusion.apache.org/)
* [Apache DataFusion `Cargo.toml`](https://github.com/apache/datafusion/blob/main/Cargo.toml)

---

## Cross-References

* [Polars Dossier](../polars/README.md)
* [DuckDB Dossier](../duckdb/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
