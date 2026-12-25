# Sharbh Trika Pitch Deck and `/investors/` Page

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Concept Brief](./sharbh.md) | [GTM Strategy](./gtm.md) | [Dedicated Platforms](./platforms.md) | [Business Model](./business.md) | [Venture Readiness](./venture.md) | [Narrative Playbook](./narrative.md) | [Diligence Guide](./diligence.md) | [Sovereignty Defense](./sovereignty.md) | [Web Platform](./portal.md) | [Brand System](./brand.md) | [Core Principles](../principles/README.md) | [ADR-0009](../adr/0009-shulini.md) | [Workspace Rules](../AGENTS.md)

> [!NOTE]
> At `VERSION 0.0.1`, Sharbh is pre-revenue and pre-incorporation under single-project ownership. All projected prices, revenue figures, and resource budgets in linked docs are **Target Model — Pre-Revenue Hypothesis**.

> [!IMPORTANT]
> **Legal Scope Note:** This document specifies software checks and disclosure text only. It is not legal advice. Qualified securities counsel must review `/investors/` and any linked investor text before public launch.

---

## Overview

This design specifies one text-first Sharbh Trika investor deck on `sharbh.dev/investors/` and GitHub (`SharbhDev/sharbh`). It ships a zero-JS HTML/CSS deck with `16:9` PDF printing in **Wave 1** (`0` new crates, `0` binary assets in Git, `0` media uploads to Cloudflare Pages).

The deck presents the Sharbh Trika as one project under a `90/10` priority split:

* **`90%` Act-1 Sharbh:** Primary product line (`Track A`, pure Rust, `Apache-2.0` core). It delivers a local-first Agentic Development Environment (`ADE`) and a self-hosted enterprise control plane.
* **`10%` Act-2 Sharbh Labs:** Secondary R&D (`Track B`). `Prangri` (`./prangri`) is an edge UI toolkit for `512 MiB` boards. `Shulni` (`./shulni`) is a systems language. Public stop-loss gates in [ADR-0009](../adr/0009-shulini.md) (legacy `shulini` filename) govern both submodules. Zero Cargo edges link Track B to Track A.

The operating entity forms at `Pilot #1 LOI` (the first enterprise pilot Letter of Intent) per [Business Model](./business.md). Public pages contain zero securities-offering terms, zero valuation caps, and zero SAFE instruments. Every slide displays an inline **Provenance Rail** (`Shipped 0.0.1`, `Target Budget`, `Target Model — Pre-Revenue`, `Product Concept`, or `Gated R&D`). Plain-text contact uses `investors@sharbh.dev` inside `<!--email_off-->` tags.

**Why Wave 1 narrows the `M0` ban:** [Venture Readiness](./venture.md) and [Narrative Playbook](./narrative.md) block pitch decks during `M0` (pre-code hygiene) to stop scope sprawl and hype. Wave 1 ships a minimal, zero-JS informational thesis page from existing crates so angel conversations have one accurate URL before `M1` (`Checkpoint 0C`: runnable CLI/TUI plus `Cedar` proxy). **Wave 2** (`.pptx`, standalone `.pdf`, founder-recorded media pipeline, and signed GitHub Release lane) is now active by explicit maintainer override under the locked guardrails below.

### Strategic Document Ownership

See [design/README.md](./README.md) for the full design index. Verbal identity rules, locked taglines, and phonetics live in [design/voice.md](./voice.md) ([brand/VOICE.md](../brand/VOICE.md)).

| Document | Single-Source Scope |
| :--- | :--- |
| [Concept Brief](./sharbh.md) | Product concept, `16`-track architecture, idle-RAM budgets, and local threat model. |
| [GTM Strategy](./gtm.md) | Acquisition channels, PLG flywheel, displacement matrix, and `0.0.1` pre-launch rules. |
| [Dedicated Platforms](./platforms.md) | Wire contracts, `TUF` and `DSSE` trust, and six-origin isolation. |
| [Business Model](./business.md) | Commercial model, `Apache-2.0` vs. paid boundary, pricing hypothesis, and `Pilot #1 LOI` setup. |
| [Venture Readiness](./venture.md) | Trika `90/10` priority, `M0`–`M4` proof gates, angel economics, and maintainer continuity. |
| [Narrative Playbook](./narrative.md) | Trika `90/10` stop-loss arc, Eight Flight Rules, 3-Rung ladder, cultural airlock, and visual registers (`Register A` vs. `Register B`). |
| [Sovereignty Defense](./sovereignty.md) | IP walls, trademark clearance (`OQ-S3(b)`), and `Apache-2.0` license defense. |
| `pitch.md` (this doc) | Canonical `pitch/deck.yaml`, zero-JS `sharbh.dev/investors/` deck, `16:9` PDF export, and Wave 2 trigger rules. |

Companion doc [Diligence Guide](./diligence.md) (`M0` interview rubric) stays separate.

---

## The Problem

Five gaps block a clear, accurate investor entry point today:

1. **No structured investor URL:** Pre-seed angels lack one concise visual thesis on `sharbh.dev` and GitHub.
2. **Cross-document collisions and stale metadata:** [Narrative Playbook](./narrative.md) already claims a six-document split and bans pitch decks in `M0`. [Venture Readiness](./venture.md) bans pitch decks in `M0`. [Diligence Guide](./diligence.md) mentions diligence without a slide deck. [Web Platform](./portal.md) carries stale counts, theme counts, and `MIT` text instead of `Apache-2.0`.
3. **Securities-law and empiricism risk:** Unguarded investor copy risks general solicitation under SEC Rule 502(c). Hiding `0.0.1` status in footers violates `P-06` (Rank-2 Empiricism: verified facts override visual polish).
4. **Static-site walls and binary bloat:** Git commits of `.pptx`, audio, or video grow clone size without reset and risk GitHub's `45 MB` limit. `srx-site` blocks `<iframe>`, `<script>`, inline `style=`, and external asset URLs. Cloudflare Scrape Shield injects JS into unguarded email addresses.
5. **Solo-maintainer focus before `M1`:** Building a custom Rust `.pptx`/PDF/video renderer before `Checkpoint 0C` wastes engineering time and signals scope sprawl.

---

## Goals

### Wave 1 Goals (Active Scope — Zero New Crates)

* **Reconcile strategic docs:** Update `venture.md`, `business.md`, `narrative.md`, `diligence.md`, `portal.md`, and `sharbh.md` to the Seven-Document Split, `Apache-2.0`, `Pilot #1 LOI`, and synced counts (`srx-font` classified consistently).
* **Author canonical source:** Create `pitch/README.md` and `pitch/deck.yaml` (`10` slides, `6` fixed layouts) plus sanitized `Register A` SVGs (`width`/`height` integers).
* **Keep `srx-docgen` zero-dependency:** Add `"pitch"` to `HEADER_DIRS` (`pitch/README.md`) and `"pitch/README.md"` to `PUBLIC_DOCS` and `STYLE_STRICT_DOCS`. Extend `check_public_jargon_text` with case-sensitive `\bSAFE\b` and targeted Reg D phrases.
* **Ship zero-JS `sharbh.dev/investors/`:** Reuse `srx-track::yaml` or `srx-research::yaml` in `srx-site`. Render a HTML/CSS deck under `150 KiB` gzip (`0 B` JS, `0 B` WASM) with `scroll-snap-type: y proximity`, a sibling-combinator Memo/Print toggle, `16:9` PDF printing, inline Provenance Rails, and `<!--email_off-->`.
* **Guard repository and email output:** Add `pptx`, `mp4`, `webm`, `opus`, `mp3`, and `wav` to `BANNED_EXTS` in `validate.rs`. Enforce `<!--email_off-->` in `srx-site/src/verify.rs`. Run a bounded `GET` smoke check on `/investors/` in `website.yml`.
* **Link spokes and embed canonical walkthrough without duplicate decks:** `prangri.dev/investors/` embeds the canonical walkthrough `<video>`/`<audio>` and signed download links cross-origin from `https://sharbh.dev/assets/pitch/media/*` (`Access-Control-Allow-Origin: *`) with scoped CSP (`media-src https://sharbh.dev; img-src 'self' https://sharbh.dev;`). Under Track 0A isolation, `shulni.dev/investors/` keeps `media-src 'none'` with zero `<video>`/`<audio>` tags and links directly to `https://sharbh.dev/investors/#labs` and signed release `pitch-v0.0.1-r5`. Neither spoke carries a duplicate slide deck or `pitch/` directory.

### Wave 2 Goals (Active — Maintainer Override of `Checkpoint 0C` Trigger)

* Build standalone pure-Rust `crates/srx-pitch` (`Apache-2.0`, `unsafe_code = "forbid"`, zero copyleft crates) for deterministic `16:9` `.pptx` and tagged `.pdf` output.
* Maintain canonical `pitch/script.yaml` narration and WebVTT captions with Reg D linting, supporting founder voice recordings and open-weight `Kokoro-82M` INT8 (`Apache-2.0`) neural TTS with explicit `narration_source` disclosure.
* Integrate optional signed `pitch-v<VERSION>-r<N>` GitHub Release media into `sharbh.dev/investors/` with an `8 MiB` fail-closed Pages ceiling and `git revert` rollback via `pitch/release.yaml`.

---

## Non-Goals

* Do not commit `.pdf`, `.pptx`, audio, video, or font binaries to Git `main` or `gh-pages`.
* Do not publish active offering terms, raise amounts, valuation caps, or SAFE instruments on public pages.
* Do not add `POST` forms, third-party widgets, Calendly, DocSend, YouTube, or Google Slides `<iframe>` embeds.
* Do not build separate pitch decks or `pitch/` directories inside `shulni` or `prangri`. Spoke `/investors/` pages (`shulni.dev/investors/`, `prangri.dev/investors/`) present Act-2 R&D governance briefs only (omitted on `gh-pages`). `prangri.dev/investors/` embeds the `sharbh.dev` walkthrough cross-origin; `shulni.dev/investors/` keeps `media-src 'none'` and links to `https://sharbh.dev/investors/#labs`.
* Do not build a custom Scene IR or OpenType shaping engine in Wave 1. Wave 2 (`crates/srx-pitch` and signed GitHub Release media) runs under maintainer override of the `Checkpoint 0C` trigger.
* Do not link `MPL-2.0` (`resvg`, `usvg`, `svg2pdf`) or `GPL`/`LGPL` (`ffmpeg`, `espeak-ng`) libraries into any Rust crate.
* Do not use undisclosed or proprietary-license synthetic TTS. Local open-weight `Kokoro-82M` INT8 (`Apache-2.0`) narration is permitted with explicit `narration_source` disclosure.
* Do not use `Register B` mythic or AI-generated raster art on investor slides (non-copyrightable per [Sovereignty Defense](./sovereignty.md)).

---

## Critical User Journeys (CUJs)

### CUJ 1: Pre-Seed Angel Reads `sharbh.dev/investors/` (Wave 1)

* **Given:** An angel opens `https://sharbh.dev/investors/` on desktop or `390px` mobile with JavaScript disabled.
* **When:** The visitor reads the disclaimer, scrolls the slides, runs `Cmd+F`, toggles Memo/Print view, and prints to `16:9` PDF.
* **Then:**
  * An above-the-fold notice states the page is an informational thesis, not a securities offering, and that Sharbh is pre-incorporation.
  * Each slide shows an inline Provenance Rail with plain-English status and live `RepoFacts` values.
  * Zero `display: none` carousels hide text from `Cmd+F` or printing.
  * `investors@sharbh.dev` stays wrapped in `<!--email_off-->` with `0 B` JS loaded.

### CUJ 2: Visitor on `shulni.dev` or `prangri.dev` Opens Investors

* **Given:** A visitor reads `https://shulni.dev/` or `https://prangri.dev/`.
* **When:** The visitor clicks `Investors` in the nav or footer.
* **Then:**
  * On `website` targets, the spoke `/investors/` brief explains its `10%` Act-2 R&D role, stop-loss gates, and zero Track A Cargo edges.
  * `prangri.dev/investors/` embeds the canonical `sharbh.dev` walkthrough cross-origin; `shulni.dev/investors/` enforces `media-src 'none'` and links to `https://sharbh.dev/investors/#labs`.
  * On `gh-pages` targets, the `Investors` link opens `https://sharbh.dev/investors/#labs`.

### CUJ 3: GitHub Reader Discovers the Pitch Source Without Clone Bloat (Wave 1)

* **Given:** A reader opens `SharbhDev/sharbh`, `SharbhDev/shulni`, or `SharbhDev/prangri`.
* **When:** The reader clicks the top-level `README.md` link to `pitch/README.md` (or `https://sharbh.dev/investors/#labs` from submodules).
* **Then:**
  * `SharbhDev/sharbh` contains text-only `pitch/README.md`, `pitch/deck.yaml`, and sanitized `Register A` SVGs.
  * `cargo xtask validate` rejects any `.pdf`, `.pptx`, `.mp4`, `.webm`, `.opus`, `.mp3`, `.wav`, or font binary outside `SKIP_DIRS` (`.git`, `target`, `dist`, `.srx`).

---

## Technical Plan (Architecture)

### 1. System Topology (Wave 1 Active)

One text-first source in `SharbhDev/sharbh` drives the zero-JS `sharbh.dev/investors/` page. Submodules hold one footer link and one `README.md` line only.

```mermaid
flowchart TD
    subgraph Source["Canonical Source (SharbhDev/sharbh)"]
        Readme["pitch/README.md"]
        Deck["pitch/deck.yaml (10 slides, 6 layouts)"]
        Svgs["pitch/assets/slide-NN.svg (Register A)"]
    end

    subgraph Tooling["Zero-New-Crate Checks and Build"]
        Docgen["srx-docgen (HEADER_DIRS + check_public_jargon_text)"]
        Site["srx-site (srx-track::yaml + RepoFacts + resolve_git_sha)"]
        Validate["srx-xtask validate (BANNED_EXTS)"]
    end

    Readme --> Docgen
    Deck --> Site
    Svgs --> Site
    Readme --> Site
    Site --> WebCI["website.yml (deploy + bounded GET check)"]
    WebCI --> Hub["sharbh.dev/investors/ (0 B JS, 16:9 print PDF)"]
    Site -. "omit /investors/" .-> PagesCI["pages.yml (gh-pages)"]

    subgraph Labs["Act-2 Submodules (Zero pitch/)"]
        Shulni["shulni (footer link + README line)"]
        Prangri["prangri (footer link + README line)"]
    end

    Shulni -. "https://sharbh.dev/investors/#labs" .-> Hub
    Prangri -. "https://sharbh.dev/investors/#labs" .-> Hub
```

### 2. Canonical Slide Schema and Source Layout

* **`pitch/README.md`:** GitHub discovery guide with ASD-STE100 header, pre-incorporation notice, disclaimer, link to `https://sharbh.dev/investors/`, and `investors@sharbh.dev`. `routes.rs::build_doc_route_map()` maps `pitch/README.md` to `/investors/` strictly for Markdown link rewriting.
* **`pitch/deck.yaml`:** Closed `schema_version: 1` file holding **`10` ordered slides** across **`6` fixed layouts** (`hero_split`, `problem_grid`, `architecture_flow`, `traction_honest`, `business_model`, `labs_trinity`). Slide `#labs` carries anchor `id="labs"` for spoke footer links.
* **`pitch/assets/slide-NN.svg`:** Hand-authored `Register A` geometric SVGs (`width` and `height` integers, palette from [brand/tokens.toml](../brand/tokens.toml), zero `<script>`, zero foreign URLs). `srx-site` copies them into `out/assets/pitch/` and appends existing FNV-1a `?v=<12-hex>` cache-busting (no wildcard `immutable` header).

```yaml
schema_version: 1
disclaimer: "Informational thesis only — not an offer or solicitation to sell securities; pre-incorporation project."
contact_email: "investors@sharbh.dev"
slides:
  - id: "vision"
    layout: "hero_split" # hero_split | problem_grid | architecture_flow | traction_honest | business_model | labs_trinity
    title: "One Local-First Rust Workspace for Code Agents"
    lead: "Replace fragmented agent stacks with verified confinement."
    epistemic_tier: "product_concept" # shipped_001 | target_budget | target_model_pre_revenue | product_concept | gated_rd
    hero_visual: "assets/pitch/slide-01.svg"
    hero_alt: "Diagram of a local-first Rust workspace confining code agents."
    telemetry_refs:
      - "facts.version"
      - "facts.dossier_count"
      - "facts.adr_count"
    bullets:
      - "Zero cloud custody of source code or keys."
      - "Zero ambient secrets in child tool environments."
    diligence_refs:
      - label: "Concept Brief (Target Architecture)"
        href: "/docs/guides/sharbh/"
```

**`epistemic_tier` Display Labels:**

| Enum Value | Rendered Badge on Provenance Rail |
| :--- | :--- |
| `shipped_001` | `Shipped 0.0.1` |
| `target_budget` | `Target Budget` |
| `target_model_pre_revenue` | `Target Model — Pre-Revenue` |
| `product_concept` | `Product Concept` |
| `gated_rd` | `Gated R&D` |

### 3. Two-Zone Slide Anatomy and Fact Substitution

* **`85%` Hero Canvas:** Displays Precision Foundry typography (system font stack, `0 B` font files, WCAG AA `4.5:1` contrast minimum), short plain-English statements, and the `Register A` SVG visual. Internal IDs (`ADR-*`, `K-INV-*`, `P-06`, `G0`–`G14`, `Track A/B`, `Checkpoint 0C`) never appear on the canvas; `diligence_refs` render inside collapsible `<details>` blocks with deep links.
* **`15%` Provenance Rail:** Displays the `epistemic_tier` badge and build-synced `telemetry_refs`. (Literal `"P-06"` never renders on slides.)
* **Fact source split (zero new `srx-docgen` deps):** `srx-site` parses `pitch/deck.yaml` with existing `srx-track::yaml` (or `srx-research::yaml`) and resolves only existing fields — `facts.version` (`RepoFacts::version`), `facts.dossier_count` (`RepoFacts::dossiers`), `facts.adr_count` (`RepoFacts::adrs`), `facts.paper_count` (`RepoFacts::paper_count`), `facts.crate_total` (`RepoFacts::roadmap`), and `facts.git_sha` (`manifest::resolve_git_sha`). Do not add wall-clock `build_date` (breaks reproducible builds in [Web Platform](./portal.md)) or `tool_crate_count`.

### 4. Compliance Linting (`crates/srx-docgen`)

* Register `"pitch"` in `HEADER_DIRS` (checks `pitch/README.md` only; zero `pitch/script.md` in Wave 1).
* Register exact path `"pitch/README.md"` in `PUBLIC_DOCS` and `STYLE_STRICT_DOCS` (both lists match exact paths, not directories).
* Extend existing `check_public_jargon_text` (reused automatically by `srx-site/src/verify.rs` on `/investors/index.html`) with investor-mode Reg D checks:
  * **Case-sensitive word-boundary match:** `\bSAFE\b` (uppercase only, so `memory-safe`, `type-safe`, `fail-safe`, `CVD-safe`, and `thread-safe` pass).
  * **Case-insensitive phrase match:** `valuation cap`, `pre-money`, `post-money`, `convertible note`, `equity round`, `seed round`, `pre-seed`, `raising`, `discount rate`, `pro rata`, `lead check`, `term sheet`, `506(b)`, `506(c)`, `Reg D`, `invest now`, `accredited only`, `wire instructions`, `back us`.
  * Emit stable violation code `PITCH_SOLICITATION_TERM`.

### 5. Zero-JS Web Deck (`sharbh.dev/investors/`)

* Emit `/investors/index.html` from `build_website()` (not `build_gh_pages()`), styled exclusively with `crates/srx-site/assets/pitch.css` linked conditionally inside `page_shell()` when `route == "/investors/"` (zero inline `style=`).
* Render shipped zero-JS interactive sections across Phases 7–10: hero proof console (`srx scan`, `srx wrap`, `srx demo`), collapsible `<details class="pitch-transcript">` synced from `pitch/script.yaml`, `#wedge-live` 3-tab explorer, `#contain-proof` 4-scenario Cedar trace explorer (from `scenarios/showcase.yaml`), `#surfaces` 6-surface strip, adaptive light/dark `<picture>` slide SVGs, `#deploy-tiers` 4-tier explorer, and `#finops-roi` 3-bucket receipt explorer (`SEAM-04` `srx_finops_v1` and `V-INV-21`).
* Sync the visible 10-slide adaptive light/dark SVG gallery and `pitch-v0.0.1-r5` digest (`a2999564e6a4`) in `pitch/README.md` via `srx-docgen` block `pitch_readme_media`.
* Use semantic `<section id="slide-NN">` cards inside CSS `scroll-snap-type: y proximity` (disabled on `<= 640px` mobile and when `details[open]` matches).
* Add a pure-CSS checkbox toggle using sibling combinators (`#memo-toggle:checked ~ .deck`, zero `:has()`) to expand cards for linear reading and `16:9` PDF printing (`@page { size: 16in 9in; margin: 0; }` plus `break-after: page`).
* Place the disclaimer and Legal Scope Note above Slide 1.
* Wrap `investors@sharbh.dev` in `<!--email_off-->...<!--/email_off-->`. Label links to `/docs/guides/business/` and `/docs/guides/venture/` as `Target Model — Pre-Revenue Hypothesis`.
* Keep HTML gzipped size below `PAGE_GZIP_HARD_CAP` (`153_600` bytes). Add `Investors` inside `routes.rs`'s existing `footer_labs_li` slot (`L589–594`, `SiteTarget::Website` only).
* Run a bounded `GET` (not `HEAD`) check on `https://sharbh.dev/investors/` inside `website.yml` to verify HTTP `200` and zero `email-decode.min.js` or `data-cfemail` in the HTML body.

---

## Alternatives Considered

### Alternative A: Three Separate Slide Decks
* **Pros:** Gives `shulni` and `prangri` independent slide decks on their own domains.
* **Cons:** Duplicates slides and prose across three repos and signals three startups instead of one `90/10` project.
* **Decision:** Rejected. Keep one canonical slide deck at `sharbh.dev/investors/`. Spoke `/investors/` briefs cover Act-2 governance only without duplicate `pitch/` directories.

### Alternative B: Ship Wave 2 (`crates/srx-pitch`, Signed Media Lane) Alongside Wave 1
* **Pros:** Delivers `.pptx`, standalone `.pdf`, audio, and video immediately alongside the zero-JS web deck.
* **Cons:** Adds custom media-packaging work before `M1` (`Checkpoint 0C`) and requires a strict zero-`GPL`/`MPL` license wall and `8 MiB` Pages ceiling.
* **Decision:** Active by explicit maintainer override of the `Checkpoint 0C` trigger. Wave 2 runs in standalone `crates/srx-pitch` (`Apache-2.0`, `unsafe_code = "forbid"`) with signed GitHub Release `pitch-v0.0.1-r5`.

### Alternative C: Commit Binaries to Git `main` or Embed External Iframes
* **Pros:** Avoids release-asset download steps or Cloudflare Pages media caps.
* **Cons:** Permanently bloats Git clones (risking `45 MB` limit) and breaks `srx-site/src/verify.rs` (blocks `<iframe>`, `<script>`, and external origins).
* **Decision:** Rejected. Keep Git binary-free and `sharbh.dev` zero-JS, zero-iframe, and zero-external-origin.

### Alternative D: Publish Active Raise Terms or Hide `0.0.1` Status in Footers
* **Pros:** Gives cold readers immediate round terms without email, or cleaner hero canvases.
* **Cons:** Creates SEC Rule 502(c) general-solicitation exposure, clashes with pre-incorporation `0.0.1` status, violates `P-06`, and fails public GitHub checks.
* **Decision:** Rejected. Use informational-only text with inline Provenance Rails on every slide.

### Alternative E: Add a YAML Parser and Macro Engine to Zero-Dep `srx-docgen`
* **Pros:** Lets `srx-docgen` parse `pitch/deck.yaml` and expand `{{ref.*}}` / `{{term.*}}` macros centrally.
* **Cons:** Breaks `srx-docgen`'s zero-dep `*.md`-only design and adds a third YAML parser alongside `srx-track::yaml` and `srx-research::yaml`.
* **Decision:** Rejected. Parse `pitch/deck.yaml` inside `srx-site` (reusing existing YAML code) and write plain English directly on slides.

### Alternative F: Synthetic `Kokoro-82M` TTS Narration
* **Pros:** Produces repeatable narration without manual studio recording time.
* **Cons:** Requires clear provenance disclosure and must avoid `GPL-3.0` `espeak-ng` linkage.
* **Decision:** Permitted by explicit maintainer override under the zero-`GPL` rule. Local open-weight `Kokoro-82M` INT8 (`Apache-2.0`) narration ships only with explicit `narration_source` disclosure; `espeak-ng` remains forbidden.

---

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| **SEC Rule 502(c) general solicitation via `/investors/` or linked docs** | Medium | High | `PITCH_SOLICITATION_TERM` lint (`\bSAFE\b` + phrases), informational disclaimer, Legal Scope Note, and counsel review gate before launch. |
| **Cloudflare Scrape Shield injects `email-decode.min.js`** | High | Medium | Wrap emails in `<!--email_off-->`, enforce check in `srx-site/src/verify.rs`, and verify via bounded `GET` in `website.yml`. |
| **Cross-doc drift (`7` vs. `8` tools, `MIT` vs. `Apache-2.0`, `M0` ban)** | High | Medium | Reconcile all seven strategic docs plus `diligence.md` and `portal.md` in one atomic Wave 1 PR. |
| **Wave 1 SVGs break `srx-site` security or contrast rules** | Low | Medium | Sanitize SVGs (`width`/`height` ints, zero `<script>`/external URLs), reuse `brand/tokens.toml` WCAG AA `4.5:1` pairs, and test mobile `390px`. |
| **Wave 2 scope creep starves `Checkpoint 0C`** | Medium | High | Lock Wave 2 behind `Checkpoint 0C` completion and explicit investor demand. |

---

## Non-Functional Requirements

* **Security & Privacy:** `0 B` JS, `0 B` WASM, `0` cookies, `0` Web Storage, `0` external origins, `0` `<iframe>`/`<form>` elements, `script-src 'none'`, `connect-src 'none'`, `form-action 'none'`.
* **Performance & Size:** `/investors/index.html` below `PAGE_GZIP_HARD_CAP` (`153_600` bytes gzip); SVGs externalized with integer `width`/`height` attributes; native OS font stack (`0 B` font downloads).
* **Determinism & Hygiene:** Zero wall-clock timestamps (`facts.git_sha` only), zero binary files in Git (`BANNED_EXTS`), bit-for-bit reproducible `srx-site` output.
* **Accessibility:** WCAG AA `4.5:1` contrast, `Cmd+F` searchable DOM (no `display: none` carousels), `scroll-snap-type: y proximity` disabled on mobile/`details[open]`, `hero_alt` on every SVG, and `16:9` print PDF.

### Strategic Framework Delegation

| Framework (`AGENTS.md` §3) | Owning Document | Residual Scope in `pitch.md` |
| :--- | :--- | :--- |
| `SWOT Analysis` | [sharbh.md](./sharbh.md) and [business.md](./business.md) | Solo-founder bandwidth between deck polish and `0C`. |
| `STRIDE Threat Model` | [sharbh.md](./sharbh.md) and [business.md](./business.md) | Scrape Shield JS injection and solicitation-term leakage. |
| `Competitive Positioning and TCO` | [sharbh.md](./sharbh.md) and [business.md](./business.md) | Zero-JS static deck vs. hosted SaaS deck tools. |
| `JTBD, Personas, and Switching Costs` | [gtm.md](./gtm.md) and [business.md](./business.md) | Pre-seed angel scan flow (`CUJ 1`–`CUJ 3`). |
| `FMEA` | [business.md](./business.md) | See `Risks and Mitigations` above. |
| `GTM Strategy` | [gtm.md](./gtm.md) | Inbound `/investors/` URL hygiene (`M0`–`M1`). |

---

## Detailed Implementation Plan

Only **Wave 1** is active below (`0` new crates, `0` Pages media, `0` new submodule routes). `design/README.md` already registers `./pitch.md`.

### Target Files to Create or Modify

#### 1. `design/venture.md`, `design/business.md`, `design/narrative.md`, `design/diligence.md`, `design/portal.md`, `design/sharbh.md`, and `README.md` (Modify)
* **Type / Scope:** Strategic documentation reconciliation (`SharbhDev/sharbh`).
* **Proposed Changes:**
  * Update scope-split tables in `business.md`, `venture.md`, and `narrative.md` to the **Seven-Document Strategic Scope Split** (including `./pitch.md` and `./narrative.md`).
  * Narrow the `M0` pitch-deck ban in `venture.md` (`L67`) and `narrative.md` (`L68`) to allow this minimal zero-JS informational thesis page. Update `diligence.md` phrasing (`without a slide deck`) to note the optional `sharbh.dev/investors/` page.
  * Fix `srx-font` classification consistently: `venture.md` classifies `12` excluded crates (`9` standalone tool crates including `srx-pitch` + `3` non-tool packages). Sync `business.md` and `portal.md` to match root `Cargo.toml`.
  * Sync `portal.md` (`38 + 3 + 0 + 3 = 44` partition, `11` theme families, `Apache-2.0` license) and update stale `MIT` core mentions in `narrative.md` and `sharbh.md` to `Apache-2.0`. Add `pitch/README.md` link to root `README.md`.

#### 2. `pitch/README.md`, `pitch/deck.yaml`, and `pitch/assets/slide-01.svg`..`slide-10.svg` (Create)
* **Type / Scope:** Canonical Wave 1 text and vector source (`SharbhDev/sharbh`).
* **Proposed Changes:**
  * Create `pitch/README.md` with ASD-STE100 header, pre-incorporation notice, disclaimer, Legal Scope Note, `https://sharbh.dev/investors/` link, and `investors@sharbh.dev`.
  * Create `pitch/deck.yaml` with `10` ordered slides across the `6` layouts in Technical Plan §2, `id: "labs"` on the Trika slide, plain English on canvas, `hero_alt` text, and `diligence_refs` using `/docs/guides/<slug>/`.
  * Create `10` sanitized `Register A` SVGs (`width`/`height` integers, `brand/tokens.toml` palette, zero `<script>`, zero external URLs) under `pitch/assets/`.

#### 3. `crates/srx-docgen/src/check.rs` and `crates/srx-docgen/tests/docgen.rs` (Modify)
* **Type / Scope:** Zero-dependency documentation and Reg D linter.
* **Proposed Changes:**
  * Add `"pitch"` to `HEADER_DIRS` (checks `pitch/README.md` only).
  * Add exact path `"pitch/README.md"` to `PUBLIC_DOCS` and `STYLE_STRICT_DOCS`.
  * Extend `check_public_jargon_text()` with `PITCH_SOLICITATION_TERM`: case-sensitive `\bSAFE\b` plus the case-insensitive phrase list in Technical Plan §4.
  * Add pass and fail unit tests proving `"memory-safe"`, `"type-safe"`, `"fail-safe"`, and `"CVD-safe"` pass while `"SAFE"`, `"valuation cap"`, `"convertible note"`, and `"seed round"` fail.

#### 4. `crates/srx-site/assets/pitch.css` (Create) and `crates/srx-site/src/{ingest.rs,theme.rs,routes.rs,verify.rs}` (Modify)
* **Type / Scope:** Zero-JS `sharbh.dev/investors/` deck, SVG staging, and verifier checks.
* **Proposed Changes:**
  * `ingest.rs`: Load `pitch/deck.yaml` with existing `srx-track::yaml` (or `srx-research::yaml`) into `SiteData`; validate `layout`, `epistemic_tier`, `hero_alt`, and `diligence_refs`.
  * `assets/pitch.css` (Create) and `theme.rs`: Embed `pitch.css` via `include_str!("../assets/pitch.css")`, write `out/assets/pitch.css`, copy `pitch/assets/slide-*.svg` to `out/assets/pitch/`, and reuse existing FNV-1a `?v=<12-hex>` cache-busting (no wildcard `immutable` header).
  * `routes.rs`: Map `pitch/README.md -> /investors/` in `build_doc_route_map()` (for link rewriting). Emit `/investors/index.html` inside `build_website()` only (omit on `gh-pages`). Attach `pitch.css` conditionally inside `page_shell()` when `route == "/investors/"`. Add `Investors` inside `footer_labs_li` (`L589–594`, `SiteTarget::Website` only). Render the disclaimer, Legal Scope Note, `scroll-snap-type: y proximity`, `#memo-toggle:checked ~ .deck` (no `:has()`), `@page { size: 16in 9in; margin: 0; }` + `break-after: page`, `85% / 15%` Provenance Rail, `<details>` `diligence_refs`, and `<!--email_off-->investors@sharbh.dev<!--/email_off-->`.
  * `verify.rs`: Register `assets/pitch.css` in `check_duplicate_keyframes`. Add an `<!--email_off-->` / unguarded-email check inside `verify_site()` (mirroring `shulni/crates/sn-site/src/verify.rs` `L207–212`). Existing `<script>`, `style="`, `src="`, and `PAGE_GZIP_HARD_CAP` (`153_600` bytes gzip) checks run automatically.

#### 5. `crates/srx-xtask/src/validate.rs` (Modify)
* **Type / Scope:** Clean-room binary-asset guard.
* **Proposed Changes:**
  * Add `"pptx"`, `"mp4"`, `"webm"`, `"opus"`, `"mp3"`, and `"wav"` to `BANNED_EXTS` (`L265`).
  * Update the error message (`L275–279`) so it mentions PDF, font, deck, audio, and video binaries. Keep `SKIP_DIRS` unchanged.

#### 6. `shulni/` and `prangri/` Upstream PRs Plus Pointer Updates (Modify)
* **Type / Scope:** Minimal cross-origin links (zero new routes, zero `ci.yml` route edits, zero `pitch/` directories).
* **Proposed Changes:**
  * `shulni`: Add one footer link (`Investors` -> `https://sharbh.dev/investors/#labs`) in `shulni/crates/sn-site/src/routes.rs` and one link line in `shulni/README.md`.
  * `prangri`: Add one footer link (`Investors` -> `https://sharbh.dev/investors/#labs`) in `prangri/crates/pn-site/src/prangri/routes.rs` and one link line in `prangri/README.md`.
  * Update `shulni` and `prangri` submodule pointers in `SharbhDev/sharbh` after upstream checks pass.

#### 7. `.github/workflows/website.yml` (Modify)
* **Type / Scope:** Path trigger and live body smoke check.
* **Proposed Changes:**
  * Add `"pitch/**"` to `on.push.paths`.
  * Add a bounded `GET` (`curl -fsSL`) smoke check on `https://sharbh.dev/investors/` confirming HTTP `200` and zero `email-decode.min.js` or `data-cfemail` in the HTML body. (Leave `pages.yml` unchanged because `gh-pages` omits `/investors/`.)

### Verification Plan

* `cargo xtask docs check` — confirms headers, `DESIGN_INDEX_MISSING`, `pitch/README.md` strict rules, and links.
* `cargo xtask validate` — confirms `BANNED_EXTS` rejects `.pdf`, `.pptx`, `.mp4`, `.webm`, `.opus`, `.mp3`, `.wav`, and font binaries outside `SKIP_DIRS`.
* `cargo test --manifest-path crates/srx-docgen/Cargo.toml` — verifies `PITCH_SOLICITATION_TERM` pass (`memory-safe`, `type-safe`, `fail-safe`) and fail (`SAFE`, `valuation cap`, `convertible note`, `seed round`) cases.
* `cargo test --manifest-path crates/srx-site/Cargo.toml` and `cargo xtask site check --verify-target gh-pages --verify-target website` — verifies `0 B` JS, `0` inline `style=`, `<!--email_off-->` enforcement, `Register A` SVGs, `<= 150 KiB` gzip `/investors/`, valid `/docs/guides/*` links, and omitted `/investors/` on `gh-pages`.
* Post-deploy `website.yml` smoke check — bounded `GET` on `https://sharbh.dev/investors/` confirms HTTP `200` and zero `email-decode.min.js` / `data-cfemail`.

---

## Wave 2 Media Pipeline and Signed Release Lane (Active)

Wave 2 is active by explicit maintainer override of the `Checkpoint 0C` gate. Every locked technical guardrail remains enforced:

* **License wall:** Zero `MPL-2.0` (`resvg`, `usvg`, `svg2pdf`), `GPL`, or `LGPL` (`ffmpeg`, `espeak-ng`) crates. Standalone `crates/srx-pitch` uses `[workspace]`, `version = "0.0.1"`, `edition = "2024"`, `rust-version = "1.92.0"`, `license = "Apache-2.0"`, `unsafe_code = "forbid"`, `srx_research::sha256::sha256_hex`, and `flate2` (`default-features = false, features = ["rust_backend"]` + `flate2::Crc`). `TOOL_CRATES` counts `9` tools, wired in `crates/srx-xtask/src/main.rs`, `dispatch.rs` `shared_files`, and `docs.yml` (`docgen-and-scripts` and `supply-chain`).
* **Fonts, script, and audio:** `pitch/script.yaml` holds canonical narration and WebVTT cue timings matched 1:1 with `pitch/deck.yaml`. Stage `srx-font` TTFs at build time into `.srx/pitch-cache/fonts/` (pinned by SHA-256) with glyph-coverage checks (zero `.ttf` in Git). Accept founder-recorded audio or local open-weight `Kokoro-82M` INT8 (`Apache-2.0`) synthesis via external `Interop` `kokoro-tts` with explicit `narration_source` disclosure. Key clips by `slide_id + script_sha256`; normalize clips to `48 kHz` mono PCM WAV and sync slide durations and WebVTT cues via `ffprobe`; render `.mp4` from timeless hero frames (no baked `{{facts.*}}`).
* **Media delivery and limits:** Keep `.pptx` and standalone `.pdf` on GitHub Releases only (serve only `.mp4`, `.m4a`, `.opus`, `.vtt`, and `.png` posters from Cloudflare Pages). Enforce **one** hard ceiling: `<= 8 MiB` raw per Pages media file (fail closed in `collect_deploy_bundle()` / `plan_upload_batches()` via `read_regular_bytes_capped` under `MAX_BATCH_BYTES = 12 MiB`). Encode CFR H.264 (`-r 2 -fps_mode cfr -g 4 -profile:v main -level 4.0 -pix_fmt yuv420p -movflags +faststart`), list `.m4a` before `.opus`, set `<track kind="captions" srclang="en" label="English" default>`, set `preload="none"` + `poster`, and check `poster=` in `verify.rs`. Include `.pptx` `<p:cNvPr descr="...">` and PDF `/Alt` tags.
* **Headers, release lane, and rollback:** Update both `WEBSITE_HEADERS_BASE` and `WEBSITE_HEADERS_ARCADE` with `! Content-Security-Policy` (`media-src 'self'`) on `/investors/*` and `! Cache-Control` (`immutable`) strictly on `<sha256>-*` files under `/assets/pitch/media/*`. In `website.yml`, replace `gh release view` with filtered `gh release list`, ignore `pitch-*` during `EVENT_NAME=release`, no-op when `pitch/release.yaml` is absent, verify `ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file` + `sha256sums_digest` + `sha256sum -c` + monotonic `r<N>`, wire `--pitch-media-dir` in `theme.rs::write_theme_and_assets()`, and verify HTTP `206` via `GET -H "Range: bytes=0-1"`. Roll back a published deck release by reverting `pitch/release.yaml` (`git revert <commit>`) and pushing to `main`; `website.yml` then redeploys the previous release or clean Wave 1 view.

---

## Research Evidence Base

Relation legend: `adopt` = use directly; `counterpoint` = empirical limit for stop-loss rules.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds the Act-1 policy-confinement thesis presented to angels and CISOs. |
| Debenedetti et al., *Defeating Prompt Injections by Design* (CaMeL) (2025), [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds capability isolation separating Sharbh from prompt-only agent wrappers. |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Grounds fail-closed `0 B` JS static-site boundaries and minimal-privilege defaults. |
| Cassano et al., *MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation* (IEEE TSE 2023), [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/tse.2023.3267446) | `counterpoint` | [agents](../research/agents.md) | Shows lower LLM code-gen accuracy on non-mainstream languages, motivating `90/10` priority and `ADR-0009` stop-loss gates for `Shulni` and `Prangri`. |

---

*Drafted with EGM*
