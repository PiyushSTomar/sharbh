# Sharbh Clean-Room Apache-2.0 Icon System (`srx-icons` and `srx-font`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Brand Design](./brand.md) | [Font Spec](./font.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Design System](../brand/DESIGN.md) | [Surfaces Spec](../specs/surfaces.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0012](../adr/0012-font.md) | [Workspace Rules](../AGENTS.md)

---

## 1. Purpose and Scope

Sharbh ships a first-party, clean-room `Apache-2.0` icon system across all six product surfaces and the Nerd Font suite. The system supersedes third-party **Lucide** (`ISC`) for ADE runtime UI icons, brand glyphs, terminal symbols, and file trees.

Core invariants govern this icon system:

* **Single source of truth:** One zero-dependency quarter-pixel (`0.25 px`) packed vector bytecode IR lives in `crates/srx-icons/src/ir.rs`.
* **Shared via `#[path]`:** Both `srx-icons` and excluded `srx-font` compile the same IR, catalog, and file-icon modules directly.
* **Zero external font deps:** `crates/srx-font/Cargo.lock` holds `0` external crates, and the workspace stays at the frozen `44`-crate cap.
* **GUI wall (`K-INV-15`):** `srx-icons` links zero `gpui`, windowing, or network crates. `srx-ui` caches tessellated paths separately.
* **Feature hygiene:** `srx-icons` embeds `0 B` of static SVG strings and renders SVGs on demand from the `14.8 KiB` vector IR. `svg-assets` stays an empty compatibility feature while `srx-kit`, `srx-tui`, `srx-web`, and `srx` keep `default-features = false`.
* **Zero embedded fonts:** Core runtime crates carry `0 B` of embedded `.ttf`, `.otf`, `.woff`, or `.woff2` files.
* **Security isolation (`INV-SURF-02`):** `FileIconResolver` returns a disjoint type and demotes BiDi, NUL, control, and overlong paths.
* **Non-alarm file tinting (`INV-SURF-13`):** File icons map onto `SyntaxTokens` roles and never borrow `CrimsonFury` or `MoltenAmber` alarm colors.

---

## 2. Unified Vector IR Architecture

```mermaid
flowchart LR
    Ir["ir.rs (0.25 px Packed Bytecode, Zero Deps)"] --> Trinity["catalog.rs (55 Trinity Icons, 1430 B)"]
    Ir --> Ui["ui_icons.rs (158 ADE UI Icons, 3724 B)"]
    Ir --> File["file_icons.rs (100 File Icons, 2471 B)"]
    Ir --> Nerd["nerd_vectors.rs (421 Nerd v3, 7530 Unique B)"]

    Trinity --> IconsCrate["crates/srx-icons (GPUI-Free Library)"]
    Ui --> IconsCrate
    File --> IconsCrate
    Nerd --> IconsCrate

    Trinity --> FontCrate["crates/srx-font (Zero-Dep TTF Compiler)"]
    Ui --> FontCrate
    File --> FontCrate
    Nerd --> FontCrate

    IconsCrate --> Gpu["srx-ui (Cached Tessellator, MAX 512)"]
    IconsCrate --> Web["srx-web (/assets/icons.svg, 313 Symbols)"]
    IconsCrate --> Site["srx-site (Zero-Dep #[path] Inline SVGs)"]
    IconsCrate --> Tui["srx-tui and srx CLI (BMP Unicode / ASCII)"]
    FontCrate --> Ttf["14 Apache-2.0 TTF Variants (PUA U+E900..=U+E936)"]
    FontCrate --> Mobile["Build-Time Export (Android XML and Apple SVG)"]
```

### 2.1 Bytecode Encoding and Opcodes

Coordinates map to `u8` values with `COORD_BIAS = 16`, so each byte covers `-4.0..=59.75` at `0.25 px` resolution. Unsigned lengths cover `0.0..=63.75` at `0.25 px` resolution.

| Opcode | Value | Payload | Meaning |
| :--- | :--- | :--- | :--- |
| `OP_END` | `0x00` | none | Optional end-of-stream sentinel. |
| `OP_STYLE_STROKE` | `0x01` | none | Switch paint mode to solid stroke. |
| `OP_STYLE_STROKE_DASHED` | `0x02` | `[dash_q, gap_q]` | Switch paint mode to dashed stroke. |
| `OP_STYLE_FILL_CW` | `0x03` | none | Switch paint mode to clockwise filled contour. |
| `OP_STYLE_FILL_CCW` | `0x04` | none | Switch paint mode to counter-clockwise filled contour. |
| `OP_MOVE_TO` | `0x10` | `[x, y]` | Start a new subpath. |
| `OP_LINE_TO` | `0x11` | `[x, y]` | Draw a straight segment from current point. |
| `OP_QUAD_TO` | `0x12` | `[cx, cy, x, y]` | Draw a quadratic Bezier segment. |
| `OP_CUBIC_TO` | `0x13` | `[c1x, c1y, c2x, c2y, x, y]` | Draw a cubic Bezier segment. |
| `OP_ARC_TO` | `0x14` | `[rx, ry, flags, x, y]` | Draw an endpoint elliptical arc (`x`-rotation `0`). |
| `OP_CLOSE` | `0x1F` | none | Close current subpath to its `MoveTo` origin. |
| `OP_CIRCLE` | `0x20` | `[cx, cy, r]` | Draw a circle primitive. |
| `OP_ROUNDED_RECT` | `0x21` | `[x, y, w, h, rx]` | Draw a rounded rectangle primitive. |
| `OP_DOT` | `0x22` | `[cx, cy]` | Draw a solid round dot without stroke hacks. |
| `OP_ELLIPSE` | `0x23` | `[cx, cy, rx, ry]` | Draw an axis-aligned ellipse primitive. |

### 2.2 Optical Size Tiers

Each icon renders on a `24×24` viewBox grid with `round` caps and `round` joins. `OpticalSize` compensates stroke weight automatically for each display size.

| Variant | Rendered Size | ViewBox Stroke Width | Target Context |
| :--- | :--- | :--- | :--- |
| `OpticalSize::Size16` | `16 px` | `1.875` | Status bars, file trees, inline badges (`1.25 px` on screen). |
| `OpticalSize::Size20` | `20 px` | `1.65` | Tabs, pane headers, toolbars (`1.375 px` on screen). |
| `OpticalSize::Size24` | `24 px` | `1.50` | Activity rail, command palette (`1.50 px` on screen). |
| `OpticalSize::Size48Tv` | `48 dp` | `1.25` | `10-Foot` TV wallboards (`2.50 dp` on screen at `3 m`). |

---

## 3. Two-Tier Catalog and File Icon Resolver

### 3.1 Catalog Size and Byte Footprint

`cargo xtask icons check` verifies all `734` entries across four modules (`5,180` IR commands, `15,155` unique bytes / `14.8 KiB`).

| Tier / Module | Count | Unique Bytes | Scope and Identity |
| :--- | ---: | ---: | :--- |
| `catalog.rs` (Trinity) | `55` | `1,430` | Semantic brand, lifecycle, axis, verification, voice, and plan icons (`U+E900..=U+E936`). |
| `ui_icons.rs` (ADE UI) | `158` | `3,724` | Navigation, editor, Git, terminal, search, debug, theme, docs, arcade, and layout icons (`IconId::Ui`). |
| `file_icons.rs` (File/Folder) | `100` | `2,471` | Clean-room geometric file and folder icons (`"file-*"`, `"folder-*"`, `IconId::File`). |
| `nerd_vectors.rs` (Nerd v3) | `421` | `7,530` | Compatibility glyphs across `310` unique vector slices (`Powerline`, `Seti`, `Devicons`, `Codicons`, `FA`, `Octicons`, `MDI`). |
| **Total** | **`734`** | **`15,155`** | **`313` globally unique semantic IDs plus `421` Nerd v3 PUA glyphs.** |

### 3.2 Zero-Allocation BiDi-Safe `FileIconResolver`

`resolve_file_icon(path, is_dir)` operates without heap allocations and returns `ResolvedFileIcon { icon, suspicious_name }`. It follows a strict precedence order:

1. Reject paths longer than `MAX_FILE_ICON_PATH_BYTES` (`1,024` bytes) with `suspicious_name = true`.
2. Scan for NUL, ASCII control bytes, or Unicode BiDi controls via shared `ir::is_bidi_control`; demote hits to `FileIcon::Generic` with `suspicious_name = true`.
3. Match secret and key patterns first (`.env`, `.pem`, `.key`, `id_rsa`, `credentials`) to isolate sensitive entries.
4. Match exact special filenames (`Cargo.toml`, `flake.nix`, `Dockerfile`, `LICENSE`, `NOTICE`).
5. Match `.github/workflows/*.yml` and `.yaml` workflow files.
6. Match compound extensions (`.d.ts`, `.test.ts`, `.tar.gz`, `.json.gz`).
7. Stack-lowercase single extensions into `[u8; 16]` and match language or data types.
8. Match directory names (`src`, `tests`, `crates`, `docs`, `design`, `dossiers`, `.github`, `target`) when `is_dir` is `true`.

`resolve_file_tint(tint, syntax)` in `crates/srx-icons/src/lib.rs` translates `FileTint` into `brand::generated::tokens::SyntaxTokens` `Rgba8` values. Ordinary files never reuse alarm red or amber tokens.

---

## 4. Surface Rendering and Export Pipeline

* **Desktop GPU (`srx-ui`):** Tessellates IR bytecode into cached `Path` geometry inside `IconPathCache` (`MAX_CACHED_ICONS = 512`) under `#[cfg(feature = "gpui-native")]`.
* **Web (`srx-web`):** Serves `GET /assets/icons.svg` containing all `313` semantic `<symbol id="srx-i-...">` entries. Each sprite passes `validate_repo_icon` within `256 KiB` and `4,096` elements.
* **Static Portal (`srx-site`):** Compiles `ir.rs`, `trinity_vectors.rs`, `ui_icons.rs`, and `file_icons.rs` via `#[path]` for inline `<svg>` icons and the `/brand/` showcase at zero added dependencies.
* **Terminal (`srx-tui` and `srx`):** Uses BMP Unicode symbols by default. Forces ASCII through `--ascii-icons`, `TERM=dumb`, or `NO_COLOR`. Enables PUA glyphs only via user opt-in `IconMode::NerdFontOptIn`.
* **Fonts (`srx-font`):** Compiles all `55` Trinity icons and `421` Nerd v3 glyphs directly from the shared IR into `14` deterministic `Apache-2.0` `.ttf` variants.
* **Mobile (`srx-font` export):** Generates Android VectorDrawable XML (`android/ic_srx_<snake>.xml`) and Apple SVG templates (`apple/<id>.svg`) at build time. `cargo xtask package --target mobile` bundles them as `sharbh-mobile-icons-v<VERSION>.tar.gz` while the frozen `8`-symbol `srx-mobile` C-ABI stays unchanged.
* **Standalone package (`cargo xtask package --target icons`):** Validates all `734` icons and emits `sharbh-icons-v<VERSION>.tar.gz` (plus `.zip` when available) with `svg/`, `mobile/`, `preview.html`, `LICENSE`, `NOTICE`, and `README.md`. `release assemble` emits `manifests/homebrew/Formula/sharbh-icons.rb`.
* **Validation CLI (`cargo xtask icons`):** Runs `check`, `preview` (`dist/icons/preview.html`), and `export --set trinity|ui|file|all --target svg|mobile`.
* **User CLI (`srx icons`):** Runs `status`, `check`, `list`, `resolve`, `export`, and `preview` directly from `srx-icons`. `srx doctor --json` reports `theme.icon_catalog`.
* **Freshness tracking (`srx-xtask`):** `prebuilt_is_fresh` watches five shared files for `srx-font` and four (`ir.rs`, `trinity_vectors.rs`, `ui_icons.rs`, `file_icons.rs`) for `srx-site`.

---

## 5. SWOT Analysis

* **Strengths:** Clean-room `Apache-2.0` ownership, `14.8 KiB` unique vector footprint, zero-dependency compiler reuse, optical sizing, BiDi-safe file resolution, and unified font/UI geometry.
* **Weaknesses:** Hand-authored geometric bytecode lacks automatic bezier simplification and covers `100` core file types instead of `1,000+` brand logos.
* **Opportunities:** Add automated SVG-to-IR authoring checks, expand `FileIcon` language coverage, and emit standalone external icon packs for ecosystem consumers.
* **Threats:** Third-party contributors could paste copyleft or trademarked SVG paths; mitigate with clean-room review and `validate_repo_icon` checks.

---

## 6. STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | BiDi control characters disguise an executable file icon as a doc. | `ir::is_bidi_control` demotes spoofing names and flags `suspicious_name = true` (`INV-SURF-02`). |
| **Tampering** | Malformed bytecode causes panics or infinite loops in renderers. | `validate_bytecode` rejects unknown opcodes, truncation, invalid flags, and out-of-bounds values. |
| **Repudiation** | Unverified icons enter builds without license or provenance checks. | All `734` entries live in audited Rust source under `Apache-2.0`, checked by `cargo xtask icons check`. |
| **Information Disclosure** | Static SVG copies bloat `srx-tui` or leak internal paths. | Embed `0 B` of static SVG strings, keep `default-features = false` in `srx-kit`, and emit zero raw host paths. |
| **Denial of Service** | Unbounded path strings or huge SVG sprites stall UI frames. | Enforce `MAX_FILE_ICON_PATH_BYTES = 1,024`, `MAX_CACHED_ICONS = 512`, `256 KiB` sprite cap, and `4,096` element cap. |
| **Elevation of Privilege** | File icon lookup accidentally displays a verified-trust shield badge. | Return `ResolvedFileIcon` as a type structurally disjoint from trust and `VerificationEnvelope` enums. |

---

## 7. Competitive Positioning and TCO

* **vs. Lucide (`ISC`) + Nerd Fonts (`MIT`/`OFL`):** Prior stacks maintain separate SVG trees, Python font patchers, and duplicate stroke tables. Sharbh replaces both with one `14.8 KiB` pure-Rust bytecode IR.
* **vs. Material Symbols / Font Awesome:** External icon packs carry large asset payloads, inconsistent stroke weights, or restrictive licenses on extended sets. Sharbh ships `0 B` external icon files under `Apache-2.0`.
* **TCO:** Zero licensing fees, zero Node/Python icon build steps, fast compile times, and one single maintenance surface for UI and font glyphs.

---

## 8. Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** Desktop/web developers scanning dense file trees, terminal users over SSH without Nerd Fonts, screen-reader users requiring ASD-STE100 labels, and maintainers auditing license compliance.
* **Switching Cost:** Low for users (`default-features = false` preserves BMP/ASCII fallbacks). All internal surfaces, including `crates/srx-site`, now run on the shared `Apache-2.0` IR with zero third-party UI icon entries in `NOTICE`.

---

## 9. Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- |
| Duplicate semantic ID across Trinity, UI, and File sets | High | `cargo xtask icons check` & unit test | Enforce globally unique strings across all `313` semantic IDs. |
| Astral Unicode slips into TUI fallback | Medium | `srx-icons` BMP test & `icons check` | Reject codepoints above `U+FFFF` in `tui_unicode` fields. |
| Stale prebuilt `srx-font` hides new IR edits | High | `srx-xtask` `prebuilt_is_fresh` check | Watch all five shared `srx-icons/src/*.rs` files by mtime. |
| `svg-assets` feature drifts from IR-only design | Low | `cargo xtask icons check` & `srx-icons` tests | Keep `svg-assets` empty and keep `default-features = false` in `srx-kit`. |
| Android VectorDrawable emits invalid hex or XML | Medium | `srx-icons` VD test & `icons export` | Validate `<vector`, `android:pathData=`, and hex color strings in tests. |
| File icon mimics security error alarm color | Medium | `FileTint` enum + `resolve_file_tint` | Restrict file tints strictly to non-alarm `SyntaxTokens` fields. |

---

## 10. Go-to-Market (GTM) Strategy

* **Zero-config inclusion:** Every `srx`, `srx-tui`, `srx-ui`, and `srx-web` build ships the complete clean-room icon system automatically with zero downloads.
* **Standalone developer proof:** `cargo xtask icons preview` generates `dist/icons/preview.html`, an offline interactive contact sheet covering all `734` entries across four optical sizes and both themes.
* **Standalone distribution:** `cargo xtask package --target icons` emits `sharbh-icons-v<VERSION>.tar.gz` (plus `.zip` when available) for external icon-pack consumers.
* **Migration close-out:** All surfaces, including `srx-site`, compile from the shared `Apache-2.0` vector IR. `NOTICE` carries zero third-party UI icon attributions.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `adopt` | [editor](../research/editor.md) | Resolution-independent GPU curve rendering guides clean vector icon IR playback across display densities. |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD matrices verify icon tint separation so file icons never mimic security alarm states. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Interactive response-time budgets keep static icon lookup and fallback rendering latency bounded. |
