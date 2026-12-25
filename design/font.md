# Sharbh Clean-Room Apache-2.0 Nerd Font Suite (`crates/srx-font`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [ADR-0012](../adr/0012-font.md) | [Icon Spec](./icons.md) | [Brand Design](./brand.md) | [Design System](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Font Guide](../brand/fonts/README.md) | [Surfaces Spec](../specs/surfaces.md)

---

## 1. Purpose and Scope

Sharbh ships a first-party, clean-room `Apache-2.0` Nerd Font suite built in pure Rust (`crates/srx-font`). The suite generates both **Normal** (proportional UI sans) and **Mono** (fixed-width coding monospace) TrueType (`.ttf`) fonts. It also emits standalone `Symbols` fallback fonts and provides a pure-Rust `.ttf` patcher for permissive base fonts such as `BSD-3-Clause` `Go` and `Go Mono`.

Core rules govern this suite:

* **Zero external crates:** `crates/srx-font` links zero third-party dependencies.
* **Frozen workspace cap:** `crates/srx-font` lives in root `Cargo.toml` `[workspace] exclude` alongside `srx-docgen` and `srx-xtask`.
* **Zero font binaries in Git:** `crates/srx-xtask/src/validate.rs` blocks `.ttf`, `.otf`, `.woff`, and `.woff2` files from tracked Git paths.
* **Zero embedded fonts in core crates:** `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web` carry `0 B` of font binaries.
* **Fail-closed license checks:** Every output stamps `name` IDs `0`, `8`, `10`, `13`, and `14` with `Apache-2.0 License`. Strict verification rejects `OFL` and `Open Font License` strings (`VER-SURF-64`).

---

## 2. Two-Stage Architecture Pipeline

```mermaid
flowchart LR
    Vec["Shared 0.25 px Packed Vector IR (srx-icons/src, Zero Deps)"] --> Gen["crates/srx-font (Zero-Dep Pure Rust)"]
    Base["Permissive Base TTF (BSD-3-Clause Go / Go Mono)"] --> Patch["srx-font patch (--strict-license)"]
    Gen --> Normal["Sharbh Nerd Font (Proportional UI, Regular/Bold)"]
    Gen --> MonoN["Sharbh Mono Nerd Font (Mono + Normal Icons + GSUB)"]
    Gen --> MonoM["Sharbh Mono Nerd Font Mono (Strict 1-Cell + GSUB)"]
    Gen --> Sym["Sharbh Symbols Nerd Font (Normal + Mono Fallbacks)"]
    Patch --> OutP["Patched Normal and Mono TTF Pair"]
    Normal --> Verify["Independent SFNT Verifier + SHA-256"]
    MonoN --> Verify
    MonoM --> Verify
    Sym --> Verify
    Verify --> Manifest["brand/fonts/sharbh/MANIFEST.toml"]
    Icons["srx-icons (U+E900..=U+E936 PUA)"] --> Surfaces["srx, srx-tui, srx-ui, srx-kit"]
```

---

## 3. Canonical 14-Variant Font Matrix

`cargo xtask font build` emits all 14 deterministic `.ttf` binaries into gitignored `dist/fonts/`:

| Filename | Family | Weight / Style | Text Metrics | Icon Width | `GSUB` / `kern` | `isFixedPitch` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `SharbhNerdFont-Regular.ttf` | `Sharbh Nerd Font` | `400` Upright | Proportional | `Normal` (`1800`) | `kern` (`259`) | `false` |
| `SharbhNerdFont-Bold.ttf` | `Sharbh Nerd Font` | `700` Upright | Proportional | `Normal` (`1800`) | `kern` (`259`) | `false` |
| `SharbhNerdFont-Italic.ttf` | `Sharbh Nerd Font` | `400` Italic (`-9.5°`) | Proportional | `Normal` (`1800`) | `kern` (`259`) | `false` |
| `SharbhNerdFont-BoldItalic.ttf` | `Sharbh Nerd Font` | `700` Italic (`-9.5°`) | Proportional | `Normal` (`1800`) | `kern` (`259`) | `false` |
| `SharbhMonoNerdFont-Regular.ttf` | `Sharbh Mono Nerd Font` | `400` Upright | Mono (`1200`) | `Normal` (`1800`) | `GSUB` (`19`) | `false` |
| `SharbhMonoNerdFont-Bold.ttf` | `Sharbh Mono Nerd Font` | `700` Upright | Mono (`1200`) | `Normal` (`1800`) | `GSUB` (`19`) | `false` |
| `SharbhMonoNerdFont-Italic.ttf` | `Sharbh Mono Nerd Font` | `400` Italic (`-9.5°`) | Mono (`1200`) | `Normal` (`1800`) | `GSUB` (`19`) | `false` |
| `SharbhMonoNerdFont-BoldItalic.ttf` | `Sharbh Mono Nerd Font` | `700` Italic (`-9.5°`) | Mono (`1200`) | `Normal` (`1800`) | `GSUB` (`19`) | `false` |
| `SharbhMonoNerdFontMono-Regular.ttf` | `Sharbh Mono Nerd Font Mono` | `400` Upright | Mono (`1200`) | `Mono` (`1200`) | `GSUB` (`19`) | `true` |
| `SharbhMonoNerdFontMono-Bold.ttf` | `Sharbh Mono Nerd Font Mono` | `700` Upright | Mono (`1200`) | `Mono` (`1200`) | `GSUB` (`19`) | `true` |
| `SharbhMonoNerdFontMono-Italic.ttf` | `Sharbh Mono Nerd Font Mono` | `400` Italic (`-9.5°`) | Mono (`1200`) | `Mono` (`1200`) | `GSUB` (`19`) | `true` |
| `SharbhMonoNerdFontMono-BoldItalic.ttf` | `Sharbh Mono Nerd Font Mono` | `700` Italic (`-9.5°`) | Mono (`1200`) | `Mono` (`1200`) | `GSUB` (`19`) | `true` |
| `SharbhSymbolsNerdFont-Regular.ttf` | `Sharbh Symbols Nerd Font` | `400` Upright | None | `Normal` (`1800`) | None | `false` |
| `SharbhSymbolsNerdFontMono-Regular.ttf` | `Sharbh Symbols Nerd Font Mono` | `400` Upright | None | `Mono` (`1200`) | None | `true` |

### Vertical Metrics (`UPEM = 2048`)

| Metric | Value (`UPEM`) | Notes |
| :--- | ---: | :--- |
| `ASCENDER` | `1900` | Unified `hhea`/`sTypo`/`usWin` top clearing uppercase accents and Devanagari stacks. |
| `DESCENDER` | `-500` | Unified `hhea`/`sTypo`/`usWin` bottom (`total height = 2400`). |
| `CAP_HEIGHT` | `1460` | Uppercase and tabular digit height (`0` carries a slash). |
| `X_HEIGHT` | `1080` | High x-height for code legibility at `12–14 px`. |
| `MONO_ADVANCE` | `1200` | Exact column width for all strict `Mono` cells. |
| `NORMAL_ICON_ADVANCE` | `1800` | `1.5x` cell width for high-legibility `Normal` icons. |

### 3.1 Parametric Bezier Engine and `TypefaceMaster`

`crates/srx-font` builds clean closed contours instead of separate stroked polyline quads. `SharbhMonoNerdFont-Regular.ttf` is about `233 KiB`.

* **Continuous Bezier contours (`crates/srx-font/src/outline.rs`):** Quadratic and cubic Bezier builders emit closed contours with correct winding. Squircle rings, flat-cut arcs, and flat-cut polylines keep stems and open counters sharp.
* **Neo-grotesque `TypefaceMaster` (`crates/srx-font/src/latin.rs`):** One parameter struct drives Regular (`172`/`146` `UPEM`), Bold (`252`/`212` `UPEM`), Italic (`-9.5°`), Proportional, and Mono masters. Native `1200`-UPEM widths prevent horizontal compression on `M`, `W`, `m`, and `w`. Flat stems, flat bars, and `±22 UPEM` overshoot pair with `cvt ` cut-in rules.
* **Cursive italics and coding ligatures (`crates/srx-font/src/latin.rs`, `ligatures.rs`):** Italic masters draw cursive lowercase forms for `a`, `e`, `f`, `g`, `k`, `l`, `r`, and `y`. The `&&` ligature uses paired ampersands to keep operator meaning clear.
* **Box Drawing, Powerline, and PUA harmony (`crates/srx-font/src/latin.rs`, `nerd.rs`, `svg.rs`):** Double-line corners use clean miters. Rounded corners use Bezier quarter-arcs. Unhinted seam glyphs include sub-cell bleed to prevent hairlines. All `516` PUA icons use balanced stroke weights on the optical text midline.
* **Anchor-composed scripts and Devanagari polish (`crates/srx-font/src/scripts.rs`, `devanagari.rs`, `variants.rs`):** Extended Latin glyphs compose base outlines with diacritic anchors. Devanagari `ि`, `ी`, and `deva_matra_i_wide` arches attach directly to `y = 1220`. Mono spacing matras and all `16` half-forms span the full `1200`-UPEM Shirorekha bar. Shared `DEVA_MKMK_MARK2_ANCHORS` constants separate `केँ`, `में`, `हैं`, `कर्मं`, and `धर्में` marks.

---

## 4. OpenType `GSUB` Ligatures (`Rust` and `Shulni .sn`)

Both `Sharbh Mono Nerd Font` and `Sharbh Mono Nerd Font Mono` embed a `GSUB` v1.0 Lookup Type 4 table under `DFLT` and `latn` scripts (`calt` and `liga` features). Three-character rules appear before two-character prefixes for longest-match substitution.

| Length | Sequences | Purpose |
| :--- | :--- | :--- |
| `3` chars | `===`, `<->`, `..=` | Strict triple equality, bidirectional arrow, inclusive range. |
| `2` chars | `->`, `=>`, `<-`, `::`, `|>`, `<|` | Return types, match arms, paths, and `Shulni` pipe operators. |
| `2` chars | `!=`, `==`, `<=`, `>=`, `..`, `&&`, `||`, `//`, `/*`, `*/` | Comparisons, exclusive ranges, logic, and comment markers. |

---

## 5. Private Use Area (`PUA`) Allocation Map

| Range | Count | Source / Role |
| :--- | ---: | :--- |
| `U+E900..=U+E936` | `55` | Dedicated Sharbh Trika block (`srx-icons` 1:1 parity: `sharbh-mark` to `prangri-gui`). |
| `U+E0A0..=U+E0D7` | `40` | Powerline and Powerline Extra full-height prompt separators. |
| `U+E000..=U+E00A` | `11` | Pomicons developer focus and pair symbols. |
| `U+23FB..=U+23FE`, `U+2B58` | `5` | IEC Power Symbols. |
| `U+E300..=U+E31A` | `24` | Core Weather Icons. |
| `U+F300..=U+F31B` | `21` | Core Font Logos (`Alpine`, `Arch`, `Debian`, `Fedora`, `FreeBSD`, `NixOS`, `Ubuntu`, `Docker`). |
| `U+E5FA..=U+E6B5` | `30` | Core Seti-UI / Custom file and language icons (`Rust`, `C`, `TS`, `Zig`, `WASM`, `TOML`). |
| `U+E702..=U+E7C5` | `30` | Core Devicons (`Git`, `Rust`, `Go`, `Java`, `Postgres`, `Haskell`, `Linux`, `Apple`). |
| `U+EA60..=U+EC1E` | `40` | Core Codicons (`diff`, `debug`, `shield`, `sparkle`, `terminal`, `branch`, `verified`). |
| `U+F002..=U+F2DB` | `55` | Core Font Awesome status, voice, cloud, lock, and OS glyphs. |
| `U+F401..=U+F532` | `30` | Core Octicons (`git-branch`, `git-merge`, `git-pull-request`, `verified`, `workflow`). |
| `U+F0026..=U+F1617` | `55` | Plane-15 Material Design Icons (`cmap` Format 12 verification and Starship parity). |

### 5.0 Extended Scripts and TrueType Hinting (Stages 3 to 7)

All 14 binaries emit TrueType hinting tables (`gasp` v1, `cvt ` with 12 entries including `CVT[8] = 1220` for Shirorekha and `CVT[9..=11]` for overshoot, `fpgm`, `prep`), OpenType `GDEF` v1.0 (`ClassDefFormat2`), `head.flags = 0x001F`, and dynamic `OS/2` `ulUnicodeRange1..3` flags. Text families (`Sharbh Nerd Font`, `Sharbh Mono Nerd Font`, `Sharbh Mono Nerd Font Mono`) carry `1,215` / `1,234` glyphs (`517` in Symbols fallback) and `516` PUA icons:

* **OpenType `GDEF` v1.0 (`crates/srx-font/src/sfnt.rs`):** All 14 variants emit a compact `ClassDefFormat2` table that classifies every glyph as Base (`1`), Ligature (`2`), or Mark (`3`).
* **Devanagari `pres` pre-base matra `ि` (`crates/srx-font/src/devanagari.rs`):** Adds `deva_matra_i_wide` substituted via `GSUB` Lookup Type 6 (`ChainContextSubstFormat3`) referencing Lookup Type 1 (`SingleSubstFormat2`) before half-form clusters (`स्वि`, `त्वि`, `श्वि`, `न्मि`, `अग्नि`).
* **Devanagari `rphf` Repha and `blwf`/`vatu` Rakar (`crates/srx-font/src/devanagari.rs`):** Adds zero-advance `deva_repha` (`rphf`: `र + ्`) and `deva_rakar` (`blwf`: `् + र`) combining marks anchored in `GPOS` `mark`. Adds `3` sculpted Rakar conjuncts (`ग्र`, `ब्र`, `भ्र`) to the `5` existing Rakar forms (`त्र`, `श्र`, `प्र`, `क्र`, `द्र`) for `8` dedicated `vatu` glyphs.
* **OpenType `GPOS` positioning (`crates/srx-font/src/sfnt.rs`):** Text variants emit `GPOS` Lookup Type 4 (`MarkBasePosFormat1`) positioning Devanagari above-Shirorekha (`class 0`, including `deva_repha`) and below-baseline (`class 1`, including `deva_rakar`) marks plus Lookup Type 6 (`MarkMarkPosFormat1`) `mkmk` stacking `ं`/`ँ`/`deva_repha` above `े`/`ै`/`ॅ`/`deva_repha`. Proportional `Sharbh Nerd Font` adds `GPOS` Lookup Type 2 (`PairPosFormat1`) `kern` alongside legacy `kern` Format 0.
* **Devanagari `half` forms (`crates/srx-font/src/devanagari.rs`):** `16` half-consonant forms (`क् ख् ग् च् ज् त् थ् न् प् ब् भ् म् ल् व् श् स्`) under `dev2`/`deva` `half` feature (`MONO_ADVANCE` in Strict Mono).
* **Per-glyph Y-axis bytecode hinting (`crates/srx-font/src/sfnt.rs`):** Text and icon glyphs emit `SVTCA[0]`, `MIAP[1]`, and `IUP[0]` instructions snapping baseline, descender, x-height, cap-height, and Shirorekha anchors to `cvt `. Powerline (`U+E0A0..=U+E0D7`) and Box Drawing/Block (`U+2500..=U+259F`) glyphs keep zero instruction bytes to protect pixel seams.
* **Multi-script `GSUB` shaping (`crates/srx-font/src/devanagari.rs`):** `Sharbh Nerd Font` exposes `8` `dev2`/`deva` lookups (`akhn`, `rphf`, `blwf`, `half`, `vatu`, `cjct`, helper `SingleSubst`, and `pres` `ChainContextSubst`). Mono families expose `9` lookups adding `latn` (`calt`/`liga`) coding ligatures.
* **Independent `harfrust`/`skrifa` verification (`crates/srx-ui/tests/font_shaping.rs`):** Tests parse all 14 binaries with `skrifa` and shape Latin kerning, coding ligatures, PUA icons, Repha words (`शर्भ`, `धर्म`, `कर्म`), Rakar clusters (`त्र`..`भ्र`, `म्र`), `pres` wide `ि` (`स्वि`, `त्वि`, `श्वि`, `न्मि`, `अग्नि`), `mkmk` mark stacking (`में`, `हैं`, `केँ`, `कॅं`, `कर्मं`, `धर्मे`, `धर्में`), `प्रत्यङ्गिरा`, `आशीर्वाद`, `सूर्य`, and `शरभेश्वर` with `harfrust`.
* **Expanded Nerd Font v3 PUA catalog (`crates/srx-font/src/nerd.rs`):** Total `516` unique clean-room icons (`55` Sharbh Trika + `461` compatibility icons across Seti-UI, Devicons, Codicons, Font Awesome, Octicons, and Plane-15 Material Design Icons).
* **Extended Latin and Sanskrit IAST (`crates/srx-font/src/scripts.rs`):** Latin-1 Supplement, Latin Extended-A core, Euro `€`, and `22` IAST diacritics (`Ḍ Ḥ Ḷ Ḹ Ṃ Ṅ Ṇ Ṛ Ṝ Ṣ Ṭ`).
* **Full Greek and Math (`crates/srx-font/src/scripts.rs`):** All `49` Greek letters (`Α..Ω`, `α..ω`, final `ς`), `43` Mathematical Operators (`∀ ∂ ∃ ∅ ∇ ∈ ∉ ∑ ∏ √ ∞ ≠ ≡ ≤ ≥ ⊂ ⊆ ⊕ ⊢ ⊥ ⊨`), and `5` blackboard-bold number sets (`ℂ ℕ ℚ ℝ ℤ`).
* **Core Devanagari (`crates/srx-font/src/devanagari.rs`):** `93` glyphs in `U+0900..=U+097F` with a unified Shirorekha bar at `y = 1220`, calibrated `144`/`216` stroke weights, vowels, `37` consonants, `8` nukta consonants, matras, virama, Om `ॐ`, dandas `।`/`॥`, and digits `०–९`.
* **Strict Mono invariant:** Every `cmap`-mapped spacing glyph uses `1200` `UPEM`; combining marks keep `0` advance width.

## 5.1 Desktop Sidecar Loading and Packaging (`VER-SURF-64`)

* **`srx-ui` runtime audit (`crates/srx-kit/src/fonts.rs`, re-exported in `crates/srx-ui/src/fonts.rs`):** Loads `sharbh-nf`, `sharbh-nf-mono`, and `sharbh-go` sidecars on demand (honoring `SRX_FONT_DIR` first), checks `SFNT` checksums and `name` IDs (`0`, `8`, `10`, `13`, `14`), verifies optional `MANIFEST.toml` SHA-256 digests, and falls back to `system-native` on failure.
* **`srx` CLI and `srx-tui` integration:** `srx doctor` reports `font_profile`, `effective_font_profile`, `verified_sidecar_count`, `font_fallback_reason`, and `icon_mode` without logging raw OS font names. `srx font {status,check,preview,install,specimen}` audits, previews, and installs verified `Apache-2.0` sidecars. `srx-tui::verify_nerd_font_glyph_palette` checks all `55` unique `U+E900..=U+E936` PUA specs while `--ascii-icons`, `NO_COLOR`, and `TERM=dumb` force `IconMode::AsciiOnly`.
* **Cross-OS desktop packagers:** `crates/srx-xtask/src/package/` stages all 14 `Apache-2.0` `.ttf` files plus `MANIFEST.toml` into macOS `Contents/Resources/Fonts/` (`ATSApplicationFontsPath`), Linux `usr/share/fonts/sharbh/`, and Windows `fonts\` (`scripts/sharbh.wxs` `SharbhFontFiles`). `srx-web`, `srx-cli`, `srx-mobile`, and `srx-relay` stay at `0 B`.
* **Standalone font release archive:** `cargo xtask package --target fonts` (and `cargo xtask release dist` unless `--skip-fonts` is set) builds `sharbh-fonts-v<VERSION>.tar.gz` (plus `.zip` when `zip` is available) with all 14 `Apache-2.0` `.ttf` files, `MANIFEST.toml`, `specimen.html`, `LICENSE`, `NOTICE`, and `README.md`. `release assemble` records it in `SHA256SUMS`, `release-manifest.yaml`, `release-v<VERSION>.json`, and `manifests/homebrew/Casks/font-sharbh-nerd-font.rb`.
* **End-to-end `BSD-3-Clause` `Go` / `Go Mono` patcher (`patch-go`):** `cargo xtask font patch-go --input-dir <dir> --out-dir <dir> [--emit-pairs]` patches `Go-Regular.ttf`, `Go-Bold.ttf`, `Go-Mono.ttf`, and `Go-Mono-Bold.ttf` with strict license checks, emits a `VER-SURF-64`-compatible `MANIFEST.toml`, preserves `BSD-3-Clause` attribution and `post.italicAngle`, and optionally writes all 8 paired outputs.

## 5.2 Pure-Rust Webfont Pipeline and Automatic Website Deployment

Both `sharbh.dev` and `gh-pages` serve self-hosted webfonts without third-party dependencies or tracked font binaries.

* **SFNT web subsets (`srx-font web-subset`):** Run `cargo xtask font web-subset --out-dir target/web-fonts` to emit `19` deterministic SFNT slices and `web-manifest.toml`. Slices split into `latin`, `scripts`, and `symbols` for `unicode-range` loading, covering all four styles (`Regular`, `Bold`, `Italic`, `BoldItalic`).
* **WOFF 1.0 encoder (`crates/srx-site/src/webfont.rs`):** `srx-site` compresses each slice into content-hashed WOFF 1.0 (`font/woff`) through existing `flate2`. This step adds zero Cargo dependencies. The Regular Mono `latin` slice weighs about `16 KiB`. All `19` slices total about `512 KiB` under the `1.5 MiB` budget enforced by `verify.rs`.
* **CSP, caching, and zero-JS specimen (`crates/srx-site`):** Both sites set `font-src 'self'` and serve `/assets/fonts/*` with immutable cache headers. `verify.rs` validates CSS `url(...)` targets, WOFF magic bytes, and total byte budgets. Route `/fonts/` serves a zero-JS live specimen, and `/brand/` shows updated typography previews.
* **Automatic CI rebuilds:** `.github/workflows/pages.yml` and `.github/workflows/website.yml` watch `crates/srx-font/**`, `crates/srx-icons/**`, and `brand/**`. Each workflow runs `web-subset` before `site build` and `site check --fonts-dir`. Git and `srx-web` keep `0 B` of font binaries.
* **Trika-wide mono promotion and auto-sync:** `--srx-font-mono`, `--sn-font-mono`, and `--pn-font-mono` select `Sharbh Mono Nerd Font` across `sharbh.dev`, `shulni.dev`, and `prangri.dev`. `.github/workflows/fonts-sync.yml` rebuilds the `19` subsets and deploys `shulni.dev` and `prangri.dev` whenever `crates/srx-font/**`, `crates/srx-icons/**`, or `brand/fonts/**` change.

---

## 6. Security Boundary and Verification

* **Repo isolation (`INV-SURF-02`):** Untrusted `.srx/config.toml` files cannot set `fonts`, `fonts.font_profile`, or `icons.mode = "nerd-font"`.
* **User opt-in:** `UserGlobal`, `OrgMdm`, and `Cli` layers select `font_profile = "sharbh-nf"`, `font_profile = "sharbh-nf-mono"`, or `[icons] mode = "nerd-font"`.
* **Fallback safety:** `NO_COLOR`, `TERM=dumb`, and `--ascii-icons` always force `IconMode::AsciiOnly` even when `nerd-font` is active.
* **Deterministic builds:** `head.created` and `head.modified` pin to `0`. Two consecutive builds produce byte-identical `.ttf` outputs and SHA-256 digests.
* **Independent verification:** `cargo xtask font check` re-parses every `SFNT` directory, table checksum, whole-font checksum (`0xB1B0AFBA`), `gasp`/`cvt ` hinting tables, `cmap` Format 4 and Format 12 map, `name` license records, `isFixedPitch` flag, `GSUB` lookup count, and `MANIFEST.toml` digest.

---

## 7. Strategic Analysis

### SWOT Analysis

* **Strengths:** Pure `Apache-2.0` ownership, zero external crates, bit-for-bit reproducible builds, dual `Normal` and `Mono` outputs, per-glyph Y-axis hinting, `GDEF` v1.0, multi-script `GSUB` (`akhn`, `rphf`, `blwf`, `half`, `vatu`, `cjct`, `pres`), `GPOS` (`kern`, `mark`, `mkmk`), `harfrust`/`skrifa` shaping tests, `516` PUA icons, and built-in `.ttf` patcher.
* **Weaknesses:** Hand-drawn geometric outlines lack diagonal stem delta tuning and cover a core subset of Nerd Font v3 icon codepoints.
* **Opportunities:** Expand glyph-level diagonal hinting, add two-consonant Devanagari half-forms, and audit real-device legibility across OSes at Checkpoint `0D`.
* **Threats:** Terminal emulators with custom cell-height clipping can clip tall Powerline dividers; mitigate with exact `ASCENDER`/`DESCENDER` bounds.

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Malicious repo forces `nerd-font` to swap security glyphs. | Reject `icons.mode = "nerd-font"` and `fonts.*` from repo configs (`INV-SURF-02`). |
| **Tampering** | Corrupted or `OFL`-tainted `.ttf` enters sidecar cache. | Verify `SFNT` checksums, `name` IDs, and SHA-256 against `MANIFEST.toml` (`VER-SURF-64`). |
| **Repudiation** | Unreproducible font binary obscures provenance. | Pin timestamps to `0` and record generator crate and SHA-256 in `MANIFEST.toml`. |
| **Information Disclosure** | Telemetry leaks raw OS font names. | Log only built-in slugs (`system-native`, `sharbh-go`, `sharbh-nf`, `sharbh-nf-mono`, `custom`). |
| **Denial of Service** | Oversized font binary breaks crate or web caps. | Emit fonts into `dist/fonts/`; keep `0 B` in core crates and `srx-web`. |
| **Elevation of Privilege** | Unsafe font parser executes on untrusted input. | Enforce `#![forbid(unsafe_code)]` and bounds-checked slice reads in `crates/srx-font`. |

### Competitive Positioning and TCO

* **vs. Upstream Nerd Fonts:** Upstream patches `OFL-1.1` fonts with Python and FontForge. Sharbh ships a zero-dependency pure-Rust compiler and patcher with zero copyleft or `OFL-1.1` risk.
* **TCO:** Zero license fees, zero CI Python/FontForge containers, and fast sub-second rebuilds.

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** Systems engineers using `srx-tui` and `srx-ui`, maintainers auditing license hygiene, and `Shulni` (`.sn`) authors needing pipe ligatures.
* **Switching Cost:** Low. Users keep `system-native` and `BmpUnicode` defaults or opt into `sharbh-nf` with one config key.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- |
| `OFL` text inside base `.ttf` passed to patcher | High | `verify_ttf(..., true)` | Fail closed with non-zero exit code. |
| `PUA` drift between `srx-font` and `srx-icons` | Medium | Unit tests in both crates | Assert exact `U+E900..=U+E936` (`55` glyphs) parity. |
| Column drift in strict `Mono` terminal | High | `font_suite` `hmtx` test | Enforce `1200` advance on ASCII, Box, and `PUA` glyphs. |
| SHA-256 mismatch against `MANIFEST.toml` | Medium | `cargo xtask font check` | Fail CI and instruct `cargo xtask font sync-manifest`. |

### Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal and `srx-tui`/`srx-ui` engineers, license-strict maintainers, and `Shulni` (`.sn`) authors needing crisp pipe ligatures. |
| **Positioning & Messaging** | First-party clean-room `Apache-2.0` Nerd Font suite (`Normal`, `Mono`, `Symbols`, `516` PUA icons) with zero `OFL-1.1`, Python, or FontForge debt. |
| **Distribution & Acquisition Channels** | Versioned `sharbh-fonts` release tarballs, Homebrew font cask, `SHA256SUMS` manifests, `sharbh.dev` Brand Studio showcase, and `srx font` CLI subcommands. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` sidecar assets (`0 B` in core crates and `srx-web`). Commercial support or revenue is `Undisclosed` (none). |
| **Sales Motion & Adoption Loop** | Zero-friction opt-in alongside `system-native` defaults; one config key enables `sharbh-nf` or `sharbh-nf-mono` with `VER-SURF-64` checks. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust zero-dependency `.ttf` patcher (`srx-font`), exact `U+E900..=U+E936` `srx-icons` parity, and bit-for-bit reproducible builds. |
| **Retention, Expansion & Risks** | Custom terminal cell clipping and diagonal hinting gaps create adoption friction; mitigate with exact `ASCENDER`/`DESCENDER` bounds and `Checkpoint 0D` audits. |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Resolution-independent curve rendering guides clean glyph outline generation. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Trojan Source invisible bidi controls require distinct visible fallback glyphs. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | `adopt` | [editor](../research/editor.md) | CVD simulation models pair with readable monospace glyphs for accessible UIs. |
