# Sigstore Fulcio

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [sigstore/fulcio](https://github.com/sigstore/fulcio)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** OIDC-backed short-lived code-signing CA (`cmd/`, `pkg/`, `internal/`, `config/`, `docs/`, `examples/`, `test/`, `tools/`, `third_party/`, `release/`, `hack/`, `main.go`, `fulcio.proto`, `fulcio.swagger.json`, `fulcio_legacy.proto`, `Dockerfile`, `Dockerfile.dex-idp`, `Dockerfile.tesseract`, `Dockerfile.zizmor`, `docker-compose.yml`, `FEATURES.md`, `DEPRECATIONS.md`, `AGENTS.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sigstore Fulcio** (`sigstore/fulcio`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/fulcio` | SPDX `Apache-2.0` | release `v1.10.2` | stars `911` | pushed `2026-12-22` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `fulcio-server` Go binary built from `main.go` and `cmd/` serving gRPC and HTTP CA endpoints. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless Certificate Authority service. |
| **IDE** | Partial | Ships `fulcio.proto`, `fulcio.swagger.json`, `examples/`, and `AGENTS.md`. |
| **Web** | None | API-first CA service without a bundled web admin console. |
| **Mobile** | None | Server-side PKI component only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `911` stars, `202` forks, and `30` open issues on `sigstore/fulcio` (`main` branch).
* **OIDC & CT log fixtures:** Root ships `Dockerfile.dex-idp`, `Dockerfile.tesseract`, `Dockerfile.zizmor`, and `docker-compose.yml`.
* **API specs:** Includes both current (`fulcio.proto`, `fulcio.swagger.json`) and legacy (`fulcio_legacy.proto`, `fulcio_legacy.swagger.json`) contracts.
* **Release cadence:** Latest `v1.10.2` (`2026-11-22`), preceded by `v1.10.1` (`2026-11-16`) and `v1.10.0` (`2026-11-09`).

---

## Core Concepts and Technical Mechanisms

* **OIDC-to-X.509 code-signing CA (`pkg/`, `internal/`):** Mints short-lived code-signing certificates bound directly to verified OIDC identity claims.
* **Server CLI entrypoint (`main.go`, `cmd/`):** Starts gRPC/HTTP CA listeners, issuer configuration loaders, and CA signer wiring.
* **Protobuf and Swagger APIs (`fulcio.proto`, `fulcio.swagger.json`, `fulcio_legacy.proto`, `fulcio_legacy.swagger.json`):** Publishes typed RPC and REST signing interfaces.
* **Identity provider configuration (`config/`, `Dockerfile.dex-idp`):** Configures trusted OIDC issuers and supports local Dex-based testing.
* **Certificate transparency integration (`Dockerfile.tesseract`):** Supports CT log fixtures validating signed certificate issuance logs.
* **Example and test suites (`examples/`, `test/`, `codecov.yml`):** Covers issuance flows, issuer claim extensions, and edge-case validation.
* **Third-party & helper tooling (`third_party/`, `tools/`, `hack/`):** Holds generated code dependencies and repository scripts.
* **Release automation (`.goreleaser.yml`, `release/`, `Dockerfile.zizmor`, `.golangci.yml`):** Publishes Go artifacts with Actions security scanning.
* **Lifecycle docs (`FEATURES.md`, `DEPRECATIONS.md`, `CHANGELOG.md`, `docs/`):** Tracks API deprecations and supported claim extensions.
* **Paired with `Rekor` and `Cosign`:** Forms Sigstore's keyless signing triangle (OIDC identity -> Fulcio cert -> Rekor transparency proof).
* **Why Sharbh uses it as Interop:** Sharbh uses local SSH signing natively for repository commits and tags (`tag.gpgsign=true`). It interops optionally with **`Apache-2.0`** `Fulcio` certificate chains inside `srx-verify` when verifying external Sigstore-signed artifacts (`ADR-0008`).

```mermaid
flowchart LR
    OIDC["OIDC Issuer (CI / IdP)"] --> Fulcio["fulcio-server (cmd/ + pkg/)"]
    Fulcio --> Cert["Short-Lived X.509 Cert"]
    Cert --> Rekor["Rekor Transparency Log"]
    Sharbh["Sharbh / srx-verify (Pure Rust)"] --> Verify["Verify Cert Chain + OIDC Claims"]
    Cert --> Verify
    Rekor --> Verify
```

---

## Release Notes and Feature Evolution

* **`v1.10.2` (`2026-11-22`, pushed `2026-12-22`, `911` stars, `Apache-2.0`):** Latest patch release on the `v1.10.x` line (`sigstore/fulcio`).
* **`v1.10.1` (`2026-11-16`) and `v1.10.0` (`2026-11-09`):** Steady weekly maintenance cadence.
* **Very low open-issue backlog:** Only `30` open issues across `911` stars shows clean focus and stability.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `config/`, `fulcio.proto`, `fulcio.swagger.json`, `docker-compose.yml`, `.goreleaser.yml`, and `Makefile`.
* **Security controls:** Strictly allowlist trusted OIDC issuer URLs and subject regexes during verification, keep root CA private keys inside HSM/KMS (or `srx-vault` for test labs), and pin CA roots inside `srx-verify`.
* **Keybindings:** None; headless CA server.

---

## Developer Workflow Analysis

1. **Keep Sharbh signing SSH-native:** Sign commits and release tags with local SSH keys (`ADR-0008`).
2. **Verify OIDC claims strictly:** When verifying external Fulcio-signed artifacts inside `srx-verify`, always pin both `--issuer` and exact subject identity (never accept bare "valid signature").
3. **Cross-check transparency logs:** Require matching `Rekor` inclusion proofs since Fulcio certs are intentionally short-lived.
4. **Isolate private CA ops:** Never embed test Fulcio CA private keys inside developer repos or agent sandboxes.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `911` stars, `202` forks, and `30` open issues on `sigstore/fulcio` (`Apache-2.0`).
* **Cert issuance latency and server RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **CT log submission latency:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Overbroad identity verification:** Checking only that a certificate chains to Fulcio without verifying OIDC issuer and subject allows any authenticated attacker to sign a lookalike artifact.
* **Root CA blast radius:** Compromise of a self-hosted Fulcio CA root allows forging code-signing certificates for any configured issuer.
* **User pain points:** Self-hosting requires OIDC providers, HSM/KMS key protection, and CT log wiring (`Dockerfile.tesseract`).

---

## Architectural Trade-offs and Limitations

* **Keyless OIDC UX vs. issuer & CT dependency:** Eliminating long-lived developer keys reduces key-leak risk, yet shifts trust onto OIDC providers and CT/transparency logs.
* **External CA service vs. local SSH signing:** Sharbh keeps local git workflows offline and SSH-signed while interoperating read-only with `Fulcio` chains inside `srx-verify`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** Sigstore CA (`911` stars, `30` issues, `v1.10.2`). | Self-hosting needs OIDC IdP, KMS/HSM, and CT log ops. |
| Clean `fulcio.proto`, `fulcio.swagger.json`, and `Dockerfile.zizmor` hygiene. | Short-lived certs fail verification without `Rekor` proof context. |

| Opportunities | Threats |
| :--- | :--- |
| Core pillar of keyless supply-chain signing alongside `Cosign` and `Rekor`. | Weak caller verification (missing issuer/subject pins) breaks security. |
| Short-lived cert pattern informs clean-room credential architecture. | Air-gapped orgs prefer offline SSH or hardware-key signing. |

* **Strategic takeaway:** Keep Sharbh signing offline SSH-native, and interop read-only with **`Apache-2.0`** `Fulcio` cert chains inside `srx-verify` with strict issuer + subject pinning.

---

## Competitive Positioning and TCO

| Dimension | Fulcio (`v1.10.2`) | Rekor (`v1.6.6`) | SLSA Verifier (`v2.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | `Apache-2.0` (**Archived**) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Primary role | OIDC code-sign CA | Transparency log | SLSA verifier (legacy) | SSH-signed ADE (`srx-verify`) |
| Runtime | Go + OIDC IdP | Go + Trillian + DB | Archived Go CLI | Pure Rust |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost (public Sigstore CA free); self-hosting funds KMS/HSM, OIDC IdP, and CT log operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants keyless short-lived code-signing certificates eliminating long-lived CI private keys.
* **Release developer:** Wants automated OIDC-bound artifact signing from CI pipelines (`fulcio.proto`).
* **Compliance operator:** Wants verifiable identity claims chained to pinned CA roots and `Rekor` logs.
* **Switching costs and lock-in:** Low — standard X.509 certificates and `fulcio.proto` specs keep migration straightforward.

---

## STRIDE Threat Model

| Category | Risk in Fulcio (`v1.10.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Attacker uses own OIDC identity to sign lookalike | Pin exact OIDC issuer and subject in `srx-verify` |
| **Tampering** | Compromised OIDC IdP mints unauthorized cert | Restrict trusted issuers inside `config/` |
| **Repudiation** | Missing issuance transparency log | Require matching `Rekor` inclusion proof |
| **Information Disclosure** | Public certs expose CI emails/workflow refs | Use private signing or redacted identities |
| **Denial of Service** | Public CA outage halts keyless CI releases | Keep local SSH signing unaffected offline |
| **Elevation of Privilege** | Test CA root trusted in production verifier | Isolate test roots strictly away from `srx-verify` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing issuer/subject pin | Critical | High | Any valid OIDC user impersonates | `srx-verify` policy check | Enforce exact issuer + subject match |
| Self-hosted CA root leak | Critical | Low | Full signing impersonation | HSM audit alert | Revoke CA root and redistribute trust |
| Public CA endpoint outage | Medium | Medium | CI release signing stalls | Client timeout | Retry or use offline fallback |
| API deprecation break (`fulcio_legacy.proto`) | Low | Medium | Client RPC failure | `DEPRECATIONS.md` review | Migrate client to `fulcio.proto` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source projects, CI platforms, and enterprises adopting keyless Sigstore artifact signing. |
| **Positioning & Messaging** | Markets "Sigstore OIDC PKI." |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/fulcio` (`911` stars), public Sigstore infra, and Go/OCI releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); public instance supported by OpenSSF/Sigstore community. |
| **Sales Motion & Adoption Loop** | Eliminating static CI signing keys drives rapid adoption alongside `Cosign` and `Rekor`. |
| **Ecosystem, Partnerships & Moats** | Core OpenSSF/Sigstore pillar with clean **`Apache-2.0`** governance and `30` open issues. |
| **Retention, Expansion & Risks** | CI identity policies retain adopters; metadata privacy and air-gapped constraints persist. |

### Sharbh Counter-GTM Playbook

* **Offline SSH signing first:** Keep Sharbh commits and release tags signed locally with zero external CA dependency (`ADR-0008`).
* **Strict identity pinning:** Verify external Fulcio certs inside `srx-verify` only when exact OIDC issuer + subject match.
* **Vaulted lab isolation:** Keep any private test CA keys strictly in `srx-vault` and out of production trust stores.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sigstore Fulcio Effective Today

* Offers a clean **`Apache-2.0`** OIDC-to-X.509 code-signing CA (`911` stars, `v1.10.2`, `30` issues) forming the keyless core of Sigstore alongside `Rekor` and `Cosign`.

### 2. How Sharbh Outperforms or Uses It

* **Optional provenance interop:** Verifies external `Fulcio` certificate chains read-only inside `srx-verify` with strict issuer/subject pinning (`ADR-0008`).
* **Zero online CA dependency:** Keeps Sharbh's own commit and tag signing offline via SSH.
* **Strict root isolation:** Prevents test CA roots or private keys from leaking into production verifiers (`srx-vault`).

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Verifying bare certificate validity without strict OIDC issuer and subject pinning.
* Depending on internet-facing OIDC/CA services for local developer commit signing.
* Exposing CI identity metadata publicly by default without opt-in privacy notice.

---

## Primary Sources

* [sigstore/fulcio Repository (Apache-2.0)](https://github.com/sigstore/fulcio)
* [Fulcio `v1.10.2` Release Notes](https://github.com/sigstore/fulcio/releases/tag/v1.10.2)
* [Fulcio `fulcio.proto`](https://github.com/sigstore/fulcio/blob/main/fulcio.proto)

---

## Cross-References

* [Sigstore Rekor Dossier](../rekor/README.md)
* [SLSA Verifier Dossier](../slsa-verifier/README.md)
* [OpenSSF Scorecard Dossier](../scorecard/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
