# Ory Hydra

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ory/hydra](https://github.com/ory/hydra) *(`ory.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** OpenID Connect and OAuth 2.1 provider (`cmd/`, `oauth2/`, `fosite/`, `fositex/`, `consent/`, `flow/`, `jwk/`, `aead/`, `hsm/`, `persistence/`, `driver/`, `client/`, `health/`, `spec/`, `test/`, `go.mod`, `go.sum`, `.grype.yml`, `SECURITY.md`, `UPGRADE.md`, `quickstart-hsm.yml`, `quickstart-jwt.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ory Hydra** (`ory/hydra`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ory/hydra` | SPDX `Apache-2.0` | release `v26.2.0` | stars `17,740` | pushed `2026-07-29` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `hydra` Go binary serving Public/Admin APIs, migrations, and client/JWK management. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless API-first OAuth 2.1 / OIDC server. |
| **IDE** | Partial | Ships OpenAPI specs (`spec/`) and generated client SDK definitions (`client/`). |
| **Web** | None | Delegates login/consent UIs cleanly to external apps (`consent/`, `flow/`). |
| **Mobile** | Partial | Supports native mobile OAuth 2.1 Authorization Code + PKCE flows externally. |
| **Tablet** | None | No operator UI. |
| **TV** | Partial | Supports device authorization grant workflows for headless displays. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `17,740` stars, `1,640` forks, and `45` open issues on `ory/hydra`.
* **Admin API separation:** Hydra separates Public (`4444`) and Admin (`4445`) HTTP ports; **never** expose Admin (`4445`) publicly.
* **HSM & JWK support:** Ships `hsm/`, `jwk/`, `aead/`, and `quickstart-hsm.yml` for hardware-backed signing keys.
* **Release cadence:** Latest `v26.2.0` (`2026-03-20`), preceded by `v25.4.0` (`2025-11-07`) and `v2.3.0` (`2025-01-17`).

---

## Core Concepts and Technical Mechanisms

* **OAuth 2.1 & OIDC core (`oauth2/`, `fosite/`, `fositex/`):** Implements OpenID Certified authorization codes, PKCE (`S256`), refresh rotation, and token introspection in Go.
* **Headless login & consent (`consent/`, `flow/`):** Separates cryptographic token issuance from application-owned login and consent screens.
* **Signing keys & crypto (`jwk/`, `aead/`, `hsm/`):** Manages JWK rotation, AEAD secret encryption, and optional PKCS#11 HSM backing.
* **Persistence & drivers (`persistence/`, `driver/`):** Supports PostgreSQL, CockroachDB, MySQL, and SQLite via quickstart profiles (`quickstart-cockroach.yml`, `quickstart-postgres.yml`).
* **Public vs. Admin API split (`cmd/`):** Isolates unauthenticated OAuth flows (`4444`) from privileged client/token creation APIs (`4445`).
* **Health & telemetry (`health/`, `quickstart-prometheus.yml`, `quickstart-tracing.yml`):** Exports readiness probes, Prometheus metrics, and distributed traces.
* **Vulnerability scanning (`.grype.yml`, `.nancy-ignore`, `SECURITY.md`):** Embeds Go dependency scanning and disclosure contacts inside the repo.
* **OpenAPI spec & clients (`spec/`, `client/`, `openapitools.json`):** Generates typed multi-language REST clients cleanly.
* **Test suites (`test/`, `cypress/`, `cypress.json`):** Verifies end-to-end OAuth2/OIDC conformance flows and browser redirects.
* **Upgrade & CLI guides (`UPGRADE.md`, `.orycli.yml`, `install.sh`):** Documents CalVer migration steps (`v2.3 -> v25.4 -> v26.2`).
* **Why Sharbh uses it as Interop:** Sharbh never embeds an OAuth2/OIDC server inside `srxd`; it connects externally as an `Interop` OpenID Certified provider requiring PKCE (`S256`), isolated Admin API (`4445`), and client secrets/JWKs stored inside `srx-vault` or HSM (`hsm/`, `srx-policy`, `ADR-0008`).

```mermaid
flowchart LR
    App["Sharbh / External Client (PKCE S256)"] --> Pub["Hydra Public API :4444"]
    Consent["External Login / Consent App"] --> Adm["Hydra Admin API :4445 (Private)"]
    Pub --> Fosite["oauth2 + fosite (Go)"]
    Adm --> Fosite
    Vault["srx-vault / HSM JWKs"] --> Fosite
```

---

## Release Notes and Feature Evolution

* **`v26.2.0` (`2026-03-20`, pushed `2026-07-29`, `17,740` stars, `Apache-2.0`):** Latest CalVer release of the OpenID Certified OAuth 2.1 / OIDC server.
* **Preceding tags:** `v25.4.0` (`2025-11-07`) and `v2.3.0` (`2025-01-17`) reflect the shift from SemVer `2.x` to CalVer releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config & quickstart files:** `quickstart.yml`, `quickstart-hsm.yml`, `quickstart-jwt.yml`, `quickstart-cors.yml`, `go.mod`, and `.grype.yml`.
* **Security controls:** Bind Admin API (`4445`) exclusively to loopback/private mTLS, enforce PKCE (`S256`), rotate `jwk/` and `aead/` secrets, and use `srx-vault`.
* **Keybindings:** None; headless CLI and HTTP API server.

---

## Developer Workflow Analysis

1. **Isolate Admin API:** Firewall port `4445` so only trusted login/consent and admin services reach it.
2. **Enforce PKCE & OAuth 2.1:** Require `S256` PKCE, exact `redirect_uri` matches, and rotating refresh tokens.
3. **Protect keys & secrets:** Store system secrets, client credentials, and JWKs inside `srx-vault` or PKCS#11 HSM (`hsm/`).
4. **Consume via Sharbh:** Authenticate external SaaS/API connectors through Hydra using `srx-vault` without embedding Go servers in `srxd` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `17,740` stars, `1,640` forks, and `45` open issues on `ory/hydra` (`Apache-2.0`).
* **Token issuance throughput and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, `.grype.yml`, and NVD for current CVEs (no CVEs invented).
* **Admin API exposure risk:** Placing port `4445` behind public ingress lets attackers mint arbitrary OAuth2 clients, tokens, and skip consent flows.
* **System-secret rotation:** Losing or leaking the `SECRETS_SYSTEM` AEAD key breaks token/JWK decryption or compromises stored keys.
* **User pain points:** Separate login/consent app required (headless design), `v2.x -> v25/v26` CalVer migration planning, and slower patch activity after `2026-07`.

---

## Architectural Trade-offs and Limitations

* **Clean headless OAuth 2.1 / OIDC vs. bring-your-own UI:** Decoupling `fosite/` token issuance from user databases fits any stack under `Apache-2.0`, yet requires teams to build/pair `Ory Kratos` or a custom consent app.
* **External identity target:** Sharbh keeps Hydra strictly outside `srxd` as an `Interop` provider.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| OpenID Certified `Apache-2.0` Go server (`17,740` stars, `v26.2.0`). | Requires separate login/consent app (no built-in user DB or UI). |
| Clean Public/Admin port split, `hsm/` backing, and compact `45` open issues. | Exposed Admin API (`4445`) causes instant full auth compromise. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `Ory Kratos` and `Ory Keto` for modular `Apache-2.0` IAM. | All-in-one servers (`Keycloak`, `Authentik`) simplify smaller deployments. |
| Supports device-code and PKCE flows for multi-surface clients cleanly. | Fewer late-`2026` pushes (`2026-07-29`) warrant monitoring maintenance pace. |

* **Strategic takeaway:** Use Ory Hydra as an external `Apache-2.0` `Interop` OAuth 2.1/OIDC server with Admin (`4445`) isolated, PKCE (`S256`) enforced, and keys backed by `srx-vault`/HSM.

---

## Competitive Positioning and TCO

| Dimension | Ory Hydra (`v26.2.0`) | Ory Kratos (`v26.2.0`) | Ory Keto (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | OAuth 2.1 / OIDC provider | Headless AuthN & passkeys | Zanzibar ReBAC AuthZ | Multi-surface Rust ADE |
| Runtime | Go + SQL DB | Go + SQL DB | Go + SQL DB | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund HA Go nodes, PostgreSQL/CockroachDB, custom consent UIs, HSM/KMS secrets, or Ory Network subscriptions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants OpenID Certified OAuth 2.1/OIDC decoupled cleanly from user storage.
* **Backend developer:** Wants headless REST/OpenAPI flows (`spec/`, `client/`) integrating with existing identity stores.
* **Security operator:** Wants isolated Admin ports (`4445`), HSM-backed JWKs (`hsm/`), and strict PKCE enforcement.
* **Switching costs and lock-in:** Low for standard OIDC/OAuth 2.1 clients; moderate for custom login/consent apps and stored JWK/DB state.

---

## STRIDE Threat Model

| Category | Risk in Ory Hydra (`v26.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Publicly reachable Admin API (`4445`) | Firewall `4445` to private mTLS subnet only |
| **Tampering** | Leaked `SECRETS_SYSTEM` AEAD key | Store and rotate keys via `srx-vault` / HSM |
| **Repudiation** | Unlogged consent/token mint events | Export traces/audits to `srx-telemetry` |
| **Information Disclosure** | Overbroad OAuth scopes or plaintext tokens | Require PKCE (`S256`) + minimal scopes |
| **Denial of Service** | Token endpoint brute-force or flood | Rate-limit public port `4444` at ingress |
| **Elevation of Privilege** | Wildcard `redirect_uri` or weak client auth | Enforce exact redirect allowlists |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Admin API (`4445`) | Critical | Medium | Full OAuth/OIDC takeover | Ingress port scan | Firewall `4445`; revoke clients & JWKs |
| Lost/leaked `SECRETS_SYSTEM` key | Critical | Low | Compromised/unreadable tokens | Secret-rotation audit | Rotate AEAD key + re-issue tokens |
| Consent-app callback hijack | High | Low | Phished authorization codes | Redirect URI check | Lock exact HTTPS callback allowlists |
| CalVer upgrade DB migration fault | Medium | Medium | Auth outage during rollout | Staging migration test | Back up SQL DB before `UPGRADE.md` steps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-scale SaaS and AI platforms building custom OAuth 2.1 / OIDC identity infrastructure. |
| **Positioning & Messaging** | Markets "Internet-scale OpenID Certified OpenID Connect and OAuth2.1 provider" (`ory.com`). |
| **Distribution & Acquisition Channels** | Distributed via `ory/hydra` (`17,740` stars), Docker, Helm, and Ory Network SaaS. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Ory Network commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-hosted `Apache-2.0` trust pulls scaling teams into managed Ory Network hosting. |
| **Ecosystem, Partnerships & Moats** | OpenID Certification, `fosite/` library strength, and modular Kratos/Keto synergy. |
| **Retention, Expansion & Risks** | Critical auth flows retain orgs; `Keycloak`/`Authentik` win teams wanting bundled UI. |

### Sharbh Counter-GTM Playbook

* **Zero embedded IAM server:** Sharbh keeps local sessions OS-keyring-backed and calls external Hydra only for enterprise SSO (`ADR-0008`).
* **Strict fail-closed ports:** Audit isolated Admin APIs (`4445`) and PKCE (`S256`) policies inside `srx-verify`.
* **Vaulted signing material:** Manage OAuth client secrets and JWKs inside `srx-vault`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ory Hydra Effective Today

* Provides an OpenID Certified `Apache-2.0` headless OAuth 2.1/OIDC engine (`17,740` stars, `v26.2.0`) with `hsm/` backing and clean Public/Admin port separation.

### 2. How Sharbh Outperforms or Uses It

* **External OIDC interop:** Authenticates remote connectors via PKCE (`S256`) with client secrets and JWKs isolated inside `srx-vault` (`ADR-0008`).
* **Boundary verification:** Checks private Admin API (`4445`) exposure and exact redirect URIs inside `srx-verify`.
* **Lean local core:** Keeps Go/SQL IAM daemons outside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing privileged Admin APIs (`4445`) alongside unauthenticated public OAuth endpoints.
* Requiring custom login/consent web servers for simple local developer auth.
* Long-lived static OAuth client secrets stored outside a vault or HSM.

---

## Primary Sources

* [ory/hydra Repository (Apache-2.0)](https://github.com/ory/hydra)
* [Ory Official Site](https://www.ory.com/)
* [Ory Hydra `v26.2.0` Release Notes](https://github.com/ory/hydra/releases/tag/v26.2.0)
* [Ory Hydra `SECURITY.md`](https://github.com/ory/hydra/blob/master/SECURITY.md)
* [Ory Hydra `UPGRADE.md`](https://github.com/ory/hydra/blob/master/UPGRADE.md)

---

## Cross-References

* [Ory Kratos Dossier](../kratos/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
