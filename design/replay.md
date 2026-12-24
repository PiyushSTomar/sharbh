# Sharbh Containment Receipt Replay and Card Studio (Phase 2 RFC)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Implemented (Slice A and Slice B merged)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Live Showcase](./showcase.md) | [Demo Funnel RFC](./demo.md) | [Proof Design](./proof.md) | [Morph Design](./morph.md) | [Portal Design](./portal.md) | [Arcade Design](./arcade.md) | [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [Go-to-Market](./gtm.md) | [Security Research](../research/security.md) | [ADR-0019](../adr/0019-licensing.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This RFC defines the **Sharbh Containment Receipt Replay and Card Studio** for Phase 2. It lets developers turn local `srx demo` containment proofs into shareable cards and verify `DSSE` receipts offline inside an isolated browser route.

The RFC splits work into two independent slices:

* **Slice A (`srx demo --card`):** Emit deterministic `1200x630` `Register A` proof cards (`SVG` or `PNG`) from `srx demo` and `srx verify drill`. Add zero new crates and zero new Cargo dependencies to `crates/srx`.
* **Slice B (`/contain/replay/`):** Add an opt-in `website`-only browser verifier gated behind an explicit build flag. Verify `receipt.json`, `audit.dsse.json`, and `verifying-key.hex` locally in memory under `connect-src 'none'`.

Phase 1 routes (`/contain/` and `/contain/{exfil,shell,poison,force-push}/`) stay strictly `0 B` JS and `0 B` WASM under `script-src 'none'` on both `gh-pages` and `website`. [Live Showcase](./showcase.md) owns `/contain/*`. [Proof Design](./proof.md) owns `srx verify drill` and the `sharbh.attack-proof/v1` receipt schema.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **`sharbh.attack-proof/v1`** | JSON receipt format from `srx verify drill` and its `srx demo` alias. It records per-layer containment results. |
| **`DSSE`** | Dead Simple Signing Envelope. It binds a `PAE` payload and an `Ed25519` signature inside `audit.dsse.json`. |
| **`P-06`** | Evidence honesty principle: never label a simulated browser trace or unverified link as a signed host proof. |
| **`K-INV-04`** | Append-only audit invariant: rollback clears file or taint checkpoints, not security block rows. |
| **`K-INV-15`** | Minimal CLI dependency boundary: keep network, crypto bloat, and daemon runtimes out of `crates/srx`. |
| **`SRI`** | Subresource Integrity: `SHA-256` hash pin on a script tag that blocks tampered assets. |
| **`WebCrypto Ed25519`** | Browser cryptographic API that checks `Ed25519` signatures locally without WASM or external servers. |
| **`connect-src 'none'`** | Content Security Policy directive that blocks all outbound network requests from the route. |
| **`Register A`** | Technical geometric visual style for engineering cards, distinct from mythic `Register B` art. |

---

## The Problem

Phase 1 (`/contain/*` and `srx demo`) solves the 10-second demo and local proof steps. Four gaps remain for shareable proof workflows:

1. **Simulated cards vs. local proof cards:** `/contain/` downloads `1200x630` PNG cards labeled `SIMULATED CEDAR POLICY TRACE`. Developers have no built-in command to render a `1200x630` card from a real local `srx demo` run.
2. **Manual bundle verification:** Evaluators verify `audit.dsse.json` only with `srx audit verify-bundle` on the CLI. Non-CLI reviewers (security leads or team leads) want a zero-upload visual check.
3. **Zero-script CSP protection:** JavaScript on `/contain/` breaks `script-src 'none'` for the main static showcase. Phase 2 needs strict route isolation so `/contain/*` stays `0 B` JS.
4. **Link-spoof risk:** Free-form `#hash` links let an attacker forge pass badges or insert BiDi characters in Unicode. Any share fragment needs a closed schema and an explicit unverified label until cryptography checks pass.

---

## Goals

* **Distinct proof cards (`P-06`):** Emit local `1200x630` `Register A` cards labeled `LOCAL OS CONTAINMENT PROOF` with honest `EgressEnforcement` tiers.
* **Zero dependency growth:** Add zero new crates to the `38 + 3 + 0 + 3 = 44` partition and zero new dependencies to `crates/srx/Cargo.toml`.
* **Preserve `/contain/*` purity:** Keep `/contain/` and all four scenario permalinks at `0 B` JS and `0 B` WASM on both `gh-pages` and `website`.
* **Zero-upload browser checks:** Run all receipt checks locally in browser memory under `connect-src 'none'`.
* **Zero tracked `.js` files:** Emit the generated verifier module at build time so `count_repo_js_files == 0` stays intact in Git.
* **Spoof resistance:** Reject unknown fields and BiDi control characters in `#v1=` summary fragments. Label unverified fragments clearly.

## Non-Goals

* Do not add JavaScript or WASM to `/contain/` or `/contain/{exfil,shell,poison,force-push}/`.
* Do not publish `/contain/replay/` on `gh-pages`.
* Do not enable `'wasm-unsafe-eval'` or compile `cedar-policy` to WASM.
* Do not add a server upload endpoint, analytics beacon, or external CDN request.
* Do not parse free-form shell strings from URL fragments or uploaded files.
* Do not claim `Strict` egress isolation on `BestEffort` or `None` platforms.

---

## Critical User Journeys

### CUJ 1: Local Proof Card from `srx demo`

* **Given:** A developer has `srx`, `srx-proxy`, `srx-jail`, and `srx-oracle` compiled locally.
* **When:** The developer runs `srx demo --keep-evidence ./proof --card ./proof/card.png` (or `.svg`).
* **Then:** `srx` runs all four containment layers in offline mode and writes a deterministic `1200x630` `Register A` proof card with mode `0600`. The card displays `LOCAL OS CONTAINMENT PROOF`, platform triple, `EgressEnforcement`, `cedar_rule_ids`, duration, and `dsse_bundle_sha256` prefix.

### CUJ 2: Zero-Upload Browser Receipt Check

* **Given:** A reviewer opens `https://sharbh.dev/contain/replay/` on an opt-in `website` build.
* **When:** The reviewer selects local `receipt.json`, `audit.dsse.json`, and `verifying-key.hex` files in the browser file picker.
* **Then:** The page sends zero network requests (`connect-src 'none'`). It checks the `DSSE` `PAE` signature with `WebCrypto Ed25519` and checks `SHA-256` digests. It then displays `VERIFIED` beside the exact policy and `OrgMdm` hashes.

### CUJ 3: Spoof Defense on Shared `#v1=` Links

* **Given:** A visitor opens `/contain/replay/#v1=<base64url>` without an attached `audit.dsse.json` bundle.
* **When:** The parser decodes the closed schema and rejects unknown keys or BiDi control characters.
* **Then:** The page displays a prominent `UNVERIFIED SHARED SUMMARY` notice (`P-06`) until the visitor attaches a valid signed `DSSE` bundle and public key.

---

## Technical Plan

### 1. Architecture and CSP Route Boundary

Two disjoint planes keep Phase 1 static routes untouched while Slice B stays opt-in and air-tight.

```mermaid
flowchart LR
    Demo["srx demo --keep-evidence --card"] --> Receipt["receipt.json and audit.dsse.json"]
    Demo --> Card["1200x630 Register A Proof Card"]
    Static["/contain/* (0 B JS, gh-pages and website)"] -. "Link" .-> Replay["/contain/replay/ (website opt-in)"]
    Receipt --> Picker["Local File Picker (No Upload)"]
    Picker --> Verify["WebCrypto Ed25519 + SHA-256 (connect-src none)"]
    Hash["#v1= Closed Schema Fragment"] --> Unver["UNVERIFIED Badge Until DSSE Checks Pass"]
    Verify --> Replay
    Unver --> Replay
```

| Route | Targets | JS / WASM Budget | CSP Policy |
| :--- | :--- | :--- | :--- |
| `/contain/` and `/contain/{exfil,shell,poison,force-push}/` | `gh-pages` and `website` | `0 B` JS, `0 B` WASM | `script-src 'none'` |
| `/contain/replay/` | `website` only (opt-in flag) | `<= 8_192 B` gzip ES module, `0 B` WASM | `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:; connect-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'` |

### 2. Slice A: Pure-Rust CLI Proof Cards (`srx demo --card`)

Extend `VerifyDrillArgs` in `crates/srx/src/drill.rs` with one optional flag:

* `--card <path>`: Writes a `1200x630` `Register A` card inferred from extension (`.svg` or `.png`). Rejects other extensions, parent-directory traversal, symlinks, and BiDi characters.
* **Zero new dependencies (`K-INV-15`):** Render `.svg` directly as escaped geometric shapes (`<rect>`, `<text>`, `<line>`). Render `.png` with a small pure-Rust RFC-1950 stored-DEFLATE encoder inside `crates/srx/src/drill_card.rs`. This encoder keeps `flate2` out of `crates/srx`.
* **Safe output:** Write cards with `crate::diag::write_bundle_nofollow` (Unix mode `0600`).
* **Honest visual label (`P-06`):** Display `LOCAL OS CONTAINMENT PROOF` in the top pill. Show `egress_enforcement` (`Strict`, `BestEffort`, or `None`) honestly. Never reuse Phase 1's `SIMULATED CEDAR POLICY TRACE` label on local proof cards.
* **Parity:** `srx demo` delegates directly to `drill::run_verify_drill`. Both `srx demo --card` and `srx verify drill --card` use one path.

### 3. Slice B: Isolated Browser Receipt Verifier (`/contain/replay/`)

Add an opt-in `replay_enabled: bool` flag (default `false`) in `crates/srx-site/src/cli.rs` and `crates/srx-site/src/verify.rs`. Follow the existing `arcade_enabled` gate.

* **Build-time module emission:** Generate `assets/replay/verify.js` inside `crates/srx-site/src/replay.rs` at build time so Git keeps `count_repo_js_files == 0`. Pin the `<script type="module" integrity="sha256-...">` tag with `sha256_sri`.
* **Size cap:** Enforce `REPLAY_JS_GZIP_HARD_CAP = 8_192` bytes in `verify.rs`. Reject any `replay` asset on `gh-pages` or when `replay_enabled` is `false`.
* **Cloudflare `_headers` rule:** Add one scoped `/contain/replay/*` header block in `verify_website_headers` with `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:; connect-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'`. Never add `'wasm-unsafe-eval'`.
* **Verification steps in browser memory:**
  1. Parse `receipt.json`, `audit.dsse.json`, and `verifying-key.hex` with strict byte caps (`<= 256 KiB` each).
  2. Reject malformed UTF-8, BiDi control characters, and duplicate or unknown top-level keys where required.
  3. Build the standard `DSSE` `PAE` byte string (`"DSSEv1 " + len(type) + " " + type + " " + len(payload) + " " + payload`).
  4. Check the raw 64-byte `Ed25519` signature against the 32-byte key with `crypto.subtle.importKey("raw", ..., { name: "Ed25519" }, ...)` and `crypto.subtle.verify`.
  5. Compute `SHA-256` over the `audit.dsse.json` bytes with `crypto.subtle.digest` and compare against `receipt.entries[0].dsse_bundle_sha256`.
  6. Cross-check `policy_bundle_sha256`, `org_mdm_sha256`, and `rows_sha256` from the decoded in-toto statement.
* **Graceful fallback:** If a browser lacks `WebCrypto Ed25519`, stop verification, keep status `UNVERIFIED`, and display the exact offline CLI command (`srx audit verify-bundle <bundle> --verifying-key-hex <key> --json`).
* **Export:** Generate a downloadable SVG or PNG proof card in browser memory (`blob:`) only after user action. Do not upload data anywhere.

### 4. Closed-Schema Fragment Codec (`#v1=`)

Define one strict optional summary fragment for link exchange:

* **Prefix and cap:** `#v1=<base64url>` with maximum encoded length `2_048` bytes.
* **Closed schema fields:** `schema` (`"sharbh.attack-proof/v1"`), `target_triple`, `sandbox_backend`, `egress_enforcement` (closed enum), `cedar_rule_ids` (allowlist pattern `^[a-z0-9-]+$`), `duration_ms` (unsigned integer), `dsse_sha256` (64 lower-hex chars), and `passed` (boolean).
* **Hard rejections:** Reject unknown keys, raw HTML characters, Unicode BiDi overrides (`U+202A`–`U+202E`, `U+2066`–`U+2069`), and control characters.
* **Honesty rule (`P-06`):** Render every `#v1=` summary under an `UNVERIFIED SHARED SUMMARY` banner until the visitor attaches the linked `audit.dsse.json` and `verifying-key.hex` files and passes cryptographic verification.

---

## Alternatives Considered

* **Ship JavaScript directly on `/contain/`:** Rejected. It breaks `script-src 'none'` on the default showcase routes.
* **Compile `cedar-policy` to WASM for live browser policy checks:** Rejected. It adds large WASM payloads and duplicates build-time parity tests.
* **Add a server upload endpoint to verify receipts:** Rejected. It violates zero-custody and local-first privacy guarantees.
* **Allow free-form shell text in `#v1=` URLs:** Rejected. It creates spoof, XSS, and BiDi confusion risks.
* **Add `flate2` or `png` crates to `crates/srx`:** Rejected. `K-INV-15` forbids extra crates inside the core CLI binary.

---

## Non-Functional Requirements

* **Budgets:** `/contain/*` stays `0 B` JS / `0 B` WASM. `/contain/replay/` stays `<= 8_192 B` gzip JS, `0 B` WASM, and `<= 153_600 B` gzip HTML.
* **Security:** Enforce `SRI`, `connect-src 'none'`, `write_bundle_nofollow` (`0600`), bounded reads (`<= 256 KiB`), and zero `innerHTML` writes with untrusted text (`textContent` only).
* **Accessibility:** Support keyboard-only file selection, clear focus outlines, high-contrast `OK`/`WARN`/`UNVERIFIED` badges, and `prefers-reduced-motion`.
* **Rollback:** Set `replay_enabled = false` to remove `/contain/replay/` with zero impact on `/contain/*`. Revert `drill_card.rs` to remove `--card`.

---

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| Link spoofing via crafted `#v1=` URLs | Enforce closed-schema validation and show `UNVERIFIED SHARED SUMMARY` until DSSE verification succeeds. |
| Unicode BiDi spoofing in filenames or rule IDs | Reject BiDi/control codepoints in both `drill_card.rs` and the browser decoder; render with `textContent` only. |
| Accidental network exfiltration | Pin `connect-src 'none'` in Cloudflare `_headers` and verify headers in `verify_website_headers`. |
| Browser lacks `WebCrypto Ed25519` | Detect support cleanly, refuse to mark `VERIFIED`, and print the `srx audit verify-bundle` CLI command. |
| Binary bloat from PNG encoder in `srx` | Use pure-Rust SVG default plus tiny RFC-1950 stored-DEFLATE PNG writer with zero new Cargo dependencies. |

### Strategic Framework Delegation

| Framework | Canonical Location |
| :--- | :--- |
| `SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA` | [Concept Brief](./sharbh.md) and [Business Model](./business.md) |
| `GTM` | [Go-to-Market](./gtm.md) |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Torres-Arias et al., *in-toto: Providing farm-to-table guarantees for bits and bytes* (USENIX Security 2019), [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Grounds offline `DSSE` and in-toto bundle verification across CLI and browser. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds `cedar_rule_ids` and `policy_bundle_sha256` checks inside proof cards. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds strict separation between untrusted `#v1=` text and trusted cryptographic state. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | [security](../research/security.md) | Grounds fail-closed defaults, minimal surface, and `connect-src 'none'` mediation. |

---

## Phased Implementation Plan

Execute this RFC only after demand from users justifies Phase 2. Work inside a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-<slug>`.

### Slice A — CLI Proof Cards (`srx demo --card`)

1. **Create `crates/srx/src/drill_card.rs`:** Render deterministic `1200x630` `Register A` SVG and pure-Rust RFC-1950 PNG cards with zero new Cargo dependencies. Include unit tests for XML/BiDi escape checks, PNG header/CRC validity, and `P-06` label text.
2. **Update `crates/srx/src/drill.rs`:** Add `--card <path>` to `VerifyDrillArgs` and write output through `crate::diag::write_bundle_nofollow`.
3. **Verify Slice A:**
   * `cargo clippy -p srx --all-targets -- -D warnings`
   * `cargo test -p srx --bin srx drill_card`
   * `cargo test -p srx --test demo_cli`

### Slice B — Isolated Browser Verifier (`/contain/replay/`)

4. **Create `crates/srx-site/src/replay.rs`:** Emit the `/contain/replay/` HTML shell and build-time `assets/replay/verify.js` (`<= 8_192 B` gzip, zero tracked `.js` files in Git) with `SHA-256` SRI and WebCrypto `Ed25519` verification logic.
5. **Update `crates/srx-site/src/cli.rs`, `routes.rs`, and `verify.rs`:** Add opt-in `--enable-replay` (default `false`, `website` only). Add `REPLAY_JS_GZIP_HARD_CAP`, block replay assets on `gh-pages`, and enforce the strict `/contain/replay/*` `connect-src 'none'` block in `verify_website_headers`.
6. **Update `crates/srx-site/tests/integration.rs`:** Assert default builds emit zero replay assets, opt-in `website` builds pass SRI + CSP + gzip caps, and `/contain/*` stays `0 B` JS and `0 B` WASM.
7. **Verify Slice B:**
   * `cargo clippy --manifest-path crates/srx-site/Cargo.toml --all-targets -- -D warnings`
   * `cargo test --manifest-path crates/srx-site/Cargo.toml`
   * `cargo run --manifest-path crates/srx-site/Cargo.toml -- check --verify-target gh-pages --verify-target website`
