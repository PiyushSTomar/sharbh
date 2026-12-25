# Sharbh M0 CISO Discovery Guide and 90-Second Angel Diligence Brief

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active (M0 Buyer Discovery and Technical Diligence)
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Venture Readiness](./venture.md) | [Business Model](./business.md) | [Containment Proof](./proof.md) | [Enterprise FAQ](./faq.md) | [Pilot Kit](./pilot.md) | [Pitch Deck](./pitch.md) | [GTM Strategy](./gtm.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Web Platform](./portal.md) | [Sovereignty Defense](./sovereignty.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Workspace Rules](../AGENTS.md)

> [!NOTE]
> All revenue, seat, pilot, and cash figures in this document represent a **Target Model — Pre-Revenue Hypothesis**. Sharbh claims zero revenue, zero ARR, and zero paid customers at version `0.0.1`.

---

## Overview

This document gives two operational tools for `M0`–`M1` validation of the **Sharbh Trika**:

1. **A 90-second technical diligence checklist** for angel investors and technical advisors. Every row points to a reproducible command or a checked-in repository artifact.
2. **A structured `M0` discovery guide** for `10–15` Chief Information Security Officers (`CISOs`) and platform engineering leaders.

This document does not duplicate commercial pricing, legal terms, or milestone tables. See [business.md](./business.md) for pricing and legal setup, and [venture.md](./venture.md) for `M0`–`M4` proof gates.

```mermaid
flowchart LR
    L["1. License and DCO (ADR-0019)"] --> W["2. K-INV-15 0-Edge Wall"]
    W --> P["3. Signed bench-hooks Receipt"]
    P --> H["4. Docs and Research Checks"]
    H --> C["5. Pillar 1 Boundary (business.md)"]
```

---

## 90-Second Technical Angel Diligence Checklist

Run these eight checks against `SharbhDev/sharbh` to verify governance, isolation, and release discipline directly from code (an optional zero-JS informational thesis page also sits at `sharbh.dev/investors/` per [pitch.md](./pitch.md)).

| Check | Command or Artifact | Pass Criterion | Primary Source |
| :--- | :--- | :--- | :--- |
| **Sole `Apache-2.0` and Zero CLA** | [LICENSE](../LICENSE), [DCO](../DCO), [ADR-0019](../adr/0019-licensing.md), `cargo xtask validate` | Core uses sole `Apache-2.0` (`sn-base` uses `Apache-2.0 WITH LLVM-exception`). DCO uses `Signed-off-by:`. Validator runs `check_zero_entitlement_boundary`. | [ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md) |
| **90/10 Trika and `K-INV-15` Wall** | `cargo tree` loop in [.github/workflows/ci.yml](../.github/workflows/ci.yml) | Zero Cargo edges run from all `44` Track A crates to `srx-sn`, `sn-base`, `sn-sys`, `pn-sbc`, or `srx-pqc-sys`. Track A stays Rust permanently. | [ADR-0009](../adr/0009-shulini.md) |
| **Reproducible `M1` Proof Pipeline** | `cargo xtask bench hooks --skip-build --bin-dir <dist> --json --out <path>` and `ssh-keygen -Y verify` | `hello_tax_tokens < 1000`, `verify_self_test == "pass"`, and valid `SHA256SUMS.sig`. Output renders at `sharbh.dev/benchmarks/` and `sharbh.dev/labs/`. | [portal.md](./portal.md) |
| **Offline 4-Layer Containment Proof** | `srx verify drill --keep-evidence ./proof` and `srx audit verify-bundle ./proof/audit.dsse.json --verifying-key-hex <pk>` | `passed == true`, `canary_leaked_bytes == 0`, honest OS `egress_enforcement` tier, and `pinned_key_verified == true`. Simulated traces run on [Attack vs. Contain](https://sharbh.dev/contain/). | [proof.md](./proof.md) |
| **Offline FinOps ROI & `V-INV-21` PR Provenance** | `srx audit pr-receipt`, `srx verify pr-receipt --require-pass`, `srx policy import`, `srx audit roi --cost-center <id>`, `srx audit verify-bundle`, `cargo xtask enterprise readiness --skip-drill --json`, `cargo test -p srx --test enterprise_cli`, `cargo test -p srxd --test enterprise_e2e`, and `cargo test -p srx-llm --test pricing_cli` | `21/21` `enterprise_cli`, `15/15` `enterprise_e2e`, and `2/2` `pricing_cli` tests pass; `9/9` public seams and `0` entitlement violations verify via `cargo xtask enterprise readiness`; `SEAM-04` `srx_finops_v1` ROI bundles verify offline with `telemetry_sent == false`. | [pilot.md](./pilot.md), [enterprise.md](./enterprise.md) |
| **Wave 0 Stop-Loss Honesty (`M4`)** | `cargo xtask sn probe`, `cargo xtask sn bench`, and [m4-track-b.yml](../.github/workflows/m4-track-b.yml) | Reports tri-state status (`Measured`, `Blocked_MissingPrereq`, or `Failed`). Quarterly `M4` runner uses `--require-hardware` and `--require-models`. | [venture.md](./venture.md) |
| **Hygiene and Epistemic Citations** | `cargo xtask docs check && cargo xtask research check && cargo xtask validate` | Zero drift across `44` crates, `27` ADRs, `15` principles, and `10` specs. All catalog papers stay cited. | [research/README.md](../research/README.md) |
| **Commercial Pillar 1 and Bus Factor** | [business.md](./business.md) and [venture.md](./venture.md) | Separate private `SharbhDev/sharbh-enterprise` provides **Self-Hosted / Customer-VPC Deployment**. Contracts include source escrow. Revenue triggers a second-maintainer hire at three annual contracts. | [business.md](./business.md), [ADR-0020](../adr/0020-commercial.md) |

### One-Pass Local Verification

Run these commands from the repository root:

```text
cargo xtask docs check && cargo xtask research check && cargo xtask track check && cargo xtask validate
cargo xtask enterprise readiness --skip-drill --json
cargo xtask bench hooks --json
srx scan --path . --json
srx init --dry-run
srx wrap --dry-run -- claude
srx verify drill --keep-evidence ./proof
cargo tree --no-default-features -p srxd -p srx -p srx-policy -p srx-kernel
ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig < SHA256SUMS
```

The first command verifies docs, citations, trackers, and repository layout. The second command checks `9/9` public enterprise seams, zero-entitlement boundaries, Act-2 gate ledgers, and `OQ-B2` FIPS surfaces. The third command runs `Bucket D` out-of-process checks (`hello_tax_tokens`, cold start, and `srx-verify --self-test`). The fourth command audits local provider key names, `.env` exposure, MCP configs, and host sandbox posture offline without secret values. The fifth command previews tighten-only `.srx/policy.cedar` and `.srx/config.toml` baselines (`srx init --dry-run`). The sixth command previews fail-closed sandbox confinement and ambient key removal for an external agent (`srx wrap`). The seventh command runs the offline 4-layer containment proof (`A1a`–`A4`, [proof.md](./proof.md)) and writes verifiable `DSSE` evidence to `./proof`. The eighth command verifies Track A isolation. The ninth command verifies a signed release `SHA256SUMS` file after release tag creation.

---

## M0 CISO and Platform Engineering Discovery Guide

### Target Interview Cohort (`10–15` Calls)

Prioritize buyers who feel policy friction from developer AI tools today:

* **Roles:** Chief Information Security Officers (`CISOs`), Heads of Application Security, and VPs of Platform Engineering.
* **Organization size:** `200–5,000` engineers in regulated sectors (fintech, defense, healthcare, and enterprise SaaS).
* **Active tool signal:** Teams already evaluate or restrict `Claude Code`, `Codex`, `Cursor`, or `OpenCode`.

### Plain-English Outreach Template

Send this short note to request a 20-minute architecture review. Do not pitch features or claim revenue.

> Subject: Architecture review: local policy proxy for coding agents
>
> I build Sharbh (`Apache-2.0`, currently pre-revenue `v0.0.1`), a local-first Rust workspace and `Cedar` policy proxy for coding agents. I want to test whether regulated security teams need a standalone policy proxy more than a full IDE. Can we schedule 20 minutes to review how your team governs agent CLI tools today? Reply directly or write to `pilots@sharbh.dev`.

### Structured 25-Minute Interview Script

Ask open questions. Do not lead the witness toward Sharbh features. Record exact buyer phrases in private notes (never commit customer names or quotes to this repository).

#### Block A: Current Agent Governance Pain (5 Minutes)

1. How do developers run coding agents (`Claude Code`, `Codex`, `Cursor`, or local models) inside your repositories today?
2. Which specific incident, audit finding, or compliance rule caused Security to block or restrict an agent tool in the last six months?

#### Block B: Standalone Proxy Wedge vs. Full IDE (7 Minutes)

3. If a zero-egress local proxy wrapped your existing CLI agents with signed `Cedar` rules and tamper-evident audit logs, would that solve your top blocker without replacing developer editors?
4. Would your team prefer to adopt a standalone proxy first (`srx-proxy` + `srx-tui`), or do you need a unified IDE and terminal from day one?

#### Block C: Deployment, Air-Gap, and Compliance Gates (7 Minutes)

5. What deployment model passes InfoSec review fastest: **Self-Hosted / Customer-VPC Deployment** with root-owned `OrgMdm` files (`Jamf`, `Intune`, or `Ansible`), or strict offline air-gap archives?
6. Is NIST CMVP FIPS 140-3 validation a hard Year-1 procurement blocker, or do signed `SLSA` builds, CycloneDX SBOMs, and `DSSE` `SOC 2` audit exports unblock a pilot?

#### Block D: Budget Ownership and `90-Day` Pilot Fit (6 Minutes)

7. Which budget owner approves a `$15k–$50k` `90-day` pilot (credited `100%` to Year-1 licensing): Application Security, CISO, or Platform Engineering?
8. Does procurement require an AWS Marketplace Contract Private Offer (`OQ-B1`), or can your team execute a direct annual master services agreement (`MSA`) with source escrow?

### Interview Scoring Rubric and Decision Triggers

Log aggregate counts only after each call. Never store personally identifiable information in Git.

| Metric | Target Threshold | Decision Trigger |
| :--- | :--- | :--- |
| **Completed discovery interviews** | `>= 10` calls across `M0`–`M1` | Do not finalize Year-1 price sheet (`OQ-B3`) below `10` calls. |
| **Standalone proxy urgency** | `>= 60%` prefer proxy before IDE | Confirm `venture.md` Alternative D: lead `M1` with `srx-proxy` + `srx-tui`. |
| **FIPS 140-3 hard blocker rate** | `>= 50%` reject non-FIPS pilots | Prioritize `OQ-B2` funded `--features fips` build path in `business.md`. |
| **Qualified `>= 50`-seat pilot interest** | `>= 3` design-partner teams | Lock Phase 1 scope in `SharbhDev/sharbh-enterprise` after `M1` proof drops. |

---

## Hard Questions and Honest Pre-Revenue Answers

Use these direct answers when angels or CISOs challenge the Sharbh Trika.

| Question | Plain Answer | Source |
| :--- | :--- | :--- |
| **Why do three repositories exist?** | Act-1 `Sharbh` takes `90%` of focus and stays permanently in stable Rust. `Prangri` and `Shulni` hold isolated Act-2 `Sharbh Labs` R&D with zero Track A Cargo edges enforced in CI. | [venture.md](./venture.md), [ADR-0009](../adr/0009-shulini.md) |
| **Why sole `Apache-2.0` with zero CLA?** | Enterprise legal teams approve `Apache-2.0` and DCO sign-off fast. Commercial value lives in separate private `SharbhDev/sharbh-enterprise` artifacts, indemnity, notarized builds, and curated policy packs. | [ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md), [business.md](./business.md) |
| **How do you manage solo-founder bus factor?** | Automated `cargo xtask` checks keep builds reproducible. Commercial contracts include source escrow. Revenue triggers a second-maintainer hire at three paid annual contracts. | [venture.md](./venture.md), [GOVERNANCE.md](../GOVERNANCE.md) |
| **Where are measured runtime benchmarks?** | Release `0.0.1` tracks `hello_tax_tokens` and `srx-verify --self-test` via `cargo xtask bench hooks`. Full `ADEMark` and desktop RSS numbers stay `Unmeasured` until `M1` and `M2` emit signed receipts. | [portal.md](./portal.md), [release.yml](../.github/workflows/release.yml) |
| **Do you hold FIPS 140-3 today?** | No. Sharbh does not claim Year-1 NIST CMVP FIPS 140-3 or `FedRAMP`. Year-2+ FIPS builds depend on a funded customer purchase order (`OQ-B2`). | [business.md](./business.md) |
| **Why not run a hosted SaaS proxy?** | Regulated buyers reject sending source code or bearer keys to a vendor cloud. **Self-Hosted / Customer-VPC Deployment** keeps code, secrets, and audit logs inside customer infrastructure. | [business.md](./business.md), [ADR-0014](../adr/0014-platforms.md) |
| **How do buyers prove ROI without vendor telemetry?** | Run `srx audit roi` locally against `srx-audit.db` (`SEAM-04` `srx_finops_v1` + `--cost-center`) and verify signed receipts offline via `srx audit verify-bundle`. Sharbh sends zero telemetry and charges `0%` `BYOK` markup. | [business.md](./business.md), [pilot.md](./pilot.md) |

---

## Research Evidence Base

Relation legend: `adopt` = use mechanism directly; `baseline` = classical reference standard; `counter` = empirical limit shaping stop-loss gates.

| Paper | Relation | Domain | Grounding in This Guide |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds the Block B standalone `Cedar` policy proxy test with CISOs. |
| Debenedetti et al., *Defeating Prompt Injections by Design (CaMeL)* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Supports capability isolation questions for regulated deployment reviews. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Grounds fail-closed defaults and zero-edge Track A isolation checks. |
| Cassano et al., *MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation* (IEEE TSE 2023), [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | `counter` | [agents](../research/agents.md) | Grounds honest `M4` stop-loss answers about low-resource language limits. |
