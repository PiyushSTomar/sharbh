# Celery

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [celery/celery](https://github.com/celery/celery) *(`docs.celeryq.dev`)*
* **Access & License:** Open-source permissive, **`BSD-3-Clause`** (`LICENSE`; GitHub API reports `NOASSERTION`)
* **Language / Stack:** **Python** distributed task queue (`.github/`, `celery/`, `docker/`, `docs/`, `examples/`, `extra/`, `helm-chart/`, `requirements/`, `t/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Celery** (`celery/celery`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `celery/celery` | SPDX `NOASSERTION` | release `v5.7.0` | stars `29,436` | pushed `2026-12-22` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `celery worker`, `celery beat`, `celery inspect`, and `celery control` CLIs (`celery/`). |
| **TUI** | None | No built-in terminal UI (external Flower UI runs separately). |
| **Desktop GUI** | None | Headless Python distributed task worker/scheduler. |
| **IDE** | None | No official IDE extension. |
| **Web** | None | No built-in web UI in core repository. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **GitHub SPDX `NOASSERTION` caveat:** `LICENSE` explicitly grants **`BSD-3-Clause`**, matching Sharbh's permissive allowlist despite GitHub returning `NOASSERTION`.
* **`v5.7.0` stable release (`2026-11-05`):** Follows `v5.7.0rc1` (`2026-10-18`), `v5.7.0b1` (`2026-10-06`), and `v5.6.3`.
* **Built-in Helm chart (`helm-chart/`):** Ships Kubernetes worker/beat chart manifests inside the core repo.
* **GitHub Advisories API:** Returns `[]` on `celery/celery` (classic operator rule: keep `task_serializer = 'json'` and never enable `pickle` over shared brokers).

---

## Core Concepts and Technical Mechanisms

* **Broker-backed task queue (`celery/`):** Dispatches asynchronous Python jobs across worker pools over external brokers like [RabbitMQ](../rabbitmq/README.md) or [Valkey](../valkey/README.md).
* **Canvas workflow primitives (`v5.7.0`):** Chains, groups, and chords orchestrate multi-step task DAGs with improved reliability and efficiency in `v5.7.0`.
* **Result backends & scheduling (`celery beat`):** Tracks task outcomes and cron-like periodic triggers independently of worker execution.
* **Worker reliability & broker connectivity (`v5.7.0`):** Refines reconnect logic, result handling, Python compatibility, and performance across long-running worker pools.
* **Kubernetes Helm chart (`helm-chart/`):** Packages deployment templates for worker, beat, and autoscaled consumer fleets.
* **Requirements & test suite (`requirements/`, `t/`):** Maintains pinned optional broker/backend extras and comprehensive unit/integration tests.
* **JSON-only serialization rule:** Never enable `pickle` task serialization on shared message brokers; restrict `accept_content` strictly to `json`.
* **Permissive `BSD-3-Clause` license (`LICENSE`):** Verified clean despite GitHub API returning `NOASSERTION` due to header formatting.
* **Broker coupling vs. Rust ADE:** Requires Python workers plus external message brokers and result stores, far outside Sharbh's self-contained pure-Rust `srxd` task runner.
* **Companion stack role:** Frequently paired behind [Apache Superset](../superset/README.md) and Django/Flask backends for background jobs.
* **Why Sharbh uses it as Interop:** Sharbh executes its own task DAGs natively in Rust and treats Celery strictly as an external `BSD-3-Clause` `Interop` worker fleet, auditing `accept_content=["json"]` and broker TLS inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).

```mermaid
flowchart LR
    App["Python Web App / Superset"] --> Broker["RabbitMQ / Valkey Broker"]
    Broker --> Worker["Celery v5.7.0 Worker (BSD-3-Clause)"]
    Beat["celery beat Scheduler"] --> Broker
    Worker --> Backend["Result Backend (JSON Only)"]
    Worker --> Srx["Sharbh srx-verify Config Audit"]
```

---

## Release Notes and Feature Evolution

* **`v5.7.0` (`2026-11-05`, pushed `2026-12-22`, `29,436` stars, `NOASSERTION` / **`BSD-3-Clause`**):** Improves Canvas workflow reliability, worker reliability, result handling, scheduling, broker connectivity, integrations, and Python compatibility.
* **Preceding tags:** `v5.7.0rc1` (`2026-10-18`), `v5.7.0b1` (`2026-10-06`), and `v5.6.3`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository layout:** `celery/`, `docker/`, `docs/`, `examples/`, `extra/`, `helm-chart/`, `requirements/`, `t/`.
* **Configuration surface:** Python config modules (`celeryconfig.py`), `task_serializer`, `accept_content`, `broker_url`, `result_backend`, TLS options, and `helm-chart/` `values.yaml`.
* **Keybindings:** Headless worker CLI; no interactive keybindings.

---

## Developer Workflow Analysis

1. **Enforce `accept_content = ['json']`:** Never allow `pickle` deserialization on shared brokers or result backends.
2. **Enable TLS on broker and backend URLs:** Protect Redis/Valkey/RabbitMQ traffic with encrypted auth.
3. **Run single `celery beat` replica:** Prevent duplicate cron task triggers across scaled deployments.
4. **Keep Python task queues external from Sharbh:** Execute local agent DAGs natively in Rust (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `29,436` stars on `celery/celery` (`BSD-3-Clause`), latest release `v5.7.0`.
* **Task dispatch latency and worker RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Advisories API:** Returns `[]` on `celery/celery`.
* **Classic `pickle` RCE footgun:** Misconfigured `accept_content=['pickle']` turns broker write access into instant worker RCE.
* **User pain points:** Complex Canvas chord/group debugging, broker reconnect quirks, silent task loss under misconfigured `acks_late`, and no built-in web UI.

---

## Architectural Trade-offs and Limitations

* **Ubiquitous Python task queue vs. multi-service ops:** Simple `@app.task` ergonomics won `29,436` stars, yet require operating an external broker, result backend, beat scheduler, and monitoring UI alongside Python workers.
* **External worker boundary:** Sharbh never embeds Celery inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `BSD-3-Clause` Python task queue (`29,436` stars, `v5.7.0`) with `helm-chart/` and broad brokers. | Requires external broker, backend, beat, and Flower UI; complex Canvas debugging. |
| Solid `v5.7.0` reliability improvements across Canvas workflows and reconnect handling. | GitHub API reports `NOASSERTION`; misconfigured `pickle` serialization causes instant RCE. |

| Opportunities | Threats |
| :--- | :--- |
| Clean `Interop` audit target inside Python stacks like [Apache Superset](../superset/README.md). | Durable execution engines like [Temporal](../temporal/README.md) win complex long-running workflows. |
| JSON-only task config audits fit neatly into `srx-verify` checks. | Simpler async frameworks reduce need for full Celery stacks on small apps. |

* **Strategic takeaway:** Keep Celery as an external `BSD-3-Clause` `Interop` task queue, verifying `accept_content=['json']` and broker TLS inside `srx-verify`.

---

## Competitive Positioning and TCO

| Dimension | Celery (`v5.7.0`) | Temporal (`Interop`) | Apache Airflow (`3.4.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `BSD-3-Clause` | `MIT` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Role | Async Python task queue | Durable workflow engine | Batch DAG orchestrator | Local/refinery Rust DAG |
| Broker needed | Yes (RabbitMQ/Valkey) | Temporal server | Metadata DB (+ optional) | Zero external broker |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for external broker/backend hosting, worker fleets, and observability tooling.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Python backend engineer:** Wants simple `@app.task` background processing for emails, reports, and async jobs.
* **Platform operator:** Wants mature [RabbitMQ](../rabbitmq/README.md) / [Valkey](../valkey/README.md) integration and `helm-chart/` packaging.
* **Security engineer:** Wants strict JSON-only serialization (`accept_content=['json']`) and TLS broker connections.
* **Switching costs and lock-in:** Low for plain JSON jobs, high for intricate Canvas chains/chords and Django-Celery integrations; reliability pain pushes complex workflows toward [Temporal](../temporal/README.md).

---

## STRIDE Threat Model

| Category | Risk in Celery (`v5.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated broker connections | Require TLS + strong auth on broker URLs |
| **Tampering** | Poisoned `pickle` broker messages | Enforce `accept_content=['json']` only |
| **Repudiation** | Missing task audit logs | Record external dispatch receipts |
| **Information Disclosure** | Sensitive args in result backend | Redact tokens; encrypt result stores |
| **Denial of Service** | Duplicate `beat` schedules / flood | Run single beat replica; cap queue depth |
| **Elevation of Privilege** | `pickle` serializer RCE on worker | Block `pickle` in `srx-verify` audits |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `pickle` serialization RCE | Critical | Low | Full Python worker takeover | Config audit | Switch to `json` only; rotate broker creds |
| Duplicate `celery beat` triggers | Medium | Medium | Double-billed/duplicate jobs | Replica count check | Enforce single beat leader instance |
| Broker disconnect drops tasks | High | Medium | Lost async background jobs | Queue depth / DLQ alert | Upgrade `v5.7.0+`; tune `acks_late` |
| Unbounded result backend growth | Medium | Medium | Redis/Valkey OOM | Memory alert | Set explicit `result_expires` TTL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Django, Flask, FastAPI, and Python SaaS engineering teams needing async background workers. |
| **Positioning & Messaging** | Markets "a simple, flexible, and reliable distributed system to process vast amounts of messages" (`docs.celeryq.dev`, `v5.7.0`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI (`celery`), `celery/celery` (`29,436` stars), Docker, and `helm-chart/`. |
| **Pricing, Packaging & Monetization** | Pure community `BSD-3-Clause` OSS (`$0`); no single commercial vendor lock-in. |
| **Sales Motion & Adoption Loop** | Decades-long Django/Python default status keeps new backend apps adopting Celery organically. |
| **Ecosystem, Partnerships & Moats** | Deep Python ecosystem footprint, pluggable broker support, and `29,436`-star community. |
| **Retention, Expansion & Risks** | Existing Canvas/Django tasks retain fleets; durable engines like [Temporal](../temporal/README.md) pull complex flows. |

### Sharbh Counter-GTM Playbook

* **Zero external broker for local ADE:** Run Sharbh agent DAGs natively in pure Rust without RabbitMQ/Valkey/Celery sidecars (`ADR-0008`).
* **Ban `pickle` by default:** Enforce typed JSON/binary schemas on every IPC boundary (`srx-policy`).
* **Verify `LICENSE` directly:** Document `BSD-3-Clause` cleanly when GitHub API returns `NOASSERTION`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Celery Effective Today

* Offers a battle-tested `BSD-3-Clause` Python task queue (`29,436` stars, `v5.7.0`) with improved Canvas reliability, `helm-chart/`, and broad broker integrations.

### 2. How Sharbh Outperforms or Uses It

* **External config audit:** Verifies `accept_content=['json']`, TLS broker URLs, and single-beat posture inside `srx-verify` (`srx-policy`, `srxd`, `ADR-0008`).
* **Zero-broker local workflows:** Runs Sharbh tasks natively inside low-RSS Rust crates.
* **Accurate license tracking:** Resolves GitHub's `NOASSERTION` flag to verified `BSD-3-Clause`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring external brokers, result backends, and schedulers for local async tasks.
* Supporting unsafe `pickle` serialization defaults over shared network queues.
* Lacking built-in durable replay visibility without external third-party dashboards.

---

## Primary Sources

* [celery/celery Repository (`BSD-3-Clause`)](https://github.com/celery/celery)
* [Celery Official Documentation](https://docs.celeryq.dev)
* [Celery `LICENSE` File](https://github.com/celery/celery/blob/main/LICENSE)
* [Celery `v5.7.0` Release Notes](https://github.com/celery/celery/releases/tag/v5.7.0)

---

## Cross-References

* [RabbitMQ Dossier](../rabbitmq/README.md)
* [Valkey Dossier](../valkey/README.md)
* [Apache Superset Dossier](../superset/README.md)
* [Temporal Dossier](../temporal/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
