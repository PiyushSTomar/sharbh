# Sharbh Trinity Venture Readiness and Proof Gates

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.1`
* **Status:** Accepted (M0 Hygiene, K-INV-15 Wall, Wave 0 Tri-State, and M1 Signed Receipt Pipeline Landed; M1 Outreach and M2–M4 Active)
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [Enterprise Architecture](./enterprise.md) | [Narrative Playbook](./narrative.md) | [Pitch Deck](./pitch.md) | [Diligence Guide](./diligence.md) | [Containment Proof](./proof.md) | [Enterprise FAQ](./faq.md) | [GTM Strategy](./gtm.md) | [Dedicated Platforms](./platforms.md) | [Release Roadmap](./roadmap.md) | [Two-Track Pointer](./shulini.md) | [Web Platform](./portal.md) | [Core Principles](../principles/README.md) | [ADR Index](../adr/README.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [ADR-0013](../adr/0013-arcade.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

<!-- srx:sync:start:narrative_positioning -->
> **Sharbh:** Local-first Rust runtime that isolates code agents from secrets. Apache-2.0. v0.1.0-alpha.1.
>
> One local-first pure-Rust runtime to run, isolate, and verify code agents across six native surfaces with zero Docker and zero leaked secrets.
<!-- srx:sync:end:narrative_positioning -->

This document defines milestone proof gates and angel-readiness framing for the **Sharbh Trinity**: **Sharbh**, **Prangri**, and **Shulni**. It supports [business.md](./business.md) and keeps a default-alive posture (`Target Model — Pre-Revenue Hypothesis`, no venture-capital requirement).

Sharbh lands first as a local-first `Cedar` policy proxy and containment runtime around existing code agents (`Claude Code`, `Codex`, `OpenCode`, and `MCP`). Teams expand from that wedge into the unified multi-surface pure-Rust workspace.

* **Sharbh** (`SharbhDev/sharbh`): Local-first pure-Rust policy proxy and workspace for code agents. This `Apache-2.0` repository is the primary Act-1 product. Principles `P-01` through `P-15` stay intact.
* **Commercial Pillar 1** (`SharbhDev/sharbh-enterprise`): Separate private **Self-Hosted / Customer-VPC Deployment** for Chief Information Security Officers (`CISOs`) and platform teams. [business.md](./business.md) and [ADR-0020](../adr/0020-commercial.md) own its scope, pricing, zero-entitlement boundary, and legal terms, reusing [ADR-0010](../adr/0010-pqc.md) and [ADR-0014](../adr/0014-platforms.md).
* **Optional Pillar 2** (`SharbhDev/hub` and `SharbhDev/gateway`): Opt-in `Apache-2.0` sibling repositories for post-`v0.1.0` GA catalog and prepaid routing. [platforms.md](./platforms.md) and [ADR-0014](../adr/0014-platforms.md) own their contracts.
* **Sharbh Labs Submodules**: `Prangri` (`./prangri`, `SharbhDev/prangri`, edge UI for `512 MiB` boards) and `Shulni` (`./shulni`, `SharbhDev/shulni`, systems language) hold gated Act-2 R&D scope. Pointer files `shulini.md` and `adr/0009-shulini.md` keep the legacy `Shulini` spelling.

### Strategic Document Ownership

This document owns angel-readiness sequencing, 90/10 repository priority, stop-loss links, and milestone metrics. See [design/README.md](./README.md) for the full design index.

| Document | Single-Source Scope |
| :--- | :--- |
| [sharbh.md](./sharbh.md) | Technical concept, `16`-track architecture, idle-RSS targets, and local threat model. |
| [gtm.md](./gtm.md) | Product-led growth funnel, channels, displacement matrix, and `0.0.1` no-claimed-revenue rule. |
| [platforms.md](./platforms.md) | Wire contracts, `TUF` + `DSSE` trust, `ZdrAssurance`, and six-origin isolation ([ADR-0014](../adr/0014-platforms.md)). |
| [business.md](./business.md) | `Regime 1` (`$0–$20M`) `Apache-2.0` vs. commercial boundary, `SRX-TEAM` gating, `srx audit roi`, legal setup, and risk frameworks. |
| [enterprise.md](./enterprise.md) | Optional `Regime 2` (`$20M–$200M` ARR) `H3–H5` fleet control plane, 3-axis SKUs, `ADD-CATALOG`, and target revenue mix (`$185M–$190M` Act-1; `<= 8%` Act-2). |
| `venture.md` (this doc) | Trinity 90/10 priority, `M0`–`M4` proof gates, angel economics, and bus-factor controls. |
| [narrative.md](./narrative.md) | Trinity `90/10` stop-loss arc, Eight Flight Rules, 3-Rung ladder, cultural airlock, and visual registers. |
| [pitch.md](./pitch.md) | Canonical `pitch/deck.yaml`, zero-JS `sharbh.dev/investors/` deck, `16:9` PDF export, and Wave 2 trigger rules. |
| [sovereignty.md](./sovereignty.md) | IP walls, trademark clearance (`OQ-S3(b)`), and `Apache-2.0` license defense. |
| [proof.md](./proof.md) | Offline 4-layer containment proof (`srx verify drill --keep-evidence ./proof`, `sharbh.attack-proof/v1`) and signed `/benchmarks/` receipts. |

Verbal identity rules, locked taglines, phonetics, and bounded copy slots live in [design/voice.md](./voice.md) ([brand/VOICE.md](../brand/VOICE.md)).

For exact crate counts across releases, see [roadmap.md](./roadmap.md). Root [Cargo.toml](../Cargo.toml) excludes `9` standalone tool crates (including `srx-font` and `srx-pitch`) plus `5` non-tool packages (`srx-pqc-sys`, `srx-arcade`, `srx-arcade-sys`, `srx-island`, `srx-island-sys`).

---

## The Problem

Three root gaps reduce angel-investor confidence across the Sharbh Trinity:

1. **Scope-sprawl perception:** Three linked repositories (`Sharbh`, `Prangri`, `Shulni`) look unfocused without a 90/10 priority rule and a public stop-loss gate.
2. **Cross-document count drift:** Strategic docs disagree on the `44`-crate partition across releases and on ADR counts. Contradictions fail a 90-second technical review.
3. **Skipped Wave 0 hardware gates:** `crates/srx-xtask/src/sn.rs` skips `G0`, `G2`, and `G14` checks when hardware or local models are absent. No dedicated strict milestone lane enforces them yet.

---

## Goals

* **90/10 Trinity priority:** Give `90%` of `README.md` and `sharbh.dev` primary space to Act-1 `Sharbh`. Place `Prangri` and `Shulni` in `10%` secondary `Sharbh Labs` sections with zero Cargo edges from Track A.
* **Permanent Track A pure Rust (`P-11`):** Keep Track A host security crates in Rust per [language.md](../principles/language.md) and [ADR-0009](../adr/0009-shulini.md). Limit `Prangri` and `Shulni` to edge, single-board computer, and microcontroller targets.
* **Zero cross-document drift at `M0`:** Sync release crate counts to [roadmap.md](./roadmap.md) across every strategic doc and fix the `README.md` ADR count drawer.
* **Early buyer discovery:** Complete `10–15` CISO interviews during `M0`–`M1`, before `v0.1.0` GA, using [diligence.md](./diligence.md). Test demand for a standalone security proxy versus a full IDE.
* **CLI-first `M1` wedge:** Ship the `0.0.x` CLI Pilot Track (`Checkpoint 0C` per [business.md](./business.md) Phase 0 and [roadmap.md](./roadmap.md)). Keep `v0.1.0-alpha.1` reserved for `Checkpoint 0D` and `srx-verify` at `Checkpoint 0F`.
* **Accurate `sharbh.dev` zero-JS claim:** Keep all non-arcade routes at `0 B` JS, `0 B` WASM, and `script-src 'none'`. Note the six `/learn/play/*` WebGL2 arcade routes that permit SRI-pinned JS/WASM under [ADR-0013](../adr/0013-arcade.md).
* **Honest zero-telemetry metrics (`P-08`):** Label GitHub Release totals `Raw Fetch Proxy (Non-Unique)`. Base pivot triggers on distinct issue or PR authors and distinct pilot requests.

---

## Non-Goals

* Do not require venture-capital funding to operate; keep Sharbh default-alive per [business.md](./business.md).
* Do not duplicate runtime seam specs, pricing sheets, or commercial legal terms already owned by [business.md](./business.md) or [platforms.md](./platforms.md).
* Do not reserve speculative protocol TLV ranges or build a `TelemetrySink` spec (`srx-telemetry` targets `v0.4.0`).
* Do not build a custom YAML receipt ledger or `SSHSIG` parser inside `srx-docgen` or `srx-site` before `M1` produces real measurements.
* Do not publish third-party CVE replay specs until `research/security.md` records primary advisories and benign synthetic fixtures.
* Do not rename `Sharbh`, `Prangri`, or `Shulni`, and do not remove their submodules.
* Do not launch promotional campaigns, securities-offering terms, or a `POST` intake backend during `M0`. Only the minimal zero-JS informational thesis page at `sharbh.dev/investors/` ([pitch.md](./pitch.md)) is allowed.

---

## Angel Capital Posture, Runway, and Bus Factor

Sharbh operates as a default-alive business in **Regime 1** (`$1M–$20M` ARR, [business.md](./business.md)), with an optional **Regime 2** (`$20M–$200M` ARR) scale-up gate in [enterprise.md](./enterprise.md). Revenue or founder funds cover operating cost. Sharbh welcomes selective operator-angels who accelerate `M0–M3` CISO design-partner introductions and enterprise distribution without growth mandates or `Apache-2.0` compromises.

* **Asymmetric Sovereign Edge Option:** Act-1 `Sharbh` receives `90%` of R&D focus and `92%–95%` target ARR mix (`$185M–$190M` of `$200M` target per [enterprise.md](./enterprise.md)). Isolated zero-edge Labs (`Prangri` and `Shulni`) create a full-stack edge option for `512 MiB` ARM, industrial, and air-gapped terminals where Electron and Docker fail. Quarterly stop-loss gates protect Act-1 focus.
* **Estimated `M0`–`M4` direct cash (`Target Model — Pre-Revenue Hypothesis`):** Incorporation, code-signing certificates, insurance, and legal kit follow [business.md](./business.md). `M4` hardware tests (`Pi Zero 2 W`, `RP2350`, and local GPU bench) budget under `$3,000`.
* **Bus-factor controls:** Automated `cargo xtask` checks keep builds reproducible without tribal knowledge. Commercial contracts include source escrow per [business.md](./business.md). Revenue triggers a second-maintainer hire at three paid annual contracts.
* **Ring-fenced Act-2 co-funding (`Sharbh Labs`):** Pre-`M4` accepts only passive `< $3k` hardware or bench grants. Post-`M2` and `M4` `Measured` pass, `$50k–$150k+` upstream-only `Apache-2.0` OEM/silicon target sponsorships fund dedicated Act-2 contractors and assessors in a ring-fenced ledger (`<= 10%` founder hours, zero `K-INV-15` Cargo edges).
* **`H1` focus discipline:** Keep `H1` (`M0–M3`) strictly on `Checkpoint 0C` -> `v0.1.0` GA -> `3–5` Design Partner pilots. Gate `SRX-TEAM`, `ADD-CATALOG` binary rebuilds, and partner channels strictly to `H2+` (future `H2` `ADR-0020` Decision `#6` updates leave Decision `#1` zero-entitlement CI untouched).

### Off-Git Investor Boundary

Public repositories publish architecture, proof gates, and non-binding pre-revenue target models only.
Entity memos, cross-border legal filings, cap tables, instrument drafts, customer letters, and data-room files stay strictly off-Git under dual-counsel review.
Do not commit personal residency records, tax identifiers, or offering documents to Git or `.srx/`.
Route informational inquiries to <!--email_off-->`investors@sharbh.dev`<!--/email_off--> (human triage only; zero automated offering replies).
Do not send source code, API keys, or confidential data to that address.

---

## Technical Plan (Milestone Sequencing and Trinity Governance)

```mermaid
flowchart TD
    Core["Sharbh Core (SharbhDev/sharbh, Apache-2.0)"] --> Seams["Open Apache-2.0 Seams (business.md)"]
    Core -. "0 Cargo edges (CI checked)" .-> Prangri["Prangri Submodule (./prangri, G14)"]
    Core -. "0 Cargo edges (CI checked)" .-> Shulni["Shulni Submodule (./shulni, G0/G2)"]
    Seams --> Ent["Pillar 1: sharbh-enterprise (Self-Hosted / Customer-VPC)"]
    Core -. "Opt-in online only" .-> Hub["Pillar 2: hub (TUF + DSSE Catalog)"]
    Core -. "Opt-in online only" .-> Gw["Pillar 2: gateway (Prepaid Routing)"]
```

### Boundary Delegation (No Duplicated Specs)

* **Commercial seams and zero-custody audits:** [business.md](./business.md) and [ADR-0020](../adr/0020-commercial.md) own `OrgMdm`, `PolicyEngine`, `AuditExporter`, `srx audit report`, metadata-only exports, `TRADEMARKS.md`, and Year-2+ funded FIPS 140-3 builds (`OQ-B2`).
* **Track B stop-loss gates and PQC:** [ADR-0009](../adr/0009-shulini.md) owns `G0`, `G2`, `G14`, and `G16` pass/fail thresholds and archival rules. Use tri-state reporting (`Measured | Blocked_MissingPrereq | Failed`) so cloud pull-request checks stay green while a dedicated `M4` runner enforces strict flags. For `G2`, run `N >= 3` repeats per task across `30–50` tasks on a quarterly review cadence. [ADR-0010](../adr/0010-pqc.md) owns PQC trust-plane scope; align any Phase 1 deferral directly inside [business.md](./business.md) and [ADR-0010](../adr/0010-pqc.md).
* **Portal verification and signing:** [portal.md](./portal.md) owns `sharbh.dev` layouts, `verify.rs` caps (`150 KiB` per page), and continuous integration `ssh-keygen -Y verify` release checks.

### `M0`–`M4` Milestone Proof Gates

| Milestone | Scope and Proof | Pass Band | Hold Band | Pivot or Stop-Loss Band |
| :--- | :--- | :--- | :--- | :--- |
| **`M0` (`0.0.1` Hygiene)** | Sync docs to [roadmap.md](./roadmap.md); add `0`-edge check; start `10–15` CISO interviews. | Zero cross-doc contradictions; `10+` interviews booked. | `1–9` interviews booked; continue outreach. | Block external outreach until `M0` checks pass. |
| **`M1` (`0.0.x` CLI Pilot)** | `Checkpoint 0C` CLI/TUI + `Cedar` proxy; `ADEMark` CLI-vs-CLI (incl. net verified-task cost delta per `P-06`/`P-10`); `srx verify drill --keep-evidence ./proof` ([proof.md](./proof.md)); `Raw Fetch Proxy` logged separately. | `>= 10` distinct external issue or PR authors (30d); `>= 3` angel or operator intros; initial `srx verify pr-receipt` (`V-INV-21`) usage. | `3–9` authors; extend 30d and audit distribution. | `< 3` authors at 60d: narrow wedge to `srx-proxy` + `srx-tui`. |
| **`M2` (`v0.1.0` GA)** | `Checkpoint 0D`–`0H` per [roadmap.md](./roadmap.md); `ADEMark` Desktop-vs-Electron; signed net verified-task cost receipt required before external FinOps `%` claims (`P-06`). | `>= 25` distinct reporters; `>= 5` qualified CISO pilot requests (`>= 50` seats, 60d); verified local `srx audit roi` receipts. | `1–4` pilot requests; revise security packet with buyers. | `0` pilot requests at 90d: pause commercial server build. |
| **`M3` (Act-1 Pilots)** | `sharbh-enterprise` Phase 1 pilots per [business.md](./business.md) §5 (`Target Model`). | `>= 3` design-partner pilots; `>= 1` paid annual contract. | `1–2` pilots; close blockers before expansion. | Persistent FIPS blocker: gate `--features fips` on funded PO (`OQ-B2`). |
| **`M4` (Track B Wave 0)** | Dedicated runner executes `G14`, `G0`, and `G2` with strict flags (quarterly cadence). | `Measured` pass under [ADR-0009](../adr/0009-shulini.md). | `Blocked_MissingPrereq`: provision hardware or models. | Two missed quarterly cycles or failed gate: archive publicly per [ADR-0009](../adr/0009-shulini.md). |

---

## Risks and Strategic Framework Delegation

| Framework (`AGENTS.md` §3) | Owning Document | Residual Scope in `venture.md` |
| :--- | :--- | :--- |
| **`SWOT Analysis`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Solo-founder focus across three submodules. |
| **`STRIDE Threat Model`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Bot inflation of public download metrics. |
| **`Competitive Positioning & TCO`** | [business.md](./business.md) and [sharbh.md](./sharbh.md) | Optional angel capital versus default-alive growth. |
| **`JTBD, Personas & Switching Costs`** | [business.md](./business.md) and [gtm.md](./gtm.md) | Technical angel diligence checklist (`90-second` scan). |
| **`FMEA` & `GTM Strategy`** | [business.md](./business.md) and [gtm.md](./gtm.md) | Public `M4` stop-loss communication risk. |

### Venture-Specific Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| **Scope-sprawl perception (3 submodules)** | High | High | Keep 90/10 visual priority and a blocking `0`-edge Cargo dependency check. |
| **Solo-founder bus factor** | Medium | High | Keep `cargo xtask` checks automated, offer escrow, and hire at three paid contracts. |
| **Premature capital raise before proof** | Medium | Medium | Stay default-alive; tie optional angel rounds to verified `M1`–`M3` signals. |
| **Public `M4` stop-loss backlash (`G2` `MultiPL-E` risk)** | High | Low | Present `Prangri` and `Shulni` as gated Act-2 R&D; keep Track A Rust permanent. |
| **Bot-inflated download counts** | High | Low | Label GitHub asset hits `Raw Fetch Proxy (Non-Unique)`; pivot on distinct humans. |

---

## Alternatives Considered

### Alternative A: Hide or Rename `Prangri` and `Shulni`

* **Pros:** Removes secondary R&D names from the main repository view and cuts initial naming friction.
* **Cons:** Breaks existing `SharbhDev/prangri` and `SharbhDev/shulni` submodule identities and hides active stop-loss discipline.
* **Trade-Off Decision:** Keep all three canonical names with plain-English subtitles at 90/10 priority.

### Alternative B: Fixed-Date Seed Raise or Silent Bootstrap Hold

* **Pros:** A fixed date sets a clear capital schedule; a silent hold avoids early external scrutiny.
* **Cons:** A pre-proof raise invites weak terms, and silence forfeits organic inbound conversations during `M0`–`M3`.
* **Trade-Off Decision:** Use milestone-gated proof reports to earn inbound angel interest without a fixed raise deadline.

### Alternative C: Keep Track B Stop-Loss Results Internal Only

* **Pros:** Avoids public distraction if `Shulni` fails `G2` against constrained Rust.
* **Cons:** Prevents technical angels from verifying that `ADR-0009` kill switches actually fire.
* **Trade-Off Decision:** Publish signed `M4` receipts or stop-loss archive notes after `M1`–`M2` clear.

### Alternative D: Ship Standalone `srx-proxy` Without the Full ADE

* **Pros:** Delivers the smallest possible CISO security wedge with lower maintenance surface.
* **Cons:** Drops the multi-surface IDE, terminal, and worktree value that attracts developers bottom-up.
* **Trade-Off Decision:** Keep the full roadmap for `M2` while testing standalone proxy demand during `M0`–`M1` CISO interviews and the `M1` pivot rule.

---

## Detailed Implementation Plan

Only doc-level and CI-gate changes belong in this plan. Commercial runtime seams stay scoped in [business.md](./business.md).

### Target Files to Create or Modify

#### Phase A — `M0` Cross-Document Reconciliation

1. **[design/business.md](./business.md) and [design/gtm.md](./gtm.md)** (Modify): Update `Four-Document Scope Split` to `Five-Document Scope Split` and add `./venture.md` back-links. Align `v0.1.0` crate counts to [roadmap.md](./roadmap.md) and replace stale `Z3` with `cvc5` in `gtm.md`.
2. **[README.md](../README.md), [design/platforms.md](./platforms.md), [design/portal.md](./portal.md), [adr/0009-shulini.md](../adr/0009-shulini.md), and [adr/0014-platforms.md](../adr/0014-platforms.md)** (Modify): Align `44`-crate partitions to [roadmap.md](./roadmap.md). Auto-sync the `README.md` ADR drawer and docs table in `srx-docgen`. Record permanent Track A pure Rust in [adr/0009-shulini.md](../adr/0009-shulini.md) and mirror it via a separate PR in `SharbhDev/shulni` plus a submodule pointer bump.

#### Phase B — `M0` Hygiene and Dependency Isolation Gates

3. **[crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs) and [crates/srx-docgen/tests/docgen.rs](../crates/srx-docgen/tests/docgen.rs)** (Modify): Add error rule `DESIGN_INDEX_MISSING`. Check that each top-level `design/*.md` file (except `README.md`) has a `./<file>` link in [design/README.md](./README.md). Add pass and fail unit tests.
4. **[.github/workflows/ci.yml](../.github/workflows/ci.yml)** (Modify): Extend the blocking `workspace-check` `K-INV-15` `cargo tree` loop to all `44` active crates (add `srx-debug`). Verify zero edges to `srx-sn`, `sn-base`, `sn-sys`, `pn-sbc`, or `srx-pqc-sys`.

#### Phase C — `M1`–`M4` Proof Drops (Owned by Linked Docs)

5. **[crates/srx-xtask/src/sn.rs](../crates/srx-xtask/src/sn.rs)** (CLI Wired; Local Model Runner Pending): Tri-state reporting (`Measured | Blocked_MissingPrereq | Failed`), `--require-hardware`, and `--require-models` are wired with quarterly/manual workflow [m4-track-b.yml](../.github/workflows/m4-track-b.yml). The automated local 7B/14B model inference loop remains pending (`sn.rs:198-206`).
6. **[crates/srx-site/src/routes.rs](../crates/srx-site/src/routes.rs) and [design/portal.md](./portal.md)** (Implemented): Non-arcade `/benchmarks/` and `/labs/` routes, `bench hooks --out --bin-dir`, `release assemble --bench-receipt`, and `release.yml`/`website.yml` signed receipt verification are wired. Plain-text `pilots@sharbh.dev` stays wrapped in `<!--email_off-->`.

### Verification Plan

* Run `cargo xtask docs check`, `cargo xtask track check`, and `cargo xtask validate`.
* Run `cargo test --manifest-path crates/srx-docgen/Cargo.toml`. Verify `DESIGN_INDEX_MISSING` fires on an unlisted `design/*.md` file and ignores `README.md`.
* Run `cargo deny check licenses bans sources`.
* Run `cargo tree --no-default-features -p srxd -p srx -p srx-policy -p srx-kernel`. Verify zero edges to `srx-sn`, `sn-base`, `sn-sys`, `pn-sbc`, or `srx-pqc-sys`.

---

## Research Evidence Base

Relation legend: `adopt` = use mechanism directly; `baseline` = classical reference standard; `counter` = empirical limit shaping stop-loss gates.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds analyzable `Cedar` policy confinement behind the `M1` CLI wedge. |
| Debenedetti et al., *Defeating Prompt Injections by Design (CaMeL)* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Supports capability-based isolation for regulated enterprise buyers. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Grounds fail-closed defaults and strict Track A isolation boundaries. |
| Cassano et al., *MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation* (IEEE TSE 2023), [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/TSE.2023.3267446) | `counter` | [agents](../research/agents.md) | Documents low-resource language loss, motivating permanent Track A Rust and `G2` exit gates. |

---

*Drafted with EGM*
