# Dask

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [dask/dask](https://github.com/dask/dask) *(`dask.org`)*
* **Access & License:** Open-source permissive, **`BSD-3-Clause`** (`LICENSE.txt`)
* **Language / Stack:** **Python** parallel and distributed computing library (`.agents/`, `.github/`, `.pixi/`, `continuous_integration/`, `dask/`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Dask** (`dask/dask`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dask/dask` | SPDX `BSD-3-Clause` | release `2026.11.0` | stars `13,984` | pushed `2026-12-21` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Scheduler/worker CLIs live in companion `distributed` package; core `dask` is a Python library. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Python library (optional Bokeh dashboard in companion `distributed`). |
| **IDE** | None | No official IDE extension (Jupyter extensions ship separately). |
| **Web** | None | No web server in core `dask` repo. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **CalVer release cadence (`2026.11.0`):** Published `2026-11-23` after `2026.8.0` (`2026-08-24`) and `2026.7.1` (`2026-07-14`); Git tags still list legacy `v1.1.21` entries at the top.
* **Pixi & agent tooling:** Repo root includes `.agents/` and `.pixi/` alongside `continuous_integration/` and `dask/`.
* **GitHub Advisories API:** Returns `[]` on `dask/dask`.
* **Light repo footprint:** Compact 6-directory Python tree cleanly separated from `dask/distributed`.

---

## Core Concepts and Technical Mechanisms

* **Task-graph scheduler (`dask/`):** Builds lazy directed acyclic graphs (`DAG`) over familiar NumPy, Pandas, and bag APIs for parallel local or cluster execution.
* **CalVer release `2026.11.0` (`2026-11-23`):** Documents `Series.unique` does not preserve order (`#12747`) and fixes `analyze()` type annotations (`#12748`).
* **Optional-import hygiene (`#12682`):** Avoids importing `xarray` just to run `isinstance` checks, checking whether the module is already loaded instead.
* **Sparse-matrix improvements (`#12722`):** Improves `scipy.sparse` compatibility inside array computations.
* **CI & environment modernization (`#12737`):** Updates `setup-miniconda` (`4.1.0`) and `setup-pixi` (`0.11.3`) workflows inside `.github/` and `.pixi/`.
* **Permissive `BSD-3-Clause` license:** Complies cleanly with Sharbh's permissive ecosystem boundary (`AGENTS.md` Section 1).
* **Python GIL & multi-process overhead:** Relies on threads, processes, or companion `dask/distributed` workers, trading single-node speed against [Polars](../polars/README.md) or [DuckDB](../duckdb/README.md).
* **Companion serialization caution:** Distributed Python execution in companion `distributed` stacks frequently touches pickle/cloudpickle, requiring strict network isolation.
* **Agent config directory (`.agents/`):** Tracks contributor agent instructions cleanly at the repo root.
* **Python library vs. Rust ADE:** Sharbh stays pure Rust locally and never embeds Python interpreters inside `srxd`.
* **Why Sharbh uses it as Interop:** Sharbh invokes Dask workflows strictly externally inside user Python environments while recommending `MIT` [Polars](../polars/README.md) / [DuckDB](../duckdb/README.md) for fast local tabular work (`srx-verify`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    Py["User Python Script (array / dataframe)"] --> Graph["dask 2026.11.0 Lazy DAG (BSD-3-Clause)"]
    Graph --> Local["Local Threads / Processes"]
    Graph --> Dist["Companion dask/distributed Cluster"]
    Py --> Srx["Sharbh srx-policy External Execution"]
```

---

## Release Notes and Feature Evolution

* **`2026.11.0` (`2026-11-23`, pushed `2026-12-21`, `13,984` stars, `BSD-3-Clause`):** Documents `Series.unique` order (`#12747`), fixes `analyze()` annotations (`#12748`), avoids eager `xarray` imports (`#12682`), improves `scipy.sparse` handling (`#12722`), and bumps Pixi/Miniconda CI actions (`#12737`).
* **Preceding releases:** `2026.8.0` (`2026-08-24`) and `2026.7.1` (`2026-07-14`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `.agents/`, `.github/`, `.pixi/`, `continuous_integration/`, `dask/`, `docs/`.
* **Configuration surface:** YAML configs (`~/.config/dask/*.yaml`), `DASK_*` environment variables, and Python `dask.config.set(...)`.
* **Keybindings:** Library only; no interactive UI keybindings.

---

## Developer Workflow Analysis

1. **Pin CalVer releases (`2026.11.0`):** Watch out for stale `v1.1.21` tags appearing first in GitHub tag lists.
2. **Use `Polars` or `DuckDB` for single-node tables:** Reserve Dask for multi-node NumPy/SciPy/xarray Python graphs.
3. **Isolate companion `distributed` schedulers:** Never expose Python worker/scheduler ports to untrusted networks.
4. **Run externally from Sharbh:** Keep Python virtual environments outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,984` stars on `dask/dask` (`BSD-3-Clause`), latest release `2026.11.0`.
* **Task-graph overhead and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `dask/dask`.
* **Pickle/worker boundary risk:** Companion distributed Python workers serialize arbitrary Python callables across sockets, demanding strict network isolation.
* **User pain points:** Scheduler overhead on small graphs, memory spikes/spilling confusion, and growing competition from faster Rust/C++ engines ([Polars](../polars/README.md), [DuckDB](../duckdb/README.md), [Ray](../ray/README.md)).

---

## Architectural Trade-offs and Limitations

* **Familiar PyData compatibility vs. Python runtime overhead:** Scaling NumPy/Pandas/xarray code with minimal rewrites wins scientific teams, yet pays Python task-scheduling and serialization overhead compared with vectorized Rust engines.
* **External library boundary:** Sharbh never embeds Python Dask inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `BSD-3-Clause` PyData scaling library (`13,984` stars, `2026.11.0`) with compact repo footprint. | Python scheduling/memory overhead vs. [Polars](../polars/README.md) and [DuckDB](../duckdb/README.md). |
| Familiar NumPy/Pandas/xarray/`scipy.sparse` APIs plus `.pixi/` and `.agents/` modernity. | Companion `distributed` relies on unsafe Python serialization if exposed publicly. |

| Opportunities | Threats |
| :--- | :--- |
| Smooth external target for scientific Python/xarray multi-node jobs. | [Ray](../ray/README.md) leads AI/GPU scaling while [Polars](../polars/README.md) captures single-node tabular users. |
| Lazy optional-import fixes (`#12682`) trim startup overhead cleanly. | Legacy `v1.1.21` tag ordering confuses naive version scanners. |

* **Strategic takeaway:** Keep Dask as a permissive `BSD-3-Clause` `Interop` target for scientific Python workflows without bundling Python runtimes into Sharbh.

---

## Competitive Positioning and TCO

| Dimension | Dask (`2026.11.0`) | Ray (`ray-2.61.0`) | Polars (`py-2.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `BSD-3-Clause` | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Primary focus | PyData NumPy/xarray DAGs | AI/GPU actors & Serve | Fast Rust/Py DataFrames | Multi-surface Rust ADE |
| Runtime | Python | Python / C++ / Java | Rust + Python | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for worker compute and Python environment curation (`conda`/`pixi`).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Scientific Python engineer:** Wants larger-than-RAM NumPy, `xarray`, and `scipy.sparse` computations without rewriting in C++/Rust.
* **Data analyst:** Wants lazy Pandas-like execution across local cores or clusters.
* **Platform team:** Wants permissive `BSD-3-Clause` licensing with straightforward `pixi`/Conda packaging.
* **Switching costs and lock-in:** Low for standard NumPy/Parquet outputs, moderate for custom `dask.delayed` graphs and cluster configs; performance pressure drives tabular migration toward [Polars](../polars/README.md).

---

## STRIDE Threat Model

| Category | Risk in Dask (`2026.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauth companion `distributed` scheduler | Restrict cluster ports to private TLS nets |
| **Tampering** | Pickle/cloudpickle task payloads | Never accept untrusted serialized graphs |
| **Repudiation** | Ephemeral script task graphs | Log external run receipts in `srx-telemetry` |
| **Information Disclosure** | Shared `/tmp` worker spill files | Isolate per-user scratch directories |
| **Denial of Service** | Unbounded DAG memory growth | Cap worker memory and thread limits |
| **Elevation of Privilege** | Arbitrary code exec on Python workers | Run Dask strictly outside `srxd` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed distributed pickle port | Critical | Low | Remote cluster RCE | Network ACL scan | Bind scheduler private + TLS |
| Worker memory spill thrashing | Medium | High | Severe slowdown / OOM | Memory usage alert | Repartition chunks; tune spill limits |
| Stale `v1.1.21` tag pin confusion | Low | Medium | Broken automation pin | CalVer check | Pin explicit `2026.11.0` release |
| `Series.unique` order assumption | Low | Medium | Wrong downstream logic | Unit test check | Read `#12747` docs; sort explicitly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Scientific Python teams, geospatial/climate labs, and PyData enterprises. |
| **Positioning & Messaging** | Markets "flexible parallel computing for analytics in Python" (`dask.org`, `2026.11.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, Conda/Pixi, `dask/dask` (`13,984` stars), and Coiled cloud. |
| **Pricing, Packaging & Monetization** | Free `BSD-3-Clause` OSS (`$0`); Coiled monetizes managed serverless Dask (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | PyData library familiarity pulls notebook prototypes into managed Coiled clusters. |
| **Ecosystem, Partnerships & Moats** | Deep `xarray`/`scipy`/`numpy` alignment and NumFOCUS governance. |
| **Retention, Expansion & Risks** | Scientific Python niche retains users; [Polars](../polars/README.md) and [Ray](../ray/README.md) pressure growth. |

### Sharbh Counter-GTM Playbook

* **Zero Python inside `srxd`:** Run local tabular analytics in pure-Rust/MIT engines and invoke Dask only inside external user scripts (`ADR-0008`).
* **Isolate serialized RPCs:** Never expose Python pickle/cloudpickle channels across untrusted boundaries (`srx-policy`).
* **CalVer-aware audits:** Check GitHub Releases rather than raw Git tag ordering for `dask/dask`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Dask Effective Today

* Offers a mature `BSD-3-Clause` parallel Python library (`13,984` stars, `2026.11.0`) closely integrated with NumPy, `xarray`, and `scipy.sparse`.

### 2. How Sharbh Outperforms or Uses It

* **External PyData target:** Runs inside isolated user virtual environments with zero Python embedded in `srxd` (`srx-verify`, `srx-policy`, `ADR-0008`).
* **Rust-first local defaults:** Routes structured local analytics to faster zero-GIL engines.
* **Accurate CalVer tracking:** Tracks `2026.11.0` releases cleanly instead of legacy `v1.1.21` tags.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on Python pickle serialization across distributed worker boundaries.
* Incurring Python interpreter and GIL scheduling overhead for local tabular tasks.
* Ordering legacy Git tags ahead of active CalVer releases.

---

## Primary Sources

* [dask/dask Repository (BSD-3-Clause)](https://github.com/dask/dask)
* [Dask Official Site](https://dask.org)
* [Dask `2026.11.0` Release Notes](https://github.com/dask/dask/releases/tag/2026.11.0)

---

## Cross-References

* [Ray Dossier](../ray/README.md)
* [Polars Dossier](../polars/README.md)
* [Apache Spark Dossier](../spark/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
