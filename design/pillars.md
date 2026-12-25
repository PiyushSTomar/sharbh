# Sharbh Trika 0.0.1 Public Pillars

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-25
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **References:** [Web Platform](./portal.md) | [Go-to-Market](./gtm.md) | [Verbal Identity Kit](./voice.md) | [Narrative Playbook](./narrative.md) | [Merchandise Store](./shop.md) | [Brand Specification](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Brand Voice](../brand/VOICE.md) | [Sovereignty](./sovereignty.md) | [Release Roadmap](./roadmap.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md)

---

## Overview

This document defines the `VERSION 0.0.1` upgrade for the public surfaces of `Sharbh`, `Shulni`, and `Prangri`. It covers `sharbh.dev`, `shulni.dev`, `prangri.dev`, all three `README.md` files, Open Graph (OG) cards, and the discovery funnel.

Execution splits into two tracks so urgent trust fixes ship first without large refactors:

* **Track 0 (execute now):** Minimal P0 trust and isolation patches inside each standalone repository.
* **Track 1 (deferred):** Separate follow-up pull requests for shell refactors, icon mirroring, manifest additions, and header redesign.

All deliverables stay at `VERSION 0.0.1`. Primary pages and `gh-pages` mirrors run `0 B JS / 0 B WASM` under `script-src 'none'`. The sites set no cookies, run no third-party trackers, and require no accounts.

### Pillars and Terminology

| Term | Definition |
| :--- | :--- |
| **`Sharbh`** | Track A pure-Rust Agentic Development Environment (ADE) runtime (`Act-1` product per [ADR-0020](../adr/0020-commercial.md)). |
| **`Shulni`** | Track B systems language compiler for `.sn` modules (`Act-2` R&D, optional Git submodule inside `sharbh` per [ADR-0009](../adr/0009-shulini.md)). |
| **`Prangri`** | Track B UI toolkit written in Shulni (`.sn`) per `prangri/adr/0003-shulni-exclusive.md` (`Act-2` R&D, optional Git submodule). |
| **`Sharbh Trika`** | Canonical public group label; internal filenames and YAML keys retain `trinity` for compatibility. |
| **`OQ-S3`** | Pending trademark review ([sovereignty.md](./sovereignty.md)) that keeps `srx`, `sn`, and `pn` out of brand copy. The `.sn` extension stays allowed for Prangri. |
| **`Register A` / `Register B`** | `Register A` holds flat geometric marks and OG cards; `Register B` holds illustrative mythic raster artwork ([ICONOGRAPHY.md](../brand/ICONOGRAPHY.md)). |
| **`Zone-1`** | Public front doors (`README.md`, `brand/VOICE.md`, emitted `/` HTML, OG metadata, and `llms.txt`). Zone-2 holds archival specs and ADRs. |
| **`G13` / `G14` / `44-state`** | Prangri checks: `G13` tests color-vision deficiency (CVD) contrast across 22 themes (44 light/dark states); `G14` targets a physical Pi Zero 2 W board. |
| **`Checkpoint 0C`** | First release checkpoint that ships signed runnable Sharbh binaries ([roadmap.md](./roadmap.md)). |
| **`Wave-0 effects` / `Wave 3`** | Shulni language effect set and Prangri `.sn` package set (distinct from Track 0 and Track 1). |
| **`Cedar Gate` / `Tier-3 caveat`** | Fail-closed Cedar policy check with the same-UID / BestEffort caveat documented in [narrative.md](./narrative.md). |
| **`T3 Code` / `Antigravity`** | External code-agent environments targeted for future parity specs (`v0.1.0+`). |
| **`nx` / `/brand/ studio`** | Shared static UI layout helpers (`nx.css`, `nx.rs`) and the `/brand/` theme preview route. |
| **`colorblind-safe` / `ΔE_OK >= 0.12`** | Public label for CVD-safe themes using Machado (2009) perceptual distance `>= 0.12` on status and diff overlays. |
| **Acronyms** | Call to action (CTA), Subresource Integrity (SRI), single source of truth (SSOT), Proportional Set Size (PSS), bidirectional text (BiDi), intermediate representation (IR), personal data (PII). |

---

## The Problem

Read-only audits across `sharbh`, `shulni`, and `prangri` found six defects on current public surfaces:

1. **Live links to unshipped or gated origins:** All three sites emit clickable links to `app.*`, `hub.*`, and `market.*` (none to `sharbh.shop`). Key locations are `crates/srx-site/src/pages.rs:20, 37` (`https://app.sharbh.dev/editor` CTA), `crates/srx-site/src/routes.rs:392-402, 641-647, 860-862`, `shulni/crates/sn-site/src/routes.rs:155-160, 287-297, 2816-2825`, and `prangri/crates/pn-site/src/prangri/routes.rs:1065-1070, 1141-1143, 3405-3413`.
2. **Inconsistent `VERSION 0.0.1` status claims:** `README.md` (`readme_status`) and `brand/narrative.yaml` state no packaged `v0.1.0` release exists, while `sharbh/README.md:345-347` marks features as `Ships Today`. `crates/srx-site/src/routes.rs` displays `Interactive Games (4)` (`:2344`, vs. `6` on `sharbh.dev`), `38x floor target` (`:3039`, instead of the `4.1x` target ratio: `741 MiB` Electron idle baseline cited in `README.md` compared to the unmeasured `<= 180 MiB` desktop PSS target), `Four Pillars Shipping on main` (`:3057`), `11 Trika families, 36 JSON themes` (`:3421`), and present-tense `T3 Code` parity (`:3404, 3506`). `sharbh/README.md` puts a mixed `v0.0.1`/`v0.1.0` `demo.gif` above the fold and buries runnable commands. `prangri/README.md` states `20/20 Live Gates Pass` without separating CPU bootstrap test crates from unbuilt `G14` hardware.
3. **Cross-origin Content Security Policy (CSP) relaxation:** `shulni/crates/sn-site/src/routes.rs:14-16` and `prangri/crates/pn-site/src/core/edge.rs:17-24` add `https://sharbh.dev` to root `img-src` and `media-src`. Both sibling READMEs reference 10 Sharbh pitch SVG slides (`shulni/README.md:196-223`; `prangri/README.md:346-361`). Both sibling homepages display `srx` commands (`sn-site/src/routes.rs:1428`; `pn-site/src/prangri/routes.rs:1945`). External requests violate [Web Platform](./portal.md).
4. **DOM, syntax, OG, indexing, and brand defects:**
   * `shulni/crates/sn-site/src/routes.rs:1273` emits a literal trailing `\` next to non-canonical `.sn` syntax (`:1265-1268`).
   * `prangri/crates/pn-site/src/core/og.rs:143, 156` writes `"PURE-RUST"` (contradicts `prangri/adr/0003-shulni-exclusive.md`) and `"PN-SBC"` into PNGs. `shulni/crates/sn-site/src/og.rs:189` writes `"SRX-SN"`. Both glyph tables omit `J, K, Q, Z, 7, 9` (plus `5, 6, 8` in `sn-site`).
   * `crates/srx-site/src/routes.rs` (`build_gh_pages`) omits `robots.txt` and per-route `noindex` metadata on `gh-pages`.
   * Front doors print `Zone-1` terms (`Sharabheshwara`, `Mundamala`, `Shulini`, `Pratyangira`, `Ugra-Shulini`, `Dakshinacara`, `Maha-Pratyangira`, `Vamacara / Aghora`), invert wing labels (`shulni/brand/tokens.toml:9`, `shulni/brand/DESIGN.md:25`, `shulni/brand/ICONOGRAPHY.md:9`), leak `srx`/`sn`/`pn` prefixes, and print non-ASCII author symbols against [VOICE.md](../brand/VOICE.md).
   * Image alt text uses phonetic `SHAHRB` instead of `SHARBH` (`sharbh/README.md:5`), and `shulni/README.md:25` prints `unsafe__code`.
5. **Above-the-fold clutter and unmeasured funnel claims:** Headers contain 7 to 8 links, 10 hidden `<input>` controls, and the 5-stop `FX` Morph Fidelity (`F0–F4`) popover. Homepages stack up to 13 bands. `pilots@sharbh.dev` sits on `/benchmarks/` with unverified MX routing. [Go-to-Market](./gtm.md) (`:171-177`) lists `Activation` and `Expansion` metrics that require opt-in local diagnostics unavailable at `0.0.1`.
6. **CSP ambiguity and duplicated site code:** About 20,300 lines of site code sit duplicated across three repositories. Opt-in islands and `/contain/replay/` emit `boot.js` and `assets/replay/verify.js` shims under detached `! Content-Security-Policy` headers (Cloudflare `_headers` syntax that replaces an inherited header block). `crates/srx-site/src/routes.rs:22-28` already separates `GH_PAGES_CSP` from Cloudflare `_headers`, grants `/investors/*` `media-src 'self'`, and sets `worker-src 'none'`; sibling sites drift on `COOP`, `HSTS`, `Permissions-Policy` (`accelerometer=()` vs. `bluetooth=()` at `sn-site/src/routes.rs:15`), sanitizers, and WASM caps (`122_880 B` in `srx-site`/`pn-site` vs. `204_800 B` in `sn-site`).

---

## Goals

* **Split proof time accurately:** Let first-time visitors inspect a static `0.0.1` proof receipt in under 60 seconds without JavaScript or installs. State that compiling and running source commands (`srx demo --json`, alias for `srx verify drill` at `crates/srx/src/main.rs:504-505`; `srx-sn emit-c11`; `pn-sbc`) takes minutes and requires Rust `1.92.0+`.
* **Enforce honest `0.0.1` status labels:** Apply three labels across all three repos: `Docs & Specs Today`, `Source-Build Experimental (0.0.1)`, and `Target v0.1.0+`. Replace `v0.0.1 · 44 Crates` with `v0.0.1 · Pre-GA`. Show `4.1x target ratio` with explicit `Unmeasured` desktop target wording, or omit ratios.
* **Remove live staged links:** Gate `pre_ga` links on existing `brand/narrative.yaml` `maturity.stage` so HTML, `llms.txt`, and `/editor/` emit no clickable links to `app.*`, `hub.*`, `market.*`, or `sharbh.shop`.
* **Restore standalone-first isolation:** Set `img-src 'self'; media-src 'none'` on default root `/` routes for `shulni.dev` and `prangri.dev`. Replace the 10 referenced Sharbh pitch SVG slides and sibling `srx` snippets with one HTTPS link to `https://sharbh.dev/investors/#labs`.
* **Document dual-host and two-tier CSP accurately:** Distinguish Cloudflare Pages (`_headers`, `COOP`, `HSTS`, 8-feature `Permissions-Policy`) from GitHub Pages (`<meta>` CSP only). Preserve `crates/srx-site/src/routes.rs:22-28` `/investors/*` (`media-src 'self'`) and `worker-src 'none'` rules. Drop `Access-Control-Allow-Origin: *` from `/assets/pitch/media/*`. Document `boot.js` and `assets/replay/verify.js` shims and `.wasm` SHA-256 checks.
* **Fix `gh-pages` crawler rules:** Emit `Allow: /` on `gh-pages` so crawlers read `<meta name="robots" content="noindex">` on duplicate mirror routes and keep unique engineering routes self-canonical.
* **Fix hero, OG, and Zone-1 defects:** Remove the `sn-site:1273` trailing `\`, validate four replacement `.sn` snippets with `srx-sn check`, complete 5x7 OG glyph tables with ASCII transliteration (`·` -> `|`, `—` -> `-`), remove `"PURE-RUST"`, `"PN-SBC"`, and `"SRX-SN"` from OG PNGs, keep `design/shop.md` intact (2-line `0.0.1` parked note only), and standardize `Sharbh Trika`, `Sarvex Jatasra` (ASCII), `colorblind-safe`, `bootstrap test crates`, and viewer-relative wing labels (`viewer-left: Shulni`, `center: Sharbh`, `viewer-right: Prangri`).
* **Provide a private `0.0.1` pilot lane:** Gate the above-the-fold `pilots@sharbh.dev` link on verified MX routing and keep `SECURITY.md` for disclosures (no public `pilot.yml` forms at `0.0.1`). Disable Cloudflare Web Analytics JS beacon injection.
* **Scope automated checks to real gaps:** Restrict `ZONE1_BANNED` and non-ASCII author checks to `Zone-1` front doors. Run pure-Rust checks on existing `verify.rs`, `tokens.rs`, and `check_trinity_nx_parity` code, plus a short pre-tag browser inspection checklist.

---

## Non-Goals

* Do not tag, claim, or prepare a `v0.1.0` launch wave or packaged `v0.1.0` binaries.
* Do not provision DNS, TLS, storefronts, or live checkout links for `sharbh.shop` at `VERSION 0.0.1`.
* Do not trim `design/shop.md` to a 15-line stub (preserves decisions rejected under `Alternative C` in [shop.md](./shop.md)).
* Do not introduce `trinity-site-contract.yaml` or any new YAML parser inside `srx-site`, `sn-site`, or `pn-site` at `0.0.1`.
* Do not add JavaScript to primary pages, docs pages, or `gh-pages` mirrors.
* Do not add third-party trackers, Cloudflare Web Analytics beacons, cookies, or public `pilot.yml` Issue Forms at `0.0.1`.
* Do not build a custom pure-Rust browser, CSS-layout engine, or CDP WebSocket runner during `0.0.1`.
* Do not merge `sharbh`, `shulni`, and `prangri` into one Cargo workspace or add Track A to Track B dependencies ([ADR-0009](../adr/0009-shulini.md)).
* Do not expand the 18-game arcade set or export the 22 deferred-channel `Register B` social rasters under `brand/social/`.

---

## Open Questions

* **`OQ-1` (`sn-site` WASM studio gzip size):** Does the built `shulni` WASM studio fit inside `122_880 B` (`120 KiB`) gzip, or does `sn-site` keep a documented local constant override?
* **`OQ-2` (`srx` source-build timing):** Does `cargo run -p srx -- demo --json` (and each additional `Source-Build Experimental (0.0.1)` row) exit `0` with reproducible output on a fresh checkout?
* **`OQ-3` (`pilots@sharbh.dev` mail routing):** Do live MX records and a monitored inbox exist for `pilots@sharbh.dev` before exposing the link above the fold?

---

## Critical User Journeys (CUJs)

### CUJ 1: First-Time Engineer Inspects a `0.0.1` Proof Receipt and Source Command

* **Given:** A staff engineer visits `sharbh.dev`, `shulni.dev`, `prangri.dev`, or a pillar `README.md` with JavaScript disabled.
* **When:** The visitor reads the first viewport and selects the static `0.0.1` proof receipt (or copies the source command).
* **Then:** Within 60 seconds, the visitor understands what the pillar does and distinguishes `Docs & Specs Today`, `Source-Build Experimental (0.0.1)`, and `Target v0.1.0+`. No clickable `app.*`, `hub.*`, `market.*`, or `sharbh.shop` links appear. Running the copied command (`srx demo --json`, `srx-sn emit-c11`, or `pn-sbc`) requires a local clone and Rust `1.92.0+` (taking minutes).

### CUJ 2: Security Reviewer Audits Dual-Host CSP and Contacts Pilots

* **Given:** A security reviewer inspects response headers on `sharbh.dev`, `shulni.dev`, `prangri.dev`, and one `gh-pages` mirror.
* **When:** The reviewer checks `/`, `/investors/*`, an opt-in island route, and the `CISO / Pilot` lane.
* **Then:** Cloudflare `.dev` primary routes emit `script-src 'none'`, `img-src 'self'`, `media-src 'none'`, `COOP: same-origin`, `HSTS`, and 8-feature `Permissions-Policy`. GitHub Pages emits `<meta>` CSP only (platform limit documented). `/investors/*` keeps `media-src 'self'` with `script-src 'none'`. Island routes list `boot.js` and `worker-src 'none'` explicitly. The reviewer opens `mailto:pilots@sharbh.dev` (once `OQ-3` clears) or `SECURITY.md`, with no public `pilot.yml` form.

### CUJ 3: Developer Shares a Pillar Link on Social or Chat Apps

* **Given:** A developer pastes a `<pillar>.dev` or `gh-pages` URL into chat or a social feed.
* **When:** The unfurler reads `<meta>` tags, `og:image`, and `<link rel="canonical">`.
* **Then:** The preview shows a `Register A` `1200x630` card with no missing glyphs, explicit `.sn` wording for Prangri, no `SRX-SN` or `PN-SBC` prefixes, and plain ASCII `Sarvex Jatasra` author text. Duplicate `gh-pages` routes return `Allow: /` plus `noindex` and canonicalize to HTTP `200` `<pillar>.dev` URLs.

### CUJ 4: Maintainer Runs Pure-Rust Checks Before Signed Commit

* **Given:** A maintainer edits site code or docs in a dedicated worktree under `~/Knowledge/worktrees/`.
* **When:** The maintainer runs `cargo xtask docs check`, `cargo xtask validate`, and the repository's `site check` command.
* **Then:** Pure-Rust checks verify `nx.css`/`nx.rs` parity, clickable `pre_ga` link bans, `Zone-1` denylists, `OQ-S3` prefixes, OG glyph bounds, and `ΔE_OK >= 0.12` token pairs. Before a tag, the maintainer inspects `/` and the primary proof route at `390px` and `1440px` across `Light`, `Dark`, and `Colorblind-safe` modes.

---

## Technical Plan (Architecture)

Track 0 keeps `sharbh`, `shulni`, and `prangri` as independent Cargo workspaces with zero new YAML parsers and zero cross-repo build dependencies.

### 1. Track 0 Data Flow

```mermaid
flowchart LR
    Brand["Per-repo brand/ (narrative.yaml, VOICE.md, tokens)"]
    Nx["Mirrored nx.css and nx.rs"]
    SrxSite["srx-site (sharbh.dev and gh-pages)"]
    SnSite["sn-site (shulni.dev and gh-pages)"]
    PnSite["pn-site (prangri.dev and gh-pages)"]
    Verify["verify.rs checks (per repo)"]
    Xtask["cargo xtask validate (nx parity)"]
    Smoke["Pre-tag 390px/1440px inspection"]

    Brand --> SrxSite
    Brand --> SnSite
    Brand --> PnSite
    Brand --> Xtask
    Nx --> SrxSite
    Nx --> SnSite
    Nx --> PnSite
    Nx --> Xtask
    SrxSite --> Verify
    SnSite --> Verify
    PnSite --> Verify
    Verify --> Smoke
```

* **Existing SSOTs only:** Gate `pre_ga` links on existing `brand/narrative.yaml` (`maturity.stage: "pre_ga"`) and per-repo byte-cap constants in `verify.rs`. Keep `check_trinity_nx_parity` (`crates/srx-xtask/src/validate.rs:1645-1686`) limited to `nx.css` and `nx.rs`.
* **Clickable-link rule:** Check `https://app.`, `https://hub.`, `https://market.`, and `https://sharbh.shop` strictly inside clickable `href=` attributes and Markdown link targets. Plain-text `(Planned)` listings on `/roadmap/` stay permitted.

### 2. Dual-Host Two-Tier CSP Matrix

Preserve existing `GH_PAGES_CSP` and `WEBSITE_HEADERS_*` constants in `crates/srx-site/src/routes.rs:22-28` as the reference pattern:

| Host and Route Class | CSP and Isolation Headers | Shims and Notes |
| :--- | :--- | :--- |
| **Cloudflare `.dev` Tier 1** (`/`, `/docs/`, `/brand/`, etc.) | `default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'none'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`; plus `COOP: same-origin`, `HSTS: max-age=31536000` (no `includeSubDomains` while staged subdomains exist), `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, 8-feature `Permissions-Policy`. | `0 B JS / 0 B WASM`. Sibling sites drop `https://sharbh.dev` from `img-src` and `media-src`. |
| **Cloudflare `.dev` `/investors/*`** | Same Tier-1 transport headers plus `media-src 'self'` (`script-src 'none'`). | Drop `Access-Control-Allow-Origin: *` from `/assets/pitch/media/*`. |
| **Cloudflare `.dev` Tier 2 Replay** (`/contain/replay/*`) | Detached `! Content-Security-Policy`: `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob:; font-src 'self'; connect-src 'none'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`. | `assets/replay/verify.js` with SHA-256 SRI. |
| **Cloudflare `.dev` Tier 2 WASM** (`/learn/studio/*`, `/learn/play/*`, sibling studio/arcade routes) | Detached `! Content-Security-Policy`: `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`. | `boot.js` pinned by `<script integrity>`, and `boot.js` checks `.wasm` SHA-256 before `WebAssembly.instantiate`. |
| **GitHub Pages (`gh-pages`)** | `<meta http-equiv="Content-Security-Policy">` matching `GH_PAGES_CSP` (`script-src 'none'`, `img-src 'self'`, `media-src 'none'`; omits `frame-ancestors`). | GitHub Pages ignores `_headers`, so `COOP`, `X-Frame-Options`, and `Permissions-Policy` are not sent. Emit `Allow: /` in `robots.txt` + `noindex` on duplicate mirror routes. |

Post-deploy checks verify Cloudflare zone-level HSTS does not emit a duplicate `Strict-Transport-Security` header.

### 3. Reuse Existing `srx-site` and `srx-docgen` Code

* `crates/srx-site/src/theme.rs:233-237, 515-565` already generates `:root:has(...)` dark, light, and colorblind-safe CSS from `srx_docgen::tokens::BrandTokens` (`brand/tokens.toml`).
* `crates/srx-site/src/verify.rs:340-405` already blocks `<iframe`, `<object`, `<embed`, `<base`, `srcdoc` attributes, inline event handlers, external assets, and unguarded emails. Track 0 ports only missing checks to `sn-site` and `pn-site`.
* `brand/DESIGN.md:142` already documents Machado `ΔE_OK >= 0.12` enforcement in `srx-docgen`. Note `shulni` stores color pairs in `shulni/brand/themes/shulni.toml` (not `shulni/brand/tokens.toml`).
* `verify.rs` also flags `&#64;` entity-encoded emails and keeps a `61_440 B` soft HTML gzip warning (printed to `stderr`) plus `153_600 B` hard failure.

### 4. In-Place OG Fixes and Zone-1 Scanner Scope

* **Track 0 OG cards:** Fix text and add missing glyphs (`J, K, Q, Z, 5, 6, 7, 8, 9`) directly inside `shulni/crates/sn-site/src/og.rs` and `prangri/crates/pn-site/src/core/og.rs`. Add an ASCII transliteration map before drawing (`·` -> `|`, `—` -> `-`, `…` -> `...`) so `"v0.0.1 · Pre-GA"` never fails encoding. Read OG text from `brand/narrative.yaml` (`docs check` checks agreement with `brand/VOICE.md`).
* **Zone-1 scanner boundary:** Run `ZONE1_BANNED` and non-ASCII author checks strictly on `Zone-1` front doors (`README.md`, `brand/VOICE.md`, emitted `/` HTML, OG/meta tags, and `llms.txt`). Keep accepted ADRs and design specs (`Zone-2`) exempt. Do not add a repo-wide `Sharbh Trinity` lint rule.

### 5. Zero-Telemetry Funnel and Doc Alignment

* **Three links beneath each hero CTA:** `Technical Evaluator` (`/#verify-locally`), `Contributor` (`CONTRIBUTING.md`), and `CISO / Pilot` (`mailto:pilots@sharbh.dev` wrapped in `<!--email_off-->` once `OQ-3` clears, plus `SECURITY.md`). Note `<!--email_off-->` stops Cloudflare email-decode script injection (which conflicts with `script-src 'none'`), does nothing on `gh-pages`, and leaves the address visible to scrapers.
* **Privacy-safe measurement:** Disable Cloudflare Web Analytics JS beacon injection. Record that Cloudflare Zone edge counts mix bots with humans, GitHub traffic data expires after 14 days, `Activation` and `Expansion` stay `Unmeasured` at `0.0.1` (matching [gtm.md](./gtm.md)), CI `build-manifest.json` health tracks operations rather than demand, and user-submitted SHA-256 hashes (or non-cryptographic `FNV-1a` framebuffer checksums in Prangri) are non-attested interest signals.
* **Doc preservation:** Keep [shop.md](./shop.md) intact with a 2-line `0.0.1` parked-status note. Align [portal.md](./portal.md) route tables and CUJs with `pre_ga` links (`Verify` points to `/#verify-locally`; removed `PARITY_HUB_LINKS` pages stay reachable unlinked). State that `/showcase/` `5-stop` `F0–F4` Morph Fidelity is a single-page preview that resets on navigation.

---

## Alternatives Considered

### Alternative 1: Single-Pillar Scope (Websites Only or Brand Only)

* **Pros:** Smaller diff set inside one repository.
* **Cons:** Leaves cross-pillar defects unfixed, such as OG prefix leaks, sibling cross-origin CSP rules, and README-vs-site status drift.
* **Reason for Rejection:** Public trust depends on alignment across websites, READMEs, OG cards, and status copy together.

### Alternative 2: Bundle All Structural Refactors With P0 Trust Fixes

* **Pros:** Completes layout redesign, mirroring, and P0 fixes in one release wave.
* **Cons:** Expands solo-maintainer load (`ADR-0020` `90/10`), introduces Wave 1/Wave 2 merge deadlocks, and delays urgent honesty and CSP fixes.
* **Reason for Rejection:** Split execution into Track 0 (minimal P0 trust and isolation patch now) and Track 1 (deferred structural follow-ups).

### Alternative 3: Add `trinity-site-contract.yaml` and YAML Parsers Across Three Site Crates

* **Pros:** Centralizes header, budget, and label strings in one mirrored YAML file.
* **Cons:** Duplicates `brand/narrative.yaml` and `verify.rs` constants, contradicts [voice.md](./voice.md) and [narrative.md](./narrative.md) Non-Goals, and forces three zero-YAML-dep crates to add parsers.
* **Reason for Rejection:** Use existing `brand/narrative.yaml` `maturity.stage` and per-repo Rust constants during `0.0.1`.

### Alternative 4: Split Into a `0.0.1` Wave Plus a `v0.1.0`-Tagged Launch Wave

* **Pros:** Separates static hygiene from future installer flows.
* **Cons:** Introduces premature `v0.1.0` launch copy and expectations before signed binaries exist.
* **Reason for Rejection:** Keep all deliverables and proof paths strictly at `VERSION 0.0.1`.

### Alternative 5: Relax Primary-Page CSP for First-Party JS

* **Pros:** Allows stateful theme menus and client-side widgets on `/`.
* **Cons:** Breaks `0 B JS` auditability for reviewers with JavaScript disabled.
* **Reason for Rejection:** Keep `script-src 'none'` on primary pages and `gh-pages` mirrors; isolate compute inside Tier-2 WASM routes.

### Alternative 6: Pure-Rust Headless Browser or CDP WebSocket Runner at `0.0.1`

* **Pros:** Automates rendered multi-viewport overflow and contrast checks without Node or Playwright.
* **Cons:** A custom browser exceeds `0.0.1` scope; a CDP WebSocket client adds protocol maintenance for a small pre-tag check on three static sites.
* **Reason for Rejection:** Use pure-Rust static checks plus a concise manual inspection checklist (`/` and proof route at `390px` and `1440px`). Revisit CDP `Interop` under `Future Improvements`.

### Alternative 7: Shared Cargo Path Dependency Across All Three Repositories

* **Pros:** Removes mirrored `nx.css` and `nx.rs` files.
* **Cons:** Breaks standalone builds, fails when submodules are absent, and violates Track A/B separation ([ADR-0009](../adr/0009-shulini.md)).
* **Reason for Rejection:** Keep standalone Cargo workspaces with byte-parity checks in `check_trinity_nx_parity`.

### Alternative 8: Trim `design/shop.md` to a 15-Line Stub

* **Pros:** Shortens `design/shop.md` while commerce stays inactive.
* **Cons:** Discards settled off-`eTLD+1`, MoR/tax, Nice Class, print-export, and kill-switch decisions that `design/shop.md` explicitly preserved (`Alternative C`).
* **Reason for Rejection:** Keep `design/shop.md` intact and add a 2-line `0.0.1` parked-status note.

### Alternative 9: Embed Sharbh Pitch Video and 10 SVGs on Sibling Sites

* **Pros:** Places investor slides directly on `shulni.dev` and `prangri.dev`.
* **Cons:** Forces `https://sharbh.dev` into sibling root CSPs and couples Act-2 portals to `sharbh.dev`.
* **Reason for Rejection:** Restore `img-src 'self'; media-src 'none'` on sibling root routes and keep one footer link to `https://sharbh.dev/investors/#labs`.

---

## Risks and Mitigations

| Risk | Impact | Likelihood | Mitigation / Exit Trigger |
| :--- | :--- | :--- | :--- |
| **Stale line drift during concurrent pushes** | Implementer edits wrong code block in `routes.rs`. | High | Anchor edits by function/constant/string symbol and re-sync lines before editing. |
| **CSP regression on `/investors/*` or islands** | Pitch video fails or `worker-src 'none'` drops. | Medium | Keep `crates/srx-site/src/routes.rs:22-28` as reference; assert exact header strings in `verify.rs` tests. |
| **`OQ-2` command fails or runs slowly** | Broken `0.0.1` command erodes credibility. | Medium | Verify `cargo run -p srx -- demo --json` exit `0` before publishing; keep `<60s` claim limited to static receipt inspection. |
| **`pilots@sharbh.dev` unmonitored or spammed** | Lost pilot inquiries or scraper noise. | Medium | Gate above-the-fold link on `OQ-3` MX check; keep `SECURITY.md` backup and mailbox spam filtering. |
| **Solo-maintainer scope creep (`ADR-0020` `90/10`)** | Track 1 refactors stall urgent P0 fixes. | High | Merge Track 0 P0 PRs independently; require separate PRs for each Track 1 item. |

---

## Non-Functional Requirements

* **Security and Privacy:** Primary `.dev` pages and `gh-pages` mirrors serve `0 B JS / 0 B WASM`, set no cookies, and load zero external origins. Wrap `pilots@sharbh.dev` in `<!--email_off-->...<!--/email_off-->`. Disable Cloudflare Web Analytics JS beacon.
* **Footprint and Budgets:** Warn to `stderr` when compressed primary HTML exceeds `61_440 B` (`60 KiB`); fail above `153_600 B` (`150 KiB`). Keep existing per-repo total-byte caps (`srx-site`: `25 MiB` slim / `56 MiB` full; `sn-site`: `25 MiB`; `pn-site`: `12 MiB` / `32 MiB`) and WASM caps (`122_880 B` in `srx-site`/`pn-site`; `sn-site` per `OQ-1`).
* **Rollout and Rollback:** Ship independent Track 0 PRs in `shulni`, `prangri`, and `sharbh`. These repositories contain no database schemas. Roll back hosted artifacts by redeploying the previous signed commit.

---

## Additional Resources

* `crates/srx-xtask/src/validate.rs` (`check_trinity_nx_parity`)
* `crates/srx-site/src/routes.rs` (`GH_PAGES_CSP`, `WEBSITE_HEADERS_BASE`, `WEBSITE_HEADERS_ARCADE`)
* `crates/srx-site/src/theme.rs` (`BrandTokens` CSS emission)
* `crates/srx-site/src/verify.rs` (existing sanitizer and byte-cap constants)
* `crates/srx/src/main.rs` (`Demo` alias for `srx verify drill`)
* `brand/narrative.yaml`, `brand/tokens.toml`, `shulni/brand/tokens.toml`, `shulni/brand/themes/shulni.toml`
* `prangri/adr/0003-shulni-exclusive.md`
* [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md), [VOICE.md](../brand/VOICE.md), [DESIGN.md](../brand/DESIGN.md)
* [ADR-0009](../adr/0009-shulini.md), [ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md)

---

## Future Improvements

* **Pure-Rust `pages_deploy.rs` HTTP client:** Replace external `curl` calls with a pure-Rust TLS client in a follow-up wave.
* **Optional CDP WebSocket `Interop` smoke runner:** Revisit automated Chromium checks over `127.0.0.1` if manual pre-tag inspections miss repeated layout defects.
* **Post-`0C` `sharbh.shop` activation:** Activate commerce only after `Checkpoint 0C` ships signed binaries and [shop.md](./shop.md) gates close.

---

## Detailed Implementation Plan

Execute Track 0 first inside dedicated Git worktrees under `~/Knowledge/worktrees/` with SSH-signed DCO commits (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`). Do not pass `--no-verify` or `--no-gpg-sign`. Leave Track 1 items for separate follow-up pull requests.

### Track 0 — Minimal P0 Trust and Isolation Patch (Execute Now)

#### Track 0A — `SharbhDev/shulni` (`~/Knowledge/worktrees/shulni-p0`)

1. **`shulni/crates/sn-site/src/og.rs` (Modify)**
   * Replace hardcoded `"SRX-SN WASM STUDIO"` (`:189`) with plain-English `.sn` text from `brand/messaging.yaml` / `brand/narrative.yaml`.
   * Add missing 5x7 glyphs (`J, K, Q, Z, 5, 6, 7, 8, 9`).
   * Add ASCII transliteration (`·` -> `|`, `—` -> `-`) before rasterization and fail on unmapped characters or line overflow.
2. **`shulni/crates/sn-site/src/routes.rs` (Modify)**
   * Delete the trailing `\` at `:1273`.
   * Replace the four `eff-panel` `.sn` snippets (`:1265-1268`) with pre-captured snippets that pass `srx-sn check` with exit code `0`.
   * Remove `https://sharbh.dev` from root `img-src` and `media-src` (`:14-16`).
   * Replace `accelerometer=()` with `bluetooth=()` (`:15`) and add `COOP: same-origin` and `HSTS: max-age=31536000`.
   * Remove clickable `app.*`, `hub.*`, `market.*`, and `sharbh.shop` links (`:155-160, 287-297, 2816-2825`).
   * Remove embedded `srx` commands (`:1428`) and keep one footer link to `https://sharbh.dev/investors/#labs`.
   * Remove `Zone-1` terms from `/brand/#origin` (`:2784-2785`) and `(sn)` / `srx-sn` brand-layer text (`:1274`).
   * Add `<meta name="robots" content="noindex">` on duplicate `gh-pages` routes and `Allow: /` in `robots.txt`.
3. **`shulni/crates/sn-site/src/verify.rs` (Modify)**
   * Port missing checks from `srx-site/src/verify.rs`: `vbscript` URIs, `data` HTML URIs, `<base`, `<embed`, `srcdoc` attributes, inline event handlers, clickable-only `pre_ga` origin bans, `Zone-1` front-door denylist, `OQ-S3` brand prefixes, `<!--email_off-->` (`&#64;` entity check), and `61_440 B` soft warning to `stderr` / `153_600 B` hard fail.
   * Measure `OQ-1` WASM studio gzip size and keep `ISLAND_WASM_GZIP_HARD_CAP` inside `sn-site` (`204_800 B` until reduced).
4. **`shulni/crates/sn-site/src/ingest.rs` (Modify)**
   * Read color pairs for contrast checks from `shulni/brand/themes/shulni.toml` (not `shulni/brand/tokens.toml`).
5. **`shulni/README.md`, `shulni/brand/tokens.toml`, `shulni/brand/DESIGN.md`, `shulni/brand/ICONOGRAPHY.md`, `shulni/crates/sn-site/Cargo.toml` (Modify)**
   * Fix `unsafe__code` (`README.md:25`) and add the `LLVM-exception` clarification note (`README.md:179`).
   * Replace non-ASCII author symbol with `Sarvex Jatasra` (`README.md:9, 179, 197`, `brand/DESIGN.md:14`, `sn-site/Cargo.toml:12`).
   * Remove the 10 Sharbh pitch SVG references (`README.md:196-223`) and `Zone-1` front-door terms (`README.md:145, 154, 159, 165`).
   * Fix wing labels (`shulni/brand/tokens.toml:9`, `shulni/brand/DESIGN.md:25`, `shulni/brand/ICONOGRAPHY.md:9`) to `viewer-left: Shulni`.
   * Add the 4-row `0.0.1` Trust Strip and split `<60s` static receipt inspection from the `srx-sn emit-c11` source command.

#### Track 0B — `SharbhDev/prangri` (`~/Knowledge/worktrees/prangri-p0`)

1. **`prangri/crates/pn-site/src/core/og.rs` (Modify)**
   * Replace `"PURE-RUST 44-STATE GUI TOOLKIT"` (`:143`) and `"PN-SBC WASM STUDIO"` (`:156`) with `.sn` copy honoring `ADR-0003` and `OQ-S3`.
   * Add missing 5x7 glyphs (`J, K, Q, Z, 7, 9`), ASCII transliteration (`·` -> `|`, `—` -> `-`), and overflow checks.
2. **`prangri/crates/pn-site/src/core/edge.rs` and `prangri/crates/pn-site/src/core/verify.rs` (Modify)**
   * Remove `https://sharbh.dev` from root `img-src` and `media-src` (`edge.rs:17-24`); keep `COOP`/`HSTS` and expand `Permissions-Policy` to 8 features (`bluetooth=()`).
   * Port missing sanitizer checks (`vbscript` URIs, `data` HTML URIs, `<base`, `srcdoc` attributes, clickable-only `pre_ga` origin bans, `Zone-1` front-door denylist, `OQ-S3`, `<!--email_off-->` with `&#64;`, `61_440 B` soft warning to `stderr` / `153_600 B` hard fail).
   * Keep existing `SITE_TOTAL_HARD_CAP` (`12 MiB`) and `WEBSITE_TOTAL_HARD_CAP` (`32 MiB`) (`verify.rs:13-14`) explicit.
3. **`prangri/crates/pn-site/src/prangri/routes.rs`, `prangri/crates/pn-site/src/prangri/ingest.rs`, `prangri/crates/pn-site/src/prangri/theme.rs`, `prangri/crates/pn-site/Cargo.toml` (Modify)**
   * Remove clickable `app.*`, `hub.*`, `market.*`, and `sharbh.shop` links (`routes.rs:1065-1070, 1141-1143, 3405-3413`) and embedded `srx` commands (`:1945`).
   * Keep one footer link to `https://sharbh.dev/investors/#labs`.
   * Label gate summaries `"Pure-CPU Oracle Verified; Hardware G14 Planned"`.
   * Remove `Zone-1` terms from `/brand/#origin` (anchor by heading string, not `:3244`) and `pn`/`srx-gui` brand-layer copy.
   * Align `theme.rs:37` allowlist decision with `brand/DESIGN.md:70` and `brand/social/README.md:34` (`.jpg` OG asset, keeping `Register B` excluded).
   * Add `resolver = "3"` and full author `Sarvex Jatasra` to `prangri/crates/pn-site/Cargo.toml`.
4. **`prangri/README.md`, `prangri/design/gtm.md`, `prangri/brand/DESIGN.md` (Modify)**
   * Add the 4-row Trust Strip, `<60s` static receipt inspection vs. `pn-sbc` source command, and `"Pure-CPU Oracle Verified; Hardware G14 Planned"` (`README.md:18`).
   * Fix `srx-gui` (`:36, 38`), `Pratyangira` (`:297`), non-ASCII author symbol (`brand/DESIGN.md:3`), and `wave2/*`/`wave3/*` summary (`:255-274`).
   * Remove the 10 Sharbh pitch SVG references (`:346-361`).
   * Update `prangri/design/gtm.md:17` to cite all `10` Wave 3 `.sn` packages.

#### Track 0C — `SharbhDev/sharbh` (`~/Knowledge/worktrees/sharbh-p0`)

1. **Submodule pointer bumps (`shulni`, `prangri`) (Modify)**
   * Advance `shulni` and `prangri` pointers after Track 0A and 0B merge.
2. **`crates/srx-site/src/pages.rs`, `crates/srx-site/src/routes.rs`, `crates/srx-site/src/verify.rs`, `crates/srx-site/Cargo.toml` (Modify)**
   * Remove clickable `app.*`, `hub.*`, and `market.*` links (`pages.rs:20, 37`; `routes.rs:392-402, 641-647, 860-862`; gate on `brand/narrative.yaml` `maturity.stage`).
   * Preserve `GH_PAGES_CSP` and `WEBSITE_HEADERS_*` (`routes.rs:22-28`, `/investors/*` `media-src 'self'`, `worker-src 'none'`). Add `media-src 'none'` on default Tier-1 routes, add `COOP`/`HSTS` and 8-feature `Permissions-Policy` on Cloudflare `_headers`, and drop `Access-Control-Allow-Origin: *` from `/assets/pitch/media/*`.
   * Inside `build_gh_pages`, emit `robots.txt` with `Allow: /`, add `<meta name="robots" content="noindex">` on duplicate mirror routes, and set verified HTTP `200` canonicals.
   * Fix status labels by symbol/string: `v0.0.1 · Pre-GA` pill, `Interactive Games (4)` -> `6` (`:2344`), `38x floor target` (`:3039`) -> `4.1x target ratio` (unmeasured target wording), `Four Pillars Shipping on main` (`:3057`), `Cedar Gate` `Tier-3 caveat`, `T3 Code` parity (`:3404, 3506`), and `11 Trika families, 36 JSON themes` (`:3421`).
   * Add clickable-only `pre_ga` origin check across HTML and `llms.txt`, `Zone-1` front-door denylist, `&#64;` entity check, and `61_440 B` soft HTML gzip warning to `stderr` in `verify.rs`.
   * Add `resolver = "3"` to `crates/srx-site/Cargo.toml`.
3. **`crates/srx-docgen/src/check.rs` (Modify)**
   * Add code-fence-aware `Sarvex ☠` check scoped strictly to `PUBLIC_DOCS`, `brand/*.md`, and `TRADEMARKS.md` (exempt accepted ADRs and Zone-2 design docs). Do not add a repo-wide `Sharbh Trinity` rule.
4. **`README.md`, `brand/narrative.yaml`, `design/portal.md`, `design/gtm.md`, `design/voice.md`, `design/shop.md` (Modify)**
   * `README.md`: Fix `SHAHRB` -> `SHARBH` (`:5`), non-ASCII author symbol (`:509`), `Zone-1` front-door terms, `Sharbh (srx)`, `Ships Today` rows (`:345-347`), mixed `demo.gif` above fold, and inline 10-slide deck (`:145-184`). Add the 4-row Trust Strip, `<60s` static receipt vs. `srx demo --json` source command (`OQ-2`), and MX-gated `pilots@sharbh.dev` (`OQ-3`).
   * `brand/narrative.yaml`: Update `available_today_summary` (`44 crates`), `proof_pillars[].status`, and `wings[]` order; add `unspoofable` and `flagship` to `banned_hype_terms` (`next-gen` already present; scope `bloat` away from quoted baseline comparisons).
   * `design/portal.md`: Use `srx:sync:start:design_index_stats` markers (do not hardcode `760/10/25/289` or `776/10/26/300`), align route tables/CUJs with `pre_ga` (`Verify` -> `/#verify-locally`; removed `PARITY_HUB_LINKS` pages stay unlinked), and record dual-host two-tier CSP.
   * `design/gtm.md`: Fix author line (`:3`), keep `Activation`/`Expansion` (`:171-177`) marked `Unmeasured` at `0.0.1`, disable Cloudflare Web Analytics JS beacon, and trim `16-track` matrix references (`:129-151`) from the `0.0.1` funnel.
   * `design/voice.md`: Fix `pn-site` allowlist note (`:226-229`) and Python length-check wording (`:254-256`).
   * `design/shop.md`: Keep all 359 lines intact and add one 2-line `0.0.1` parked-status note.

### Track 1 — Deferred Structural Follow-Ups (Separate Post-P0 PRs)

* **`ShellMeta` refactor:** Retire `page_shell_compact` in `srx-site` and `.replace()` mutations in `sn-site` (`:592, 681, 684`) and `pn-site` (`:509-511, 515, 529-531`).
* **`srx-icons` IR mirroring:** Mirror all 4 `crates/srx-icons/src/*.rs` modules (or one generated bundle), remove inline `Lucide` SVGs (`shulni/crates/sn-site/src/theme.rs:761`), and update sibling `NOTICE` files.
* **Shared `og_card.rs` unification:** Extract one pixel format (RGB8 or RGBA) across all three site crates if in-place `og.rs` fixes drift.
* **`messaging.yaml` -> `narrative.yaml` migration:** Define an additive key-mapping schema, migrate `shulni` and `prangri` additively, then retire `messaging.yaml`.
* **Additive `build-manifest.json` keys and feeds:** Preserve `schema_version: 1`, add optional fields plus workflow updates (`.github/workflows/{pages,website}.yml`), `application/ld+json`, and 1200-character RFC 2822 RSS excerpts.
* **`srx-sn check` integration test:** Add an `sn-xtask` test invoking `srx-sn` via `--manifest-path` (zero `sn-site` -> `srx-sn` Cargo dep).
* **`cargo xtask site serve` (`crates/srx-xtask/src/site.rs` + `crates/srx-xtask/src/lib.rs`):** Zero-dependency `std::net::TcpListener` bound to `127.0.0.1`, static MIME map, canonical root-prefix and symlink rejection, `index.html`/`404.html` handling, non-zero exit on occupied port, and formal amendment of `design/portal.md#non-goals`.
* **Header and homepage layout redesign:** 3-track CSS grid header (`design/portal.md:256-261`), 5-band homepages, moving `FX` Morph Fidelity (`5-stop`, single-page preview) to `/showcase/`, and `Register A` avatar/OG kit exports.

### Verification Plan

* **Track 0A (`shulni`):** Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p sn-site`, `cargo xtask docs check`, and `sn-site` build + `check` for `website` and `gh-pages`.
* **Track 0B (`prangri`):** Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p pn-site`, `cargo xtask docs check`, and `pn-site` build + `check` for `website` and `gh-pages`.
* **Track 0C (`sharbh`):** Verify `OQ-2` (`cargo run -p srx -- demo --json` exit `0`) and `OQ-3` (MX check for `pilots@sharbh.dev`). Run `cargo fmt --all -- --check`, `cargo clippy -p srx-site -p srx-docgen -p srx-xtask --all-targets -- -D warnings`, `cargo test -p srx-site -p srx-docgen -p srx-xtask`, `cargo xtask docs check`, `cargo xtask validate`, and `srx-site` build + `check` for `website` and `gh-pages`.
* **Required Named Test Cases:**
  * `verify.rs`: clickable `https://app.sharbh.dev/` rejected in HTML and `llms.txt`; plain-text `(Planned)` on `/roadmap/` passes; `.sn` allowed on Prangri while `srx`/`sn`/`pn` brand prefixes fail; `&#64;` unguarded email fails while code-fence handles pass; `61_440 B` emits `stderr` warning without exit failure while `153_600 B` fails; `/investors/*` retains `media-src 'self'` and Tier-2 islands retain `worker-src 'none'`.
  * `og.rs`: `·` and `—` transliterate without error; unmapped non-ASCII character returns error; line overflow returns error; `"PURE-RUST"`, `"PN-SBC"`, and `"SRX-SN"` are rejected.
  * `tokens.rs` / theme check: overlay pair with `ΔE_OK < 0.12` fails; `ΔE_OK >= 0.12` passes.
  * `check_trinity_nx_parity`: matching copies pass; uninitialized submodule skips; drifted `nx.css`/`nx.rs` fails.
* **Concise Pre-Tag Browser Inspection Checklist:**
  * Serve built output locally on `127.0.0.1`.
  * Inspect `/` and the primary proof route at `390px` and `1440px` across `Light`, `Dark`, and `Colorblind-safe` modes.
  * Confirm zero horizontal overflow, WCAG AA contrast `>= 4.5:1`, no clipped OG glyphs, zero JS requests on Tier-1 routes, and working keyboard focus on `:has()` controls and mobile drawer.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults and separation of privilege ground Tier-1 `script-src 'none'`, `img-src 'self'`, and `pre_ga` origin isolation. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` supply-chain attestation grounds verifiable `0.0.1` containment receipt hashes on `sharbh.dev`. |

---

*Drafted with EGM*
