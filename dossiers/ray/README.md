# Ray

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ray-project/ray](https://github.com/ray-project/ray) *(`ray.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** / **C++** / **Java** distributed compute and AI scaling framework (`.buildkite/`, `.claude/`, `.gemini/`, `.github/`, `.vale/`, `bazel/`, `ci/`, `cpp/`, `doc/`, `docker/`, `java/`, `python/`, `release/`, `src/`, `thirdparty/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ray** (`ray-project/ray`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ray-project/ray` | SPDX `Apache-2.0` | release `ray-2.61.0` | stars `44,641` | pushed `2026-12-25` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ray` cluster lifecycle CLI (`ray start`, `ray up`, `ray status`, `ray job`) inside `python/`. |
| **TUI** | Partial | Interactive status output and CLI monitoring. |
| **Desktop GUI** | None | Distributed compute cluster runtime. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | Built-in Ray Dashboard served by head node (jobs, actors, Serve, Prometheus metrics). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Responsive dashboard view. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Breaking `ray-2.61.0` auth-on default (`2026-12-05`):** Every cluster now runs with **token authentication ON by default** unless `RAY_AUTH_MODE=disabled` is set (`#67523`, `#67258`, `#67457`).
* **Metrics auth toggle (`ray-2.61.0`):** Prometheus metrics endpoints also require the token unless `RAY_AUTH_SKIP_METRICS=1` (`#67128`, `#67264`).
* **Agent config directories:** Repo root ships `.claude/` and `.gemini/` alongside `.buildkite/` and `.vale/`.
* **Unsafe deserialization wave (`2025-11` to `2026-12`):** Five advisories spanning DNS rebinding RCE, `pickle.loads`, `torch.load(weights_only=False)`, `allow_pickle=True`, and Parquet Arrow Extension RCE.

---

## Core Concepts and Technical Mechanisms

* **Multi-language actor runtime (`src/`, `cpp/`, `java/`, `python/`):** Schedules distributed Python/C++/Java tasks, actors, and object-store plasma transfers across GPU/CPU worker nodes.
* **Token auth on by default (`ray-2.61.0`):** `ray.init()` creates a local cluster token, `ray start --head` requires one, and `ray up` / autoscaler distribute tokens to workers (`#67523`, `#67258`, `#67457`).
* **Authenticated Prometheus metrics (`ray-2.61.0`):** Requires token auth on metrics scrapes unless `RAY_AUTH_SKIP_METRICS=1` (`#67128`, `#67264`).
* **Bazel native build (`bazel/`, `thirdparty/`):** Compiles C++ core scheduling, Raylet, and GCS state services alongside Python wheels.
* **Ray Data deserialization (`CVE-2026-126195`):** High advisory (`GHSA-3pfc-79r8-p8r7`, `2026-12-03`) flags `read_numpy` calling deserialization with hardcoded `allow_pickle=True`.
* **WebDataset unsafe decoder (`CVE-2026-57516`):** High advisory (`GHSA-hhrp-gw25-jr43`, `2026-07-01`) warns `ray.data.read_webdataset` defaults to `pickle.loads(value)` and `torch.load(weights_only=False)`.
* **Parquet Arrow Extension RCE (`CVE-2026-41486`):** High advisory (`GHSA-mw35-8rx3-xf9r`, `2026-04-21`) enables RCE via Parquet Arrow Extension Type deserialization.
* **Dashboard `DELETE` DoS (`CVE-2026-27482`):** Medium advisory (`GHSA-q5fh-2hc8-f6rq`, `2026-02-20`) exposes unauthenticated browser-triggered Serve shutdown and job deletion.
* **Browser DNS rebinding RCE (`CVE-2025-62593`):** Critical advisory (`GHSA-q279-jhrf-cc6v`, `2025-11-26`) allows browser-based DNS rebinding RCE against Ray developers on Safari and Firefox.
* **Multi-node ML cluster vs. Rust ADE:** Targets GPU training and distributed inference clusters far outside Sharbh's lightweight local `Apache-2.0` daemon.
* **Why Sharbh uses it as Interop:** Sharbh submits or observes external Ray clusters strictly over authenticated APIs, auditing `ray-2.61.0+` token auth and safe deserialization settings inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    Client["ray.init / Job Client (Token Auth)"] --> Head["Ray 2.61.0 Head + Dashboard (Apache-2.0)"]
    Head --> Workers["CPU / GPU Worker Nodes (cpp + python)"]
    Workers --> Data["Ray Data (Arrow / Parquet / Numpy)"]
    Head --> Metrics["Prometheus Metrics (Auth Required)"]
    Head --> Srx["Sharbh srx-verify Auth Audit"]
```

---

## Release Notes and Feature Evolution

* **`ray-2.61.0` (`2026-12-05`, pushed `2026-12-25`, `44,641` stars, `Apache-2.0`):** Breaking change enabling token authentication on by default unless `RAY_AUTH_MODE=disabled` (`#67523`, `#67258`, `#67457`), including Prometheus metrics unless `RAY_AUTH_SKIP_METRICS=1` (`#67128`, `#67264`).
* **Preceding releases:** `ray-2.60.1` (`2026-11-23`) and `ray-2.59.2` (`2026-11-23`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `bazel/`, `ci/`, `cpp/`, `doc/`, `docker/`, `java/`, `python/`, `release/`, `src/`, `thirdparty/`.
* **Configuration surface:** Env flags (`RAY_AUTH_MODE`, `RAY_AUTH_SKIP_METRICS`), cluster YAML configs (`ray up`), GCS/object-store sizing, and Dashboard bind settings.
* **Keybindings:** Browser Dashboard navigation only.

---

## Developer Workflow Analysis

1. **Upgrade to `ray-2.61.0+` and keep token auth ON:** Never set `RAY_AUTH_MODE=disabled` on shared networks.
2. **Disable pickle and unsafe decoders:** Guard `read_numpy`, `read_webdataset`, and Parquet Arrow extension reads against untrusted datasets (`CVE-2026-126195`, `CVE-2026-57516`, `CVE-2026-41486`).
3. **Restrict Dashboard exposure:** Protect localhost/head ports against browser DNS rebinding (`CVE-2025-62593`) and unauth `DELETE` (`CVE-2026-27482`).
4. **Target externally from Sharbh:** Keep Python/C++/Bazel Ray clusters outside `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `44,641` stars on `ray-project/ray` (`Apache-2.0`), latest release `ray-2.61.0`.
* **Task dispatch latency and head-node RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`CVE-2025-62593` / `GHSA-q279-jhrf-cc6v` (Critical, `2025-11-26`):** Browser DNS rebinding RCE against Ray developers (Safari & Firefox).
* **`CVE-2026-126195` / `GHSA-3pfc-79r8-p8r7` (High, `2026-12-03`):** `read_numpy` deserializes untrusted data with hardcoded `allow_pickle=True`.
* **`CVE-2026-57516` / `GHSA-hhrp-gw25-jr43` (High, `2026-07-01`):** `read_webdataset` default decoder calls `pickle.loads(value)` and `torch.load(weights_only=False)`.
* **`CVE-2026-41486` / `GHSA-mw35-8rx3-xf9r` (High, `2026-04-21`):** RCE via Parquet Arrow Extension Type deserialization.
* **`CVE-2026-27482` / `GHSA-q5fh-2hc8-f6rq` (Medium, `2026-02-20`):** Dashboard `DELETE` endpoints allow unauthenticated browser-triggered DoS.
* **User pain points:** Historically unauthenticated defaults requiring a breaking `ray-2.61.0` reversal, heavy pickle/PyTorch deserialization footguns, and complex multi-language build footprint.

---

## Architectural Trade-offs and Limitations

* **Frictionless Python scaling vs. deserialization & auth debt:** Making `ray.init()` effortless accelerated ML adoption to `44,641` stars, yet hardcoded `allow_pickle=True`, `pickle.loads`, and years of no-auth defaults produced a severe `2025–2026` RCE advisory streak.
* **External compute boundary:** Sharbh never embeds Ray; it integrates strictly as an external `Interop` GPU/ML compute target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant `Apache-2.0` distributed Python/AI framework (`44,641` stars, `ray-2.61.0`). | Five `2025-11` to `2026-12` advisories spanning DNS rebinding RCE, pickle, `torch.load`, and Arrow RCE. |
| Default token auth shipped in `ray-2.61.0` (`#67523`), including Prometheus metrics. | Breaking auth migration breaks older scrapers/scripts unless updated; heavy C++/Bazel/Python stack. |

| Opportunities | Threats |
| :--- | :--- |
| Clean external ML/GPU compute backend paired with Sharbh agent orchestration. | Pure-Rust local inference and serverless GPU APIs reduce self-hosted Ray demand. |
| Auth-on-by-default (`ray-2.61.0`) aligns with Sharbh fail-closed defaults. | Repeated pickle/deserialization CVEs erode enterprise data-ingestion trust. |

* **Strategic takeaway:** Keep Ray as an external `Apache-2.0` `Interop` compute backend, requiring `ray-2.61.0+` token auth and safe non-pickle data loaders inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Ray (`ray-2.61.0`) | Apache Spark (`v4.3.0`) | Apache Flink (`release-2.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary workload | Distributed Python / AI / Serve | Batch SQL / ETL | Stateful streaming | Multi-surface Rust ADE |
| Auth default | Token ON (`2.61.0+`) | Manual `spark.authenticate` | Manual proxy auth | Fail-closed local/iroh |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; enterprise spend goes into GPU/CPU cluster capacity, autoscaler ops, and managed Anyscale platforms.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform engineer:** Wants distributed Python training, hyperparameter tuning, and Serve endpoints across GPU nodes.
* **Data engineer:** Wants parallel `Ray Data` ingestion without wrestling JVM serialization.
* **Security engineer:** Wants `ray-2.61.0+` token auth ON by default and zero `pickle.loads` / DNS-rebinding RCE vectors.
* **Switching costs and lock-in:** Low for standard PyTorch models, high for `@ray.remote` actor graphs and Ray Serve deployments; pickle/security churn pushes regulated teams toward stricter isolated runners.

---

## STRIDE Threat Model

| Category | Risk in Ray (`ray-2.61.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Browser DNS rebinding (`CVE-2025-62593`) | Enforce `Host`/`Origin` checks + token auth |
| **Tampering** | Pickle/Arrow extension deserialization | Reject `pickle` and untrusted extensions |
| **Repudiation** | Unauthenticated job deletes (`CVE-2026-27482`) | Require token auth (`ray-2.61.0+`) |
| **Information Disclosure** | Open Prometheus metrics scrape | Keep metrics auth ON unless isolated |
| **Denial of Service** | Unauth Dashboard `DELETE` shutdown | Firewall Dashboard; require token auth |
| **Elevation of Privilege** | `allow_pickle=True` / `weights_only=False` | Ban unsafe Python loaders on untrusted data |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| DNS rebinding RCE (`CVE-2025-62593`) | Critical | Low | Developer host takeover | Browser/version check | Upgrade to `ray-2.61.0+`; keep auth ON |
| `pickle` / `torch.load` RCE | High | Medium | Worker cluster compromise | Static code/config scan | Disable `allow_pickle`; use `safetensors` |
| Parquet Arrow extension RCE | High | Low | Arbitrary worker exec | Dataset/version gate | Patch past `2026-04-21`; validate schemas |
| Broken metrics scrape after `2.61.0` | Low | High | Blind Prometheus alerts | Scrape `401` alert | Pass cluster token (avoid disabling auth) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/ML engineering teams, research labs, and enterprises scaling Python training and inference. |
| **Positioning & Messaging** | Markets "a unified framework for scaling AI and Python applications" (`ray.io`, `ray-2.61.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI (`ray`), `ray-project/ray` (`44,641` stars), Docker, and KubeRay. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Anyscale sells managed Ray cloud/enterprise (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Laptop `ray.init()` ergonomics convert ML teams into Anyscale cluster spend. |
| **Ecosystem, Partnerships & Moats** | Deep Python AI ecosystem (PyTorch, vLLM) and `44,641`-star community reach. |
| **Retention, Expansion & Risks** | Distributed actor/Serve pipelines anchor users; `2025–2026` RCE headlines test enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Fail-closed auth from day one:** Praise and mirror `ray-2.61.0`'s reversal — every Sharbh daemon/metrics listener ships with auth ON by default (`srx-policy`, `ADR-0008`).
* **Zero pickle deserialization:** Use typed pure-Rust codecs and safe weight formats only, never `pickle.loads`.
* **Host/Origin binding checks:** Defend every local HTTP/WS endpoint against browser DNS rebinding (`CVE-2025-62593`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ray Effective Today

* Leads `Apache-2.0` Python distributed AI/ML scaling (`44,641` stars, `ray-2.61.0`) and finally turned token authentication ON by default (`#67523`).

### 2. How Sharbh Outperforms or Uses It

* **External ML cluster interop:** Audits `ray-2.61.0+` token auth, closed `RAY_AUTH_MODE`, and safe loaders inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Memory-safe Rust local core:** Eliminates Python `pickle` and DNS-rebinding RCE classes inside local Sharbh workflows.
* **Zero-config fail-closed defaults:** Ships authenticated local sockets without requiring breaking major-version reversals later.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping local dev daemons without authentication or DNS-rebinding protection (`CVE-2025-62593`).
* Hardcoding `allow_pickle=True` or `weights_only=False` in default data loaders (`CVE-2026-126195`, `CVE-2026-57516`).
* Allowing unauthenticated browser `DELETE` requests to halt running services (`CVE-2026-27482`).

---

## Primary Sources

* [ray-project/ray Repository (Apache-2.0)](https://github.com/ray-project/ray)
* [Ray Official Site](https://ray.io)
* [Ray `ray-2.61.0` Release Notes](https://github.com/ray-project/ray/releases/tag/ray-2.61.0)
* [GHSA-3pfc-79r8-p8r7 (`CVE-2026-126195` `read_numpy` Pickle)](https://github.com/ray-project/ray/security/advisories/GHSA-3pfc-79r8-p8r7)
* [GHSA-hhrp-gw25-jr43 (`CVE-2026-57516` `read_webdataset` Pickle/Torch)](https://github.com/ray-project/ray/security/advisories/GHSA-hhrp-gw25-jr43)
* [GHSA-mw35-8rx3-xf9r (`CVE-2026-41486` Parquet Arrow Extension RCE)](https://github.com/ray-project/ray/security/advisories/GHSA-mw35-8rx3-xf9r)
* [GHSA-q5fh-2hc8-f6rq (`CVE-2026-27482` Unauth Dashboard DELETE)](https://github.com/ray-project/ray/security/advisories/GHSA-q5fh-2hc8-f6rq)
* [GHSA-q279-jhrf-cc6v (`CVE-2025-62593` DNS Rebinding RCE)](https://github.com/ray-project/ray/security/advisories/GHSA-q279-jhrf-cc6v)

---

## Cross-References

* [Apache Spark Dossier](../spark/README.md)
* [Apache Flink Dossier](../flink/README.md)
* [MLflow Dossier](../mlflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
