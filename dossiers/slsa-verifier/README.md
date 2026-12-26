# SLSA Verifier

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [slsa-framework/slsa-verifier](https://github.com/slsa-framework/slsa-verifier)
* **Access & License:** Archived open-source, **`Apache-2.0`** (`LICENSE`; **`archived: true`** upstream)
* **Language / Stack:** **Go** SLSA provenance verifier (`cli/`, `verifiers/`, `options/`, `register/`, `errors/`, `experimental/`, `actions/`, `docs/`, `Makefile`, `SHA256SUM.md`, `SECURITY.md`, `RELEASE.md`, `.slsa-goreleaser/`, `verify-release.sh`, `go.mod`, `go.sum`, `LICENSE`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **SLSA Verifier** (`slsa-framework/slsa-verifier`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `slsa-framework/slsa-verifier` | SPDX `Apache-2.0` | release `v2.7.1` | stars `350` | pushed `2026-12-02` | archived `true` | verified `2026-12-26` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Archived Go `slsa-verifier` CLI built from `cli/` and `verifiers/` (no longer actively maintained). |
| **TUI** | None | No built-in terminal UI. |
| **Desktop GUI** | None | Headless CLI tool. |
| **IDE** | None | No editor plugin inside the archived repository. |
| **Web** | None | No web interface. |
| **Mobile** | None | CI/CLI verifier only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Archived upstream status:** GitHub GraphQL reports **`isArchived: true`** on `slsa-framework/slsa-verifier` as of `2026-12-26` — strictly **`Disqualified`** under `AGENTS.md` Section 2 regardless of **`Apache-2.0`** licensing.
* **Verified repository scale:** `350` stars, `78` forks, and `119` open issues on `slsa-framework/slsa-verifier` (`main` branch).
* **Stale release line:** Latest release `v2.7.1` published `2025-06-27` (18 months before snapshot date; last push `2026-12-02`).
* **Release assets:** Root includes `SHA256SUM.md`, `.slsa-goreleaser/`, `download-artifacts.sh`, and `verify-release.sh`.

---

## Core Concepts and Technical Mechanisms

* **Lifecycle disqualification (`isArchived: true`):** Archived upstream repositories receive zero ongoing CVE patches, barring primary dependency linkage in Sharbh per `AGENTS.md` Section 2.
* **CLI entrypoint (`cli/`):** Dispatched provenance verification commands for artifacts, images, and npm/tarball packages.
* **Verifier registry (`verifiers/`, `register/`):** Implemented modular provenance checks registered by builder type and attestation format.
* **Verification options (`options/`):** Encoded expected source URI, branch, tag, and builder identity constraints.
* **Structured error taxonomy (`errors/`):** Standardized failure codes for mismatched provenance digests or untrusted builders.
* **Experimental features (`experimental/`):** Staged unstabilized verification checks before archival.
* **GitHub Actions integration (`actions/`):** Provided reusable CI workflow wrappers referencing the CLI.
* **Verification docs (`docs/`, `SHA256SUM.md`, `verify-release.sh`):** Documented self-verification steps for downloaded binaries.
* **Release automation (`RELEASE.md`, `.slsa-goreleaser/`):** Built SLSA-attested Go release artifacts.
* **Lint and dependency config (`.golangci.yml`, `.yamllint.yaml`, `renovate.json`, `requirements-lint.txt`):** Managed repo quality before archival.
* **Why Sharbh marks it Disqualified:** Although licensed **`Apache-2.0`**, `AGENTS.md` Section 2 disqualifies **archived** upstream repositories from runtime linkage; Sharbh relies on active **`Apache-2.0`** Sigstore verifiers (`Cosign`, `Rekor`, `Fulcio`) and pure-Rust `srx-verify` checks (`ADR-0008`).

```mermaid
flowchart LR
    Repo["slsa-verifier v2.7.1 (Archived Upstream)"] --> Gate["Sharbh Lifecycle Gate"]
    Gate --> Reject["Disqualified (Archived Repo Excluded)"]
    Sharbh["Sharbh / srx-verify (Pure Rust)"] --> Active["Active Apache-2.0 Verifiers"]
    Active --> Stack["Cosign + Rekor + Fulcio + Scorecard"]
```

---

## Release Notes and Feature Evolution

* **`v2.7.1` (`2025-06-27`, archived `true`, pushed `2026-12-02`, `350` stars, `Apache-2.0`):** Final published release before archival.
* **`v2.7.1-rc.2` (`2025-06-25`) and `v2.7.1-rc.1` (`2025-04-10`):** Final release candidates ahead of `v2.7.1`.
* **Maintenance halted:** Zero releases since mid-2025 and `119` unresolved open issues remain frozen in the archived repo.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config and build files:** `Makefile`, `.golangci.yml`, `.yamllint.yaml`, `SHA256SUM.md`, `SECURITY.md`, and `go.mod`.
* **Sharbh integration rule:** Zero runtime invocation, Go dependency, or Actions pinning inside Sharbh CI or `srx-verify`.
* **Keybindings:** None; archived headless CLI.

---

## Developer Workflow Analysis

1. **Block archived verifiers:** Reject `slsa-framework/slsa-verifier` dependencies and workflow pins during `srx-verify` / `Scorecard` checks.
2. **Use active Sigstore tooling:** Verify signed releases and provenance with active **`Apache-2.0`** `Cosign`, `Rekor`, and `Fulcio` (`Interop`).
3. **Keep Sharbh verification pure Rust:** Enforce repository gates, signatures, and checksums natively inside `srx-verify` (`ADR-0008`).
4. **Audit repo lifecycle status:** Track GitHub `isArchived` flags continuously so stale security tools are flagged early.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `350` stars, `78` forks, and `119` open issues on `slsa-framework/slsa-verifier` (`archived: true`).
* **Verification latency and binary RSS:** `Unmeasured` inside the Sharbh benchmark harness (excluded due to archival).
* **Open-issue ratio:** `119` open issues against `350` stars highlights unmaintained backlog at archival.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-26`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Unpatched dependency risk:** Archived repositories stop receiving Go dependency bumps and vulnerability fixes, making them dangerous inside security-critical verification pipelines.
* **Stale attestation formats:** SLSA v1/v2 spec updates are no longer reflected in frozen `v2.7.1` code.
* **User pain points:** Forced migration away from `slsa-verifier` actions and CLIs to actively maintained Sigstore/Cosign verifiers.

---

## Architectural Trade-offs and Limitations

* **Simple SLSA CLI vs. unmaintained archived codebase:** Easy historical ergonomics cannot justify trusting a frozen, archived verifier for supply-chain security.
* **Lifecycle exclusion:** Sharbh honors `Apache-2.0` clean provenance while rejecting archived tools per `AGENTS.md` Section 2.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Historical **`Apache-2.0`** reference for SLSA provenance checks (`v2.7.1`). | **Archived upstream** (`isArchived: true`); zero future CVE patches. |
| Clear `verifiers/`, `options/`, and `errors/` module boundaries. | Stale since `2025-06-27` with `119` frozen open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Concepts inform clean-room Rust attestation checks inside `srx-verify`. | Unpatched Go deps create supply-chain risk if still pinned in CI. |
| Clear migration signal pushes users toward `Cosign` + `Rekor` + `Fulcio`. | Legacy tutorials still recommend this archived CLI. |

* **Strategic takeaway:** Keep `SLSA Verifier` **`Disqualified`** due to upstream archival, and standardize external provenance verification on active **`Apache-2.0`** `Cosign`, `Rekor`, and `Fulcio`.

---

## Competitive Positioning and TCO

| Dimension | SLSA Verifier (`v2.7.1`) | Sigstore Rekor (`v1.6.6`) | Sigstore Fulcio (`v1.10.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` (**Archived**) | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Interop`** | Core platform |
| Maintenance status | Archived (`2025-06-27`) | Active (`2026-12-23`) | Active (`2026-12-22`) | Active |
| Primary role | Frozen SLSA CLI | Transparency log | OIDC code-sign CA | SSH-signed ADE (`srx-verify`) |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** High hidden migration/security cost from keeping an archived verifier pinned in CI pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants actively patched provenance verifiers — archived tools fail lifecycle gates automatically.
* **Release developer:** Wants clear migration guidance from archived `actions/` to active `Cosign` + `Rekor` workflows.
* **Compliance operator:** Wants documented archival status preventing stale dependencies from entering audits.
* **Switching costs and lock-in:** Low — replacing CLI flags with active Sigstore verification requires only small CI workflow edits.

---

## STRIDE Threat Model

| Category | Risk in SLSA Verifier (`v2.7.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stale verifier misses modern builder identity checks | Use active `Cosign` / `Fulcio` / `Rekor` |
| **Tampering** | Unpatched Go dependency flaw compromises verifier | Block archived repos in `srx-verify` |
| **Repudiation** | Frozen attestation schema drops new claims | Verify modern signed records inside `srx-verify` |
| **Information Disclosure** | Outdated transitive libraries expose host env | Remove archived binaries from CI runners |
| **Denial of Service** | Unmaintained parser fails on valid new bundles | Keep pure-Rust checks actively maintained |
| **Elevation of Privilege** | False-pass bug in archived verifier logic | Fail closed and migrate to active tools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched CVE in archived CLI | Critical | Medium | Compromised verification gate | `isArchived` / Scorecard check | Replace with active `Cosign`/`Rekor` |
| Legacy CI action still pinned | High | Medium | Silent verification drift | Repo workflow audit | Migrate workflow to active verifier |
| New attestation format rejected | Medium | High | Broken release verification | CI failure | Switch to active maintained verifier |
| False security confidence | High | Medium | Unnoticed stale trust chain | Lifecycle policy review | Enforce `AGENTS.md` archival gate |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Historically targeted SLSA Level 3 adopters verifying GitHub Actions/builder provenance. |
| **Positioning & Messaging** | Marketed "Verify provenance from SLSA compliant builders" (now archived upstream). |
| **Distribution & Acquisition Channels** | Archived read-only at `slsa-framework/slsa-verifier` (`350` stars); no active releases. |
| **Pricing, Packaging & Monetization** | Free archived **`Apache-2.0`** OSS (`$0`); no active commercial backing. |
| **Sales Motion & Adoption Loop** | Historical reference superseded by unified Sigstore/Cosign verification tooling. |
| **Ecosystem, Partnerships & Moats** | SLSA framework heritage, now redirected toward actively maintained Sigstore tools. |
| **Retention, Expansion & Risks** | Zero ongoing maintenance — active retention poses security risk. |

### Sharbh Counter-GTM Playbook

* **Lifecycle-checked tooling:** Disqualify archived repos automatically even when permissively licensed (`AGENTS.md` Section 2).
* **Active Sigstore interop:** Verify external provenance with active **`Apache-2.0`** `Cosign`, `Rekor`, and `Fulcio` (`ADR-0008`).
* **Pure-Rust native verification:** Run Sharbh repository checks and SSH signature verification natively inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SLSA Verifier Effective Today

* Remains a clean historical **`Apache-2.0`** reference (`350` stars, `v2.7.1`) showing modular `verifiers/`, `options/`, and `errors/` provenance architecture — though now **archived upstream**.

### 2. How Sharbh Outperforms or Uses It

* **Strictly Disqualified:** Zero runtime linkage or CI action pinning enters Sharbh due to **`isArchived: true`** (`AGENTS.md` Section 2).
* **Active provenance interop:** Uses actively maintained **`Apache-2.0`** `Cosign`, `Rekor`, and `Fulcio` inside `srx-verify` (`ADR-0008`).
* **Live lifecycle tracking:** Flags archived upstream dependencies continuously via `github-graphql` and `OpenSSF Scorecard`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Depending on an archived, unpatched repository inside a security-verification path.
* Freezing attestation verification on 2025-era schemas (`v2.7.1`).
* Leaving legacy CI actions pinned after upstream deprecation.

---

## Primary Sources

* [slsa-framework/slsa-verifier Repository (Archived, Apache-2.0)](https://github.com/slsa-framework/slsa-verifier)
* [SLSA Verifier `v2.7.1` Release Notes](https://github.com/slsa-framework/slsa-verifier/releases/tag/v2.7.1)
* [SLSA Verifier `SECURITY.md`](https://github.com/slsa-framework/slsa-verifier/blob/main/SECURITY.md)

---

## Cross-References

* [Sigstore Rekor Dossier](../rekor/README.md)
* [Sigstore Fulcio Dossier](../fulcio/README.md)
* [OpenSSF Scorecard Dossier](../scorecard/README.md)
* [Cosign Dossier](../cosign/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
