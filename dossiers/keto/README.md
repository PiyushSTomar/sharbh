# Ory Keto

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ory/keto](https://github.com/ory/keto) *(`ory.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** Zanzibar-style ReBAC permission server (`cmd/`, `ketoapi/`, `ketoctx/`, `ketodriver/`, `internal/`, `proto/`, `schema/`, `config/`, `contrib/`, `docs/`, `scripts/`, `spec/`, `.fuzzer/`, `go.mod`, `go.sum`, `buf.yaml`, `buf.lock`, `.grype.yaml`, `SECURITY.md`, `UPGRADE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ory Keto** (`ory/keto`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ory/keto` | SPDX `Apache-2.0` | release `v26.2.0` | stars `5,431` | pushed `2026-12-24` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `keto` Go binary serving Read/Write gRPC/REST APIs, relation-tuple CLI, and migrations. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless cloud-native permission server. |
| **IDE** | Partial | Ships Protobuf (`proto/`), JSON Schema (`schema/`), and OpenAPI specs (`spec/`). |
| **Web** | None | Pure API-first server without a bundled web admin console. |
| **Mobile** | None | Server-side authorization component only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,431` stars, `400` forks, and `51` open issues on `ory/keto`.
* **Read vs. Write API split:** Separates Read (`4466`) from Write (`4467`) endpoints; **never** expose Write (`4467`) to untrusted callers or read-only agents.
* **Fuzzing & scanning:** Root ships `.fuzzer/`, `.grype.yml`, `.reference-ignore`, and `.golangci.yml`.
* **Release cadence:** Latest `v26.2.0` (`2026-03-20`), pushed `2026-12-24`, preceded by `v25.4.0` (`2025-11-07`) and `v0.14.0` (`2025-03-06`).

---

## Core Concepts and Technical Mechanisms

* **Zanzibar ReBAC engine (`internal/`, `ketoapi/`):** Evaluates recursive relation-tuple graphs (ACL, RBAC, ReBAC) over gRPC and REST APIs.
* **Read vs. Write port isolation (`cmd/`):** Serves permission checks on Read (`4466`) while gating tuple mutations on Write (`4467`).
* **Context & driver layer (`ketoctx/`, `ketodriver/`):** Wires configuration, telemetry, SQL persistence, and graph-traversal limits cleanly.
* **Namespace schema (`schema/`, `config/`):** Declares typed relation namespaces and rewrite rules using Ory Permission Language (OPL).
* **Protobuf & Buf contracts (`proto/`, `buf.yaml`, `buf.lock`, `buf.gen.yaml`):** Generates strongly typed gRPC clients across multiple languages.
* **Fuzzing harness (`.fuzzer/`):** Tests relation-tuple parsing and recursive check evaluation against malformed inputs.
* **Vulnerability scanning (`.grype.yml`, `.nancy-ignore`, `SECURITY.md`):** Tracks Go dependency vulnerabilities and disclosure guidance.
* **Docker Compose profiles (`docker-compose.yml`, `docker-compose-postgres.yml`, `docker-compose-mysql.yml`, `docker-compose-tracing.yml`):** Supports local PostgreSQL, MySQL, and OTel tracing setups.
* **OpenAPI & Swagger (`spec/`, `doc_swagger.go`, `openapitools.json`):** Publishes machine-readable REST API contracts.
* **Upgrade & bench notes (`UPGRADE.md`, `benchtest.new.txt`, `contrib/`, `docs/`):** Tracks migrations (`v0.14 -> v25.4 -> v26.2`) and check latency tests.
* **Why Sharbh uses it as Interop:** Sharbh keeps local authorization pure-Rust via **`cedar-policy`** (`srx-policy`); it calls external Ory Keto ReBAC clusters optionally as an `Interop` gRPC/REST server, strictly separating Read (`4466`) from Write (`4467`) APIs and protecting DB/TLS creds inside `srx-vault` (`ADR-0008`).

```mermaid
flowchart LR
    Agent["Sharbh / srx-policy (Cedar Local)"] --> Read["Keto Read API :4466 (Checks)"]
    Admin["Trusted IAM Service"] --> Write["Keto Write API :4467 (Private)"]
    Read --> Engine["internal/ Zanzibar Check Engine"]
    Write --> Engine
    Engine --> DB["PostgreSQL / MySQL Tuples"]
```

---

## Release Notes and Feature Evolution

* **`v26.2.0` (`2026-03-20`, pushed `2026-12-24`, `5,431` stars, `Apache-2.0`):** Latest CalVer release of the Zanzibar-style permission server.
* **Preceding tags:** `v25.4.0` (`2025-11-07`) and `v0.14.0` (`2025-03-06`) track the transition from `0.x` to CalVer.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config & deploy files:** `config/`, `schema/`, `docker-compose.yml`, `buf.yaml`, `go.mod`, and `.grype.yml`.
* **Security controls:** Strictly firewall Write API (`4467`) from read-only clients, set max graph-expansion depth limits, enable TLS, and store SQL creds in `srx-vault`.
* **Keybindings:** None; headless CLI and gRPC/REST API server.

---

## Developer Workflow Analysis

1. **Keep local AuthZ in Rust:** Author local agent capability rules with `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Isolate Keto Write API:** Firewall port `4467` strictly to trusted admin/control services.
3. **Query checks read-only:** Call Read API (`4466`) over TLS with bounded graph-check depth and timeouts.
4. **Verify version & scan pins:** Check `.grype.yml` and `v26.2.0+` pins inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,431` stars, `400` forks, and `51` open issues on `ory/keto` (`Apache-2.0`).
* **Graph check P99 latency and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, `.grype.yml`, and NVD for current CVEs (no CVEs invented).
* **Write API (`4467`) exposure:** Keto ships without built-in end-user authentication on Write (`4467`); exposing it publicly allows arbitrary admin tuple injection.
* **Recursive graph DoS:** Deep or cyclic relation tuples spike CPU/DB load during expansion unless depth limits are enforced.
* **User pain points:** Separate API gateway/auth required in front of ports `4466`/`4467`, `0.x -> v26` CalVer migration steps, and external SQL database ops.

---

## Architectural Trade-offs and Limitations

* **Scalable `Apache-2.0` Zanzibar ReBAC vs. external DB & no built-in AuthN:** Clean graph permissions complement `Hydra`/`Kratos`, yet demand a network/auth proxy plus SQL cluster ops.
* **External permission server:** Sharbh keeps Keto strictly outside `srxd` as an `Interop` target while running `cedar-policy` locally.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` Zanzibar ReBAC engine (`5,431` stars, `v26.2.0`). | No built-in authentication on Read (`4466`) or Write (`4467`) ports. |
| Clean `.fuzzer/`, `.grype.yml`, `buf.yaml`, and low `51` open issues. | Requires external SQL DB, auth proxy, and careful recursion-depth caps. |

| Opportunities | Threats |
| :--- | :--- |
| Complements local `cedar-policy` (`srx-policy`) for org-wide ReBAC checks. | Alternatives (`OpenFGA`, `SpiceDB`) compete directly in Zanzibar ReBAC. |
| Pure `Apache-2.0` modular fit with `Ory Hydra` and `Ory Kratos`. | Exposed Write API (`4467`) creates immediate full privilege escalation. |

* **Strategic takeaway:** Keep local Sharbh policy inside pure-Rust `cedar-policy` (`srx-policy`), calling external Ory Keto strictly read-only on `4466` with `4467` strictly firewalled.

---

## Competitive Positioning and TCO

| Dimension | Ory Keto (`v26.2.0`) | Ory Hydra (`v26.2.0`) | Ory Kratos (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Zanzibar ReBAC AuthZ | OAuth 2.1 / OIDC provider | Headless AuthN & passkeys | Multi-surface Rust ADE |
| Runtime | Go + SQL DB | Go + SQL DB | Go + SQL DB | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund HA Go nodes, PostgreSQL/MySQL databases, TLS/auth reverse proxies, or Ory Network subscriptions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Authorization engineer:** Wants Zanzibar-style relationship checks (ACL/RBAC/ReBAC) decoupled from app databases.
* **Backend developer:** Wants fast typed gRPC permission checks generated from `proto/`.
* **Security operator:** Wants Read (`4466`) vs. Write (`4467`) isolation, depth limits, and authenticated proxies.
* **Switching costs and lock-in:** Moderate for relation-tuple models and OPL namespace schemas; `proto/` contracts keep client calls structured.

---

## STRIDE Threat Model

| Category | Risk in Ory Keto (`v26.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Unauthenticated `4466`/`4467` ports | Front with mTLS/auth proxy; creds in `srx-vault` |
| **Tampering** | Unauthorized tuple writes on `4467` | Firewall `4467` strictly from agents/public |
| **Repudiation** | Unaudited relation-tuple mutations | Audit external AuthZ edits in `srx-telemetry` |
| **Information Disclosure** | Relation enumeration via Read API (`4466`) | Gate Read API strictly per calling service |
| **Denial of Service** | Cyclic/deep relation expansion queries | Enforce max check depth and timeouts |
| **Elevation of Privilege** | Overbroad Write API (`4467`) grants admin | Enforce fail-closed `srx-policy` separation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Write API (`4467`) | Critical | Medium | Full AuthZ privilege takeover | Network port scan | Firewall `4467`; audit/revert tuples |
| Recursive graph-check DoS | High | Medium | Check latency spike / outage | Query depth/latency alert | Lower max depth + tune DB indexes |
| Stale namespace schema rollout | Medium | Medium | False deny/allow results | `schema/` CI check | Roll back schema + verify test matrix |
| SQL DB outage behind Keto | High | Low | All permission checks fail closed | DB health alert | Fail over replica and verify consistency |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platforms implementing multi-tenant Zanzibar ReBAC permissions. |
| **Positioning & Messaging** | Markets "The most scalable and customizable permission server on the market" (`ory.com`). |
| **Distribution & Acquisition Channels** | Distributed via `ory/keto` (`5,431` stars), Docker, Helm, and Ory Network SaaS. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Ory Network commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Modular `Apache-2.0` pairing with `Hydra`/`Kratos` draws orgs into managed Ory Network. |
| **Ecosystem, Partnerships & Moats** | Full Ory suite synergy, clean Go codebase, and strong Zanzibar brand recognition. |
| **Retention, Expansion & Risks** | Deep tuple schemas retain teams; `OpenFGA` and `SpiceDB` compete heavily. |

### Sharbh Counter-GTM Playbook

* **Embedded pure-Rust AuthZ:** Keep local capability evaluation instant and zero-network via `cedar-policy` inside `srx-policy` (`ADR-0008`).
* **Zero unauth write ports:** Verify `4467` Write API isolation automatically inside `srx-verify`.
* **Vaulted DB creds:** Keep external Keto SQL credentials inside `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ory Keto Effective Today

* Offers a clean `Apache-2.0` Zanzibar ReBAC permission server (`5,431` stars, `v26.2.0`) with Read/Write port separation, `.fuzzer/`, and `proto/` contracts.

### 2. How Sharbh Outperforms or Uses It

* **Optional ReBAC interop:** Calls external Keto Read (`4466`) APIs strictly when orgs require remote Zanzibar checks, keeping Write (`4467`) firewalled (`srx-policy`, `ADR-0008`).
* **Local Cedar engine:** Runs fast fail-closed local policy natively in pure Rust (`cedar-policy`).
* **Boundary auditing:** Verifies port isolation and max depth limits inside `srx-verify`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping unauthenticated Write APIs (`4467`) that depend entirely on external firewalls.
* Requiring network round-trips and SQL databases for local developer policy checks.
* Allowing unbounded recursive graph checks without hard depth ceilings.

---

## Primary Sources

* [ory/keto Repository (Apache-2.0)](https://github.com/ory/keto)
* [Ory Official Site](https://www.ory.com/)
* [Ory Keto `v26.2.0` Release Notes](https://github.com/ory/keto/releases/tag/v26.2.0)
* [Ory Keto `SECURITY.md`](https://github.com/ory/keto/blob/master/SECURITY.md)

---

## Cross-References

* [Ory Hydra Dossier](../hydra/README.md)
* [Ory Kratos Dossier](../kratos/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
