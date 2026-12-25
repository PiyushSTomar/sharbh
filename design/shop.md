# Sharbh Community Merchandise Store (`sharbh.shop`)

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Proposed (Staged — Zero Live Infrastructure)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Business Model](./business.md) | [Dedicated Platforms](./platforms.md) | [Verbal Identity Kit](./voice.md) | [Narrative Playbook](./narrative.md) | [Release Roadmap](./roadmap.md) | [Sovereignty](./sovereignty.md) | [Web Platform](./portal.md) | [Catalog Manifest](../brand/shop/catalog.yaml) | [Iconography](../brand/ICONOGRAPHY.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Trademark Policy](../TRADEMARKS.md) | [Print Vector Pack](../brand/print/README.md)

---

## Overview

> [!NOTE]
> **0.0.1 Parked Status:** `sharbh.shop` stays parked with zero live DNS, TLS, or checkout infrastructure at `VERSION 0.0.1`. All settled architecture and legal decisions remain intact below for post-Checkpoint `0C` activation.

The **Sharbh Trinity** contains three repositories: **Sharbh** (Act-1 core agent runtime), **Shulni** (Act-2 systems language), and **Prangri** (Act-2 user-interface toolkit). Act-1 receives `90%` of maintainer focus, and Act-2 forms gated research under the `90/10` rule ([Business Model](./business.md) §8).

This document defines the architecture, legal boundaries, launch gates, and catalog rules for **Sharbh** community merchandise on **`sharbh.shop`**. It places third-party checkout scripts and cookies on a separate registrable domain (`eTLD+1`), away from static documentation, marketing, and redirector routes on `sharbh.dev`, `shulni.dev`, and `prangri.dev`.

During `VERSION 0.0.1`, Sharbh reserves and parks `sharbh.shop` with registrar lock and DNSSEC, with zero `A`, `CNAME`, or `MX` records. Live DNS, TLS certificates, and checkout pages stay unprovisioned until launch. Developers already download free personal-use Register A (clean geometric) vector masters from `brand/print/` across all three repositories.

Paid public sales open only after **Checkpoint `0C`** (or `v0.1.0` per [Web Platform](./portal.md) Phase 2B) ships signed binaries, legal reviews close, and samples pass checks. Merchandise piggybacks on the legal entity incorporated for Enterprise Pilot `#1` ([Business Model](./business.md) §7). It does not trigger incorporation or multi-class trademark filings on its own. Phase 1 offers `3–4` **Sharbh** items to stay aligned with [ADR-0020](../adr/0020-commercial.md) Decision 5.

---

## The Problem

Six constraints shape a community merchandise store for Sharbh:

1. **Same-site risk:** A third-party checkout bound directly to `shop.sharbh.dev` runs unaudited JavaScript on `eTLD+1 = sharbh.dev`. That weakens `SameSite` boundaries for future authenticated origins (`app.sharbh.dev` and `console.sharbh.dev`) and breaks the static `0 B JS` policy on `sharbh.dev`.
2. **Pre-entity payout and tax friction:** An unincorporated founder in India faces invite-only Stripe India export Know Your Customer (`KYC`) checks, `15%–30%` US withholding tax (planning estimate), and electronic Foreign Inward Remittance Advice (`e-FIRA`) records. Domestic Indian print vendors act as factories, not a Merchant of Record (`MoR`). That triggers interstate Goods and Services Tax (`GST`) registration on the first domestic sale.
3. **Act-2 pillar policy boundary:** [ADR-0020](../adr/0020-commercial.md) Decision 5 blocks paid `Shulni` SKUs before `M4` (`G0`, `G2`, `G14`) passes with `Measured` status. It blocks non-HMI `Prangri` SKUs before `G14` passes. Community merchandise applies the stricter combined `M4 (G0, G2, G14)` gate to both Act-2 pillars.
4. **Trademark and prefix exposure:** Planned filings cover Nice Classes `9` (software) and `42` (software services). Apparel, mugs, and stickers require Classes `25`, `21`, and `16`. Pending reviews in [Sovereignty](./sovereignty.md) (`OQ-S3(a)` employer IP waiver and `OQ-S3(b)` counsel review) must close before commercial sales start. Unfiltered diagrams leak technical prefixes and unmeasured target budgets.
5. **Print defects and weak margins:** Screen icons contain translucent glows and white strokes that fail direct-to-garment (`DTG`) cotton prints. A flat `+5%–15%` markup loses money after international payment fees, currency spreads, and replacement orders.
6. **Customs cost and credibility:** Cross-border delivery of US or EU stickers to India adds an estimated `40%–77%` in import duties plus courier KYC delays. Paid merchandise sales before signed runnable software exists damage trust.

---

## Goals

* **Isolate third-party scripts:** Bind checkout only to **`sharbh.shop`** (separate `eTLD+1`). Keep static documentation, marketing, and redirector routes at `0 B JS`, zero cookies, and zero third-party CNAMEs.
* **Respect `ADR-0020` Decision 5:** Limit Phase 1 to `3–4` non-seasonal **Sharbh** Register A items: one tee, one mug, one sticker pack, and one conditional journal. Keep `Shulni` and `Prangri` on free `brand/print/` packs until `M4` passes.
* **Ship software first:** Gate the `Shop` link on the first published signed `srx` binary release ([Release Roadmap](./roadmap.md)), legal closure, Pilot `#1` entity readiness, and sample checks.
* **Protect margins and time:** Use one `Interop` (optional external service) MoR: Fourthwall first, or Cotton Bureau as fallback. Target `25%–35%` gross margin over landed unit and payment cost after entity launch, with `100%` MoR buyer support.
* **Keep shop binaries out of Git:** Reference `brand/print/*.svg` from `brand/shop/catalog.yaml`. Do not commit prices, stock counts, rasters, PDF proofs, or font binaries to Git.
* **Keep flat stickers free:** Keep personal-use print masters free under [Trademark Policy](../TRADEMARKS.md). Developers in high-duty regions then print locally with zero import duty.

---

## Non-Goals

* Sharbh does not build shopping carts, checkout forms, accounts, or inventory tools inside `srx-site`, `sn-site`, or `pn-site`.
* Sharbh does not host static SKU, price, or mockup catalog fronts on `shop.shulni.dev` or `shop.prangri.dev`.
* Sharbh does not sell paid `Shulni` or `Prangri` merchandise before `M4` (`G0`, `G2`, `G14`) records a `Measured` pass.
* Sharbh does not add domestic India Print-on-Demand (`POD`), cash-on-delivery (`COD`), or Geo-IP routing in Phase 1.
* Sharbh does not use Printful, Printify, or Shopify in Phase 1 because Sharbh would become the legal Seller of Record.
* Sharbh does not print Register B mythic artwork, prohibited technical prefixes listed in [Trademark Policy](../TRADEMARKS.md) §2 ([Workspace Rules](../AGENTS.md) §3), `topology-*.svg`, `typography-*.svg`, or unmeasured `budgets-*.svg` diagrams.
* Sharbh does not commit new `300 DPI` PNGs, PDF proofs, or mockup JPEGs for the store. It does not add runtime crates to the frozen `44`-crate workspace.
* Sharbh does not provision live `sharbh.shop` `A`, `CNAME`, or `MX` records, TLS certificates, or a public MoR storefront during `VERSION 0.0.1`. Defensive registrar parking with DNSSEC and registrar lock prevents squatting.

---

## Open Questions

* **OQ-SH1 (`OQ-S3(a)` Employer IP Waiver):** Close the written employer IP waiver in [Sovereignty](./sovereignty.md) before commercial merchandise revenue starts.
* **OQ-SH2 (Extended `OQ-S3(b)` Trademark Review):** Extend `OQ-S3(b)` ([Sovereignty](./sovereignty.md)) with Nice Class `16`, `21`, and `25` knock-out searches. Include **figurative device mark** review (`trident`, `crescent`, and wing blades) under India Trade Marks Act Section 9(2)(b) (Vienna Classification).
* **OQ-SH3 (Gate M0 Payout Rail Test):** Gate M0 tests payout readiness after Pilot `#1` incorporates the entity. Verify a **non-India entity** (`EIN` for Stripe Connect export) on Fourthwall, *or* use a **non-Stripe MoR rail** (Cotton Bureau). Confirm whether Cotton Bureau covers mugs and stickers or apparel only.
* **OQ-SH4 (Single-Plant Shipping Audit):** Verify on the selected MoR whether all `4` items ship from one plant. Drop `sharbh-journal-dotgrid` if it forces an extra split parcel.
* **OQ-SH5 (India Customs and Consumer Law):** Decide at launch whether `sharbh.shop` blocks Indian addresses or requires an import-duty notice (estimated `40%–77%`).
  * Before public checkout opens, verify MoR coverage for EU General Product Safety Regulation (`GPSR`) Responsible Person, EU/UK `14`-day withdrawal rules, and refused Delivered Duty Unpaid (`DDU`) parcel chargebacks.

---

## Critical User Journeys (CUJs)

### CUJ 1: Developer Prints Free Local Stickers (`VERSION 0.0.1` Active Today)

* **Given:** A developer visits `sharbh.dev/brand/#print-pack` (or the sibling `shulni.dev` / `prangri.dev` page).
* **When:** The developer reads the [Trademark Policy](../TRADEMARKS.md) personal-use carve-out and downloads unmodified `sticker-diecut.svg`, `mark-dark.svg`, or `mark-light.svg`.
* **Then:**
  * The developer prints the file locally (planning estimate `$2–$4`) with `0%` import duty and zero third-party cookies.
  * Unmodified personal and free non-profit meetup distribution complies with [Trademark Policy](../TRADEMARKS.md).
  * Commercial resale and modified marks require written approval.

### CUJ 2: Post-`0C` Developer Buys Sharbh Register A Items on `sharbh.shop`

* **Given:** A signed binary release is live, all hard gates closed, and `launch_state: live` is active.
* **When:** A developer reads the third-party checkout notice and clicks the `Shop` link on `sharbh.dev`.
* **Then:**
  * The link (`rel="noopener noreferrer"`) leaves `sharbh.dev` and opens `sharbh.shop`.
  * Each product page lists the MoR privacy notice, billing descriptor, origin, duties rule (`DDP` or `DDU`), and return policy.
  * Each page lists garment grams per square meter (`GSM`) or mug volume with both `cm` and `in` measurements.
  * The MoR collects payment and Value-Added Tax (`VAT`) or sales tax, fulfills orders, replaces misprints, and runs support.

### CUJ 3: Maintainer Prepares One-Time Export and Flips Live

* **Given:** Pilot `#1` incorporated the entity, `OQ-SH1`–`OQ-SH3` closed, and a signed release is live.
* **When:** The maintainer exports PNGs using the Section 3 checklist, completes one sample check per SKU, records upload receipts in `brand/shop/catalog.yaml`, and sets `launch_state: live`.
* **Then:**
  * After post-`0C` `srx-site` gating lands, `sharbh.dev` renders the `Shop` link only when `launch_state: live` and the release checks pass.
  * A manual pre-launch browser DevTools check documents third-party scripts loaded on `sharbh.shop`.

### CUJ 4: Maintainer Runs Kill Switch or Post-`M4` Pillar Unlock

* **Given:** A trademark dispute, MoR compromise, or broken blank occurs — or `Shulni` and `Prangri` pass `M4`.
* **When:** For an incident, the maintainer runs the two-step kill switch in Section 5. For `M4`, the maintainer enables Act-2 entries in `catalog.yaml`.
* **Then:**
  * The next static rebuild removes the `Shop` link from `sharbh.dev` without affecting `srx`, `srxd`, or `brand/print/`.
  * Post-`M4` collections live on `sharbh.shop` with clear pillar labels and zero changes to `*.shulni.dev` or `*.prangri.dev`.

---

## Technical Plan (Architecture)

### 1. Off-`eTLD+1` Origin Isolation Topology

The third-party MoR storefront binds only to **`sharbh.shop`**. Because `sharbh.shop` uses a different `eTLD+1` than `sharbh.dev`, `shulni.dev`, and `prangri.dev`, scripts on `sharbh.shop` stay outside same-site `SameSite` and Content Security Policy (`CSP`) boundaries of `.dev` origins.

Static documentation, marketing, and redirector routes keep `0 B JS`, `0 B WASM`, `script-src 'none'`, `form-action 'none'`, zero cookies, and zero third-party CNAMEs. Interactive opt-in routes (`/learn/play/*`, `/learn/studio/*`, `/contain/replay/*`) and future authenticated origins (`app.sharbh.dev`, `console.sharbh.dev`) follow [Web Platform](./portal.md) and [Dedicated Platforms](./platforms.md).

Consumer merchandise on **`sharbh.shop`** must never share an MoR payout account or domain with future B2B **`SRX-TEAM`** software licensing ([Business Model](./business.md) §4). That prevents consumer chargebacks from freezing software payouts.

Optional `shop.sharbh.dev` (and post-`M4` `shop.shulni.dev` / `shop.prangri.dev`) run as `0 B JS` Cloudflare Pages HTTP `302` or `307` redirectors. Do not emit HTTP `301` because browsers cache it indefinitely until cache eviction.

```mermaid
flowchart LR
    Dev["Developer Browser"] --> Site["sharbh.dev Static Routes (0 B JS, Zero Cookies)"]
    Dev -. "Optional Redirect" .-> Opt["shop.sharbh.dev (302/307, No CNAME)"]
    Dev --> Shulni["shulni.dev and prangri.dev Static Routes"]
    Site --> Free["brand/print/ SVGs (0% Duty Local Print)"]
    Shulni --> Free
    Site -->|"rel=noopener noreferrer + Privacy Notice"| Shop["sharbh.shop (MoR Interop, Separate eTLD+1)"]
    Opt --> Shop
    Shulni -. "Post-M4 (Optional shop.*.dev 302/307)" .-> Shop
    Shop -->|"Tax, VAT, Fulfillment, Support"| Fulfill["Regional POD Plant"]
```

Every outbound link to `sharbh.shop` uses `rel="noopener noreferrer"` (which suppresses the `Referer` header) plus plain-English text stating that `sharbh.shop` runs third-party checkout scripts and cookies.

### 2. Minimal `brand/shop/catalog.yaml` Schema

`brand/shop/catalog.yaml` is a minimal, human-readable artwork-to-SKU mapping manifest. Governance rules and pricing policy stay in [Business Model](./business.md) and [Sovereignty](./sovereignty.md), not duplicated in YAML. `crates/srx-site` has no YAML parser today; automated reading of `catalog.yaml` waits for post-`0C` wiring.

| Top-Level Key | Type | Purpose |
| :--- | :--- | :--- |
| `schema_version` | Integer | Starts at `1`. |
| `launch_state` | Enum | `staged` or `live`. |
| `checkout_origin` | HTTPS URL | Locked to `https://sharbh.shop`. |
| `release_gate` | Map | Names `milestone`, `manifest_sig`, and `allowed_signers`. |
| `pillars` | Map | Maps `sharbh` (`active_after_0c`), `shulni` (`gated_m4`), and `prangri` (`gated_m4`), each with `status`, `free_print_pack`, and `paid_gate`. |
| `skus` | List | Defines `id`, `pillar`, `title`, `register`, `master_svg`, `substrate`, optional `optional` and `condition`, `upload_receipt_sha256`, and `interop_bindings`. |

Rules:

* Point every `master_svg` to `brand/print/mark-dark.svg`, `brand/print/mark-light.svg`, or `brand/print/sticker-diecut.svg`.
* Keep UI color tokens in `brand/tokens.toml` strictly for screens.
* Store vendor product IDs only inside `interop_bindings` (`Interop` tier).
* Note that `.sn` (the `Shulni` file extension) is distinct from the `sn` crate prefix. Prefix checks apply to buyer-facing display text and artwork, not repo paths such as `.srx/allowed_signers`.

### 3. Phase 1 Print Export Checklist (Manual One-Time Run)

Phase 1 covers `3–4` static files exported once before launch. Automation waits until SKU count justifies a tool crate (`## Future Improvements`).

1. **Strip sticker cut contour:** Hide or remove `<g id="cut-contour">` (`#EC008C`) inside `brand/print/sticker-diecut.svg` before exporting the sticker print PNG. At `256` cut units with `12` bleed units per side, `3 mm` bleed corresponds to a `64 mm` physical cut size.
2. **Respect SVG primitives:** `brand/print/*.svg` masters use solid opaque `<path>` and `<rect>` fills with zero gradients and zero `<text>`.
3. **Know `srx-pitch` PNG limits:** `crates/srx-pitch/src/png.rs` (`encode_rgba_png_with_dpi`) writes untagged straight RGBA with a `pHYs` DPI chunk (`11811 px/m` for `300 DPI`) and filter `0`. It emits no `sRGB` or `iCCP` chunk.
4. **Convert alpha cleanly:** `resvg` and `tiny-skia` output premultiplied, anti-aliased RGBA. Un-premultiply RGBA and apply explicit alpha thresholding if DTG upload requires `0%` or `100%` binary alpha.
5. **Check text and banned terms:** Confirm zero prohibited prefixes ([Trademark Policy](../TRADEMARKS.md) §2) and zero Register B mythic terms (`ZONE1_BANNED` in `crates/srx-site/src/verify.rs` and [Iconography](../brand/ICONOGRAPHY.md) §1) appear in artwork, `aria-label`, or MoR product text.
6. **Record upload receipts:** Write each uploaded PNG SHA-256 into `upload_receipt_sha256` in `brand/shop/catalog.yaml` as a non-reproducible maintainer *upload receipt* (not a deterministic build digest). Keep exported PNGs inside gitignored `dist/shop/`.

### 4. Launch Gate and Sample Fulfillment Check

Paid links stay hidden until every prerequisite closes:

| Gate | Required Proof | Owner |
| :--- | :--- | :--- |
| **1. Signed Software** | First published signed `srx` binary release (`Checkpoint 0C` under `0.0.x`, or `v0.1.0` per [Web Platform](./portal.md) Phase 2B). | Maintainer + CI |
| **2. Legal Clearance** | Written closure of `OQ-S3(a)` and extended `OQ-S3(b)` ([Sovereignty](./sovereignty.md)), including figurative mark review and Classes `16`/`21`/`25`. | Maintainer + Counsel |
| **3. Entity and Payout** | Pilot `#1` entity active ([Business Model](./business.md) §7) and Gate M0 payout test passed on non-India `EIN` or non-Stripe rail. | Maintainer |
| **4. Physical Sample Check** | One sample set per SKU plus optional `3–5` domestic US/EU/UK delivery checks funded as a capped setup cost. | Maintainer / Tester |
| **5. Pre-Launch Network Audit** | One-time manual browser DevTools check of `sharbh.shop` documenting third-party scripts and cookies. | Maintainer |

Today, `crates/srx-site/src/ingest.rs` (`load_release_manifest`) validates JSON schema, tag parity, hex digest format, and GitHub release URL prefix only. It does **not** verify `SSHSIG` signatures (`ssh-keygen -Y verify` against `.srx/allowed_signers`) or read `brand/shop/catalog.yaml`. Both checks belong to deferred post-`0C` work (`## Future Improvements`).

Larger batches of free contributor thank-you codes wait until store margin or sponsorship covers the cost.

### 5. Operational Runbook and Two-Step Kill Switch

* **Static and HTTP checks:** Rely on `srx-site` build verification (`crates/srx-site/src/verify.rs`) for static `sharbh.dev` routes. Run optional best-effort `HTTP 200` checks on active `sharbh.shop` SKU URLs to catch discontinued blanks.
* **Support routing:** Route order, tax, shipping, and reprint tickets to the MoR portal. Guard any `@sharbh.dev` contact email on `sharbh.dev` inside `<!--email_off-->` markers (`verify.rs` enforces this for `@sharbh.dev` addresses only).
* **Two-step kill switch (normal incident):**
  1. Set `launch_state: staged` in `brand/shop/catalog.yaml` and push to `main` (removes `Shop` link on the next static rebuild once wired).
  2. Pause `sharbh.shop` in the MoR console.
* **Account-compromise teardown:** Remove `sharbh.shop` DNS records at the registrar *before* deleting or leaving an MoR tenant to prevent dangling-record takeover.
* **Low-order archive review:** If annual volume falls below `20` orders, review closing the MoR storefront while keeping `brand/print/` packs active.

---

## Strategic Analysis

### SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Separate `eTLD+1` (`sharbh.shop`) keeps static `.dev` routes at `0 B JS`; free `brand/print/` packs serve global users at `0%` duty; `srx-pitch` exports `pHYs` DPI metadata. |
| **Weaknesses** | Pre-revenue (`0.0.1`) with zero entity, zero Gate M0 proof, and solo-maintainer bandwidth; samples shipped to India add planning-estimate `40%–77%` duty and `2–4` week delay. |
| **Opportunities** | Demand for laptop stickers and minimal apparel; post-`M4` Act-2 pillar collections reuse the same checkout origin without new code. |
| **Threats** | Nice Class `16`/`21`/`25` or Section 9(2)(b) objections; silent blank discontinuations; split-plant shipping fees; trust loss if sales start before signed software. |

* **SO:** Lead today with free `brand/print/` packs; open `sharbh.shop` only after signed binaries ship.
* **WO:** Use `100%` MoR support and `3–4` non-seasonal SKUs to cap solo maintenance load.
* **ST:** Isolate checkout off-`eTLD+1`, review figurative marks under Section 9(2)(b), and tear down DNS before MoR offboarding.
* **WT:** Keep `launch_state: staged` until Pilot `#1` incorporates the entity and legal/sample gates close.

### STRIDE Threat Model

| Category | Threat | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Lookalike store or pre-launch domain squatting. | Reserve and park `sharbh.shop` with registrar lock and DNSSEC; link only from `sharbh.dev` (`rel="noopener noreferrer"`) and list the canonical URL in `TRADEMARKS.md`. |
| **Tampering** | Altered artwork uploaded to MoR or edited `checkout_origin`. | Pin `checkout_origin` and PNG upload-receipt SHA-256 values in SSH-signed commits on `main`. |
| **Repudiation** | Disputed card charges or unclear bank statement descriptors. | Show exact MoR billing descriptor, duties rule, and return policy before checkout; keep records in MoR. |
| **Information Disclosure** | Third-party checkout trackers exposed to `sharbh.dev`. | Separate `eTLD+1`; `rel="noopener noreferrer"` suppresses `Referer`; disclose third-party scripts before exit. |
| **Denial of Service** | Unclaimed CNAME takeover on `shop.sharbh.dev` or `sharbh.shop`. | Avoid third-party CNAMEs on `*.dev`; delete `sharbh.shop` DNS *before* deleting an MoR tenant. |
| **Elevation of Privilege** | Compromised MoR account targets `app.sharbh.dev` or `console.sharbh.dev`. | Disjoint `eTLD+1` blocks `SameSite` sharing; future auth origins also require `__Host-` cookies and disjoint WebAuthn `rpId`. |

### Competitive Positioning and TCO

| Model | Seller of Record | Platform Fee | Margin / Risk | Support Load | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`sharbh.shop` + Fourthwall (`Interop`)** | Fourthwall (MoR) | `$0` base (plus unit/payment fees) | Target `25%–35%` gross margin | Low (MoR runs tax/reprints) | **Primary (post-entity Gate M0)** |
| **`sharbh.shop` + Cotton Bureau (`Interop`)** | Cotton Bureau (MoR) | `$0` base (plus unit/payment fees) | Verify mug/sticker catalog | Low (MoR runs tax/reprints) | **Fallback if Stripe India blocks** |
| **Free `brand/print/` Vector Pack** | None (local print) | `$0` | `$0` revenue, `0%` duty | Zero | **Active now (`0.0.1`)** |
| **Printful / Printify + Shopify** | Sharbh (liability) | `$39+/mo` (planning estimate) | High GST/VAT filing burden | High | **Rejected (Phase 1)** |
| **Domestic India POD (Printrove / Qikink)** | Sharbh (interstate GST) | Entity + monthly GST | High `25%–40%` COD return-to-origin (`RTO`) risk (estimate) | High | **Deferred (Phase 2)** |

### Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Job-to-be-Done | Friction Today | Trust Signal on `sharbh.shop` |
| :--- | :--- | :--- | :--- |
| **Global Developer (India / Latin America / EU)** | Print a clean sticker without high import duty. | Cross-border shipping exceeds sticker price. | Free unmodified `brand/print/` SVGs with `TRADEMARKS.md` carve-out. |
| **Staff Engineer (Post-`0C`)** | Support independent Rust software with minimal gear. | Dislikes promotional slogans and hidden trackers. | Clean Register A marks, clear exit notice, and signed binary releases. |
| **Security-Focused Buyer** | Confirm merchandise does not weaken `sharbh.dev` privacy. | Distrusts third-party scripts and early sales. | Separate `sharbh.shop` domain and static `0 B JS` docs routes. |
| **Lead Maintainer** | Keep merchandise under `1` hour/month of work. | Focus belongs on `0C` and `v0.1.0`. | MoR absorbs tax/reprints; `3–4` SKUs; two-step kill switch. |

Keeping `brand/shop/catalog.yaml` vendor-neutral reduces lock-in, though switching MoR vendors still forfeits order history URLs and requires new physical sample checks on replacement blanks.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Likelihood | Impact | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Fourthwall Stripe India KYC deadlock** | High | High | Gate M0 test | Use non-India `EIN` entity or Cotton Bureau fallback. |
| **Class `16`/`21`/`25` or §9(2)(b) objection** | Medium | High | `OQ-SH2` counsel review | Hold `launch_state: staged` until clearance; use minimal Register A marks. |
| **DTG halo or baked `#EC008C` cut line** | Medium | Medium | Sample check | Strip `<g id="cut-contour">`; inspect one physical sample per SKU. |
| **Split-plant stacked shipping fees** | High | Medium | Single-plant cart test | Confirm one plant per SKU; drop `sharbh-journal-dotgrid` if split. |
| **MoR drops blank SKU or adds tracker** | Medium | Medium | Best-effort `HTTP 200` + pre-launch DevTools check | Disclose third-party scripts; pause SKU or switch MoR. |
| **Pre-software sales trust loss** | Low | High | Release gate | Hide `Shop` link until signed binary release ships. |

### Go-to-Market (GTM) Strategy

| Stage | Trigger | Merchandise Surface | Channel |
| :--- | :--- | :--- | :--- |
| **Stage 0 (`0.0.1`, Active)** | Immediate | Free Register A `brand/print/` packs across `3` repos. | `/brand/#print-pack` and `TRADEMARKS.md`. |
| **Stage 1 (Pre-Launch Check)** | Signed release + Pilot `#1` entity + `OQ-SH1`–`OQ-SH3` | `1` sample set + `3–5` domestic delivery checks (unlisted). | Direct setup check; updates upload receipts. |
| **Stage 2 (Phase 1 Public)** | Sample checks + DevTools audit done | `3–4` Sharbh SKUs on `sharbh.shop` (`100%` MoR support). | Static `Shop` link on `sharbh.dev`. |
| **Stage 3 (Post-`M4`)** | `M4` (`G0`, `G2`, `G14`) `Measured` pass | Add `Shulni` and `Prangri` collections on `sharbh.shop`. | Pillar `/brand/` pages; zero cookie changes on `.dev`. |
| **Stage 4 (Optional India POD)** | Demand + GST entity or Seller-of-Record contract | Prepaid-only India regional adapter (zero COD). | Regional `interop_bindings` inside `catalog.yaml`. |

---

## Alternatives Considered

### Alternative A: Direct CNAME on `shop.sharbh.dev`

* **Pros:** Keeps `shop.sharbh.dev` in the address bar and skips a second domain.
* **Cons:** Runs third-party MoR scripts inside `eTLD+1 = sharbh.dev`, weakens `SameSite` boundaries, forces unproxied DNS-only records, and adds dangling-CNAME risk.
* **Reason for Rejection:** Security isolation requires a separate `eTLD+1` (`sharbh.shop`), consistent with [Dedicated Platforms](./platforms.md).

### Alternative B: `0 B JS` Static SKU Fronts on `shop.shulni.dev` and `shop.prangri.dev`

* **Pros:** Matches pillar colors before checkout.
* **Cons:** Conflicts with `verify.rs` external image bans, duplicates price and stock state, and adds template work across three site crates.
* **Reason for Rejection:** No duplicated commerce catalogs inside `srx-site`, `sn-site`, or `pn-site`.

### Alternative C: Policy Stub Only at `VERSION 0.0.1`

* **Pros:** Minimal edits before `0C`.
* **Cons:** Drops settled security, legal, and print-checklist rules from brainstorm review.
* **Reason for Rejection:** Recording `design/shop.md` and staged `catalog.yaml` now preserves decisions with zero live infrastructure.

### Alternative D: Full Trinity Paid Catalog at Launch

* **Pros:** Lists all three pillars on one day.
* **Cons:** Conflicts with [ADR-0020](../adr/0020-commercial.md) Decision 5, raises sample cost (`$600–$1,000` planning estimate), and strands SKUs if Act-2 stops.
* **Reason for Rejection:** Keep Phase 1 `Sharbh`-only until `M4` passes; `Shulni` and `Prangri` already publish free `brand/print/` packs.

### Alternative E: Pre-Entity `$0` Creator-Margin Pass-Through

* **Pros:** Avoids pre-entity profit tax records.
* **Cons:** Earns `$0` to cover samples and relies on unverified `$0`-payout accounts without Stripe KYC.
* **Reason for Rejection:** Wait for the Pilot `#1` entity and target `25%–35%` gross margin.

### Alternative F: Flat `+5%–15%` Markup Over Base POD Cost

* **Pros:** Low sticker price.
* **Cons:** Fails after international payment fees (`4.4% + $0.30 + 1%–2%` FX, planning estimate), `2%–3.5%` payout spreads (estimate), and replacement orders.
* **Reason for Rejection:** Target `25%–35%` gross margin over landed unit and payment cost after entity launch.

### Alternative G: Non-MoR Stack (Printful, Printify, or Shopify)

* **Pros:** Broad blank catalogs and API options.
* **Cons:** Makes Sharbh the legal Seller of Record, adding multi-region tax filings and SaaS fees.
* **Reason for Rejection:** Phase 1 requires an `Interop` MoR that absorbs tax, VAT, chargebacks, and reprints.

### Alternative H: Phase 1 Domestic India POD and COD

* **Pros:** Avoids estimated `40%–77%` import duties.
* **Cons:** Triggers interstate GST from the first domestic sale, monthly GSTR-1/3B filings, Legal Metrology Maximum Retail Price (`MRP`) labels, and `25%–40%` COD RTO risk (estimate).
* **Reason for Rejection:** Serve India today via free `brand/print/` packs at `0%` duty; defer prepaid domestic India POD to Phase 2.

*(Note: `sharbh.shop` is chosen over a raw MoR subpath such as `fourthwall.com/@sharbh` to keep buyer links portable across MoR vendors.)*

---

## Non-Functional Requirements

* **Security and Privacy:** Static docs, marketing, and redirector routes on `sharbh.dev`, `shulni.dev`, and `prangri.dev` stay at `0 B JS`, `0 B WASM`, `script-src 'none'`, `form-action 'none'`, and zero cookies. Checkout stays on `sharbh.shop` (`rel="noopener noreferrer"`).
* **Print Quality:** `brand/print/*.svg` masters use solid `<path>` and `<rect>` fills. Strip `<g id="cut-contour">` before sticker PNG export. Record one physical sample check per SKU before launch.
* **Operations Cap:** Limit Phase 1 to `3–4` SKUs and under `1` hour/month of steady-state work, with `100%` MoR support.
* **Rollback:** Setting `launch_state: staged` removes the `Shop` link from `sharbh.dev` on the next static rebuild (once wired in `srx-site`) with zero effect on `srx`, `srxd`, or `brand/print/`.

---

## Future Improvements

* **Post-`0C` `srx-site` gating:** Add `ssh-keygen -Y verify` release checks in CI and wire `brand/shop/catalog.yaml` `launch_state` to `Shop` navigation rendering.
* **Optional batch rasterizer:** If SKU count grows, add an excluded pure-Rust `resvg >= 0.43` (`MIT OR Apache-2.0`) exporter writing to gitignored `dist/shop/` with `sRGB` chunk support, un-premultiplication, and `#cut-contour` stripping.
* **Post-`M4` Act-2 collections:** Unlock `Shulni` and `Prangri` sections on `sharbh.shop` after `M4` (`G0`, `G2`, `G14`) records a `Measured` pass.
* **Phase 2 India adapter:** Add regional `interop_bindings` after a GST-registered entity or Seller-of-Record B2C contract exists.

---

## Implementation Status

Phase 0 documentation and staged metadata landed in commit `6e95f8c7` (`design/shop.md`, `brand/shop/catalog.yaml`, `design/README.md`, `design/platforms.md`, `design/business.md`, `design/voice.md`, and `.srx/ste-glossary.toml`), followed by this review-resolution pass. Zero DNS records, TLS certificates, MoR accounts, or shop binaries exist.

Verification tool coverage in this repository:

* **`cargo xtask docs check`:** Checks headers, links, Mermaid blocks, arXiv links, and sync markers (`STYLE_STRICT_DOCS` covers `design/README.md` only; `glossary.rs` ignores `technical_names`).
* **`cargo xtask design check`:** Runs `srx-dossier check` against `dossiers/`.
* **`cargo xtask track check`:** Checks dossier/track consistency.
* **`cargo xtask validate`:** Validates repo layout, TOML, workspace hygiene, `brand/assets/*.svg`, `brand/print/*.svg`, `brand/shop/catalog.yaml`, hooks, and zero-entitlement boundary (it does not invoke `reuse lint`, scan general secrets, or ban `.png`/`.jpg` files).
* **`REUSE.toml` and `srx-lint`:** CI runs `reuse lint` for SPDX coverage (`brand/**` covers `brand/shop/catalog.yaml`); `srx-lint` checks `technical_names` and ASD-STE100 rules.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults and separation of privilege ground `launch_state: staged` and separate `eTLD+1` isolation on `sharbh.shop`. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` supply-chain attestation grounds signed release-manifest verification before opening public merchandise links. |
