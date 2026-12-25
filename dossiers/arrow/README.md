# Apache Arrow

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [apache/arrow](https://github.com/apache/arrow) *(`arrow.apache.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`)
* **Language / Stack:** **C++** / **Python** / **R** / **Ruby** / **GLib** / **MATLAB** columnar memory format and IPC libraries (`.claude/`, `.github/`, `c_glib/`, `ci/`, `cpp/`, `dev/`, `docs/`, `format/`, `matlab/`, `python/`, `r/`, `ruby/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Arrow** (`apache/arrow`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/arrow` | SPDX `Apache-2.0` | release `apache-arrow-27.0.0` | stars `17,474` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Format specification and cross-language library monorepo; no standalone CLI app. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Columnar memory specification and native SDK libraries. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web server or console. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Separate Rust implementation:** Pure-Rust Arrow crates live in the separate `apache/arrow-rs` repository; `apache/arrow` hosts the specification (`format/`) plus C++, PyArrow, R, Ruby, GLib, and MATLAB bindings.
* **Mixed R tags ordering:** Git tags list `r-universe-release` and `r-16.1.0` alongside primary release tags (`apache-arrow-27.0.0`, `apache-arrow-26.0.1`).
* **Agent config directory:** Repo root includes `.claude/` alongside `format/`, `cpp/`, `python/`, `r/`, `ruby/`, `c_glib/`, and `matlab/`.
* **GitHub Advisories API:** Returns `[]` on `apache/arrow` (ASF tracks CVEs externally via ASF security channels).

---

## Core Concepts and Technical Mechanisms

* **Language-independent columnar spec (`format/`):** Defines zero-copy in-memory buffers, Flatbuffers schemas, Flight RPC, and IPC streaming formats shared across modern query engines.
* **C++ core & compute (`cpp/`):** Provides high-speed native columnar arrays, Parquet readers, Acero execution plans, and Arrow Flight networking.
* **PyArrow bindings (`python/`):** Exposes zero-copy Arrow buffers and Parquet I/O to Python analytics ecosystems.
* **Polyglot bindings (`r/`, `ruby/`, `c_glib/`, `matlab/`):** Ships maintained SDK layers connecting scientific and application runtimes directly to `cpp/`.
* **Major release cadence (`apache-arrow-27.0.0`):** Published `2026-12-21` (after `apache-arrow-27.0.0-rc0` on `2026-12-15` and `apache-arrow-26.0.1` on `2026-11-03`).
* **Zero-copy IPC foundation:** Powers data exchange across [DuckDB](../duckdb/README.md), [Apache DataFusion](../datafusion/README.md), [Polars](../polars/README.md), [Apache Spark](../spark/README.md), and [Apache Iceberg](../iceberg/README.md).
* **Arrow Extension Type caution:** Downstream engines like [Ray](../ray/README.md) (`CVE-2026-41486`) suffered RCE when deserializing untrusted Parquet Arrow extension types blindly.
* **C++ build weight vs. Rust ADE:** Building `apache/arrow` `cpp/` requires heavy CMake/native toolchains, so Sharbh avoids linking C++ Arrow directly inside core crates.
* **Permissive ASF governance:** Carries `Apache-2.0` licensing under vendor-neutral Apache Software Foundation stewardship.
* **Release documentation (`apache.org`):** Release notes publish externally at `https://arrow.apache.org/release/27.0.0.html`.
* **Why Sharbh uses it as Interop:** Sharbh exchanges columnar data externally over open Arrow/Parquet formats and keeps `cpp/` builds outside `srxd`, relying on safe pure-Rust crates when native Arrow integration is needed (`srx-index`, `srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Spec["Arrow 27.0.0 format Spec (Apache-2.0)"] --> CPP["cpp Core + Parquet + Flight"]
    CPP --> Bind["python / r / ruby / c_glib / matlab"]
    Spec --> Rust["Separate apache/arrow-rs / DataFusion"]
    Bind --> Engines["DuckDB / Polars / Spark / Iceberg"]
    Spec --> Srx["Sharbh srx-index Format Interop"]
```

---

## Release Notes and Feature Evolution

* **`apache-arrow-27.0.0` (`2026-12-21`, pushed `2026-12-25`, `17,474` stars, `Apache-2.0`):** Latest major specification and polyglot library release (`https://arrow.apache.org/release/27.0.0.html`).
* **Preceding releases:** `apache-arrow-27.0.0-rc0` (`2026-12-15`) and `apache-arrow-26.0.1` (`2026-11-03`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `c_glib/`, `ci/`, `cpp/`, `dev/`, `docs/`, `format/`, `matlab/`, `python/`, `r/`, `ruby/`.
* **Configuration surface:** CMake build options inside `cpp/`, Arrow Flight TLS/auth settings, and IPC metadata/extension-type registries.
* **Keybindings:** Specification and library monorepo; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Consume pure-Rust Arrow externally when needed:** Route Rust integrations to `apache/arrow-rs` rather than compiling `cpp/`.
2. **Disable untrusted extension-type deserialization:** Mitigate downstream RCE classes like [Ray](../ray/README.md) `CVE-2026-41486`.
3. **Track ASF security bulletins directly:** Empty GitHub Advisories API does not replace ASF mailing list monitoring.
4. **Exchange Parquet/Arrow IPC read-only:** Keep heavy C++ build graphs outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,474` stars on `apache/arrow` (`Apache-2.0`), latest release `apache-arrow-27.0.0`.
* **IPC throughput and C++ build RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `apache/arrow` (ASF tracks CVEs externally via ASF security channels).
* **C++ IPC & extension-type surface:** Native C++ buffer parsing and downstream dynamic Arrow extension deserializers require strict validation (`CVE-2026-41486` in [Ray](../ray/README.md)).
* **User pain points:** Heavy C++ CMake compilation times, frequent major-version bumps (`26 -> 27`), and split language repositories (`apache/arrow` vs. `apache/arrow-rs` vs. `apache/arrow-go`).

---

## Architectural Trade-offs and Limitations

* **Universal zero-copy format vs. C++ build complexity:** Sharing one `Apache-2.0` memory layout across `cpp/`, `python/`, `r/`, and `ruby/` eliminates costly serialization across engines, yet bundling heavy C++ builds slows local iteration and widens native memory-safety audit scope.
* **External format boundary:** Sharbh treats `apache/arrow` strictly as an `Interop` spec and polyglot ecosystem target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Foundational `Apache-2.0` columnar spec (`17,474` stars, `27.0.0`) powering modern OLAP/ML stacks. | Heavy C++ toolchain overhead and empty GitHub Releases/Advisories APIs. |
| Broad `python/`, `r/`, `ruby/`, `c_glib/`, and `matlab/` bindings under ASF governance. | Rapid major-version cadence (`26 -> 27`); split repo topology confuses newcomers. |

| Opportunities | Threats |
| :--- | :--- |
| Seamless data exchange connecting [DuckDB](../duckdb/README.md), [Polars](../polars/README.md), and [Apache DataFusion](../datafusion/README.md). | Native Rust crates (`arrow-rs`) reduce need to compile `cpp/` in Rust workspaces. |
| Flight SQL/IPC opens low-overhead external transport options for `srx-index`. | Unsafe extension-type deserializers downstream tarnish trust if left unguarded. |

* **Strategic takeaway:** Adopt Apache Arrow strictly as an open `Apache-2.0` `Interop` memory/IPC format, avoiding `cpp/` linkage inside `srxd` and blocking untrusted extension deserialization.

---

## Competitive Positioning and TCO

| Dimension | Apache Arrow (`27.0.0`) | Apache DataFusion (`57.0.0-dev`) | Polars (`py-2.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Role | Columnar spec + C++/Py SDKs | Pure-Rust SQL engine | Rust/Py DataFrame engine | Multi-surface Rust ADE |
| Runtime | C++ + polyglot bindings | Pure Rust (`1.95.0`) | Rust + Python | Pure Rust (`1.92.0+`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay in C++ compilation times, ABI/wheel version alignment, and security patching across bindings.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data-engine engineer:** Wants a zero-copy `Apache-2.0` columnar memory standard eliminating serialization overhead across query engines.
* **Python/R analyst:** Wants fast PyArrow/Parquet interchange connecting scientific tools without CSV conversions.
* **Security engineer:** Wants strict IPC validation and blocked dynamic extension deserialization across Arrow consumers.
* **Switching costs and lock-in:** Low vendor lock-in (vendor-neutral ASF standard), moderate ecosystem commitment across Arrow Flight/IPC pipelines; C++ wheel conflicts create upgrade friction.

---

## STRIDE Threat Model

| Category | Risk in Apache Arrow (`27.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated Arrow Flight RPC | Require mTLS/bearer auth on Flight servers |
| **Tampering** | Malformed IPC buffers or extensions | Reject untrusted extension metadata |
| **Repudiation** | Unlogged Flight data exports | Log external transfer metadata cleanly |
| **Information Disclosure** | Shared-memory IPC buffer leaks | Isolate IPC endpoints per user process |
| **Denial of Service** | Crafty nested/dictionary buffer bombs | Enforce strict allocation caps on ingest |
| **Elevation of Privilege** | Unsafe native deserializers (`CVE-2026-41486`) | Allowlist safe primitive Arrow types only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unsafe extension deserialization RCE | High | Low | Consumer worker compromise | Consumer CVE scan | Allowlist safe types; patch downstream |
| Missed ASF CVE (empty GHSA API) | Medium | Medium | Unpatched `cpp/`/`pyarrow` | ASF bulletin watch | Track `arrow.apache.org` security updates |
| ABI mismatch across wheels/bindings | Medium | High | Runtime crash / segfault | Lockfile CI matrix | Pin matching `27.x` bindings |
| Unbounded IPC memory allocation | Medium | Low | Process OOM | Allocation cap check | Limit IPC batch sizes on ingest |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Database vendors, ML frameworks, and data-platform teams building high-throughput analytics. |
| **Positioning & Messaging** | Markets "a universal columnar format and multi-language toolbox" (`arrow.apache.org`, `27.0.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI (`pyarrow`), CRAN, Maven/crates ecosystem, and `apache/arrow` (`17,474` stars). |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` ASF standard (`$0`); ecosystem vendors build commercial engines atop it (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Library-first ubiquity establishes Arrow as the lingua franca of modern analytics. |
| **Ecosystem, Partnerships & Moats** | Neutral ASF governance, universal engine backing, and Parquet/Flight ecosystem depth. |
| **Retention, Expansion & Risks** | Deep cross-engine adoption anchors the spec; `cpp/` build weight drives Rust/native splits. |

### Sharbh Counter-GTM Playbook

* **Use pure-Rust formats over `cpp/`:** Keep `apache/arrow` external and favor memory-safe Rust codecs inside Sharbh (`ADR-0008`).
* **Allowlist extension types:** Never deserialize arbitrary embedded schema metadata from untrusted Parquet or IPC payloads (`srx-policy`).
* **Track ASF advisories directly:** Never treat empty GitHub Advisories as zero native C++ risk.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Arrow Effective Today

* Sets the universal `Apache-2.0` columnar memory and IPC standard (`17,474` stars, `27.0.0`) spanning `format/`, `cpp/`, `python/`, `r/`, `ruby/`, `c_glib/`, and `matlab/`.

### 2. How Sharbh Outperforms or Uses It

* **External format interop:** Treats Arrow/Parquet strictly as neutral interchange formats outside `srxd` (`srx-index`, `srx-verify`, `srx-policy`, `ADR-0008`).
* **Zero C++ core bloat:** Avoids compiling `cpp/` inside Sharbh's `Edition 2024` Rust workspace.
* **Safe schema policy:** Rejects untrusted Arrow extension deserialization metadata.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on heavy C++ CMake builds across multi-language monorepos.
* Allowing downstream consumers to run unsafe dynamic extension deserializers by default.
* Shipping empty GitHub Advisories feeds without machine-readable CVE metadata.

---

## Primary Sources

* [apache/arrow Repository (Apache-2.0)](https://github.com/apache/arrow)
* [Apache Arrow Official Site](https://arrow.apache.org/)
* [Apache Arrow `27.0.0` Release Notes](https://arrow.apache.org/release/27.0.0.html)

---

## Cross-References

* [Apache DataFusion Dossier](../datafusion/README.md)
* [Polars Dossier](../polars/README.md)
* [Apache Iceberg Dossier](../iceberg/README.md)
* [Ray Dossier](../ray/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
