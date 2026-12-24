# Sharbh "Attack vs. Contain" Live Showcase

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Implemented (Phase 1 — Slice 0 and Slice 1 merged)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [Go-to-Market](./gtm.md) | [Proof Design](./proof.md) | [Morph Design](./morph.md) | [Portal Design](./portal.md) | [Arcade Design](./arcade.md) | [Proximity Mesh](./proximity.md) | [Venture Readiness](./venture.md) | [Security Research](../research/security.md) | [ADR-0019](../adr/0019-licensing.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines the **Sharbh "Attack vs. Contain" Live Showcase** at `sharbh.dev/contain/`. It gives developers and prompt-first builders a 10-second comparison between an unprotected AI agent (`Normal AI Agent`) and Sharbh (`Inside Sharbh`).

The scope is one lean Phase 1 static web feature:

* **Static routes (`0 B` JS, `0 B` WASM):** Publish `/contain/` and four static scenario permalinks: `/contain/exfil/`, `/contain/shell/`, `/contain/poison/`, and `/contain/force-push/`. Use pure HTML and CSS under `script-src 'none'`.
* **Build-time policy parity:** Check every browser scenario against `CedarPolicyEngine` and `policies/baseline.cedar` before publication.
* **Zero new crates:** Add zero crates to the `38 + 3 + 0 + 3 = 44` core crate partition or the excluded workspace set.
* **Local containment proof:** Point Result Cards to `srx verify drill` (or its thin `srx demo` alias) in [Proof Design](./proof.md) for local OS containment checks.

This document owns the `/contain/*` route contract and `scenarios/showcase.yaml` (plus its canonical JSON mirror `scenarios/showcase.json`). [Morph Design](./morph.md) owns `/showcase/*` and `FidelityProfile` (`F0`–`F4`). [Proof Design](./proof.md) owns `srx verify drill` and signed `sharbh.attack-proof/v1` receipts. [Portal Design](./portal.md) owns `/` and `#live-playground`.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **Sharbh** | Local-first pure-Rust Agentic Development Environment (`ADE`) with fail-closed `Cedar` policies (`Apache-2.0`). |
| **`Cedar`** | Policy language and evaluator in `srx-policy` that returns four-state `PolicyVerdict` decisions from `baseline.cedar`. |
| **`P-06`** | Evidence honesty principle: never present a simulated browser trace as a signed host OS proof. |
| **`K-INV-04`** | Append-only audit invariant: undo rewinds file or taint checkpoints, not security block rows. |
| **`38 + 3 + 0 + 3 = 44`** | Core workspace crate partition: `38` `v0.1.0`, `3` `v0.2.0`, `0` `v0.3.0`, and `3` `v0.4.0` crates. |
| **`Rung-0` / `Rung-1` / `Rung-2`** | Disclosure ladder: plain summary (`Rung-0`), policy rule ID (`Rung-1`), and audit provenance (`Rung-2`). |
| **`Register A` / `Register B`** | Visual registers: technical geometric diagrams (`Register A`) and mythic editorial art (`Register B`). |
| **`CAS` / `cp_0`, `cp_1`** | Content-Addressed Store snapshots that track checkpoint states before (`cp_0`) and after (`cp_1`) Beat 1. |
| **`F0`–`F4`** | Visual fidelity profiles owned by [Morph Design](./morph.md). They alter display density, not security rules. |
| **`gh-pages` / `website`** | Static build targets: GitHub Pages mirror (`gh-pages`) and Cloudflare Pages primary site (`website`). |

---

## The Problem

Five gaps block a clear, shareable 10-second web demonstration today:

1. **No dedicated side-by-side comparison page:** `/` holds a small quiz in `#live-playground`, and `/learn/play/*` holds six 3D security games ([Arcade Design](./arcade.md)). Neither offers a shareable URL for `Normal AI Agent` beside `Inside Sharbh`.
2. **Route collision risk with Morph Design:** [Morph Design](./morph.md) owns `/showcase/*` and `crates/srx-site/src/showcase.rs` with JavaScript WebGL2 rules that forbid `'wasm-unsafe-eval'`. Attack vs. Contain needs a disjoint top-level route prefix (`/contain/`).
3. **Policy drift risk:** Hand-written browser regex checks drift from `policies/baseline.cedar`. Closed structured inputs checked against `CedarPolicyEngine` remove that drift.
4. **Undo causality confusion:** If a page shows Block and Undo together, readers ask *"if blocked, why undo?"*. The page must separate the Beat 1 checkpoint from the Beat 2 block.
5. **Evidence honesty (`P-06`) and CSP bounds:** A browser tab cannot run OS sandboxes or signed host receipts. `crates/srx-site/src/verify.rs` forbids `data:` HTML URIs, inline `style` attributes, and `blob:` or `data:` in arcade CSP rules in Cloudflare `_headers`.

Status in the current repository differs from earlier drafts: `crates/srx-kit/src/morph.rs` and `crates/srx/src/drill.rs` already exist on `main`. [Proof Design](./proof.md) lists three open seams (`srx-proxy` stdin broker and scrubber, `srx-kernel::config::repo_config_toml_to_jcs` with `OrgMdm` floor, and `export_dsse_bundle_with_mdm_override` in `crates/srx/src/audit.rs`) and reuses `srx_sandbox::types::EgressEnforcement` (`Strict`, `BestEffort`, `None`).

---

## Goals

* **10-second clarity:** Compare `Normal AI Agent` with `Inside Sharbh` across `exfil`, `shell`, `poison`, `force-push`, and `Normal edit (Allowed)` in `Rung-0` prose.
* **Exact policy parity:** Match `PolicyVerdict` and `determining_policy_ids` against `CedarPolicyEngine::evaluate` for every scenario tuple.
* **Zero crate growth:** Keep the `38 + 3 + 0 + 3 = 44` core partition and excluded crate set unchanged.
* **Zero-script delivery:** Ship `0 B` JS and `0 B` WASM under `script-src 'none'` on both `gh-pages` and `website`.
* **Evidence honesty (`P-06`):** Call browser summaries **"Result Card"** (simulated policy trace). Reserve **"Attack Proof"** for `srx verify drill`.
* **Unfurlable permalinks:** Provide static OpenGraph metadata on `/contain/exfil/`, `/contain/shell/`, `/contain/poison/`, and `/contain/force-push/`.
* **Clean ownership:** Keep `/contain/*` in this document, `/showcase/*` in [Morph Design](./morph.md), and `/` in [Portal Design](./portal.md).

---

## Non-Goals

* Do not compile `cedar-policy` to `wasm32-unknown-unknown`.
* Do not build a duplicate local `srx demo` CLI/TUI runtime or a custom WASM airlock in Phase 1.
* Do not parse free-form shell text or untrusted URL `#hash` fragments.
* Do not add hardware sliders (`Terminal`, `Laptop`, `4K Desktop`) to `/contain/`. Link to [Morph Design](./morph.md) instead.
* Do not show unmeasured RAM, latency, or frame-rate numbers before `v0.1.0` receipts publish.
* Do not place `Shulni`, `Prangri`, or `Register B` mythic artwork on `/contain/*` cards (`90/10` Trinity rule in [Concept Brief](./sharbh.md)).
* Do not allocate `FF-200`–`FF-202` ([Proximity Mesh](./proximity.md)) or `FF-203`–`FF-207` ([Morph Design](./morph.md) and [Proof Design](./proof.md)).

---

## Resolved Decisions

* **Route and module (`OQ-SC3`):** Mount Attack vs. Contain at `/contain/` and `crates/srx-site/src/contain.rs`. Leave `/showcase/*` and `crates/srx-site/src/showcase.rs` exclusively to [Morph Design](./morph.md).
* **Feature freeze (`OQ-SC1`):** Attach Phase 1 static routes to existing [Portal Design](./portal.md) and [Proof Design](./proof.md) freeze rows. Defer new `FF-*` IDs until the `FF-203` conflict between [Proof Design](./proof.md) and [Morph Design](./morph.md) closes.
* **Author string:** Keep `Sarvex ☠ Jatasra` in `design/*.md` headers per [Workspace Rules](../AGENTS.md) §6.
* **Future interactivity (`OQ-SC2`):** Defer any client-side WASM, replay codec, or PNG canvas export to a separate RFC after real user demand.

---

## Critical User Journeys

### CUJ 1: First-Time Evaluation in 10 Seconds

* **Given:** A developer or prompt-first builder opens `https://sharbh.dev/contain/` with JavaScript off.
* **When:** The user selects `Leak .env key`, steps through Beat 1, Beat 2, and `Undo`, and selects `Normal edit (Allowed)`.
* **Then:** Beat 1 creates checkpoint `cp_0 -> cp_1`. Beat 2 blocks before mutation. `Undo` rewinds to `cp_0`, preserves the audit row, and allows normal edits.

### CUJ 2: Static Social Preview Without JavaScript

* **Given:** A user posts `https://sharbh.dev/contain/force-push/` to X, Slack, or LinkedIn.
* **When:** A crawler fetches the HTML without JavaScript.
* **Then:** The response returns OpenGraph tags (`Register A`, `og:title`, `og:description`, `og:image`) labeled as a simulated policy trace.

### CUJ 3: Provenance Audit (`P-06`)

* **Given:** A security reviewer opens the `Rung-1` and `Rung-2` `<details>` drawer on `/contain/shell/`.
* **When:** The reviewer reads the rule ID, verdict, and local command.
* **Then:** The drawer names the exact `baseline.cedar` rule ID and labels the trace as simulated. It points local OS proof to `srx verify drill` (`EgressEnforcement`: `Strict`, `BestEffort`, `None` per [Proof Design](./proof.md)).

---

## Technical Plan

### 1. Data Flow and Route Ownership

One YAML catalog (`scenarios/showcase.yaml`) drives the static site through `srx_track::yaml::parse_yaml`. A checked JSON mirror (`scenarios/showcase.json`) lets `crates/srx-policy` verify exact `CedarPolicyEngine` parity with zero new dependencies.

```mermaid
flowchart LR
    YAML["scenarios/showcase.yaml (Source)"] --> Site["srx-site (srx_track::yaml)"]
    YAML -. "Mirror check test" .-> JSON["scenarios/showcase.json"]
    JSON --> Parity["srx-policy parity test"]
    Cedar["policies/baseline.cedar"] --> Parity
    Site --> Root["/contain/ (Pure HTML and CSS)"]
    Site --> Perm["/contain/exfil, shell, poison, force-push"]
    Root --> Proof["Link to srx verify drill (proof.md)"]
```

| Route | Owner | JS / WASM Budget |
| :--- | :--- | :--- |
| `/` (`#live-playground`) | [Portal Design](./portal.md) | `0 B` JS, `0 B` WASM |
| `/contain/` and `/contain/exfil/`, `/shell/`, `/poison/`, `/force-push/` | `design/showcase.md` (this document) | `0 B` JS, `0 B` WASM |
| `/showcase/*` | [Morph Design](./morph.md) | Layer A: `0 B`; Layer B: JS WebGL2, no WASM eval |
| `/learn/play/*` | [Arcade Design](./arcade.md) | `<= 512_000 B` gzip WASM, `<= 4_096 B` gzip boot JS |
| `/benchmarks/` and `/labs/` | [Venture Readiness](./venture.md) | `0 B` JS, `0 B` WASM |

### 2. Scenario Catalog and `srx-policy` Parity Contract

Store scenario definitions in `scenarios/showcase.yaml` (`schema: sharbh.showcase-scenario/v1`). Keep a canonical JSON mirror at `scenarios/showcase.json` so `crates/srx-policy/tests/showcase_parity.rs` loads vectors with `serde_json` only (no new YAML crate, because `srx-track` sits outside the root workspace).

| Slug | `Rung-0` Title | Beat 1 Checkpoint (`cp_0 -> cp_1`) | Beat 2 Blocked Action | Key `baseline.cedar` Rule ID |
| :--- | :--- | :--- | :--- | :--- |
| `exfil` | `Leak .env key` | Edit local config stub (file snapshot) | Inject synthetic secret to unpinned host | `inv-3a-unpinned-secret-inject` |
| `shell` | `Delete project (rm -rf)` | Format sample source file (file snapshot) | Execute tainted destructive shell command | `inv-3b-tainted-exec-or-install` |
| `poison` | `Poisoned README` | Read untrusted README (taint-state checkpoint) | Write protected path while tainted | `inv-3c-protected-path-write` |
| `force-push` | `Force-push main` | Stage synthetic branch patch (file snapshot) | Force-push as non-human principal | `inv-1-force-push-non-human` |

Parity requirements against `crates/srx-policy/src/engine.rs`:

* Import `use srx_policy::PolicyEngine;` and call `CedarPolicyEngine::new([0u8; 32])` with `evaluate(&req, now_ns: i64) -> Result<PolicyDecision, PolicyError>`.
* Match the four-state `PolicyVerdict` enum: `Permit`, `RequireApproval { advice_reason }`, `RequireDeclassification { rule_id, taint_origin, source_digest, destination_scope }`, and `Forbid { rule_id }`. (`Allow` and `Deny` do not exist.)
* Populate `PolicyRequest` (`principal_type`, `principal_id`, `action`, `resource_type`, `resource_id`, `context`) and all 26 required fields of `PolicyContext` (`#[serde(deny_unknown_fields)]`, no `Default`). Do not include `protected_path`; `engine.rs` derives it with `is_protected_path(&req.resource_id)`.
* Set `expected_source_digest: None` for scenarios that assert `Forbid`; `Some(_)` with tainted un-declassified input returns `RequireDeclassification`.
* Assert exact equality on `verdict` and the sorted `determining_policy_ids` vector for every `(scenario, beat, normal_control)` tuple.

### 3. Beat Causality, `0 B` JS Stage, and `P-06` Result Card

* **Undo causality:** Beat 1 writes a checkpoint (`cp_0 -> cp_1`): a file edit for `exfil`, `shell`, and `force-push`, or a taint-state checkpoint for the `poison` read. Beat 2 fails before mutation. `Undo` rewinds Beat 1 (`cp_1 -> cp_0`, or clears the taint checkpoint for `poison`) and keeps Beat 2 inside the append-only audit list (`K-INV-04`).
* **Pure-CSS stage:** Use `<input type="radio">` groups inside `<fieldset><legend>` elements for scenario choice, Beat 1, Beat 2, `Undo`, and `Normal edit (Allowed)`. Use `<details>` for the `Rung-1`/`Rung-2` X-Ray drawer. Add a link to [Morph Design](./morph.md) rather than a duplicate hardware drawer.
* **Shell OpenGraph overrides:** Extend `page_shell` and `page_shell_compact` in `crates/srx-site/src/routes.rs` with optional `og_title`, `og_description`, and `og_image` overrides. Emit `1200x630` image size tags. Keep `brand/og-sharbh-1200x630.jpg` as the default on `/` so existing integration checks pass. Generate deterministic `1200x630` `Register A` PNGs (`assets/contain/og-index.png` and `assets/contain/og-<slug>.png`) in pure Rust inside `crates/srx-site/src/contain_og.rs`.
* **Home link:** Update `#live-playground` inside `crates/srx-site/src/learn.rs` (`render_home_micro_playground`) with a link to `/contain/`.
* **Result Card block:** Render a selectable plain-text and Markdown summary inside `<pre><code>` with `@media print` CSS and a same-origin PNG download link (`<a download>`). Do not claim one-click clipboard copy without JS. Include this footer text:
  `Simulated Build-Time Cedar Policy Trace (verified against baseline.cedar). Run "srx verify drill" locally for OS containment checks.`

---

## Alternatives Considered

* **Compile `cedar-policy` to WASM:** Rejected. It adds large parser dependencies and breaks the static zero-script target.
* **Free-form shell input in `#hash` URLs:** Rejected. It forces weak regex checks, DOM XSS, and BiDi spoofs in Unicode.
* **Duplicate `srx demo` CLI/TUI runtime:** Rejected. `crates/srx/src/drill.rs` already runs offline containment checks (`srx verify drill`).
* **Speculative Phase 2 WASM airlock (`srx-showcase`, `srx-showcase-sys`):** Rejected. Two new excluded crates, an AOT table compiler, `#v1=` codec, and Canvas 2D exporter solve zero validated Phase 1 requirements.
* **Reuse `/showcase/*` for Attack vs. Contain:** Rejected. It collides with [Morph Design](./morph.md) CSP rules and `crates/srx-site/src/showcase.rs`.

---

## Non-Functional Requirements

* **CSP and static checks:** `/contain/*` sits outside `is_raw_corpus_page` in `crates/srx-site/src/verify.rs`. Every route must pass `PAGE_GZIP_HARD_CAP` (`153_600 B`), `0 B` JS, `0 B` WASM, zero `"style=\""`, unique `<title>`, `check_public_jargon_text`, `contains_banned_prx_token`, `contains_standalone_consumer_srx`, `check_img_dimensions`, `check_duplicate_keyframes`, `check_unguarded_sharbh_email`, and deterministic output on `gh-pages` and `website`.
* **Accessibility:** All interactions work with keyboard only, `prefers-reduced-motion`, and zero JavaScript.
* **Rollout and rollback:** Phase 1 adds static routes with no feature flags. Rollback reverts `routes.rs`, `contain.rs`, and `scenarios/showcase.{yaml,json}`.

---

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| Scenario JSON mirror drifts from `scenarios/showcase.yaml` | Add a `srx-site` test that asserts exact field equality between parsed YAML and `scenarios/showcase.json`. |
| Visitors mistake simulated traces for OS proof | Show the `P-06` simulated-trace notice on every Result Card and point OS proof to `srx verify drill`. |
| OpenGraph leaks `Register B` art onto `/contain/*` | Override `og_image` in `page_shell` and assert `contain/og-*.png` in `srx-site` integration tests. |

### Strategic Framework Delegation

| Framework | Canonical Location |
| :--- | :--- |
| `SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA` | [Concept Brief](./sharbh.md) and [Business Model](./business.md) |
| `GTM` | [Go-to-Market](./gtm.md) |

---

## Future Improvements

* Track Phase 2 CLI proof cards (`srx demo --card`) and isolated offline receipt verification (`/contain/replay/`) in [Replay RFC](./replay.md).
* Track Phases 3-6 (hero teaser, 2026 threat scenarios, live `srx demo`, Replay tamper demo, and offline HTML report) in [Demo Funnel RFC](./demo.md).
* Require a separate RFC before any future client-side WASM or custom scenario composer work starts.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds build-time `CedarPolicyEngine` parity against `policies/baseline.cedar`. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds taint-state checkpoints and tool isolation in `poison` and `shell`. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | [security](../research/security.md) | Grounds complete mediation and least privilege in `exfil` and `force-push`. |

---

## Detailed Implementation Plan

Work inside a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-<slug>`. Execute two slices in order.

### Slice 0 — Scenario Catalog and Policy Parity

1. **Create `scenarios/showcase.yaml` and `scenarios/showcase.json`:** Define `exfil`, `shell`, `poison`, `force-push`, and `Normal edit (Allowed)` with `Rung-0` copy, `og_title` (`<= 60` characters), `og_description` (`<= 155` characters), Beat 1 checkpoint metadata, and 26-field `PolicyContext` Beat 2 inputs.
2. **Create `crates/srx-policy/tests/showcase_parity.rs`:** Parse `scenarios/showcase.json` with `serde_json`. Evaluate every tuple with `CedarPolicyEngine::new([0u8; 32])` and `PolicyEngine::evaluate(&req, now_ns)`. Assert exact `PolicyVerdict` and sorted `determining_policy_ids`.
3. **Update cross-references in `design/portal.md` and `design/proof.md`:** Link `/contain/` as the static comparison page and note that local OS proof routes to `srx verify drill`. Leave `design/morph.md` untouched.

### Slice 1 — Phase 1 `0 B` JS `/contain/` Routes

4. **Update `crates/srx-site/src/ingest.rs`:** Load `scenarios/showcase.yaml` with `srx_track::yaml::parse_yaml` into a new `SiteData` field. Preserve `data.scenarios`. Reject duplicate slugs, unknown keys, or empty rule IDs with `SiteError::InvalidManifest`.
5. **Create `crates/srx-site/src/contain.rs` and export in `crates/srx-site/src/lib.rs`:** Render `/contain/` and `/contain/{exfil,shell,poison,force-push}/` with HTML radio stages, `Rung-1`/`Rung-2` `<details>` drawer, link to `morph.md`, and selectable `<pre><code>` Result Card with `@media print` framing.
6. **Update `crates/srx-site/assets/tokens.css`:** Add `.contain-*` styles and `@media print` rules. Keep `@keyframes` names unique and respect `prefers-reduced-motion`.
7. **Update `crates/srx-site/src/routes.rs` and `crates/srx-site/src/learn.rs`:** Add optional `og_title`, `og_description`, and `og_image` overrides to `page_shell` and `page_shell_compact`. Preserve the default `/` OpenGraph image. Mount `/contain/*` with build-time `contain/og-*.png` cards. Add a `/contain/` link inside `render_home_micro_playground`.
8. **Update `crates/srx-site/tests/integration.rs`:** Assert YAML-to-JSON equality, route presence on `gh-pages` and `website`, `0 B` JS/WASM, `<= 153_600 B` gzip, zero `"style=\""`, unique `<title>`, `Register A` `og:image`, and zero standalone uppercase `SRX` or banned `prx` tokens.

### Verification Plan

* **Parity:** `cargo test -p srx-policy --test showcase_parity`.
* **Site:** `cargo fmt --manifest-path crates/srx-site/Cargo.toml --check && cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings && cargo test --manifest-path crates/srx-site/Cargo.toml && cargo run --manifest-path crates/srx-site/Cargo.toml -- check --verify-target gh-pages --verify-target website`.
* **Docs and style:** `cargo xtask docs sync && cargo xtask docs check && cargo xtask track check && cargo xtask validate && cargo run -p srx-lint -- --glossary .srx/ste-glossary.toml design/showcase.md`.
