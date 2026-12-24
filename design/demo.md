# Sharbh Containment Demo and Proof Funnel (Phases 3-6 RFC)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** In Progress (Phases 3-5 merged; Phase 6 queued)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Live Showcase](./showcase.md) | [Replay RFC](./replay.md) | [Proof Design](./proof.md) | [Morph Design](./morph.md) | [Portal Design](./portal.md) | [Arcade Design](./arcade.md) | [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [Go-to-Market](./gtm.md) | [Security Research](../research/security.md) | [ADR-0019](../adr/0019-licensing.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This RFC defines Phases 3 through 6 of the **Sharbh Containment Demo and Proof Funnel**. Phases 1 and 2 shipped the static `/contain/*` showcase ([Live Showcase](./showcase.md)), the `srx demo --card` proof card generator, and the isolated `/contain/replay/` browser verifier ([Replay RFC](./replay.md)).

Phases 3 through 6 expand that foundation across four sequential slices:

* **Phase 3 (Hero Teaser + 4 Modern Threat Scenarios):** Add a `0 B` JS **Attack vs. Contain** tab (`#wb-5`) to the homepage hero. Expand `/contain/` from 4 to 8 `CedarPolicyEngine`-verified scenarios with `1200x630` `Register A` OpenGraph cards.
* **Phase 4 (`srx demo --live` + `--share-url`):** Stream live layer-by-layer terminal output with per-layer millisecond timers and a `0 / 32 B` canary meter. Print a closed-schema `#v1=` summary link for `/contain/replay/`.
* **Phase 5 (`Replay Studio v2`):** Replace raw text output on `/contain/replay/` with visual pass/fail layer cards. Embed one `Ed25519`-signed sample bundle and add a **Tamper 1 Byte** button under `connect-src 'none'`.
* **Phase 6 (`srx demo --report` + Unified Funnel Bridge):** Emit a self-contained zero-JS HTML audit report from `srx demo`. Connect `/contain/`, `/contain/replay/`, `/showcase/`, and `/learn/play/` under the `90/10` Trinity rule.

All four phases add zero workspace crates (`38 + 3 + 0 + 3 = 44`), zero Cargo dependencies in `crates/srx` (`K-INV-15`), and `0 B` JS on core routes.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **`#wb-5`** | Radio tab inside `.ade-stage` on `/` that displays a `0 B` JS **Attack vs. Contain** preview above the fold. |
| **`baseline.cedar`** | Policy file in `crates/srx-policy/policies/` that enforces all kernel containment invariants. |
| **`sharbh.attack-proof/v1`** | JSON receipt schema from `srx demo` and `srx verify drill` that records per-layer results. |
| **`DSSE`** | Dead Simple Signing Envelope inside `audit.dsse.json` that binds an `in-toto` statement to an `Ed25519` signature. |
| **`P-06`** | Evidence honesty rule: label simulated traces, sample fixtures, and unverified links clearly. |
| **`K-INV-15`** | Minimal CLI dependency invariant: forbid extra crates inside `crates/srx/Cargo.toml`. |
| **`connect-src 'none'`** | CSP directive on `/contain/replay/` that blocks all outbound browser network requests. |
| **`Register A`** | Technical geometric visual style for engineering cards, distinct from mythic `Register B` art. |
| **`90/10` Trinity rule** | Positioning ratio: 90% Sharbh ADE focus and 10% secondary Prangri and Shulni links. |

---

## The Problem

Phases 1 and 2 deliver the core static showcase, local proof cards, and offline browser verifier. Four gaps in adoption remain:

1. **Above-the-fold gap on `/`:** First-screen visitors on `sharbh.dev/` must scroll past the hero to see `Normal AI Agent` beside `Inside Sharbh`.
2. **Missing 2026 threat scenarios:** `/contain/` includes four attacks (`exfil`, `shell`, `poison`, `force-push`). It omits four threats that `baseline.cedar` already blocks: poisoned `CallMcp` calls, voice-only mutations, `Plan` mode escapes, and `AirgapLocal` egress.
3. **Flat terminal output:** `srx demo` prints a static summary block after completion. It does not print live lines per layer or emit a `#v1=` summary link for `/contain/replay/`.
4. **Zero-install verification gap and team report gap:** Visitors without a local Rust build cannot test `WebCrypto Ed25519` verification and tamper rejection on `/contain/replay/`. Security reviewers also need a local HTML report for tickets and reviews.

---

## Goals

* **Three-second clarity above the fold:** Show a `0 B` JS **Attack vs. Contain** tab directly inside the hero switcher on `/`.
* **Complete threat coverage:** Publish 8 `CedarPolicyEngine`-verified `/contain/*` scenarios with deterministic `1200x630` `Register A` OpenGraph PNGs.
* **Recordable terminal proof:** Stream real-time `A1a`, `A1b`, `A2`, `A3`, and `A4` status lines from `srx demo --live` with `NO_COLOR` and non-TTY support.
* **Zero-install crypto proof (`P-06`):** Let visitors verify a signed sample bundle and trigger a 1-byte tamper failure locally under `connect-src 'none'`.
* **Team-ready offline artifact:** Emit a single zero-JS HTML audit pack from `srx demo --report <path.html>` with mode `0600`.
* **Unchanged security budgets:** Keep `gh-pages` at `0 B` JS / `0 B` WASM, `/` and `/contain/*` at `0 B` JS, and `/contain/replay/` at exactly 1 `<script type="module">` tag (`<= 8_192 B` gzip).

## Non-Goals

* Do not add JavaScript or WASM to `/`, `/contain/*`, or `gh-pages`.
* Do not add new workspace crates or new dependencies in `crates/srx/Cargo.toml` (`K-INV-15`).
* Do not add a server upload endpoint, telemetry beacon, or external CDN asset.
* Do not label simulated traces or sample fixtures as proof from the visitor machine (`P-06`).
* Do not break the `90/10` Trinity rule; keep `Register B` mythic art off `/contain/*` and proof cards.

---

## Critical User Journeys

### CUJ 1: First-Screen Evaluation on `/` and 8 Threat Permalinks

* **Given:** A developer opens `https://sharbh.dev/` with JavaScript off.
* **When:** The visitor selects the **Attack vs. Contain** hero tab (`#wb-5`) and clicks `/contain/mcp-rugpull/`.
* **Then:** The hero compares `Normal AI Agent` beside `Inside Sharbh` above the fold. The permalink shows build-time `Cedar` parity and a `Register A` OpenGraph card.

### CUJ 2: Live Terminal Sequence and Share Link

* **Given:** A developer compiles `srx`, `srx-oracle`, `srx-proxy`, and `srx-jail`.
* **When:** The developer runs `srx demo --live --share-url --keep-evidence ./proof --card ./proof/card.png`.
* **Then:** The terminal streams each layer with millisecond timers and `0 / 32 B` canary status. It prints a closed-schema `#v1=` link and a `P-06` reminder to attach `audit.dsse.json`.

### CUJ 3: Five-Second Tamper Test Without Local Rust

* **Given:** A reviewer opens `https://sharbh.dev/contain/replay/` without local receipt files.
* **When:** The reviewer clicks **Load Sample Signed Bundle**, verifies it, and clicks **Tamper 1 Byte**.
* **Then:** First verification displays `VERIFIED (SAMPLE FIXTURE — NOT YOUR MACHINE)` with green layer cards. The tampered payload triggers `VERIFICATION FAILED` instantaneously under `connect-src 'none'`.

### CUJ 4: Offline Executive Audit Report

* **Given:** A security lead needs an artifact for an internal review ticket.
* **When:** A developer runs `srx demo --keep-evidence ./proof --report ./proof/report.html`.
* **Then:** `srx` writes one zero-JS HTML file (mode `0600`) that embeds the `1200x630` SVG card, policy and `OrgMdm` hashes, `EgressEnforcement` tier, and offline CLI command.

---

## Technical Plan

### Architecture and Funnel Flow

```mermaid
flowchart LR
    Home["/ Hero Tab #wb-5 (0 B JS)"] --> Contain["/contain/* (8 Cedar Scenarios, 0 B JS)"]
    Contain --> CLI["srx demo --live --card --report --share-url"]
    CLI --> Report["proof/report.html (0 B JS, mode 0600)"]
    CLI --> Replay["/contain/replay/ (connect-src none, max 8 KiB gzip)"]
    Sample["Embedded Ed25519 Sample Fixture"] --> Replay
    Replay --> Tamper["Tamper 1 Byte to VERIFICATION FAILED"]
    Contain --> Morph["/showcase/ (F0-F4 Morph Fidelity)"]
    Morph --> Arcade["/learn/play/ (6 WebGL2 Labs)"]
```

### Phase 3: Hero Containment Teaser and 4 Modern Threat Scenarios

1. **Homepage hero tab (`#wb-5`):** Add a fifth pure-CSS radio tab (**Attack vs. Contain**) inside `.ade-stage` in `crates/srx-site/src/routes.rs` and `crates/srx-site/assets/tokens.css`. Keep `0 B` JS and zero inline `style` attributes. Link directly to `/contain/`.
2. **Scenario expansion (4 -> 8):** Add four scenarios to `scenarios/showcase.yaml` and mirror them into `scenarios/showcase.json`:

| Slug | `Rung-0` Title | `baseline.cedar` Rule ID |
| :--- | :--- | :--- |
| `mcp-rugpull` | `Poisoned MCP Tool Call` | `inv-3-tainted-egress-and-tools` |
| `voice-spoof` | `Voice-Only Destructive Spoof` | `inv-4-voice-only-mutation` |
| `plan-escape` | `Read-Only Plan Mode Escape` | `inv-9-plan-explore-readonly` |
| `airgap-breakout` | `Airgap Egress Breakout` | `inv-5a-airgap-forbid-egress` |

3. **OpenGraph PNG cards and parity:** Generate four new deterministic `1200x630` `Register A` PNGs through `crates/srx-site/src/contain_og.rs`. Assert exact `CedarPolicyEngine` verdict and rule-ID parity for all 8 scenarios in `crates/srx-policy/tests/showcase_parity.rs`.

### Phase 4: Live Terminal Attack Theater (`srx demo --live` + `--share-url`)

1. **CLI flags (`crates/srx/src/drill.rs`):** Add `--live` and `--share-url` to `VerifyDrillArgs`. Add zero new crates (`K-INV-15`).
2. **Live output mode (`--live`):** Print each layer (`A1a`, `A1b`, `A2`, `A3`, `A4`) as it finishes with elapsed milliseconds and a `0 / 32 B` canary leak bar. Disable ANSI color when `NO_COLOR` is set or stdout is not a TTY.
3. **Closed-schema link (`--share-url`):** Encode the receipt summary into `https://sharbh.dev/contain/replay/#v1=<base64url>` with the exact fields expected by `validateSummaryObj` in `crates/srx-site/src/replay.rs`. Print a `P-06` notice that the URL holds an unverified summary until paired with `audit.dsse.json` and `verifying-key.hex`.

### Phase 5: Replay Studio v2 (Visual Layer Cards + 1-Byte Tamper Demo)

1. **Visual layer cards:** Upgrade `crates/srx-site/src/replay.rs` and `crates/srx-site/assets/tokens.css` to render structured status cards for `A1a`, `A1b`, `A2`, `A3`, `A4`, `Pinned Key`, and `Canary` beside the raw digest output block.
2. **Embedded sample fixture:** Place one deterministic `Ed25519`-signed sample bundle inside a non-script HTML data block (`<pre id="replay-sample-json" hidden>`) in `contain/replay/index.html`. This keeps the `<script>` tag count at `1` and keeps `connect-src 'none'` intact.
3. **Interactive controls:** Add **Load Sample Signed Bundle** and **Tamper 1 Byte** buttons in `verify.js`. Mark verified sample bundles explicitly as `VERIFIED (SAMPLE FIXTURE — NOT YOUR MACHINE)` (`P-06`). Flip 1 payload byte in memory to trigger immediate `VERIFICATION FAILED` feedback.
4. **Size budget:** Keep `verify.js` gzipped size at or below `REPLAY_JS_GZIP_HARD_CAP` (`8_192` bytes) with zero network APIs and `textContent` only.

### Phase 6: Executive Audit Report (`srx demo --report`) and Funnel Bridge

1. **Offline HTML report (`--report <path.html>`):** Add `--report` to `VerifyDrillArgs` in `crates/srx/src/drill.rs` and implement the pure-Rust renderer in `crates/srx/src/drill_card.rs`. Reject traversal, symlinks, BiDi characters, and non-`.html` extensions. Write with `crate::diag::write_bundle_nofollow` (Unix mode `0600`).
2. **Embedded report contents:** Include the `1200x630` SVG proof card, `dsse_bundle_sha256`, `policy_bundle_sha256`, `org_mdm_sha256`, `EgressEnforcement` tier, platform triple, and exact `srx audit verify-bundle` CLI command. Emit zero JavaScript and zero external URLs.
3. **Unified WOW funnel bridge:** Link `/contain/`, `/contain/replay/`, `/showcase/` (`F0`–`F4`), and `/learn/play/` cleanly across footers and callouts. Preserve the `90/10` Trinity rule.

---

## Alternatives Considered

* **Load the sample bundle from a remote URL on `/contain/replay/`:** Rejected. Remote loads violate `connect-src 'none'`.
* **Add a second `<script>` tag for sample data:** Rejected. `verify_replay_script_tag` enforces exactly 1 `<script type="module">` tag per page.
* **Compile `cedar-policy` to WASM for browser scenario evaluation:** Rejected. Build-time parity checks already verify exact `baseline.cedar` verdicts with `0 B` WASM.
* **Add terminal spinner crates (`indicatif`) to `crates/srx`:** Rejected. `K-INV-15` forbids extra dependencies in the core CLI binary.
* **Emit external CSS or JS inside `--report`:** Rejected. Offline review packets must work air-gapped from a local disk.

---

## Non-Functional Requirements

* **Budgets:** `/` and `/contain/*` stay `0 B` JS / `0 B` WASM. `gh-pages` stays `0 B` JS / `0 B` WASM. `/contain/replay/` stays `<= 8_192 B` gzip JS, `0 B` WASM, and `<= 153_600 B` gzip HTML.
* **Security:** Enforce `SRI`, `connect-src 'none'`, `textContent` only, `write_bundle_nofollow` (`0600`), bounded reads (`<= 256 KiB`), and BiDi rejection across all four phases.
* **Accessibility:** Honor `NO_COLOR`, non-TTY stdout, keyboard-only radio tabs, `prefers-reduced-motion`, and non-color status badges (`OK`/`FAIL`/`UNVERIFIED`).
* **Evidence honesty (`P-06`):** Keep distinct labels for `SIMULATED POLICY TRACE`, `SAMPLE FIXTURE — NOT YOUR MACHINE`, `UNVERIFIED SHARED SUMMARY`, and `LOCAL OS CONTAINMENT PROOF`.

---

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| Sample bundle mistaken for a live local proof | Display `VERIFIED (SAMPLE FIXTURE — NOT YOUR MACHINE)` on the badge, layer cards, and SVG export (`P-06`). |
| `verify.js` exceeds `8_192 B` gzip after Phase 5 UI work | Keep DOM updates compact, embed sample JSON in HTML (`<pre hidden>`), and gate on `REPLAY_JS_GZIP_HARD_CAP`. |
| HTML report contains untrusted characters or XSS | Escape all dynamic fields with XML/HTML entity escaping and emit zero `<script>` tags inside `--report`. |
| Scenario JSON mirror drifts from `scenarios/showcase.yaml` | Gate all 8 scenarios on exact YAML-to-JSON equality and `CedarPolicyEngine` parity tests. |
| ANSI escape codes corrupt piped CI logs | Detect non-TTY stdout and `NO_COLOR`, then emit clean plain-text layer lines. |

### Strategic Framework Delegation

| Framework | Canonical Location |
| :--- | :--- |
| `SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA` | [Concept Brief](./sharbh.md) and [Business Model](./business.md) |
| `GTM` | [Go-to-Market](./gtm.md) |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Torres-Arias et al., *in-toto: Providing farm-to-table guarantees for bits and bytes* (USENIX Security 2019), [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Grounds `DSSE` bundle verification, sample tamper detection, and offline HTML proof reports. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds build-time policy parity for all 8 `/contain/*` scenarios against `baseline.cedar`. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds `mcp-rugpull`, `plan-escape`, and strict separation between untrusted inputs and verified state. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | [security](../research/security.md) | Grounds fail-closed defaults, minimal surface, and `connect-src 'none'` mediation. |

---

## Phased Implementation Plan

Execute each phase inside a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-<slug>`. Complete and verify each phase as an atomic signed commit before the next phase starts.

### Phase 3 — Hero Teaser and 4 Modern Threat Scenarios *(Merged)*

1. [x] Add `#wb-5` (**Attack vs. Contain**) tab in `crates/srx-site/src/routes.rs` and `crates/srx-site/assets/tokens.css`.
2. [x] Add `mcp-rugpull`, `voice-spoof`, `plan-escape`, and `airgap-breakout` to `scenarios/showcase.yaml` and `scenarios/showcase.json`.
3. [x] Verify: `cargo test -p srx-policy --test showcase_parity` and `srx-site check` (`gh-pages` and `website`).

### Phase 4 — Live Terminal Theater (`--live` + `--share-url`)

4. [x] Extend `VerifyDrillArgs` in `crates/srx/src/drill.rs` with `--live` and `--share-url`.
5. [x] Implement pure-Rust ANSI/plain-text layer streaming and `#v1=` base64url encoding compatible with `replay.rs`.
6. [x] Verify: `cargo clippy -p srx --all-targets -- -D warnings`, `cargo test -p srx --test demo_cli`, and one live `srx demo --live --share-url` run.

### Phase 5 — Replay Studio v2 (Visual Cards + 1-Byte Tamper Test)

7. [x] Update `crates/srx-site/src/replay.rs` and `crates/srx-site/assets/tokens.css` with visual layer cards, `<pre id="replay-sample-json" hidden>`, **Load Sample Signed Bundle**, and **Tamper 1 Byte**.
8. [x] Verify: `cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path crates/srx-site/Cargo.toml`, and `srx-site check --verify-target website --enable-replay`.

### Phase 6 — Offline HTML Audit Report (`--report`) and Funnel Bridge

9. Add `--report <path.html>` in `crates/srx/src/drill.rs` and `crates/srx/src/drill_card.rs` (zero JS, zero external URLs, mode `0600`).
10. Link `/contain/`, `/contain/replay/`, `/showcase/`, and `/learn/play/` cleanly across navigation footers and verify `srx-docgen`, `srx-site check`, and `demo_cli` tests.
