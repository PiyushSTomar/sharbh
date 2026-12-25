# Great Expectations

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [fivetran/great_expectations](https://github.com/fivetran/great_expectations) *(`docs.greatexpectations.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** data-quality validation framework (`great_expectations/`, `contrib/`, `docs/`, `tests/`, `ci/`, `reqs/`, `pyproject.toml`, `setup.cfg`, `setup.py`, `tasks.py`, `CLA.md`, `AGENTS.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Great Expectations** (`fivetran/great_expectations`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fivetran/great_expectations` | SPDX `Apache-2.0` | release `1.25.0` | stars `12,011` | pushed `2026-12-23` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Python-first SDK workflow invoked from scripts, CI runners, and `tasks.py`. |
| **TUI** | None | No terminal interface. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | Partial | Includes `AGENTS.md`, `pyproject.toml`, and Python typing requirements (`requirements-types.txt`). |
| **Web** | Partial | Generates static HTML Data Docs artifacts; SaaS UI lives outside this OSS repository. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | Static HTML docs render in browsers only. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified redirect alias:** `great-expectations/great_expectations` redirects on GitHub to `fivetran/great_expectations`.
* **Verified repository scale:** `12,011` stars, `1,903` forks, and `76` open issues on `fivetran/great_expectations`.
* **Stewardship & CLA:** Ships `CLA.md` and `.clabot` under the `fivetran` GitHub organization.
* **Hygiene tooling:** Uses `lychee.toml`, `.coderabbit.yaml`, `.pre-commit-config.yaml`, and `versioneer.py`.

---

## Core Concepts and Technical Mechanisms

* **Expectation suites (`great_expectations/`):** Declares testable schema, nullability, uniqueness, and distribution assertions against DataFrames and SQL tables.
* **Validation checkpoints:** Runs expectation suites against external backends (pandas, Spark, SQLAlchemy targets) and emits structured pass/fail results.
* **Data Docs output:** Renders static HTML validation reports for human review inside CI artifacts (`docs/`, `.readthedocs.yml`).
* **Custom expectations (`contrib/`):** Allows arbitrary Python plugins and metric providers, which require strict trust boundaries.
* **Packaging & dependency surface (`pyproject.toml`, `setup.cfg`, `setup.py`, `reqs/`):** Pins runtime, dev, and typing dependencies (`requirements.txt`, `requirements-dev.txt`, `requirements-types.txt`).
* **Automation & versioning (`tasks.py`, `versioneer.py`, `ci/`):** Coordinates repository build tasks, version derivation, and continuous integration suites (`tests/`).
* **Repository hygiene (`lychee.toml`, `.pre-commit-config.yaml`, `.coderabbit.yaml`):** Enforces link checking, formatting hooks, and automated PR review rules.
* **Agent & contributor guidance (`AGENTS.md`, `SECURITY.md`, `CITATION.cff`):** Supplies agent instructions, vulnerability reporting steps, and citation metadata.
* **Corporate stewardship shift (`fivetran/great_expectations`, `CLA.md`, `.clabot`):** Repository transfer and contributor license agreement matter for governance-conscious teams tracking OSS independence.
* **Why Sharbh uses it as Interop:** Sharbh executes GX validation suites as isolated, read-only external checks inside `srx-sandbox` (`srx-verify`), blocking untrusted custom Python plugins outside reviewed repos (`srx-policy`, `srx-vault`, `ADR-0008`).

```mermaid
flowchart LR
    Repo["Reviewed Data Repo"] --> Suite["great_expectations Suites"]
    Suite --> Sandbox["srx-sandbox / srx-verify Runner"]
    Sandbox --> Backend["SQL / Spark / DataFrame Backend"]
    Sandbox --> Docs["Static Validation Report"]
```

---

## Release Notes and Feature Evolution

* **`1.25.0` (`2026-11-12`, pushed `2026-12-23`, `12,011` stars, `Apache-2.0`):** Latest release in the `1.x` line on `develop`.
* **Preceding tags:** `1.24.1` (`2026-10-22`) and `1.24.0` (`2026-10-07`) show steady minor releases.
* **Org transfer:** Upstream repository now resolves at `fivetran/great_expectations` with `great-expectations/great_expectations` redirecting cleanly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Package files:** `pyproject.toml`, `setup.cfg`, `setup.py`, `requirements.txt`, `requirements-dev.txt`, and `requirements-types.txt`.
* **Validation context:** Python-configured data contexts, expectation suites, and checkpoint definitions inside `great_expectations/`.
* **CI & docs:** `ci/`, `docs/`, `.readthedocs.yml`, and `lychee.toml`.
* **Keybindings:** None; operates as a Python library and batch validation runner.

---

## Developer Workflow Analysis

1. **Author expectation suite:** Define column, schema, and statistical assertions in Python against staging data.
2. **Run inside sandbox:** Execute checkpoints in `srx-sandbox` with read-only database roles from `srx-vault`.
3. **Inspect results:** Parse pass/fail artifacts inside `srx-verify` before promoting downstream tables.
4. **Block untrusted plugins:** Reject unreviewed custom Python expectation modules from external pull requests.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,011` stars, `1,903` forks, and `76` open issues on `fivetran/great_expectations` (`Apache-2.0`).
* **Validation throughput and Python RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **GitHub Security Advisories:** Zero advisories published on `fivetran/great_expectations` as of `2026-12-26`.
* **Custom Python execution risk:** Arbitrary custom expectations and `contrib/` extensions execute Python code directly inside the validation host.
* **Credential sprawl risk:** Connection strings embedded inside local data-context YAML or Python scripts risk leaking warehouse credentials.
* **User pain points:** Heavy Python dependency graph (`reqs/`, `requirements.txt`), breaking `0.x -> 1.x` migration history, and `CLA.md` stewardship questions after transfer to `fivetran/great_expectations`.

---

## Architectural Trade-offs and Limitations

* **Expressive Python assertions vs. heavy runtime:** Flexible Python expectations integrate widely with Spark and SQL, but pull a large dependency tree and run untrusted Python if plugins are unreviewed.
* **External validation runner:** Sharbh keeps GX strictly outside `srxd` as an optional `Interop` check runner.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature `Apache-2.0` Python framework (`12,011` stars, `1.25.0`) with broad backend support. | Heavy Python dependency tree and breaking `1.x` migration effort. |
| Active monthly cadence and low open-issue backlog (`76` open issues). | Custom Python expectation plugins expand arbitrary code-execution surface. |

| Opportunities | Threats |
| :--- | :--- |
| Runs cleanly as a read-only data-contract gate inside `srx-verify`. | Warehouse-native tests and `dbt` contracts reduce standalone GX demand. |
| Fivetran stewardship may stabilize funding and enterprise connectors. | Corporate `CLA.md` ownership can trigger fork anxiety among OSS buyers. |

* **Strategic takeaway:** Keep Great Expectations as an isolated `Interop` data-quality validator inside `srx-sandbox`, forbidding unreviewed custom Python plugins and brokering DB credentials via `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Great Expectations (`1.25.0`) | Apache Airflow (`3.x`) | Feast (`v0.69.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Data-quality expectations | Pipeline orchestration | ML feature store | Multi-surface Rust ADE |
| Runtime | Python | Python | Python + Go + Java | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams pay for Python CI compute, warehouse query costs during validation scans, and version upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants repeatable schema and nullability checks before downstream ETL jobs run.
* **Analytics developer:** Wants readable HTML validation reports attached to pull requests and CI runs.
* **Security operator:** Wants sandboxed execution and read-only credentials with zero untrusted plugin loading.
* **Switching costs and lock-in:** Moderate for large expectation suites and custom Python plugins; portable SQL rules ease migration when needed.

---

## STRIDE Threat Model

| Category | Risk in Great Expectations (`1.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Stolen warehouse DSNs in context configs | Inject ephemeral read-only tokens via `srx-vault` |
| **Tampering** | Untrusted custom expectation plugin executes code | Isolate runs in `srx-sandbox`; allowlist reviewed code |
| **Repudiation** | Unrecorded manual validation overrides | Store check outcomes inside `srx-telemetry` |
| **Information Disclosure** | Static Data Docs expose sample PII rows | Scrub sample payloads; restrict artifact ACLs |
| **Denial of Service** | Full-table profiling scans overload warehouses | Bound query timeouts and sample sizes |
| **Elevation of Privilege** | Plugin inherits broad CI environment secrets | Strip unrelated env vars in `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted custom plugin execution | High | Medium | CI/host secret exposure | Code review & sandbox policy | Run in `srx-sandbox`; remove unreviewed plugins |
| Static Data Docs leak sample PII | High | Low | Sensitive data exposure | Artifact scanner | Disable sample rows in rendered HTML |
| Expensive full-table scan | Medium | Medium | Warehouse cost spike | Query timeout alert | Use partitioned/sampled checks |
| Dependency conflict in Python venv | Medium | High | Broken CI validation step | Lockfile check | Pin `1.25.0` in isolated venv |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data-engineering and analytics-platform teams formalizing automated data contracts. |
| **Positioning & Messaging** | Markets "always know what to expect from your data" (`docs.greatexpectations.io`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `fivetran/great_expectations` (`12,011` stars), and Fivetran ecosystem. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial cloud pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Python notebook/CI quickstarts introduce suites that expand into managed governance offerings. |
| **Ecosystem, Partnerships & Moats** | Early category brand, broad SQL/Spark backend adapters, and `fivetran` stewardship. |
| **Retention, Expansion & Risks** | Existing suites retain teams; `CLA.md` transfer and `dbt` tests drive evaluation pressure. |

### Sharbh Counter-GTM Playbook

* **Zero plugin trust by default:** Run external Python validators strictly inside `srx-sandbox` with stripped environment variables (`ADR-0008`).
* **Pure-Rust verification core:** Keep `srx-verify` zero-Python so local code checks stay fast and memory-safe.
* **Vault-scoped DB checks:** Never commit warehouse credentials into data-context files (`srx-vault`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Great Expectations Effective Today

* Offers a well-known `Apache-2.0` Python framework (`12,011` stars, `1.25.0`) for asserting data quality across SQL, pandas, and Spark backends.

### 2. How Sharbh Outperforms or Uses It

* **Sandboxed data checks:** Invokes GX suites as read-only external checks inside `srx-sandbox` and surfaces structured verdicts inside `srx-verify` (`ADR-0008`).
* **Secret isolation:** Injects short-lived read-only warehouse credentials through `srx-vault`.
* **Native Rust core:** Avoids shipping Python dependency trees inside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing arbitrary untrusted Python plugins inside the verification host process.
* Embedding plaintext database connection strings in repository configuration files.
* Publishing unredacted sample rows inside static HTML verification artifacts.

---

## Primary Sources

* [fivetran/great_expectations Repository (Apache-2.0)](https://github.com/fivetran/great_expectations)
* [Great Expectations Documentation](https://docs.greatexpectations.io/)
* [Great Expectations `1.25.0` Release Notes](https://github.com/fivetran/great_expectations/releases/tag/1.25.0)
* [Great Expectations CLA Policy](https://github.com/fivetran/great_expectations/blob/develop/CLA.md)
* [Great Expectations Security Policy](https://github.com/fivetran/great_expectations/blob/develop/SECURITY.md)

---

## Cross-References

* [DataHub Dossier](../datahub/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [Apache Hudi Dossier](../hudi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
