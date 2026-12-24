# Sharbh Dedicated Design System (`./brand/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Approved (EGM Stages 5-9 reviewed and reconciled)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Font Spec](./font.md) | [ADR-0012](../adr/0012-font.md) | [Master Architecture](./architecture.md) | [GUI & Web Renderer](./renderer.md) | [Release Roadmap](./roadmap.md) | [Design Index](../dossiers/README.md) | [Surfaces Spec](../specs/surfaces.md) | [Verify Spec](../specs/verify.md) | [Sensible Defaults](../features/defaults.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

Sharbh is a local-first, pure-Rust Agentic Development Environment (`ADE`). It ships six user interfaces: `srx` CLI, `srx-tui`, `srx-ui`, `srx-web`, `srx-mobile`, and `srx-kit::tv`. All six surfaces must show consistent colors, clear typography, high contrast, and safe security indicators.

This design builds a dedicated design system inside `./brand/`. One file, `brand/tokens.toml`, acts as the canonical source for visual tokens, themes, and font profiles. Zero-dependency `crates/srx-docgen` checks `brand/tokens.toml`, updates `brand/DESIGN.md` and `brand/ICONOGRAPHY.md`, and generates `brand/generated/tokens.rs`.

`brand/DESIGN.md` owns visual grammar, semantic palette intent, typography rules, and core `ADE` visual contracts. It links to [surfaces.md](../specs/surfaces.md) for breakpoints, TV safe areas, `AccessKit` cadence, and `OverlayDispatcher` behavior.

---

## The Problem

Sharbh has no unified token system today. Five defects block multi-surface parity and safe changes:

1. **Incomplete token coverage:** [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) defines only 10 dark and light hex pairs. It omits elevation surfaces (`canvas`, `recessed`, `elevated`, `overlay`), borders, interactive states, diff tints, `ANSI-16` colors, and Tree-sitter syntax roles.
2. **Color drift and contrast limits:** Checked-in SVGs ([terminal-dark.svg](../brand/assets/terminal-dark.svg), [terminal-light.svg](../brand/assets/terminal-light.svg), [budgets-dark.svg](../brand/assets/budgets-dark.svg), [budgets-light.svg](../brand/assets/budgets-light.svg), [mark.svg](../brand/assets/mark.svg)) and [README.md](../README.md) hold 8 undocumented hex values. Light `#15803D` and `#B45309` measure `4.46:1` on `#EEF2F6` (dots and bars meet the `3.0:1` graphics limit, while text on `#F6F8FA` measures `4.71:1` and `4.72:1`). That `4.46:1` ratio constrains text tokens on `#EEF2F6`. Dark fills `#EA580C` and `#16A34A` with `#F8FAFC` text measure `3.40:1` and `3.15:1` (below `WCAG` AA `4.5:1`).
3. **No perceptual, `CVD`, or terminal checks:** Warm anchors (`forged-rust`, `molten-amber`, `crimson-fury`) sit on the red-green confusion axis against `emerald-seal`. No build check tests color-vision deficiency (`CVD`) separation, blended diff contrast, or `TrueColor` to `NO_COLOR` fallback.
4. **Font license drift and size caps:** Current Google Fonts releases of `Roboto`, `Roboto Mono`, `Arimo`, `Cousine`, `Open Sans`, and `Noto` use `OFL-1.1` (banned in [surfaces.md](../specs/surfaces.md)). `Victor Mono` and `Agave` binaries use `OFL-1.1`. `Hack` uses `Bitstream-Vera`, and `Meslo LG` inherits unverified provenance. Bundled raw font binaries also break the `srx-icons` `< 1 MB` cap and consume `0.45 MiB` to `0.90 MiB` against the `<= 2.0 MiB` gzip cap of `srx-web`.
5. **Untrusted-repository chrome spoof risk:** [surfaces.md](../specs/surfaces.md) (`915`, `934-937`) and [defaults.md](../features/defaults.md) (`41`, `49`) let repo-local `.srx/config.toml` set `[icons].theme` and style keys. A hostile repository could disguise `Cedar` approval sheets, `Tainted` warnings, or Sandbox tier badges.

---

## Goals

* **Single canonical token source (`0.0.1`):** Author `brand/tokens.toml` as the single source. It drives `brand/DESIGN.md` front matter and tables, [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) Section 2, and hash-stamped `brand/generated/tokens.rs` with zero drift.
* **Perceptual `OKLCH` color system:** Keep the 10 Sharabheshwara anchors (`forged-rust`, `molten-amber`, `luminous-gold`, `silver-crescent`, and others) plus `#DC2626` (`crimson-fill`) and 8 promoted SVG tones. Expand them into `OKLCH` ramps for four elevation surfaces, borders, interactive states, `Safety Capsule` styles, diff tints, `ANSI-16` colors, 20 Tree-sitter syntax roles, and `MermaidThemeTokens` (`INV-SURF-20`).
* **Seven polarity themes plus `CVD` mode (`v0.1.0`):** Ship four baseline themes (`dark`, `light`, `hc-dark`, `hc-light`) and three curated themes (`parchment`, `twilight`, `oled`), plus `system` auto-select, in `< 20 KiB` static tables. This amends [surfaces.md](../specs/surfaces.md) (`1248`). Use `hc-dark` and `hc-light` as canonical slugs, and keep `high-contrast-dark` and `high-contrast-light` as deprecated aliases. Compose `cvd_safe = true` across every polarity (14 materialized states), and keep `cvd-safe` as a preset alias.
* **Deterministic accessibility and downgrade checks:** Verify in `srx-docgen check` that foreground and blended background pairs pass `WCAG` 2.1. Require `>= 4.5:1` for standard text, syntax, `ANSI 0..=15`, and Mermaid. Require `>= 7.0:1` for `hc-*` text and `hc-*` focus rings. Require `>= 3.0:1` for standard borders, icons, focus rings, and disabled text. Require Machado (2009) `CVD` separation `ΔE_OK >= 0.12` for `cvd_safe` and `Safety Capsule` pairs. Verify `OKLab` `ANSI-256` (`16..=255`), explicit `ANSI-16`, and `NO_COLOR` fallback. Use a three-tier CI verification pyramid instead of full PR screenshot suites.
* **License-safe typography and asset caps:** Default all six surfaces to native OS font stacks with monospace tabular numerals (`tnum`). Keep `0 B` of font binaries in Git and inside `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web`. Ship the 14-variant first-party `Apache-2.0` `Sharbh Nerd Font` suite (`crates/srx-font`, profiles `sharbh-nf` and `sharbh-nf-mono`, `brand/fonts/sharbh/MANIFEST.toml`) as desktop `srx-ui` sidecar assets alongside optional `Go` and `Go Mono` (`BSD-3-Clause`, `sharbh-go`). Audit staged fonts with `MANIFEST.toml` SHA-256 digests, `SFNT` `name` checks, and `VER-SURF-64`.
* **Fail-closed security and telemetry:** Limit `[theme]`, `[fonts]`, `reduced_motion` relaxation, and `nerd-font` opt-in to `UserGlobal`, `OrgMdm`, and `Cli` layers (`INV-SURF-02`). Reject repo-local `.srx/config.toml` chrome-style keys. Isolate `<workspace>/DESIGN.md` inside `v0.2.0` `srx-design`. Seal `SafetyCapsuleStyle` behind private fields and constructors. Record non-`PII` theme, font-fallback, and rejected-key fields in `srx doctor` and `.srxcap`.

---

## Non-Goals

* Do not add a 13th surface crate (`srx-theme`) or rename `srx-icons`. Keep the 44-crate freeze in [surfaces.md](../specs/surfaces.md).
* Do not bundle `OFL-1.1`, `Bitstream-Vera`, or unverified-provenance fonts. Do not download fonts at runtime.
* Do not embed font binaries inside `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, or `srx-web` in `v0.1.0`.
* Do not run `OKLCH` or `HSL` color math, custom `.toml` theme reads, or procedural theme builds at runtime in `v0.1.0`.
* Do not scaffold `crates/srx-icons` or `crates/srx-web` before their checkpoints in [roadmap.md](./roadmap.md).
* Do not build a visual theme editor, theme marketplace, or `WASI` theme plugin API in `v0.1.0`.
* Do not emit Figma JSON, W3C DTCG JSON, `tokens.json`, SwiftUI, or Jetpack Compose files in `v0.1.0`.
* Do not define 100+ language-specific TextMate scopes (`tm_scopes`) in `brand/tokens.toml`.
* Do not duplicate breakpoint, TV overscan, `AccessKit`, or `OverlayDispatcher` rules inside `brand/DESIGN.md`.

---

## Open Questions

None remain open. All choices from [sharbh.md](./sharbh.md) and EGM Stages 5-9 are resolved. Exact TOML rules, golden `OKLCH` vectors, and `VER-SURF-63..66` sit in the Detailed Implementation Plan.

---

## Critical User Journeys (CUJs)

### CUJ 1: Contributor Updates a Design Token Without Drift

* **Given:** A contributor edits one `OKLCH` anchor or semantic role inside `brand/tokens.toml` on a clean worktree.
* **When:** The contributor runs `SRX_NO_PREBUILT=1 cargo xtask docs sync` and `SRX_NO_PREBUILT=1 cargo xtask docs check`.
* **Then:** `SRX_NO_PREBUILT=1` forces a local source build of `srx-docgen`. `srx-docgen` parses the TOML subset, lowers out-of-gamut chroma into sRGB without hue or lightness shift, and checks every `WCAG` and `CVD` pair. It updates `brand/DESIGN.md`, updates [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) Section 2, writes `brand/generated/tokens.rs`, and exits `0`. If a pair fails contrast, `srx-docgen` exits non-zero and prints `file:line`, token IDs, measured ratio, required ratio, and the exact `OKLCH L` shift.

### CUJ 2: Untrusted Repository Attempts Chrome or `Safety Capsule` Spoof

* **Given:** A user opens an untrusted repository with chrome-style keys in `.srx/config.toml` and a hostile `<workspace>/DESIGN.md`.
* **When:** Sharbh loads config and displays a `Cedar` approval sheet and a `Tainted` banner in `srx-ui` or `srx-tui`.
* **Then:** Sharbh ignores all repo-local chrome-style keys, `reduced_motion` relaxations, and `nerd-font` opt-ins. It logs rejected key names in `srx doctor` and `.srxcap` (`K-INV-12` scrubbed). It keeps `<workspace>/DESIGN.md` inside `v0.2.0` `srx-design` preview checks only. It draws `Cedar` and `Tainted` indicators with sealed `SafetyCapsuleStyle` tokens and bracketed text markers in `srx-tui`.

### CUJ 3: User Switches Themes, `CVD` Mode, and Fonts Across Six Surfaces

* **Given:** A user sets `theme = "parchment"`, `cvd_safe = true`, and `font_profile = "sharbh-go"` in `~/.config/srx/config.toml`. The user opens `srx-ui`, SSH `srx-tui` (`xterm-256color` and `NO_COLOR=1`), `srx-web`, `srx-mobile`, and `srx-kit::tv`.
* **When:** Each surface reads the active theme and font profile.
* **Then:** `srx-ui` shows `parchment` with `cvd_safe` signal hues and maps desktop sidecar `Go` and `Go Mono` on demand. `srx-tui` emits `OKLab` `ANSI-256` colors in `xterm-256color`, and strips all SGR colors under `NO_COLOR=1` while it keeps glyph silhouettes and `+`/`-` gutters. `srx-web` and `srx-mobile` use native OS font stacks (`0 B` bundled fonts). `srx-kit::tv` sets `>= 24 sp` body text, `>= 40 sp` headers, and high-contrast D-pad focus rings.

### CUJ 4: User Selects Built-In Themes, `CVD` Safety, and Fallback Safely (`v0.1.0`)

* **Given:** A user sets an invalid built-in slug (`theme = "ocean"`), `cvd_safe = true`, and `auto_hc = true` in `~/.config/srx/config.toml`.
* **When:** `srx-icons::theme::ThemeResolver` resolves the active theme at startup.
* **Then:** `ThemeResolver` rejects the unknown slug and falls back in memory to `system` (or `dark` when OS polarity is unavailable). It keeps `cvd_safe = true` and `auto_hc = true` active. `srx doctor` logs the invalid slug and the `theme_fallback_reason` value. User-authored `~/.config/srx/themes/<slug>.toml` files defer to `v0.2.0` (ahead-of-time compiled into a hash-keyed cache).

---

## Technical Plan (Architecture)

### 1. System Architecture and Single-Source Pipeline

One canonical file (`brand/tokens.toml`) drives documentation sync, build-time validation, and static token output across six Sharbh surfaces. Zero-dependency `crates/srx-docgen` runs all color math and contrast checks at sync and CI time. Runtime binaries run zero `OKLCH` math.

Checkpoint tags map to [roadmap.md](./roadmap.md). `0B` builds `srxd`, `srx`, and leaf `srx-icons`. `0C` builds `srx-tui`. `0D` builds desktop `srx-kit` and `srx-ui`. `0E` builds `srx-mobile` and `srx-relay`.

```mermaid
flowchart TD
    Tokens["brand/tokens.toml (Strict TOML Subset)"] --> Docgen["crates/srx-docgen (Zero-Dep Validator)"]
    Docgen --> DesignMd["brand/DESIGN.md (YAML Front Matter and Prose)"]
    Docgen --> IconMd["brand/ICONOGRAPHY.md (Section 2 Palette)"]
    Docgen --> GenRs["brand/generated/tokens.rs (Static Tables)"]
    GenRs -->|"0B Promotion"| IconsCrate["srx-icons::theme (Tokens and ThemeResolver)"]
    IconsCrate -->|"Re-Export"| KitCrate["srx-kit::theme (Breakpoints and TV Scale)"]
    IconsCrate --> Cli["srx CLI (ANSI and NO_COLOR)"]
    IconsCrate --> Tui["srx-tui (Ratatui, TrueColor, 256, 16)"]
    KitCrate --> Gui["srx-ui (gpui and Sidecar Go Fonts at 0D)"]
    KitCrate --> Mobile["srx-mobile (postcard over srx_mobile.h at 0E)"]
    KitCrate --> Tv["srx-kit::tv (10-Foot Kiosk Scale)"]
    GenRs -.->|"v0.3.0 CSS Emit"| Web["srx-web (CSS Custom Properties, 0 B Fonts)"]
```

### 2. Strict `brand/tokens.toml` Schema and Token Taxonomy

`crates/srx-docgen` has zero external crates. To keep zero dependencies, `brand/tokens.toml` uses a fail-closed TOML 1.0 subset (`schema_version = 1`):

* **Accepted constructs:** `[a.b.c]` headers, double-quoted strings, `f64` arrays of length 3 (`NaN` and `inf` forbidden), integers, booleans, flat string arrays, `#` comments, and `@ramp.<hue>.<step>` aliases.
* **Rejected constructs:** Inline tables, multiline strings, dotted keys, dates, duplicate keys or tables, unquoted hex codes, unknown keys, cyclic aliases, and broken aliases. `srx-docgen` exits non-zero with `file:line` errors and never uses catch-all ignore arms.
* **Token layer names:** Use Technical Names **`Primitive`**, **`Semantic`**, and **`Component`**. Do not use `Tier-1` or `Tier-2` for token layers, because `Tier 1-3` names Sandbox Isolation Tiers in [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md).

**Schema Taxonomy (`brand/tokens.toml`):**

| Layer | Section Prefix | Responsibility |
| :--- | :--- | :--- |
| Meta | `[meta]`, `[meta.deprecated_aliases]` | Schema version, default theme, 7 polarity slugs, `system` resolver, `cvd-safe` preset alias, deprecated slug map. |
| `Primitive` | `[anchors.oklch]`, `[anchors.hex]`, `[ramps.<hue>]` | 10 Sharabheshwara anchors, `crimson-fill` (`#DC2626`), 8 SVG tones, and shared quoted-step `OKLCH` ramps. |
| `Semantic` | `[themes.<slug>]`, `[themes.<slug>.chrome]`, `[cvd_overlay]` | Contrast floors, 4 elevation surfaces, borders, interactive states, `MermaidThemeTokens`, and `cvd_safe` hue remaps. |
| `Component` | `[themes.<slug>.safety_capsule]`, `.diff`, `.ansi`, `.syntax` | 12 locked `Safety Capsule` elements, diff and hunk tints, `ANSI-16` plus explicit index map, and 20 Tree-sitter roles. |
| Typography | `[typography.profiles.<slug>]` | `system-native` OS font stack arrays and `0D` desktop sidecar `sharbh-go` metadata. |
| Motion | `[motion]` | `reduced_motion_ms = 0`, transition bounds, and `max_flash_hz = 3` (`WCAG` 2.3.1). |

Surface geometry (`hairline_min_px`, `touch_target_min_pt`, TV overscan, and breakpoints) stays in [surfaces.md](../specs/surfaces.md) and [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md). `brand/DESIGN.md` links to those files. `tm_scopes` stays out of `brand/tokens.toml`.

### 3. Build-Time Color Math, `WCAG` Matrix, `CVD` Simulation, and Terminal Ladder

`srx-docgen` executes all color math in deterministic `f64` arithmetic pinned by golden test vectors in the Detailed Implementation Plan:

* **`OKLCH` to sRGB8:** Convert `OKLCH` to `OKLab` and linear sRGB with Ottosson (2020) `f64` matrices. Apply the IEC 61966-2-1 curve (`0.0031308` threshold) and round half away from zero to `u8`.
* **Out-of-gamut chroma reduction:** Do not clamp RGB channels directly. Run CSS Color 4 binary search (`clamp_chroma_to_srgb`, fixed `L` and `H`, `[0, C]`, max 32 iterations, `1e-4` tolerance). Emit `#RRGGBB` sRGB as default. Defer `Display-P3` CSS output to `v0.3.0` `srx-web`.
* **Alpha blend:** Blend translucent tints (`bg_hover`, `bg_selection`, `diff.*.bg`, `bg_overlay`) in sRGB over their concrete surface (`bg_canvas`, `bg_recessed`, `bg_elevated`). Then compute `WCAG` 2.1 relative luminance (`0.04045` threshold).
* **Explicit `WCAG` 2.1 pair matrix:**

| Theme Class | Text, Syntax, `ANSI 0..=15`, `on_*`, Mermaid | Borders, Icons, `disabled` Text | Focus Ring | `CVD` `ΔE_OK` Floor |
| :--- | :--- | :--- | :--- | :--- |
| Standard (`dark`, `light`, `parchment`, `twilight`, `oled`) | `>= 4.5:1` | `>= 3.0:1` | `>= 3.0:1` | Audited; advisory warning |
| High-Contrast (`hc-dark`, `hc-light`) | `>= 7.0:1` | `>= 4.5:1` | `>= 7.0:1` | Audited; advisory warning |
| `cvd_safe = true` and `Safety Capsule` (all polarities) | Polarity floor (`4.5:1` or `7.0:1`) | Polarity floor | Polarity floor | `>= 0.12` (hard fail) |

* **Actionable diagnostics:** On contrast failure, `srx-docgen` prints `file:line [TOKEN_CONTRAST]`, theme ID, foreground key, background key, hex codes, measured ratio, required ratio, and exact minimal `OKLCH L` shift.
* **`CVD` simulation:** Apply Machado (2009) severity `1.0` linear-RGB matrices for protanopia, deuteranopia, and tritanopia. Compute post-simulation Euclidean `ΔE_OK` across status pairs and diff add/delete pairs.
* **Theme guardrails:** `oled` (`#000000` canvas) enforces `ink_max_l <= 0.92` (`OKLCH L`) and `1 px` hairlines instead of drop shadows, aligned to TV pixel-shift (`VER-SURF-50`). `parchment` (`OKLCH L` ~ `0.94`) and `twilight` (`OKLCH L` ~ `0.22-0.25`) pass the identical matrix across all four elevation surfaces. OS High Contrast overrides `oled` to `hc-dark` unless `auto_hc = false`.
* **Terminal output ladder (`srx` and `srx-tui`):**
  1. `NO_COLOR` or `TERM=dumb`: emit zero SGR color codes. Keep bold, underline, reverse, `BMP`/ASCII silhouettes (`BMP` means Unicode Basic Multilingual Plane), and `+`/`-` gutters (`INV-SURF-13`).
  2. `ANSI-16`: emit the explicit per-role `ansi16` index (`0..=15` or `Reset`) from `brand/tokens.toml`.
  3. `ANSI-256`: emit the nearest `OKLab` Euclidean index in `16..=255` (never host-remappable `0..=15`). Verify quantized `ANSI-256` contrast on target polarity backgrounds.
  4. `TrueColor` (`COLORTERM=truecolor` or `24bit`): emit sRGB8.

### 4. Crate Ownership, Minimal Feature Set, and Surface Contracts

Generated tokens inside `srx-kit::theme` would create a Cargo cycle (`srx-kit` depends on `srx-icons`). Instead, promote zero-dependency leaf crate `srx-icons` from Checkpoint `0D` to Checkpoint `0B` in [roadmap.md](./roadmap.md) (`0B`: `6 -> 7`, `0D`: `5 -> 4`, `self_host_checkpoint`: `18 -> 19`). Totals stay `30` (`v0.1.0`) and `44` (full roadmap). This removes `include!()` hacks and preserves one `ThemeResolver` across all six surfaces.

| Checkpoint | Owner | Role |
| :--- | :--- | :--- |
| `0.0.x` (pre-`0B`) | `brand/generated/tokens.rs` | Committed hash-stamped Rust token file, compile-checked by `rustc --crate-type lib`. Zero new crates. |
| `0B` | `srx-icons::theme` | Zero-dep leaf crate with static tokens and pure headless `ThemeResolver`. Preserves 10-variant `ColorToken`. |
| `0D` | `srx-kit::theme` | Re-exports `srx_icons::theme`. Adds responsive breakpoints and `srx-kit::tv` scale rules. |

**Cargo features on `srx-icons`:**

| Feature | Payload | Static Size |
| :--- | :--- | :--- |
| Default (unconditional) | All 7 polarity themes materialized with `cvd_safe` (`THEMES[7][2]`), `SafetyCapsuleStyle`, `ColorToken` map, 20 syntax roles, and headless `ThemeResolver` | `< 20 KiB` (`< 16 KiB` themes + `< 4 KiB` syntax) |
| `svg-assets` (optional) | First-party `Apache-2.0` vector IR renderer and brand SVG marks (never fonts) | `< 350 KiB` |

`srx-docgen` materializes all `7 x 2 = 14` `&'static ThemeSpec` states at build time. Unchanged sub-structs share static references. Runtime code executes zero `[cvd_overlay]` delta math.

Illustrative public API in `brand/generated/tokens.rs` (`no_std`-friendly, zero heap allocations):

```rust
pub const TOKENS_SCHEMA_SHA256: &str = "..."; // SHA-256 of LF-normalized brand/tokens.toml

pub struct Rgba8 { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }
pub enum AnsiColor { Index16(u8), Index256(u8), TrueColor(Rgba8), Reset }

pub enum ThemeId { Dark, Light, HcDark, HcLight, Parchment, Twilight, Oled }
pub struct ThemeSelection { pub id: ThemeId, pub cvd_safe: bool }
pub struct ChromeColor(Rgba8);

#[non_exhaustive]
pub struct SafetyCapsuleStyle {
    bg: Rgba8,
    fg: Rgba8,
    border: Rgba8,
    outer_halo: Rgba8,
    outer_halo_px: u8,
    scrim_min_alpha: u8, // 0..=255 scale; 140 equals 0.55 opacity
    // Private fields and private constructor in srx-icons only
}

pub static THEMES: [[&'static ThemeSpec; 2]; 7] = [/* [polarity][cvd_safe] */];
```

**Six-surface projection contracts:**

| Surface | Token Delivery | Font Delivery (`v0.1.0`) | Adapter Location |
| :--- | :--- | :--- | :--- |
| `srx` CLI | `srx-icons::theme` | Host terminal (`0 B`) | `srx` ANSI / `NO_COLOR` writer |
| `srx-tui` | `srx-icons::theme` | Host terminal (`0 B`) | `From<AnsiColor>` for `ratatui::style::Color` |
| `srx-ui` | `srx-kit::theme` | OS stacks default; `0D` sidecar `Go` and `Go Mono` | `From<Rgba8>` for `gpui::Hsla` |
| `srx-web` (`v0.3.0`) | Future `brand/generated/tokens.css` | Metric-adjusted OS stacks (`0 B`) | CSS custom properties |
| `srx-mobile` (`0E`) | `postcard` frames over frozen 8-symbol `srx_mobile.h` | Native OS sans and mono stacks (`0 B`) | Mobile host bridge |
| `srx-kit::tv` | `srx-kit::theme` + TV scale rules | OS and TV stacks (`>= 24 sp` / `>= 40 sp`, `0 B`) | Shared kiosk projection |

### 5. Allowlisted Font Delivery and Stage 3 (`0D`) Audit

* **Zero bundled fonts in core crates and web:** `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web` carry `0 B` of font binaries in `v0.1.0`. All surfaces default to native OS stacks (`system-ui`, `ui-monospace`, and Linux fallbacks `Liberation Sans`, `Liberation Mono`, `DejaVu Sans Mono`). Users may pick any local OS font (even `OFL-1.1` fonts) in `UserGlobal` config.
* **Desktop sidecar assets (Stage 3, `0D`):** Commit `Go-Regular.ttf`, `Go-Bold.ttf`, `Go-Mono.ttf`, and `Go-Mono-Bold.ttf` (`BSD-3-Clause`) with a colocated `LICENSE` file under `brand/fonts/go/` (outside `brand/assets/`). `crates/srx-xtask/src/package/{macos,linux,windows}.rs` and `scripts/sharbh.wxs` stage them as read-only desktop `srx-ui` sidecars. `srx-ui` maps them on demand when `font_profile = "sharbh-go"`. Do not ship `Monoid` in `v0.1.0`.
* **Gate 2 audit (Stage 3, `0D`):** Pin `file`, `family`, `weight`, `upstream_version`, `upstream_commit`, `spdx`, `sha256`, `max_bytes`, and `notice_entry` inside `brand/fonts/go/MANIFEST.toml`. Verify SHA-256 and `SFNT` `name` tables with `ttf-parser` and workspace `sha2` in Gate 2 CI. Check IDs `0`, `8`, `10`, `13`, and `14` in UTF-16BE and MacRoman (`SFNT` is the font container format). Fail closed if `OFL` or `Open Font License` appears. Do not add a font parser to zero-dependency `srx-docgen`.
* **Tabular numerals and Dynamic Type:** Require monospace for numeric telemetry, diff line counts, timers, and RSS meters because several Linux sans fonts ignore `tnum`. Compose logical type scales with OS Dynamic Type up to `200%`.

### 6. `srx-docgen` Integration and Front-Matter Sync

* **Shared front-matter strip helper:** `"brand"` is already in `HEADER_DIRS` in [check.rs](../crates/srx-docgen/src/check.rs). Add `strip_frontmatter(text: &str) -> (usize, &str)` to return skipped line count and slice. Call it from `sync_text_with_options` ([render.rs](../crates/srx-docgen/src/render.rs)) to keep the 20-line window. Call it from all `check.rs` passes so `Violation.line` stays 1-based.
* **Deterministic YAML regeneration:** Regenerate the full line-1 `--- ... ---` block of `brand/DESIGN.md` from `brand/tokens.toml` with `# GENERATED FROM brand/tokens.toml`. Emit zero HTML sync comments inside YAML. Reject drift with `DESIGN_FRONTMATTER_DRIFT`.
* **Severity enum and fault isolation:** Add `Severity::{Error, Warning}` to `Violation` in `check.rs` so advisory `CVD` warnings print without a failed exit code. Wrap token scan data in `Result` on `RepoFacts` in `scan.rs` so `srx-docgen stats` still runs when `brand/tokens.toml` fails validation.
* **Helper reuse:** Reuse `pub(crate)` `strip_toml_comment` and `parse_quoted_string` from [glossary.rs](../crates/srx-docgen/src/glossary.rs). Add a small pure-Rust FIPS 180-4 `crates/srx-docgen/src/sha256.rs` module to compute `TOKENS_SCHEMA_SHA256` over LF-normalized `brand/tokens.toml`.
* **Sync blocks and `#RRGGBB` checks:** Register `brand_palette_table`, `brand_themes_table`, and `brand_fonts_table` in `render.rs`. Wrap [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) Section 2 in `<!-- srx:sync:start:brand_palette_table -->` and `<!-- srx:sync:end:brand_palette_table -->`. Add `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` to `STYLE_STRICT_DOCS` (`check.rs`) and to `support_docs` (`render.rs`; `brand/ICONOGRAPHY.md` is already linked in `render.rs`). Scan non-fenced lines in `brand/*.md` and `brand/assets/*.svg` (`terminal-*.svg`, `budgets-*.svg` with guarded `/* srx:sync:start:svg_palette_* */` `<style>` blocks) for hexes absent from `brand/tokens.toml`.
* **Hook stage and prebuilt guard:** [dispatch.rs](../crates/srx-xtask/src/dispatch.rs) (`92-150`) already checks source mtimes with `prebuilt_is_fresh()`, so `SRX_DOCGEN_SCHEMA_REV` and `--schema-rev` are unnecessary. In `sync_repo` (`lib.rs`), call `create_dir_all("brand/generated")` and print only changed paths to stdout. [hook.rs](../crates/srx-xtask/src/hook.rs) (`62-93`) stages stdout paths automatically and skips global sync when `SRX_WORKER=1`.

### 7. Security Boundary, Chromatic Airlock, and Telemetry

```mermaid
flowchart TD
    OrgLock["OrgMdm Locked Policy"] --> Sel["Axis 1: Theme Selection"]
    OsHc["OS High Contrast (unless auto_hc = false)"] --> Sel
    CliEnv["CLI --theme and Env SRX_THEME"] --> Sel
    UserCfg["UserGlobal config.toml"] --> Sel
    OrgDef["OrgMdm Default Policy"] --> Sel
    OsPol["OS Light or Dark (system)"] --> Sel
    DefaultDark["Fallback: dark"] --> Sel
    Sel --> ThemeSpec["Resolved ThemeSpec (7 x 2 Static Table)"]
    ThemeSpec --> Airlock["Axis 2: Safety Airlock (Canvas OKLCH L and HC)"]
    Airlock --> Capsule["Sealed SafetyCapsuleStyle (Immutable)"]
    ThemeSpec --> Chrome["ChromeColor (User-Themable)"]
    Chrome --> Cap["Axis 3: Output Capability (NO_COLOR, 16, 256, TrueColor)"]
    Capsule --> Cap
    Cap --> Surfaces["All Six Sharbh Surfaces"]
    RepoCfg["Repo .srx/config.toml (Untrusted)"] -->|"Chrome, Font, Motion, nerd-font Keys"| Reject["Reject Key + Log in srx doctor"]
    RepoDesign["Workspace DESIGN.md (RepoUnverified)"] --> SrxDesign["v0.2.0 srx-design Only (No ThemeSpec Path)"]
```

* **Axis 1 (Theme Selection):** `OrgMdm (locked)` > `OS High Contrast (unless auto_hc = false)` > `CLI (--theme)` > `Env (SRX_THEME)` > `UserGlobal` > `OrgMdm (defaults)` > `OS Light/Dark (system)` > `dark`. Declare `auto_hc: bool` (default `true`) and `SRX_THEME` in `specs/surfaces.md` §3.3. If `cvd-safe` is passed as theme slug, resolve `system` + `cvd_safe = true` (explicit `cvd_safe = false` overrides).
* **Axis 2 (Safety Airlock):** Compute `SealedDark`, `SealedLight`, `SealedHcDark`, or `SealedHcLight` from resolved canvas `OKLCH L` and HC state. `SafetyCapsuleStyle` carries only chromatic fields (`bg`, `fg`, `border`, `outer_halo`, `outer_halo_px`, `scrim_min_alpha: u8` where `140` equals `0.55`). In terminals, bracketed markers (`[NON-REVERSIBLE]`, `[TAINTED]`), glyph silhouettes ([ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) §5), and bold/reverse attributes form the primary fail-closed guarantee across all modes. `TrueColor` reduces host `OSC 4` remap risk only when emitted. Lock capsule font to native OS sans or mono stacks.
* **12 locked `Safety Capsule` elements:**
  1. `Cedar` approval card (`bg`, `fg`, `border`).
  2. `Cedar` `non_reversible` accent.
  3. `Cedar` `deny` control.
  4. `Cedar` `allow` control.
  5. `Tainted` and `UntrustedExternal` banner.
  6. `Tier1MicroVm` badge.
  7. `Tier2OsSandbox` badge.
  8. `Tier3Worktree` badge.
  9. `Egress` posture badge.
  10. `Circuit Breaker Open` banner.
  11. `INV-SURF-24` Punycode and Bidi warning.
  12. `ToolGate: OsSandboxOnly`, TV Read-Only/`STALE`, and global `focus_ring` group mapped by key in `brand/tokens.toml`.
* **Axis 3 (Output Capability):** `NO_COLOR` / `TERM=dumb` > `ANSI-16` > `ANSI-256` > `TrueColor`. Zero SGR colors leave `NO_COLOR` mode.
* **Config migration and untrusted-repo defense:** Move theme and font settings from `[icons]` to `UserGlobal`/`OrgMdm`/`Cli`-only `[theme]` and `[fonts]` tables. Restrict `reduced_motion` relaxation and `nerd-font` opt-in to non-repo layers (`INV-SURF-02`). Accept legacy `UserGlobal` `[icons].theme` during `v0.1.0` with a deprecation warning in `srx doctor`.
* **Telemetry schema (`specs/surfaces.md` §2.2):** Define `pub struct UiTelemetryEvent` with enum-only or `"custom"` `font_profile` (never raw OS font names), `theme_id`, `theme_source`, `cvd_safe`, `tokens_schema_sha256`, `font_fallback_reason`, `safety_capsule_lock_enforced`, and `K-INV-12`-scrubbed `rejected_repo_style_keys`. Show resolved layers in `srx config show --defaults`.

---

## Alternatives Considered

### Alternative A: Standalone `brand/DESIGN.md` or Visual Prose Inside `specs/surfaces.md`

* **Pros:** A standalone Markdown file needs no TOML parser. Prose inside [surfaces.md](../specs/surfaces.md) lowers the file count.
* **Cons:** A Markdown-only token list drifts from [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) and compiled Rust tokens. Visual intent inside `specs/surfaces.md` mixes design grammar with runtime trait specs.
* **Reason for Rejection:** Sharbh needs one machine-readable source (`brand/tokens.toml`) that updates `brand/DESIGN.md`, [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md), and `brand/generated/tokens.rs` with zero drift.

### Alternative B: New `srx-theme` Crate, `include!()` Hacks, or Tokens Inside `srx-kit::theme`

* **Pros:** A dedicated `srx-theme` crate isolates theme types. Direct generation into `srx-kit::theme` keeps tokens beside `ThemeResolver`.
* **Cons:** `srx-theme` breaks the 44-crate freeze. Tokens inside `srx-kit::theme` create a Cargo cycle with `srx-icons` and pull `srx-editor` into CLI and TUI builds. `include!()` across crates breaks `cargo package` and duplicates types.
* **Reason for Rejection:** Keep the 44-crate freeze and promote zero-dep leaf `srx-icons` (tokens plus headless `ThemeResolver`) from `0D` to `0B` in [roadmap.md](./roadmap.md).

### Alternative C: Bundled `OFL-1.1` Fonts or Embedded TTFs in `srx-icons` and `srx-web`

* **Pros:** Bundled `JetBrains Mono`, `Inter`, `Roboto`, or `Hack` give identical fonts on every host.
* **Cons:** `OFL-1.1` violates [AGENTS.md](../AGENTS.md) and [surfaces.md](../specs/surfaces.md). `Hack` uses `Bitstream-Vera`, and `Meslo LG` inherits unverified provenance. Roughly `900 KB` of raw TTFs consume `0.45 MiB` to `0.90 MiB` and press the `< 1 MB` `srx-icons` cap and `<= 2.0 MiB` `srx-web` gzip cap.
* **Reason for Rejection:** Keep the `OFL-1.1` ban, zero-download rule, and `0 B` font binaries in `srx-icons`, CLI, TUI, mobile, and `srx-web`.

### Alternative D: Zero Desktop Sidecars, `Monoid` Bundle, or Detached Font Metrics

* **Pros:** Zero sidecars shrink desktop installers. Optional `Monoid` adds a ligature monospace choice. Detached metrics avoid font outlines.
* **Cons:** Zero sidecars remove uniform `srx-ui` output on minimal Linux hosts. Dual-licensed `Monoid` (`MIT OR OFL-1.1`) adds license audit friction in `v0.1.0`. Detached metrics misalign carets on unmatched OS outlines.
* **Reason for Rejection:** Ship the 14-variant `Apache-2.0` `Sharbh Nerd Font` suite (`crates/srx-font`) and optional `Go` and `Go Mono` (`BSD-3-Clause`) as desktop `srx-ui` sidecars at `0D`, drop `Monoid` from `v0.1.0`, and never pair detached metrics with unmatched outlines.

### Alternative E: Runtime `OKLCH` Math, Custom `.toml` Overrides in `v0.1.0`, or `toml` in `srx-docgen`

* **Pros:** Runtime color math and override files enable live edits. External `toml` and `serde` crates remove a subset parser.
* **Cons:** Runtime math adds binary size and latency. Runtime `.toml` files break `wasm32` purity, duplicate `srx-docgen` math, and require `O_NOFOLLOW`, `Cow`, and `.bak` logic in `v0.1.0`. External crates slow pre-commit `srx-docgen` builds.
* **Reason for Rejection:** Defer custom `~/.config/srx/themes/<slug>.toml` files to `v0.2.0` (ahead-of-time compiled into a hash-keyed cache). Keep zero runtime math and zero dependencies in `srx-docgen`.

### Alternative F: Defer Curated Themes or High-Contrast Modes to `v0.2.0`

* **Pros:** Only `dark` and `light` cut initial palette work before Checkpoint `0D`.
* **Cons:** Deferral delays accessibility modes and leaves six-surface parity incomplete at GA.
* **Reason for Rejection:** `< 20 KiB` static tables let all 7 polarity themes and `cvd_safe` ship in `v0.1.0` once [surfaces.md](../specs/surfaces.md) (`1248`) is amended.

### Alternative G: Paired `cvd-dark`/`cvd-light` Themes and `high-contrast-*` Canonical Slugs

* **Pros:** Paired themes avoid a boolean flag. Long slugs match older prose lines.
* **Cons:** Paired themes double palette rows across every polarity. Long slugs add CLI friction.
* **Reason for Rejection:** Use `cvd_safe = true` across every polarity (materialized at build time) and canonical `hc-dark`/`hc-light` slugs with deprecated aliases.

### Alternative H: Repo-Local Tints, Foreground-Only Locks, and HTML Markers in YAML

* **Pros:** Repo-local tints mark each project visually. Foreground locks simplify checks. HTML markers reuse one sync parser.
* **Cons:** Repo-local styles open spoof paths on `Cedar` and `Tainted` cards. Foreground-only locks let a background color hide warnings. HTML comments break YAML front matter.
* **Reason for Rejection:** Forbid repo-local chrome styles (`INV-SURF-02`), seal full opaque `SafetyCapsuleStyle` tuples, and regenerate full YAML front matter (`DESIGN_FRONTMATTER_DRIFT`).

### Alternative I: Multi-Screen GPU `pixeldiff` on Every PR and Premature `tokens.json`/`tokens.css`

* **Pros:** Full PR screenshots catch rare GPU diffs early. Early JSON and CSS files prepare future consumers.
* **Cons:** 7 themes across 3 GPU backends (`Metal`, `WARP`, `lavapipe`) create `100-240+` slow PNG jobs per PR. Unconsumed `tokens.json` and `tokens.css` rot before `0E` and `v0.3.0`.
* **Reason for Rejection:** Use the 3-tier CI pyramid, emit only `tokens.rs` in Stage 1, lock `srx-mobile` to `postcard`, and defer `tokens.css` to `v0.3.0`.

---

## Risks & Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Cross-OS `f64` round drift between macOS `libSystem` and Linux `glibc` | 1-bit `#RRGGBB` mismatch on CI | Pin Ottosson `f64` math, round half away from zero, and lock 6 golden test vectors in `srx-docgen`. |
| Minimal Linux hosts without `Go` sidecar fonts | Absent monospace or glyph fallback | Keep `system-native` OS fallback arrays (`Liberation`, `DejaVu`) and verify `font_fallback_reason` in `srx doctor`. |
| `MermaidThemeTokens` migration from `ColorToken` to `ThemeSpec` fields | Compile break in `srx-kit` and `srx-ui` | Update `MermaidThemeTokens` in `specs/surfaces.md` (`504-510`) while `GlyphSpec::color: ColorToken` stays intact. |
| Deprecated `high-contrast-*` slug removal too early | Broken `UserGlobal` configs | Keep `high-contrast-dark` and `high-contrast-light` as mapped aliases with `srx doctor` warnings across `v0.1.0`. |

---

## Non-Functional Requirements

* **Security and Privacy:**
  * Reject repo-local `.srx/config.toml` chrome-style keys, `reduced_motion` relaxations, and `nerd-font` opt-ins (`INV-SURF-02`). Isolate `<workspace>/DESIGN.md` to `v0.2.0` `srx-design` (`VER-SURF-57`).
  * Enforce sealed chromatic `SafetyCapsuleStyle` invariants, native OS capsule fonts, bracketed terminal markers, and glyph silhouettes ([ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) §5).
  * Emit enum-only or `"custom"` `font_profile` values in `UiTelemetryEvent` (zero raw OS font names) and scrub rejected keys with `K-INV-12`.
  * Audit Stage 3 (`0D`) sidecar fonts at Gate 2 CI with `ttf-parser` and `sha2`. Fail closed on `OFL` or `Open Font License` in `SFNT` `name` IDs `0`, `8`, `10`, `13`, and `14`.
* **Performance, Size, and Latency Budgets:**
  * Run zero `OKLCH` math at runtime. Switch built-in themes with one `O(1)` `&'static ThemeSpec` pointer swap (`0 B` heap).
  * Keep static token tables `< 20 KiB` total (`< 16 KiB` materialized `THEMES[7][2]` plus `< 4 KiB` syntax tokens).
  * Keep `0 B` of font binaries in `srx-icons` (`< 350 KiB` with `svg-assets`, `< 1 MB` cap), `srx` (`< 20 MB` RSS), and `srx-tui` (`< 30 MB` RSS). Keep `0 B` in `srx-mobile-nse` (`<= 12 MiB` RAM) and `srx-web` (`<= 2.0 MiB` gzip).
  * Map desktop `srx-ui` sidecar fonts on demand. Keep `srx-docgen check` token math under `100 ms` on a reference CI runner.
* **Rollout, Compatibility, and Rollback:**
  * Stage delivery across four milestones: `0.0.x` (Stage 1) and `0B`/`0C` (`srx-icons`, `srx`, `srx-tui`). Follow with `0D`/`0E` (`srx-kit`, `srx-ui`, `srx-mobile`, TV) and `v0.2.0`/`v0.3.0` (`srx-design`, `srx-web`, custom `.toml` overrides).
  * Keep the 10-variant `srx_icons::ColorToken` enum and deprecated `high-contrast-*` aliases. Fall back to `system` or `dark` on unknown built-in slugs and log `theme_fallback_reason`.

---

## Future Improvements

* **`v0.2.0` custom theme files:** Compile `~/.config/srx/themes/<slug>.toml` overrides ahead of time into a hash-keyed cache with full `WCAG` and `CVD` checks.
* **`v0.2.0` `srx-design` live audit:** Check target workspace `DESIGN.md` tokens against Sharbh contrast rules. Never alter `ADE` chrome.
* **`v0.4.0` `WASI` theme packs:** Allow sandboxed user theme plugins inside `srx-wasm` while `SafetyCapsuleStyle` stays sealed at compile time.
* **First-party `Apache-2.0` typeface track (shipped in `crates/srx-font`):** Zero-dependency pure-Rust compiler generates 14 `Apache-2.0` Normal, Mono, and Symbols Nerd Font variants (`sharbh-nf`, `sharbh-nf-mono`) with `kern` Format 0, `GSUB` ligatures, and `320+` Nerd Font v3 PUA glyphs.
* **Wave 2 `brand/generated/tokens.sn` emission (`ADR-0009`):** After Gates `G0`, `G2`, and `G14` pass, emit hash-stamped `tokens.sn` (with `RGB565` and `DRM_FORMAT_C8` LUT checks) outside `.githooks/pre-commit`.

---

## Detailed Implementation Plan

### Normative `brand/tokens.toml` Grammar, Anchors, Vectors, and Motion

* **Strict TOML 1.0 subset grammar:** Allow `[a.b.c]` tables, double-quoted strings, `[f64; 3]` arrays (`NaN`/`inf` rejected), `i64`, `bool`, flat string arrays, `#` comments, and `@ramp.<hue>.<step>` aliases. Quote step keys (for example `"500" = [0.646, 0.194, 41.1]`). Split `[anchors.oklch]` and `[anchors.hex]`. Store deprecated slug maps in `[meta.deprecated_aliases]` (`high-contrast-dark = "hc-dark"`, `high-contrast-light = "hc-light"`). Set `cvd-safe` preset to `system` + `cvd_safe = true` (explicit `cvd_safe = false` overrides).
* **10 + 1 Sharabheshwara anchors (`[anchors.oklch]` / `[anchors.hex]`):**
  * Dark and light pairs: `obsidian-slate` (`#0D1117` / `#FFFFFF`), `deep-void` (`#070A0F` / `#F6F8FA`), `forged-rust` (`#EA580C` / `#C2410C`), `molten-amber` (`#F59E0B` / `#B45309`), and `luminous-gold` (`#FDE68A` / `#92400E`).
  * Status and ink pairs: `crimson-fury` (`#F87171` / `#B91C1C`), `crimson-fill` (`#DC2626`, fill only), `storm-cobalt` (`#38BDF8` / `#0369A1`), `emerald-seal` (`#16A34A` / `#15803D`), `silver-crescent` (`#F8FAFC` / `#0F172A`), and `muted-ash` (`#94A3B8` / `#475569`).
* **8 promoted SVG anchors (`[anchors.hex]`):** `elevated-slate` (`#161D29`), `iron-border` (`#30363D`), `light-elevated` (`#EEF2F6`), `light-border` (`#D0D7DE`), `slate-panel` (`#1E293B`), `muted-steel` (`#64748B`), `light-rule` (`#E2E8F0`), and `light-steel` (`#CBD5E1`).
* **20 Tree-sitter syntax roles:** `keyword`, `keyword.control`, `function`, `function.builtin`, `type`, `type.builtin`, `string`, `string.escape`, `number`, `constant`, `comment`, `comment.doc`, `operator`, `punctuation`, `variable`, `variable.parameter`, `property`, `attribute`, `macro`, and `tag`. Resolve dot-prefix fallbacks (for example `keyword.control` falls back to `keyword`).
* **`system-native` OS font stack arrays:**
  * Sans: `["system-ui", "-apple-system", "Segoe UI", "Liberation Sans", "DejaVu Sans", "sans-serif"]`.
  * Mono: `["ui-monospace", "SFMono-Regular", "Cascadia Mono", "Liberation Mono", "DejaVu Sans Mono", "monospace"]`.
* **`[motion]` constants:** `reduced_motion_ms = 0`, `transition_fast_ms = 120`, `transition_normal_ms = 200`, and `max_flash_hz = 3` (`WCAG` 2.3.1).
* **Deterministic quantization and `CVD` math:**
  * `ANSI-256` palette: xterm 6x6x6 cube levels `[0, 95, 135, 175, 215, 255]` (`16..=231`) plus 24-step gray ramp `8 + 10 * i` (`232..=255`). Pick lowest index on distance ties.
  * `CVD` simulation: Machado (2009) severity `1.0` linear-RGB `3x3` matrices (`protan`, `deutan`, `tritan`). Measure Euclidean `ΔE_OK` after simulation (`>= 0.12`).
  * Alpha blend: composite in sRGB before `WCAG` 2.1 `0.04045` luminance decode.
* **6 golden `(L, C, H) -> (R, G, B)` test vectors (Ottosson 2020 `f64`, half-away-from-zero):**
  * `obsidian-slate`: `[0.176, 0.014, 258.4] -> (13, 17, 23)` (`#0D1117`).
  * `forged-rust`: `[0.646, 0.194, 41.1] -> (234, 88, 13)` (`#EA580C`).
  * `emerald-seal`: `[0.627, 0.170, 149.2] -> (22, 163, 74)` (`#16A34A`).
  * `storm-cobalt`: `[0.754, 0.139, 232.7] -> (56, 189, 248)` (`#38BDF8`).
  * `silver-crescent`: `[0.984, 0.003, 247.9] -> (248, 250, 252)` (`#F8FAFC`).
  * Out-of-gamut clamp: `[0.650, 0.350, 41.1] -> (238, 87, 0)` (`#EE5700`, max 32 iterations, `1e-4` tol).

### Target Files to Create and Modify

#### Stage 1 (`0.0.x` pre-`0B` — Tokens, Zero-Dep `srx-docgen`, Docs, and Spec Sync)

1. **`brand/tokens.toml` (`[Create]`)**
   * Author the `schema_version = 1` TOML subset with all anchors, ramps, 7 polarity themes, `cvd_overlay`, and 12 `safety_locked` capsules. Include diff/hunk tints, `ANSI-16` maps, 20 syntax roles, Mermaid tokens, `system-native` and `sharbh-go` profiles, spacing, radii, and `[motion]`.

2. **`brand/DESIGN.md` (`[Create]`)**
   * Add generated line-1 YAML front matter (`# GENERATED FROM brand/tokens.toml`), standard Sharbh header, visual grammar, isolation rules from `<workspace>/DESIGN.md`, links to [surfaces.md](../specs/surfaces.md), and `brand_themes_table` / `brand_fonts_table` sync blocks.

3. **`brand/generated/tokens.rs` (`[Create — Generated]`)**
   * Emit hash-stamped (`TOKENS_SCHEMA_SHA256`) `no_std`-friendly static `THEMES[7][2]` tables, `Rgba8`, `AnsiColor`, `ThemeId`, `ThemeSelection`, `ChromeColor`, sealed `SafetyCapsuleStyle`, `ThemeSpec`, and pure `ThemeResolver`. Compile-test with `rustc --crate-type lib` inside `cargo test` until `0B`.

4. **`brand/ICONOGRAPHY.md` (`[Modify]`)**
   * Wrap Section 2 in `<!-- srx:sync:start:brand_palette_table -->` and `<!-- srx:sync:end:brand_palette_table -->`. Update line `101` (`srx-tv` to `srx-kit::tv`), line `125` (`high-contrast-*` to `hc-dark`/`hc-light` plus deprecated alias note), and lines `211-223` (Mermaid pipeline). Link `./DESIGN.md`.

5. **`brand/assets/terminal-dark.svg`, `terminal-light.svg`, `budgets-dark.svg`, `budgets-light.svg` (`[Modify]`)**
   * Add guarded `/* srx:sync:start:svg_palette_dark */` and `/* srx:sync:start:svg_palette_light */` `<style>` blocks, and match every hex to `brand/tokens.toml`. Note non-text `#15803D`/`#B45309` dots and bars meet `3.0:1`, while text uses `#F6F8FA` (`>= 4.71:1`).

6. **`crates/srx-docgen/src/sha256.rs` (`[Create]`)**
   * Implement zero-dependency FIPS 180-4 SHA-256 over LF-normalized `brand/tokens.toml` bytes.

7. **`crates/srx-docgen/src/tokens.rs` (`[Create]`)**
   * Build the TOML subset parser and reuse `pub(crate)` `strip_toml_comment` and `parse_quoted_string` from `glossary.rs`. Add Ottosson `f64` math, `clamp_chroma_to_srgb`, sRGB alpha blend, and `WCAG` 2.1 checks with `OKLCH L` shifts. Add Machado `CVD` `ΔE_OK >= 0.12`, xterm `ANSI-256` lookup, and `tokens.rs` and YAML emitters.

8. **`crates/srx-docgen/src/glossary.rs` (`[Modify]`)**
   * Change `strip_toml_comment` and `parse_quoted_string` visibility to `pub(crate)`.

9. **`crates/srx-docgen/src/lib.rs`, `src/main.rs`, `src/scan.rs` (`[Modify]`)**
   * Add `Result`-wrapped token data to `RepoFacts` (so `stats` never aborts on token errors). Call `create_dir_all("brand/generated")` and print only changed paths to stdout in `sync_repo` (`SRX_WORKER=1` skips global sync). Do not edit `crates/srx-xtask/src/dispatch.rs` or `crates/srx-xtask/src/hook.rs`.

10. **`crates/srx-docgen/src/render.rs` (`[Modify]`)**
    * Add shared `strip_frontmatter(text: &str) -> (usize, &str)` and call it from `sync_text_with_options` to keep the 20-line window. Regenerate `brand/DESIGN.md` YAML front matter. Register `brand_palette_table`, `brand_themes_table`, and `brand_fonts_table`. Add `brand/DESIGN.md` to `support_docs` (`brand/ICONOGRAPHY.md` is already linked).

11. **`crates/srx-docgen/src/check.rs` (`[Modify]`)**
    * Add `Severity::{Error, Warning}` to `Violation`. Apply `strip_frontmatter` across `check_header`, link checks, arXiv checks, and style checks with 1-based line offsets. Add `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` to `STYLE_STRICT_DOCS`. Emit `DESIGN_FRONTMATTER_DRIFT`, `TOKEN_PARSE`, `TOKEN_CONTRAST`, `TOKEN_CVD`, `TOKEN_DRIFT` (hex scan across `brand/*.md` and `brand/assets/*.svg`), and `GENERATED_DRIFT`.

12. **`.srx/ste-glossary.toml` (`[Modify]`)**
    * Add these Technical Names (`srx-lint` input; `glossary.rs` unchanged): `Primitive`, `Semantic`, `Component`, `OKLCH`, `OKLab`, `WCAG`, `CVD`, `OLED`, `Safety Capsule`, and `DESIGN.md`. Also add `ANSI-16`, `ANSI-256`, `TrueColor`, `Display-P3`, `SFNT`, `OFL`, `SPDX`, `CycloneDX`, `NO_COLOR`, and `PII`.

13. **`design/roadmap.md` (`[Modify]`)**
    * Promote zero-dep leaf `srx-icons` from `0D` to `0B` in Section 3 (`0B`: `6 -> 7`, `0D`: `5 -> 4`, `self_host_checkpoint`: `18 -> 19`). Totals stay `30` and `44`.

14. **`specs/surfaces.md` and `features/defaults.md` (`[Modify]`)**
    * Remove repo-local `[icons].theme`, style, `reduced_motion` relaxation, and `nerd-font` opt-in rights (`surfaces.md:915,934-937,1026`, `defaults.md:41,49`). Add `UserGlobal`/`OrgMdm`/`Cli`-only `[theme]` (with `auto_hc`), `[fonts]`, and `SRX_THEME`. Amend `surfaces.md:1248` for 7 polarity themes + `cvd_safe`. Note `MermaidThemeTokens` (`504-510`) migration from `ColorToken` to `ThemeSpec` fields (`GlyphSpec::color: ColorToken` preserved). Define `pub struct UiTelemetryEvent` in Section `2.2` (enum-only or `"custom"` `font_profile`). Add `VER-SURF-63..66` to Section `6.6` after `VER-SURF-62`.

15. **`NOTICE`, `AGENTS.md`, `dossiers/README.md`, `README.md`, `SUPPORT.md` (`[Modify]`)**
    * Add `Lucide` (`ISC`) attribution line to `NOTICE` (add `Go` `BSD-3-Clause` in Stage 3). Add `brand/DESIGN.md`, `brand/tokens.toml`, `brand/generated/`, and `brand/fonts/` to `AGENTS.md` §3. Link `brand/DESIGN.md` in `dossiers/README.md` and `SUPPORT.md`. Replace `#0EA5E9` with `#0369A1` (`README.md:11`) and `srx-tv` with `srx-kit::tv` (`README.md:101`).

#### Stage 2 (Checkpoint `0B` / `0C` — Leaf Tokens, CLI, and TUI)

16. **`Cargo.toml`, `crates/srx-icons/Cargo.toml`, `crates/srx-icons/src/theme.rs` (`[Modify/Create at 0B]`)**
    * Register `srx-icons` in root `Cargo.toml`. Ship unconditional `< 20 KiB` static `THEMES[7][2]` plus pure headless `ThemeResolver` and one optional `svg-assets` (`< 350 KiB`) feature. Preserve the 10-variant `ColorToken` enum.

17. **`crates/srx/` and `crates/srx-tui/` (`[Modify at 0B/0C]`)**
    * Consume `srx-icons::theme`, apply Axis 3 (`NO_COLOR`/`TERM=dumb` > `ANSI-16` > `ANSI-256` > `TrueColor`), and emit bracketed markers and glyph silhouettes on `Safety Capsule` cards.

#### Stage 3 (Checkpoint `0D` / `0E` — Desktop Sidecars, Gate 2 Font Audit, Mobile, and TV)

18. **`brand/fonts/go/` (`Go-Regular.ttf`, `Go-Bold.ttf`, `Go-Mono.ttf`, `Go-Mono-Bold.ttf`, `LICENSE`, `MANIFEST.toml`) and `NOTICE` (`[Create/Modify at 0D]`)**
    * Commit the 4 `BSD-3-Clause` TTF files, colocated `LICENSE`, and `MANIFEST.toml`. Add `Go` `BSD-3-Clause` attribution to `NOTICE`. Register fonts in `specs/verify.md` §3.4 Gate 2 CycloneDX `1.6` `SBOM` (`753`). Verify `SFNT` `name` IDs `0`, `8`, `10`, `13`, and `14` (UTF-16BE and MacRoman) with `ttf-parser` and workspace `sha2` in CI.

19. **`Cargo.toml`, `crates/srx-kit/src/theme.rs`, `crates/srx-ui/`, `crates/srx-mobile/`, `crates/srx-xtask/src/package/{macos,linux,windows}.rs`, `scripts/sharbh.wxs` (`[Modify/Create at 0D/0E]`)**
    * Register `0D`/`0E` crates in root `Cargo.toml`. In `srx-kit::theme`, re-export `srx_icons::theme` and add breakpoints and TV scale rules. Add `From<Rgba8>` for `gpui::Hsla` and on-demand sidecar `Go` font maps in `srx-ui` and desktop installers. Deliver mobile themes as `postcard` frames over frozen 8-symbol `srx_mobile.h`.

#### Stage 4 (`v0.2.0` / `v0.3.0` — `srx-design`, Custom Overrides, and `srx-web` CSS)

20. **`Cargo.toml`, `crates/srx-design/` (`[Modify/Create at v0.2.0]`)**
    * Isolate `<workspace>/DESIGN.md` inside `ProjectDesignTokens` with zero conversion trait into `ThemeSpec` (`VER-SURF-57`). Optionally add ahead-of-time compiled `~/.config/srx/themes/<slug>.toml` override cache.

21. **`Cargo.toml`, `crates/srx-web/`, `crates/srx-xtask/src/package/web.rs` (`[Modify/Create at v0.3.0]`)**
    * Emit `brand/generated/tokens.css` (`--srx-*`, `@supports (color: color(display-p3 1 1 1))`, `prefers-contrast: more`), update `crates/srx-xtask/src/package/web.rs` `*.css` gzip rules, and keep `0 B` font binaries.

### Verification Plan

* **Stage 1 unit tests (`0.0.x`):**
  * Run `cargo test --manifest-path crates/srx-docgen/Cargo.toml`. Test all 6 golden `OKLCH` vectors, `clamp_chroma_to_srgb`, sRGB alpha blend, `WCAG` 2.1 matrix, and Machado `CVD` `ΔE_OK >= 0.12`. Test strict TOML errors, `strip_frontmatter` 1-based line offsets, `DESIGN_FRONTMATTER_DRIFT`, `sha256.rs`, and `rustc --crate-type lib brand/generated/tokens.rs`.
  * Run `SRX_NO_PREBUILT=1 cargo xtask docs sync` and `SRX_NO_PREBUILT=1 cargo xtask docs check`. Require exit `0`, token check `< 100 ms` on the CI runner, and zero drift across `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `brand/generated/tokens.rs`, and `brand/assets/*.svg`.
* **Normative verification gates (`VER-SURF-63..66` in `specs/surfaces.md` §6.6):**
  * **`VER-SURF-63`:** Check strict TOML parse rules, `OKLCH` gamut clamp, `WCAG` 2.1 matrix (separate `Focus Ring` column), and Machado `CVD` `ΔE_OK >= 0.12`. Check Markdown, SVG, and `tokens.rs` drift across all 7 polarity themes and `cvd_safe`.
  * **`VER-SURF-64`:** Verify `brand/fonts/sharbh/MANIFEST.toml` (`Apache-2.0`) and optional `brand/fonts/go/MANIFEST.toml` (`BSD-3-Clause`) SHA-256 digests, `SFNT` `name` IDs `0`, `8`, `10`, `13`, and `14`, `NOTICE` parity, CycloneDX `1.6` `SBOM`, and `0 B` font binaries in Git, `srx-icons`, and `srx-web`.
  * **`VER-SURF-65`:** Reject repo-local chrome, `reduced_motion` relaxation, and `nerd-font` keys (`INV-SURF-02`). Verify sealed `SafetyCapsuleStyle` immutability, unknown slug fallback with `theme_fallback_reason`, legacy `[icons].theme` warning, and `K-INV-12`-scrubbed `UiTelemetryEvent`.
  * **`VER-SURF-66`:** Check terminal fallback (`NO_COLOR`/`TERM=dumb` > `ANSI-16` > `ANSI-256` > `TrueColor`), `< 20 KiB` static tables, `< 1 MB` `srx-icons`, and `<= 2.0 MiB` `srx-web`. Run the 3-tier CI `pixeldiff` pyramid: PR math, TUI text snapshots, baseline GPU `pixeldiff`, and 1 swatch sheet per curated theme. Run the full matrix nightly and at release.

---

## Sharbh Trinity Expansion (`schema_version = 2`)

This section records the shipped `schema_version = 2` upgrade that supersedes the initial 7-theme flat layout above:

* **Three-pillar Trinity and private submodules:**
  * **`Sharbh` (`sr` / `srx`, Center):** Marbled emerald-green (viewer-left) and cosmic sapphire-blue (viewer-right) winged lion-centaur with `Ashtabhuja` (`8` upper hands), `Ashtapada` (`8` lion legs: `2` grounded hind + `6` raised weapon-bearing front), zero skirt, twin volcanoes, solar-eclipse halo, centered silver crescent moon, and `4` winged lion-minotaur guardians.
  * **`Prangri` (`pn`, Left Wing — *Vamacara / Aghora*):** Airborne cosmic sapphire-blue living-human goddess with hooked sapphire raptor wings, `8` radial arms, viewer-right silver crescent moon, bare-neck cobra, single-strand `Mundamala` skull garland, zero-side-cloth crimson V-flap, zero animals, burning coastal obsidian fortress and storm-ocean hellfire, and `4` winged companions. Hosted in private submodule `prangri/` (`git@github.com:SharbhDev/prangri.git`).
  * **`Shulni` (`sn` / `.sn`, Right Wing — *Dakshinacara*):** Airborne emerald-green living-human goddess with emerald feathered eagle wings, `8` radial arms, viewer-left silver crescent moon, hooded cobra, single-strand `Rudraksha` garland, zero-side-cloth crimson V-flap, zero animals, shattered sandstone temple canyon and `Jvala-Mala` hellfire, and `4` winged companions. Hosted in private submodule `shulni/` (`git@github.com:SharbhDev/shulni.git`).
* **Martial vestments and feminine proportions:** All three pillars wear a large helmet-like crown (`Kirita-Mukuta`) with an upright silver crescent moon on the head, gold `Kamarbandh`, metal wrist bracelets (`Kankana`), bicep `Rudraksha` wraps, and a coiled hooded cobra (`Naga` / `Vasuki`) around the neck. Feminine pillars keep sculpted athletic abdominal muscles on a very small, sharply tapered hourglass (`simha-madhya`) waist.
* **10 symmetric families + 2 HC baselines (`22` themes / `44` CVD states):** `sharbh`, `patra`, `sandhya`, `shunya`, `sutra`, `aranya`, `nalanda`, `yantra`, `shulni`, and `prangri` live under `brand/themes/*.toml`; `hc-dark` and `hc-light` live in `brand/themes/contrast.toml`. Four hoisted sealed `SafetyCapsuleSet` palettes live solely in `brand/tokens.toml`.
* **Zero-relocation `.rodata` tables (`< 20 KiB`):** `brand/generated/tokens.rs` uses compact `u8` index handles (`CHROME[44]`, `SAFETY_CAPSULES[4]`, `DIFF[44]`, `ANSI[22]`, `SYNTAX[22]`, `SPECS[44]`, `THEMES[[u8; 2]; 22]`) with zero PIE relocations.
* **Hardened validation and surfaces:** `crates/srx-docgen` enforces per-theme capsule rejection (`TOKEN_SAFETY_CAPSULE_DRIFT`), family symmetry (`TOKEN_FAMILY_ASYMMETRY`), pairwise canvas separation (`ΔE_OK >= 0.020`), anti-camouflage (`ΔE_OK >= 0.08`), `ansi256` collision checks, `true_black_canvas`, `ink_max_l`, and per-pillar SVG hex scopes. `crates/srx-site` publishes all 21 gallery assets, `og:image = social-banner.jpg`, and Trinity hero banners on both `gh-pages` and `sharbh.dev`. Historical and generated artwork drafts reside in `brand/drafts/`.
* **CLI, TUI, and `INV-SURF-02` parity:** `srx-kernel::parse_style_config_layers` unifies `OrgMdm` + `UserGlobal` + untrusted repo rejection across `srx` and `srx-tui`, rejects dotted `theme.*`/`fonts.*` repo keys, and suppresses legacy `[icons].theme` when `[theme]` has any key. `srx theme list|current|preview` renders a Shulni (`sn` / `.sn`) specimen; `srx-tui` `SPC u t` flips polarity within the active family via `ThemeId::counterpart()`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado (2009) grounds linear-RGB CVD simulation matrices and the `ΔE_OK >= 0.12` check in `srx-docgen`. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | GPU resolution-independent curve rendering informs vector glyph clarity across six display densities. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Human response-time thresholds bound UI transition durations and zero-math runtime theme swaps. |

---

<!-- Provenance: EGM generated the initial draft structure. -->

*Reviewed with EGM (Stages 5-9)*
