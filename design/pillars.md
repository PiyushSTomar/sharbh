# Sharbh Trika 0.0.1 Public Pillars

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`) *(plain ASCII per `brand/VOICE.md`; Git commits use `Sarvex ☠ Jatasra`)*
* **Version:** `0.0.1`
* **Status:** Proposed
* **Date:** 2026-12-25
* **Standard:** ASD-STE100 Issue 9
* **References:** [Web Platform](./portal.md) | [Go-to-Market](./gtm.md) | [Verbal Identity Kit](./voice.md) | [Narrative Playbook](./narrative.md) | [Brand Specification](./brand.md) | [Merchandise Store](./shop.md) | [Release Roadmap](./roadmap.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md)

---

## Overview

This document defines the `VERSION 0.0.1` upgrade for all public surfaces across `sharbh`, `shulni`, and `prangri`. It covers `sharbh.dev`, `shulni.dev`, `prangri.dev`, all three `README.md` files, the shared brand kit, and the zero-telemetry discovery funnel.

The design aligns four public pillars under one honest `0.0.1` boundary:

1. **First-60-second clarity and verifiable `0.0.1` proof:** Remove above-the-fold clutter so a cold engineer or CISO verifies a real `0.0.1` artifact in under 60 seconds.
2. **Visual craft and showcase polish:** Tighten typography, hierarchy, responsive pure-CSS layout, dark/light/CVD-safe contrast, and `Register A` artwork presentation.
3. **Trika parity and standalone-first narrative:** Close security-header, verifier, navigation, OG metadata, and `README.md` gaps across all three repositories without cross-repo Cargo dependencies.
4. **Honest `0.0.1` discovery funnel and shareable proof artifacts:** Provide zero-telemetry paths for technical evaluators, contributors, and pilot reviewers grounded strictly in `VERSION 0.0.1` source artifacts.

All deliverables remain at `VERSION 0.0.1`. Primary pages and `gh-pages` mirrors stay strict zero-JS (`script-src 'none'`). Zero third-party trackers, cookies, or mandatory accounts exist.

## The Problem

Read-only audits across `sharbh`, `shulni`, and `prangri` found six structural defects across current public surfaces:

1. **Live links to unshipped or auth-gated origins:** All three sites emit clickable links to `app.*`, `hub.*`, and `market.*` in header nav, mobile nav, footers, and `llms.txt` (`sharbh/crates/srx-site/src/routes.rs:395-401, 451-452, 855-864, 1954-1966`; `shulni/crates/sn-site/src/routes.rs:133-138, 155-160, 260-309, 2838-2869`; `prangri/crates/pn-site/src/prangri/routes.rs:1002-1007, 1066-1072, 1141-1145, 3405-3410`). `sharbh/crates/srx-site/src/pages.rs:19, 36` uses `https://app.sharbh.dev/editor` as both an inline link and the primary CTA button. Cold visitors hit dead hosts or auth walls despite the zero-account promise. *(Current output emits zero live `sharbh.shop` links.)*
2. **Split-brain `VERSION 0.0.1` honesty:** `sharbh/README.md:50-55` and `sharbh/brand/narrative.yaml:13-19` state that no packaged `v0.1.0` release exists. Other lines mark CLI commands, GPUI merge views, and `srx-web` SSR as `Ships Today` (`sharbh/README.md:179-181, 300-303, 323-336`). `sharbh/crates/srx-site/src/routes.rs:640, 1270, 1303, 3048-3053, 3442, 3497, 5552-5555` prints `v0.0.1 · 44 Crates`, unqualified `"100%" Fail-Closed Cedar Gate`, `"Four Pillars Shipping on main"`, and present-tense `T3 Code` / `Antigravity` parity. A desktop RAM ring gauge cites `38x floor target` instead of matching-surface math (`741 MiB` vs. `180 MiB` = `4.1x`). `sharbh/README.md:40-43` places a mixed `demo.gif` preview above the fold while the runnable command sits at line `328`. `prangri/README.md:18` labels `20/20 Live Gates Pass` without separating pure-CPU oracle crates from unbuilt physical hardware (`G14`).
3. **Broken standalone-first isolation:** `shulni/crates/sn-site/src/routes.rs:14-16` and `prangri/crates/pn-site/src/core/edge.rs:17-24` widen CSP on `/` and `/investors/*` to `img-src 'self' https://sharbh.dev; media-src https://sharbh.dev`. `shulni/README.md:196-223` and `prangri/README.md:334-361` hotlink 10 `raw.githubusercontent.com` SVG slides from `sharbh`. Both sibling homepages embed `srx` CLI commands (`sn-site/src/routes.rs:1244-1246`; `pn-site/src/prangri/routes.rs:1921-1923`). External origin requests violate `design/portal.md:72` and tie standalone portals to `sharbh.dev`.
4. **Live DOM, syntax, OG, indexing, and brand defects:**
   * `shulni/crates/sn-site/src/routes.rs:1273` emits a literal trailing `\` into the hero card DOM next to non-canonical `.sn` syntax (`:1265-1268`).
   * `prangri/crates/pn-site/src/core/og.rs:143, 156` bakes `"PURE-RUST"` (contradicts `prangri/adr/0003-shulni-exclusive.md`) and `"PN-SBC"` into generated PNGs. `shulni/crates/sn-site/src/og.rs:189` bakes `"SRX-SN"` into generated PNGs. Both glyph tables omit uppercase/digit characters (`J, K, Q, Z, 7, 9`, plus `5, 6, 8` in `sn-site`).
   * `sharbh/crates/srx-site/src/routes.rs:321-328, 370-377, 483-487` omits `Disallow: /` and `<meta name="robots" content="noindex">` on `gh-pages`, so search indexing splits across two origins.
   * Public pages and `README.md` files leak Zone-1 mythic terms (`Sharabheshwara`, `Mundamala`, `Shulini`, `Pratyangira`, `Ugra-Shulini`, `Dakshinacara`, `Maha-Pratyangira`, `Vamacara / Aghora`), invert left/right wing coordinates, emit `srx`/`sn`/`pn` brand-layer prefixes, and include `☠` in external author lines (against `brand/VOICE.md`).
   * Copy defects break `ASD-STE100 Issue 9` (`SHAHRB` alt-text typo, `unsafe__code` badge typo, `-ing` verbs, long sentences, and hype adjectives).
5. **Above-the-fold clutter and buried conversion paths:** Global headers pack 7–8 links, 10 hidden `<input>` radios, a 6-stop `FX` Morph Fidelity popover, theme switches, `CVD`, GitHub icon, and mobile drawer. `sharbh.dev` stacks 13 vertical bands (`routes.rs:2772-3100`), and all three READMEs place Register B raster stacks and duplicated 10-slide pitch decks above runnable proof. `pilots@sharbh.dev` hides on `/benchmarks/`, while `Investors` and unlaunched `Market` take top-nav slots. Zero telemetry also blocks client-side funnel tracking, yet `sharbh/design/gtm.md:190` lists unmeasurable `Activation`/`Expansion` KPIs.
6. **Security-header drift, loader ambiguity, and gate limits:** Approximately `20,300` lines of site code sit duplicated across three repositories with drifted `COOP`, `HSTS`, `Permissions-Policy`, sanitizer checks, `build-manifest.json` keys, `tokens.css` rules, and WASM caps (`120 KiB` vs. `200 KiB`). Opt-in islands and `/contain/replay/` emit `boot.js` and `assets/replay/verify.js` shims under detached `! Content-Security-Policy` headers, which contradicts unqualified `"zero JS"` copy. Pure-Rust string scanners cannot execute CSS cascades, `:has()` states, or multi-viewport overflow checks.

## Goals

* **Sub-60-second `0.0.1` proof:** Place a 1-sentence plain-English headline, a 4-row `0.0.1` Trust Strip (`Apache-2.0`, zero analytics/cookies/accounts plus exact island scope, `Runs Today at 0.0.1`, `Roadmap / Unbuilt`), and one copy-pasteable verification command above the fold on all three `README.md` files and homepages.
* **Honest `0.0.1` status taxonomy:** Enforce three status labels across all three repositories: `Docs & Specs Today`, `Source-Build Experimental (0.0.1)`, and `Target v0.1.0+`. Replace `v0.0.1 · 44 Crates` with `v0.0.1 · Pre-GA`. Use matching-surface RAM math (`4.1x` target ratio: `741 MiB` Electron idle vs. `180 MiB` desktop PSS target), or omit ratios where surfaces differ.
* **Zero live staged origins:** Remove all clickable `app.*`, `hub.*`, `market.*`, and `sharbh.shop` links at `0.0.1` behind a single `release_stage == pre_ga` gate, enforced across emitted HTML and `llms.txt` by `verify.rs` in all three crates.
* **Strict standalone-first CSP isolation:** Restore `img-src 'self'; media-src 'none'` on `/` for `shulni.dev` and `prangri.dev`. Replace inline 10-slide Sharbh pitch blocks and sibling `srx` snippets with one plain HTTPS link to `https://sharbh.dev/investors/#labs`. Move `Investors` to footers.
* **Transparent two-tier CSP contract:** State explicitly that primary pages, docs pages, and `gh-pages` mirrors run `0 B JS / 0 B WASM` under `script-src 'none'`. State that opt-in island routes emit build-generated `boot.js` and `assets/replay/verify.js` shims under SHA-256 SRI and route-scoped CSP (`'wasm-unsafe-eval'` or `script-src 'self'`). Target `ISLAND_WASM_GZIP_HARD_CAP = 120 KiB` across all three sites (allow a documented compiler-WASM exception on `sn-site` only if a built island exceeds `120 KiB`).
* **Unified security, indexing, and verification baseline:** Mirror a zero-dependency `trinity-site-contract.yaml` verified by SHA-256 across all three repositories. Match `COOP: same-origin`, `HSTS: max-age=31536000`, 8-feature `Permissions-Policy`, sanitizer checks, `gh-pages` `Disallow: /` + `noindex`, `build-manifest.json` core keys, `application/ld+json` `SoftwareSourceCode`, and RFC 2822 `rss.xml`.
* **Clean visual craft and brand consistency:** Trim global headers to 5–6 evaluator links, move `FX` Morph Fidelity out of headers to `/showcase/`, and cap homepages to 5 bands. Mirror first-party `srx-icons` (`Apache-2.0`) IR across `sn-site` and `pn-site`. Standardize `Sharbh Trika` as the public group label, ASCII `Sarvex Jatasra` as the public author line, `viewer-left: Shulni`, `center: Sharbh`, `viewer-right: Prangri`, zero Zone-1 leaks, and zero `srx`/`sn`/`pn` brand-layer prefixes (`.sn` stays visible for Prangri per `ADR-0003`).
* **Defect-free hero, OG, and Brand Studio surfaces:** Remove the `sn-site:1273` stray `\`, validate every displayed `.sn` snippet through `srx-sn check`, complete 5x7 OG glyph tables, generate OG text from `brand/VOICE.md` and `brand/narrative.yaml`, align Brand Studio counts to `brand/tokens.toml`, and export minimal `Register A` OG/avatar kits for `shulni` and `prangri`.
* **Zero-telemetry 3-lane funnel:** Expose three calm persona links under every hero CTA (`Technical Evaluator`, `Contributor`, and `CISO / Pilot` with `<!--email_off-->pilots@sharbh.dev<!--/email_off-->` `mailto:` and structured GitHub Issue Form). Measure aggregate demand through zero-PII edge counts, voluntary proof hashes, and CI `build-manifest.json` health.
* **Realistic pure-Rust gates plus manual smoke checks:** Automate static HTML/DOM/ARIA/`id`-`for`, CSP/SRI, link, OG glyph/bounds, and `brand/tokens.toml` WCAG + Machado `ΔE_OK >= 0.12` checks in pure Rust. Record real-browser `390px`/`768px`/`1440px` dark/light/CVD checks through a manual pre-tag checklist (or optional out-of-repo browser `Interop`).

## Non-Goals

* Tagging, claiming, or preparing a `v0.1.0` launch wave or packaged `v0.1.0` binaries.
* Provisioning DNS, TLS, storefronts, or live checkout links for `sharbh.shop` at `VERSION 0.0.1`.
* Allowing first-party JavaScript on primary landing pages, docs pages, or `gh-pages` mirrors (interactive compute stays strictly on scoped opt-in island routes).
* Adding third-party telemetry, analytics beacons, cookies, or mandatory accounts.
* Building a custom pure-Rust headless browser or CSS-layout engine inside `verify.rs`.
* Merging `sharbh`, `shulni`, and `prangri` into one Cargo workspace or adding Track A -> Track B dependencies (`ADR-0009`).
* Expanding the 18-game arcade set or exporting the 22 deferred-channel `Register B (pending Register A export)` social rasters at `0.0.1`.

## Open Questions

* **OQ-1 (`sn-site` WASM studio gzip size):** Does the built `shulni` WASM studio island fit inside `120 KiB` gzip, or does Wave 1A record a measured compiler-WASM exception in `trinity-site-contract.yaml`?
* **OQ-2 (Verified `0.0.1` experimental command matrix):** Which exact `srx` subcommands (`doctor`, `scan`, `init`, `wrap`, `demo --json`, `audit roi`, `blob`, `sessions`) compile and exit cleanly from source today for the `Source-Build Experimental (0.0.1)` table?

*(Resolved: `design/pillars.md` is the canonical destination path, registered in `design/README.md`.)*

## Critical User Journeys (CUJs)

### CUJ 1: Cold Staff Engineer Verifies a Real `0.0.1` Artifact in Under 60 Seconds

* **Given:** A staff engineer with no prior knowledge of Sharbh visits `https://sharbh.dev/`, `https://shulni.dev/`, `https://prangri.dev/`, or any pillar `README.md` with JavaScript disabled.
* **When:** The visitor reads the first viewport and copies the single displayed `0.0.1` verification command (or opens the static proof receipt).
* **Then:** Within 60 seconds, the visitor states what the pillar does in plain English, distinguishes `Docs & Specs Today` / `Source-Build Experimental (0.0.1)` from `Target v0.1.0+`, sees zero dead `app.*`/`hub.*`/`market.*` links, and runs one real `0.0.1` check (`srx demo --json` or equivalent verified source command, `srx-sn emit-c11`, or `pn-sbc` deterministic `FNV-1a` oracle output) without Docker, accounts, or cookies.

### CUJ 2: Enterprise CISO Audits Two-Tier CSP, Zero Telemetry, and Initiates a Pilot

* **Given:** A security reviewer inspects response headers, page source, and `brand/VOICE.md` claims on `sharbh.dev`, `shulni.dev`, and `prangri.dev`.
* **When:** The reviewer checks `/` headers, visits an opt-in studio or `/contain/replay/`, and selects the `CISO / Pilot` lane beneath the hero.
* **Then:** Primary and `gh-pages` routes serve `0 B JS / 0 B WASM`, `script-src 'none'`, `img-src 'self'`, `media-src 'none'`, `COOP: same-origin`, `HSTS`, and 8-feature `Permissions-Policy`. Opt-in routes state exact `boot.js`/`verify.js` shim scope with SHA-256 SRI. The reviewer opens a 15-minute offline proof checklist plus a `mailto:pilots@sharbh.dev` template or structured GitHub Issue Form that accepts an optional proof SHA-256 hash.

### CUJ 3: First-Time Visitor Shares a Pillar Link Across Social or Chat Apps

* **Given:** A developer posts `https://sharbh.dev/`, `https://shulni.dev/`, `https://prangri.dev/`, or a `gh-pages` mirror URL into chat or a social feed.
* **When:** The unfurler fetches `<meta>` tags, `og:image`, and `<link rel="canonical">`.
* **Then:** The preview renders a crisp `Register A` `1200x630` PNG with zero missing glyphs, zero `"PURE-RUST"` contradiction on Prangri (`.sn` stays explicit per `ADR-0003`), zero `SRX-SN`/`PN-SBC` prefixes, plain ASCII `Sarvex Jatasra` author metadata, and canonical URLs pointing strictly to `https://<pillar>.dev/`. `gh-pages` mirrors return `Disallow: /` and `noindex`.

### CUJ 4: Maintainer Validates Cross-Repo Contract Parity Before Signed Commit

* **Given:** A maintainer edits site templates, brand tokens, or docs in a dedicated worktree for `shulni`, `prangri`, or `sharbh`.
* **When:** The maintainer runs `cargo xtask docs check`, `cargo xtask validate`, and the repo's `site check` command.
* **Then:** Pure-Rust checks verify identical `trinity-site-contract.yaml` SHA-256, `pre_ga` origin bans, `ZONE1_BANNED` and `brand/narrative.yaml` denylists, `OQ-S3` prefixes, `srx-sn check` on `shulni.dev` hero snippets, OG bounds and glyph coverage, DOM `id`/`for`/ARIA invariants, `brand/tokens.toml` contrast and Machado `ΔE_OK >= 0.12`, and `build-manifest.json` core keys with zero Node, Python, or shell scripts. Before tagging, the maintainer logs the manual `390px`/`768px`/`1440px` dark/light/CVD browser smoke check.

## Technical Plan (Architecture)

This architecture keeps `sharbh`, `shulni`, and `prangri` as independent Cargo workspaces with zero cross-repo build dependencies (`ADR-0009`). Parity relies on hash-verified mirrored contract files, typed shell rendering, and shared pure-Rust validation rules.

### 1. Cross-Repo Contract & Data Flow

```mermaid
flowchart LR
    Contract["trinity-site-contract.yaml (mirrored + SHA-256)"]
    Brand["Per-repo brand/ (VOICE.md, narrative.yaml, tokens.toml, icons)"]
    Nx["Mirrored nx.css + nx.rs + og_card.rs"]
    SrxSite["srx-site (sharbh.dev + gh-pages)"]
    SnSite["sn-site (shulni.dev + gh-pages)"]
    PnSite["pn-site (prangri.dev + gh-pages)"]
    Xtask["cargo xtask validate (parity + hygiene)"]
    Manual["Manual 390/768/1440px dark/light/CVD smoke"]

    Contract --> SrxSite
    Contract --> SnSite
    Contract --> PnSite
    Brand --> SrxSite
    Brand --> SnSite
    Brand --> PnSite
    Nx --> SrxSite
    Nx --> SnSite
    Nx --> PnSite
    Contract --> Xtask
    Nx --> Xtask
    SrxSite --> Manual
    SnSite --> Manual
    PnSite --> Manual
```

* **`trinity-site-contract.yaml` (new, mirrored across all 3 repos):** Extend `check_trinity_nx_parity` (`crates/srx-xtask/src/validate.rs:1645-1686`) into `check_trinity_contract_parity` so `cargo xtask validate` compares byte equality and emits `contract_sha256` inside each `build-manifest.json`. Skip uninitialized submodules cleanly, matching current behavior.
* **Narrative SSOT reconciliation:** `sharbh` currently uses `brand/narrative.yaml` (`schema_version: 1`); `shulni` and `prangri` hold `brand/messaging.yaml` with divergent shapes (flat keys plus `trinity:` in `shulni`; `trinity:` only in `prangri`). Standardize all three repositories on `brand/narrative.yaml` (`schema_version: 1`) containing `positioning`, `maturity`, `cta`, `proof_pillars`, `trinity`, and `lint_rules`, and retire `messaging.yaml` after migrating its keys so each repository keeps one narrative file.

Proposed `trinity-site-contract.yaml` schema (illustrative YAML, zero secrets or live endpoints):

```yaml
schema_version: 1
group_label: "Sharbh Trika"
wing_order:
  viewer_left: "Shulni"
  center: "Sharbh"
  viewer_right: "Prangri"
release_stage: "pre_ga"
public_author_ascii: "Sarvex Jatasra"
status_labels:
  docs: "Docs & Specs Today"
  experimental: "Source-Build Experimental (0.0.1)"
  target: "Target v0.1.0+"
header:
  nav_min: 5
  nav_max: 6
  status_pill: "v0.0.1 · Pre-GA"
  investors_location: "footer"
  morph_fx_location: "/showcase/"
csp:
  coop: "same-origin"
  hsts: "max-age=31536000"
  permissions_policy: "camera=(), microphone=(), geolocation=(), payment=(), usb=(), bluetooth=(), gyroscope=(), magnetometer=()"
  primary_img_src: "'self'"
  primary_media_src: "'none'"
  primary_script_src: "'none'"
budgets:
  html_soft_gzip_bytes: 61440
  html_hard_gzip_bytes: 153600
  island_wasm_gzip_target_bytes: 122880
  total_site_hard_bytes: 26214400
forbidden_pre_ga_prefixes:
  - "https://app."
  - "https://hub."
  - "https://market."
  - "https://sharbh.shop"
```

### 2. Release-Stage Gate & Honest `0.0.1` Status Model

* **Single `release_stage == pre_ga` gate:** Drive CTA targets, header pill (`v0.0.1 · Pre-GA`), and origin rendering from `trinity-site-contract.yaml`. At `pre_ga`:
  * Emit zero clickable anchors to `app.*`, `hub.*`, `market.*`, or `sharbh.shop` across HTML, mobile drawers, footers, `/editor/`, and `llms.txt`. List planned origins solely as plain text `(Planned)` on `/roadmap/`.
  * Label every capability card, README row, and CLI example with exactly one status enum: `Docs & Specs Today`, `Source-Build Experimental (0.0.1)`, or `Target v0.1.0+`.
  * Remove the mismatched `38x floor target` desktop RAM gauge on `sharbh.dev`; show `4.1x` (`741 MiB` Electron idle vs. `180 MiB` desktop PSS target) or omit ratio text where surfaces differ.
  * Label `prangri`'s gate summary strictly as `"Pure-CPU Oracle Verified; Hardware G14 Planned"` until physical Pi Zero 2 W hardware passes.
* **Canonical `gh-pages` mirror posture:** Match `shulni` and `prangri` inside `sharbh/crates/srx-site/src/routes.rs`. On `SiteTarget::GhPages`, emit `robots.txt` with `Disallow: /`, `<meta name="robots" content="noindex">`, and `<link rel="canonical" href="https://<pillar>.dev/...">`.

### 3. Unified Two-Tier Security Header & Verifier Baseline

* **Tier 1 (Primary pages, docs pages, and all `gh-pages` mirrors):**
  * `Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'none'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'`
  * Shared transport headers across all three sites: `Cross-Origin-Opener-Policy: same-origin`, `Strict-Transport-Security: max-age=31536000`, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, and the 8-feature `Permissions-Policy`.
  * Remove `https://sharbh.dev` from `img-src` and `media-src` on `/` for `shulni.dev` and `prangri.dev`. Keep `Access-Control-Allow-Origin: *` strictly scoped to `sharbh.dev/assets/pitch/media/*` for direct `/investors/#labs` playback (no cross-origin sibling embeds).
* **Tier 2 (Opt-in WASM islands and `/contain/replay/`):**
  * Document build-emitted `boot.js` and `assets/replay/verify.js` shims explicitly in `/security/` and the Trust Strip.
  * Require `! Content-Security-Policy` header detachment with `style-src 'self'`, `img-src 'self'` (plus `blob:` only on `/contain/replay/`), `base-uri 'none'`, `form-action 'none'`, `object-src 'none'`, duplicate-header rejection, and SHA-256 SRI across all three `verify.rs` suites.
  * Target `122_880 B` (`120 KiB`) gzip for WASM islands across all three sites; allow a `contract`-recorded exception on `sn-site` only if `OQ-1` measures above `120 KiB`.
* **Unified `verify.rs` check matrix:** Bring `sn-site/src/verify.rs` and `pn-site/src/core/verify.rs` up to parity with `srx-site/src/verify.rs` plus new contract assertions:
  * Sanitizer checks: `vbscript:`, `data:text/html`, `<base`, `<embed`, `srcdoc=`, inline `on*=` handlers, `verify_emitted_svg`, `check_css_urls`, `srcset=`, and `<!--email_off-->` around raw `@` email addresses (excluding bare handles inside code fences).
  * Honesty and brand checks: `forbidden_pre_ga_prefixes` across HTML and `llms.txt`, `ZONE1_BANNED` plus `brand/narrative.yaml` `banned_hype_terms` and `banned_stale_claims` across every emitted route, `OQ-S3` brand-layer prefixes (`srx`/`sn`/`pn`, allowing `.sn` for Prangri), banned `` `prx` `` and `` `pg` ``, and public `Sarvex ☠` scan.
  * Accessibility and weight checks: `id`/`for` label graph, heading order, landmark uniqueness, soft `60 KiB` gzip warning, hard `150 KiB` gzip failure, and identical CLI hardening (`O_NOFOLLOW | O_NONBLOCK`, inode checks, byte caps, BiDi rejection, and fail-closed `--arcade-dir`/`--island-dir` on `gh-pages`).
  * Replace external `curl` calls inside `pages_deploy.rs` only as a separate later cleanup if required; freeze new custom features inside the triplicated `pages_deploy.rs` files during `0.0.1`.

### 4. Typed `ShellMeta`, 3-Track Header, and 5-Band Homepage

* **Single shell path:** Retire `page_shell_compact` divergence in `srx-site` so every page keeps footer, status pill, `og:type`, and reading progress consistent. Replace raw `.replace()` footer and `og:image` mutations in `sn-site/src/routes.rs` and `pn-site/src/prangri/routes.rs` with typed `ShellMeta`.
* **Symmetric header (3-track CSS grid):** Align `tokens.css` / `base.css` with `design/portal.md:174` (`display: grid`, brand | 5–6 links | compact utilities).
  * `sharbh.dev`: `Contain | Docs | Tools | Verify | Learn`
  * `shulni.dev`: `Waves | Reference | Gates | Docs | Learn`
  * `prangri.dev`: `Proofs | Crates | Docs | Play | Brand`
  * Move `Investors` to footers. Move the 6-stop `FX` Morph Fidelity (`F0`–`F4`) popover slider out of global headers to `/showcase/`. Keep `Light / Auto / Dark`, `Colorblind-safe` (expanded label inside mobile drawer), status pill `v0.0.1 · Pre-GA`, and GitHub link compact.
* **5-band homepage layout (all three pillars):**
  1. **Band 1 — Hero & 60-Second Proof:** 1-sentence headline, 4-row `0.0.1` Trust Strip, one copy-pasteable `0.0.1` verification command, and 3 calm persona chips (`Technical Evaluator`, `Contributor`, `CISO / Pilot`).
  2. **Band 2 — Problem / Delta Table:** Verified baseline vs. `0.0.1` proof / `Target v0.1.0+` budget.
  3. **Band 3 — Architecture / Pipeline Diagram:** Clean inline SVG (`Register A`, zero cross-origin assets).
  4. **Band 4 — Honest `0.0.1` Status & Verify Locally:** Exact `Docs & Specs Today`, `Source-Build Experimental (0.0.1)`, and `Target v0.1.0+` split plus receipt/studio link.
  5. **Band 5 — Standalone-First Trika Footer:** Host pillar summary, 2-line sibling HTTPS strip (`viewer-left: Shulni`, `center: Sharbh`, `viewer-right: Prangri`), and one link to `https://sharbh.dev/investors/#labs`.
* **Uniform CSS tokens & control IDs:** Standardize `color-scheme: light dark`, `--trika-r-*` corner tokens, and `#theme-light` / `#theme-auto` / `#theme-dark` / `#cvd-safe` control IDs across all three sites. Collapse `sharbh` `PARITY_HUB_LINKS` from 17 pages to `/docs/`, `/matrix/`, and `/roadmap/`.

### 5. Generated CSS Themes, `srx-icons` IR, and Deterministic OG Cards

* **Generated `tokens.css` theme blocks:** Emit dark, light, and `:has()` override CSS directly from `brand/themes/*.toml` during site generation instead of maintaining hand-edited duplicates across `2,379` lines in `srx-site/assets/tokens.css`.
* **Mirrored first-party `srx-icons` IR:** Copy the compact `Apache-2.0` icon IR table into `sn-site` and `pn-site` and drop vendored inline `Lucide` (`ISC`) SVGs per `sharbh/brand/ICONOGRAPHY.md`. Track byte parity inside `check_trinity_contract_parity`.
* **Shared pure-Rust `og_card.rs` (`1200x630` PNG):** Mirror one pure-Rust renderer across all three site crates:
  * Read card title, subtitle, and badge text strictly from `brand/VOICE.md` and `brand/narrative.yaml` (zero hardcoded `"PURE-RUST"`, `"PN-SBC"`, or `"SRX-SN"` strings).
  * Complete the 5x7 ASCII glyph table (`A–Z`, `0–9`, punctuation including `J, K, Q, Z, 5, 6, 7, 8, 9`) and fail build on any unmapped character or line overflow.
  * Run `ADR-0003`, `OQ-S3`, `ZONE1_BANNED`, and plain-ASCII author checks before PNG encoding.
  * Export minimal `Register A` OG/avatar PNGs for `shulni` and `prangri` while archiving the 22 unused `Register B (pending Register A export)` rasters.

### 6. Proof Integrity, Metadata Schemas, and Pure-Rust Gate Split

* **Build-time `.sn` validation (`shulni.dev`):** Validate the hero snippet in `shulni/crates/sn-site/src/routes.rs:1265-1268` through `srx-sn check` inside the site build/test path so displayed syntax always matches accepted compiler grammar. Remove the trailing `\` at `:1273`.
* **Unified `build-manifest.json` core keys:** All three generators emit `schema_version`, `pillar`, `version` (`"0.0.1"`), `release_stage` (`"pre_ga"`), `contract_sha256`, `git_sha`, `security_header_mode`, `route_count`, `primary_js_bytes` (`0`), `island_wasm_max_gzip_bytes`, and `gates_passed`. Add pillar-specific keys (`g13_cvd_passed` for `prangri`) strictly under an optional `extra` object.
* **SEO & feed parity:** Emit `application/ld+json` (`SoftwareSourceCode` with `version: "0.0.1"`, `license: "https://www.apache.org/licenses/LICENSE-2.0"`, plain ASCII author `Sarvex Jatasra`) and RFC 2822 `<pubDate>` with 1200-char RSS excerpts on all three sites.
* **Two-tier verification boundary:**
  * *Automated pure-Rust CI:* HTML/DOM/ARIA/`id`-`for`, CSP/SRI, `build-manifest.json`, `trinity-site-contract.yaml` SHA-256, OG glyph/bounds, `brand/tokens.toml` WCAG contrast + Machado `ΔE_OK >= 0.12` status/overlay pairs, `Sarvex ☠` / `python3 -m http.server` / stale-count checks inside `srx-docgen`/`sn-xtask`/`pn-xtask` (skipping code fences).
  * *Local preview & manual smoke:* Add `cargo xtask site serve` (`127.0.0.1` loopback HTTP preview in pure Rust, replacing `python3 -m http.server` in `design/portal.md:106-107`). Log manual `390px`/`768px`/`1440px` dark/light/CVD checks before tags.

### 7. Zero-Telemetry Three-Lane Funnel & Proof Artifacts

* **Source-verified shareable proof card per pillar:**
  * **Sharbh:** `srx demo --json` containment receipt (or exact verified command from `OQ-2`) with `v0.0.1 · Source-Verified` Register A card.
  * **Shulni:** `srx-sn emit-c11` + tracked `abi/*.h` diff receipt paired with the `srx-sn check`-verified snippet.
  * **Prangri:** `pn-sbc` deterministic `FNV-1a` framebuffer PNG + `G13` 44-state CVD swatch sheet labeled `"Pure-CPU Oracle Verified; Hardware G14 Planned"`.
* **Three conversion lanes under every hero CTA:**
  1. `Technical Evaluator` -> `#verify-locally` copy-paste `0.0.1` command.
  2. `Contributor` -> `CONTRIBUTING.md` + `good first issue` template (DCO-only).
  3. `CISO / Pilot` -> 15-minute offline proof checklist + `<!--email_off-->pilots@sharbh.dev<!--/email_off-->` `mailto:` template + structured GitHub Issue Form with optional proof SHA-256 hash.
* **Privacy-safe measurement (`design/gtm.md`):** Replace client-side `Activation`/`Expansion` KPIs with aggregate zero-PII Cloudflare edge route counts, voluntary `mailto:` / Issue Form proof hashes, GitHub release/clone counts, and CI `build-manifest.json` health. Trim `design/shop.md` to a 15-line stub linking free `brand/print/` SVGs until Checkpoint `0C`.

## Alternatives Considered

### Alternative 1: Single-Pillar Scope (Websites Only or Brand Only)
* **Pros:** Smaller diff set and faster execution inside one repository or asset tree.
* **Cons:** Leaves cross-pillar contradictions unfixed, including OG card prefix leaks, cross-origin CSP media embeds, and README-vs-site status drift.
* **Reason for Rejection:** Rejected by author: evaluate and align all four public pillars (`<60s` proof, visual craft, Trika parity, and `0.0.1` funnel) together so cross-pillar defects surface and resolve in one pass.

### Alternative 2: Split Into a `0.0.1` Proof Wave Plus a `v0.1.0`-Tagged Launch Wave
* **Pros:** Separates immediate static hygiene from future installer download flows.
* **Cons:** Introduces premature `v0.1.0` launch copy, tags, and roadmap expectations before signed ADE binaries exist.
* **Reason for Rejection:** Rejected by author: keep all deliverables, proof artifacts, and conversion paths strictly at `VERSION 0.0.1` with zero `v0.1.0` tag or launch wave.

### Alternative 3: Relax Primary-Page CSP to Allow First-Party JS on Landing Pages
* **Pros:** Permits interactive theme menus, scroll effects, and client-side proof widgets directly on `/`.
* **Cons:** Breaks the `0 B JS` primary-page security posture, weakens auditability for CISOs with JS disabled, and blurs the boundary between static docs and WASM compute.
* **Reason for Rejection:** Rejected by author: enforce strict `script-src 'none'` on primary pages and `gh-pages` mirrors; confine interactive compute to pure CSS and explicitly scoped, SRI-pinned Rust/WASM islands.

### Alternative 4: Additive Visual Polish Without Above-the-Fold Pruning
* **Pros:** Retains every existing badge, nav link, pitch deck slide, and diagnostic control in the first viewport.
* **Cons:** Increases visual noise, keeps runnable `0.0.1` commands buried below line `300`, and lengthens time-to-proof past 60 seconds.
* **Reason for Rejection:** Rejected by author: prune above-the-fold clutter aggressively so a cold engineer or CISO verifies a real `0.0.1` artifact in under 60 seconds.

### Alternative 5: Custom Pure-Rust Headless Browser and Layout Engine in `verify.rs`
* **Pros:** Attempts automated multi-viewport layout and CSS-cascade testing with zero external browser tools.
* **Cons:** String scanning cannot evaluate CSS cascades, `:has()`, `color-mix()`, `rgba()` compositing, or `390px`/`768px`/`1440px` horizontal overflow. Building a real browser engine exceeds `0.0.1` scope by orders of magnitude.
* **Reason for Rejection:** Rejected during brainstorm: split checks into pure-Rust static DOM/ARIA/CSP/OG/`brand/tokens.toml` `ΔE_OK >= 0.12` gates plus a manual pre-tag multi-viewport browser smoke checklist (optional out-of-repo browser `Interop`).

### Alternative 6: Shared Cargo Path Dependency Across `sharbh`, `shulni`, and `prangri`
* **Pros:** Eliminates mirrored copies of `nx.css`, `nx.rs`, `srx-icons` IR, and `og_card.rs`.
* **Cons:** Breaks standalone-first repository builds, fails when submodules are uninitialized, and violates Track A / Track B separation (`ADR-0009`).
* **Reason for Rejection:** Rejected during brainstorm: mirror zero-dependency files (`trinity-site-contract.yaml`, `nx.css`, `nx.rs`, `srx-icons` IR, `og_card.rs`) verified by SHA-256 inside `cargo xtask validate`.

### Alternative 7: Identical 8-Link Headers and 13-Section Templates Across All Three Sites
* **Pros:** Maximizes structural sameness across `sharbh.dev`, `shulni.dev`, and `prangri.dev`.
* **Cons:** An ADE runtime, a systems language compiler, and a UI toolkit answer different cold-reader questions. Long uniform pages bury each pillar's distinct `0.0.1` proof.
* **Reason for Rejection:** Rejected during brainstorm: share security, token, contract, and honesty baselines while pruning each homepage to 5 pillar-specific bands and 5–6 pillar-specific nav items.

### Alternative 8: Embed Sharbh Pitch Video and 10 SVGs on Sibling READMEs and Homepages
* **Pros:** Exposes investor materials directly on `shulni.dev` and `prangri.dev`.
* **Cons:** Forces `img-src 'self' https://sharbh.dev; media-src https://sharbh.dev` on sibling root CSP headers, hotlinks cross-origin GitHub raw assets, couples Act-2 uptime to `sharbh.dev`, and pushes runnable `0.0.1` proof below the fold.
* **Reason for Rejection:** Rejected during brainstorm: restore `img-src 'self'; media-src 'none'` on `/` for sibling sites and keep one footer HTTPS link to `https://sharbh.dev/investors/#labs`.

### Alternative 9: Keep Vendored Inline `Lucide` (`ISC`) SVGs in `sn-site` and `pn-site`
* **Pros:** Avoids mirroring the `srx-icons` IR table into the two sibling site crates.
* **Cons:** Sustains license-attribution split (`ISC` vs. `Apache-2.0`) and contradicts `sharbh/brand/ICONOGRAPHY.md` §4 (`Supersede` `Lucide`).
* **Reason for Rejection:** Superseded by Step 3 Decision 6: mirror first-party `srx-icons` (`Apache-2.0`) IR across all three site crates.

## Non-Functional Requirements

* **Security & Privacy:**
  * Zero cookies, zero trackers, zero third-party origins, and zero mandatory accounts across all three sites.
  * Strict Tier-1 CSP (`script-src 'none'`, `img-src 'self'`, `media-src 'none'`) on primary pages and `gh-pages` mirrors; Tier-2 island routes require detached `! Content-Security-Policy` headers and SHA-256 SRI.
  * Fail-closed CLI hardening (`O_NOFOLLOW | O_NONBLOCK`, inode checks, byte caps, BiDi rejection) across `srx-site`, `sn-site`, and `pn-site`.
  * Raw email addresses (`pilots@sharbh.dev`) wrapped in `<!--email_off-->...<!--/email_off-->`; zero secrets or live `sharbh.shop` DNS/TLS records.
* **Performance & Footprint:**
  * Primary HTML pages target `<= 60 KiB` gzip (soft CI warning) and fail hard above `150 KiB` gzip.
  * Opt-in WASM islands target `<= 120 KiB` gzip across all three sites (pending `OQ-1` measurement for `shulni`).
  * Total built site ceiling `<= 25 MiB` per pillar (`26,214,400` bytes).
  * `0 B JS / 0 B WASM` downloaded on every primary and `gh-pages` page load.
* **Rollout & Rollback:**
  * Land Wave 1 standalone PRs in `shulni` and `prangri` first, then Wave 2 integration and submodule-pointer bumps in `sharbh`.
  * Maintain `check_trinity_contract_parity` so uninitialized submodules skip cleanly and initialized submodules fail on drift.
  * Roll back cleanly per repository via standard `git revert` on atomic signed commits; zero database migrations or persistent external state changes exist.

### Additional Resources

* Upstream brainstorm brief (local design session): *Sharbh Trika 0.0.1 Public Pillars Brainstorm* (`2026-12-25`, 7/7 Goldfish reviewers completed)
* `crates/srx-xtask/src/validate.rs:1645-1686` (`check_trinity_nx_parity`)
* `brand/narrative.yaml` (`schema_version: 1`)
* `shulni/brand/messaging.yaml`, `prangri/brand/messaging.yaml` (migration sources)
* [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md), [VOICE.md](../brand/VOICE.md), `brand/tokens.toml`
* `prangri/adr/0003-shulni-exclusive.md`, [ADR-0009](../adr/0009-shulini.md), [ADR-0019](../adr/0019-licensing.md), [ADR-0020](../adr/0020-commercial.md)

### Future Improvements

* **Pure-Rust `pages_deploy.rs` HTTP client:** Replace external `curl` calls inside `srx-site/src/pages_deploy.rs`, `sn-site/src/pages_deploy.rs`, and `pn-site/src/core/pages_deploy.rs` with a pure-Rust TLS client in a follow-up wave.
* **Post-`0C` commerce gate (`sharbh.shop`):** Restore the full commerce specification from `design/shop.md` only after Checkpoint `0C` ships signed binaries and legal/entity prerequisites close.
* **Multi-viewport screenshot CI (`Interop`):** Add optional out-of-repo headless browser CI verification if manual `390px`/`768px`/`1440px` smoke checks become a release bottleneck.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Execute changes strictly in two waves using dedicated Git worktrees under `~/Knowledge/worktrees/` with SSH-signed DCO commits (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`). Keep all three repositories buildable standalone. Do not pass `--no-verify` or `--no-gpg-sign`.

### Target Files to Create/Modify

#### Wave 1A — `SharbhDev/shulni` (`~/Knowledge/worktrees/shulni-pillars`)

1. **`shulni/brand/trinity-site-contract.yaml` (Create)**
   * **Type / Scope:** Mirrored cross-repo site contract.
   * **Proposed Changes:** Add the canonical `trinity-site-contract.yaml` defined in Technical Plan §1 (`group_label: "Sharbh Trika"`, `wing_order`, `release_stage: "pre_ga"`, `public_author_ascii: "Sarvex Jatasra"`, `status_labels`, `header`, `csp`, `budgets`, `forbidden_pre_ga_prefixes`). Measure the built `shulni` WASM studio gzip size (`OQ-1`) first; keep `122880` bytes if it fits, or record a documented `sn_island_wasm_gzip_exception_bytes` field with measured proof.
2. **`shulni/brand/narrative.yaml` (Create) and `shulni/brand/messaging.yaml` (Delete)**
   * **Type / Scope:** Narrative SSOT migration.
   * **Proposed Changes:** Migrate all keys from `messaging.yaml` into the unified `schema_version: 1` `narrative.yaml` shape (`positioning`, `maturity`, `cta`, `proof_pillars`, `trinity`, `lint_rules` with `banned_hype_terms` and `banned_stale_claims`). Update `sn-site/src/ingest.rs` and `sn-site/src/routes.rs` to read `brand/narrative.yaml`, then delete `brand/messaging.yaml`.
3. **`shulni/crates/sn-site/src/og.rs` (Modify — switch to shared `og_card.rs` layout) and `shulni/crates/sn-site/src/icons.rs` (Create)**
   * **Type / Scope:** Deterministic `1200x630` OG generator and icon IR.
   * **Proposed Changes:** Remove hardcoded `"SRX-SN WASM STUDIO"` text (`og.rs:189`). Add missing 5x7 ASCII glyphs (`J, K, Q, Z, 5, 6, 7, 8, 9`) and fail build on unmapped characters or line overflow. Read title/subtitle/badge text from `brand/VOICE.md` and `brand/narrative.yaml`, running `OQ-S3`, `ZONE1_BANNED`, and plain-ASCII author checks before PNG encoding. Mirror first-party `srx-icons` (`Apache-2.0`) IR into `icons.rs` and remove vendored inline `Lucide` (`ISC`) SVGs from `routes.rs` and `theme.rs`.
4. **`shulni/crates/sn-site/src/routes.rs` (Modify)**
   * **Type / Scope:** Templates, CSP headers, navigation, hero snippet, RSS, JSON-LD.
   * **Proposed Changes:** Delete the stray trailing `\` at `:1273`. Replace the non-canonical `.sn` snippet at `:1265-1268` with a compiler-accepted snippet (`I8`–`I64`, `U8`–`U64`, `Result<Badge, FitErr>`, braced Wave-0 effects). Remove `https://sharbh.dev` from `img-src` and `media-src` on `/` (`:14-16`), and add `COOP: same-origin`, `HSTS: max-age=31536000`, and the 8-feature `Permissions-Policy`. Remove all clickable `app.*`, `hub.*`, `market.*`, and `sharbh.shop` links (`:133-138, 155-160, 260-309, 2838-2869`). Remove embedded `srx` commands (`:1244-1246`). Replace raw `.replace()` footer/`og:image` mutations (`:514, 527-532`) with typed `ShellMeta`. Prune top nav to `Waves | Reference | Gates | Docs | Learn` with status pill `v0.0.1 · Pre-GA`; move `Investors` to footer with one link to `https://sharbh.dev/investors/#labs` and move `FX` Morph Fidelity to `/showcase/`. Trim `/` to 5 bands with the 4-row `0.0.1` Trust Strip, 3 persona chips, and `<!--email_off-->pilots@sharbh.dev<!--/email_off-->`. Remove Zone-1 terms from `/brand/#origin` (`:2740, 2842`) and `(sn)`/`srx-sn` brand-layer leaks (`:1274`). Add `application/ld+json` `SoftwareSourceCode` and RFC 2822 `<pubDate>` with 1200-char RSS excerpts (`:2855-2900`).
5. **`shulni/crates/sn-site/src/verify.rs`, `shulni/crates/sn-site/src/cli.rs`, `shulni/crates/sn-site/src/lib.rs`, `shulni/crates/sn-site/src/manifest.rs`, `shulni/crates/sn-site/src/showcase.rs`, `shulni/crates/sn-site/src/theme.rs` (Modify)**
   * **Type / Scope:** Verifier parity, CLI hardening, manifest schema, theme generation.
   * **Proposed Changes:** Align `verify.rs` with Technical Plan §3 (`vbscript:`, `data:text/html`, `<base`, `<embed`, `srcdoc=`, `check_inline_event_handlers`, `verify_emitted_svg`, `check_css_urls`, `srcset=`, `<!--email_off-->`, `forbidden_pre_ga_prefixes`, `ZONE1_BANNED`, `brand/narrative.yaml` denylists, `OQ-S3`, `` `prx` ``, `Sarvex ☠`, `id`/`for` graph, Tier-2 `! Content-Security-Policy` detachment checks, soft `60 KiB` warning / hard `150 KiB` failure, and `brand/tokens.toml` contrast + `ΔE_OK >= 0.12`). Add `O_NOFOLLOW | O_NONBLOCK`, inode checks, byte caps, BiDi rejection, and fail-closed `--island-dir` on `gh-pages` in `cli.rs`/`lib.rs`. Set `ISLAND_WASM_GZIP_HARD_CAP` per `OQ-1`. Emit unified `build-manifest.json` core keys in `manifest.rs`. Add pillar-specific proof funnel CTA in `showcase.rs`. Generate light/`:has()` CSS blocks from `brand/themes/*.toml` in `theme.rs`. Add a build/test check calling `srx-sn check` on the hero `.sn` snippet.
6. **`shulni/crates/sn-site/assets/base.css` and `shulni/crates/sn-site/assets/nx.css` (Modify) plus `shulni/crates/sn-site/src/nx.rs` (Modify)**
   * **Type / Scope:** Visual layout, tokens, mirrored `nx` parity.
   * **Proposed Changes:** Switch header to 3-track CSS grid matching `design/portal.md:174`. Standardize `color-scheme: light dark`, `--trika-r-*` corner tokens, and `#theme-light`/`#theme-auto`/`#theme-dark`/`#cvd-safe` IDs. Keep `nx.css` and `nx.rs` byte-identical to `sharbh`.
7. **`shulni/README.md`, `shulni/brand/VOICE.md`, `shulni/brand/DESIGN.md`, `shulni/brand/ICONOGRAPHY.md`, `shulni/brand/social/README.md`, `shulni/crates/sn-site/Cargo.toml`, `shulni/design/gtm.md` (Modify)**
   * **Type / Scope:** Documentation, metadata, and social-kit parity.
   * **Proposed Changes:** Fix `unsafe__code` typo (`README.md:25`), `LLVM-exception` note (`README.md:179`), `Sarvex ☠` -> `Sarvex Jatasra` (`README.md:9, 179, 197`, `brand/DESIGN.md:14`, `sn-site/Cargo.toml:11`), Zone-1 terms (`README.md:145, 154, 159, 165`), wing labels (`viewer-left: Shulni`), and `bio_x` / `og_title` counts in `brand/VOICE.md:15-26`. Remove 10 hotlinked Sharbh pitch SVGs (`README.md:196-223`) and move inline Register B art into `<details>`. Add the 4-row `0.0.1` Trust Strip and `srx-sn emit-c11` proof command above the fold. Export minimal `Register A` OG/avatar PNGs and mark unused Register B deferred-channel rasters archived in `brand/social/README.md`.
8. **`shulni/.github/ISSUE_TEMPLATE/config.yml` and `shulni/.github/ISSUE_TEMPLATE/pilot.yml` (Create)**
   * **Type / Scope:** Zero-telemetry contributor/pilot intake.
   * **Proposed Changes:** Add structured GitHub Issue Form accepting an optional `srx-sn emit-c11` / `abi/*.h` SHA-256 proof hash with zero account gates beyond GitHub.

#### Wave 1B — `SharbhDev/prangri` (`~/Knowledge/worktrees/prangri-pillars`)

1. **`prangri/brand/trinity-site-contract.yaml` (Create)**
   * **Type / Scope:** Mirrored cross-repo site contract.
   * **Proposed Changes:** Add byte-identical `trinity-site-contract.yaml` matching `shulni` and `sharbh`.
2. **`prangri/brand/narrative.yaml` (Create) and `prangri/brand/messaging.yaml` (Delete)**
   * **Type / Scope:** Narrative SSOT migration.
   * **Proposed Changes:** Migrate `trinity:` from `messaging.yaml` into `schema_version: 1` `narrative.yaml` (`positioning`, `maturity`, `cta`, `proof_pillars`, `trinity`, `lint_rules`), keeping `.sn` explicit per `ADR-0003`. Update `pn-site/src/prangri/ingest.rs` and `routes.rs` to consume `brand/narrative.yaml` (removing hardcoded copy), then delete `brand/messaging.yaml`.
3. **`prangri/crates/pn-site/src/core/og.rs` (Modify) and `prangri/crates/pn-site/src/core/icons.rs` (Create)**
   * **Type / Scope:** Deterministic `1200x630` OG generator and icon IR.
   * **Proposed Changes:** Replace `"PURE-RUST 44-STATE GUI TOOLKIT"` (`og.rs:143`) and `"PN-SBC WASM STUDIO"` (`og.rs:156`) with `.sn` copy from `brand/VOICE.md` and `brand/narrative.yaml` honoring `ADR-0003` and `OQ-S3`. Add missing glyphs (`J, K, Q, Z, 7, 9`) and overflow bounds checks. Mirror `srx-icons` (`Apache-2.0`) IR into `icons.rs` and remove vendored inline `Lucide` (`ISC`) SVGs.
4. **`prangri/crates/pn-site/src/core/edge.rs`, `prangri/crates/pn-site/src/core/verify.rs`, `prangri/crates/pn-site/src/core/nx.rs`, `prangri/crates/pn-site/assets/nx.css`, `prangri/crates/pn-site/assets/tokens.css`, `prangri/crates/pn-site/Cargo.toml` (Modify)**
   * **Type / Scope:** CSP, verifier parity, manifest, tokens, `resolver = "3"`.
   * **Proposed Changes:** Remove `https://sharbh.dev` from `img-src`/`media-src` on `/` (`edge.rs:17-24`), keep `COOP`/`HSTS`, and expand `Permissions-Policy` to 8 features. Align `verify.rs` with Technical Plan §3 (including Tier-2 `! Content-Security-Policy` checks, `vbscript:`, `data:text/html`, `<base`, `srcdoc=`, `verify_emitted_svg`, `check_css_urls`, `srcset=`, `pre_ga` origin bans, `ZONE1_BANNED`, `brand/narrative.yaml` denylists, `OQ-S3`, `Sarvex ☠`, `id`/`for` graph, soft `60 KiB` / hard `150 KiB`, and `ΔE_OK >= 0.12`). Keep `nx.css`/`nx.rs` byte-identical to `sharbh`. Set 3-track header grid, `color-scheme: light dark`, `--trika-r-*`, and `#theme-*`/`#cvd-safe` in `tokens.css`. Add explicit `resolver = "3"` and full author `Sarvex Jatasra` in `Cargo.toml`.
5. **`prangri/crates/pn-site/src/prangri/routes.rs`, `prangri/crates/pn-site/src/prangri/cli.rs`, `prangri/crates/pn-site/src/prangri/theme.rs`, `prangri/crates/pn-site/src/prangri/proofs.rs`, `prangri/crates/pn-site/src/prangri/showcase.rs` (Modify)**
   * **Type / Scope:** Shell refactor, honesty, navigation, CLI hardening, `Register A` OG allowance.
   * **Proposed Changes:** Replace raw `.replace()` footer/`og:image` mutations (`routes.rs:473, 493, 509, 557-567`) with typed `ShellMeta`. Remove all clickable `app.*`, `hub.*`, `market.*`, and `sharbh.shop` links (`:1002-1007, 1066-1072, 1141-1145, 3405-3410`) and embedded `srx` commands (`:1921-1923`). Prune top nav to `Proofs | Crates | Docs | Play | Brand` with `v0.0.1 · Pre-GA`; move `Investors` to footer with one link to `https://sharbh.dev/investors/#labs` and move `FX` Morph Fidelity to `/showcase/`. Trim `/` to 5 bands with 4-row Trust Strip, 3 persona chips, and `Pure-CPU Oracle Verified; Hardware G14 Planned` wording (`proofs.rs`, `routes.rs`). Remove Zone-1 terms (`:3244`) and `pn`/`srx-gui` brand-layer leaks. Add `application/ld+json` `SoftwareSourceCode` and unified `build-manifest.json` core keys (`g13_cvd_passed` nested under `extra`). Allow `Register A` `og-prangri-1200x630.png` in `theme.rs:36` (keeping `Register B` excluded). Add `O_NOFOLLOW | O_NONBLOCK`, inode, byte-cap, and BiDi hardening in `cli.rs`. Generate light/`:has()` CSS blocks from `brand/themes/*.toml`.
6. **`prangri/README.md`, `prangri/design/gtm.md`, `prangri/brand/DESIGN.md`, `prangri/brand/ICONOGRAPHY.md`, `prangri/brand/social/README.md`, `prangri/.github/ISSUE_TEMPLATE/pilot.yml` (Modify / Create `pilot.yml`)**
   * **Type / Scope:** Documentation, counts, author string, social kit, pilot intake.
   * **Proposed Changes:** Add 4-row Trust Strip, clarify `"Pure-CPU Oracle Verified; Hardware G14 Planned"` (`README.md:18`), fix `pn`/`srx-gui`/`srx-sbc` brand-layer leaks above fold (`:12, 35, 38`), deduplicate triple inventory repetition (`:45, 50, 53`), move 7 excluded tooling crates out of runtime table (`:106-112`), collapse 20 `wave2/*`/`wave3/*` rows (`:242-270`) into `<details>`, remove 10 hotlinked Sharbh pitch SVGs (`:334-361`), remove Zone-1 terms (`:277, 290, 294, 308`), fix long sentences (`:41, 51`), and fix `Sarvex ☠` -> `Sarvex Jatasra` (`brand/DESIGN.md:3`). Update `design/gtm.md:17` to cite all `10` Wave 3 `.sn` packages. Update `brand/DESIGN.md:70` to match the `Register A` OG asset path. Fix wing labels (`viewer-right: Prangri`). Export minimal `Register A` OG/avatar PNGs and mark unused Register B rasters archived in `brand/social/README.md`. Add `pilot.yml` Issue Form accepting an optional `FNV-1a` framebuffer proof hash.

#### Wave 2 — `SharbhDev/sharbh` (`~/Knowledge/worktrees/sharbh-pillars`)

1. **Submodule pointer bumps (`shulni`, `prangri`) (Modify)**
   * **Type / Scope:** Git submodule integration.
   * **Proposed Changes:** Advance `shulni` and `prangri` pointers to the verified Wave 1A/1B commits merged on `origin/main`.
2. **`sharbh/brand/trinity-site-contract.yaml` (Create) and `sharbh/crates/srx-xtask/src/validate.rs` (Modify)**
   * **Type / Scope:** Canonical parity contract and validator.
   * **Proposed Changes:** Add canonical `trinity-site-contract.yaml`. Extend `check_trinity_nx_parity` (`validate.rs:1645-1686`) into `check_trinity_contract_parity` covering `trinity-site-contract.yaml`, `nx.css`, `nx.rs`, `srx-icons` IR, and `og_card.rs` parity (skipping uninitialized submodules cleanly).
3. **`sharbh/crates/srx-xtask/src/main.rs` and `sharbh/crates/srx-xtask/src/site.rs` (Create `site.rs`, Modify `main.rs`)**
   * **Type / Scope:** Pure-Rust loopback preview command.
   * **Proposed Changes:** Add `cargo xtask site serve <dir> [--port 8080]` bound strictly to `127.0.0.1` so local previews replace `python3 -m http.server`.
4. **`sharbh/crates/srx-docgen/src/check.rs` and `sharbh/crates/srx-docgen/src/tokens.rs` (Modify)**
   * **Type / Scope:** Hygiene and CVD gate upgrades.
   * **Proposed Changes:** Add code-fence-aware checks in `check.rs` for `Sarvex ☠` in external-facing docs, `python3 -m http.server`, `Sharbh Trinity` (outside legacy slugs), unqualified left/right wing labels, and stale counts outside `srx:sync` markers. Enforce `ΔE_OK >= 0.12` on status/diff overlay pairs from `brand/tokens.toml` in `tokens.rs` (keeping base-theme advisory warnings behind `--warnings`).
5. **`sharbh/crates/srx-site/src/routes.rs`, `pages.rs`, `verify.rs`, `manifest.rs`, `contain_og.rs`, `replay.rs`, `theme.rs`, `assets/tokens.css`, `assets/nx.css`, `src/nx.rs`, `Cargo.toml` (Modify)**
   * **Type / Scope:** Core site fixes, CSP parity, pruning, generated themes, OG cards.
   * **Proposed Changes:**
     * Remove all clickable `app.*`, `hub.*`, and `market.*` links (`routes.rs:395-401, 451-452, 855-864, 1954-1966`; `pages.rs:19, 36`).
     * Fix `gh-pages` `robots.txt` (`Disallow: /`), `<meta name="robots" content="noindex">`, and canonical URLs (`routes.rs:321-328, 370-377, 483-487`).
     * Add `COOP: same-origin`, `HSTS: max-age=31536000`, `media-src 'none'` on Tier 1, and 8-feature `Permissions-Policy`. Keep `Access-Control-Allow-Origin: *` scoped solely to `/assets/pitch/media/*`. Document `replay.rs` `verify.js` and `boot.js` shims transparently as Tier 2.
     * Fix `0.0.1` overclaims: header pill `v0.0.1 · Pre-GA` (`routes.rs:640`), Cedar caveat (`:1270, 1303`), `"Four Pillars Shipping on main"` (`:3048-3053`), present-tense `T3 Code`/`Antigravity` parity (`:3442, 3497`), `Shipped 0.0.1` (`:5552-5555`), `4.1x` matching-surface RAM math instead of `38x`, and `gh-pages` games count `4` -> `6` (`:2307`).
     * Collapse `PARITY_HUB_LINKS` (`:1710-1728, 2481`) to `/docs/`, `/matrix/`, `/roadmap/`. Retire `page_shell_compact` divergence. Prune `/` from 13 bands to 5 bands, header nav to `Contain | Docs | Tools | Verify | Learn`, move `Investors` to footer and `FX` Morph Fidelity to `/showcase/`, and align Brand Studio copy with `brand/tokens.toml` counts (`:3353`, `theme.rs:116`).
     * Replace hand-edited light/`:has()` duplicates in `assets/tokens.css` with generated CSS from `brand/themes/*.toml`; switch header to 3-track CSS grid; standardize `color-scheme: light dark`, `--trika-r-*`, and `#theme-*`/`#cvd-safe` IDs.
     * Extend `verify.rs` with `forbidden_pre_ga_prefixes` across HTML/`llms.txt` (beyond `<section class="apple-hero">`), full `ZONE1_BANNED` + `brand/narrative.yaml` denylists across every route, `OQ-S3` prefixes, `Sarvex ☠`, soft `60 KiB` warning, and `id`/`for` graph.
     * Emit unified `build-manifest.json` core keys (`manifest.rs`), `application/ld+json` `SoftwareSourceCode`, RFC 2822 `<pubDate>` RSS excerpts, and explicit `resolver = "3"` (`Cargo.toml`). Align `contain_og.rs` to the shared `og_card.rs` glyph/bounds and `OQ-S3` pipeline.
6. **`sharbh/README.md`, `sharbh/brand/narrative.yaml`, `sharbh/brand/DESIGN.md`, `sharbh/brand/ICONOGRAPHY.md`, `sharbh/brand/VOICE.md`, `sharbh/design/portal.md`, `sharbh/design/gtm.md`, `sharbh/design/voice.md`, `sharbh/design/narrative.md`, `sharbh/design/shop.md`, `sharbh/.github/ISSUE_TEMPLATE/pilot.yml` (Modify / Create `pilot.yml`)**
   * **Type / Scope:** Honesty, documentation, voice, shop stub, and pilot intake.
   * **Proposed Changes:**
     * `README.md`: Fix `SHAHRB` -> `SHARBH` (`:4-5`), `Sarvex ☠` -> `Sarvex Jatasra` (`:491, 509`), Zone-1 `Sharabheshwara` (`:221, 315, 368, 390`), `Sharbh (srx)` (`:328`), and wing coordinates (`:239, 408`). Add 4-row `0.0.1` Trust Strip, verified `Source-Build Experimental (0.0.1)` command (`OQ-2`), and 3 persona chips above the fold. Remove mixed `v0.1.0` `demo.gif` from hero (`:40-43`) and inline 10-slide pitch deck (`:145-173`). Reconcile every `Ships Today` row (`:179-181, 300-303, 323-336`) against real `0.0.1` binaries.
     * `brand/narrative.yaml`: Update `status` enum to `docs_and_specs` / `experimental_0_0_1` / `target_v0_1_0_plus`, remove `sr / srx` / `pn` / `sn` from brand-layer descriptions where banned, and ensure `banned_hype_terms` covers `bloat`, `unspoofable`, `flagship`, and `next-gen`.
     * `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`: Align theme counts (`:10`), `Sarvex Jatasra` (`:38`), `Sharbh Trika` label, and `viewer-left: Shulni / center: Sharbh / viewer-right: Prangri` (`:77-78`, `ICONOGRAPHY.md:38-42`).
     * `design/portal.md`: Fix stale counts (`450`/`9`/`8`/`124` -> synced markers or exact `760`/`10`/`25`/`289`), replace `python3 -m http.server` (`:106-107`) with `cargo xtask site serve`, replace `next-gen` (`:6`), and record two-tier CSP wording.
     * `design/gtm.md`: Replace truncated author `Sarvex` (`:3`), replace unmeasurable client-side `Activation`/`Expansion` KPIs (`:190`) with zero-PII edge counts + voluntary proof hashes, and trim 16-track displacement matrix references (`:130-149`) out of the `0.0.1` funnel.
     * `design/voice.md`: Replace Python length-check wording (`:258`) with `cargo xtask` checks and fix `pn-site` allowlist note (`:182`).
     * `design/narrative.md`: Fix `Sarvex ☠` (`:3`) and align Tier-3 caveat copy.
     * `design/shop.md`: Trim from 359 lines to a 15-line stub linking free `brand/print/` SVGs until Checkpoint `0C` (zero DNS/TLS/storefront at `0.0.1`).
     * `.github/ISSUE_TEMPLATE/pilot.yml`: Add structured CISO/pilot intake form accepting an optional `srx demo --json` SHA-256 receipt hash.

### Verification Plan

* **Wave 1A (`shulni` worktree):**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo test -p sn-site`
  * `cargo xtask docs check` and `sn-site` build + `check` for both `--target website` and `--target gh-pages` (verifying `srx-sn check` on hero snippet, zero stray `\`, `img-src 'self'; media-src 'none'`, `0` `app.*`/`hub.*`/`market.*`/`sharbh.shop` links, complete OG glyphs, `build-manifest.json` keys, and `OQ-1` WASM gzip size).
* **Wave 1B (`prangri` worktree):**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo test -p pn-site`
  * `cargo xtask docs check` and `pn-site` build + `check` for both `--target website` and `--target gh-pages` (verifying `.sn` OG copy, zero `"PURE-RUST"`/`"PN-SBC"`, `img-src 'self'; media-src 'none'`, `0` staged-origin links, typed `ShellMeta`, and `g13_cvd_passed` under `extra`).
* **Wave 2 (`sharbh` worktree):**
  * Verify `OQ-2` experimental CLI subcommands compile and return exit code `0` on `cargo run -p srx -- <subcommand>` before marking any row `Source-Build Experimental (0.0.1)`.
  * `cargo fmt --all -- --check`
  * `cargo clippy -p srx-site -p srx-docgen -p srx-xtask --all-targets -- -D warnings`
  * `cargo test -p srx-site -p srx-docgen -p srx-xtask`
  * `cargo xtask docs check`, `cargo xtask validate` (including `check_trinity_contract_parity`), and `srx-site` build + `check` for both `--target website` and `--target gh-pages` (verifying `Disallow: /` + `noindex`, `0` `app.*`/`hub.*`/`market.*`/`sharbh.shop` links, `ΔE_OK >= 0.12` token checks, `application/ld+json`, `build-manifest.json`, and soft `60 KiB` report).
* **Manual Multi-Viewport Browser Smoke Checklist (Pre-Tag, Zero Node/Playwright in CI):**
  * Run `cargo xtask site serve <dist_dir>` on `127.0.0.1` for each built site.
  * Inspect `/`, primary proof route (`/contain/`, `/waves/`, `/proofs/`), and one opt-in studio route at `390px`, `768px`, and `1440px` across `Light`, `Dark`, and `Colorblind-safe` modes.
  * Confirm zero horizontal overflow, legible contrast, crisp `Register A` OG preview cards, zero JS network requests on Tier-1 routes, and working keyboard focus on `:has()` controls and mobile drawer.
  * Time one cold run of each README's copy-paste `0.0.1` verification command and confirm completion in under 60 seconds.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults and separation of privilege ground Tier-1 `script-src 'none'`, `img-src 'self'`, and `pre_ga` origin isolation across all three sites. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` supply-chain attestation grounds SHA-256 contract parity (`trinity-site-contract.yaml`) and verifiable `0.0.1` receipt hashes in pilot intake. |

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
