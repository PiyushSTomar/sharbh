# Sigstore Rekor

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [sigstore/rekor](https://github.com/sigstore/rekor) *(`sigstore.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`)
* **Language / Stack:** **Go** software supply-chain transparency log (`cmd/`, `pkg/`, `internal/`, `config/`, `tests/`, `scripts/`, `release/`, `hack/`, `openapi.yaml`, `rekor-server.yaml`, `types.md`, `oid-info.md`, `FEATURES.md`, `DEPRECATIONS.md`, `Dockerfile`, `Dockerfile.trillian-log-server`, `Dockerfile.trillian-log-signer`, `Dockerfile.zizmor`, `docker-compose.yml`, `e2e-test.sh`, `AGENTS.md`, `MAINTAINERS.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sigstore Rekor** (`sigstore/rekor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/rekor` | SPDX `Apache-2.0` | release `v1.6.6` | stars `1,259` | pushed `2026-12-23` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `rekor-cli` and `rekor-server` Go binaries built from `cmd/` for log queries and server operation. |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless transparency log service and CLI. |
| **IDE** | Partial | Ships `openapi.yaml`, `types.md`, `oid-info.md`, and `AGENTS.md`. |
| **Web** | None | API-first server without a bundled web console inside `sigstore/rekor`. |
| **Mobile** | None | Server/CLI verification service only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,259` stars, `240` forks, and `61` open issues on `sigstore/rekor` (`main` branch).
* **Trillian backend stack:** Root includes `Dockerfile.trillian-log-server`, `Dockerfile.trillian-log-signer`, `rekor-server.yaml`, and `docker-compose.yml`.
* **Security workflow scan:** Ships `Dockerfile.zizmor` alongside `.golangci.yml` and `.goreleaser.yml`.
* **Release cadence:** Latest `v1.6.6` (`2026-12-14`), preceded by `v1.6.5` (`2026-11-22`) and `v1.6.4` (`2026-11-22`).

---

## Core Concepts and Technical Mechanisms

* **Merkle transparency log (`pkg/`, `internal/`):** Records signed software metadata in an immutable append-only log with cryptographic inclusion proofs.
* **Server and CLI binaries (`cmd/`):** Hosts `rekor-server` REST endpoints and `rekor-cli` verification/lookup utilities.
* **OpenAPI contract (`openapi.yaml`, `Makefile.swagger`):** Defines machine-readable REST endpoints for log entry submission and proof verification.
* **Pluggable entry types (`types.md`, `oid-info.md`):** Documents supported signature/attestation record schemas and object identifiers.
* **Trillian log integration (`Dockerfile.trillian-log-server`, `Dockerfile.trillian-log-signer`, `config/`):** Connects Rekor frontends to backing Merkle tree log and signer services.
* **Local test stacks (`docker-compose.yml`, `docker-compose.test.yml`, `docker-compose.backfill-test.yml`, `docker-compose.debug.yml`):** Supports local integration and backfill testing.
* **End-to-end verification (`tests/`, `e2e-test.sh`):** Exercises submission, inclusion proof checks, and log consistency.
* **Governance and lifecycle (`MAINTAINERS.md`, `OWNERS.md`, `FEATURES.md`, `DEPRECATIONS.md`, `CHANGELOG.md`):** Tracks Sigstore ownership and feature evolution.
* **Release and CI tooling (`.goreleaser.yml`, `release/`, `hack/`, `scripts/`, `Dockerfile.zizmor`):** Automates Go releases and GitHub Actions security checks.
* **PubSub emulator fixture (`Dockerfile.pubsub-emulator`):** Tests asynchronous eventing paths in local verification.
* **Why Sharbh uses it as Interop:** Sharbh signs commits and release tags natively with SSH (`tag.gpgsign=true`). It interops optionally with **`Apache-2.0`** `Rekor` transparency logs inside `srx-verify` when auditing external Sigstore-signed artifacts (`ADR-0008`).

```mermaid
flowchart LR
    Sharbh["Sharbh / srx-verify (Pure Rust)"] --> API["rekor openapi.yaml REST API"]
    API --> Server["rekor-server (cmd/ + pkg/)"]
    Server --> Types["types.md Entry Validation"]
    Server --> Trillian["Trillian Log Server + Signer"]
    Trillian --> Proof["Merkle Inclusion Proof"]
    Fulcio["Fulcio OIDC Certs"] --> Server
```

---

## Release Notes and Feature Evolution

* **`v1.6.6` (`2026-12-14`, pushed `2026-12-23`, `1,259` stars, `Apache-2.0`):** Latest patch release on the `v1.6.x` series (`sigstore/rekor`).
* **`v1.6.5` (`2026-11-22`) and `v1.6.4` (`2026-11-22`):** Steady maintenance keeping the transparency log hardened and current.
* **Low open-issue backlog:** Only `61` open issues across `1,259` stars reflects mature focused engineering.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `rekor-server.yaml`, `openapi.yaml`, `config/`, `docker-compose.yml`, `.goreleaser.yml`, and `Makefile`.
* **Security controls:** Pin trusted transparency log public keys and shard IDs explicitly, never submit workspace secrets to public Rekor logs, and store private signing keys inside `srx-vault`.
* **Keybindings:** None; headless REST server and CLI.

---

## Developer Workflow Analysis

1. **Keep Sharbh commits SSH-signed:** Sign repository commits and tags natively with local SSH keys (`ADR-0008`).
2. **Verify external Sigstore bundles:** Query `Rekor` inclusion proofs read-only via `srx-verify` when auditing third-party binaries or OCI images.
3. **Never leak private metadata:** Public Rekor entries are permanent and globally readable — never log internal hostnames or secret emails unintentionally.
4. **Pin trust roots:** Verify log public keys and checkpoint signatures before trusting returned proofs.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,259` stars, `240` forks, and `61` open issues on `sigstore/rekor` (`Apache-2.0`).
* **Proof verification latency and server RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Trillian backfill throughput:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **Permanent public ledger risk:** Submitting private repo metadata, email addresses, or artifact hashes to public Rekor instances leaks data permanently.
* **Self-hosting complexity:** Operating Rekor plus Trillian log server, signer, and backing database requires non-trivial ops overhead.
* **User pain points:** Air-gapped environments require private Rekor mirrors or offline bundle verification, plus careful checkpoint/trust-root rotation.

---

## Architectural Trade-offs and Limitations

* **Immutable tamper-evident log vs. privacy & ops weight:** Append-only Merkle proofs prevent silent re-signing, yet public logs expose metadata permanently and self-hosting needs Trillian + DB.
* **External transparency service vs. SSH commit signing:** Sharbh keeps local git verification lightweight and SSH-native while using `Rekor` strictly as an **`Interop`** verifier.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`Apache-2.0`** Sigstore core (`1,259` stars, `61` issues, `v1.6.6`). | Self-hosting requires Trillian log server, signer, and database ops. |
| Clean `openapi.yaml`, `types.md`, and `Dockerfile.zizmor` hygiene. | Public Rekor logs expose submitted metadata permanently. |

| Opportunities | Threats |
| :--- | :--- |
| Natural partner to `Cosign` and `Fulcio` inside `srx-verify`. | Air-gapped orgs hesitate to call public internet transparency logs. |
| Standardized Merkle inclusion proofs strengthen supply-chain audits. | Metadata privacy leaks surprise teams expecting private signing. |

* **Strategic takeaway:** Keep Sharbh signing SSH-native and local-first, and interop read-only with **`Apache-2.0`** `Rekor` logs inside `srx-verify` for external Sigstore artifacts.

---

## Competitive Positioning and TCO

| Dimension | Rekor (`v1.6.6`) | Fulcio (`v1.10.2`) | SLSA Verifier (`v2.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | `Apache-2.0` (**Archived**) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** | Core platform |
| Primary role | Transparency log | OIDC code-sign CA | SLSA verifier (legacy) | SSH-signed ADE (`srx-verify`) |
| Runtime | Go + Trillian + DB | Go + OIDC IdP | Archived Go CLI | Pure Rust |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license cost (public Sigstore instance free); self-hosting funds Trillian compute, database storage, and key operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants tamper-evident inclusion proofs confirming external artifacts were signed within valid key lifetimes.
* **Release developer:** Wants standardized `openapi.yaml` logging paired with `Cosign` and `Fulcio`.
* **Compliance operator:** Wants auditable append-only provenance logs without vendor lock-in.
* **Switching costs and lock-in:** Low — OpenAPI contracts and standard Sigstore bundles allow verification against private or public logs.

---

## STRIDE Threat Model

| Category | Risk in Rekor (`v1.6.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue transparency log returns fake proofs | Pin trusted log public keys inside `srx-verify` |
| **Tampering** | Split-view attack against log checkpoint | Require signed checkpoints and trusted roots |
| **Repudiation** | Missing record of signing timestamps | Cross-check Rekor inclusion proof against cert validity |
| **Information Disclosure** | Internal metadata posted to public Rekor | Never upload private repo data to public logs |
| **Denial of Service** | Public log outage stalls CI verification | Support offline Sigstore bundles and local cache |
| **Elevation of Privilege** | Compromised signer key writes invalid tree | Isolate private signing keys strictly in `srx-vault` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Private metadata leaked publicly | High | Medium | Permanent metadata disclosure | Pre-submit policy check | Restrict public uploads; rotate exposed IDs |
| Trust-root key rotation missed | High | Low | Verification rejects valid artifacts | `srx-verify` expiry check | Refresh signed TUF/trust root cleanly |
| Log endpoint unreachable | Medium | Medium | Online verification blocked | Client timeout | Verify offline inclusion bundle or fail closed |
| Trillian DB lag/outage | High | Low | Self-hosted log writes stall | Health probe alert | Restore DB replica and verify tree head |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source ecosystems, cloud-native maintainers, and enterprises adopting Sigstore signing. |
| **Positioning & Messaging** | Markets "Software Supply Chain Transparency Log." |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/rekor` (`1,259` stars), `sigstore.dev`, Docker, and public Sigstore infra. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); public instance supported by OpenSSF/Sigstore community. |
| **Sales Motion & Adoption Loop** | Keyless `Cosign` + `Fulcio` adoption naturally pulls verification flows through `Rekor`. |
| **Ecosystem, Partnerships & Moats** | De facto open-source transparency log standard under OpenSSF/Sigstore governance. |
| **Retention, Expansion & Risks** | Deep bundle integration retains adopters; air-gapped metadata privacy concerns limit default uploads. |

### Sharbh Counter-GTM Playbook

* **Private-by-default signing:** Use local SSH commit/tag signing natively without posting private metadata to public logs (`ADR-0008`).
* **Read-only verification interop:** Verify third-party **`Apache-2.0`** Sigstore bundles inside `srx-verify` with pinned trust roots.
* **Offline bundle resilience:** Never block local ADE work on external transparency-log availability.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sigstore Rekor Effective Today

* Provides the standard **`Apache-2.0`** Merkle transparency log (`1,259` stars, `v1.6.6`, `61` issues) with `openapi.yaml`, `types.md`, and Trillian backing.

### 2. How Sharbh Outperforms or Uses It

* **Optional provenance interop:** Verifies external `Rekor` inclusion proofs read-only inside `srx-verify` (`ADR-0008`).
* **Zero public-log leak risk:** Keeps Sharbh's own commits and release tags SSH-signed locally without mandatory public uploads.
* **Fail-closed root pinning:** Validates pinned trust roots and keeps signing credentials isolated in `srx-vault`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing private developer metadata on globally readable public transparency logs.
* Operating Trillian, signer, and SQL database clusters just to verify local commits.
* Blocking local builds when remote transparency-log endpoints are offline.

---

## Primary Sources

* [sigstore/rekor Repository (Apache-2.0)](https://github.com/sigstore/rekor)
* [Sigstore Official Site](https://sigstore.dev)
* [Rekor `v1.6.6` Release Notes](https://github.com/sigstore/rekor/releases/tag/v1.6.6)
* [Rekor `openapi.yaml`](https://github.com/sigstore/rekor/blob/main/openapi.yaml)

---

## Cross-References

* [Sigstore Fulcio Dossier](../fulcio/README.md)
* [SLSA Verifier Dossier](../slsa-verifier/README.md)
* [OpenSSF Scorecard Dossier](../scorecard/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
