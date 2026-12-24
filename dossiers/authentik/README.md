# Authentik

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [goauthentik/authentik](https://github.com/goauthentik/authentik) *(`goauthentik.io`)*
* **Access & License:** Split: **`MIT`** core / **`CC-BY-SA-4.0`** (`website/`) / **Proprietary** `authentik/enterprise/LICENSE` (EE)
* **Language / Stack:** **Python `3.14.11`** / **Go** / **TypeScript** / **Rust** (`.cargo/`, `.github/`, `.vscode/`, `authentik/`, `blueprints/`, `cmd/`, `internal/`, `lifecycle/`, `locale/`, `packages/`, `schemas/`, `scripts/`, `src/`, `tests/`, `web/`, `website/`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Authentik** (`goauthentik/authentik`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `goauthentik/authentik` | SPDX `NOASSERTION` | release `version/2026.11.1` | stars `26,766` | pushed `2026-12-24` | verified `2026-12-24` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `ak` management tooling, Go outpost/server binaries (`cmd/`), and declarative blueprints (`blueprints/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | Browser-based SSO/admin console only. |
| **IDE** | Partial | Repository includes `.vscode/` config; no official IDE plugin. |
| **Web** | Full | Admin, user, and flow web interfaces (`web/`) plus remote access control (`web/rac`). |
| **Mobile** | Partial | Responsive browser login/MFA pages. |
| **Tablet** | Partial | Responsive web consoles. |
| **TV** | None | No TV UI. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transferred repository alias:** `BeryJu/authentik` redirects to `goauthentik/authentik` on GitHub.
* **Split proprietary EE license (`LICENSE`):** `authentik/enterprise/` requires a paid Authentik Subscription Terms of Service (`authentik/enterprise/LICENSE`), `website/` uses `CC-BY-SA-4.0`, and remaining core uses `MIT`.
* **Maintenance branch:** Upstream ships `version/2026.5.10` (`2026-12-10`) alongside `version/2026.11.1` (`2026-12-17`).
* **FIPS runtime refresh (`2026.11.1`):** Bumps `fips-python` to `3.14.11` (`#28640`) and `goauthentik/fips-debian` (`#28556`, `#28785`).

---

## Core Concepts and Technical Mechanisms

* **Multi-language IAM platform (`authentik/`, `cmd/`, `web/`):** Combines Python/Django core, Go outposts/proxies, TypeScript UI, and Rust helper crates (`.cargo/`, `serde_json` bump `#28560`).
* **Flow/stage execution engine (`flows/`):** Chains authentication, enrollment, consent, MFA, and policy bindings dynamically.
* **Split proprietary EE boundary (`authentik/enterprise/LICENSE`):** Production use of `authentik/enterprise/` requires a paid seat subscription and assigns modification rights back to Authentik Security Inc.
* **Critical flow-stage skip (`GHSA-jw8g-8f5p-9pwm`, `2026-11-25`):** Critical advisory reports flow stages were skipped on errors during policy execution (fail-open auth bypass).
* **Critical request smuggling (`GHSA-hp5v-fgcf-jhrh`, `2026-11-25`):** Critical advisory reports HTTP request smuggling via forwarded hop-by-hop headers.
* **Outpost command execution (`GHSA-9r9v-255q-7ffr`, `2026-11-25`):** High-severity advisory reports command execution via Kubernetes outpost integrations.
* **SMS MFA override (`GHSA-g9hc-mm35-wh9v`, `2026-11-25`):** High-severity advisory allows recipient override inside the SMS authenticator.
* **SAML DoS and decompression (`GHSA-pcqx-8jx6-68x4`, `CVE-2026-94613`):** High-severity advisories cover unbounded SAML decompression (`2026-11-25`) and malformed SAML DoS (`2026-09-09`).
* **Admin/event XSS flaws (`GHSA-pvq8-8pj6-m4r4`, `GHSA-p8h5-jjx3-27hf`):** High-severity `2026-11-25` advisories covering XSS via notification links and sent emails in the event log.
* **LDAP outpost hardening (`2026.11.1`):** Caches only successful binds in `SessionBinder` (`#28821`) and compares TLS server names by value (`#28686`).
* **Why Sharbh disqualifies it:** Sharbh excludes Authentik due to its **split proprietary EE license (`authentik/enterprise/LICENSE`)** and `CC-BY-SA-4.0` mixed tree (`ADR-0008`), routing self-hosted OIDC/MFA `Interop` to pure `Apache-2.0` [Authelia](../authelia/README.md), [Keycloak](../keycloak/README.md), or [Dex](../dex/README.md).

```mermaid
flowchart LR
    AK["Authentik 2026.11.1 (Split MIT / CC-BY-SA / Proprietary EE)"] --> Block["Disqualified in Sharbh"]
    Srx["Sharbh srx-auth (OIDC + PKCE)"] --> Alt["Authelia / Keycloak / Dex (Apache-2.0)"]
```

---

## Release Notes and Feature Evolution

* **`version/2026.11.1` (`2026-12-17`, pushed `2026-12-24`, `26,766` stars, `2,202` forks, split `MIT`/`CC-BY-SA-4.0`/EE):** Bumped `fips-python` to `3.14.11` (`#28640`), updated post-quantum notes (`#28522`), cached only successful LDAP binds (`#28821`), fixed LDAP TLS server-name comparison (`#28686`), fixed duplicate blank object attributes (`#28562`), and fixed `PolicyBindingModelForeignKey` (`#28611`).
* **Maintenance line:** `version/2026.5.10` (`2026-12-10`) tracks the `2026.5` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **License manifests:** `LICENSE` (split map), `authentik/enterprise/LICENSE` (proprietary EE subscription terms).
* **Repository layout:** `.cargo/`, `.github/`, `.vscode/`, `authentik/`, `blueprints/`, `cmd/`, `internal/`, `lifecycle/`, `locale/`, `packages/`, `schemas/`, `scripts/`, `src/`, `tests/`, `web/`, `website/`.
* **Configuration surface:** Declarative `blueprints/`, Python/Django settings, and Go outpost configs (documented for exclusion review only).
* **Keybindings:** Browser admin console only.

---

## Developer Workflow Analysis

1. **Enforce split-license exclusion:** Do not copy Authentik code, blueprints, schemas, or `authentik/enterprise/` artifacts into Sharbh.
2. **Route permissive SSO `Interop` elsewhere:** Use `Apache-2.0` [Authelia](../authelia/README.md), [Keycloak](../keycloak/README.md), or [Dex](../dex/README.md) for OIDC + PKCE (`ADR-0008`).
3. **Never fail open on policy errors:** Learn from `GHSA-jw8g-8f5p-9pwm` by failing closed whenever policy evaluation errors.
4. **Strip hop-by-hop headers at ingress:** Mirror lessons from `GHSA-hp5v-fgcf-jhrh` in every HTTP edge layer.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `26,766` stars and `2,202` forks on `goauthentik/authentik` (split `MIT`/`CC-BY-SA-4.0`/EE), release `version/2026.11.1`.
* **Memory footprint and login latency:** `Unmeasured` inside the Sharbh harness.

---

## Security Posture, CVEs, and User Pain Points

* **`GHSA-jw8g-8f5p-9pwm` (Critical, `2026-11-25`):** Flow stages skipped on errors during policy execution.
* **`GHSA-hp5v-fgcf-jhrh` (Critical, `2026-11-25`):** Request smuggling via forwarded hop-by-hop headers.
* **`GHSA-9r9v-255q-7ffr` (High, `2026-11-25`):** Command execution via Kubernetes outpost integrations.
* **`GHSA-g9hc-mm35-wh9v` (High, `2026-11-25`):** Recipient override in SMS authenticator.
* **`GHSA-pcqx-8jx6-68x4` (High, `2026-11-25`):** Unbounded decompression of SAML messages.
* **`GHSA-pvq8-8pj6-m4r4` / `GHSA-p8h5-jjx3-27hf` (High, `2026-11-25`):** XSS via notification links and sent emails in event log.
* **`GHSA-cxwx-9x59-28qm` / `CVE-2026-94613` (High, `2026-09-09`):** DoS via malformed SAML messages.
* **User pain points:** Split proprietary EE boundary inside the main repo, heavy Python+Go+Node+Postgres+Redis deployment stack, and severe November `2026` advisory burst.

---

## Architectural Trade-offs and Limitations

* **Rich visual flow builder vs. split EE & multi-runtime weight:** Authentik offers polished SSO flows and blueprints, yet mixes `MIT`, `CC-BY-SA-4.0`, and proprietary EE code across Python, Go, TypeScript, and Rust — disqualifying it from Sharbh.
* **Cleaner `Apache-2.0` peers:** [Authelia](../authelia/README.md) (`29,999` stars) and [Keycloak](../keycloak/README.md) (`38,642` stars) stay pure `Apache-2.0`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Feature-rich IAM (`26,766` stars, `2,202` forks) with visual flows, blueprints, FIPS Python `3.14.11`, and remote access outposts. | **Split proprietary EE license** (`authentik/enterprise/LICENSE`) + `CC-BY-SA-4.0` mixed tree disqualifies Sharbh reuse. |
| Strong self-hosting community and active biweekly patch cadence. | Severe `2026-11-25` advisory burst: 2 Critical (flow-skip, smuggling) + 5 High (RCE, SMS, SAML, XSS). |

| Opportunities | Threats |
| :--- | :--- |
| Clean-room lessons on fail-closed policy flows strengthen `srx-policy`. | Pure `Apache-2.0` [Authelia](../authelia/README.md) (`29,999` stars) and [Keycloak](../keycloak/README.md) (`38,642` stars) carry zero proprietary EE files. |
| External teams using Authentik can still speak standard OIDC + PKCE independently. | Heavy Python/Go/Redis/Postgres stack and Critical CVEs complicate security reviews. |

* **Strategic takeaway:** Keep Authentik strictly `Disqualified` due to its split proprietary EE tree and route SSO `Interop` to pure `Apache-2.0` [Authelia](../authelia/README.md), [Keycloak](../keycloak/README.md), or [Dex](../dex/README.md).

---

## Competitive Positioning and TCO

| Dimension | Authentik (`2026.11.1`) | Authelia (`v4.39.28`) | Sharbh Auth (`srx-auth`) |
| --- | --- | --- | --- |
| Primary license | Split `MIT`/`CC-BY-SA`/EE (`Disqualified`) | `Apache-2.0` | Clean-room `Apache-2.0` core |
| Runtime stack | Python + Go + TS + Rust + PG/Redis | Single Go binary | Pure Rust |
| Focus | Full IAM + visual flows + outposts | Lean SSO/MFA + OIDC | Local-first OIDC/PKCE client |
| Pricing / cost | `$0` OSS (EE per-seat) | `$0` OSS | `$0` core |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |
| Offline / air-gap | Supported | Supported | Fail-closed local-first default |

* **Operational TCO:** Proprietary EE seat costs, split-license legal audits, and multi-runtime ops raise TCO above pure `Apache-2.0` Authelia or Dex.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosting engineer:** Wants visual login flows, blueprints, and built-in proxy/LDAP outposts.
* **Security operator:** Wants rapid patches against fail-open policy bypasses (`GHSA-jw8g-8f5p-9pwm`) and outpost RCE (`GHSA-9r9v-255q-7ffr`).
* **Legal / compliance team:** Rejects proprietary `authentik/enterprise/` trees mixed inside OSS repositories.
* **Switching costs and lock-in:** High once custom Python flow policies, blueprints, and EE features are deployed; churn triggers include split-license bans, `2026-11-25` Critical CVEs, and migration toward lean `Apache-2.0` Authelia.

---

## STRIDE Threat Model

| Category | Risk in Authentik (`2026.11.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Flow stages skipped on error (`GHSA-jw8g-8f5p-9pwm`) | Ban Authentik linkage; fail closed in `srx-policy` |
| **Tampering** | Hop-by-hop request smuggling (`GHSA-hp5v-fgcf-jhrh`) | Never forward untrusted hop-by-hop headers |
| **Repudiation** | XSS in event-log email viewer (`GHSA-p8h5-jjx3-27hf`) | Escape all audit views strictly |
| **Information Disclosure** | Proprietary EE license leakage | Zero Authentik code/blueprints in Sharbh |
| **Denial of Service** | Unbounded SAML decompression (`GHSA-pcqx-8jx6-68x4`) | Cap decompressed input sizes everywhere |
| **Elevation of Privilege** | K8s outpost RCE (`GHSA-9r9v-255q-7ffr`) | Keep outposts outside Sharbh core |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Flow-stage skip bypass (`GHSA-jw8g-8f5p-9pwm`) | Critical | Medium | Auth/MFA bypass | Advisory + version check | Fail closed; migrate to `Authelia`/`Keycloak` |
| Hop-by-hop smuggling (`GHSA-hp5v-fgcf-jhrh`) | Critical | Low | Edge auth bypass | Proxy audit | Patch and strip hop-by-hop headers |
| K8s outpost RCE (`GHSA-9r9v-255q-7ffr`) | High | Low | Cluster/outpost takeover | Outpost RBAC audit | Restrict outpost SA; patch |
| Split EE license contamination | High | Low | Commercial/legal breach | `cargo xtask` check | Remove copied artifacts immediately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SMBs, homelabbers, and enterprises wanting modern visual IAM with self-hosted blueprints. |
| **Positioning & Messaging** | Markets "The authentication glue you need" (`goauthentik.io`, `2026.11.1`). |
| **Distribution & Acquisition Channels** | Distributed via `goauthentik/authentik` (`26,766` stars), Docker, Helm, and commercial EE subscriptions. |
| **Pricing, Packaging & Monetization** | Open-core `MIT` + paid proprietary `authentik/enterprise/` per-seat plans (`Undisclosed` ARR). |
| **Sales Motion & Adoption Loop** | Bottom-up open-core funnel: teams adopt OSS flows and upgrade into Enterprise compliance/HA features. |
| **Ecosystem, Partnerships & Moats** | Modern UX (`26,766` stars), strong community guides, and broad protocol/outpost coverage. |
| **Retention, Expansion & Risks** | Blueprints and EE features lock in accounts; `Apache-2.0` Authelia and Critical CVEs create churn risk. |

### Sharbh Counter-GTM Playbook

* **Pure `Apache-2.0` IAM routing:** Recommend [Authelia](../authelia/README.md), [Keycloak](../keycloak/README.md), or [Dex](../dex/README.md) with zero proprietary EE files.
* **Fail-closed authorization design:** Guarantee policy errors always deny access (`srx-policy`, `ADR-0008`).
* **Clean-room boundary:** Zero Authentik code, blueprints, schemas, or EE artifacts enter Sharbh.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Authentik Effective Today

* Offers rich visual IAM flows and blueprints (`26,766` stars, `version/2026.11.1`) across Python, Go, TypeScript, and Rust.

### 2. How Sharbh Outperforms or Uses It

* **Unencumbered `Apache-2.0` licensing:** Rejects split proprietary EE trees (`authentik/enterprise/LICENSE`) and `CC-BY-SA-4.0` assets (`ADR-0008`).
* **Fail-closed policy engine:** `srx-policy` (`Cedar`) denies access whenever evaluation fails — never mirroring `GHSA-jw8g-8f5p-9pwm`.
* **Zero multi-runtime bloat:** Keeps Sharbh free of Python/Django/Redis/Postgres IdP stacks.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Skipping authentication flow stages when a policy evaluation throws an error (`GHSA-jw8g-8f5p-9pwm`).
* Mixing proprietary per-seat Enterprise directories directly inside an OSS repository tree.
* Decompressing untrusted SAML payloads without strict byte limits (`GHSA-pcqx-8jx6-68x4`).

---

## Primary Sources

* [goauthentik/authentik Repository (Split MIT / CC-BY-SA / EE)](https://github.com/goauthentik/authentik)
* [Authentik Official Website](https://goauthentik.io)
* [Authentik `version/2026.11.1` Release Notes](https://github.com/goauthentik/authentik/releases/tag/version/2026.11.1)
* [Authentik Enterprise License (`authentik/enterprise/LICENSE`)](https://github.com/goauthentik/authentik/blob/main/authentik/enterprise/LICENSE)
* [GHSA-jw8g-8f5p-9pwm (Flow Stages Skipped)](https://github.com/goauthentik/authentik/security/advisories/GHSA-jw8g-8f5p-9pwm)
* [GHSA-hp5v-fgcf-jhrh (Request Smuggling)](https://github.com/goauthentik/authentik/security/advisories/GHSA-hp5v-fgcf-jhrh)
* [GHSA-9r9v-255q-7ffr (K8s Outpost RCE)](https://github.com/goauthentik/authentik/security/advisories/GHSA-9r9v-255q-7ffr)
* [GHSA-g9hc-mm35-wh9v (SMS Recipient Override)](https://github.com/goauthentik/authentik/security/advisories/GHSA-g9hc-mm35-wh9v)
* [GHSA-pcqx-8jx6-68x4 (SAML Decompression)](https://github.com/goauthentik/authentik/security/advisories/GHSA-pcqx-8jx6-68x4)
* [GHSA-cxwx-9x59-28qm (`CVE-2026-94613`)](https://github.com/goauthentik/authentik/security/advisories/GHSA-cxwx-9x59-28qm)

---

## Cross-References

* [Authelia Dossier](../authelia/README.md)
* [Keycloak Dossier](../keycloak/README.md)
* [Dex Dossier](../dex/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
