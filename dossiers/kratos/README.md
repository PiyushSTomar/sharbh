# Ory Kratos

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [ory/kratos](https://github.com/ory/kratos) *(`ory.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** headless identity and authentication server (`cmd/`, `identity/`, `selfservice/`, `session/`, `courier/`, `cipher/`, `hash/`, `otp/`, `driver/`, `persistence/`, `schema/`, `ui/`, `proto/`, `spec/`, `go.mod`, `go.sum`, `buf.yaml`, `.grype.yml`, `SECURITY.md`, `quickstart-webauthn.yml`, `quickstart-oathkeeper.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ory Kratos** (`ory/kratos`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ory/kratos` | SPDX `Apache-2.0` | release `v26.2.0` | stars `14,064` | pushed `2026-07-29` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kratos` Go binary serving Public/Admin APIs, identity imports, and SQL migrations. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless cloud-native identity API server. |
| **IDE** | Partial | Ships JSON Schema templates (`schema/`), Protobuf (`proto/`), and OpenAPI specs (`spec/`). |
| **Web** | Partial | Ships self-service JSON flows (`selfservice/`, `ui/`) consumed by external web frontends. |
| **Mobile** | Partial | Supports native mobile API flows (passkeys, TOTP, magic links) externally. |
| **Tablet** | None | No dedicated operator UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `14,064` stars, `1,225` forks, and `153` open issues on `ory/kratos`.
* **Admin API separation:** Separates Public (`4433`) from Admin (`4434`) endpoints; **never** expose Admin (`4434`) publicly.
* **Passkeys & WebAuthn:** Ships `quickstart-webauthn.yml` alongside `otp/`, `hydra/`, and `quickstart-oathkeeper.yml`.
* **Release cadence:** Latest `v26.2.0` (`2026-03-20`), preceded by `v25.4.0` (`2025-11-07`) and `v1.3.1` (`2024-10-28`).

---

## Core Concepts and Technical Mechanisms

* **Identity & schema engine (`identity/`, `schema/`):** Validates user traits dynamically against versioned JSON Schema definitions without hardcoding columns.
* **Self-service flows (`selfservice/`, `ui/`):** Handles registration, login, recovery, verification, settings, and social/OIDC/SAML sign-in headlessly.
* **Session & MFA (`session/`, `otp/`, `quickstart-webauthn.yml`):** Manages cookies, bearer tokens, WebAuthn/passkeys, TOTP, and step-up authentication.
* **Password hashing & crypto (`hash/`, `cipher/`):** Secures credentials and encrypted cookies using Argon2 and AEAD primitives.
* **Message courier (`courier/`):** Sends verification emails, magic links, and SMS codes via SMTP or HTTP webhooks; protect courier credentials strictly.
* **Hydra bridge (`hydra/`, `continuity/`):** Integrates cleanly with `Ory Hydra` for OAuth 2.1 login/consent and cross-request CSRF continuity.
* **Persistence & drivers (`persistence/`, `driver/`):** Supports PostgreSQL, CockroachDB, MySQL, and SQLite via quickstart YAMLs (`quickstart-crdb.yml`, `quickstart-postgres.yml`).
* **Public vs. Admin API split (`cmd/`):** Isolates end-user self-service (`4433`) from privileged identity CRUD (`4434`).
* **Protobuf & OpenAPI (`proto/`, `buf.yaml`, `buf.gen.yaml`, `spec/`):** Generates typed Go/multi-language client contracts cleanly.
* **Scanning & tests (`.grype.yml`, `.nancy-ignore`, `test/`, `SECURITY.md`):** Tracks Go dependency CVEs and end-to-end authentication flows.
* **Why Sharbh uses it as Interop:** Sharbh keeps local auth OS-keyring-backed without embedding Go IdP servers; it consumes external Kratos instances as an `Interop` headless/passkey IdP, isolating Admin (`4434`), enforcing WebAuthn/passkeys, protecting cipher/cookie secrets in `srx-vault`, and securing `courier/` creds (`srx-policy`, `srx-verify`, `ADR-0008`).

```mermaid
flowchart LR
    User["External User / Passkey"] --> Pub["Kratos Public API :4433"]
    Ops["Trusted Service"] --> Adm["Kratos Admin API :4434 (Private)"]
    Pub --> Core["identity + selfservice + session"]
    Adm --> Core
    Core --> Courier["courier/ (SMTP / Webhook)"]
    Vault["srx-vault Cookie / Cipher Keys"] --> Core
```

---

## Release Notes and Feature Evolution

* **`v26.2.0` (`2026-03-20`, pushed `2026-07-29`, `14,064` stars, `Apache-2.0`):** Latest CalVer release of the headless authentication and identity server.
* **Preceding tags:** `v25.4.0` (`2025-11-07`) and `v1.3.1` (`2024-10-28`) mark the transition from SemVer `1.x` to CalVer.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config & quickstart files:** `quickstart.yml`, `quickstart-webauthn.yml`, `quickstart-oathkeeper.yml`, `quickstart-selinux.yml`, `go.mod`, and `.grype.yml`.
* **Security controls:** Keep Admin API (`4434`) private, rotate cookie/cipher secrets via `srx-vault`, enforce WebAuthn/MFA, and authenticate `courier/` webhooks.
* **Keybindings:** None; headless CLI and HTTP API server.

---

## Developer Workflow Analysis

1. **Isolate Admin API:** Restrict port `4434` to private mTLS networks so external users cannot enumerate or edit identities.
2. **Enable passkeys/MFA:** Start from `quickstart-webauthn.yml` and enforce strong Argon2 hashing defaults (`hash/`).
3. **Vault secrets & courier creds:** Store `SECRETS_COOKIE`, `SECRETS_CIPHER`, and `courier/` SMTP/webhook keys inside `srx-vault`.
4. **Integrate externally:** Keep Kratos outside `srxd` and consume session verification cleanly via `srx-policy` (`ADR-0008`).

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,064` stars, `1,225` forks, and `153` open issues on `ory/kratos` (`Apache-2.0`).
* **Passkey/login throughput and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST security-advisories endpoint returned HTTP 403 rate limit on `2026-12-26`; inspect `SECURITY.md`, `.grype.yml`, and NVD for current CVEs (no CVEs invented).
* **Admin API & courier risks:** Exposing port `4434` allows full user account takeover; leaking `courier/` webhooks or SMTP credentials exposes magic links and recovery codes.
* **Cookie/cipher key rotation:** Weak or leaked `cipher/` keys allow session forgery or decryption of MFA secrets.
* **User pain points:** External UI required (headless architecture), `153` open issues, and slower commits since `2026-07-29`.

---

## Architectural Trade-offs and Limitations

* **Flexible headless AuthN & passkeys vs. integration effort:** Custom JSON-schema identities and native WebAuthn shine for product teams, yet demand a frontend app, email courier, and SQL DB operations.
* **External identity provider:** Sharbh keeps Kratos strictly outside `srxd` as an `Interop` target.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive `Apache-2.0` headless IdP (`14,064` stars, `v26.2.0`) with passkeys/SAML/OIDC. | Requires custom frontend UI and external `courier/` mail/SMS setup. |
| Strong Argon2/AEAD defaults, JSON Schema traits, and Public/Admin split. | Exposed Admin API (`4434`) or leaked courier keys break account security. |

| Opportunities | Threats |
| :--- | :--- |
| Composes cleanly with `Ory Hydra` and `Ory Keto` under `Apache-2.0`. | Bundled IdPs (`Keycloak`, `Authentik`) win teams avoiding custom UI work. |
| Strong WebAuthn/passkey support matches modern phishing-resistant auth. | Quiet post-`2026-07` commit cadence requires tracking upstream security fixes. |

* **Strategic takeaway:** Consume Ory Kratos as an external `Apache-2.0` `Interop` passkey/identity server with Admin (`4434`) private and cookie/cipher/courier secrets isolated in `srx-vault`.

---

## Competitive Positioning and TCO

| Dimension | Ory Kratos (`v26.2.0`) | Ory Hydra (`v26.2.0`) | Ory Keto (`v26.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `Apache-2.0` | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Primary focus | Headless AuthN & passkeys | OAuth 2.1 / OIDC provider | Zanzibar ReBAC AuthZ | Multi-surface Rust ADE |
| Runtime | Go + SQL DB | Go + SQL DB | Go + SQL DB | Pure Rust |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost; teams fund SQL DBs, `courier/` SMTP/SMS providers, custom UI frontends, and HA Go servers or Ory Network.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Product engineer:** Wants headless passkey, magic-link, TOTP, and social auth without vendor user lock-in.
* **Frontend developer:** Wants clean API-driven self-service flows (`selfservice/`) matching custom brand UIs.
* **Security operator:** Wants isolated Admin ports (`4434`), Argon2 hashing, and vaulted courier/cookie secrets.
* **Switching costs and lock-in:** Low for user identity exports via JSON Schema; moderate for custom `selfservice/` UI integration and webhook flows.

---

## STRIDE Threat Model

| Category | Risk in Ory Kratos (`v26.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | :--- | :--- |
| **Spoofing** | Exposed Admin API (`4434`) modifies accounts | Firewall `4434` to private mTLS network |
| **Tampering** | Leaked cookie/cipher keys forge sessions | Rotate `SECRETS_COOKIE`/`CIPHER` in `srx-vault` |
| **Repudiation** | Unaudited account-recovery actions | Log auth events inside `srx-telemetry` |
| **Information Disclosure** | Leaked `courier/` webhooks expose magic links | Authenticate webhooks; encrypt courier creds |
| **Denial of Service** | Argon2 login floods exhaust server CPU | Rate-limit public port `4433` at ingress |
| **Elevation of Privilege** | Bypassed MFA or misconfigured identity schema | Require passkeys/MFA; review `schema/` changes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Admin API (`4434`) | Critical | Medium | Full identity takeover | Ingress port scan | Firewall `4434`; revoke sessions |
| Leaked `courier/` SMTP/webhook key | High | Low | Magic-link/code interception | Secret/log audit | Rotate courier creds + invalidate links |
| CPU saturation on Argon2 burst | Medium | Medium | Slow/failed logins | CPU/latency alert | Add ingress rate limits and autoscaling |
| `v1.x -> v26` schema migration break | Medium | Medium | Login/signup outage | Staging test | Roll back DB snapshot and test `UPGRADE` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SaaS and cloud-native builders replacing Auth0/Okta/Firebase with headless `Apache-2.0` auth. |
| **Positioning & Messaging** | Markets "Headless cloud-native authentication and identity management" (`ory.com`). |
| **Distribution & Acquisition Channels** | Distributed via `ory/kratos` (`14,064` stars), Docker, Helm, and Ory Network SaaS. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); Ory Network commercial pricing is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-hosted `Apache-2.0` AuthN flows pull fast-growing teams into managed Ory Network. |
| **Ecosystem, Partnerships & Moats** | Passkey/WebAuthn depth, JSON Schema flexibility, and modular Hydra/Keto pairing. |
| **Retention, Expansion & Risks** | Stored user identities retain orgs; `Keycloak`/`Authentik` win turnkey UI buyers. |

### Sharbh Counter-GTM Playbook

* **Zero local IdP daemon:** Keep developer sessions OS-keyring-backed without running Go/SQL servers locally (`ADR-0008`).
* **Strict Admin/courier isolation:** Verify port `4434` isolation and vaulted secrets inside `srx-verify`.
* **Pure-Rust AuthZ companion:** Use `cedar-policy` (`srx-policy`) locally alongside external IdPs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ory Kratos Effective Today

* Offers a mature `Apache-2.0` headless authentication server (`14,064` stars, `v26.2.0`) supporting passkeys, MFA, SAML, OIDC, and JSON Schema identities.

### 2. How Sharbh Outperforms or Uses It

* **External IdP interop:** Verifies external Kratos sessions cleanly behind `srx-policy` while keeping cipher/cookie/courier secrets in `srx-vault` (`ADR-0008`).
* **Boundary checks:** Audits private Admin API (`4434`) isolation and MFA enforcement in `srx-verify`.
* **Light pure-Rust core:** Keeps Go/SQL identity servers strictly outside `srxd`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing privileged identity Admin APIs (`4434`) on shared or public networks.
* Leaving `courier/` webhook or SMTP secrets unauthenticated or plaintext.
* Heavy SQL-backed identity stacks required for local single-user sessions.

---

## Primary Sources

* [ory/kratos Repository (Apache-2.0)](https://github.com/ory/kratos)
* [Ory Official Site](https://www.ory.com/)
* [Ory Kratos `v26.2.0` Release Notes](https://github.com/ory/kratos/releases/tag/v26.2.0)
* [Ory Kratos `SECURITY.md`](https://github.com/ory/kratos/blob/master/SECURITY.md)

---

## Cross-References

* [Ory Hydra Dossier](../hydra/README.md)
* [Ory Keto Dossier](../keto/README.md)
* [Authentik Dossier](../authentik/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
