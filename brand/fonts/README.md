# Sharbh Fonts Guide (`brand/fonts/`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Active Guide
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [ADR-0012](../../adr/0012-font.md) | [Font Design](../../design/font.md) | [Design System](../DESIGN.md) | [Iconography](../ICONOGRAPHY.md)

This directory stores deterministic font manifests, never binary `.ttf`, `.otf`, `.woff`, or `.woff2` files. Binary font artifacts are excluded from Git under `P-01` and `P-06`.

## 1. Generated `Apache-2.0` Nerd Font Suite (`dist/fonts/`)

Run `cargo xtask font build` to emit fourteen deterministic `Apache-2.0` TrueType binaries into gitignored `dist/fonts/` with per-glyph `SVTCA[0]`/`MIAP[1]`/`IUP[0]` bytecode hinting (`gasp`/`cvt `/`fpgm`/`prep`), OpenType `GDEF` v1.0 (`ClassDefFormat2`), `GPOS` (`kern` + `mark` + `mkmk`), Extended Latin/IAST, full Greek, Mathematical Operators, `93` Devanagari glyphs plus `15` `GSUB` conjuncts/rakar forms, `16` `half` forms, `pres` wide `ि`, and `rphf`/`blwf`/`vatu` shaping (`dev2`/`deva`), and `516` PUA icons:

* **Normal (proportional UI sans + `Normal`-width icons + `kern`):**
  * `SharbhNerdFont-Regular.ttf`, `SharbhNerdFont-Bold.ttf`, `SharbhNerdFont-Italic.ttf`, `SharbhNerdFont-BoldItalic.ttf`
* **Mono (coding monospace + `Normal`-width icons + `GSUB` ligatures):**
  * `SharbhMonoNerdFont-Regular.ttf`, `SharbhMonoNerdFont-Bold.ttf`, `SharbhMonoNerdFont-Italic.ttf`, `SharbhMonoNerdFont-BoldItalic.ttf`
* **Strict Mono (single-cell `isFixedPitch = 1` + `Mono` icons + `GSUB` ligatures):**
  * `SharbhMonoNerdFontMono-Regular.ttf`, `SharbhMonoNerdFontMono-Bold.ttf`, `SharbhMonoNerdFontMono-Italic.ttf`, `SharbhMonoNerdFontMono-BoldItalic.ttf`
* **Symbols-Only Fallback:**
  * `SharbhSymbolsNerdFont-Regular.ttf`, `SharbhSymbolsNerdFontMono-Regular.ttf`

## 2. Common Commands

```bash
# Build and verify all 14 Apache-2.0 Nerd Font binaries into dist/fonts/
cargo xtask font build

# Rebuild fonts and update brand/fonts/sharbh/MANIFEST.toml
cargo xtask font sync-manifest

# Verify SFNT checksums, Apache-2.0 license, metrics, PUA coverage, GSUB, and SHA-256 parity
cargo xtask font check

# Install all 14 fonts into your OS user font directory
cargo xtask font install

# Generate offline HTML specimen page (dist/fonts/specimen.html)
cargo xtask font specimen

# Build all 13 deterministic SFNT webfont slices and web-manifest.toml into target/web-fonts/
cargo xtask font web-subset --out-dir target/web-fonts

# Verify both gh-pages and sharbh.dev with content-hashed WOFF 1.0 webfonts and /fonts/ live specimen
cargo xtask site check --verify-target gh-pages --verify-target website --mode full --fonts-dir target/web-fonts

# Patch a permissive base TTF (for example BSD-3-Clause Go or Go Mono) into Normal + Mono pairs
cargo xtask font patch --input /path/to/Go-Mono.ttf --out-dir dist/fonts/patched --strict-license

# Patch all 4 BSD-3-Clause Go/Go Mono sidecars and emit MANIFEST.toml (+ optional 8 paired TTFs)
cargo xtask font patch-go --input-dir /path/to/go-fonts --out-dir dist/fonts/go --emit-pairs

# Build and archive sharbh-fonts-v<VERSION>.tar.gz (and .zip) with MANIFEST.toml and specimen.html
cargo xtask package --target fonts

# Inspect any TTF binary and print its SFNT audit report
cargo xtask font inspect dist/fonts/SharbhMonoNerdFontMono-Regular.ttf

# Check active font profile, sidecar verification, and TUI PUA glyphs via srx CLI
srx font status
srx font check
srx font preview --all-modes
srx --font-profile sharbh-nf --nerd-font doctor
```

## 3. User Configuration (`~/.config/srx/config.toml`)

```toml
[fonts]
font_profile = "sharbh-nf"      # or "sharbh-nf-mono", "sharbh-go", "system-native"

[icons]
mode = "nerd-font"              # enables U+E900..=U+E936 Sharbh PUA glyphs
```

## 4. Install Paths

* **macOS:** `~/Library/Fonts/Sharbh/`
* **Linux:** `$XDG_DATA_HOME/fonts/sharbh/` (or `~/.local/share/fonts/sharbh/`)
* **Windows:** `%LOCALAPPDATA%\Microsoft\Windows\Fonts\`

## 5. Website Webfont Delivery (WOFF 1.0)

`srx-site` encodes the `13` SFNT slices from `target/web-fonts/` into content-hashed WOFF 1.0 files (`font/woff`) through existing `flate2`. Total webfont weight stays near `316 KiB`, well below the `1.5 MiB` budget enforced by `verify.rs`.

* Route `/fonts/` serves a zero-JS live specimen with family, weight, italic, size, and ligature controls.
* Both `sharbh.dev` and `gh-pages` enforce `font-src 'self'` and immutable `/assets/fonts/*` cache headers.
* `.github/workflows/pages.yml` and `.github/workflows/website.yml` rebuild webfonts automatically when `crates/srx-font/**`, `crates/srx-icons/**`, or `brand/**` change.
