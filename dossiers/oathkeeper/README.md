# Ory Oathkeeper

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ory/oathkeeper](https://github.com/ory/oathkeeper) *(`ory.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** Identity & Access Proxy / Decision API (`cmd/`, `api/`, `pipeline/`, `proxy/`, `rule/`, `credentials/`, `driver/`, `middleware/`, `metrics/`, `helper/`, `internal/`, `oryx/`, `spec/`, `test/`, `contrib/`, `docs/`, `scripts/`, `x/`, `doc_swagger.go`, `openapitools.json`, `docker-compose.yml`, `.schema/`, `.schemas/`, `.nancy-ignore`, `SECURITY.md`, `UPGRADE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ory Oathkeeper** (`ory/oathkeeper`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ory/oathkeeper` | SPDX `Apache-2.0` | release `v26.2.0` | stars `3,617` | pushed `2026-07-27` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `oathkeeper` Go binary built from `cmd/` and `main.go` running proxy and decision API modes. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless HTTP(S) proxy and access-decision API server. |
| **IDE** | Partial | Ships JSON schemas (`.schema/`, `.schemas/`) and OpenAPI specs (`spec/`, `doc_swagger.go`). |
| **Web** | None | Pure API/proxy server without a bundled web admin console. |
| **Mobile** | None | Server-side gateway component only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,617` stars, `422` forks, and `72` open issues on `ory/oathkeeper` (`master` branch).
* **CalVer transition:** Latest `v26.2.0` (`2026-03-20`), preceded by `v25.4.0` (`2025-11-07`) and `v0.40.9` (`2025-01-30`).
* **Dependency & schema files:** Root ships `.nancy-ignore`, `.reference-ignore`, `.schema/`, `.schemas/`, `openapitools.json`, and `UPGRADE.md`.
* **Completes the Ory `Apache-2.0` suite:** Pairs with `Ory Hydra`, `Ory Kratos`, and `Ory Keto` as the BeyondCorp-style HTTP access proxy.

---

## Core Concepts and Technical Mechanisms

* **Request pipeline engine (`pipeline/`):** Evaluates authenticators, authorizers, mutators, and error handlers in ordered stages per request.
* **Reverse proxy mode (`proxy/`):** Terminates incoming HTTP(S) requests, enforces rules, mutates headers, and forwards upstream traffic.
* **Access control decision API (`api/`):** Answers external proxy authorization checks (compatible with ingress/gateway integrations).
* **Rule catalog (`rule/`, `.schema/`, `.schemas/`):** Loads and validates JSON/YAML access rules defining upstream matches and pipelines.
* **Credential resolution (`credentials/`):** Fetches and caches JWKS and cryptographic signing materials for token validation and mutation.
* **Driver and config wiring (`driver/`, `internal/`):** Connects configuration, logging, rule repositories, and telemetry cleanly.
* **Middleware and metrics (`middleware/`, `metrics/`):** Exports operational latency and decision outcome telemetry.
* **Ory shared helpers (`oryx/`, `helper/`, `x/`):** Reuses common Ory HTTP, tracing, and validation utilities.
* **API documentation (`spec/`, `doc_swagger.go`, `openapitools.json`):** Publishes machine-readable REST/Swagger specifications.
* **Docker and test fixtures (`docker-compose.yml`, `test/`, `contrib/`):** Supports local integration tests and rule validation.
* **Why Sharbh uses it as Interop:** Sharbh evaluates local agent and workspace policy pure Rust via **`cedar-policy`** (`srx-policy`). It interops optionally with external **`Apache-2.0`** `Ory Oathkeeper` gateways for HTTP(S) edge authentication and mutation (`ADR-0008`).

```mermaid
flowchart LR
    Client["External HTTP Caller"] --> Proxy["proxy/ or api/ Decision Endpoint"]
    Proxy --> Rule["rule/ Match (.schemas/)"]
    Rule --> Pipe["pipeline/ Stages"]
    Pipe --> AuthN["Authenticators + credentials/"]
    AuthN --> AuthZ["Authorizers (Hydra / Keto / Cedar)"]
    AuthZ --> Mut["Mutators (Headers / Tokens)"]
    Mut --> Up["Upstream Service"]
```

---

## Release Notes and Feature Evolution

* **`v26.2.0` (`2026-03-20`, pushed `2026-07-27`, `3,617` stars, `Apache-2.0`):** Latest CalVer release of the BeyondCorp-style IAP and decision API.
* **Preceding tags:** `v25.4.0` (`2025-11-07`) and `v0.40.9` (`2025-01-30`) track the migration from `0.40.x` to CalVer.
* **Mature low-churn cadence:** Only `72` open issues and steady suite-aligned releases with `Hydra`, `Kratos`, and `Keto`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `.schema/`, `.schemas/`, `rule/`, `docker-compose.yml`, `openapitools.json`, `go.mod`, and `.nancy-ignore`.
* **Security controls:** Validate every access rule against `.schemas/`, default unmatched routes to deny, rotate mutator JWKS keys inside `srx-vault`, and strip untrusted inbound identity headers.
* **Keybindings:** None; headless CLI proxy and decision API server.

---

## Developer Workflow Analysis

1. **Keep local AuthZ in Rust:** Author local agent capability rules with `cedar-policy` inside `srx-policy` (`ADR-0008`).
2. **Validate rule schemas:** Check external Oathkeeper access rules against `.schemas/` in CI before rollout.
3. **Strip spoofed headers:** Configure `mutators` to overwrite identity headers strictly after authenticator validation.
4. **Pair with Ory `Apache-2.0` suite:** Connect `Oathkeeper` to `Ory Hydra`, `Ory Kratos`, and `Ory Keto` when enterprise stacks run full Ory gateways.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,617` stars, `422` forks, and `72` open issues on `ory/oathkeeper` (`Apache-2.0`).
* **Proxy overhead, P99 decision latency, and RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Upstream load tests:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, `.nancy-ignore`, and NVD for current CVEs (no CVEs invented).
* **Header-spoofing risk:** If upstream services remain directly reachable bypassing `proxy/`, attackers can forge mutated identity headers.
* **Rule matching pitfalls:** Overbroad URL regex rules or missing default-deny handling expose unintended routes.
* **User pain points:** Separate proxy ops alongside ingress controllers, `0.40 -> v26` CalVer migration steps, and slower recent commit activity (`pushed 2026-07-27`).

---

## Architectural Trade-offs and Limitations

* **Modular `Apache-2.0` HTTP pipeline vs. extra gateway hop:** Clean authenticator/authorizer/mutator stages decouple auth from apps, yet add an extra network hop and rule-sync operations.
* **External Go proxy vs. local Rust policy:** Sharbh keeps Oathkeeper strictly outside `srxd` as an `Interop` target while running `cedar-policy` locally.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** BeyondCorp-style IAP (`3,617` stars, `v26.2.0`). | Extra HTTP gateway hop and rule-schema maintenance overhead. |
| Clean `pipeline/`, `rule/`, `.schemas/`, and full Ory suite synergy. | Slower recent push cadence (`2026-07-27`) vs. `Hydra`/`Kratos`/`Keto`. |

| Opportunities | Threats |
| :--- | :--- |
| Completes the 4-part `Apache-2.0` Ory suite (`Hydra`/`Kratos`/`Keto`/`Oathkeeper`). | Envoy `ext_authz` and modern API gateways overlap heavily. |
| Structured `.schemas/` contracts simplify CI rule verification. | Direct-to-upstream bypass breaks header-mutation trust models. |

* **Strategic takeaway:** Keep local Sharbh policy inside pure-Rust `cedar-policy` (`srx-policy`), and interop with **`Apache-2.0`** `Ory Oathkeeper` strictly for external HTTP(S) zero-trust edge gateways.

---

## Competitive Positioning and TCO

| Dimension | Ory Oathkeeper (`v26.2.0`) | Ory Keto (`v26.2.0`) | HashiCorp Boundary (`v0.21.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`BSL-1.1`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Primary focus | HTTP IAP / Decision API | Zanzibar ReBAC AuthZ | Dynamic infra broker | Multi-surface Rust ADE |
| Runtime | Go HTTP proxy/API | Go + SQL DB | Go controller/worker | Pure Rust (`cedar-policy`) |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` BSL / paid | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund Go proxy pods, rule config distribution, TLS termination, and monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Gateway engineer:** Wants a configurable BeyondCorp HTTP proxy decoupling authentication and authorization from backend services.
* **Backend developer:** Wants clean mutated identity headers and `api/` decision endpoints without embedding auth SDKs in every service.
* **Security operator:** Wants schema-validated access rules (`.schemas/`), `SECURITY.md`, and fail-closed default deny.
* **Switching costs and lock-in:** Low to moderate — JSON/YAML rule catalogs and standard `api/` decision interfaces translate cleanly to Envoy `ext_authz` if needed.

---

## STRIDE Threat Model

| Category | Risk in Ory Oathkeeper (`v26.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Direct upstream calls bypass `proxy/` headers | Firewall upstreams strictly to proxy CIDR/mTLS |
| **Tampering** | Unauthorized edits to `rule/` catalogs | Sign rule commits in Git and check `.schemas/` |
| **Repudiation** | Missing decision audit logs | Export `metrics/` and access logs to `srx-telemetry` |
| **Information Disclosure** | Exposed `credentials/` JWKS private keys | Store private signing keys strictly in `srx-vault` |
| **Denial of Service** | Slow external authorizer blocks `pipeline/` | Enforce strict upstream timeouts and fail-closed |
| **Elevation of Privilege** | Regex rule mismatch grants unauthenticated path | Default unmatched routes to deny; test in `srx-verify` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Upstream bypass of `proxy/` | Critical | Medium | Spoofed identity header trust | Network policy audit | Lock upstream firewall strictly to proxy |
| Overbroad URL match rule | Critical | Medium | Unintended unauthenticated access | `.schemas/` + rule CI tests | Revert rule commit and reload catalog |
| External JWKS fetch failure | High | Low | Valid tokens rejected | `metrics/` error alert | Serve valid cached keys within TTL |
| Stale rule file rollout | Medium | Low | Policy mismatch across pods | Config checksum check | Re-sync rule volume and restart pods |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native teams building BeyondCorp-style HTTP edge authorization alongside Ory services. |
| **Positioning & Messaging** | Markets "A cloud native Identity & Access Proxy / API (IAP) and Access Control Decision API... Inspired by the BeyondCorp / Zero Trust white paper." |
| **Distribution & Acquisition Channels** | Distributed via `ory/oathkeeper` (`3,617` stars), `ory.com`, Docker, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Ory Network commercial pricing is `Undisclosed` from the repo alone. |
| **Sales Motion & Adoption Loop** | Complements `Hydra`, `Kratos`, and `Keto` to drive full-suite adoption and managed cloud demand. |
| **Ecosystem, Partnerships & Moats** | Clean `Apache-2.0` licensing, modular `pipeline/`, and tight Ory ecosystem integration. |
| **Retention, Expansion & Risks** | Rule catalogs retain teams; Envoy `ext_authz` gateways and slower push cadence compete. |

### Sharbh Counter-GTM Playbook

* **Embedded local policy:** Keep developer and agent authorization zero-network inside `srx-policy` (`cedar-policy`, `ADR-0008`).
* **Permissive suite alignment:** Interop cleanly with all four `Apache-2.0` Ory components (`Hydra`, `Kratos`, `Keto`, `Oathkeeper`) when orgs deploy them.
* **Vaulted signing hygiene:** Store mutator keys inside `srx-vault` and audit rule boundaries via `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ory Oathkeeper Effective Today

* Provides a lean **`Apache-2.0`** BeyondCorp-style HTTP access proxy and decision API (`3,617` stars, `v26.2.0`) with `pipeline/`, `rule/`, `.schemas/`, and Ory suite alignment.

### 2. How Sharbh Outperforms or Uses It

* **Optional HTTP gateway interop:** Connects external HTTP edge workloads to `Ory Oathkeeper` strictly as an `Interop` target (`ADR-0008`).
* **Pure-Rust local AuthZ:** Runs fail-closed local capability policy inside `srx-policy` (`cedar-policy`) with zero proxy hop.
* **Boundary verification:** Checks rule schemas and upstream firewalling inside `srx-verify`, storing keys in `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying solely on trusted mutable HTTP headers without strict mTLS/firewall isolation.
* Adding an extra Go reverse-proxy hop for local developer workspace policy checks.
* Accepting permissive regex default-allow rules when routes fail to match explicitly.

---

## Primary Sources

* [ory/oathkeeper Repository (Apache-2.0)](https://github.com/ory/oathkeeper)
* [Ory Official Site](https://www.ory.com/)
* [Ory Oathkeeper `v26.2.0` Release Notes](https://github.com/ory/oathkeeper/releases/tag/v26.2.0)
* [Ory Oathkeeper `SECURITY.md`](https://github.com/ory/oathkeeper/blob/master/SECURITY.md)

---

## Cross-References

* [Ory Hydra Dossier](../hydra/README.md)
* [Ory Kratos Dossier](../kratos/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [HashiCorp Boundary Dossier](../boundary/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
