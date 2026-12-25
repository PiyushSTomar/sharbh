# Sharbh Trika Verbal Identity Kit (`brand/VOICE.md`)

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **References:** [Narrative Playbook](./narrative.md) | [Brand Design System](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Social Kit](../brand/social/README.md) | [Trademark Policy](../TRADEMARKS.md) | [ADR-0019](../adr/0019-licensing.md) | [Sovereignty](./sovereignty.md) | [Landscape](./landscape.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines operational rules for `brand/VOICE.md` across **Sharbh**, **Shulni**, and **Prangri**. Each repository owns its own `brand/VOICE.md` file as the single source of truth for its copy.

This specification supersedes outdated `MIT` claims, `SHAR-buh` phonetics, the `"Calm Power, Owned Locally."` sub-tagline, and Sharbh-only headline slots in [Narrative Playbook](./narrative.md). It delegates the `90/10` Trika stop-loss arc, Eight Flight Rules, `/learn/` tracks, and Register A/B rules to `design/narrative.md`.

---

## The Problem

Four defects triggered this verbal identity work across the three repositories (now resolved except external `OQ-S3(b)` counsel review):

1. **No verbal canon:** Each repository shipped visual guides in `brand/`, yet none shipped `brand/VOICE.md`. (Resolved by Phase 1.)
2. **Active `MIT` drift:** `LICENSE`, `Cargo.toml`, and [ADR-0019](../adr/0019-licensing.md) require sole `Apache-2.0` (`shulni/crates/sn-base` adds `LLVM-exception`). First-party `MIT` text in `brand/tokens.toml`, `shulni/brand/DESIGN.md`, `adr/README.md` (`ADR-0006`), `design/narrative.md`, `shulni/design/gtm.md`, `prangri/design/gtm.md`, and `prangri/brand/DESIGN.md` is now resolved.
3. **`Prangri` language mismatch:** `prangri/adr/0003-shulni-exclusive.md` limits runtime UI code to `.sn` (`Shulni`). The outdated `pure-Rust GPU GUI toolkit` wording in [landscape.md](./landscape.md) and retired `pg` tag in [Iconography](../brand/ICONOGRAPHY.md) are now resolved.
4. **Trademark, pre-release, and clarity gaps:** Sibling `TRADEMARKS.md` files now match `sharbh/TRADEMARKS.md` on `OQ-S3(b)`, Juniper Networks, and the `prx` ban. Outdated budgets, mixed `Shulni`/`Shulini` spelling, and absent phonetics are addressed by `brand/VOICE.md`.

---

## Goals

* Put one flat, active-surface `brand/VOICE.md` file inside `sharbh`, `shulni`, and `prangri` with zero duplicated cross-repo copy.
* Write each primary tagline as short active imperatives in strict `ASD-STE100 Issue 9` style with zero mythic terms.
* Keep unmeasured memory, bundle, latency, and crate-count figures out of evergreen copy slots.
* Separate immutable `Apache-2.0` license text (short slots end with a period) from compact mutable version text (`v0.0.1`) with space for prerelease tags.
* Match [ADR-0019](../adr/0019-licensing.md) (`Apache-2.0`), [TRADEMARKS.md](../TRADEMARKS.md), plain-English phonetics, and author attribution in plain ASCII (`Sarvex Jatasra`).
* Tag current mythic `brand/social/` image exports as `Register B` until Register A geometric exports replace them.

## Non-Goals

* Do not specify video scripts inside `brand/VOICE.md`. Physical merchandise specifications live in [shop.md](./shop.md).
* Do not add a custom manifest parser (such as `brand/voice.yaml`) or auto-sync code in Phase 1.
* Do not include localization (`i18n` / CJK) budgets or social anti-spoofing protocols (`rel="me"`, DNS TXT) in Phase 1. Phase 1 covers `en-US` text only.
* Do not bundle bulk `MIT` cleanup across unrelated docs in Phase 1. Track those fixes in Issues or `DEFERRED.md`.
* Do not create `brand/VOICE.md` for `SharbhDev/hub` or `SharbhDev/gateway` in Phase 1.
* Do not copy legal clauses owned by [TRADEMARKS.md](../TRADEMARKS.md) or strategic rules owned by [Narrative Playbook](./narrative.md).

## Open Questions

* **Trademark clearance:** Follow `OQ-S3(b)` in [Sovereignty](./sovereignty.md) for `srx` prefix clearance and counsel review under India Trade Marks Act §9(2)(b).

*(Resolved: `OQ-V2` added `brand/VOICE.md` to `STYLE_STRICT_DOCS` in `crates/srx-docgen/src/check.rs`; `OQ-V3` restored Register A `brand/assets/social-banner.jpg` as default `og:image` across `sn-site`, `pn-site`, and `srx-site` per `design/narrative.md` §5.)*

---

## Technical Plan (Architecture)

### 1. Ownership Split

`design/voice.md` sets shared rules and links to each repository's `brand/VOICE.md`. Each `brand/VOICE.md` holds only its own copy.

```mermaid
flowchart LR
    VSpec["design/voice.md (Shared Rules)"] --> SV["sharbh/brand/VOICE.md"]
    VSpec --> NV["shulni/brand/VOICE.md"]
    VSpec --> PV["prangri/brand/VOICE.md"]
    SV -. "HTTPS link only" .-> NV
    SV -. "HTTPS link only" .-> PV
    VSpec -. "Delegates 90/10, Flight Rules, Register A/B" .-> NSpec["design/narrative.md"]
    TM["TRADEMARKS.md (Per Repo)"] -. "Prefix rules" .-> SV
    ADR19["ADR-0019 (Apache-2.0)"] -. "License source" .-> SV
```

### 2. Canonical Taglines and Pointers

Only primary taglines and HTTPS pointers appear here. Full bios and boilerplates live solely inside each target `brand/VOICE.md`.

| Pillar | Phonetics (IPA) | Tagline | OG Title | Canonical File |
| :--- | :--- | :--- | :--- | :--- |
| **Sharbh** | `SHAHRB` (`/ʃɑːrb/`) | `Run agents locally. Keep secrets contained.` (`43`) | `51` | `brand/VOICE.md` |
| **Shulni** | `SHOOL-nee` (`/ˈʃuːlniː/`) | `Explicit systems code with zero hidden state.` (`45`) | `47` | `https://github.com/SharbhDev/shulni/blob/main/brand/VOICE.md` |
| **Prangri** | `PRAHN-gree` (`/ˈprɑːŋɡriː/`) | `Render .sn UI on desktop, web, TV, and ARM.` (`43`) | `52` | `https://github.com/SharbhDev/prangri/blob/main/brand/VOICE.md` |

* `Prangri` keeps `.sn` in its headline to match `prangri/adr/0003-shulni-exclusive.md`. State inside `prangri/brand/VOICE.md` that `v0.0.1` runs on bootstrap test crates in Rust before native `.sn` ports.
* Frame Cross-Trinity organization text in `sharbh/brand/VOICE.md` around `90/10` Act-1 core (`Sharbh`) and optional, stop-loss-gated Act-2 Labs (`Shulni`, `Prangri`). Keep every descriptive sentence at `<= 25` words.

### 3. Active Surface Schema and Budgets

Each `brand/VOICE.md` uses one flat table for active surfaces: `Surface | Max Chars | Register | Copy`. Defer `Instagram`, `Threads`, and `YouTube` copy until those accounts publish posts.

| Surface Key | Limit | Count Unit | Register and Rule |
| :--- | :--- | :--- | :--- |
| `og_title` | `60` | Unicode scalars | Measure after `<Name>: ` prefix and HTML entity escape (`&amp;`, `&quot;`, `&#39;`). `Register A`. |
| `slogan_readme` | `60` | Unicode scalars | Use bare `Tagline` (`43`, `45`, `43` chars) as README subtitle and CLI summary. |
| `og_description` | `155` | Unicode scalars | Measure after HTML entity escape and prerelease tag (`v0.1.0-alpha.10`, `15` chars). `Register B (pending Register A export)` on current mythic assets. |
| `bio_x` | `160` | X weighted chars | Emoji and CJK count as `2`; any `t.co` URL counts as `23`. Reserve `>= 15` chars for prerelease tags. |
| `bio_linkedin_co` | `120` | Unicode scalars | Company tagline. Omit version tags so the line stays evergreen. |
| `bio_linkedin_about` | `250` words | Word target | Two-slot boilerplate: `Slot A` (evergreen) plus `Slot B` (status). Fits inside LinkedIn limits (`<= 2,000` chars). |
| `bio_github` | `350` | Unicode scalars | Plain text, single line, zero Markdown. Update version text on every release bump. |

* Separate immutable `Apache-2.0` license text from compact mutable version text (`v0.0.1`).
* Omit volatile crate counts (for example, `Ten`) and cross-repository lockstep lines (`All three repositories are at Version 0.0.1.`).
* Use `designed to` or `targets` for unshipped `v0.0.1` features inside `Slot A` and `bio_github`.

### 4. Shared Guardrails

* **Spelling:** Write `Sharbh`, `Shulni` (not `Shulini` or `Shoolini`), and `Prangri`.
* **Prefixes:** Follow [TRADEMARKS.md](../TRADEMARKS.md) for `srx`, `sn`, and `pn` limits and the `prx` ban. Keep technical prefixes out of brand-layer copy. `Prangri` permits the `.sn` file extension. `pg` is retired; use `pn` instead.
* **License:** State sole `Apache-2.0` per [ADR-0019](../adr/0019-licensing.md). On full-length slots (`bio_github`, `Slot A`, `shulni/brand/VOICE.md`), state that `shulni/crates/sn-base` (the standard library) adds `LLVM-exception`. Note that `LLVM-exception` does not imply an LLVM backend. Short slots state `Apache-2.0.` only.
* **Mythic separation:** Omit classical deity names (*Sharabha*, *Shulini*, *Pratyangira*) from `brand/VOICE.md` while `OQ-S3(b)` stays open. Link to [Iconography](../brand/ICONOGRAPHY.md) and [Sovereignty](./sovereignty.md). Follow the full Zone-1 denylist in [Narrative Playbook](./narrative.md).
* **Author string:** Use plain ASCII `Sarvex Jatasra` in public, legal, and brand docs (`TRADEMARKS.md`, `brand/VOICE.md`). Keep `Sarvex ☠ Jatasra` strictly for Git commits (`git config user.name`).
* **Plain-English jargon map:** Reuse the canonical `Mass Plain-English Translation Table` in [Narrative Playbook](./narrative.md) §5 instead of duplicating it. Add only verbal-kit additions inside `brand/VOICE.md`: `bootstrap oracle crates` -> `bootstrap test crates`, `CVD-safe` -> `colorblind-safe`, `zero lifetimes` -> `no manual lifetime annotations`, and `StranglerSeam` -> `renderer interface`.

### 5. `brand/VOICE.md` Header Template and Release Checklist

`srx-docgen` requires exact bold bullet prefixes and a backticked version in the top `20` lines. `sn-xtask` and `pn-xtask` check substring presence in the top `24` lines. This template passes all three checkers:

```markdown
# <Pillar> Verbal Identity Kit

* **Author:** Sarvex Jatasra
* **Date:** YYYY-MM-DD
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design System](./DESIGN.md) | [Iconography](./ICONOGRAPHY.md) | [Social Kit](./social/README.md) | [Trademark Policy](../TRADEMARKS.md)
```

* Omit YAML front matter, `#RRGGBB` hex literals, and derived counts inside `brand/VOICE.md`.
* **Release bump checklist:**
  1. In `sharbh`, run `cargo xtask version sync`. (It updates manifests, plists, Gradle, `shulni` lint version metadata, `Cargo.lock`, `plan/README.md`, and synced docs; `sn-xtask` and `pn-xtask` have no `version` subcommand.)
  2. Update `v0.0.1` in `brand/VOICE.md` header, `og_description`, `bio_x`, `bio_github`, and `Slot B` status text.
  3. Update live GitHub, X, and LinkedIn profiles to match.
  4. Revisit automated validation at `v0.1.0-alpha.1` or after the first copy-drift incident.

---

## Non-Functional Requirements

* **Style compliance:** `design/voice.md` and every `brand/VOICE.md` must obey `ASD-STE100 Issue 9` rules in [AGENTS.md](../AGENTS.md) §4.
* **Validator safety:** All three `brand/VOICE.md` files must pass `srx-docgen`, `sn-xtask`, and `pn-xtask` with zero errors.
* **Rename isolation:** A prefix rename under `OQ-S3(b)` must touch zero taglines, bios, OG strings, or boilerplates.
* **Zero cross-repo duplication:** Each repository must store only its own copy and link to sibling files with HTTPS URLs.
* **Accessibility:** Public author strings must omit `☠`, and phonetics must put plain-English stress before IPA.

---

## Risks and Mitigations

| Risk | Severity | Mitigation |
| :--- | :--- | :--- |
| Cross-repo copy drift without auto-sync | High | Zero duplicated sibling copy; trigger automation review at `v0.1.0-alpha.1` or first drift incident. |
| `v0.1.0-alpha.1` bio overflow | High | Reserve `>= 15` chars for prerelease tags inside `bio_x` and `og_description`. |
| `MIT` claim leaks through `./DESIGN.md` links | Medium | Place a one-line `Apache-2.0` precedence note at the top of each `brand/VOICE.md`. |
| `OQ-S3(b)` trademark or §9(2)(b) objection | High | Keep `srx` out of brand copy and omit deity names from `brand/VOICE.md`. |
| Plain-English copy paired with mythic `Register B` art | Medium | Label current mythic `brand/social/` exports `Register B (pending Register A export)`. |

**Strategic framework delegation:** Following [Narrative Playbook](./narrative.md) §7 and [Sovereignty](./sovereignty.md), this operational spec delegates the six analytical frameworks (`SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA`, `GTM`) to single-source owners: [sharbh.md](./sharbh.md), [business.md](./business.md), [sovereignty.md](./sovereignty.md), and [gtm.md](./gtm.md). Copy kits in each `brand/VOICE.md` are exempt from those six frameworks.

---

## Alternatives Considered

### Alternative A: Merge Rules Into `design/narrative.md`

* **Pros:** Keeps one document under `design/`.
* **Cons:** Mixes `90/10` story strategy with operational surface caps, header templates, and per-repository checklists.
* **Decision:** Keep standalone `design/voice.md` as the concise operational spec. Delegate story and register rules to `design/narrative.md`.

### Alternative B: Add `brand/voice.yaml` and Automated Sync in Phase 1

* **Pros:** Automates length and token checks across three repositories.
* **Cons:** Conflicts with [narrative.md](./narrative.md) `M0` Non-Goals (no custom manifest parser at `0.0.1`) and adds check code for small static tables.
* **Decision:** Keep Phase 1 docs-only. Revisit automation at `v0.1.0-alpha.1` or after the first drift incident.

### Alternative C: Present-Tense `0.0.1`-Only or Mythic Taglines

* **Pros:** Ties taglines strictly to current artifacts or adds mythic imagery to headlines.
* **Cons:** Forces headline rewrites at `v0.1.0`, reduces clarity for enterprise security buyers, and raises `OQ-S3(b)` legal risk.
* **Decision:** Use evergreen secular imperatives in headlines. Isolate `v0.0.1` status in mutable fields.

### Alternative D: Omit `.sn` From `Prangri`'s Primary Headline

* **Pros:** Broadens initial appeal to UI developers unfamiliar with `Shulni`.
* **Cons:** Conflicts with `prangri/adr/0003-shulni-exclusive.md` and misleads Rust, C, and web readers.
* **Decision:** Keep `.sn` directly in `Prangri`'s primary headline (`Render .sn UI on desktop, web, TV, and ARM.`).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds plain-English `"deny-by-default permissions"` wording in Sharbh copy. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds secret-containment claims in Sharbh's primary tagline and bios. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | [security](../research/security.md) | Grounds fail-closed wording across `brand/VOICE.md` copy slots. |

---

## Detailed Implementation Plan

Run Phase 1 in dedicated Git worktrees under `~/Knowledge/worktrees/`. First, merge `shulni` and `prangri`. Second, bump both submodules in `sharbh`. Third, merge `sharbh` so every HTTPS cross-link resolves. Track unrelated P0 to P2 drift fixes in Issues or `DEFERRED.md`.

### `brand/social/README.md` Row-Mapping Rule (All Three Repositories)

Add a `* **References:** [Verbal Identity Kit](../VOICE.md)` header bullet (use `../VOICE.md`, not `./VOICE.md`). Add `Channel Key` and `Register` columns using these rules:

* `x-avatar.png` -> `bio_x` | `Register B (pending Register A export)`
* `linkedin-avatar.png` -> `bio_linkedin_co` | `Register B (pending Register A export)`
* `og-*.jpg` -> `og_title, og_description` | `Register B (pending Register A export)`
* Deferred avatars (`youtube-avatar.png`, `instagram-avatar.png`, `threads-avatar.png`) -> `N/A (deferred)` | `Register B (pending Register A export)`
* Posts, banners, thumbnails, stories, carousels, and watermarks -> `N/A (visual asset)` | `Register B (pending Register A export)`

### Target Files

#### 1. `SharbhDev/shulni` (`~/Knowledge/worktrees/shulni-voice`)

* **`brand/VOICE.md` (Create):**
  * Add the Section 5 header template and a one-line `Apache-2.0` precedence note.
  * Add the flat active-surface table with `Shulni` copy. Put the `LLVM-exception` note in full-length slots only.
  * Add `SHOOL-nee` phonetics and an upstream link to `https://github.com/SharbhDev/sharbh/blob/main/brand/VOICE.md`.
* **`brand/DESIGN.md` and `brand/ICONOGRAPHY.md` (Modify):** Add `./VOICE.md` to `References`.
* **`brand/social/README.md` (Modify):** Apply the `../VOICE.md` header and column-mapping rules above.

#### 2. `SharbhDev/prangri` (`~/Knowledge/worktrees/prangri-voice`)

* **`brand/VOICE.md` (Create):**
  * Add the Section 5 header template and a one-line `Apache-2.0` precedence note.
  * Add the flat active-surface table with `Prangri` copy and the note on bootstrap test crates in Rust.
  * Add `PRAHN-gree` phonetics. Link the `prx` ban to `https://github.com/SharbhDev/sharbh/blob/main/TRADEMARKS.md#technical-prefix-notice-srx-sn-pn-and-prx-ban`.
  * Add an upstream link to `https://github.com/SharbhDev/sharbh/blob/main/brand/VOICE.md`. (`pn-site` copies `brand/assets/` and generates deterministic `assets/og/` PNG cards while keeping `brand/drafts/` and `brand/social/` excluded.)
* **`brand/DESIGN.md` and `brand/ICONOGRAPHY.md` (Modify):** Add `./VOICE.md` to `References`.
* **`brand/social/README.md` (Modify):** Apply the `../VOICE.md` header and column-mapping rules above.

#### 3. `SharbhDev/sharbh` (`~/Knowledge/worktrees/sharbh-voice`)

* **`design/voice.md` (Modify):** Keep `Status: Draft` until Phase 1 finishes, then set `Status: Active`.
* **`design/README.md` (Verify):** Confirm `voice.md` remains intact at line `21` (table row `7`). Do not insert a duplicate row.
* **`design/narrative.md` (Modify):** Phase 1 direct cross-reference update.
  * Replace every `SHAR-buh` occurrence with `SHAHRB`.
  * Update first-party `MIT` core claims in the `Six-Document` table, `Stage 1` table, `Ledger A`, `M0` boilerplate, and `README.md` action plan to `Apache-2.0`. Rephrase awkward `MIT vs. Apache-2.0` notes cleanly. Keep factual observations about old sibling badges intact.
  * Retire `"Calm Power, Owned Locally."` and delegate headline and boilerplate slots to `brand/VOICE.md`.
* **`brand/VOICE.md` (Create):**
  * Add the Section 5 header template and a one-line `Apache-2.0` precedence note.
  * Add the flat active-surface table with `Sharbh` copy and a `90/10` Cross-Trinity summary (`<= 25`-word sentences).
  * Add `SHAHRB` phonetics, verbal-kit jargon additions, and HTTPS links to sibling `brand/VOICE.md` files.
* **`brand/DESIGN.md` and `brand/ICONOGRAPHY.md` (Modify):** Add `./VOICE.md` to `References`. In `brand/DESIGN.md` §2 table, add `viewer-right` to the `Prangri` row and `viewer-left` to the `Shulni` row.
* **`brand/social/README.md` (Modify):** Apply the `../VOICE.md` header and column-mapping rules above.
* **`shulni` and `prangri` submodules (Modify):** Bump both pointers to the merged Phase 1 commits.

### Verification Plan

* **`Sharbh`:** Run `cargo xtask docs check`, `cargo xtask validate`, and `cargo test --manifest-path crates/srx-docgen/Cargo.toml`. Expect exit code `0`.
* **`Shulni`:** Run `cargo xtask docs check` (aliases `crates/sn-xtask`). Expect exit code `0`.
* **`Prangri`:** Run `cargo xtask docs check` (aliases `crates/pn-xtask`; emits `Err(String)` and scans `prx`). Run `cargo xtask site check` (`pn-site check --repo .`). Expect exit code `0`.
* **Length checks (all three `brand/VOICE.md` files):**
  * Verify lengths with pure-Rust `cargo xtask docs check` (`srx-docgen`): `og_title <= 60`, `slogan_readme <= 60`, `og_description <= 155`, `bio_linkedin_co <= 120`, and `bio_github <= 350`.
  * Check `bio_x <= 160` with X weights (`>= 15` chars reserved for prerelease tags). Emoji and CJK count as `2`; any `t.co` URL counts as `23`.
* **Prose and link checks:**
  * Check non-denylist prose against [AGENTS.md](../AGENTS.md) §4 (zero contractions, filler verbs, promotional adjectives, unquoted `prx`, or `#RRGGBB` hex literals).
  * After merge, check sibling `https://github.com/SharbhDev/.../brand/VOICE.md` URLs with `curl -fsSI`. (All three repository link checkers skip `https://` URLs.)
