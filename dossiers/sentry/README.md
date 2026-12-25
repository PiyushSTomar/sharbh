# Sentry

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [getsentry/sentry](https://github.com/getsentry/sentry) *(`sentry.io`)*
* **Access & License:** Source-available, **`FSL-1.1-Apache-2.0`** (Functional Source License v1.1, `LICENSE.md`; GitHub API returns `NOASSERTION`)
* **Language / Stack:** **Python** + **TypeScript** error tracking and performance monitoring (`src/`, `self-hosted/`, `static/`, `tests/`, `api-docs/`, `config/`, `devenv/`, `devservices/`, `docs/`, `tools/`, `scripts/`, `LICENSE.md`, `AGENTS.md`, `CLAUDE.md`, `.mcp.json`, `agents.toml`, `warden.toml`, `uv.lock`, `pnpm-lock.yaml`, `pyproject.toml`, `.fossa.yml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Sentry** (`getsentry/sentry`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `getsentry/sentry` | SPDX `FSL-1.1-Apache-2.0` | release `api@4.14.0` | stars `46,050` | pushed `2026-12-25` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `sentry` admin/migration CLIs inside `src/` plus `self-hosted/` setup scripts. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Browser-delivered SaaS and self-hosted web application. |
| **IDE** | Partial | Ships `.mcp.json`, `agents.toml`, `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.cursor/`, and `.vscode/`. |
| **Web** | Full | Comprehensive React/TypeScript UI covering errors, traces, replays, and alerts (`static/`, `src/`). |
| **Mobile** | Partial | First-party mobile SDKs exist in separate repos; web UI is desktop-focused. |
| **Tablet** | Partial | Responsive browser views for triage. |
| **TV** | None | No dedicated wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `46,050` stars, `5,024` forks, and `1,222` open issues on `getsentry/sentry`.
* **Source-available `FSL-1.1-Apache-2.0` block:** Root `LICENSE.md` explicitly enforces Functional Source License v1.1 (non-compete restrictions before delayed conversion to `Apache-2.0`), excluded by Sharbh's `AGENTS.md` license policy.
* **Agent & MCP config:** Root ships `.mcp.json`, `agents.toml`, `warden.toml`, `.agents/`, `.claude/`, and `.cursor/`.
* **High-frequency releases:** API package releases show `api@4.14.0` (`2026-12-25`), `api@4.13.0` (`2026-12-25`), and `api@4.12.0` (`2026-12-24`).

---

## Core Concepts and Technical Mechanisms

* **Error & performance platform (`src/`, `static/`):** Aggregates stack traces, distributed traces, session replays, profiling, and alert rules in Python + TypeScript.
* **Functional Source License (`LICENSE.md`):** Enforces **`FSL-1.1-Apache-2.0`**, prohibiting competing commercial use and disqualifying code/runtime linkage inside Sharbh.
* **Self-hosted stack (`self-hosted/`):** Deploys multi-container stack (ClickHouse, Kafka, PostgreSQL, Redis, Snuba, Relay) with heavy resource needs.
* **Modern Python & JS toolchains (`uv.lock`, `pnpm-lock.yaml`, `rsbuild.config.ts`, `oxlint.config.ts`):** Coordinates massive monorepo builds and lint checks.
* **AI & MCP tooling (`.mcp.json`, `agents.toml`, `warden.toml`, `.sentry-refactor-tasks/`):** Documents internal coding-agent workflows and policy guards.
* **API docs & exceptions (`api-docs/`, `api_exceptions/`):** Defines public REST endpoints and error schemas for SDKs and integrations.
* **Dev environment (`devenv/`, `devservices/`, `config/`):** Provisions local backing services and default configurations.
* **Compliance & release tooling (`.fossa.yml`, `.craft.yml`, `knip.config.ts`, `migrations_lockfile.txt`):** Automates license scans, releases, dead-code checks, and DB migrations.
* **Testing & fixtures (`tests/`, `fixtures/`, `jest.config.mjs`):** Exercises event ingestion, symbolication, and UI regression suites.
* **Scripts & utilities (`scripts/`, `tools/`, `build-utils/`):** Supports build packaging, asset compilation, and maintenance tasks.
* **Why Sharbh marks it Disqualified:** **`FSL-1.1-Apache-2.0`** is explicitly excluded by `AGENTS.md` Section 1 from code, prompt, template, schema, and primary runtime linkage; Sharbh emits telemetry strictly over open **`OTLP`** (`srx-telemetry`) into permissive observability backends (`ADR-0008`).

```mermaid
flowchart LR
    Repo["getsentry/sentry (FSL-1.1-Apache-2.0)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (FSL Excluded)"]
    Sharbh["Sharbh / srx-telemetry"] --> OTLP["Open OTLP Exporter"]
    OTLP --> Back["Permissive Backends (Apache-2.0 / MIT)"]
```

---

## Release Notes and Feature Evolution

* **`api@4.14.0` (`2026-12-25`, pushed `2026-12-25`, `46,050` stars, `FSL-1.1-Apache-2.0`):** Latest daily API package tag on `master`.
* **Preceding tags:** `api@4.13.0` (`2026-12-25`) and `api@4.12.0` (`2026-12-24`) show continuous daily deployment cadence.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace files:** `pyproject.toml`, `uv.lock`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `rsbuild.config.ts`, `.env.defaults`, and `warden.toml`.
* **Trust scope:** Do not copy `FSL-1.1-Apache-2.0` code, prompts, schemas, or self-hosted stacks into Sharbh distributions.
* **Keybindings:** Browser issue-triage shortcuts inside the web UI only.

---

## Developer Workflow Analysis

1. **Enforce `FSL` license gate:** Flag `getsentry/sentry` as **`Disqualified`** under Sharbh's `Apache-2.0` compliance boundary.
2. **Emit open `OTLP`:** Configure Sharbh diagnostics strictly via `srx-telemetry` using standard OpenTelemetry protocols (`ADR-0008`).
3. **Scrub PII/secrets:** Strip tokens and local paths from any crash/error payloads before export.
4. **Choose permissive backends:** Let operators connect `OTLP` exporters to `Apache-2.0` / `MIT` observability stacks freely.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `46,050` stars, `5,024` forks, and `1,222` open issues on `getsentry/sentry` (`FSL-1.1-Apache-2.0`).
* **Event ingestion latency and self-hosted RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect vendor security bulletins (`sentry.io/security`) and NVD for current CVEs (no CVEs invented).
* **PII & secret leakage in crash reports:** Unscrubbed stack frames, local variables, and HTTP headers frequently leak API tokens into external tracking clouds.
* **User pain points:** Shift from permissive OSS to **`FSL-1.1-Apache-2.0`**, heavy multi-service `self-hosted/` footprint, and `1,222` open issues.

---

## Architectural Trade-offs and Limitations

* **Best-in-class error-triage DX vs. `FSL` & self-hosted weight:** Sentry sets the UX bar for developer error monitoring, yet **`FSL-1.1-Apache-2.0`** restrictions and massive self-hosted stacks conflict with Sharbh's lightweight `Apache-2.0` posture.
* **Hard disqualification:** Sharbh excludes Sentry strictly under `AGENTS.md` Section 1.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant developer error-tracking UX (`46,050` stars, `api@4.14.0`). | **`FSL-1.1-Apache-2.0`** excludes clean permissive commercial reuse. |
| Rich trace, profiling, replay, and `.mcp.json` agent integrations. | Heavy `self-hosted/` stack (Kafka/ClickHouse/PG/Redis/Snuba) and `1,222` issues. |

| Opportunities | Threats |
| :--- | :--- |
| Validates strong developer demand for correlated error + trace context. | Open **`OTLP`** pipelines let teams swap freely to permissive backends. |
| Cloud SaaS simplifies operations for non-restricted teams. | `FSL` relicensing drove strict OSS orgs toward open alternatives. |

* **Strategic takeaway:** Keep Sentry strictly **`Disqualified`** (`FSL-1.1-Apache-2.0`), emitting Sharbh telemetry exclusively over open **`OTLP`** (`srx-telemetry`) into permissive backends.

---

## Competitive Positioning and TCO

| Dimension | Sentry (`api@4.14.0`) | GreptimeDB (`v1.3.3`) | RisingWave (`v3.1.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `FSL-1.1-Apache-2.0` | `Apache-2.0` + `Enterprise` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Error tracking & APM | Unified observability DB | Rust streaming SQL views | Multi-surface Rust ADE |
| Runtime | Python + TS + Kafka/CH | Rust | Rust (+ Java conn) | Pure Rust |
| Pricing / cost | `FSL` / paid SaaS | OSS `$0` / EE paid | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** Commercial SaaS scales with event/replay volume (`Undisclosed`), while `self-hosted/` demands heavy multi-node RAM/disk resources plus `FSL` legal compliance review.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Application developer:** Wants grouped stack traces, breadcrumbs, and source-mapped errors to fix production bugs fast.
* **SRE engineer:** Wants performance tracing correlated directly with failing releases and alerts.
* **Security operator:** Wants scrubbed error payloads with zero secret leakage and permissive `Apache-2.0` telemetry protocols.
* **Switching costs and lock-in:** High for Sentry SDK instrumentation, alert rules, and historical issue triage; emitting **`OTLP`** avoids vendor lock-in entirely.

---

## STRIDE Threat Model

| Category | Risk in Sentry (`api@4.14.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed DSNs allow bogus event injection | Avoid proprietary DSNs; gate `OTLP` with mTLS/auth |
| **Tampering** | `FSL` code enters `Apache-2.0` workspace | Enforce `Disqualified` license gate |
| **Repudiation** | Shared DSNs lose source attribution | Sign/tag local telemetry in `srx-telemetry` |
| **Information Disclosure** | Stack frames/headers leak secrets to SaaS | Scrub PII/secrets locally before `OTLP` export |
| **Denial of Service** | Error storms blow SaaS quotas or ingest | Rate-limit local telemetry emission |
| **Elevation of Privilege** | `FSL` non-compete license violation | Exclude repo strictly from Sharbh builds |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Secret/PII leak inside crash payload | Critical | High | Token exposure to third-party SaaS | Pre-export secret scrubber | Rotate leaked tokens; enable strict local scrub |
| `FSL-1.1-Apache-2.0` license breach | High | Low | Legal compliance issue | License allowlist gate | Remove dep; route via open `OTLP` |
| Self-hosted cluster disk/RAM exhaustion | Medium | High | Dropped error events | Storage/RAM telemetry | Prune retention or use leaner `OTLP` store |
| Event-volume billing spike | Medium | Medium | Budget overrun | Quota alert | Apply sampling limits in `srx-telemetry` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Application developers and engineering orgs needing turnkey crash/APM monitoring. |
| **Positioning & Messaging** | Markets "Developer-first error tracking and performance monitoring" (`sentry.io`). |
| **Distribution & Acquisition Channels** | Distributed via SDKs across every language, `getsentry/sentry` (`46,050` stars), and Sentry Cloud. |
| **Pricing, Packaging & Monetization** | **`FSL-1.1-Apache-2.0`** source; paid SaaS event-volume pricing is `Undisclosed` in repo. |
| **Sales Motion & Adoption Loop** | Free-tier SDK drop-in drives bottom-up adoption into enterprise seat/volume plans. |
| **Ecosystem, Partnerships & Moats** | Massive `46,050`-star brand, unmatched SDK breadth, and tight GitHub/IDE integrations. |
| **Retention, Expansion & Risks** | SDK lock-in retains orgs; `OTLP` standardization and `FSL` open room for permissive rivals. |

### Sharbh Counter-GTM Playbook

* **Zero proprietary telemetry lock-in:** Standardize exclusively on open **`OTLP`** inside `srx-telemetry` (`ADR-0008`).
* **Local secret scrubbing:** Strip keys, env vars, and private paths before any diagnostic leaves the machine.
* **Pure `Apache-2.0` freedom:** Never inherit `FSL-1.1-Apache-2.0` non-compete restrictions.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sentry Effective Today

* Sets the developer UX standard for correlated error grouping, traces, and alerts (`46,050` stars, `api@4.14.0`).

### 2. How Sharbh Outperforms or Uses It

* **Hard license exclusion:** Marks Sentry **`Disqualified`** under `AGENTS.md` Section 1 due to **`FSL-1.1-Apache-2.0`** (`ADR-0008`).
* **Open `OTLP` telemetry:** Emits scrubbed Sharbh diagnostics exclusively via **`OTLP`** (`srx-telemetry`) into user-chosen permissive backends.
* **Zero cloud-first leakage:** Keeps crash data local by default unless operators explicitly opt in.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Source-available **`FSL-1.1-Apache-2.0`** non-compete licensing inside core observability tools.
* Shipping heavyweight multi-service stacks (Kafka/ClickHouse/PG/Redis/Snuba) for developer diagnostics.
* Transmitting unscrubbed local variables, paths, or secrets inside default crash reports.

---

## Primary Sources

* [getsentry/sentry Repository (FSL-1.1-Apache-2.0)](https://github.com/getsentry/sentry)
* [Sentry Official Site](https://sentry.io)
* [Sentry Root `LICENSE.md` (`FSL-1.1-Apache-2.0`)](https://github.com/getsentry/sentry/blob/master/LICENSE.md)
* [Sentry `api@4.14.0` Release Notes](https://github.com/getsentry/sentry/releases/tag/api%404.14.0)

---

## Cross-References

* [GreptimeDB Dossier](../greptimedb/README.md)
* [RisingWave Dossier](../risingwave/README.md)
* [Materialize Dossier](../materialize/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
