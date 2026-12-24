# Authelia

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [authelia/authelia](https://github.com/authelia/authelia) *(`www.authelia.com`)*
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE`)
* **Language / Stack:** **Go** (`go 1.27.0`, `toolchain go1.27.5`) + React `web/` OpenID Certified SSO and MFA portal (`.buildkite/`, `.github/`, `LICENSES/`, `api/`, `cmd/`, `docs/`, `examples/`, `experimental/`, `internal/`, `web/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Authelia** (`authelia/authelia`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `authelia/authelia` | SPDX `Apache-2.0` | release `v4.39.28` | stars `29,999` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `authelia` Go binary (`cmd/`) with crypto, config validation, storage, and access-control commands. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based SSO/MFA portal only. |
| **IDE** | None | No official IDE extension. |
| **Web** | Full | React portal (`web/`) supporting WebAuthn/Passkeys, TOTP, Duo, and OpenID Connect consent screens. |
| **Mobile** | Partial | Responsive browser MFA/login pages; no native mobile app. |
| **Tablet** | Partial | Responsive web login flows. |
| **TV** | None | No TV UI. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `clems4ever/authelia` redirects to `authelia/authelia` on GitHub.
* **Post-quantum branding:** Upstream markets OpenID Certified and Post-Quantum Cryptography Ready SSO/MFA (`www.authelia.com`).
* **First-party OAuth/JOSE libs (`go.mod`):** Maintains `authelia.com/provider/jose` (`v0.2.1`), `authelia.com/provider/oauth2` (`v0.4.8`), `authelia/jsonschema` (`v0.1.7`), and `authelia/otp` (`v1.0.4`).
* **Minimal release notes:** GitHub `v4.39.28` release body lists Docker image pulls (`authelia/authelia:4.39.28`, `ghcr.io/authelia/authelia:4.39.28`).

---

## Core Concepts and Technical Mechanisms

* **Single Sign-On and MFA portal (`internal/`, `web/`):** Combines reverse-proxy forward-auth and OpenID Connect 1.0 provider modes in one Go binary.
* **Go `1.27.5` toolchain (`go.mod`):** Declares `go 1.27.0` and `toolchain go1.27.5` with `cel.dev/cel-go` (`v0.33.5`) policy support.
* **First-party JOSE/OAuth2 packages:** Ships `authelia.com/provider/jose` (`v0.2.1`) and `authelia.com/provider/oauth2` (`v0.4.8`) for tight protocol control.
* **Multi-factor authentication stack:** Supports WebAuthn/Passkeys, TOTP (`authelia/otp v1.0.4`), and Duo push (`duosecurity/duo_api_golang v0.3.0`).
* **Schema-validated YAML config (`authelia/jsonschema`):** Checks server, session, LDAP/file user backends, and access-control rules strictly before startup.
* **Basic Auth LDAP canonicalization fix (`GHSA-hjj4-hfjm-fmrj` / `CVE-2026-47203`):** Medium-severity `2026-05-26` advisory fixed missing username canonicalization in Basic Auth with LDAP.
* **Domain rule canonicalization fix (`GHSA-j748-h363-wqj8` / `CVE-2026-48794`):** Low-severity `2026-05-26` advisory patched an edge-case access-control rule domain miss.
* **XSS and rate-regulation fixes:** Covers `GHSA-gmfg-3v4q-9qr4` (`CVE-2026-33525`, Low, `2026-03-21`) and `GHSA-m5mf-3963-4x26` (`CVE-2025-24806`, Low, separate username/email regulation).
* **Historical proxy bypasses:** Patched `CVE-2021-32637` (`GHSA-68wm-pfjf-wqp6`, High, malformed URI on nginx) and `CVE-2021-29456` (`GHSA-36f2-fcrx-fp4j`, Med, logout open redirect).
* **OpenID Certified posture:** Pairs cleanly with [Keycloak](../keycloak/README.md) and [Dex](../dex/README.md) as a lower-footprint `Apache-2.0` IdP option.
* **Why Sharbh uses it as Interop:** Sharbh connects to external Authelia instances strictly over standard OIDC + PKCE through `srx-auth` and `srx-policy` (`srxd`, `ADR-0008`), avoiding forward-auth header trust as sole authorization.

```mermaid
flowchart LR
    User["Developer Browser (Passkey / TOTP)"] --> Auth["Authelia v4.39.28 (Apache-2.0)"]
    Auth --> OIDC["OpenID Connect + PKCE Token"]
    OIDC --> Srx["Sharbh srx-auth and srx-policy"]
```

---

## Release Notes and Feature Evolution

* **`v4.39.28` (`2026-09-17`, pushed `2026-12-24`, `29,999` stars, `1,576` forks, `Apache-2.0`):** Published updated container tags (`authelia/authelia:4.39.28`, `ghcr.io/authelia/authelia:4.39.28`) on `toolchain go1.27.5`.
* **Security cadence:** Follows `v4.39.27` (`2026-09-15`) and the May `2026` canonicalization advisories (`CVE-2026-47203`, `CVE-2026-48794`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Module manifest (`go.mod`):** `github.com/authelia/authelia/v4`, `go 1.27.0` (`toolchain go1.27.5`), `provider/jose v0.2.1`, `provider/oauth2 v0.4.8`, `cel-go v0.33.5`, `LICENSE` (`Apache-2.0`).
* **Repository layout:** `.buildkite/`, `.github/`, `LICENSES/`, `api/`, `cmd/`, `docs/`, `examples/`, `experimental/`, `internal/`, `web/`.
* **Configuration surface:** YAML config (`configuration.yml`) covering `identity_providers.oidc`, `access_control`, `authentication_backend`, `session`, `regulation`, and `storage`.
* **Keybindings:** None (web portal and CLI).

---

## Developer Workflow Analysis

1. **Pin `v4.39.28+`:** Include the May `2026` username and domain canonicalization fixes (`CVE-2026-47203`, `CVE-2026-48794`).
2. **Use OIDC + PKCE over forward-auth alone:** Connect Sharbh `srx-auth` directly to Authelia's OIDC issuer instead of trusting proxy headers (`ADR-0008`).
3. **Require WebAuthn or TOTP MFA:** Protect privileged developer realms with second factors and strict `regulation` lockouts.
4. **Canonicalize access-control domains:** Validate YAML rules in CI with `authelia validate-config`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `29,999` stars and `1,576` forks on `authelia/authelia` (`Apache-2.0`), release `v4.39.28`.
* **Auth latency and server RSS:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-hjj4-hfjm-fmrj` / `CVE-2026-47203` (Medium, `2026-05-26`):** Missing username canonicalization in Basic Auth when using LDAP.
* **`GHSA-j748-h363-wqj8` / `CVE-2026-48794` (Low, `2026-05-26`):** Edge-case access-control rule domain miss from missing canonicalization.
* **`GHSA-gmfg-3v4q-9qr4` / `CVE-2026-33525` (Low, `2026-03-21`):** Potential XSS in web page generation.
* **`GHSA-m5mf-3963-4x26` / `CVE-2025-24806` (Low, `2025-02-19`):** Regulation applied separately to username vs. email logins.
* **Historical fixes:** `CVE-2021-32637` (High, nginx malformed URI bypass) and `CVE-2021-29456` (Med, logout open redirect).
* **User pain points:** No admin web UI for editing users/clients (YAML-driven), intricate reverse-proxy header wiring, and sparse GitHub release note bodies.

---

## Architectural Trade-offs and Limitations

* **Lean Go SSO/MFA vs. full enterprise IAM:** Authelia is far lighter than JVM [Keycloak](../keycloak/README.md) while adding MFA/WebAuthn that [Dex](../dex/README.md) lacks, yet omits SCIM and an admin GUI.
* **External IdP boundary:** Sharbh never embeds an authentication server inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Nearly `30K`-star `Apache-2.0` Go SSO/MFA portal (`29,999` stars, `1,576` forks) that is OpenID Certified and far lighter than JVM IAM. | No admin GUI (YAML-only configuration) and sparse GitHub release notes on patch tags. |
| Strong security track record with fewer Critical `2026` bypasses than [OAuth2 Proxy](../oauth2-proxy/README.md) or [Keycloak](../keycloak/README.md). | Canonicalization bugs (`CVE-2026-47203`, `CVE-2026-48794`) show edge-case risk in rule/LDAP matching. |

| Opportunities | Threats |
| :--- | :--- |
| Clean self-hosted OIDC + MFA bridge for Sharbh teams avoiding heavy JVM stacks. | [Keycloak](../keycloak/README.md) (`38,642` stars) wins enterprises needing SCIM, SAML, and full admin consoles. |
| Post-quantum branding aligns well with modern security mandates. | Managed SaaS IdPs remain simpler for non-ops teams. |

* **Strategic takeaway:** Support Authelia as a clean, lightweight external `Apache-2.0` `Interop` OIDC + PKCE issuer alongside Keycloak and Dex.

---

## Competitive Positioning and TCO

| Dimension | Authelia (`v4.39.28`) | OAuth2 Proxy (`v7.15.6`) | Sharbh Auth (`srx-auth`) |
| --- | --- | --- | --- |
| Primary license | `Apache-2.0` | `MIT` | Clean-room `Apache-2.0` core |
| Focus | SSO + MFA + OIDC provider | HTTP SSO reverse proxy | Local-first OIDC/PKCE client |
| Pricing / cost | `$0` OSS | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Needs reachable IdP | Fail-closed local-first default |
| Extensibility | YAML + CEL + OIDC + LDAP | Flags + Go providers | `Cedar` policies + `WASI` |

* **Operational TCO:** `$0` license cost with far lower RAM and patch churn than JVM IAM servers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosting / platform engineer:** Wants single-binary SSO with Passkeys/TOTP and OpenID Connect without running Java.
* **Security lead:** Wants strict YAML-reviewed access rules and strong `2026` advisory responsiveness.
* **Developer:** Wants smooth browser SSO into team policies with zero static tokens.
* **Switching costs:** Low to moderate; standard OIDC issuer URLs swap cleanly across clients.

---

## STRIDE Threat Model

| Category | Risk in Authelia (`v4.39.28`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | LDAP Basic Auth username mismatch (`CVE-2026-47203`) | Pin `v4.39.28+` and prefer OIDC + PKCE |
| **Tampering** | Access-control domain miss (`CVE-2026-48794`) | Validate rules; enforce `Cedar` locally |
| **Repudiation** | Separate username/email lockout buckets (`CVE-2025-24806`) | Audit OIDC `sub`/`jti` claims in `srxd` |
| **Information Disclosure** | XSS (`CVE-2026-33525`) or open redirect | Use patched builds and loopback callbacks |
| **Denial of Service** | Brute-force attempts bypassing regulation | Require MFA + strict `regulation` limits |
| **Elevation of Privilege** | Over-broad forward-auth rule matching | Never treat proxy headers as sole auth |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| LDAP Basic Auth bypass (`CVE-2026-47203`) | Medium | Low | Improper user auth mapping | Version audit | Upgrade to `v4.39.28+`; disable Basic Auth |
| Domain canonicalization miss (`CVE-2026-48794`) | Low | Low | Missed access rule | Config audit | Upgrade and canonicalize rule domains |
| Malformed URI proxy bypass (legacy) | High | Low | Auth bypass behind nginx | Proxy version check | Keep nginx/Authelia current |
| Broken YAML config prevents boot | Low | Medium | SSO outage on deploy | `validate-config` CI | Roll back YAML PR |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps teams, SMBs, and self-hosters wanting OpenID Certified SSO/MFA in a lean Go binary. |
| **Positioning & Messaging** | Markets "Single Sign-On Multi-Factor portal" that is "OpenID Certified and Post-Quantum Cryptography Ready" (`www.authelia.com`). |
| **Distribution & Acquisition Channels** | Distributed via `authelia/authelia` (`29,999` stars), Docker Hub, GHCR, Helm charts, and self-hosting guides. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` OSS (`$0`); no commercial vendor ARR reported (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Self-hosted community pull: engineers replace heavy IAM suites with one YAML-configured binary. |
| **Ecosystem, Partnerships & Moats** | Strong `29,999`-star community, OpenID Certification, and clean Go codebase (`provider/oauth2`, `provider/jose`). |
| **Retention, Expansion & Risks** | YAML rules and OIDC clients retain users; lack of admin GUI limits large non-technical enterprises. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Accept Authelia as an external `Apache-2.0` `Interop` OIDC + PKCE issuer in `srx-auth`.
* **Zero-lock-in land-and-expand path:** Run Sharbh locally with zero SSO daemon needed, adding Authelia only for team deployments.
* **Boundary messaging:** Require `v4.39.28+`, enforce local `Cedar` rules in `srx-policy`, and isolate IdPs outside `srxd` (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Authelia Effective Today

* Combines OpenID Certified OIDC, WebAuthn/TOTP MFA, and forward-auth in one lean `Apache-2.0` Go binary (`29,999` stars, `v4.39.28`).

### 2. How Sharbh Outperforms or Uses It

* **Direct OIDC + PKCE client:** `srx-auth` speaks standard signed tokens directly to Authelia without trusting spoofable forward-auth headers (`srx-policy`, `srxd`, `ADR-0008`).
* **Local canonicalization:** Evaluates tool permissions in `Cedar` against canonical identities.
* **Zero server weight:** Keeps IdP daemons completely outside Sharbh's Rust ADE.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing to canonicalize usernames or domains before matching auth rules (`CVE-2026-47203`, `CVE-2026-48794`).
* Splitting brute-force rate limits between username and email aliases (`CVE-2025-24806`).
* Relying on reverse-proxy URL parsing as sole authorization boundary.

---

## Primary Sources

* [authelia/authelia Repository (Apache-2.0)](https://github.com/authelia/authelia)
* [Authelia Official Website](https://www.authelia.com)
* [Authelia `v4.39.28` Release](https://github.com/authelia/authelia/releases/tag/v4.39.28)
* [GHSA-hjj4-hfjm-fmrj (`CVE-2026-47203`)](https://github.com/authelia/authelia/security/advisories/GHSA-hjj4-hfjm-fmrj)
* [GHSA-j748-h363-wqj8 (`CVE-2026-48794`)](https://github.com/authelia/authelia/security/advisories/GHSA-j748-h363-wqj8)
* [GHSA-gmfg-3v4q-9qr4 (`CVE-2026-33525`)](https://github.com/authelia/authelia/security/advisories/GHSA-gmfg-3v4q-9qr4)
* [GHSA-m5mf-3963-4x26 (`CVE-2025-24806`)](https://github.com/authelia/authelia/security/advisories/GHSA-m5mf-3963-4x26)
* [GHSA-68wm-pfjf-wqp6 (`CVE-2021-32637`)](https://github.com/authelia/authelia/security/advisories/GHSA-68wm-pfjf-wqp6)
* [GHSA-36f2-fcrx-fp4j (`CVE-2021-29456`)](https://github.com/authelia/authelia/security/advisories/GHSA-36f2-fcrx-fp4j)

---

## Cross-References

* [OAuth2 Proxy Dossier](../oauth2-proxy/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [Dex Dossier](../dex/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
