# OpenFGA

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [openfga/openfga](https://github.com/openfga/openfga) *(`openfga.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** Zanzibar-inspired authorization engine (`cmd/`, `pkg/`, `internal/`, `telemetry/`, `tests/`, `docs/`, `plans/`, `assets/`, `docker-compose.yaml`, `docker-compose.override.yaml`, `.config-schema.json`, `.fossa.yml`, `.golangci.yaml`, `.goreleaser.yaml`, `.semgrepignore`, `.snyk`, `AGENTS.md`, `CLAUDE.md`, `RELEASES.md`, `SECURITY.md`, `go.mod`, `go.sum`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenFGA** (`openfga/openfga`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openfga/openfga` | SPDX `Apache-2.0` | release `v1.23.1` | stars `6,330` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `openfga` Go server binary inside `cmd/` serving HTTP and gRPC authorization APIs. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless authorization server deployed via binary or container. |
| **IDE** | Partial | Ships `.config-schema.json`, `AGENTS.md`, `CLAUDE.md`, and `.vscode/` metadata. |
| **Web** | Partial | API server exposes HTTP endpoints; no bundled admin web UI in the core server repository. |
| **Mobile** | None | Server-side authorization service only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,330` stars, `618` forks, and `160` open issues on `openfga/openfga` (`main` branch).
* **Configuration validation:** Root ships `.config-schema.json` for schema-checked server config files.
* **Security & supply-chain files:** Root contains `SECURITY.md`, `.fossa.yml`, `.snyk`, `.semgrepignore`, and `.golangci.yaml`.
* **Release cadence:** Latest `v1.23.1` (`2026-12-10`), preceded by `v1.23.0` (`2026-11-20`) and `v1.22.1` (`2026-10-28`).
* **Unverified CLI flags:** Specific undocumented flags or env vars are `Undisclosed` without inspecting the pinned binary `--help` output.

---

## Core Concepts and Technical Mechanisms

* **Zanzibar-inspired ReBAC engine (`internal/`, `pkg/`):** Evaluates relationship-based access control from relationship tuples (`user`, `relation`, `object`).
* **Authorization model layer (`pkg/`, `internal/`):** Represents typed permission models in DSL or JSON schema form for store-scoped evaluation.
* **HTTP and gRPC server entrypoint (`cmd/`):** Hosts `openfga` runtime startup, config loading, migrations, and API listeners.
* **Telemetry subsystem (`telemetry/`):** Exports structured observability signals and metrics for authorization check latency and errors.
* **Config schema contract (`.config-schema.json`):** Validates server configuration structures before service startup.
* **Local container topology (`docker-compose.yaml`, `docker-compose.override.yaml`):** Runs local development instances and backing storage fixtures.
* **Test and verification suite (`tests/`):** Covers integration checks, regression tests, and model evaluation paths.
* **Design plans and docs (`plans/`, `docs/`):** Documents internal architecture proposals and operational guides.
* **Release automation (`.goreleaser.yaml`, `.goreleaser-nightly.yaml`, `RELEASES.md`, `CHANGELOG.md`):** Publishes stable and nightly cross-platform artifacts.
* **Static analysis and license gates (`.fossa.yml`, `.snyk`, `.semgrepignore`, `.golangci.yaml`, `codecov.yml`):** Enforces dependency, security, and Go lint policies.
* **Why Sharbh uses it as Interop:** Sharbh evaluates local workspace and agent policy in pure Rust via **`cedar-policy`** (`srx-policy`). It calls external `OpenFGA` deployments optionally as an `Interop` ReBAC target, storing endpoint credentials in `srx-vault` (`ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-policy (Cedar Local)"] --> Client["Optional ReBAC Client (TLS)"]
    Client --> API["openfga cmd/ (HTTP / gRPC)"]
    API --> Engine["internal/ Tuple Graph Engine"]
    Engine --> Model["pkg/ Authorization Model"]
    Engine --> Store["External Database Backend"]
    Engine --> Tel["telemetry/ Metrics Export"]
```

---

## Release Notes and Feature Evolution

* **`v1.23.1` (`2026-12-10`, pushed `2026-12-23`, `6,330` stars, `Apache-2.0`):** Latest patch release on the `v1.23.x` line (`openfga/openfga`).
* **`v1.23.0` (`2026-11-20`):** Latest minor release ahead of `v1.23.1`; consult `CHANGELOG.md` and `RELEASES.md` for full diffs.
* **`v1.22.1` (`2026-10-28`):** Prior stable patch release demonstrating consistent monthly release cadence.
* **AI-agent repo metadata:** Ships `AGENTS.md`, `CLAUDE.md`, and `.coderabbit.yaml` in the root tree.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.config-schema.json`, `docker-compose.yaml`, `docker-compose.override.yaml`, `go.mod`, `Makefile`, and `.goreleaser.yaml`.
* **Security controls:** Enable TLS and authentication on external HTTP and gRPC listeners, validate config with `.config-schema.json`, and store credentials in `srx-vault`.
* **Precedence and defaults:** Detailed per-flag precedence and default values are `Undisclosed` without inspecting the pinned `v1.23.1` release docs.
* **Keybindings:** None; headless CLI and HTTP/gRPC server.

---

## Developer Workflow Analysis

1. **Keep local AuthZ in Rust:** Author local agent capability rules with `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Validate config schema:** Check external OpenFGA server config against `.config-schema.json` before deployment.
3. **Call remote ReBAC checks:** Query an external OpenFGA endpoint only when an enterprise repository requires shared tuple evaluation.
4. **Track telemetry and audits:** Export check latency metrics from `telemetry/` into Sharbh observability pipelines (`srx-telemetry`).
5. **Pin release versions:** Verify `v1.23.1+` and license scans (`.fossa.yml`, `.snyk`) inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,330` stars, `618` forks, and `160` open issues on `openfga/openfga` (`Apache-2.0`).
* **Check P99 latency, throughput, and idle RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Storage amplification:** `Unmeasured` across backing datastore configurations.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, `.snyk`, and NVD for current CVEs (no CVEs invented).
* **Authorization model drift:** Stale or overbroad relationship tuples grant unintended access if CI does not test model revisions.
* **Unauthenticated exposure:** Deploying OpenFGA without an auth layer or network policy exposes tuple read and write endpoints.
* **User pain points:** External database operations, tuple synchronization lag, and separate runtime management compared to embedded policy libraries.

---

## Architectural Trade-offs and Limitations

* **Expressive ReBAC modeling vs. operational weight:** Zanzibar-style tuple graphs scale cross-service sharing cleanly, but add network round-trips and database state.
* **External Go server vs. embedded Rust policy:** Sharbh keeps OpenFGA strictly outside `srxd` as an `Interop` target while running `cedar-policy` locally with zero network hops.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` license with `6,330` stars and active `v1.23.1` cadence. | Requires an external Go server process and persistent backing datastore. |
| Clear repo hygiene (`.config-schema.json`, `.fossa.yml`, `.snyk`, `.semgrepignore`). | Network round-trips and tuple sync add latency to hot local checks. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with local `cedar-policy` (`srx-policy`) for org-wide ReBAC checks. | Competes directly with `SpiceDB` and `Ory Keto` in the Zanzibar ecosystem. |
| Standardized telemetry (`telemetry/`) fits OTLP monitoring pipelines. | Misconfigured tuple writes or missing auth middleware expose sensitive graphs. |

* **Strategic takeaway:** Keep local Sharbh policy inside pure-Rust `cedar-policy` (`srx-policy`), and interop with external `OpenFGA` servers strictly for enterprise relationship graphs.

---

## Competitive Positioning and TCO

| Dimension | OpenFGA (`v1.23.1`) | SpiceDB (`v1.58.0`) | Ory Keto (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Zanzibar ReBAC engine | Zanzibar ReBAC database | Zanzibar ReBAC server | Multi-surface Rust ADE |
| Runtime | Go + external DB | Go + external DB | Go + SQL DB | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Offline / air-gap | Self-hosted | Self-hosted | Self-hosted | Full local-first |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; operators fund Go compute, backing databases, TLS/auth gateways, and monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a permissive Zanzibar-inspired engine to model multi-tenant sharing without custom ACL tables.
* **Application developer:** Wants structured authorization models and HTTP/gRPC APIs decoupled from core business logic.
* **Security operator:** Wants schema validation (`.config-schema.json`), telemetry (`telemetry/`), and dependency scanning (`.snyk`, `.fossa.yml`).
* **Switching costs and lock-in:** Moderate to high for large production tuple datasets and custom authorization models; migrating to `SpiceDB` or `Ory Keto` requires tuple and schema translation.

---

## STRIDE Threat Model

| Category | Risk in OpenFGA (`v1.23.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Caller identity forgery on unauthenticated endpoints | Enforce TLS/mTLS and store tokens in `srx-vault` |
| **Tampering** | Unauthorized tuple or model mutations | Restrict write permissions and audit via `srx-policy` |
| **Repudiation** | Missing audit logs for permission checks and writes | Forward structured records to `srx-telemetry` |
| **Information Disclosure** | Tuple enumeration leaks org structure | Scope external queries to minimum object IDs |
| **Denial of Service** | Expensive graph checks exhaust CPU or DB pools | Enforce client timeouts and fail-closed defaults |
| **Elevation of Privilege** | Overbroad relation rules grant unintended access | Keep local agent permissions isolated in `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Misconfigured auth model grants broad access | Critical | Medium | Tenant or repo resource exposure | Model test suite in CI | Roll back model version and audit tuples |
| External OpenFGA service unreachable | High | Medium | Remote ReBAC checks fail | Client timeout and `telemetry/` alert | Fail closed and alert operator |
| Backing datastore saturation | High | Low | Slow authorization checks across services | DB pool and latency metrics | Scale datastore and reduce check fan-out |
| Invalid server config on rollout | Medium | Low | Startup failure during deploy | `.config-schema.json` validation | Revert config and redeploy pinned tag |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SaaS platform teams and enterprises adopting fine-grained Zanzibar-style authorization. |
| **Positioning & Messaging** | Markets "A high-performance and flexible authorization/permission engine built for developers and inspired by Google Zanzibar." |
| **Distribution & Acquisition Channels** | Distributed via `openfga/openfga` (`6,330` stars), `openfga.dev`, GoReleaser binaries, and Docker images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial hosted offerings are `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Developer-friendly OSS adoption drives enterprise ReBAC standardization and managed platform demand. |
| **Ecosystem, Partnerships & Moats** | Strong `Apache-2.0` governance, clear docs, and broad developer familiarity with Zanzibar concepts. |
| **Retention, Expansion & Risks** | Tuple gravity retains teams; `SpiceDB` and `Ory Keto` compete closely on performance and features. |

### Sharbh Counter-GTM Playbook

* **Zero-network local AuthZ:** Keep workspace and agent policy inside pure-Rust `cedar-policy` (`srx-policy`, `ADR-0008`).
* **Clean optional interop:** Connect to external `OpenFGA` servers only when user repositories require shared ReBAC tuples.
* **Vaulted endpoint credentials:** Manage remote OpenFGA tokens strictly inside `srx-vault` and verify boundaries with `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenFGA Effective Today

* Provides an active `Apache-2.0` Zanzibar-inspired authorization engine (`6,330` stars, `v1.23.1`) with `.config-schema.json`, `telemetry/`, and clean Go repo hygiene.

### 2. How Sharbh Outperforms or Uses It

* **Optional ReBAC interop:** Calls external `OpenFGA` endpoints strictly for enterprise relationship checks while keeping `srx-policy` (`cedar-policy`) local (`ADR-0008`).
* **Pure-Rust local latency:** Avoids network hops and external databases for workspace, tool, and agent capability enforcement.
* **Fail-closed verification:** Stores credentials in `srx-vault` and enforces timeout and fail-closed defaults inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a separate Go server process and persistent database for local developer authorization.
* Relying on external authentication proxies to protect core permission endpoints.
* Coupling agent tool sandboxing to remote tuple-graph availability.

---

## Primary Sources

* [openfga/openfga Repository (Apache-2.0)](https://github.com/openfga/openfga)
* [OpenFGA Official Documentation](https://openfga.dev)
* [OpenFGA `v1.23.1` Release Notes](https://github.com/openfga/openfga/releases/tag/v1.23.1)
* [OpenFGA `SECURITY.md`](https://github.com/openfga/openfga/blob/main/SECURITY.md)

---

## Cross-References

* [SpiceDB Dossier](../spicedb/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [Apache Casbin Dossier](../casbin/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
