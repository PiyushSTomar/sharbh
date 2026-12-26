# Sharbh Manikya Ruby Brand Identity

* **Author:** Sarvex ☠ Jatasra (`@sarvex`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-26
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Brand Design System](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Token Manifest](../brand/tokens.toml) | [Brand Spec](./brand.md) | [Surfaces Spec](../specs/surfaces.md) | [Design Index](./README.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document specifies the visual identity transition for Sharbh (`sr` / `srx`), the host ADE of the Sharbh Trika. Sharbh shifts from Obsidian Slate (`#0D1117`) and Forged Rust (`#EA580C`) to a low-chroma Manikya (ruby) obsidian canvas paired with a burnished molten-gold primary accent across `sharbh-dark`, `sharbh-light`, and `sharbh.dev`.

The design preserves the visual lineage of both Trika wings inside Sharbh. The viewer-left wing stays Emerald (from Shulni) and the viewer-right wing stays Sapphire (from Prangri). Register A Foundry 3D cores (`foundry-hero.jpg`, `icon.jpg`, `social-preview.png`, banners, and wallpapers) and restrained `mark.svg` core accents adopt Manikya Ruby. Register B mythological artwork (`hero.jpg`, `face.jpg`, and `trinity-banner.jpg`) stays unchanged inside Manikya-obsidian frames.

The previous Obsidian Slate and Forged Rust palette moves into the built-in `loha` (iron-slate) family, accessible through `forge` and `slate` aliases. Retiring and aliasing `nalanda` into `patra` keeps the frozen `10`-family / `22`-theme / `44`-CVD-state contract intact without duplicate red-and-amber families.

## The Problem

Sharbh needs a sovereign visual identity across the host ADE and `sharbh.dev` without degrading daily developer ergonomics, accessibility gates, or cross-repository parity. Four concrete problems drive this design:

1. **Flat flagship identity across the Trika:** `prangri.dev` ships a distinct Indranila sapphire identity and `shulni.dev` ships a distinct emerald obsidian identity. By contrast, `sharbh.dev` and `sharbh-dark` rely on `#0D1117` slate plus `#EA580C` orange, which resembles generic GitHub-dark themes rather than a unified gemstone triad.
2. **Failure modes of naive red-on-red chrome:** Applying saturated ruby across surfaces and buttons creates five defects:
   * Primary buttons and links collide with `status_fail`, diff deletions, and Cedar deny signals.
   * `brand/themes/nalanda.toml` already pairs a dark red-brown canvas (`#240F0D`) with Molten Amber (`#F59E0B`), duplicating the red-and-amber slot.
   * `RGB565` quantization (`5`/`6`/`5` bits) truncates dark cool ruby values such as `#1C080E` to `#180808`, losing the blue undertone and collapsing ruby into brown.
   * Translucent red diff deletions (`diff.del_bg`) wash out over red-tinted canvases, and `srx-docgen` checks foreground contrast only—not background separation.
   * Placing saturated ruby directly beside emerald and sapphire inside `mark.svg` forms a primary RGB triad that blurs at `16 px–32 px` and fuses the left wing with the center under protanopia.
3. **Broken single-source-of-truth paths:** `crates/srx-site/src/theme.rs` (`emit_core_token_css`) omits default `sharbh` chrome variables, so `#0D1117` and `#EA580C` remain hardcoded in `crates/srx-site/assets/tokens.css`, `contain_og.rs`, diagram SVGs (`terminal-*.svg`, `budgets-*.svg`, `topology-*.svg`, `typography-*.svg`), `srx-icons/src/palette.rs`, and `shulni/brand/tokens.toml` (`schema_version = 1`). Manual edits cause silent drift across surfaces.
4. **Brand-name collision risk:** Using bare "Ruby" in developer documentation and tokens invites confusion with the Ruby programming language. The Sanskrit gemstone name `Manikya` (paired with `ruby` on first use in prose) mirrors Prangri's `Indranila` convention.

## Goals

* **Calm Manikya Ruby-Obsidian canvas:** Define `sharbh-dark` with cool pigeon-blood ruby hue (`350°–358°`) and low code-well chroma (`C = 0.0220` at `#180C10`) aligned to exact `RGB565` grid stops where `b5 > g6 / 2`. Define `sharbh-light` as alabaster-rose (`#FFF3F7`, `L = 0.975`, `C = 0.0139`) separated by `ΔE_OK >= 0.020` from `#FFFFFF` (`loha-light`) and `#F7F1E3` (`patra-light`) in both `sRGB8` and `RGB565`. Concentrate richer ruby chroma in structural chrome (`bg_recessed`, `bg_elevated`, `bg_overlay`, active pane rails, and `sharbh.dev` hero bands).
* **Non-colliding burnished molten-gold accent:** Set `sharbh-dark` `accent_primary` to `#DC820A` (`OKLCH [0.689, 0.155, 63.3°]`) so it clears both `status_warn` and sealed `safety_capsules.dark.cedar_border` (`#FDE68A`) by `ΔE_OK >= 0.08` across normal vision and Machado protanopia, deuteranopia, and tritanopia. Set `sharbh-light` `accent_primary` to `#8C4B00` with `#FFFFFF` ink (`6.73:1`) and `status_warn` to `#3B2F00` (`min_cvd_de = 0.1415`).
* **Enforced diff-ground visibility:** Add a hard `srx-docgen` check requiring `ΔE_OK >= 0.035` between `blend(diff_*_bg)` and `bg_canvas`, and `>= 0.025` between `blend(diff_*_bg)` and `bg_elevated`, across normal, CVD, and `RGB565` modes.
* **Frozen `10`-family ABI with neutral fallback:** Retire `nalanda` into `[meta.deprecated_aliases]` pointing to `patra`, `patra-dark`, and `patra-light`. Place the preserved Obsidian Slate and Forged Rust palette in that slot as `loha` (`loha-dark`, `loha-light`), with `forge`, `forge-dark`, `forge-light`, `slate`, `slate-dark`, and `slate-light` in `[meta.aliases]`. Keep `FAMILY_COUNT = 10`, `THEME_COUNT = 22`, `44` CVD states, `.rodata` under `20 KiB`, and the balanced `.grid-5` switcher on `/brand/`.
* **CVD-safe `mark.svg` and dual-register cohesion:** Keep the `mark.svg` Trishula and crescent moon high-luminance silver-white (`L >= 0.92`) optically between the Emerald left wing (Shulni) and Sapphire right wing (Prangri). Confine Manikya Ruby inside `mark.svg` to the obsidian-ruby tile core glow and one gold-bezeled collar gem, with simplified geometry at `<= 24 px`. Codify `brand_register_mode: "dual-register"` in `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` with unchanged Register B art framed inside `bg_recessed`.
* **True single-source-of-truth parity:** Generate `sharbh.dev` default chrome directly from `BrandTokens` in `srx-site`, convert synced diagram SVGs to `var(--srx-*)`, reconcile `C8` capsule bank slots (`0..32`), align `prangri/brand/tokens.toml` and `shulni/brand/tokens.toml` (`schema_version = 2`), surface `(theme_slug, theme_family, TOKENS_SCHEMA_SHA256)` in runtime telemetry, and extend `VER-SURF-66` to diff `SharbhDark` against `LohaDark`.
* **Phased clean rollback:** Deliver Phase 1 (tokens, Rust, CSS, SVGs, cross-repo parity) in one atomic commit, Phase 2 (Foundry raster assets) through `srx-brand`, and Phase 3 (GitHub Settings upload and OG cache refresh) as external sync.

## Non-Goals

* Do not regenerate Register B mythological artwork (`hero.jpg`, `face.jpg`, `trinity-banner.jpg`) in this rollout.
* Do not alter Prangri (`Indranila`) or Shulni (`Emerald`) palettes, accent colors, or wing hues.
* Do not expand beyond `10` built-in families, `22` themes, and `44` CVD states.
* Do not weaken sealed Zone-0 `Safety Capsule` contrast or anti-camouflage thresholds.
* Do not rename existing `ColorToken` Rust enum variants or break `serde` schemas.
* Do not use bare "Ruby" as the canonical token or family name.

## Open Questions

* **Resolved — numeric color stops:** Pure-Rust scratchpad verification confirmed that `L >= 0.985, C <= 0.008` cannot clear `#FFFFFF` by `ΔE_OK >= 0.020`, and that `sharbh-dark` needs `C = 0.0220` (`#180C10`) on an exact `RGB565` grid stop to clear all nine other dark canvases. See exact verified tables in `Technical Plan (Architecture)` below.
* **Resolved — Shulni Sanskrit gemstone label:** Deferred to `Future Improvements` so Phase 1 stays scoped strictly to Sharbh tokens and cross-submodule schema parity.

## Critical User Journeys (CUJs)

### CUJ 1: Zero-Config Multi-Hour Coding and Diff Review

* **Given:** A developer launches Sharbh desktop, TUI, or `sharbh.dev` with no theme override (`default_theme = "sharbh-dark"` or `sharbh-light`).
* **When:** The developer reads code, inspects red diff deletions, reviews a `Cedar` approval modal, and switches polarity.
* **Then:** Structural chrome shows a distinct Manikya (ruby) obsidian and burnished molten-gold identity, code wells stay low-fatigue, diff deletions clear `bg_canvas` by `ΔE_OK >= 0.035`, `status_warn` and `Safety Capsule` borders remain distinct (`ΔE_OK >= 0.08`), and no `RGB565` tint collapse occurs.

### CUJ 2: Instant Trika Recognition and Small-Icon Legibility

* **Given:** A user views `sharbh.dev`, `/brand/`, a `16 px` browser favicon, or the `68 px` navbar emblem under normal vision or protanopia/deuteranopia.
* **When:** The user compares Sharbh beside Shulni (Emerald) and Prangri (Sapphire), and scrolls past unchanged mythological Register B hero artwork on `/brand/`.
* **Then:** The silver-white Trishula and crescent separate the Emerald left wing and Sapphire right wing sharply over the restrained Manikya Ruby tile glow and single collar gem, with zero RGB blur. Register B artwork sits cleanly inside `bg_recessed` frames labeled under `dual-register` mode.

### CUJ 3: Neutral Slate Fallback and Deprecated `nalanda` Config Migration

* **Given:** A user pins `theme = "loha"` (or alias `forge` / `slate`) or upgrades an existing config that specifies `theme = "nalanda-dark"`.
* **When:** Sharbh resolves the active theme through `ThemeResolver` and records diagnostics through `UiTelemetrySink`.
* **Then:** `loha`, `forge`, and `slate` resolve directly to the preserved Obsidian Slate and Forged Rust palette inside the `10`-family built-in switcher. `nalanda-dark` resolves safely to `patra-dark` with an alias telemetry record containing `(theme_slug, theme_family, TOKENS_SCHEMA_SHA256, alias_resolved_from)`.

### CUJ 4: Automated Cross-Repository Verification in CI

* **Given:** A maintainer updates a color token or Foundry raster asset across `sharbh`, `prangri`, or `shulni`.
* **When:** `cargo xtask docs check`, `cargo xtask brand check`, `cargo xtask site check`, and `cargo xtask validate` run.
* **Then:** `srx-docgen` regenerates `brand/generated/tokens.rs`, `sharbh.dev` chrome CSS, and diagram SVG palettes from `brand/tokens.toml`, enforces diff-ground, `RGB565`, `C8`, WCAG/APCA/CVD, and cross-submodule manifest parity, and fails immediately on any hardcoded drift.

---

## Technical Plan (Architecture)

### 1. Verified Manikya Palette and Token Specification

A pure-Rust scratchpad verifier checked every stop below with the exact `OKLCH`, `delta_e_ok`, `contrast_ratio`, `apca_lc`, Machado (2009) protan/deutan/tritan, and `RGB565` formulas from `crates/srx-docgen/src/tokens.rs`.

#### `sharbh-dark` (Manikya Ruby-Obsidian + Burnished Molten Gold)

| Token | Hex | `RGB565` | `OKLCH [L, C, H]` | Verification Margin |
| :--- | :--- | :--- | :--- | :--- |
| `bg_recessed` | `#100408` | `#100408` (exact) | `[0.132, 0.0271, 355.9°]` | Step to `bg_canvas`: `ΔE_OK = 0.0410` |
| `bg_canvas` | `#180C10` | `#180C10` (exact) | `[0.173, 0.0220, 358.1°]` | `min_srgb = 0.0282`, `min_565 = 0.0350` (`>= 0.020`) |
| `bg_elevated` | `#211018` | `#211018` (exact) | `[0.201, 0.0316, 350.6°]` | Step from `bg_canvas`: `ΔE_OK = 0.0293` |
| `bg_overlay` | `#311421` | `#311421` (exact) | `[0.239, 0.0505, 353.4°]` | Step from `bg_elevated`: `ΔE_OK = 0.0432` |
| `fg_primary` | `#F8FAFC` | — | `[0.984, 0.0030, 247.9°]` | On `bg_canvas`: `18.26:1`, APCA `Lc -104.0` |
| `accent_primary` | `#DC820A` | `#DE8208` | `[0.689, 0.1546, 63.3°]` | `6.59:1` (`bg_canvas`), `6.29:1` (`bg_elevated`); `min_cvd_de` vs `#FDE68A` = `0.2328` |
| `status_warn` | `#FDE68A` | `#FFE78C` | `[0.924, 0.1151, 95.7°]` | `min_cvd_de` vs `accent_primary` = `0.2328` (`>= 0.08`) |
| `diff.del_bg` (`0.26`) | `#E11D48` | — | blended `#4C101F` / `#531324` | `min_cvd_de`: `0.0748` (`bg_canvas`), `0.0675` (`bg_elevated`); `RGB565`: `0.0709` / `0.0598` |
| `diff.del_fg` | `#FDA4AF` | `#FFA6AD` | `[0.810, 0.1061, 11.6°]` | On blended `bg_elevated`: `7.47:1` (`>= 4.5:1`) |

All four dark elevation stops satisfy `b5 > g6 / 2` and round-trip identically through `RGB565`: `#100408` (`2/1/1`), `#180C10` (`3/3/2`), `#211018` (`4/4/3`), and `#311421` (`6/5/4`).

#### `sharbh-light` (Manikya Alabaster-Rose + Deep Burnished Bronze)

| Token | Hex | `RGB565` | `OKLCH [L, C, H]` | Verification Margin |
| :--- | :--- | :--- | :--- | :--- |
| `bg_canvas` | `#FFF3F7` | `#FFF3F7` (exact) | `[0.975, 0.0139, 355.0°]` | `min_srgb = 0.0289`, `min_565 = 0.0251` (`>= 0.020`) |
| `bg_recessed` | `#F7E7ED` | `#F7E7EF` | `[0.942, 0.0190, 352.7°]` | Recessed structural rail |
| `bg_elevated` | `#EFE0E6` | `#EFE3E7` | `[0.920, 0.0182, 351.2°]` | Card and modal surface |
| `bg_overlay` | `#E5D2DA` | `#E7D3DE` | `[0.882, 0.0235, 350.2°]` | Popover and menu surface |
| `fg_primary` | `#140B0E` | — | — | On `bg_canvas`: `17.91:1`, APCA `Lc +100.2` |
| `accent_primary` | `#8C4B00` | — | `[0.482, 0.1140, 59.0°]` | `6.22:1` (`bg_canvas`), `6.73:1` vs `#FFFFFF`; `min_cvd_de` vs `#0369A1` = `0.2062` |
| `accent_on_primary` | `#FFFFFF` | `#FFFFFF` | — | `6.73:1` on `accent_primary` (`>= 4.5:1`) |
| `status_warn` | `#3B2F00` | — | — | `12.19:1` (`bg_canvas`); `min_cvd_de` vs `accent_primary` = `0.1415` (`>= 0.08`) |
| `diff.del_bg` (`0.18`) | `#E11D48` | — | blended `#FACCD8` / `#ECBDCA` | `min_cvd_de`: `0.0848` (`bg_canvas`), `0.0753` (`bg_elevated`); `RGB565`: `0.0730` / `0.0755` |
| `diff.del_fg` | `#7F1D1D` | `#7B1C18` | `[0.396, 0.1331, 25.7°]` | On blended `bg_elevated`: `6.06:1` (`>= 4.5:1`) |

#### `loha` Fallback Family (Preserved Obsidian Slate + Forged Rust)

`brand/themes/loha.toml` preserves the exact current `sharbh-dark` (`#0D1117`, `#070A0F`, `#161D29`, `#EA580C`) and `sharbh-light` (`#FFFFFF`, `#F6F8FA`, `#EEF2F6`, `#C2410C`) values verbatim with zero hue shift.

#### Syntax Token Retuning (`sharbh-dark`)

Because `bg_canvas` sits near `358°`, shift `syntax.keyword` (`#F9A8D4`), `syntax.keyword_control` (`#F472B6`), and `syntax.tag` (`#FCA5A5`) away from ruby-pink washout toward cool lavender-orchid and crisp peach/apricot during Phase 1 verification so every syntax token stays visually distinct under normal and CVD vision.

### 2. Single-Source-of-Truth Pipeline

```mermaid
flowchart LR
    T["brand/tokens.toml + brand/themes/*.toml"] --> D["crates/srx-docgen (docs sync / check)"]
    D --> G["brand/generated/tokens.rs"]
    D --> S["brand/assets/*-{dark,light}.svg var(--srx-*)"]
    D --> P["prangri + shulni parity check"]
    G --> I["crates/srx-icons (ThemeSpec + palette)"]
    G --> W["crates/srx-site (emit_core_token_css + contain_og)"]
    G --> U["srx-ui / srx-tui / srx-web / srx-mobile"]
    M["brand/assets/foundry-hero.jpg"] --> B["crates/srx-brand (brand sync / check)"]
    B --> R["brand/manifest.yaml + derived social/icon/wallpapers"]
```

* `brand/tokens.toml` and `brand/themes/*.toml` hold the sole color authority for tokens, UI themes, `sharbh.dev` chrome, and Register A SVGs.
* `crates/srx-docgen` validates all mathematical invariants and emits `brand/generated/tokens.rs`, `brand/DESIGN.md` front matter, `brand/ICONOGRAPHY.md` Section 2, and SVG palette variables.
* `crates/srx-brand` remains strictly responsible for derived Register A Foundry rasters and `brand/manifest.yaml` verification (`brand-sync.yml` and `website.yml`).

### 3. `srx-docgen` Validator and Hardware Quantization Extensions

1. **`TOKEN_DIFF_WASHOUT` (new hard check):** For every theme in `POLARITY_THEMES`, blend `diff.del_bg` at `diff.del_bg_alpha` (and `diff.add_bg`, `diff.change_bg`) over both `bg_canvas` and `bg_elevated`. Fail if `min_cvd_de` drops below `0.035` against `bg_canvas` or below `0.025` against `bg_elevated` in `sRGB8` or `RGB565`.
2. **`TOKEN_ACCENT_WARN_COLLISION` (new hard check):** For `sharbh-dark` and `sharbh-light`, fail if `min_cvd_de(accent_primary, status_warn) < 0.08` across normal vision and Machado protanopia, deuteranopia, and tritanopia.
3. **`C8` bank reconciliation:** Align `build_c8_theme_lut()` in `crates/srx-docgen/src/tokens.rs` with `prangri/brand/tokens.toml` (`capsule_normal_bank_start = 0`, `capsule_cvd_bank_start = 16`, `capsule_bank_end_exclusive = 32`, `bg_canvas` relocated or explicitly documented at the bank offset) so both repos agree on slot assignment.
4. **Cross-submodule parity check:** Extend `cargo xtask docs check` to verify `prangri/brand/tokens.toml` (`shared_trinity_families`) and `shulni/brand/tokens.toml` (`schema_version = 2`) when those submodules are present.
5. **Anchor table continuity:** Keep existing `REQUIRED_ANCHORS_*` keys (`obsidian-slate`, `forged-rust`, and peers) for `loha` and semantic icon bindings (`Dark Factory`, `Voice Mic Live`). Add additive `manikya-recessed`, `manikya-obsidian`, `manikya-elevated`, `manikya-overlay`, `manikya-rose`, `manikya-gold`, and `manikya-bronze` anchors.
6. **SVG allowlist hygiene:** Update `svg_known_hexes_for()` in `crates/srx-docgen/src/tokens.rs` so synced SVGs resolve only canonical Manikya, Trika wing, and `loha` anchors, rejecting stray hex literals.
7. **`.rodata` budget check:** Keep `FAMILY_COUNT = 10` and `THEME_COUNT = 22` (`STATIC_TABLE_BYTES = 13,164 B < 20,480 B`) with explicit exhaustive match arms in `slug_to_theme_variant()` and `family_to_variant()` (removing silent `_ =>` catch-all fallbacks).

### 4. `10`-Family Rebalance and Alias Migration Contract

* **Retire `nalanda`:** Remove `brand/themes/nalanda.toml` from active families. Add `nalanda = "patra"`, `nalanda-dark = "patra-dark"`, and `nalanda-light = "patra-light"` under `[meta.deprecated_aliases]` in `brand/tokens.toml`.
* **Add `loha`:** Add `brand/themes/loha.toml` in the reclaimed slot (`families = ["sharbh", "patra", "sandhya", "shunya", "sutra", "aranya", "loha", "yantra", "shulni", "prangri"]`). Add `forge = "loha"`, `forge-dark = "loha-dark"`, `forge-light = "loha-light"`, `slate = "loha"`, `slate-dark = "loha-dark"`, and `slate-light = "loha-light"` under `[meta.aliases]`.
* **Glossary registration:** Add `Manikya` and `loha` as declared Technical Names (`TN`) in `.srx/ste-glossary.toml`. Pair `Manikya` with `ruby` on first use in prose.
* **API stability:** Keep existing `ColorToken` Rust enum variant names and `serde` identifiers unchanged. `ThemeResolver::select_from_str` logs `alias_resolved_from` for `nalanda*`, `forge*`, and `slate*`.

### 5. `mark.svg` Optical-Size and Dual-Register Framing Architecture

* **Steel insulator over ruby heart:** Keep the `mark.svg` Trishula spearhead, prongs, and crescent moon in high-luminance silver-white (`#FFFFFF` → `#CBD5E1`, `L >= 0.92`) optically between the Emerald left wing (`#16A34A`, Shulni) and Sapphire right wing (`#38BDF8`, Prangri).
* **Restrained Manikya Ruby placement:** Replace the dark tile background with `#100408`–`#180C10` Manikya Ruby-Obsidian, add one centered low-opacity crimson heart glow (`opacity <= 0.22`), and place one gold-bezeled (`#DC820A`) Manikya Ruby collar gem at the Trishula crossbar.
* **Optical-size rule (`<= 24 px`):** Provide simplified crisp vector geometry (no radial glow layers, solid fills, dark negative-space gap between ruby collar and wings) so favicons and terminal tabs stay sharp under protanopia and deuteranopia.
* **Dual-register framing:** Codify `brand_register_mode: "dual-register"` in `brand/DESIGN.md` and `brand/ICONOGRAPHY.md`. Keep `hero.jpg`, `face.jpg`, and `trinity-banner.jpg` unchanged, wrapped in `bg_recessed` (`#100408`) containers on `sharbh.dev` so their volcanic hellfire halos act as a visual bridge to Manikya Ruby.

### 6. Cross-Surface CSS, Web, OG, Pitch, Arcade, and Submodule Sync

* **`srx-site` default chrome generation:** Extend `emit_core_token_css()` in `crates/srx-site/src/theme.rs` to emit `:root` dark and light chrome CSS variables directly from `sharbh-dark` and `sharbh-light` in `BrandTokens`. Remove the three hand-duplicated hex blocks in `crates/srx-site/assets/tokens.css`, update `.theme-dot--sharbh`, `.hero-mark`, swatch tables in `routes.rs`, `#fam-loha` selectors (replacing `#fam-nalanda`), and preserve `#theme-obsidian` as an internal DOM radio ID.
* **Diagram and print SVGs:** Replace hardcoded `#0D1117`, `#070A0F`, `#161D29`, `#30363D`, `#EA580C`, and `#C2410C` element attributes in `brand/assets/{terminal,budgets,topology,typography}-{dark,light}.svg` with `var(--srx-*)`. Update `lockup-*.svg`, `trinity-lockup-*.svg`, and `brand/print/{mark-dark,mark-light,sticker-diecut}.svg` in lockstep (keeping print masters solid opaque fills with zero gradients).
* **Secondary renderers:** Update `crates/srx-site/src/contain_og.rs` (keeping PNGs `< 65,536 B`), `crates/srx-site/assets/{pitch,arcade,flagship}.css`, `crates/srx-web/src/ui.rs` (`TRINITY_FAMILIES` + `BASE_APP_CSS`), `crates/srx-pitch/src/{pptx,pdf,svg_render}.rs`, `crates/srx-arcade/src/{cedar,shaders}.rs` (within `5,120 B` shader cap), `crates/srx-flagship/src/world.rs`, and `crates/srx-icons/src/palette.rs` (passing `VER-SURF-34` WCAG AA/AAA).
* **Submodule parity:** Replace `nalanda` with `loha` in `prangri/brand/tokens.toml` (`shared_trinity_families`) and upgrade `shulni/brand/tokens.toml` to root `schema_version = 2` (updating `emblem.obsidian_frame` or documenting its neutral frame boundary).

### 7. Observability, Diagnostics, and Rollback Architecture

* **Runtime telemetry:** Emit `(theme_slug, theme_family, TOKENS_SCHEMA_SHA256, alias_resolved_from)` through `ThemeResolver` (`crates/srx-icons/src/theme.rs`), `UiTelemetrySink` (`crates/srx-kit/src/lib.rs`), and shell diagnostics (`crates/srx-ui/src/shell.rs`) on theme activation.
* **Pixel-diff regression gate:** Extend `VER-SURF-66` in `crates/srx-drive/src/workloads.rs` to assert non-zero `RGB565` pixel delta between `SharbhDark` and `LohaDark`.
* **Web cache safety:** Rely on `srx-site`'s `?v=<12-hex-hash>` query parameters on `site.css`, `studio.css`, and OG PNGs so CDN edges drop stale slate/rust assets automatically.
* **Rollback:** Land all Phase 1 edits in one atomic commit. Revert cleanly with a single `git revert` if CI or visual QA finds a defect. At runtime, users can switch immediately with `SRX_THEME=loha` or `theme = "loha"` in `~/.config/srx/config.toml`.

---

## Alternatives Considered

### Alternative A: Ruby-on-Ruby Chrome (Mirror Shulni Emerald-on-Emerald)

* **Pros:** Gives maximum visual symmetry with Shulni (`emerald` canvas plus `emerald` accent).
* **Cons:** Ruby primary buttons, active tabs, and links collide with `status_fail`, diff deletions, and Cedar deny signals across the host ADE.
* **Reason for Rejection:** Rejected by author: ruby interactive controls create semantic confusion with error and deny states.

### Alternative B: Neutral `#0D1117` / `#FFFFFF` Default With Manikya Ruby Hero Auras Only

* **Pros:** Zero diff-ground, `RGB565`, `nalanda`, or `10`-family rebalance churn; keeps neutral `#0D1117` and `#FFFFFF` as default surfaces.
* **Cons:** Leaves `sharbh.dev` and default ADE chrome visually flat beside jewel-toned `prangri.dev` and `shulni.dev`.
* **Reason for Rejection:** Rejected by author: elevation-stratified low-chroma Manikya Ruby-Obsidian with `TOKEN_DIFF_WASHOUT` and exact `RGB565` grid stops protects ergonomics while delivering gemstone identity.

### Alternative C: Expand to `11` Built-In Families While Retaining `nalanda`

* **Pros:** Avoids deprecating `nalanda` and keeps every historical family slug active.
* **Cons:** Duplicates the dark red-canvas plus amber-accent slot, breaks the frozen `10`-family / `22`-theme / `44`-CVD-state contract, increases `.rodata` to `~14.4 KiB`, and leaves a single orphan card in `.grid-5` on `/brand/`.
* **Reason for Rejection:** Rejected by author: retiring and aliasing `nalanda` into `patra` keeps the `10/22/44` contract balanced without duplicate red-and-amber families.

### Alternative D: Move Legacy Slate Fallback Into `brand/community/`

* **Pros:** Preserves the frozen `10`-family / `22`-theme / `44`-CVD-state enum without retiring `nalanda`.
* **Cons:** Excludes the neutral slate fallback from built-in `ThemeResolver::resolve` and the `/brand/` studio grid, subjects it to `COMMUNITY_TABLE_BYTE_BUDGET` (`8,192 B`), and reduces full token fidelity to a `28`-key seed.
* **Reason for Rejection:** Rejected by author: neutral slate must remain a first-class built-in family with full hand-tuned diff and syntax tables.

### Alternative E: Alternative Fallback Slugs (`agni`, `forge`, `shila`)

* **Pros:** `forge` matches `ForgeProvider` and `brand/VOICE.md`; `agni` and `shila` follow the Indic-Scholarly slug convention.
* **Cons:** `agni` means "fire", which contradicts a cool blue-slate (`#0D1117`, `258°`) canvas. `forge` breaks the Indic canonical family slug rule across the `10` built-in families. `shila` is less specific than iron-slate (`loha`).
* **Reason for Rejection:** Rejected by author: `loha` serves as the canonical Indic slug for iron-slate, and `forge` plus `slate` stay available in `[meta.aliases]`.

### Alternative F: Zero Ruby Inside `mark.svg`

* **Pros:** Avoids any risk of primary RGB clutter at `16 px–32 px` or protanopia wing-center fusion.
* **Cons:** Leaves `mark.svg` disconnected from the Manikya Ruby-Obsidian `sharbh.dev` chrome and Foundry 3D core assets.
* **Reason for Rejection:** Rejected by author: keeping the bright silver-white (`L >= 0.92`) Trishula insulator over a low-opacity ruby tile glow and one gold-bezeled collar gem avoids `16 px` RGB collapse while unifying the Trika emblem.

### Alternative G: Immediate Full Register B Mythological Artwork Regeneration

* **Pros:** Aligns Register B hero, face card, and banner body colors immediately with Register A Foundry assets.
* **Cons:** Large multi-surface artwork blast radius; risks introducing anatomical or vestment regressions across finalized Trika hero artwork.
* **Reason for Rejection:** Rejected by author: framing unchanged Register B artwork inside `bg_recessed` (`#100408`) uses its existing volcanic hellfire halo as an intentional chromatic bridge (`dual-register`).

### Alternative H: Plain "Ruby" Naming Without Gemstone Qualifier

* **Pros:** Shorter prose label without Sanskrit vocabulary.
* **Cons:** Invites immediate developer confusion with the Ruby programming language (`#CC342D`).
* **Reason for Rejection:** Rejected by author: `Manikya` (paired with `ruby` on first use in prose) mirrors Prangri's `Indranila` naming convention and avoids language collision.

---

## Non-Functional Requirements

### Security and Privacy

* Sealed Zone-0 `Safety Capsule` hexes (`safety_capsules.{dark,light,hc-dark,hc-light}`) remain unchanged.
* `TOKEN_CAMOUFLAGE` enforces `min_cvd_de >= 0.08` between `accent_primary` and `cedar_border` (`#FDE68A` dark, `#0369A1` light) under normal vision and Machado protanopia, deuteranopia, and tritanopia.
* `TOKEN_ACCENT_WARN_COLLISION` enforces `min_cvd_de >= 0.08` between `accent_primary` and `status_warn` on `sharbh-dark` (`0.2328`) and `sharbh-light` (`0.1415`).
* `sharbh.dev` keeps zero external font or asset network requests and preserves existing strict CSP headers.

### Performance and Budgets

* Zero-relocation `.rodata` stays fixed at `13,164 B` (`< 20,480 B` cap).
* `srx-arcade` shader source stays `<= 5,120 B`.
* `contain_og.rs` PNG cards stay `< 65,536 B`.
* All four `sharbh-dark` elevation stops (`#100408`, `#180C10`, `#211018`, `#311421`) round-trip bit-for-bit through `RGB565` with zero truncation drift.

### Rollout and Rollback

* All Phase 1 edits land in one atomic commit so `git revert` restores the prior identity cleanly.
* Unknown theme slugs fail safe inside `ThemeResolver::select_from_str` (`fallback_reason = Some("unknown_theme_slug")`).
* Users switch back to Obsidian Slate and Forged Rust at runtime with `SRX_THEME=loha` or `theme = "loha"` in `~/.config/srx/config.toml`.
* Deprecated `nalanda`, `nalanda-dark`, and `nalanda-light` configs resolve to `patra`, `patra-dark`, and `patra-light` with `alias_resolved_from` telemetry.

---

### Additional Resources

* [brand/DESIGN.md](../brand/DESIGN.md) — Canonical `schema_version = 2` design-token system and theme rules.
* [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) — Standardized Sharbh Trika iconography and palette roles.
* [brand/tokens.toml](../brand/tokens.toml) — Multi-file token manifest, aliases, ramps, and sealed `Safety Capsule` palettes.
* [design/brand.md](./brand.md) — Token-system crate architecture backing `brand/`.
* [specs/surfaces.md](../specs/surfaces.md) — Responsive breakpoints, TV safe areas, `AccessKit`, and `OverlayDispatcher` rules.

### Future Improvements

* **Optional Register B art refresh (Phase 4):** If Sharbh later shifts the lion body tint inside mythological artwork (`hero.jpg`, `face.jpg`, `trinity-banner.jpg`), keep Emerald left and Sapphire right wings intact and run full continuous limb-attachment QA.
* **Shulni gemstone label parity:** Align Shulni prose on `Marakata (emerald)` alongside `Manikya (ruby)` and `Indranila (sapphire)` if the author approves that naming across all three repos.
* **Automated GitHub Social Preview upload:** Replace the manual Phase 3 upload step in GitHub Repository Settings if GitHub publishes an official API endpoint.

---

## Detailed Implementation Plan

### Target Files to Create, Modify, or Delete

#### 1. `brand/tokens.toml` (Modify — Phase 1)

Replace `nalanda` with `loha` inside `meta.families`. Add `nalanda`, `nalanda-dark`, and `nalanda-light` mapping to `patra`, `patra-dark`, and `patra-light` under `[meta.deprecated_aliases]`. Add `forge`, `forge-dark`, `forge-light`, `slate`, `slate-dark`, and `slate-light` mapping to `loha*` under `[meta.aliases]`. Replace `[families.nalanda]` with `[families.loha]` and update `[families.sharbh]` subtitle to describe Manikya (ruby) obsidian and burnished molten gold. Add `manikya-*` entries under `[anchors.oklch]` and `[anchors.hex]` while keeping legacy `obsidian-slate*` and `forged-rust*` anchors for `loha` and UI glyph bindings.

#### 2. `brand/themes/sharbh.toml` (Modify — Phase 1)

Update `sharbh-dark` (`bg_recessed = #100408`, `bg_canvas = #180C10`, `bg_elevated = #211018`, `bg_overlay = #311421`, `fg_primary = #F8FAFC`, `accent_primary = #DC820A`, `status_warn = #FDE68A`, `del_bg = #E11D48` at `0.26`, `del_fg = #FDA4AF`, retuned `syntax.{keyword,keyword_control,tag}`) and `sharbh-light` (`bg_canvas = #FFF3F7`, `bg_recessed = #F7E7ED`, `bg_elevated = #EFE0E6`, `bg_overlay = #E5D2DA`, `fg_primary = #140B0E`, `accent_primary = #8C4B00`, `accent_on_primary = #FFFFFF`, `status_warn = #3B2F00`, `del_bg = #E11D48` at `0.18`, `del_fg = #7F1D1D`).

#### 3. `brand/themes/loha.toml` (Create — Phase 1)

Copy the previous `sharbh-dark` (`#0D1117`, `#070A0F`, `#161D29`, `#EA580C`) and `sharbh-light` (`#FFFFFF`, `#F6F8FA`, `#EEF2F6`, `#C2410C`) tables verbatim as `loha-dark` and `loha-light` to preserve the neutral slate fallback with full hand-tuned diff and syntax tables.

#### 4. `brand/themes/nalanda.toml` (Delete — Phase 1)

Remove the retired terracotta family file so the built-in catalog stays at `10` families without duplicate red-and-amber entries. Existing user configs resolve through `[meta.deprecated_aliases]` to `patra*`.

#### 5. `.srx/ste-glossary.toml` (Modify — Phase 1)

Register `Manikya` and `loha` as declared Technical Names (`TN`) so ASD-STE100 noun-cluster checks accept them across docs and help text.

#### 6. `crates/srx-docgen/src/tokens.rs` and `crates/srx-docgen/src/check.rs` (Modify — Phase 1)

Replace `nalanda` with `loha` in `FAMILY_SLUGS`, `POLARITY_THEMES`, `slug_to_theme_variant()`, `family_to_variant()`, and `render_tokens_rs()`, and remove silent `_ =>` catch-all fallback arms. Add `TOKEN_DIFF_WASHOUT` (`ΔE_OK >= 0.035` vs `bg_canvas` and `>= 0.025` vs `bg_elevated` across normal, CVD, and `RGB565`). Add `TOKEN_ACCENT_WARN_COLLISION` (`min_cvd_de >= 0.08` on `sharbh-*`). Reconcile `build_c8_theme_lut()` with `prangri/brand/tokens.toml` capsule bank slots (`0..32`). Add cross-submodule parity checks for `prangri/brand/tokens.toml` and `shulni/brand/tokens.toml`. Extend `svg_known_hexes_for()` and `render_palette_table()` to include additive `manikya-*` anchors.

#### 7. `crates/srx-docgen/tests/brand_tokens.rs` (Modify — Phase 1)

Update golden OKLCH and APCA vectors and synthetic collision mutations for `loha` and Manikya. Add tests for `TOKEN_DIFF_WASHOUT`, `TOKEN_ACCENT_WARN_COLLISION`, `nalanda* -> patra*` deprecation, and `forge*`/`slate* -> loha*` aliases.

#### 8. `brand/generated/tokens.rs` (Modify via generator — Phase 1)

Regenerate zero-relocation `.rodata` tables (`10` families, `22` themes, `44` CVD states, `13,164 B`) via `cargo xtask docs sync`, replacing `ThemeFamily::Nalanda` with `ThemeFamily::Loha` and `ThemeId::{NalandaDark,NalandaLight}` with `ThemeId::{LohaDark,LohaLight}`.

#### 9. `crates/srx-icons/src/palette.rs`, `crates/srx-icons/src/theme.rs`, `crates/srx-icons/tests/theme.rs`, and `crates/srx-icons/tests/community.rs` (Modify — Phase 1)

Keep `ColorToken` enum variant names unchanged for `serde` stability while aligning default dark and light hex values with `VER-SURF-34` WCAG AA/AAA rules. Update `ThemeFamily::Loha` references in tests and record `alias_resolved_from` in `ThemeResolver` when resolving `nalanda*`, `forge*`, or `slate*`.

#### 10. `crates/srx-kit/src/lib.rs`, `crates/srx-ui/src/shell.rs`, and `crates/srx-drive/src/workloads.rs` (Modify — Phase 1)

Emit `(theme_slug, theme_family, TOKENS_SCHEMA_SHA256, alias_resolved_from)` through `UiTelemetrySink` and desktop shell diagnostics on theme selection. Extend `VER-SURF-66` in `workloads.rs` to assert a non-zero `RGB565` pixel delta between `SharbhDark` and `LohaDark`.

#### 11. `crates/srx-site/src/theme.rs`, `crates/srx-site/assets/tokens.css`, `crates/srx-site/src/routes.rs`, `crates/srx-site/src/contain_og.rs`, `crates/srx-site/assets/{pitch,arcade,flagship}.css`, and `crates/srx-site/tests/integration.rs` (Modify — Phase 1)

Refactor `emit_core_token_css()` to generate default `sharbh-dark` and `sharbh-light` chrome CSS variables directly from `BrandTokens`. Remove the three hardcoded hex blocks from `assets/tokens.css`. Replace `#fam-nalanda` with `#fam-loha` across `THEME_FAMILIES`, `tokens.css`, and `routes.rs`. Register `guide_eyebrow("manikya")` in `routes.rs` so `every_curated_guide_has_dedicated_docs_hub_eyebrow` passes. Wrap unchanged Register B images in `bg_recessed` containers on `/brand/`. Update `contain_og.rs` (`< 65,536 B` PNG budget), secondary CSS fallback hexes, and literal hex assertions inside `tests/integration.rs`. Keep `#theme-obsidian` as an internal DOM radio ID.

#### 12. `crates/srx-web/src/ui.rs`, `crates/srx-pitch/src/{pptx,pdf,svg_render}.rs`, `crates/srx-arcade/src/{cedar,shaders}.rs`, and `crates/srx-flagship/src/world.rs` (Modify — Phase 1)

Replace `nalanda` with `loha` in `TRINITY_FAMILIES`. Update `BASE_APP_CSS`, pitch slide colors and RGB floats, arcade fog and rim colors (respecting the `5,120 B` shader cap), and flagship runner and board colors to Manikya Ruby-Obsidian and Burnished Molten Gold.

#### 13. `brand/assets/{mark,lockup-dark,lockup-light,trinity-lockup-dark,trinity-lockup-light}.svg` and `brand/print/{mark-dark,mark-light,sticker-diecut}.svg` (Modify — Phase 1)

Keep the Trishula and crescent moon high-luminance silver-white (`L >= 0.92`) optically separating the Emerald left wing and Sapphire right wing. Update the tile background to `#100408`–`#180C10` Manikya Ruby-Obsidian with one low-opacity crimson core glow (`opacity <= 0.22`) and one gold-bezeled (`#DC820A`) ruby collar gem. Simplify geometry at `<= 24 px` for CVD clarity. Keep `brand/print/*.svg` solid opaque fills with zero gradients.

#### 14. `brand/assets/{terminal,budgets,topology,typography}-{dark,light}.svg` (Modify — Phase 1)

Replace hardcoded element hex fills (`#0D1117`, `#070A0F`, `#161D29`, `#30363D`, `#EA580C`, `#C2410C`) with `var(--srx-*)` bound to their `srx:sync` `<style>` blocks so `srx-docgen` updates rendered diagrams automatically.

#### 15. `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `design/brand.md`, and `design/README.md` (Modify — Phase 1)

Codify `brand_register_mode: "dual-register"`, document the Manikya plus `loha` palette and `nalanda -> patra` deprecation, align `design/brand.md` with `schema_version = 2`, and register `design/manikya.md` in `design/README.md`.

#### 16. `prangri/brand/tokens.toml`, `prangri/brand/DESIGN.md`, and `shulni/brand/tokens.toml` (Modify — Phase 1, submodule commits)

Replace `nalanda` with `loha` inside `prangri/brand/tokens.toml` (`shared_trinity_families`) and `prangri/brand/DESIGN.md`. Upgrade `shulni/brand/tokens.toml` to root `schema_version = 2` with `shared_trinity_families`, `upstream_trinity_tokens`, and `[anchors.oklch]`, and resolve `emblem.obsidian_frame`.

#### 17. `brand/assets/{foundry-hero.jpg,icon.jpg,social-preview.png,social-banner.jpg}`, `brand/social/{avatar-mark-512.png,x-header-foundry.jpg,x-header-trinity-lockup.jpg,linkedin-banner-foundry.jpg,youtube-banner-foundry.jpg,og-foundry-1200x630.jpg}`, `brand/wallpapers/{desktop-sharbh-foundry-2560x1440.jpg,ultrawide-sharbh-foundry-3440x1440.jpg,mobile-sharbh-foundry-1290x2796.jpg}`, and `brand/manifest.yaml` (Modify — Phase 2)

Regenerate the Register A Manikya Ruby-Obsidian Foundry hero master while preserving Emerald left and Sapphire right wings. Derive icons, social previews, banners, and wallpapers with `cargo xtask brand sync`, and verify SHA-256 digests with `cargo xtask brand check --pillar sharbh --repo .`.

#### 18. External GitHub Settings and OG Caches (Manual Sync — Phase 3)

Upload the updated `brand/assets/social-preview.png` at `https://github.com/SharbhDev/sharbh/settings` and refresh OG preview caches for `https://sharbh.dev/` on X, LinkedIn, Slack, and Discord.

---

### Verification Plan

* **Token and doc generation (Phase 1):** Run `SRX_NO_PREBUILT=1 cargo xtask docs sync && SRX_NO_PREBUILT=1 cargo xtask docs check`. Confirm zero errors across WCAG, APCA, Machado CVD, `TOKEN_CANVAS_COLLISION`, `TOKEN_CAMOUFLAGE`, `TOKEN_DIFF_WASHOUT`, `TOKEN_ACCENT_WARN_COLLISION`, `RGB565`, `C8`, `GENERATED_DRIFT`, `TOKEN_DRIFT`, and cross-submodule parity.
* **Unit and contract tests (Phase 1):** Run `cargo test -p srx-docgen && cargo test -p srx-icons && cargo test -p srx-kit && cargo test -p srx-drive`. Confirm `10/22/44`, `.rodata = 13,164 B < 20,480 B`, `VER-SURF-34`, `VER-SURF-65`, and `VER-SURF-66` (`SharbhDark` vs `LohaDark`).
* **Site and web checks (Phase 1):** Run `cargo test --manifest-path crates/srx-site/Cargo.toml && SRX_NO_PREBUILT=1 cargo xtask site check`. Confirm `0 B` JS/WASM on static pages, `contain_og.rs` PNGs `< 65,536 B`, and valid `?v=` cache-busting hashes.
* **Workspace lint and parity (Phase 1):** Run `cargo clippy --workspace --all-targets -- -D warnings && cargo xtask validate`. Confirm zero warnings, intact `nx.css`/`nx.rs` byte parity across all three repos, and `srx-arcade` shader size `<= 5,120 B`.
* **Derived rasters and CI (Phase 2):** Run `cargo xtask brand sync && cargo xtask brand check --pillar sharbh --repo .` (`12` assets verified) and verify `.github/workflows/brand-sync.yml` and `.github/workflows/website.yml` pass on GitHub Actions.
* **Live verification (Phase 3):** Check `https://sharbh.dev/`, `https://sharbh.dev/brand/`, and `https://sharbh.dev/build-manifest.json` with `curl -fsSL` for Manikya CSS variables and updated asset hashes, and reload `https://github.com/SharbhDev/sharbh/settings` to confirm the social preview upload.

---

## Research Evidence Base

| Paper / Identifier | Disposition | Domain Brief | Role in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado (2009) grounds linear-RGB CVD simulation matrices for `ΔE_OK >= 0.12`, `TOKEN_CAMOUFLAGE`, `TOKEN_DIFF_WASHOUT`, and `TOKEN_ACCENT_WARN_COLLISION`. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Resolution-independent curve rendering informs `mark.svg` clarity at `16 px` through `68 px` display densities. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Human response-time thresholds bound UI transition durations and zero-math runtime theme swaps. |

---

*Drafted with EGM*
