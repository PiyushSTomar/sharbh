# Sharbh Enterprise Security and Pilot FAQ

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Active (M0 Enterprise Security and Pilot FAQ)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Business Model](./business.md) | [Diligence Guide](./diligence.md) | [Pilot Kit](./pilot.md) | [Venture Readiness](./venture.md) | [Sovereignty Defense](./sovereignty.md) | [Containment Proof](./proof.md) | [Dedicated Platforms](./platforms.md) | [Air-Gap Design](./airgap.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Trademarks](../TRADEMARKS.md) | [Governance](../GOVERNANCE.md) | [Workspace Rules](../AGENTS.md)

> [!NOTE]
> All revenue, pricing, seat, and pilot figures in this document represent a **Target Model — Pre-Revenue Hypothesis**. Sharbh claims zero revenue, zero ARR, and zero paid customers at version `0.0.1`. This document gives technical and commercial context, not formal legal advice.

---

## Overview

This FAQ answers common questions from Chief Information Security Officers (`CISOs`), platform engineers, and procurement teams during `M0` discovery calls.

```mermaid
flowchart LR
    Vendor["Sharbh Release Pipeline (Outbound Only)"] -->|"Signed .tar.zst, SBOM, VEX"| Mirror["Customer VPC or Air-Gap Mirror"]
    Mirror --> CI["Customer CI Policy Validator (cvc5)"]
    CI -->|"Unsigned artifact"| Sign["Org Approval Key (Offline or KMS)"]
    Sign --> MDM["Enterprise MDM (Jamf, Intune, Ansible)"]
    MDM --> Fleet["Apache-2.0 srxd Fleet (Zero Backflow)"]
```

---

## 1. Data Custody, Network Egress, and Air-Gap Operation

### Does Sharbh send source code, prompts, or API keys to Sharbh servers?

No. Under Enterprise contracts, zero customer source code, bearer keys, prompts, or telemetry leave customer infrastructure. The default mode (`AirgapLocal`) performs zero outbound network calls.

### How does Sharbh wrap third-party coding agents safely?

`srx scan --path .` audits ambient keys, `.env` presence, and `MCP` configs offline without secret reads. `srx init` creates a tighten-only `.srx/policy.cedar` and `.srx/config.toml` baseline. `srx wrap -- <cmd>` removes ambient provider keys from child process environments before execution. The local `srx-proxy` process (`ByoProxyInjected`) injects credentials only for pinned, receipted requests.

### How does Sharbh support air-gapped networks?

Isolated enclaves import signed `.tar.zst` archives across the boundary. Verification checks `The Update Framework (TUF)`, `Dead Simple Signing Envelope (DSSE)` signatures, and monotonic epoch counters. Failed checks keep the prior valid bundle active.

### What data enters a diagnostic bundle?

Run `srx diag bundle --via-daemon --out diag.json`. The file uses mode `0600` on Unix. It emits only version strings, platform identifiers, enum values, booleans, numeric counters, and SHA-256 digests. Free-form text, file paths, prompts, and secrets do not appear.

### Does `srx` require a vendor account or license telemetry?

No. The `Apache-2.0` runtime requires zero vendor accounts, zero cloud logins, and zero outbound license checks.

---

## 2. Policy Enforcement and Audit Evidence

### Can developers weaken organization security rules?

No. `ConfigLayer::OrgMdm` uses tighten-only precedence (`P-02`). On Unix, the loader requires owner `uid == 0` and forbids group or world write bits (`0o022`). On Windows, it requires `SYSTEM` or `Administrators` ownership and restrictive DACLs. Hostile repository configs cannot relax `OrgMdm` limits.

### How does policy approval stay separate from CI?

Stateless `cvc5` checks run inside existing customer CI and emit unsigned artifacts. An offline or protected organization approval key signs approved `OrgMdm` bundles. CI runners hold zero signing keys.

### How fast do MDM policy changes reach laptops?

Phase-1 MDM delivery uses standard check-in intervals (`15` minutes to `24+` hours). Sharbh states this limit plainly instead of claiming instant remote revocation.

### How are agent actions recorded for audits?

`srx-audit.db` stores seven append-only tables with hash chains and SQL `ABORT` triggers against updates or deletes. Run `srx audit report --via-daemon --json` for a live confinement summary.

### How do auditors verify exported evidence offline?

Run `srx audit export --via-daemon --format dsse-bundle --signing-key <key> --out proof.json` to emit a portable `in-toto` v1 `DSSE` bundle. Secret redaction scrubs canary tokens before signing. The bundle embeds `policy_bundle_sha256`, `org_mdm_sha256`, and `advisory_db_sha256` from the live daemon.

Auditors run `srx audit verify-bundle proof.json --verifying-key-hex <pk> --json` offline. The command checks the pinned key, payload signature, row digest, and prints the verified policy digests.

### How do pull requests carry verifiable agent provenance (`V-INV-21`)?

Run `srx audit pr-receipt --commit-oid <oid> --signing-key <key> --out pr-receipt.dsse.json` to emit a signed `https://sharbh.dev/attestation/agent-session/v1` receipt. The predicate enforces a strict metadata allowlist with zero raw prompts, zero file paths, zero source code, and zero personal data.

CI pipelines verify receipts offline with `srx verify pr-receipt pr-receipt.dsse.json --verifying-key-hex <pk> --expected-commit <oid> --require-pass --json`.

### How can FinOps teams measure local compute savings without vendor telemetry?

Run `srx audit roi --rate-card <file> --signing-key <key> --out roi.dsse.json` to compute a local 3-bucket receipt from `srx-audit.db`. The receipt reports `measured_direct_api_avoidance` (`API-Only Avoided Spend; Excludes Local Hardware/Power`), `measured_context_pruning_delta`, and unpriced `prevented_runaway_events_unpriced`. It sends zero telemetry, charges `0%` `BYOK` markup, and rejects unmeasured percentage claims (`P-06`).

---

## 3. Licensing, IP Cleanliness, and Zero-Entitlement Guarantee

### What license covers Sharbh, Shulni, and Prangri?

All three public repositories ship under sole `Apache-2.0` (`ADR-0019`). `SharbhDev/shulni` adds `Apache-2.0 WITH LLVM-exception` on `crates/sn-base`. Compiled `.sn` binaries and deployed `Prangri` devices carry zero royalties.

### Does Sharbh require a Contributor License Agreement (`CLA`)?

No. Open-source pull requests use Developer Certificate of Origin (`DCO`) 1.1 (`Signed-off-by:`). There is no relicensing CLA.

### Can Sharbh add secret DRM or expiry timers to the open core?

No. `cargo xtask validate` runs `check_zero_entitlement_boundary` across all `44` workspace crates and `14` excluded first-party crates. Sibling repositories `SharbhDev/shulni` and `SharbhDev/prangri` run the same check in `gates check`. CI rejects `sharbh-enterprise` dependencies and entitlement or metering tokens.

### What stays private in `SharbhDev/sharbh-enterprise`?

The private repository owns `srx-control`, `srx-mirror`, notarized air-gap archives, reachability-triaged `VEX` advisories, compliance crosswalks, and long-term support (`LTS`) branches. It consumes public `Apache-2.0` crates strictly one-way (`ADR-0020`).

### What happens if a customer stops paying?

Local `srxd`, active `OrgMdm` rules, emergency freeze commands, and `srx-audit.db` writes never stop. Perpetual `Apache-2.0` rights remain intact. [TRADEMARKS.md](../TRADEMARKS.md) reserves official brand names for signed Sharbh distributions.

---

## 4. Design Partner Pilot Scope, Pricing Model, and Commercial Terms

### What is included in a Design Partner pilot?

A `90-day` fixed-scope pilot targets `$15k–$50k` (`Target Model`), credited `100%` to Year-1 licensing. Support stays capped at `4` hours per week. `H1` deliverables include notarized bundles, weekly `srx-advisory.db`, Top-`15–25` `MCP` capability-pinned `Cedar`/digest data packs, and `SOC 2` `DSSE` export workflows. Permissive `ADD-CATALOG` binary rebuilds (`<= 15` servers, zero third-party IP indemnity) gate to `H2` at `>= $2M` ARR and `>= 2` FTEs.

### Is there a self-serve team plan (`SRX-TEAM`)?

`SRX-TEAM` (`$499/mo` or `$399/mo` annual flat up to `20` unique `90`-day committers, `1` enclave) gates to `H2` after `v0.1.0` GA and `>= 5` paid `H1` pilots. An external Merchant of Record bills on a disjoint origin and issues a CI pull token. This design keeps `0 B` JavaScript on `sharbh.dev` and zero runtime DRM inside `srxd`.

### Does Sharbh charge a markup on API tokens?

No. Sharbh charges `0%` markup on Bring Your Own Key (`BYOK`) and local open-weight models. Local workstation agents stay unlimited per licensed developer.

### How are enterprise seats counted and enforced?

Commercial contracts pair a Platform Base (by Isolated Security Enclaves) with tiered developer seat bands. For Customers `#1–#25`, enforcement uses annual purchase orders (`POs`) and private download credentials. Zero runtime license checks run on developer laptops.

### What legal and signing steps complete before Pilot `#1` signs?

Do not block `0.0.1` engineering on pre-revenue filings. Once Pilot `#1` signs a Letter of Intent (`LOI`), Sharbh executes the Pre-Pilot `#1` checklist in [business.md](./business.md): entity incorporation, Apple and Windows signing certificates, HSM/KMS release keys, `$2M+` Tech E&O and Cyber Liability insurance, source escrow for `srx-control`, export classification (`ECCN 5D002`), and the four-document legal kit.

### Does Sharbh sell through AWS Marketplace?

Pilots `#1–#3` close on direct ACH or wire PO. AWS Contract-Only Private Offers follow to support committed-spend drawdowns without outbound VPC `MeterUsage` calls (`OQ-B1`).

---

## 5. Bus Factor, Compliance, and Trinity Isolation

### How does Sharbh reduce solo-maintainer bus factor?

Automated `cargo xtask` checks keep builds reproducible without tribal knowledge. Enterprise contracts include reproducible source escrow. Revenue triggers a second-maintainer hire at three paid annual contracts.

### Does Sharbh hold FIPS 140-3 or `FedRAMP` today?

No. Sharbh does not claim Year-1 NIST CMVP FIPS 140-3 validation or `FedRAMP` authorization. Year-2+ FIPS builds (`aws-lc-rs/fips` or OS-native providers) wait for funded customer contracts (`OQ-B2`).

### Why do `Shulni` and `Prangri` exist alongside Sharbh?

Under the 90/10 priority rule ([venture.md](./venture.md)), Act-1 Sharbh holds `90%` of focus in stable Rust. `Shulni` and `Prangri` stay isolated in `Sharbh Labs` (`10%` budget) with zero Track A Cargo edges (`K-INV-15`). Zero paid `Shulni` or `Prangri` SKUs launch before `M4` proof gates record a `Measured` pass (`ADR-0009`, `ADR-0020`).

### How can an evaluator inspect Sharbh claims today?

Run the one-pass checks in [diligence.md](./diligence.md) against `SharbhDev/sharbh`: `cargo xtask docs check`, `cargo xtask research check`, `cargo xtask track check`, and `cargo xtask validate`. Live UDS end-to-end tests in `crates/srxd/tests/enterprise_e2e.rs` prove the CLI-to-daemon audit, diagnostic, and `DSSE` tamper checks.

---

## Strategic Framework Delegation

| Framework (`AGENTS.md` §3) | Single-Source Owner |
| :--- | :--- |
| **`SWOT Analysis`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) |
| **`STRIDE Threat Model`** | [business.md](./business.md), [sovereignty.md](./sovereignty.md), and [sharbh.md](./sharbh.md) |
| **`Competitive Positioning and TCO`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) |
| **`JTBD, Personas, and Switching Costs`** | [business.md](./business.md) and [gtm.md](./gtm.md) |
| **`Failure-Mode and Effects Analysis (FMEA)`** | [business.md](./business.md), [sovereignty.md](./sovereignty.md), and [sharbh.md](./sharbh.md) |
| **`Go-to-Market (GTM) Strategy`** | [gtm.md](./gtm.md) and [business.md](./business.md) |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This FAQ |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar authorization underpins `OrgMdm` policy bundles and `cvc5` pre-rollout checks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation anchors zero-custody containment answers. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` grounds offline `DSSE` audit evidence bundles and reproducible provenance. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground tighten-only `OrgMdm` ACLs and zero lockouts. |
