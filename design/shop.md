# Sharbh Community Merchandise Store (`sharbh.shop`)

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed (Staged — Zero Live Infrastructure)
* **Date:** 2026-12-24
* **Standard:** ASD-STE100 Issue 9
* **References:** [Business Model](./business.md) | [Dedicated Platforms](./platforms.md) | [Verbal Identity Kit](./voice.md) | [Narrative Playbook](./narrative.md) | [Release Roadmap](./roadmap.md) | [Sovereignty](./sovereignty.md) | [Web Platform](./portal.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Trademark Policy](../TRADEMARKS.md) | [Print Vector Pack](../brand/print/README.md)

---

## Overview

This document defines the architecture, legal boundaries, security gates, and catalog rules for **Sharbh** community merchandise on **`sharbh.shop`**. It separates third-party checkout scripts and cookies completely from all `*.sharbh.dev`, `*.shulni.dev`, and `*.prangri.dev` origins.

During `VERSION 0.0.1`, zero DNS records, zero TLS certificates, and zero live checkout pages exist. Sharbh stages only this specification and a vendor-neutral artwork manifest (`brand/shop/catalog.yaml`). Developers already access free, personal-use Register A vector masters at `brand/print/` across all three repositories.

Paid public sales open only after **Checkpoint `0C`** ships signed runnable binaries, trademark and employer IP questions close, an operating entity incorporates, and physical samples pass quality checks. Phase 1 offers strictly **Sharbh** goods (`3–5` items) to stay aligned with [ADR-0020](../adr/0020-commercial.md) Decision 5.

## The Problem

Six constraints shape any community merchandise store for Sharbh:

1. **Same-site security risk:** A third-party checkout bound directly to `shop.sharbh.dev` runs opaque JavaScript on `eTLD+1 = sharbh.dev`. That script can toss `Domain=.sharbh.dev` cookies, bypass `SameSite` guards on future app origins, and violate the `0 B JS` posture of `sharbh.dev`.
2. **Pre-entity payout and tax friction:** An unincorporated founder based in India faces invite-only Stripe India export KYC, `15%–30%` US withholding tax, and `e-FIRA` compliance. Act-1 revenue should wait for an operating entity. Domestic Indian print vendors act as fulfillment factories rather than a Merchant of Record (`MoR`), triggering interstate GST registration from the first rupee.
3. **Policy boundary for Act-2 pillars:** [ADR-0020](../adr/0020-commercial.md) Decision 5 prohibits paid `Shulni` and `Prangri` SKUs before `M4` (`G0`, `G2`, and `G14`) records a `Measured` pass. Launching paid Act-2 gear early breaks the `90/10` priority rule and risks orphan stores if Track B stops.
4. **Trademark and prefix exposure:** Planned filings cover Nice Classes 9 and 42 only. Apparel, mugs, and stickers require Classes 25, 21, and 16. Pending reviews (`OQ-S3(a)` employer IP waiver and `OQ-S3(b)` counsel review) must close before commercial merchandise sales start. Unfiltered diagrams leak `srx`/`srxd`/`.sn` prefixes and unmeasured target budgets.
5. **Broken print assets and unit economics:** Screen icons use translucent radial glows, dark squircle backgrounds, and white strokes that fail cotton printing. A flat `+5%–15%` margin buffer loses money after international payment fees, foreign-exchange spreads, and a single chargeback or replacement order.
6. **Global customs shock and credibility:** Shipping US or EU physical stickers to India adds `40%–77%` import duties and courier KYC delays. Launching paid merchandise before runnable signed software exists damages developer trust.

## Goals

* **Zero cookie and script blast radius:** Bind third-party checkout solely to **`sharbh.shop`** (off-`eTLD+1`). Keep every `*.{sharbh,shulni,prangri}.dev` origin at `0 B JS`, zero cookies, and zero third-party CNAMEs.
* **Preserve `ADR-0020` Decision 5:** Limit Phase 1 paid goods strictly to `3–5` timeless **Sharbh** Register A items (one dark heavyweight tee, one ceramic mug, one die-cut vinyl sticker pack, and an optional dot-grid journal if one plant ships all items). Keep `Shulni` and `Prangri` on free `brand/print/` packs until `M4` passes.
* **Enforce code before merch:** Gate `launch_state: live` mechanically on the `SSHSIG`-verified `--release-manifest` for **Checkpoint `0C`** (`sharbh.dev/downloads/`), plus legal, entity, payout, sample, and security sign-offs.
* **Protect solo-maintainer economics and privacy:** Run Phase 1 through one **`Interop`** MoR (Fourthwall after entity KYC passes, or Cotton Bureau fallback) with floor-protected margin (`max((base + fee) * 1.10, base + $2.50)` or `25%–35%` gross margin) and `100%` MoR-operated buyer support.
* **Zero binaries in Git:** Reference existing `brand/print/*.svg` masters from vendor-neutral `brand/shop/catalog.yaml` with zero live prices, zero stock counts, zero `.png`/`.pdf` files, and zero font binaries committed to Git.
* **Free global flat goods:** Keep personal-use sticker and print masters free under `TRADEMARKS.md` so developers in India and other high-duty regions print locally at `0%` customs.

## Non-Goals

* Sharbh does not build custom shopping carts, checkout forms, accounts, or inventory software inside `srx-site`, `sn-site`, or `pn-site`.
* Sharbh does not run static SKU, price, or mockup catalog fronts on `shop.shulni.dev` or `shop.prangri.dev`.
* Sharbh does not sell paid `Shulni` or `Prangri` merchandise before `M4` records a `Measured` pass.
* Sharbh does not integrate domestic India print-on-demand (`POD`) vendors, cash-on-delivery (`COD`), or Geo-IP routing in Phase 1.
* Sharbh does not use Printful, Printify, or Shopify as the Phase 1 seller stack because Sharbh would become the legal Merchant of Record.
* Sharbh does not print Register B mythic artwork, `srx`/`srxd`/`sn`/`pn`/`` `prx` `` prefixes, or unmeasured `budgets-*.svg` diagrams on physical goods.
* Sharbh does not commit `300 DPI` PNG rasters, PDF proofs, or product mockup JPEGs to Git, and does not add runtime crates to the frozen `44`-crate workspace.
* Sharbh does not provision `sharbh.shop` DNS records, TLS certificates, or a public MoR storefront during `VERSION 0.0.1`.

## Open Questions

* **OQ-SH1 (`OQ-S3(a)` Employer IP Waiver):** Obtain written employer IP waiver for founding commits listed in [Sovereignty](./sovereignty.md) before any commercial merchandise revenue starts.
* **OQ-SH2 (`OQ-S3(b)` Trademark & Nice Classes 16, 21, 25):** Complete counsel review for India Trade Marks Act Section 9(2)(b) alongside knock-out searches in Nice Class 25 (apparel), Class 21 (mugs), and Class 16 (stickers and journals).
* **OQ-SH3 (Gate M0 Payout Rail Smoke Test):** After operating entity incorporation, verify end-to-end payout KYC with **Fourthwall** (Stripe Connect export onboarding) or activate **Cotton Bureau** (PayPal, Payoneer, or wire) as the fallback `Interop` MoR.
* **OQ-SH4 (Single-Facility Shipping Audit):** Confirm on the selected MoR whether tee, mug, sticker pack, and dot-grid journal ship from one plant or split into multiple parcels with stacked shipping fees. Drop the dot-grid journal from Phase 1 if it forces an extra split parcel.
* **OQ-SH5 (India Shipping Policy at Launch):** Decide at Checkpoint `0C` whether `sharbh.shop` blocks Indian delivery addresses (with a link to free local-print vector packs) or requires explicit pre-checkout customs acknowledgment (`40%–77%` import duties).

## Critical User Journeys (CUJs)

### CUJ 1: Developer Prints Free Local Stickers at Zero Duty (`VERSION 0.0.1` Active Today)

* **Given:** A developer in India, Europe, or Latin America visits `sharbh.dev/brand/#print-pack` (or the equivalent `shulni.dev` / `prangri.dev` page).
* **When:** The developer reads the [Trademark Policy](../TRADEMARKS.md) personal-use carve-out and downloads unmodified `sticker-diecut.svg`, `mark-dark.svg`, or `mark-light.svg`.
* **Then:**
  * The developer prints the file at a local print shop for `$2–$4` with `0%` import duty and zero third-party cookies.
  * Unmodified personal and free non-profit meetup distribution complies with `TRADEMARKS.md`.
  * Commercial resale and modified marks remain prohibited without written approval.

### CUJ 2: Post-`0C` Developer Buys Sharbh Register A Gear on `sharbh.shop`

* **Given:** Checkpoint `0C` shipped `SSHSIG`-verified binaries, all hard gates passed, and `launch_state: live` is active.
* **When:** A developer clicks the `Shop` link on `sharbh.dev` after reading the third-party checkout and cookie notice.
* **Then:**
  * The link (`rel="noopener noreferrer"`) leaves `sharbh.dev` (preserving `0 B JS` and zero cookies) and opens `sharbh.shop`.
  * Each product page shows the MoR privacy notice, billing descriptor, shipping origin, duties policy, made-to-order no-size-return warning, garment GSM or mug volume, and both `cm` and `in` measurements.
  * The MoR handles payment, sales tax or VAT, fulfillment, reprints for misprints, and buyer support.

### CUJ 3: Maintainer Executes Pre-Launch Sample QC, Release Flip, and Weekly Probe

* **Given:** All legal (`OQ-SH1`, `OQ-SH2`), entity, and payout (`OQ-SH3`) gates closed, and Checkpoint `0C` binaries passed `SSHSIG` verification.
* **When:** The maintainer generates `300 DPI` sRGB PNG masters into gitignored `dist/shop/`, uploads them to `sharbh.shop`, completes physical sample checks (`3`-wash shirt test, `3`-dishwasher mug test, `<= 1 mm` sticker cut), records receipts in `brand/shop/catalog.yaml`, and sets `launch_state: live`.
* **Then:**
  * CI verifies `--release-manifest` signature validity and `launch_state: live` before it renders the `Shop` navigation link on `sharbh.dev`.
  * Weekly CI probes confirm zero `Domain=.sharbh.dev` cookies, zero ad pixels on `sharbh.dev`, and `HTTP 200` status on every active SKU URL.

### CUJ 4: Maintainer Triggers Kill Switch or Post-`M4` Pillar Unlock

* **Given:** Either a trademark dispute, MoR outage, or privacy-pixel regression occurs — or `Shulni`/`Prangri` later records a `Measured` pass at `M4`.
* **When:** For an incident, the maintainer flips `launch_state: staged` in `brand/shop/catalog.yaml`, pushes the change, and pauses the MoR storefront. For `M4`, the maintainer enables Act-2 collections in `catalog.yaml` and optional `302`/`307` redirects on `shop.shulni.dev` and `shop.prangri.dev`.
* **Then:**
  * For an incident, `sharbh.dev` removes the `Shop` link on the next static rebuild while `srx`, `srxd`, and free `brand/print/` packs stay unaffected.
  * For `M4`, new paid pillar collections point to `sharbh.shop` with explicit cross-pillar branding and zero changes to `*.shulni.dev` or `*.prangri.dev` cookie boundaries.

## Technical Plan (Architecture)

### 1. Off-`eTLD+1` Origin Isolation Topology

The third-party Merchant of Record (`MoR`) storefront binds exclusively to **`sharbh.shop`**. Because `sharbh.shop` sits on a separate registrable domain (`eTLD+1`) from `sharbh.dev`, `shulni.dev`, and `prangri.dev`, scripts or cookies on `sharbh.shop` cannot access `*.sharbh.dev`, `*.shulni.dev`, or `*.prangri.dev`.

Every `*.dev` origin keeps `0 B JS`, `0` cookies, `script-src 'none'`, `form-action 'none'`, and zero third-party CNAME records. Optional `shop.sharbh.dev` (and post-`M4` `shop.shulni.dev` / `shop.prangri.dev`) run strictly as `0 B JS` Cloudflare Pages HTTP `302` or `307` redirectors. Never emit HTTP `301`, which pins browser caches permanently.

```mermaid
flowchart LR
    Dev["Developer Browser"] --> Site["sharbh.dev (0 B JS, Zero Cookies)"]
    Dev --> Free["brand/print/ SVGs (0% Duty Local Print)"]
    Site -->|"rel=noopener noreferrer + Privacy Notice"| Shop["sharbh.shop (MoR Interop, Separate eTLD+1)"]
    Opt["shop.sharbh.dev (Optional 302/307 Redirector)"] -->|"No Cookies, No CNAME"| Shop
    Shop -->|"Tax, VAT, Fulfillment, Support"| Fulfill["Regional POD Plant"]
    Shulni["shulni.dev and prangri.dev (Free Vector Packs)"] -. "Post-M4 Measured Pass Only" .-> Shop
```

Every outbound link to `sharbh.shop` includes `rel="noopener noreferrer"` and preserves `Referrer-Policy: strict-origin-when-cross-origin`. Plain-English copy beside the link states that `sharbh.shop` runs third-party checkout scripts and cookies outside `sharbh.dev`.

### 2. Vendor-Neutral `brand/shop/catalog.yaml` Schema

`brand/shop/catalog.yaml` stores artwork provenance and print specifications only. It omits live prices, live stock counts, and buyer-facing cart logic. During `VERSION 0.0.1`, `launch_state` stays `staged`.

| Top-Level Key | Type | Purpose |
| :--- | :--- | :--- |
| `schema_version` | Integer | Starts at `1`. Rejects unknown fields in future validators. |
| `launch_state` | Enum | `staged` or `live`. Controls `Shop` navigation link visibility. |
| `checkout_origin` | HTTPS URL | Locked to `https://sharbh.shop`. |
| `release_gate` | Map | Names `milestone: "0C"` and `manifest_sig: "SHA256SUMS.sig"`. |
| `pillars` | List | Maps `sharbh` (`active_after_0c`), `shulni` (`gated_m4`), and `prangri` (`gated_m4`). |
| `skus` | List | Defines `id`, `pillar`, `master_svg` (`brand/print/*.svg`), `substrate`, `print_profile`, `sample_qc_receipt`, and `interop_bindings`. |

Rules for `brand/shop/catalog.yaml`:

* **Reuse existing print masters:** Point `master_svg` directly to `brand/print/mark-dark.svg`, `brand/print/mark-light.svg`, or `brand/print/sticker-diecut.svg`. Do not duplicate SVG files into `brand/shop/assets/`.
* **Separate print colors from UI tokens:** Keep `brand/tokens.toml` strictly for screen OKLCH and sRGB tokens. Store CMYK tolerances, Pantone targets, and garment blank codes inside `print_profile`.
* **Isolate vendor IDs (`Interop` tier):** Classify Fourthwall and Cotton Bureau strictly as `Interop`. Place vendor product IDs, regional SKU slugs, and shipping-plant flags solely inside `interop_bindings`.
* **Enforce floor-protected margin:** Document `margin_policy: max((base + fee) * 1.10, base + $2.50)` (or `25%–35%` gross margin) after operating entity incorporation.
* **Track sample proof per SKU:** Store date, tester, wash/dishwasher count, sticker cut offset (`<= 1 mm`), and commit SHA of the printed file inside `sample_qc_receipt`.

### 3. Pure-Rust Print Raster Pipeline and Artwork Linter

Third-party MoR uploaders reject raw SVGs and require sRGB transparent PNGs (`>= 150 DPI` at `3000x3600` to `4500x5400 px` for DTG apparel; `300 DPI` for mugs, stickers, and journals). Existing repository rules ban shell, Python, Node, and Inkscape scripts.

* **Existing PNG encoder (`srx-pitch`):** `crates/srx-pitch/src/png.rs` already exports `encode_rgba_png_with_dpi`, which embeds the PNG `pHYs` DPI chunk (`11811 px/m` for `300 DPI`) and rejects zero DPI.
* **Future rasterizer (outside `44` runtime crates):** When Checkpoint `0C` nears, an excluded pure-Rust tool crate may pair `resvg >= 0.43` (`MIT OR Apache-2.0`; older `MPL-2.0` releases are excluded) with `encode_rgba_png_with_dpi`. Output writes strictly to gitignored `dist/shop/`. Zero PNG rasters, PDF proofs, or font binaries enter Git.
* **Pre-upload artwork and copy linter:** Before any PNG leaves `dist/shop/`, automated checks confirm:
  1. Zero forbidden technical prefixes (`srx`, `srxd`, `sn`, `pn`, `` `prx` ``, `` `pg` ``) in artwork or product copy.
  2. Zero `Zone-2` mythic terms (`Sharabheshwara`, `Shulini`, `Pratyangira`, `Dakshinacara`, `Vamacara`, `Aghora`, `Mundamala`) in product names or prints.
  3. Zero unmeasured target budgets (`budgets-*.svg`, idle RAM claims, or crate-count labels) on physical goods.
  4. Binary alpha (`0%` or `100%` only) on DTG layers and outlined `<path>` typography (zero unembedded live `<text>`).
  5. SHA-256 digest of each uploaded PNG recorded against its source Git commit in `brand/shop/catalog.yaml`.

### 4. Mechanical Launch Gate and Contributor-First Smoke Test

Paid links never appear on `sharbh.dev` before signed software ships.

| Gate | Required Proof | Owner |
| :--- | :--- | :--- |
| **1. Signed Software** | Checkpoint `0C` headless `srx` CLI/TUI binary live on `sharbh.dev/downloads/`, verified by `SSHSIG` (`SHA256SUMS.sig` against `.srx/allowed_signers`). | CI (`srx-site`) |
| **2. Legal Clearance** | Written closure of `OQ-S3(a)` (employer IP waiver) and `OQ-S3(b)` (India Section 9(2)(b) + Nice Class 16/21/25 search). | Maintainer + Counsel |
| **3. Entity and Payout** | Operating entity incorporated, `EIN`/bank active, and Gate M0 payout smoke test green on Fourthwall or Cotton Bureau. | Maintainer |
| **4. Physical Sample QC** | Signed `sample_qc_receipt` for every Phase 1 SKU (`3` shirt washes, `3` mug dishwashes, `<= 1 mm` sticker cut, real photos). | Maintainer / US-EU Tester |
| **5. Security Probe** | Passing check confirming zero `Domain=.sharbh.dev` cookies, zero ad pixels on `sharbh.dev`, and `HTTP 200` on active SKUs. | CI Weekly Job |

Before public checkout flips on, Sharbh may run a capped **contributor-first smoke test** (`15–20` single-use `100%`-off codes for DCO-signed PR contributors) to verify real fulfillment and delivery across regions. Codes carry a disclosed zero-obligation thank-you note, never work-for-hire terms.

### 5. Operational Runbook, Privacy Probe, and Kill Switch

* **Weekly CI synthetic probe:** Fetches `sharbh.dev`, `sharbh.shop`, and each active SKU URL. Fails on any `Set-Cookie` targeting `.sharbh.dev`, any known ad or retargeting pixel domain on `sharbh.dev`, unexpected redirect loops, or `HTTP 404` / discontinued blanks.
* **Support routing:** Order status, taxes, shipping damage, and reprints route solely to the MoR portal. Artwork defect reports route to the project email protected inside `<!--email_off-->` markers.
* **Buyer-facing disclosure block:** Every SKU page displays the MoR legal billing descriptor, shipping origin, duties rule (`DDP` vs `DDU`), made-to-order no-size-return notice, material weight (GSM or `ml`/`oz`), and dual `cm`/`in` size tables.
* **Single-step kill switch:** Set `launch_state: staged` in `brand/shop/catalog.yaml`, push to `main`, and pause the `sharbh.shop` storefront in the MoR console. Next static build removes the `Shop` link from `sharbh.dev` with zero impact on `srx`, `srxd`, or free `brand/print/` packs.

---

## Strategic Analysis

### SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Off-`eTLD+1` `sharbh.shop` keeps `sharbh.dev` at `0 B JS` and zero cookies; free `brand/print/` SVGs already serve global buyers at `0%` duty; pure-Rust `pHYs` DPI PNG encoder already exists in `srx-pitch`. |
| **Weaknesses** | Pre-revenue (`0.0.1`) with zero entity, zero Gate M0 payout proof, and solo-maintainer bandwidth; physical samples to India add `40%–77%` duty and `2–4` week customs delay. |
| **Opportunities** | Community demand for laptop stickers and minimal workplace apparel; contributor thank-you codes double as live fulfillment QA; `M4` unlocks Act-2 pillar collections without new checkout code. |
| **Threats** | Nice Class 16/21/25 mark conflicts or India Section 9(2)(b) objections; silent MoR blank discontinuations or ad-pixel injections; split-factory shipping driving cart abandonment; "merch before code" backlash. |

* **SO:** Lead today with free local-print vector packs; open `sharbh.shop` strictly after signed `0C` binaries ship.
* **WO:** Use `100%` MoR-operated support, `<= 5` timeless SKUs, and a US/EU contributor tester to offset solo bandwidth and India sample customs.
* **ST:** Isolate checkout off-`eTLD+1`, lint artwork for forbidden prefixes and mythic words, and run weekly cookie/pixel/404 probes.
* **WT:** Hold DNS, TLS, and paid sales at `staged` until entity incorporation, `OQ-S3(a)/(b)`, and sample QC receipts all close.

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Lookalike store phishing buyers or misleading redirect from `shulni.dev` to `sharbh.shop`. | Link `sharbh.shop` exclusively from signed `sharbh.dev` (`rel="noopener noreferrer"`), display canonical store link in `TRADEMARKS.md`, and keep upfront cross-domain notices. |
| **Tampering** | Modified artwork uploaded to MoR or tampered `catalog.yaml` redirecting `Shop` links to an attacker domain. | Pin `checkout_origin` and PNG SHA-256 digests in `catalog.yaml` under SSH-signed commits; verify `SSHSIG` release manifest before rendering `Shop` nav links. |
| **Repudiation** | Disputed card charges or billing-descriptor confusion on bank statements. | Display exact MoR legal billing descriptor, itemized duties, and no-size-return notice before checkout; archive order/tax records inside MoR. |
| **Information Disclosure** | Third-party checkout cookies or ad pixels leaking user browsing from `sharbh.dev` to `sharbh.shop` or ad networks. | Separate `eTLD+1` (`sharbh.shop` vs `sharbh.dev`); enforce `Referrer-Policy: strict-origin-when-cross-origin`, zero JS on `sharbh.dev`, and weekly synthetic pixel/cookie audits. |
| **Denial of Service** | `Domain=.sharbh.dev` cookie-bombing (`HTTP 431`) or dangling CNAME takeover on `shop.sharbh.dev`. | No third-party CNAMEs on `*.sharbh.dev`; `shop.sharbh.dev` uses Cloudflare Pages `302`/`307` only when enabled; `launch_state: staged` kills outbound link immediately. |
| **Elevation of Privilege** | Compromised MoR account attempting `SameSite` CSRF against future `app.sharbh.dev` or `console.sharbh.dev`. | Disjoint `eTLD+1` blocks `SameSite` sharing completely; authenticated origins also mandate `__Host-` cookies and disjoint WebAuthn `rpId`. |

### Competitive Positioning and TCO

| Model | Seller of Record | Fixed Monthly Cost | Margin / Risk | Support Load | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`sharbh.shop` + Fourthwall (`Interop`)** | Fourthwall (MoR) | `$0` platform fee | Floor-protected (`>= $2.50` or `25%–35%`) | Low (MoR handles tax/reprints) | **Primary (post-entity Gate M0)** |
| **`sharbh.shop` + Cotton Bureau (`Interop`)** | Cotton Bureau (MoR) | `$0` platform fee | Apparel-focused; PayPal/wire payouts | Low (MoR handles tax/reprints) | **Fallback if Stripe India blocks** |
| **Free `brand/print/` Vector Pack** | None (user prints locally) | `$0` | `$0` revenue, `0%` customs duty | Zero | **Active now (`0.0.1`)** |
| **Printful / Printify + Shopify** | Sharbh (liability) | `$39+/mo` + tax tools | High GST/VAT/sales-tax compliance cost | High | **Disqualified (Phase 1)** |
| **Domestic India POD (Printrove / Qikink)** | Sharbh (interstate GST) | Entity + monthly GST filings | High `25%–40%` COD RTO risk | High | **Deferred (Phase 2)** |

### Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Job-to-be-Done | Friction Today | What Makes Them Trust `sharbh.shop` |
| :--- | :--- | :--- | :--- |
| **Global OSS Developer (India / LATAM / EU)** | Put a clean Sharbh/Shulni/Prangri sticker on a laptop without paying `40%–77%` duty. | Cross-border shipping exceeds sticker value; legal uncertainty on DIY prints. | Free unmodified `brand/print/` SVGs with explicit `TRADEMARKS.md` personal-use carve-out. |
| **Staff Engineer (Post-`0C` Adopter)** | Support an independent pure-Rust tool with minimal workplace-safe apparel or a mug. | Dislikes hype slogans, loud cartoons, and surprise privacy trackers. | Clean Register A mark-only items, transparent privacy handoff, and verified signed `0C` binaries. |
| **Security-Minded Buyer** | Check that merchandise does not weaken `sharbh.dev` privacy or funding posture. | Suspicious of third-party cookies and pre-code merch launches. | Separate `sharbh.shop` domain, `0 B JS` docs site, and plain-English third-party checkout notice. |
| **Lead Maintainer** | Offer community merch in under `1` hour/month without tax or support drag. | Solo focus belongs on `0C` and `v0.1.0`; Stripe India KYC and GST create overhead. | `Interop` MoR absorbs tax/VAT/reprints, `<= 5` timeless SKUs, and a single-step `launch_state` kill switch. |

Switching costs between MoR vendors stay low because `brand/shop/catalog.yaml` keeps artwork, print profiles, and SKU specs vendor-neutral, and `sharbh.shop` DNS points to the active MoR through one config switch.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Likelihood | Impact | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Fourthwall Stripe India KYC deadlock** | High | High | Gate M0 smoke test | Incorporate entity first; keep Cotton Bureau (PayPal/Payoneer/wire) pre-qualified as fallback. |
| **Nice Class 16/21/25 or §9(2)(b) objection** | Medium | High | `OQ-S3(b)` counsel search | Block `launch_state: live` until written clearance; use minimal geometric Register A marks only. |
| **DTG white-underbase halo / faded print** | Medium | Medium | Physical `3`-wash sample test | Enforce binary alpha in `brand/print/*.svg`, `300 DPI` `pHYs` PNGs, and mandatory `sample_qc_receipt`. |
| **Split-factory stacked shipping fees** | High | Medium | Single-facility cart test | Confirm one-plant fulfillment per SKU before launch; drop dot-grid journal if it splits parcels. |
| **MoR injects ad pixel or drops blank SKU** | Medium | Medium | Weekly CI synthetic probe | Alert on unexpected domains/404s; disclose third-party scripts on `sharbh.shop`; pause or replace SKU. |
| **"Merch before code" reputational hit** | Low | High | Mechanical CI `--release-manifest` gate | Do not render `Shop` link or provision public DNS before signed Checkpoint `0C` ships. |

### Go-to-Market (GTM) Strategy

| Stage | Trigger | Merch Surface | Distribution Channel |
| :--- | :--- | :--- | :--- |
| **Stage 0 (`0.0.1` Active Today)** | Immediate | Free Register A `brand/print/` packs across all `3` repos (`0%` duty local print). | `sharbh.dev/brand/#print-pack`, `shulni.dev/brand/#print-pack`, `prangri.dev/brand/#print-pack`, `TRADEMARKS.md`. |
| **Stage 1 (Pre-Launch Smoke Test)** | Checkpoint `0C` + entity + `OQ-S3(a)/(b)` + sample QC | `15–20` single-use contributor thank-you codes (unlisted `sharbh.shop` collection). | Direct DCO contributor outreach; feeds real photos and delivery QA back to `catalog.yaml`. |
| **Stage 2 (Phase 1 Public Launch)** | Smoke test green + probe passing | `3–5` Sharbh Register A SKUs on `sharbh.shop` (floor-protected margin, `100%` MoR support). | Static `Shop` link on `sharbh.dev` + release notes + optional `shop.sharbh.dev` `302`/`307` redirect. |
| **Stage 3 (Post-`M4` Expansion)** | `M4` (`G0`/`G2`/`G14`) `Measured` pass | Add `Shulni` and `Prangri` collections on `sharbh.shop` + optional `302`/`307` redirects. | Pillar `/brand/` pages; zero cookie or script changes on `*.shulni.dev` or `*.prangri.dev`. |
| **Stage 4 (Optional India Domestic POD)** | Verified demand + GST-registered entity or Seller-of-Record partner | Prepaid-only India regional adapter (zero COD). | Listed as separate regional `interop_bindings` block inside `brand/shop/catalog.yaml`. |

## Alternatives Considered

### Alternative A2: Direct CNAME on `shop.sharbh.dev` Plus `302` Redirects on Pillar Subdomains

* **Pros:** Keeps `shop.sharbh.dev` in the browser address bar during checkout and avoids registering a separate domain.
* **Cons:** Places third-party MoR JavaScript and cookies inside `eTLD+1 = sharbh.dev`. Enables `Domain=.sharbh.dev` cookie tossing (`HTTP 431` DoS), downgrades `SameSite` CSRF boundaries for future `app.sharbh.dev` and `console.sharbh.dev`, forces Grey-Cloud DNS (blocking Cloudflare Access and rules), and creates dangling-CNAME takeover risk.
* **Reason for Rejection:** Rejected by author: security isolation requires a separate registrable domain (`sharbh.shop`), consistent with the off-`eTLD+1` rule in [Dedicated Platforms](./platforms.md).

### Alternative A3: `0 B JS` Static SKU Catalog Fronts on `shop.shulni.dev` and `shop.prangri.dev`

* **Pros:** Offers emerald and sapphire pillar browsing before redirecting to checkout.
* **Cons:** Breaks `verify.rs` external image bans unless product mockups enter Git, creates dual-source-of-truth drift for live prices, stock, and VAT, breaks buyer cart expectations, and adds template maintenance across three site crates.
* **Reason for Rejection:** Rejected by author: zero duplicated commerce catalogs inside `srx-site`, `sn-site`, or `pn-site`; `brand/shop/catalog.yaml` stays artwork-only.

### Alternative B1: Policy Stub Only During `VERSION 0.0.1`

* **Pros:** Takes five lines in `design/business.md` and `design/platforms.md`, with zero spec or YAML maintenance before Checkpoint `0C`.
* **Cons:** Loses settled security, legal, and print-pipeline decisions captured during brainstorm review, and leaves no staged `catalog.yaml` schema ready when `0C` arrives.
* **Reason for Rejection:** Rejected by author: author `design/shop.md` and staged `brand/shop/catalog.yaml` now while provisioning zero DNS, TLS, or binary assets.

### Alternative C2: Full Trinity Paid Catalog at Launch (Amend `ADR-0020` Decision 5)

* **Pros:** Offers paid `Shulni` and `Prangri` goods on day one in one storefront.
* **Cons:** Directly contradicts [ADR-0020](../adr/0020-commercial.md) Decision 5 and `design/business.md` §8, triples print and physical sample QC cost (`$600–$1,000`), weakens `90/10` focus, and creates orphan SKUs if Track B stops.
* **Reason for Rejection:** Rejected by author: keep Phase 1 strictly `Sharbh`-only until `M4` records a `Measured` pass; `Shulni` and `Prangri` already offer free `brand/print/` packs.

### Alternative D1: Pre-Entity `$0` Creator-Margin Pass-Through

* **Pros:** Avoids personal payout KYC, US withholding tax, and `e-FIRA` records before entity incorporation.
* **Cons:** Generates `$0` margin to fund physical QA samples or contributor smoke-test codes, and depends on unverified MoR support for `$0`-payout accounts without Stripe Connect onboarding.
* **Reason for Rejection:** Rejected by author: gate paid checkout behind operating entity incorporation plus floor-protected margin.

### Alternative D3: Flat `+5%–15%` Markup Over Base POD Cost

* **Pros:** Sounds low-cost and buyer-friendly on stickers and tees.
* **Cons:** Loses money after international card fees (`4.4% + $0.30 + 1%–2% FX`), USD-to-INR payout spreads (`2%–3.5%`), and withholding tax; one `$15` chargeback or `$22` replacement erases `10–15` orders.
* **Reason for Rejection:** Rejected by author: use floor-protected margin (`max((base + fee) * 1.10, base + $2.50)` or `25%–35%` gross margin).

### Alternative E: Non-MoR Stack (Printful, Printify, or Shopify)

* **Pros:** Broad blank catalogs, API flexibility, and India/global fulfillment connectors.
* **Cons:** Makes Sharbh the legal Seller and Merchant of Record, forcing global sales tax, EU VAT, and multi-jurisdiction filing overhead plus `$39+/mo` fixed SaaS fees.
* **Reason for Rejection:** Rejected by author: Phase 1 mandates a true `Interop` MoR (Fourthwall or Cotton Bureau) that absorbs tax, VAT, chargebacks, and reprints.

### Alternative F: Phase 1 Domestic India POD and Cash-on-Delivery

* **Pros:** Removes `40%–77%` import duties and courier KYC for Indian buyers.
* **Cons:** Domestic Indian POD vendors act as fulfillment factories rather than MoRs, triggering interstate GST registration from the first rupee, monthly GSTR-1/3B filings, Legal Metrology MRP labels, and `25%–40%` COD return-to-origin losses.
* **Reason for Rejection:** Rejected by author: serve Indian sticker demand today with free `brand/print/` packs at `0%` duty; defer domestic India POD to Phase 2 under prepaid-only checkout after entity GST setup or written Seller-of-Record confirmation.

---

## Non-Functional Requirements

* **Security and Privacy:**
  * All `*.{sharbh,shulni,prangri}.dev` origins stay at `0 B JS`, `0 B WASM`, `script-src 'none'`, `form-action 'none'`, and zero cookies.
  * Checkout stays isolated on `sharbh.shop` (disjoint `eTLD+1`) with zero third-party CNAMEs on `*.dev`.
  * Every outbound link carries `rel="noopener noreferrer"` and preserves `Referrer-Policy: strict-origin-when-cross-origin`.
  * Weekly CI probe verifies zero `Domain=.sharbh.dev` cookies, zero ad pixels on `sharbh.dev`, and `HTTP 200` on active SKUs.
* **Print Quality and Gamut:**
  * Vector masters (`brand/print/*.svg`) use `100%` binary alpha, zero gradients, outlined `<path>` shapes, and dark/light substrate variants.
  * Exported PNGs use `300 DPI` sRGB with embedded PNG `pHYs` chunk (`11811 px/m`) via `crates/srx-pitch/src/png.rs`.
  * Every Phase 1 SKU holds a signed `sample_qc_receipt` (`3` shirt washes, `3` mug dishwashes, `<= 1 mm` sticker cut).
* **Bandwidth and Operations Cap:**
  * Limit Phase 1 catalog to `3–5` timeless SKUs and `< 1 hour/month` steady-state maintainer work.
  * Route `100%` of order, tax, shipping, and reprint tickets to the MoR portal.
* **Rollout and Kill-Switch Rollback:**
  * Keep `launch_state: staged` during `VERSION 0.0.1` with zero DNS/TLS provisioning.
  * Flipping `launch_state: staged` removes the `Shop` link from `sharbh.dev` on the next static rebuild in under `10` minutes, with zero impact on `srx`, `srxd`, or `brand/print/`.

### Future Improvements

* **Pure-Rust SVG-to-PNG batch CLI:** Package an excluded `resvg >= 0.43` (`MIT OR Apache-2.0`) tool paired with `encode_rgba_png_with_dpi` to rasterize `brand/print/*.svg` deterministically into `dist/shop/`.
* **Post-`M4` Pillar Collections:** Unlock `Shulni` and `Prangri` sections on `sharbh.shop` once `M4` (`G0`, `G2`, and `G14`) records a `Measured` pass.
* **Phase 2 Prepaid India Adapter:** Add regional `interop_bindings` inside `brand/shop/catalog.yaml` only after written Seller-of-Record B2C GST invoice confirmation or an India GST-registered entity exists.

## Detailed Implementation Plan

All changes in this phase stay strictly documentation and staged metadata. Create zero DNS records, zero TLS certificates, zero MoR storefront accounts, zero runtime crates, and zero binary PNGs, PDFs, or font files in Git.

### Target Files to Create or Modify

#### 1. `design/shop.md` (Create)

* **Type / Scope:** Technical design specification (ASD-STE100 Issue 9, all 6 mandatory strategic frameworks).
* **Proposed Changes:** Promote finalized `design_draft.md` into `design/shop.md` with exact Sharbh bullet header (`Author`, `Version: 0.0.1`, `Status`, `Date`, `Standard`, `References`), Mermaid origin-isolation diagram, `brand/shop/catalog.yaml` schema table, pure-Rust print pipeline rules, mechanical Checkpoint `0C` launch gate, operational runbook, 6 frameworks, rejected alternatives, NFRs, and this implementation plan. Omit unregistered `srx:sync` HTML markers and hardcoded ADR numbers.

#### 2. `brand/shop/catalog.yaml` (Create)

* **Type / Scope:** Vendor-neutral staged artwork and print-spec manifest (`REUSE.toml` already covers `brand/**` under `Apache-2.0`).
* **Proposed Changes:** Add YAML manifest with `schema_version: 1`, `launch_state: staged`, `checkout_origin: https://sharbh.shop`, `release_gate` (`milestone: "0C"`, `manifest_sig: "SHA256SUMS.sig"`), `margin_policy`, `pillars` (`sharbh` active after `0C`, `shulni` and `prangri` gated on `M4`), and `skus` (4 Phase 1 candidates: `sharbh-tee-dark`, `sharbh-mug-ceramic`, `sharbh-sticker-diecut`, and optional `sharbh-journal-dotgrid` marked conditional on single-facility shipping). Point every `master_svg` to existing `brand/print/*.svg`. Keep `sample_qc_receipt: pending` and `interop_bindings: {}` with zero live prices, zero stock counts, zero `srx`/`sn`/`pn`/`` `prx` `` prefixes, and zero mythic terms.

#### 3. `design/README.md` (Modify)

* **Type / Scope:** Design directory index (`check_design_index` in `srx-docgen`).
* **Proposed Changes:** Add one row linking `[shop.md](./shop.md)` with concise description covering off-`eTLD+1` `sharbh.shop` isolation, staged `brand/shop/catalog.yaml`, Checkpoint `0C` gate, and `ADR-0020` compliance.

#### 4. `design/platforms.md` (Modify)

* **Type / Scope:** Origin-isolation surface table (`§2`).
* **Proposed Changes:** Add a short note below the six-origin matrix stating that future community merchandise binds off-`eTLD+1` to `sharbh.shop` (`Interop` MoR, zero shared cookies or scripts with `*.sharbh.dev`) and optional `shop.sharbh.dev` serves strictly as a `0 B JS` `302`/`307` redirector after Checkpoint `0C`.

#### 5. `design/business.md` (Modify)

* **Type / Scope:** Commercial boundary cross-reference (`§7`).
* **Proposed Changes:** Add one concise bullet under `Web Surface Isolation` linking [shop.md](./shop.md), stating that Phase 1 community merchandise runs off-`eTLD+1` on `sharbh.shop`, opens after Checkpoint `0C` plus entity incorporation with floor-protected margin, and restricts Phase 1 SKUs to `Sharbh` to honor `§8` (`M4` gate for `Shulni` and `Prangri`).

#### 6. `design/voice.md` (Modify)

* **Type / Scope:** Scope boundary alignment (`Non-Goals`).
* **Proposed Changes:** Update Non-Goals bullet 1 to state that `brand/VOICE.md` excludes physical swag and video scripts, and direct physical merchandise specifications to [shop.md](./shop.md).

#### 7. `.srx/ste-glossary.toml` (Modify)

* **Type / Scope:** Controlled vocabulary Technical Names list.
* **Proposed Changes:** Insert `"Merchant of Record"`, `"Print-on-Demand"`, and `"Stock Keeping Unit"` in alphabetical order inside `technical_names`.

### Verification Plan

Run inside a dedicated Git worktree (`~/Knowledge/worktrees/sharbh-shop-design`):

* **Documentation & ASD-STE100 check:** `cargo xtask docs check` (must pass zero errors on `design/shop.md`, `design/README.md`, `design/platforms.md`, `design/business.md`, `design/voice.md`, and `.srx/ste-glossary.toml`).
* **Design check:** `cargo xtask design check` (must pass with zero new errors).
* **Track check:** `cargo xtask track check` (must confirm zero drift across workspace/crate freeze).
* **Repository validation:** `cargo xtask validate` (must confirm zero banned extensions, zero secrets, and valid `REUSE.toml` coverage on `brand/shop/catalog.yaml`).
* **Manual YAML & hygiene check:** Confirm `brand/shop/catalog.yaml` contains `launch_state: staged`, zero prices/stock counts, valid relative `master_svg` paths matching `brand/print/*.svg`, zero forbidden prefixes (`srx`, `srxd`, `sn`, `pn`, `` `prx` ``, `` `pg` ``), and zero mythic terms.
* **Git signature & clean tree:** Commit only the 7 owned paths via `git commit -s` (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>`, SSH-signed), verify `git log -n 1 --format=fuller --show-signature`, rebase/push to `origin/main`, remove/prune worktree, and fast-forward local `main`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults and separation of privilege ground `launch_state: staged` and off-`eTLD+1` checkout isolation on `sharbh.shop`. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability-scoped authority grounds `SSHSIG`-verified release gating and strict `0 B JS` separation between `*.dev` origins and the external MoR. |

---

*Drafted with EGM*
