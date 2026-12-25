# SpiceDB

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [authzed/spicedb](https://github.com/authzed/spicedb) *(`authzed.com/docs`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`, `NOTICE`, `DCO`)
* **Language / Stack:** **Go** Zanzibar-inspired authorization database (`cmd/`, `internal/`, `pkg/`, `proto/`, `e2e/`, `development/`, `docs/`, `mage.go`, `magefiles/`, `buf.yaml`, `buf.gen.yaml`, `buf.lock`, `configuration.sql`, `docker-compose.memdb.yaml`, `docker-compose.mysql.yaml`, `docker-compose.pgbouncer.yaml`, `docker-compose.postgres.yaml`, `docker-compose.spanner.yaml`, `docker-compose.yaml`, `ROADMAP.md`, `SECURITY.md`, `TELEMETRY.md`, `.trivyignore.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SpiceDB** (`authzed/spicedb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `authzed/spicedb` | SPDX `Apache-2.0` | release `v1.58.0` | stars `7,301` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `spicedb` Go binary in `cmd/` running authorization server, migrations, and operational commands. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless authorization database service. |
| **IDE** | Partial | Ships Protobuf contracts (`proto/`, `buf.yaml`) and `.devcontainer/` configuration. |
| **Web** | Partial | Exposes HTTP/gRPC gateway APIs; no bundled web admin console in the core server repo. |
| **Mobile** | None | Server-side database component only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,301` stars, `487` forks, and `108` open issues on `authzed/spicedb` (`main` branch).
* **Build automation:** Uses Mage (`mage.go`, `magefiles/`) and Buf (`buf.yaml`, `buf.gen.yaml`, `buf.lock`) for Protobuf generation.
* **Contribution & governance:** Root ships `DCO`, `CODEOWNERS`, `NOTICE`, `ROADMAP.md`, `TELEMETRY.md`, and `SECURITY.md`.
* **Release cadence:** Latest `v1.58.0` (`2026-12-14`), preceded by `v1.57.2` (`2026-12-14`) and `v1.57.1` (`2026-11-10`).
* **Unverified CLI flags:** Undocumented flags or env vars are `Undisclosed` without inspecting the pinned binary `--help` output.

---

## Core Concepts and Technical Mechanisms

* **Zanzibar-inspired ReBAC database (`internal/`, `pkg/`):** Stores and queries fine-grained relationship data at scale.
* **Server CLI entrypoint (`cmd/`):** Hosts `spicedb` serving, schema/datastore migration, and cluster dispatch configuration.
* **Protobuf API contracts (`proto/`, `buf.yaml`, `buf.gen.yaml`, `buf.lock`):** Defines typed gRPC and generated client interfaces across languages.
* **Multi-backend Docker profiles (`docker-compose.memdb.yaml`, `docker-compose.postgres.yaml`, `docker-compose.mysql.yaml`, `docker-compose.spanner.yaml`):** Validates memory, PostgreSQL, MySQL, and Cloud Spanner datastores.
* **Connection pooling fixture (`docker-compose.pgbouncer.yaml`):** Tests PgBouncer pooling behavior in front of PostgreSQL datastores.
* **SQL configuration template (`configuration.sql`):** Supplies baseline database setup statements for SQL-backed deployments.
* **End-to-end test suite (`e2e/`):** Exercises full server, datastore, and permission query workflows.
* **Mage build tasks (`mage.go`, `magefiles/`):** Orchestrates Go builds, code generation, and test workflows.
* **Telemetry disclosure (`TELEMETRY.md`):** Documents server telemetry behavior and configuration options explicitly.
* **Release packaging (`.goreleaser.yml`, `.goreleaser.nightly.yml`, `.goreleaser.windows.yml`, `Dockerfile.release`):** Publishes Linux, Windows, container, and nightly builds.
* **Security & lint tooling (`.trivyignore.yaml`, `.golangci.yaml`, `.markdownlint.yaml`, `.yamllint`):** Tracks container scan exceptions and repo quality gates.
* **Why Sharbh uses it as Interop:** Sharbh keeps local agent and workspace policy pure Rust via **`cedar-policy`** (`srx-policy`). It calls external `SpiceDB` clusters optionally as an `Interop` gRPC/HTTP target with credentials protected in `srx-vault` (`ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-policy (Cedar Local)"] --> Client["Optional gRPC Client (TLS)"]
    Client --> API["spicedb cmd/ (proto/ API)"]
    API --> Core["internal/ Dispatch and Graph Engine"]
    Core --> Mem["memdb (Dev / Tests)"]
    Core --> PG["PostgreSQL + PgBouncer"]
    Core --> Other["MySQL / Spanner"]
```

---

## Release Notes and Feature Evolution

* **`v1.58.0` (`2026-12-14`, pushed `2026-12-23`, `7,301` stars, `Apache-2.0`):** Latest minor release of the authorization database (`authzed/spicedb`).
* **`v1.57.2` (`2026-12-14`):** Patch release shipped the same day as `v1.58.0` for the prior minor line.
* **`v1.57.1` (`2026-11-10`):** Preceding stable patch release confirming steady monthly delivery.
* **Governance signal:** Maintains public `ROADMAP.md`, `DCO`, and `TELEMETRY.md` files alongside active `main` commits.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and deploy files:** `configuration.sql`, `docker-compose.yaml`, `docker-compose.postgres.yaml`, `docker-compose.pgbouncer.yaml`, `buf.yaml`, `mage.go`, and `.trivyignore.yaml`.
* **Security controls:** Protect gRPC endpoints with TLS and preshared keys or auth gateways, review `TELEMETRY.md`, and store datastore credentials in `srx-vault`.
* **Precedence and defaults:** Detailed per-flag precedence and defaults are `Undisclosed` without inspecting the pinned `v1.58.0` release docs.
* **Keybindings:** None; headless CLI and gRPC/HTTP database server.

---

## Developer Workflow Analysis

1. **Keep local AuthZ in Rust:** Author local agent capability policies in `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Generate typed clients:** Use `proto/` and `buf.yaml` contracts when integrating an external SpiceDB cluster.
3. **Select backing datastore:** Match production SLA requirements against PostgreSQL (with PgBouncer), MySQL, or Spanner profiles.
4. **Verify telemetry posture:** Check `TELEMETRY.md` settings before enabling air-gapped or strict enterprise deployments.
5. **Audit releases:** Track `v1.58.0+` pins, `NOTICE`, and `.trivyignore.yaml` inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,301` stars, `487` forks, and `108` open issues on `authzed/spicedb` (`Apache-2.0`).
* **Permission check P99 latency, cache hit rate, and RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Datastore failover recovery time:** `Unmeasured` across Postgres, MySQL, and Spanner backends.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, `.trivyignore.yaml`, and NVD for current CVEs (no CVEs invented).
* **Preshared key handling:** Weak or shared static API keys grant broad store access across namespaces.
* **Telemetry considerations:** Operators in air-gapped networks must review `TELEMETRY.md` and disable unintended outbound reporting.
* **User pain points:** Running clustered Go dispatch nodes plus SQL backends adds operational overhead for smaller teams.

---

## Architectural Trade-offs and Limitations

* **Multi-datastore Zanzibar rigor vs. infrastructure footprint:** Supporting Postgres, MySQL, and Spanner gives strong enterprise flexibility, but raises deployment complexity.
* **External authorization database vs. embedded Rust policy:** Sharbh keeps SpiceDB strictly outside `srxd` as an `Interop` target while running `cedar-policy` locally.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` license with `DCO` (`7,301` stars, `v1.58.0`). | Requires dedicated database backend and Go service operations. |
| Broad datastore matrix (memdb, Postgres, MySQL, Spanner) and `e2e/` tests. | Multi-component deployment increases latency and ops cost vs. embedded libs. |

| Opportunities | Threats |
| :--- | :--- |
| Complements local `cedar-policy` (`srx-policy`) for distributed ReBAC. | Competes directly with `OpenFGA` and `Ory Keto` for Zanzibar adoption. |
| Clean `proto/` and `buf.yaml` contracts simplify polyglot clients. | Unaudited `.trivyignore.yaml` exceptions or weak keys risk exposure. |

* **Strategic takeaway:** Keep local Sharbh policy inside pure-Rust `cedar-policy` (`srx-policy`), and interop with external `SpiceDB` clusters strictly for scalable enterprise relationship queries.

---

## Competitive Positioning and TCO

| Dimension | SpiceDB (`v1.58.0`) | OpenFGA (`v1.23.1`) | Ory Keto (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` (`DCO`) | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Zanzibar ReBAC database | Zanzibar ReBAC engine | Zanzibar ReBAC server | Multi-surface Rust ADE |
| Runtime | Go + multi-DB backends | Go + external DB | Go + SQL DB | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Offline / air-gap | Self-hosted | Self-hosted | Self-hosted | Full local-first |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Go compute, PostgreSQL/MySQL/Spanner storage, PgBouncer pooling, and monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants a horizontally scalable Zanzibar-style authorization database across Postgres, MySQL, or Spanner.
* **Backend developer:** Wants strongly typed gRPC clients generated from `proto/` via `buf.yaml`.
* **Security operator:** Wants explicit `TELEMETRY.md`, `DCO` provenance, and container vulnerability tracking (`.trivyignore.yaml`).
* **Switching costs and lock-in:** Moderate to high for production schemas and relationship data; moving to `OpenFGA` or `Ory Keto` requires model and tuple conversion.

---

## STRIDE Threat Model

| Category | Risk in SpiceDB (`v1.58.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Reused or weak client auth tokens | Require TLS and store keys in `srx-vault` |
| **Tampering** | Unauthorized schema or relationship writes | Enforce separate read/write credentials via `srx-policy` |
| **Repudiation** | Missing audit history on access changes | Export audit records to `srx-telemetry` |
| **Information Disclosure** | Unintended outbound telemetry or tuple leaks | Audit `TELEMETRY.md` flags and scope queries |
| **Denial of Service** | Unbounded graph queries saturate SQL pool | Apply client timeouts and PgBouncer limits |
| **Elevation of Privilege** | Overbroad schema grants cross-tenant rights | Keep local agent permissions isolated in `cedar-policy` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Datastore connection exhaustion | High | Medium | Permission checks stall across services | Pool and latency alerts | Tune PgBouncer limits and fail closed |
| Broken schema rollout | Critical | Medium | False allow or deny decisions | `e2e/` schema checks in CI | Revert schema revision and verify tests |
| Unintended outbound telemetry | Low | Low | Air-gap policy violation | Egress firewall logs | Disable telemetry per `TELEMETRY.md` |
| Static API key leak | Critical | Low | Full read/write access to store | Secret scanning in `srx-verify` | Rotate key inside `srx-vault` immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises and SaaS platforms needing distributed, consistent Zanzibar-style authorization databases. |
| **Positioning & Messaging** | Markets "Open Source, Google Zanzibar-inspired database for scalably storing and querying fine-grained authorization data." |
| **Distribution & Acquisition Channels** | Distributed via `authzed/spicedb` (`7,301` stars), `authzed.com/docs`, GoReleaser, and Docker images. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); commercial AuthZed Cloud pricing is `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Production OSS adoption across Postgres/Spanner stacks drives demand for managed enterprise offerings. |
| **Ecosystem, Partnerships & Moats** | DCO-aligned `Apache-2.0` governance, Buf/Protobuf APIs, and multi-database support. |
| **Retention, Expansion & Risks** | Deep schema and datastore integration retains orgs; `OpenFGA` and `Ory Keto` compete tightly. |

### Sharbh Counter-GTM Playbook

* **Embedded local policy:** Keep developer and agent authorization zero-network inside `srx-policy` (`cedar-policy`, `ADR-0008`).
* **Strict interop boundary:** Integrate external `SpiceDB` clusters only when organizations maintain shared authorization databases.
* **Vaulted creds and checks:** Store remote keys in `srx-vault` and verify TLS and telemetry settings via `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SpiceDB Effective Today

* Ships an active `Apache-2.0` + `DCO` Zanzibar-inspired database (`7,301` stars, `v1.58.0`) with `proto/` contracts, multi-DB Docker fixtures, and explicit `TELEMETRY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Optional ReBAC interop:** Queries external `SpiceDB` clusters for org-wide permissions while keeping local policy inside pure-Rust `cedar-policy` (`srx-policy`, `ADR-0008`).
* **Zero local DB overhead:** Evaluates local agent and workspace rules without Postgres, MySQL, or Spanner dependencies.
* **Fail-closed hygiene:** Keeps keys inside `srx-vault` and checks network/telemetry boundaries inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring a dedicated Go cluster and SQL database for local workspace authorization.
* Relying on static shared keys without vaulted rotation workflows.
* Accepting remote network dependency for fail-closed sandbox enforcement.

---

## Primary Sources

* [authzed/spicedb Repository (Apache-2.0)](https://github.com/authzed/spicedb)
* [AuthZed / SpiceDB Documentation](https://authzed.com/docs)
* [SpiceDB `v1.58.0` Release Notes](https://github.com/authzed/spicedb/releases/tag/v1.58.0)
* [SpiceDB `SECURITY.md`](https://github.com/authzed/spicedb/blob/main/SECURITY.md)
* [SpiceDB `TELEMETRY.md`](https://github.com/authzed/spicedb/blob/main/TELEMETRY.md)

---

## Cross-References

* [OpenFGA Dossier](../openfga/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [Apache Casbin Dossier](../casbin/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
