# PostHog

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [PostHog/posthog](https://github.com/PostHog/posthog) *(`posthog.com`)*
* **Access & License:** Mixed / split proprietary, **`MIT` + PostHog Enterprise License** (`LICENSE`, `ee/LICENSE`, `NOASSERTION`)
* **Language / Stack:** **Python** + **TypeScript** + **Rust** + **Go** product analytics and AI observability platform (`posthog/`, `ee/`, `frontend/`, `products/`, `services/`, `rust/`, `hog/`, `cli/`, `livestream/`, `nodejs/`, `common/`, `proto/`, `clickhouse-udfs/`, `funnel-udf/`, `terraform/`, `docker/`, `devenv/`, `playwright/`, `tools/`, `otel-collector-config.dev.yaml`, `AI_POLICY.md`, `AGENTS.md`, `CLAUDE.md`, `.mcp.json`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **PostHog** (`PostHog/posthog`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `PostHog/posthog` | SPDX `MIT` + `ee/LICENSE` (`NOASSERTION`) | release `desktop-v0.61.1180` | stars `41,778` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `cli/`, `manage.py`, and `hogli.yaml` developer tooling inside the monorepo. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | Partial | Publishes `desktop-v0.61.1180` release artifacts alongside the web monorepo. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `.mcp.json`, `.agents/`, `.claude/`, `.codex/`, `.cursor/`, and `.zed/`. |
| **Web** | Full | Massive `frontend/` and `products/` web platform for analytics, flags, replay, errors, and AI observability. |
| **Mobile** | None | Core server repo only (mobile capture SDKs live in separate repositories). |
| **Tablet** | Partial | Responsive browser console access. |
| **TV** | Partial | Web dashboards suit monitoring displays. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `41,778` stars, `3,875` forks, and `2,568` open issues on `PostHog/posthog` (`master` branch).
* **Split proprietary license block:** Root `LICENSE` declares `NOASSERTION` and scopes `ee/` under the proprietary **PostHog Enterprise License** (`ee/LICENSE`, copyright 2020-2026 PostHog Inc.) — strictly **`Disqualified`** under `AGENTS.md` Section 1.
* **Multi-component release stream:** Latest `desktop-v0.61.1180` (`2026-12-03`), with component releases `hog/v1.2.1` (`2026-12-09`), `hog/v1.2.0` (`2026-12-08`), and `agent-v2.4.374` (`2026-12-08`).
* **AI & OTel configs:** Root includes `AI_POLICY.md`, `.mcp.json`, `otel-collector-config.dev.yaml`, and `Dockerfile.llm-analytics`.

---

## Core Concepts and Technical Mechanisms

* **Split-license gate (`LICENSE`, `ee/LICENSE`):** In-repo `ee/` carries the proprietary **PostHog Enterprise License**, barring unsegregated code, crate, or schema reuse inside Sharbh's `Apache-2.0` core.
* **Django backend (`posthog/`, `manage.py`, `pyproject.toml`, `uv.lock`):** Powers ingestion configuration, APIs, flags, experiments, and product workflows.
* **Product modules (`products/`, `frontend/`, `packages/`):** Organizes analytics, session replay, error tracking, logs, and AI observability features.
* **Rust and UDF layers (`rust/`, `clickhouse-udfs/`, `funnel-udf/`, `hog/`):** Implements high-throughput processing, ClickHouse UDFs, and the Hog language (`hog/v1.2.1`).
* **Live services (`services/`, `livestream/`, `nodejs/`, `common/`):** Handles real-time streaming ingestion and Node.js plugin/worker runtimes.
* **CLI and protocol specs (`cli/`, `proto/`):** Ships command-line utilities and Protobuf interfaces across internal services.
* **OTel dev pipeline (`otel-collector-config.dev.yaml`):** Configures OpenTelemetry collector ingestion for local traces and logs.
* **Multi-profile Docker matrix (`docker-compose.base.yml`, `docker-compose.hobby.yml`, `docker-compose.multinode-clickhouse.yml`, `docker-compose.sandbox.yml`):** Orchestrates ClickHouse, workers, and sandboxes.
* **Verification and lint tooling (`playwright/`, `hoglint.toml`, `.oxlintrc.json`, `.semgrep/`, `.oss-scanner/`):** Tracks E2E browser checks, static rules, and security scans.
* **Agent config sprawl (`AGENTS.md`, `CLAUDE.md`, `AI_POLICY.md`, `.mcp.json`, `.codex/`, `.cursor/`, `.zed/`):** Coordinates multi-agent repository workflows.
* **Why Sharbh marks it Disqualified:** Proprietary `ee/LICENSE` inside the monorepo violates `AGENTS.md` Section 1; Sharbh emits open **`OTLP`** telemetry (`srx-telemetry`) into permissive targets like **`ClickStack`/`HyperDX`** (`MIT`) or `OpenSearch` (`Apache-2.0`), and uses `open-feature/flagd` (`Apache-2.0`) for optional flags (`ADR-0008`).

```mermaid
flowchart LR
    Repo["PostHog (Split MIT + ee/LICENSE)"] --> Gate["Sharbh License Boundary"]
    Gate --> Reject["Disqualified (Proprietary ee/ Split)"]
    Sharbh["Sharbh / srx-telemetry"] --> OTLP["Open OTLP Exporter"]
    OTLP --> Alt["HyperDX / ClickStack (MIT) / OpenSearch"]
```

---

## Release Notes and Feature Evolution

* **`desktop-v0.61.1180` (`2026-12-03`, pushed `2026-12-22`, `41,778` stars, split `MIT`/`ee/LICENSE`):** Latest top-level desktop release (`desktop-v0.61.1226` tag also present).
* **`hog/v1.2.1` (`2026-12-09`) and `hog/v1.2.0` (`2026-12-08`):** Active Hog expression language releases.
* **`agent-v2.4.374` (`2026-12-08`):** Rapid iteration on `@posthog/agent` alongside core platform updates.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `docker-compose.hobby.yml`, `docker-compose.multinode-clickhouse.yml`, `otel-collector-config.dev.yaml`, `terraform/`, `turbo.json`, `pnpm-workspace.yaml`, `pyproject.toml`, and `dist-workspace.toml`.
* **Sharbh integration rule:** Zero code, Rust crate, UDF, schema, or `ee/` asset copying inside Sharbh's **`Apache-2.0`** workspace.
* **Keybindings:** None in Sharbh; upstream desktop/web interfaces manage their own shortcuts.

---

## Developer Workflow Analysis

1. **Enforce clean-room license gate:** Inspect root `LICENSE` and `ee/LICENSE` explicitly; reject `PostHog/posthog` code and `rust/` crates inside `srx-verify`.
2. **Emit open `OTLP` only:** Route Sharbh traces, metrics, and logs over `OTLP` (`srx-telemetry`) to permissive backends (`HyperDX`/`ClickStack`, `OpenSearch`).
3. **Keep flags permissive:** Route optional runtime feature flags to **`Apache-2.0`** `open-feature/flagd` (`Interop`).
4. **Keep local ADE lightweight:** Avoid deploying multi-container Django + ClickHouse + Node + worker stacks for local developer telemetry.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `41,778` stars, `3,875` forks, and `2,568` open issues on `PostHog/posthog` (split `MIT`/`ee/LICENSE`).
* **ClickHouse ingestion throughput and cluster RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded by license).
* **Self-host hobby resource usage (`docker-compose.hobby.yml`):** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Split-license contamination risk:** Because the repo contains `rust/`, `hog/`, and `cli/` directories under `NOASSERTION`, developers must avoid importing code touched by `ee/LICENSE`.
* **Very large attack surface:** `2,568` open issues across Python, TypeScript, Rust, ClickHouse UDFs, Node workers, and sandbox containers create high operational complexity.
* **User pain points:** Heavy multi-service self-hosting footprint (ClickHouse + Postgres + workers + frontend), proprietary `ee/` gating, and complex upgrade paths.

---

## Architectural Trade-offs and Limitations

* **All-in-one developer analytics suite vs. massive polyglot footprint:** Bundling replay, flags, experiments, AI observability, and errors attracts product teams, yet incurs high infrastructure weight and `ee/` proprietary splits.
* **Clean-room separation:** Sharbh keeps zero code, Rust crate, or schema lineage from `PostHog/posthog`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive `41,778`-star platform spanning analytics, flags, replay, and AI observability. | In-repo proprietary **`ee/LICENSE`** split (`NOASSERTION`). |
| Strong `rust/`, `clickhouse-udfs/`, `otel-collector-config.dev.yaml`, and `AI_POLICY.md`. | Heavy `2,568` open issues and sprawling polyglot self-host stack. |

| Opportunities | Threats |
| :--- | :--- |
| Validates strong developer appetite for unified AI + product observability. | Pure `MIT` `ClickStack`/`HyperDX` + `OTLP` stacks avoid `ee/` splits. |
| Active `@posthog/agent` shows convergence of ADEs and telemetry. | Complex self-hosting drives teams toward managed SaaS lock-in. |

* **Strategic takeaway:** Keep `PostHog` **`Disqualified`** under its split **`ee/LICENSE`**; keep Sharbh telemetry 100% open **`OTLP`** targeting permissive backends (`HyperDX`, `OpenSearch`).

---

## Competitive Positioning and TCO

| Dimension | PostHog (`desktop-v0.61.1180`) | HyperDX / ClickStack (`2.49.0`) | GrowthBook (`v5.2.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | Split `MIT` / **`ee/LICENSE`** | **`MIT`** | Split `MIT` / Enterprise | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Disqualified`** | Core platform |
| Runtime | Python + TS + Rust + ClickHouse | TS + ClickHouse + OTel | TypeScript (`pnpm`) | Pure Rust (`srx-telemetry`) |
| Pricing / cost | `$0` subset / usage SaaS | `$0` OSS | `$0` OSS / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS subset; production self-hosting requires significant ClickHouse/worker compute, and SaaS pricing is `Undisclosed` in the repo alone.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Product engineer:** Wants analytics, session replay, feature flags, and error tracking inside one unified workspace.
* **AI developer:** Wants LLM observability and agent context signals wired into product events.
* **Compliance operator:** Wants clean permissive licensing — proprietary `ee/LICENSE` splits trigger disqualification inside `Apache-2.0` builds.
* **Switching costs and lock-in:** High due to ClickHouse event schemas, Hog queries, dashboards, and `ee/` enterprise features.

---

## STRIDE Threat Model

| Category | Risk in PostHog | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged ingestion keys pollute telemetry | Keep external OTLP keys strictly in `srx-vault` |
| **Tampering** | Proprietary `ee/` code enters Sharbh | Enforce clean-room gate in `srx-verify` |
| **Repudiation** | `NOASSERTION` hides `ee/LICENSE` restrictions | Audit `LICENSE` and `ee/LICENSE` explicitly |
| **Information Disclosure** | Session replay captures secrets or PII | Redact locally before emitting `OTLP` |
| **Denial of Service** | ClickHouse/worker sprawl degrades local host | Keep ADE telemetry zero-daemon and local-first |
| **Elevation of Privilege** | AI agent or `.mcp.json` exceeds intended scope | Enforce fail-closed `cedar-policy` defaults |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `ee/LICENSE` code enters Sharbh | Critical | Low | Workspace license violation | `srx-verify` license audit | Revert commit and keep clean-room |
| Replay/telemetry secret leak | Critical | Medium | Credential exposure in analytics | Local redaction scanner | Rotate credential in `srx-vault` |
| Self-host ClickHouse saturation | High | Medium | Dropped events and UI lag | Collector drop-rate metric | Cap ingestion and use `OTLP` buffer |
| Polyglot upgrade regression | Medium | Medium | Worker or migration failure | Compose test gate | Roll back pinned image revision |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Startups, product engineers, and growth teams building data-rich applications and AI agents. |
| **Positioning & Messaging** | Markets "PostHog is the leading platform for building self-driving products" spanning AI observability, analytics, replay, flags, and errors. |
| **Distribution & Acquisition Channels** | Distributed via `PostHog/posthog` (`41,778` stars), `posthog.com`, Docker, and multi-SDK packages. |
| **Pricing, Packaging & Monetization** | Split `MIT` + proprietary `ee/LICENSE`; cloud usage-based pricing is `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Developer-first brand and bundled tool suite expand single-product users into multi-product cloud spend. |
| **Ecosystem, Partnerships & Moats** | Massive `41,778`-star distribution, ClickHouse scale, and broad unified product footprint. |
| **Retention, Expansion & Risks** | Data gravity retains accounts; `ee/` gating and heavy self-host ops deter strict permissive stacks. |

### Sharbh Counter-GTM Playbook

* **Open `OTLP` only:** Keep Sharbh telemetry vendor-neutral and pure Rust (`srx-telemetry`, `ADR-0008`).
* **Zero `ee/` splits:** Maintain clean **`Apache-2.0`** DCO-only governance across the entire Sharbh workspace.
* **Privacy-first local capture:** Never transmit session replays or workspace secrets to third-party analytics clouds by default.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes PostHog Effective Today

* Combines massive `41,778`-star reach with unified analytics, session replay, flags, error tracking, AI observability, and ClickHouse/Rust performance modules.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero code, `rust/` crate, Hog engine, UDF, or `ee/` asset enters Sharbh due to **`ee/LICENSE`**.
* **Open `OTLP` boundary:** Emits structured telemetry over open **`OTLP`** (`srx-telemetry`) to permissive backends (`HyperDX`/`ClickStack` `MIT`, `OpenSearch` `Apache-2.0`) (`ADR-0008`).
* **Permissive local core:** Keeps feature gating, policy, and secrets contained under **`Apache-2.0`** (`srx-policy`, `srx-vault`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Proprietary **`ee/LICENSE`** split inside a `NOASSERTION` monorepo.
* Massive multi-service Python/ClickHouse/Node/Rust stack for basic developer observability.
* Cloud-centric replay/telemetry defaults that risk leaking local workspace secrets.

---

## Primary Sources

* [PostHog/posthog Repository (Split MIT / ee/LICENSE)](https://github.com/PostHog/posthog)
* [PostHog Official Site](https://posthog.com)
* [PostHog `ee/LICENSE`](https://github.com/PostHog/posthog/blob/master/ee/LICENSE)
* [PostHog `AI_POLICY.md`](https://github.com/PostHog/posthog/blob/master/AI_POLICY.md)

---

## Cross-References

* [HyperDX / ClickStack Dossier](../hyperdx/README.md)
* [GrowthBook Dossier](../growthbook/README.md)
* [OpenFeature flagd Dossier](../flagd/README.md)
* [Sentry Dossier](../sentry/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
