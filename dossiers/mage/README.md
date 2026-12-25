# Mage

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [mage-ai/mage-ai](https://github.com/mage-ai/mage-ai) *(`mage.ai`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Python** data pipeline integration and transformation platform (`mage_ai/`, `mage_integrations/`, `integrations/`, `templates/`, `aws/`, `kube/`, `docs/`, `scripts/`, `Dockerfile`, `lsp.Dockerfile`, `dev.spark.Dockerfile`, `docker-compose.yml`, `pg-docker-compose.yml`, `pyproject.toml`, `poetry.lock`, `setup.py`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Mage** (`mage-ai/mage-ai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mage-ai/mage-ai` | SPDX `Apache-2.0` | release `0.9.81` | stars `8,871` | pushed `2026-12-15` | verified `2026-12-25` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `mage` CLI initializes projects, runs pipelines, and starts the web server. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered notebook and pipeline IDE. |
| **IDE** | Full | Interactive web notebook editor with LSP container (`lsp.Dockerfile`) and block previews. |
| **Web** | Full | Visual DAG editor, embedded terminal, triggers, and run logs (`mage_ai/`). |
| **Mobile** | None | No mobile client. |
| **Tablet** | Partial | Browser UI renders on tablets without touch-tuned DAG authoring. |
| **TV** | None | No wallboard mode. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,871` stars, `1,010` forks, and `652` open issues on `mage-ai/mage-ai`.
* **Embedded terminal risk:** Historical advisory `GHSA-c6mm-2g84-v4m7` (`CVE-2023-31143`) exposed missing authentication on the built-in Mage web terminal.
* **Cloud deployment packs:** Root ships `aws/`, `kube/`, `pg-docker-compose.yml`, `dev.spark.Dockerfile`, and `lsp.Dockerfile`.
* **Bundled Singer integrations:** Ships `mage_integrations/` and `integrations/` for Python data extraction and loading.

---

## Core Concepts and Technical Mechanisms

* **Notebook-style pipeline runtime (`mage_ai/`):** Chains Python, SQL, and R blocks into executable DAGs with live output inspection.
* **Data integration library (`mage_integrations/`, `integrations/`):** Bundles source and destination connectors for warehouses, APIs, and databases.
* **Embedded web terminal (`CVE-2023-31143`):** Exposes shell access inside the browser UI; weak auth caused `GHSA-c6mm-2g84-v4m7` and demands strict disablement or gating.
* **Optional LSP server (`lsp.Dockerfile`):** Powers language completion inside the web block editor via a separate container.
* **Spark development image (`dev.spark.Dockerfile`):** Packages local PySpark integration testing alongside `docker-compose.yml`.
* **Infrastructure templates (`aws/`, `kube/`, `templates/`):** Supplies starter Terraform/Kubernetes deployment definitions and pipeline blueprints.
* **Python packaging (`pyproject.toml`, `poetry.lock`, `setup.py`, `requirements.txt`):** Pins core dependencies and dev extras (`dev.requirements.txt`).
* **Database backend profile (`pg-docker-compose.yml`):** Configures PostgreSQL metadata storage for multi-user or production deployments.
* **Automation scripts (`scripts/`, `Makefile`, `.pre-commit-config.yaml`):** Coordinates Docker builds, formatting, and test checks.
* **Security & docs (`SECURITY.md`, `docs/`, `README_dev.md`, `SUMMARY.md`):** Documents disclosure contacts and architecture guides.
* **Why Sharbh uses it as Interop:** Sharbh disables Mage's embedded web terminal (`CVE-2023-31143`), enforces auth/TLS on the UI, and runs external `mage_ai/` blocks inside `srx-sandbox` or remote clusters with credentials brokered by `srx-vault` (`srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    User["Sharbh / Analyst Browser"] --> UI["mage_ai/ Web Studio (Auth + TLS)"]
    UI --> Term["Web Terminal (Disabled / Gated)"]
    UI --> DAG["Python / SQL Block DAG"]
    DAG --> Int["mage_integrations/ Connectors"]
    Vault["srx-vault Creds"] --> DAG
```

---

## Release Notes and Feature Evolution

* **`0.9.81` (`2026-11-18`, pushed `2026-12-15`, `8,871` stars, `Apache-2.0`):** Latest patch release in the `0.9.x` line for data pipeline orchestration.
* **Preceding tags:** `0.9.80` (`2026-10-09`) and `0.9.79` (`2026-01-21`) show slower cadence between minor updates in `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace & container config:** `docker-compose.yml`, `pg-docker-compose.yml`, `Dockerfile`, `pyproject.toml`, and `poetry.lock`.
* **Security controls:** Disable the embedded web terminal, enable user authentication and TLS, and isolate `mage_integrations/` secrets via `srx-vault`.
* **Keybindings:** Notebook cell execution shortcuts inside the browser UI.

---

## Developer Workflow Analysis

1. **Harden deployment:** Enable strict authentication/TLS and disable the built-in web terminal (`CVE-2023-31143`).
2. **Author pipeline blocks:** Write modular Python and SQL blocks with pinned dependencies from `poetry.lock`.
3. **Run in sandbox:** Execute unreviewed external blocks inside `srx-sandbox` with secret-free env vars.
4. **Inject runtime creds:** Supply database and warehouse tokens via `srx-vault` (`srx-policy`, `ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,871` stars, `1,010` forks, and `652` open issues on `mage-ai/mage-ai` (`Apache-2.0`).
* **Block latency, scheduler throughput, and container RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-c6mm-2g84-v4m7` / `CVE-2023-31143` (Medium, `2023-05-05`):** User authentication not working properly for the Mage web terminal.
* **Browser-hosted arbitrary Python execution:** Web-editable pipeline blocks grant direct host/container code execution to anyone reaching the studio UI.
* **User pain points:** Slower `2026` release pace (`0.9.79 -> 0.9.81`), `652` open issues, and heavy container/LSP footprint compared to headless orchestrators.

---

## Architectural Trade-offs and Limitations

* **Notebook-first visual DX vs. browser shell blast radius:** Combining interactive Python blocks, LSP, and an embedded terminal accelerates prototyping, yet raises serious auth and code-execution risk if exposed loosely.
* **External pipeline engine:** Sharbh keeps Mage strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` license (`8,871` stars, `0.9.81`) with friendly notebook-to-DAG UX. | Embedded web terminal auth flaw history (`CVE-2023-31143`). |
| Built-in `mage_integrations/`, `lsp.Dockerfile`, and `aws/`/`kube/` templates. | Heavy Python/container stack and slower `2026` release cadence (`652` open issues). |

| Opportunities | Threats |
| :--- | :--- |
| Fast prototyping alternative for small Python data teams. | `Kestra` (`30,603` stars), `Airflow`, and `Meltano` compete actively on ops and cadence. |
| Clear `Apache-2.0` terms avoid `ELv2` `Airbyte` restrictions. | Exposed notebook UIs or terminals create immediate host compromise paths. |

* **Strategic takeaway:** Keep Mage as an external `Interop` pipeline studio with the web terminal disabled, auth/TLS enforced, and secrets isolated in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Mage (`0.9.81`) | Meltano (`v4.5.0`) | Kestra (`v2.1.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Notebook-style Python DAGs | Code-first Singer ELT | YAML event-driven flows | Multi-surface Rust ADE |
| Runtime | Python + Web UI | Python CLI | Java + Web UI | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund web/worker containers, PostgreSQL metadata, Spark/LSP sidecars, and ongoing security hardening.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants interactive notebook blocks that promote directly into scheduled data pipelines.
* **Analytics developer:** Wants built-in `mage_integrations/` connectors and live preview output without writing boilerplate.
* **Security operator:** Wants disabled web terminals (`CVE-2023-31143`), authenticated UIs, and isolated secret stores.
* **Switching costs and lock-in:** Low for standard Python/SQL transforms; moderate for Mage-specific block metadata, triggers, and UI-stored configs.

---

## STRIDE Threat Model

| Category | Risk in Mage (`0.9.81`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Weak terminal auth (`CVE-2023-31143`) | Disable embedded terminal; enforce SSO/TLS |
| **Tampering** | Unauthorized block edits in shared web UI | Review Git-synced pipelines before prod runs |
| **Repudiation** | Unlogged ad-hoc terminal or block executions | Audit runs via `srx-telemetry` |
| **Information Disclosure** | Connector secrets stored in pipeline YAML | Inject credentials dynamically from `srx-vault` |
| **Denial of Service** | Unbounded Spark/Python blocks exhaust containers | Apply CPU/RAM limits inside `srx-sandbox` |
| **Elevation of Privilege** | Shell/terminal access inside broad container role | Run workers least-privilege with stripped env |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed web terminal (`CVE-2023-31143`) | High | Low | Host/container shell access | Endpoint auth scan | Disable terminal; rotate container secrets |
| Unauthenticated studio UI exposure | Critical | Medium | Arbitrary Python code execution | Ingress policy check | Restrict to VPN/SSO + enforce TLS |
| Connector dependency break (`mage_integrations/`) | Medium | High | Pipeline failure | CI integration test | Pin `poetry.lock` and connector versions |
| Metadata DB outage | Medium | Low | Missed pipeline schedules | DB health monitor | Back up PostgreSQL via `pg-docker-compose.yml` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Small-to-mid Python data teams replacing brittle scripts and complex `Airflow` setups. |
| **Positioning & Messaging** | Markets "Build, run, and manage data pipelines" with interactive developer DX (`mage.ai`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `mage-ai/mage-ai` (`8,871` stars), Docker images, and Mage Cloud. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Mage Cloud commercial pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Zero-config Docker notebook demo draws devs before converting teams to managed hosting. |
| **Ecosystem, Partnerships & Moats** | Interactive block UX, bundled `mage_integrations/`, and permissive `Apache-2.0` license. |
| **Retention, Expansion & Risks** | Built pipelines retain teams; slower `2026` release pace risks drift toward `Kestra`/`Meltano`. |

### Sharbh Counter-GTM Playbook

* **No unauthenticated browser shells:** Sharbh terminals run natively with strict `srx-policy` and OS-keyring auth (`CVE-2023-31143`).
* **Git-first code blocks:** Keep pipeline logic under clean version control instead of mutable web notebooks (`ADR-0008`).
* **Vaulted connector creds:** Never commit warehouse tokens inside pipeline configs (`srx-vault`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Mage Effective Today

* Offers a friendly `Apache-2.0` Python notebook-to-DAG pipeline studio (`8,871` stars, `0.9.81`) with bundled `mage_integrations/` and cloud templates.

### 2. How Sharbh Outperforms or Uses It

* **Hardened external interop:** Audits disabled web terminals, TLS, and auth inside `srx-verify` while executing unreviewed blocks in `srx-sandbox` (`ADR-0008`).
* **Vaulted secrets:** Brokers connector tokens via `srx-vault` instead of plain env files.
* **Lightweight Rust core:** Keeps Sharbh's native terminal (`srx-pty`) and flow engine (`srx-flow`) pure Rust.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Bundling an interactive browser shell terminal prone to auth bypass (`CVE-2023-31143`).
* Executing untrusted Python blocks directly on shared orchestration hosts.
* Heavy multi-image LSP/Spark/studio containers inside local developer tooling.

---

## Primary Sources

* [mage-ai/mage-ai Repository (Apache-2.0)](https://github.com/mage-ai/mage-ai)
* [Mage Official Site](https://www.mage.ai)
* [Mage `0.9.81` Release Notes](https://github.com/mage-ai/mage-ai/releases/tag/0.9.81)
* [GHSA-c6mm-2g84-v4m7 (`CVE-2023-31143` Terminal Auth Bypass)](https://github.com/mage-ai/mage-ai/security/advisories/GHSA-c6mm-2g84-v4m7)
* [Mage Security Policy](https://github.com/mage-ai/mage-ai/blob/master/SECURITY.md)

---

## Cross-References

* [Meltano Dossier](../meltano/README.md)
* [Kestra Dossier](../kestra/README.md)
* [Apache Airflow Dossier](../airflow/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
