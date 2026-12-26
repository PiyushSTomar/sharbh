# Sharbh, Shulni, and Prangri Sovereignty: Hostile-Takeover and Copyright-Claim Defense

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-24
* **Version:** `0.0.1`
* **Status:** Accepted (`ADR-0019`, `0.0.1` Minimal Viable Defense Set + Centralized CI Hub)
* **Snapshot:** `origin/main` at `5c92a449`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Concept Brief](./sharbh.md) | [Business Model](./business.md) | [GTM Strategy](./gtm.md) | [Dedicated Platforms](./platforms.md) | [Icon System](./icons.md) | [Two-Track Architecture](./shulini.md) | [Core Principles](../principles/README.md) | [P-01 Clean-Room](../principles/cleanroom.md) | [P-05 Provenance](../principles/provenance.md) | [ADR Index](../adr/README.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0014](../adr/0014-platforms.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0020](../adr/0020-commercial.md) | [Governance](../GOVERNANCE.md) | [Workspace Rules](../AGENTS.md)

> **Adoption Notice:** Sole `Apache-2.0` (`shulni/crates/sn-base` under `Apache-2.0 WITH LLVM-exception`) and DCO-only (`Signed-off-by:`) governance are accepted via [ADR-0019](../adr/0019-licensing.md). All ten `SharbhDev` public repositories (`sharbh`, `shulni`, `prangri`, `gateway`, `hub`, `catalog`, `cagebench`, `.github`, `homebrew-tap`, `scoop-bucket`) enforce sole `Apache-2.0` and run `SharbhDev/.github` `reusable-provenance.yml` plus daily `org-parity-audit.yml`. `SharbhDev/cagebench` keeps `LICENSE-CODE` (`Apache-2.0`) plus `LICENSE-DATA` (`CC-BY-4.0`) with zero submodule or build link to `sharbh` (`DISCLOSURE.md`). Trinity `website` environments allow `main` and `v*` refs only, and `release` environments allow `v*` tags only. `deny.toml` enforces `all-features = true` across all five Rust repositories.

---

## Overview

This document defines a phased defense against hostile takeovers, license disputes, and copyright or patent claims. It covers `SharbhDev/sharbh` (Track A Rust Agentic Development Environment, `ADE`), `SharbhDev/shulni` (`Shulni` `.sn` language), `SharbhDev/prangri` (`Prangri` low-memory GUI wing), and sibling repositories `SharbhDev/hub`, `SharbhDev/gateway`, and `SharbhDev/catalog` ([ADR-0014](../adr/0014-platforms.md)).

To match solo-founder execution at `0.0.1`, the architecture splits into two tiers:

* **Minimal Viable Defense Set (`0.0.1`):** Evict `zed` (`GPL-3.0`) and permissive rival submodules (`opencode`, `orca`, `rscode`). Keep `{shulni, prangri, gateway, hub, catalog}` over HTTPS. Standardize all ten public repositories on sole `Apache-2.0` (`sn-base` `LLVM-exception`) and `DCO` 1.1. Fix live fail-open bugs in hooks, `Refinery` promotion, and CI workflows. Adopt one declarative `REUSE.toml`, standalone `cargo-deny --all-features`, and the `SharbhDev/.github` reusable CI hub (`reusable-provenance.yml` and daily `org-parity-audit.yml`). Add `Apache-2.0` Section 4(b) modification notices on vendored and adapted files. Protect accounts with two FIDO2 hardware keys, DNSSEC, registrar lock, and offline `git bundle` backups.
* **Deferred Controls (`v0.1.0+`):** `crates.io` OIDC Trusted Publishing, short-lived GitHub App tap tokens, `cleanroom.rs` negative-hash scanning, multi-party custody, Steward-Owned Purpose Trust formation, and global trademark filings.

### Document Scope Split

| Document or Location | Single-Source Scope |
| :--- | :--- |
| `design/sovereignty.md` (this document) | Technical, clean-room, provenance, governance, and security defense across `SharbhDev` repositories. |
| [business.md](./business.md) | Two-pillar commercial model, Trinity Artifact Taxonomy, commercial `SWOT`/`TCO`/`JTBD`/`FMEA`, and `sharbh-enterprise` wall. |
| [gtm.md](./gtm.md) | Commercial Go-to-Market (`GTM`) strategy and acquisition channels (not duplicated here). |
| [ADR-0019](../adr/0019-licensing.md) and [ADR-0020](../adr/0020-commercial.md) | Normative `Apache-2.0` cutover, `sn-base` `LLVM-exception`, DCO-only rule, `P-01` update, submodule allowlist, and zero-entitlement commercial boundary. |
| Root legal files (`LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`) | Verbatim license text, Section 4(d) attribution, Developer Certificate of Origin (`DCO`) 1.1, Section 6 trademark rules, and file-level SPDX map. |
| Offline encrypted custody vault (outside Git) | Hardware key serials, account recovery codes, registrar break-glass steps, and legal waivers. |

**Legal Scope Note:** This document specifies technical, governance, trademark-policy, and clean-room controls. It is not formal legal advice. Trademark filings, employer IP waivers, and entity charters require qualified legal counsel in each target jurisdiction.

---

## The Problem

Audit snapshot of `origin/main` at `5c92a449` (plus earlier history audit at `c77a6ef2` and local `HEAD` `ff8a9fa7`) identifies six concrete defects:

1. **Employer IP-assignment (`PIIA`) and identity trail:** Two pushed unsigned founding commits on `origin/main` carry `sarvex@ethara.ai`: `25aefaa0` (`Initial Commit`) and `adb75978` (`First Draft`). Unpushed local `HEAD` `ff8a9fa7` (`Added Zed`) also carries `sarvex@ethara.ai`. Local hooks cannot cure employer PIIA (Proprietary Information and Inventions Agreement) claims. Covert public history rewrites risk discovery spoliation (sanctions for evidence destruction).
2. **Copyleft checkout and `Apache-2.0` Section 4(b) gaps:** `.gitmodules` mounts three permissive external study repositories (`rscode` `Apache-2.0`, `opencode` `MIT`, `orca` `MIT`) plus `zed` (`GPL-3.0`, checked out locally). `vendor/gpui_platform_apple` and `vendor/zed-font-kit` omit `Apache-2.0` Section 4(b) modification notices, keep `publish = true`, and rely on `[patch.crates-io]` (`Cargo.toml:165`). Cargo ignores `[patch.crates-io]` on `crates.io` publish, so upstream versions pull back `MPL-2.0` `cbindgen` and `option-ext`. `crates/srx-editor/src/diff.rs` and `crates/srx-editor/src/tokens.rs` omit upstream attribution despite `NOTICE` listing `rscode` adaptations.
3. **Core license, patent-grant, and runtime trade-offs:** Sole `MIT` omits an explicit patent grant, Section 3 patent retaliation, Section 5 inbound symmetry, and Section 6 trademark exclusion. However, accepted docs ([business.md](./business.md), [AGENTS.md](../AGENTS.md), [P-01](../principles/cleanroom.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0012](../adr/0012-font.md), [ADR-0013](../adr/0013-arcade.md), [ADR-0014](../adr/0014-platforms.md), [icons.md](./icons.md)) all mandate `MIT`. Sole `Apache-2.0` also drops outbound `GPL-2.0-only` link compatibility and forces user-compiled `Shulni` binaries to redistribute `NOTICE` unless `sn-base` uses `Apache-2.0 WITH LLVM-exception`.
4. **Trademark collisions and brand IP limits:** Juniper Networks holds registered global Nice Class 9 and 42 trademarks on `SRX` (security and networking software). That overlaps `srx-sandbox`, `srx-relay`, and `srx-policy`. Direct Hindu deity names (`Sharabheshwara`, `Shulini`, `Pratyangira`) risk refusal under India Trade Marks Act Section 9(2)(b), subject to counsel review. Purely AI-generated raster images in `brand/` are not eligible for US copyright registration under current US Copyright Office guidance.
5. **Solo custody and governance exposure:** Single-maintainer ownership at `0.0.1` mixes daily commit keys with GitHub Organization Owner, DNS, and `crates.io` administration. A 100% founder-owned LLC charter gives weak anti-capture protection because an owner, acquirer, or bankruptcy trustee can amend it. `.github/CODEOWNERS` locks no sensitive paths and sets no rule separating human cold review from automated LLM review.
6. **Live CI, release, and hook bugs:**
   * `deny.toml` sets `all-features = false`, skipping optional features (`gpui`, `vendor/*`, `llguidance`, `rustls`, `webpki-roots`).
   * `.github/workflows/ci.yml` sets `continue-on-error: true` on the entire `track-b-sn` job.
   * All nine workflows use mutable GitHub Action tags.
   * `.github/workflows/watch.yml` sets top-level write permissions and commits automated updates as `sarvex.jatasra@gmail.com`.
   * `.github/workflows/release.yml` exposes static `CARGO_REGISTRY_TOKEN`, `HOMEBREW_TAP_TOKEN`, and `SCOOP_BUCKET_TOKEN`, allows `workflow_dispatch` `publish_registries: true` and `gh release upload --clobber`, skips `SHA256SUMS.sig` when `SHARBH_RELEASE_SSH_KEY` is absent, suppresses `cargo publish` errors with `|| echo "WARNING"`, and commits bot updates as `sarvex.jatasra@gmail.com`.
   * `crates/srx-xtask/src/validate.rs` fails open if `.srx/allowed_signers` is missing and checks only root `Cargo.toml` license text.
   * `crates/srx-xtask/src/hook.rs` omits `commit-msg` from `install_hooks()`.
   * `crates/srx-flow/src/guard.rs` hardcodes `sarvex.jatasra@gmail.com` and skips empty email values.
   * `crates/srx-flow/src/queue.rs` omits `Signed-off-by:` and prints `git push origin {VERIFIED_REF}:main`.

---

## Goals

* **Clean submodule wall (`0.0.1`):** Evict `zed` (`GPL-3.0`) immediately and remove `opencode`, `orca`, and `rscode` for hygiene. Retain `{shulni, prangri, gateway, hub, catalog}` over HTTPS and enforce a five-repository allowlist.
* **Accurate attribution and `vendor/` safety (`0.0.1`):** Add `Apache-2.0` Section 4(b) modification notices to patched `vendor/` and adapted `srx-editor` files. Set `publish = false` on both vendored manifests. Trim `NOTICE` to legal attributions only.
* **Unified license cutover (`0.0.1`):** Reconcile all workspace docs, ADRs, and crates onto sole `Apache-2.0` (`sn-base` under `Apache-2.0 WITH LLVM-exception`) or record explicit `MIT` exceptions before any external contributor lands (`OQ-S6`).
* **Two authoritative license gates (`0.0.1`):** Use one declarative root `REUSE.toml` (explicit globs, no `**` catch-all) with `reuse lint` for files and assets, plus `cargo-deny --all-features` (root and excluded crates) in a standalone blocking job. Keep `track-b-sn` non-blocking per [ADR-0009](../adr/0009-shulini.md).
* **Fail-closed local hooks and `Refinery` isolation (`0.0.1`):** Add `.githooks/commit-msg` for `DCO` 1.1 (`Signed-off-by:`), share one `HOOK_NAMES` constant, make `check_allowed_signers` fail closed, fail closed on empty email in `guard.rs`, keep personal employer-domain blocks in a local global Git hook, and confine unsigned `Refinery` worker commits to `refs/refinery/staging/<slug>`.
* **Hardened workflows inside `sharbh` (`0.0.1`):** Pin all GitHub Actions to 40-character commit SHAs, scope permissions per job, remove founder email from bot commits, fail closed on missing release signing keys, and disable `publish_registries` until `v0.1.0` and `OQ-S4` close.
* **Practical solo custody and backup (`0.0.1`):** Use two FIDO2 hardware keys (one daily, one offline safe), a dedicated Organization Owner account with offline recovery codes, DNS registrar lock with DNSSEC, and periodic offline `git bundle` backups.
* **Trademark hygiene (`0.0.1`):** Publish `TRADEMARKS.md` (Section 6 carve-out, nominative use, mandatory fork renaming). Keep `srx` as a technical prefix only pending Juniper clearance. Define pre-`v0.1.0` rename triggers if counsel rejects `srx` or wing names.

---

## Non-Goals

* Do not incorporate a legal entity or file multi-class global trademarks (`$15k–$100k+`, planning estimate pending counsel quotes) before `v0.1.0` GA.
* Do not adopt a relicensing Contributor License Agreement (`CLA`), copyright assignment, or copyleft (`GPL`/`AGPL`) core license.
* Do not covertly rewrite pushed public history (`25aefaa0`, `adb75978`) or force-push `main`.
* Do not add `.sh`, `.bash`, or `.ps1` scripts under `scripts/` or `benches/`.
* Do not hardcode personal employer domains (such as `@ethara.ai`) in public source code or CI workflows.
* Do not commit private keys, hardware serials, recovery codes, or custodian PII to Git.
* Do not squat empty placeholder crates on `crates.io`.
* Do not build `cleanroom.rs` negative-hash scanning, `SharbhDev/.github`, mass inline `SPDX` headers, custom `--first-parent` verifiers, or `DSSE` context receipts at `0.0.1`.
* Do not add `P-16` as a Rank 1 core principle (`PRINCIPLE_RANK_ORDER` forbids it). Update [P-01](../principles/cleanroom.md) and cross-reference [P-05](../principles/provenance.md).

---

## Open Questions

* **`OQ-S1` (Closed — Sibling Repository History Audits):** Audited on `2026-12-23`; zero external third-party human contributors found across `gateway` (`c673bb25`), `hub` (`a0826663`), `shulni` (`fce11051`, 1 founding commit `8abe6a2` by `sarvex@ethara.ai`), and `prangri` (`7d145bcf`, 1 founding commit `6ccb536` by `sarvex@ethara.ai`). `SharbhDev/catalog` also carries zero external third-party human contributors and meets 10-file plus ruleset parity (`ad26778e`). `SharbhDev/cagebench` (standalone unmounted repo) keeps `LICENSE-CODE` (`Apache-2.0`) plus `LICENSE-DATA` (`CC-BY-4.0`) and `DISCLOSURE.md` neutrality, and has zero submodule link to `sharbh`. All public repositories cut over to sole `Apache-2.0` (`sn-base` `LLVM-exception`).
* **`OQ-S2` (Closed — Sequential ADR Numbering):** `adr/0015-plugin.md` and `adr/0016-blobs.md` occupy slots `0015`–`0018` on `origin/main`. Licensing ADR landed as [ADR-0019](../adr/0019-licensing.md), and the future commercial ADR shifts to `adr/0020-commercial.md`.
* **`OQ-S3` (Open — Legal Counsel Track):** Obtain jurisdiction-specific counsel review for: (a) written employer IP carve-out or waiver for `25aefaa0`, `adb75978`, `8abe6a2`, and `6ccb536`, (b) `SRX` clearance against Juniper Networks plus India Trade Marks Act Section 9(2)(b) screening on `Sharbh`/`Shulni`/`Prangri`, and (c) `v0.1.0` Steward-Owned Purpose Trust or Golden-Share charter text.
* **`OQ-S4` (Closed — `[patch.crates-io]` Binary-Only Isolation):** `srx-ui` (`StranglerSeam`, [ADR-0001](../adr/0001-ui.md), `P-12`) and `srx-drive` (dev/CI harness) set `publish = false` and stay excluded from `.github/workflows/release.yml`, keeping `vendor/gpui_platform_apple` and `vendor/zed-font-kit` off `crates.io`.
* **`OQ-S5` (Closed — Sibling & `srx-font`/`srx-icons`/`srx-arcade` License Scope):** All ten `SharbhDev` public repositories and all crates (`sharbh`, `shulni` with `sn-base` `LLVM-exception`, `prangri`, `gateway`, `hub`, `catalog`, `cagebench` with `LICENSE-CODE` `Apache-2.0` and `LICENSE-DATA` `CC-BY-4.0`, `.github`, `homebrew-tap`, `scoop-bucket`, `srx-font`, `srx-icons`, `srx-arcade`, `srx-arcade-sys`) switched to sole `Apache-2.0`. [business.md](./business.md) Enterprise MSA value shifts to indemnity, warranty, SLA, and escrow.
* **`OQ-S6` (Closed — Canonical Crate Count Reconciliation):** Reconciled in [ADR-0019](../adr/0019-licensing.md) (`38 + 3 + 0 + 3 = 44` workspace members plus `12` excluded first-party crates, including `srx-pitch`).
* **`OQ-S7` (Closed — Merge History & `dependabot[bot]` Policy):** Flat linear history on `main` with local maintainer SSH-signed commits; maintainers rebase and sign occasional `dependabot[bot]` PRs locally without `web-flow`.

---

## Critical User Journeys (CUJs)

### CUJ 1: External Contributor Opens a First PR Under DCO and REUSE

* **Given:** An external contributor forks `SharbhDev/sharbh` and sets a personal or `users.noreply.github.com` email with SSH or GPG signing.
* **When:** The contributor runs `cargo xtask install-hooks`, adds code covered by `REUSE.toml`, commits with `git commit -S -s`, and opens a pull request.
* **Then:** Local `guard.rs` permits non-empty external email. `.githooks/commit-msg` verifies `Signed-off-by:`. CI checks `DCO` trailers, `REUSE.toml`, and `cargo-deny --all-features`. A maintainer lands the change onto `main` with a signed commit.

### CUJ 2: Hostile Fork Attempts Relicensing or Brand Hijacking

* **Given:** A third party forks `sharbh`, `shulni`, or `prangri` and sells modified builds branded as "Official Sharbh" with stripped `NOTICE` text.
* **When:** The fork distributes binaries without renaming marks or preserving `NOTICE` Section 4(d).
* **Then:** DCO-only ownership stops unilateral relicensing of prior contributor commits (note: `Apache-2.0` still allows closed-source *derivatives*). `TRADEMARKS.md` and `Apache-2.0` Section 6 support trademark claims over brand hijacking. Section 4(d) stripping breaches license compliance on the founding corpus.

### CUJ 3: Patent Litigant Files an Infringement Claim

* **Given:** A patent holder sues `SharbhDev` or a contributor over code licensed under `Apache-2.0`.
* **When:** The claimant files patent litigation alleging infringement by the work.
* **Then:** Under `Apache-2.0` Section 3, each contributor's patent license to that claimant stops automatically on the filing date, independently of copyright ownership.

### CUJ 4: `Refinery` Workers and Maintainer Promote a Verified Wave

* **Given:** Parallel `Refinery` worker sessions edit isolated worktrees with no private signing keys on disk.
* **When:** Workers finish and the maintainer runs `cargo xtask flow promote`.
* **Then:** Unsigned worker commits stay in `refs/refinery/staging/<slug>` (blocked from `main` by `pre-push`). `promote_manifest` outputs a `git commit-tree` command signed with `-S` that embeds explicit `Signed-off-by:` trailers (including preserved contributor lines) and `Refinery-Attestation: sha256:<manifest_sha256>`.

### CUJ 5: Release Build Runs Safely or Recovers From Hot-Key Loss

* **Given:** A signed `v0.1.0` tag triggers `.github/workflows/release.yml` (or a daily FIDO2 key is lost).
* **When:** Release CI runs inside the protected `release` Environment, or the founder activates the offline backup FIDO2 key.
* **Then:** Missing `SHARBH_RELEASE_SSH_KEY` stops the release with a non-zero status. No unsigned `workflow_dispatch --clobber` overwrites tagged assets. A compromised daily key holds no Organization Owner, DNS, or `crates.io` root credentials.

---

## Technical Plan (Architecture)

```mermaid
flowchart TD
    subgraph RoomA["Room A (External Study Outside Workspace)"]
        Rivals["Rival Repositories (Evicted from SharbhDev)"] --> Study["Manual or Sandbox Study"]
        Study --> Specs["ASD-STE100 Specs (No Code or Prompts)"]
    end

    subgraph RoomB["Room B (SharbhDev Repositories)"]
        Specs --> Code["Zone 1 (Clean-Room) and Zone 2 (Attributed Permissive)"]
        Code --> Reuse["REUSE.toml + cargo-deny --all-features"]
        Code --> Hooks[".githooks + cargo xtask + srx-flow"]
    end

    Reuse --> CI["CI Workflows (Pinned SHAs, Job-Scoped Perms)"]
    Hooks --> CI
    CI --> Main["origin/main (Signed Commits, No Forced History)"]
    Main --> Rel["Signed v* Tag to Protected release Env"]
    Main --> Backup["Offline git bundle Backup"]
    Main -. "One-Way Dep (Zero Backflow)" .-> Ent["sharbh-enterprise (Separate Commercial Repo)"]
```

### 1. License, Attribution, and `REUSE 3.3`

#### 1.1 Core License and `Shulni` Runtime Split

* Move core crates in `sharbh`, `shulni`, and `prangri` (plus sibling repos per `OQ-S5`) from sole `MIT` to sole `Apache-2.0` while single-author at `0.0.1`. This stops licensees from selecting `MIT` to bypass `Apache-2.0` Section 3 (patent retaliation), Section 4(d) (`NOTICE` retention), Section 5 (inbound symmetry), and Section 6 (trademark exclusion).
* License `Shulni`'s linked runtime (`sn-base`) under `Apache-2.0 WITH LLVM-exception` (already allowed in `deny.toml`) so user-compiled binaries carry no `NOTICE` redistribution duty.
* Standardize plain ASCII legal holder text (`Sarvex Jatasra`) in `LICENSE`, `NOTICE`, `TRADEMARKS.md`, and package metadata. Keep `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` as the Git signing identity.
* Document the outbound trade-off honestly: sole `Apache-2.0` is incompatible with linking into `GPL-2.0-only` software. Sharbh keeps `GPL-2.0-only` targets behind out-of-process `Interop`.

#### 1.2 Legal `NOTICE`, `vendor/` Section 4(b), and `crates.io` Isolation

* Trim `NOTICE` to legally required attributions only: plain holder line, `Lucide` (`ISC`, until superseded per [icons.md](./icons.md) Section 10 `/assets/icons.svg` cutover), `Unicode-3.0`, `Zlib` (`zlib-rs`, `foldhash`, `slotmap`), and Zone 2 adaptations.
* Add prominent `Apache-2.0` Section 4(b) modification notices (file purpose, modification summary, ISO date) to patched files in `vendor/gpui_platform_apple/`, `vendor/zed-font-kit/` (note `Cargo.toml` header marks it generated; verify `LICENSE-MIT` and `LICENSE-APACHE` stay intact), and adapted `crates/srx-editor/src/diff.rs` and `crates/srx-editor/src/tokens.rs`.
* Set `publish = false` in both vendored `Cargo.toml` files. Keep `srx-ui` excluded from `crates.io` publish until `OQ-S4` retires `[patch.crates-io]` (`Cargo.toml:165`), because `publish = false` stops publishing the vendored crate itself, not `srx-ui` resolving unpatched upstream `MPL-2.0` dependencies.
* Reconcile `AGENTS.md` Section 1 (`Zlib` line) and `.agents/rules/sharbh.md:8` to match `deny.toml` (`zlib-rs`, `foldhash`, `slotmap`). Keep `crates/srx-verify/src/sbom.rs` `Zlib` rule as-is (already matches); scope `CC-BY-4.0` strictly to docs and model weights.

#### 1.3 Single Declarative `REUSE.toml` and Legal-Text Exemption

* Use **one** root `REUSE.toml` (`REUSE 3.3`) with explicit `[[annotations]]` path lists covering Zone 1 first-party code, Zone 2 permissive upstream code, SVGs, Markdown docs, agent frontmatter templates, `.sn` files, and `vendor/`. **Forbid `path = "**"` catch-all globs** so new third-party files cannot silently inherit `Apache-2.0`.
* Drop mass inline `SPDX-License-Identifier` headers across `*.rs`, `*.c`, and `*.h` and drop parser rewrites (`check_brand_svgs`, `doors.rs`, `srx-docgen`) to avoid duplicate license truth and churn.
* Keep `LICENSE`, `DCO`, `NOTICE`, and `TRADEMARKS.md` on an explicit Legal-Text Exemption List so prose linting never alters binding legal text.

### 2. Contributor IP, Practical Custody, and Brand Marks

#### 2.1 Honest DCO-Only Model (No Relicensing CLA)

* Place verbatim `DCO` 1.1 text (`developercertificate.org`) at the root of each repository. Pair with `Apache-2.0` Section 5 (inbound equals outbound).
* **What this stops:** Unilateral relicensing of prior contributor commits by any owner, acquirer, or board.
* **What this does not stop:** Closed-source proprietary derivatives (allowed under `Apache-2.0`), nor lack of steward copyright standing over post-`0.0.1` contributor code. Founding-corpus Section 4(d) standing and Section 6 trademark ownership remain the sole direct enforcement levers until any future fiduciary mandate exists.

#### 2.2 Solo Custody (`0.0.1`) and `v0.1.0` Entity Roadmap

GitHub Organizations, DNS registrars, and `crates.io` lack native cryptographic M-of-N login multi-sig. Enrolling multiple FIDO2 keys yields `1-of-N` redundancy, not `M-of-N` threshold quorum.

| Custody Tier | Scope | Control at `0.0.1` | Planned at `v0.1.0+` |
| :--- | :--- | :--- | :--- |
| **Daily Operational** | Commits, PR reviews, local wave promotion | One daily FIDO2 hardware key (no Organization Owner, DNS, or `crates.io` root credentials) | Per-maintainer FIDO2 keys in `.srx/allowed_signers` |
| **Cold Root Account** | Separate GitHub Organization Owner account, DNS registrar lock + DNSSEC, `crates.io` root | Second backup FIDO2 key in offline safe + offline recovery codes in encrypted vault (no unenforceable `180d` timer claim without a trustee) | Steward-Owned Purpose Trust or Golden-Share entity (`>= 5` seats, employer-acquisition recusal, funding disclosures, removal vote) |
| **Continuity Backup** | Protection against GitHub suspension or account lockout | Periodic offline signed `git bundle` archive | Same offline archive plus secondary mirror |

#### 2.3 Trademarks, `SRX` Clearance, and Brand Art Anchors

* Publish `TRADEMARKS.md` specifying the `Apache-2.0` Section 6 carve-out, nominative use, mandatory fork renaming for modified binaries, and quality-control rules.
* Keep `srx` strictly as a technical CLI and crate prefix pending counsel clearance against Juniper Networks (`OQ-S3`). **Rename trigger:** If `OQ-S3` returns red before `v0.1.0` GA, execute a planned prefix migration before public trademark launch. Avoid pairing deity names (`Shulini`, `Pratyangira`) on trademark filings; use coined marks (`Sharbh`, `Shulni`, `Prangri`).
* Anchor brand vector IP on the single authoritative source: clarify in `TRADEMARKS.md` whether `mark.svg`, `shulni-mark.svg`, and `prangri-mark.svg` are independent human-authored masters or deterministic exports of `crates/srx-icons/src/ir.rs` ([icons.md](./icons.md)). Do not claim US copyright over purely AI-generated raster JPEGs.
* Keep the existing `prx` visible-text guard (`crates/srx-site/src/verify.rs`) active in CI to prevent prefix regression.

### 3. Clean-Room Separation and Identity Remediation

#### 3.1 Zone 1 vs. Zone 2 Provenance Zones

* **Zone 1 (Clean-Room):** Code, specs, and tests superseding `Disqualified`, copyleft, source-available, or proprietary rivals (`zed`, proprietary ADEs). Input enters only via ASD-STE100 behavioral specifications and black-box `Bucket D` acceptance tests (holdout behavioral tests isolated from agent authoring).
* **Zone 2 (Attributed Permissive Upstream):** Audited permissive dependencies (`Apache-2.0`, `MIT`, `BSD`, `ISC`, `CC0-1.0`), patched `vendor/` crates, legacy `Lucide` icons (until [icons.md](./icons.md) completes cutover), and selectively adapted `rscode` (`Apache-2.0`, per [sharbh.md](./sharbh.md)) modules in `crates/srx-editor/src/diff.rs` and `crates/srx-editor/src/tokens.rs`.
* **Honest Clean-Room Limit:** A solo founder reading rival code in Room A and writing Rust in Room B is procedural risk reduction, not legal clean-room immunity (which requires separate personnel). Spec-only prompts also do not eliminate LLM memorization risk.

#### 3.2 Submodule Eviction and Identity Remediation

* **Urgent copyleft eviction:** Remove `zed` (`GPL-3.0`) immediately from `.gitmodules`, `.git/config`, `.git/modules/zed`, and the working directory.
* **Permissive hygiene eviction:** Remove `rscode`, `opencode`, and `orca` from `.gitmodules`, `.git/config`, and `.git/modules/` so external trees stay outside `SharbhDev` workspaces.
* **Five-repo allowlist:** Convert `shulni`, `prangri`, `gateway`, `hub`, and `catalog` in `.gitmodules` to public HTTPS URLs (`https://github.com/SharbhDev/{shulni,prangri,gateway,hub,catalog}.git`). Fail CI and `validate.rs` on any other submodule URL, path, or unlisted nested `.git` directory.
* **Founding identity remediation:** After confirming a clean working tree (`git status --short`), discard unpushed local `ff8a9fa7` via `git fetch origin && git reset --hard origin/main`. Keep pushed `25aefaa0` and `adb75978` intact to avoid evidence spoliation. Record one public provenance note referencing the offline `OQ-S3` waiver item. Keep personal development air-gapped from employer hardware, networks, and paid AI accounts.

### 4. Hooks, `Refinery` Isolation, and Workflow Hardening

```mermaid
flowchart LR
    PR["External PR (DCO + REUSE)"] --> CI["CI: cargo-deny + reuse + tests"]
    Bot["dependabot[bot] PR"] --> CI
    Work["Refinery Workers (refs/refinery/staging/*)"] --> Promote["Maintainer Sign (-S + explicit Signed-off-by)"]
    CI --> Main["origin/main (OQ-S7 Merge Rule)"]
    Promote --> Main
    Main --> Tag["Signed v* Tag"]
    Tag --> Rel["release.yml (v0.1.0+ OIDC Gate)"]
```

#### 4.1 Pure-Rust Local Hooks and `srx-flow` Fixes

* **Shared hook list:** Define one `HOOK_NAMES` constant (`["pre-commit", "commit-msg", "pre-push", "reference-transaction"]`) shared by `crates/srx-xtask/src/validate.rs` and `crates/srx-xtask/src/hook.rs` (`install_hooks()` and dispatch), and update `crates/srx-xtask/src/main.rs` usage text.
* **`.githooks/commit-msg`:** Match the exact trampoline format of `.githooks/pre-commit` (`exec cargo xtask hook commit-msg "$@"`). Strip `#` comment lines, allow auto-generated merge/revert/fixup commits where configured, and require at least one `Signed-off-by: Name <email>` trailer (permitting `users.noreply.github.com`).
* **Fail-closed `check_allowed_signers`:** Return an error (do not silently return) in `crates/srx-xtask/src/validate.rs` when `.srx/allowed_signers` is absent or malformed.
* **`guard.rs` split:** Fail closed when `user.email` (or `GIT_AUTHOR_EMAIL`/`GIT_COMMITTER_EMAIL`/`EMAIL`) is empty. Enforce `sarvex.jatasra@gmail.com` only when `user.signingkey` matches the founder key entry in `.srx/allowed_signers` (not by username string). Keep personal employer-domain blocks (such as `@ethara.ai`) inside a local global Git hook, never hardcoded in public `guard.rs`.
* **`Refinery` staging isolation (`crates/srx-flow/src/queue.rs`):** Confine unsigned worker commits to `refs/refinery/staging/<slug>` and block pushing `refs/refinery/staging/*` in `pre-push`. Remove `git push origin {VERIFIED_REF}:main`. Update `promote_manifest` to emit `git commit-tree <tree> -p origin/main -S` using a message file containing explicit `Signed-off-by:` trailers (never invalid `-s` on `git commit-tree`) plus `Refinery-Attestation: sha256:<manifest_sha256>`. Note that GitHub API `commit.verification.verified` proves key control over a verified GitHub email, not real-world identity or employer IP clearance.
* **Hook binary freshness:** Run `cargo xtask install-tools` after hook changes so `~/.local/bin/srx-*` stays current.

#### 4.2 CI, `CODEOWNERS`, and Release Hardening (Inside `sharbh`)

* **Pin actions and scope permissions:** Pin all GitHub Actions across all nine `.github/workflows/*.yml` files to full 40-character commit SHAs. Set top-level `permissions: contents: read` on every workflow, and move `contents: write` and `pull-requests: write` explicitly onto `watch.yml`'s `track-upstream` job.
* **Bot email cleanup:** Replace `sarvex.jatasra@gmail.com` with `sharbh-bot[bot]@users.noreply.github.com` (or dedicated org bot noreply email) in both `watch.yml` (`sharbh-watch-bot`) and `release.yml` (`sharbh-release-bot` Homebrew and Scoop steps).
* **Track A isolation (`ADR-0009`):** Keep `continue-on-error: true` on `ci.yml` `track-b-sn`. Run `cargo-deny --all-features` (root plus `--manifest-path` loop across all 14 excluded crates, handling `bolero-kani` feature exclusion explicitly) in its own standalone blocking job.
* **`release.yml` hardening (`0.0.1`):** Fail closed if `SHARBH_RELEASE_SSH_KEY` is missing (never publish without `SHA256SUMS.sig`). Restrict `assemble-and-release` to signed `refs/tags/v*` inside a protected `release` GitHub Environment (blocks `workflow_dispatch --clobber` hijack from arbitrary branches). Disable `publish_registries` and remove `|| echo "WARNING"` (adding an idempotent crates.io version check when re-enabled at `v0.1.0` after `OQ-S4` closes). Track replacing static `HOMEBREW_TAP_TOKEN` / `SCOOP_BUCKET_TOKEN` PATs and bootstrapping `crates.io` OIDC Trusted Publishing as `v0.1.0` release gates.
* **`CODEOWNERS` and `GOVERNANCE.md`:** Lock `.github/workflows/`, `LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`, `GOVERNANCE.md`, `deny.toml`, `.srx/allowed_signers`, `vendor/`, `crates/srx-{sandbox,policy,pqc-sys}/`, and `build.rs` to `@sarvex` (upgraded to `@SharbhDev/core-maintainers` at `v0.1.0+`). Separate **Human Cold Reviewers** from **Automated LLM Cold-Review Agents** in `GOVERNANCE.md`. Ban opaque binary test fixtures unless generated deterministically or paired with source and SHA-256.
* **No `srx:sync` in `.agents/rules/sharbh.md`:** Keep sync markers out of `.agents/rules/sharbh.md` so `.cursor/rules/sharbh.mdc` stays consistent. Note `cargo xtask flow agents render` writes `.agents/rules/sharbh.md` to `AGENTS.md`, `GEMINI.md`, `.claude/rules/sharbh.md`, and `.cursor/rules/sharbh.mdc`.

---

## Alternatives Considered

### Alternative A: Keep Sole `MIT` Across Core Repositories

* **Pros:** Zero manifest churn across `sharbh`, `shulni`, and `prangri`; preserves outbound `GPL-2.0-only` link compatibility; matches existing [business.md](./business.md) covenants.
* **Cons:** Omits an explicit patent grant, Section 3 patent retaliation, Section 5 inbound symmetry, and Section 6 trademark exclusion.
* **Trade-Off Decision:** Rejected for the proposed `Apache-2.0` cutover target (pending `OQ-S5` confirmation across sibling repos and fonts/icons), because single-author `0.0.1` status allows switching without contributor relicensing barriers.

### Alternative B: Dual-License Core Apps as `MIT OR Apache-2.0`

* **Pros:** Matches standard `crates.io` norms and preserves `GPL-2.0-only` link compatibility via the `MIT` branch.
* **Cons:** Any litigant or fork can elect `MIT` to bypass `Apache-2.0` Section 3 patent retaliation, Section 4(d) `NOTICE` retention, and Section 6 trademark exclusion.
* **Trade-Off Decision:** Rejected for core apps. Use `Apache-2.0 WITH LLVM-exception` only for `Shulni`'s linked runtime (`sn-base`).

### Alternative C: Strong Copyleft (`AGPL` / `GPL`)

* **Pros:** Blocks proprietary closed-source derivatives directly through copyright.
* **Cons:** Conflicts with [P-01](../principles/cleanroom.md), raises enterprise adoption friction, and breaks Sharbh's commercial boundary in [business.md](./business.md).
* **Trade-Off Decision:** Rejected. Retain permissive licensing and defend brand and governance separately.

### Alternative D: Relicensing CLA or Copyright Assignment

* **Pros:** Centralizes copyright enforcement standing over post-`0.0.1` contributions.
* **Cons:** Creates a single-point takeover target allowing a buyer or captured board to relicense closed-source.
* **Trade-Off Decision:** Rejected in favor of DCO-only (`Signed-off-by:`, inbound equals outbound), trading post-`0.0.1` standing for anti-relicensing safety.

### Alternative E: 100% Founder-Owned LLC or Global Filings at `0.0.1`

* **Pros:** Earlier asset separation and mark registration.
* **Cons:** An owner, acquirer, or bankruptcy trustee can amend a single-member LLC operating agreement unilaterally. Global 6-mark/multi-class filings cost `$15k–$100k+` (planning estimate pending counsel quotes) and risk 36-month Intent-to-Use lapse on gated Track B names.
* **Trade-Off Decision:** Deferred to `v0.1.0` GA targeting a Steward-Owned Purpose Trust or Golden-Share vehicle (with neutral OSS fiscal hosts SPI / SFC as counsel fallback).

### Alternative F: Covert `git filter-repo` Scrubbing of Pushed Commits (`25aefaa0`, `adb75978`)

* **Pros:** Removes `sarvex@ethara.ai` from visible `origin/main` headers.
* **Cons:** Public mirrors and employer records persist; covert erasure risks discovery spoliation and breaks signed tags.
* **Trade-Off Decision:** Rejected. Discard only unpushed `ff8a9fa7` and track employer waiver review (`OQ-S3`).

### Alternative G: Build `cleanroom.rs` Negative-Hash Scanner, Blind Service, and `SharbhDev/.github` at `0.0.1`

* **Pros:** Earlier automated similarity screening and centralized org CI.
* **Cons:** Local unsalted hash indexes act as rival membership oracles and trigger boilerplate false positives; blind CI services require an operator and arbiter; only one repo has audited CI today (`OQ-S1`).
* **Trade-Off Decision:** Deferred to `Future Improvements` / `v0.1.0+`.

### Alternative H: Mass Inline `SPDX` Headers and Parser Rewrites

* **Pros:** Embeds license tags directly in every file.
* **Cons:** Creates mass diff churn, duplicates `REUSE.toml`, and forces parser rewrites across `check_brand_svgs`, `doors.rs`, and `srx-docgen`.
* **Trade-Off Decision:** Rejected. Use one explicit root `REUSE.toml` (no `**` catch-all) with `reuse lint`.

### Alternative I: Add `P-16` as a New Rank 1 Core Principle

* **Pros:** Places licensing and sovereignty in a standalone principle file.
* **Cons:** `PRINCIPLE_RANK_ORDER` in `crates/srx-docgen/src/check.rs` forbids adding `P-16` as Rank 1.
* **Trade-Off Decision:** Rejected. Update [P-01](../principles/cleanroom.md) and cross-reference [P-05](../principles/provenance.md).

---

## Security Frameworks (`STRIDE` and `FMEA`) and Risks

Commercial `SWOT`, `Competitive Positioning and TCO`, `Jobs-to-be-Done`, and `GTM` live in [business.md](./business.md) and [gtm.md](./gtm.md) and are not duplicated here. Security-focused `STRIDE` and `FMEA` tables cover this defense design directly:

### Security `STRIDE` Threat Model

| Category | Threat | Mitigation (`0.0.1` / `v0.1.0+`) |
| :--- | :--- | :--- |
| **Spoofing** | Impersonated commit email, compromised daily key, or forged PR signature | `guard.rs` empty-email block + SSH fingerprint lock; `allowed_signers` pinned to base ref; separate Tier 2 Organization Owner account (`0.0.1`). |
| **Tampering** | Malicious workflow tag drift, `workflow_dispatch --clobber`, or unsigned `Refinery` push to `main` | 40-char SHA pins; `assemble-and-release` locked to signed `v*` tags; `refs/refinery/staging/*` blocked in `pre-push`; `CODEOWNERS` locks. |
| **Repudiation** | Disputed authorship or undocumented `Refinery` wave | `DCO` 1.1 `Signed-off-by:` trailers; `Refinery-Attestation: sha256:<manifest_sha256>`; signed `v*` tags. |
| **Information Disclosure** | Recovery codes, employer docs, or custodian PII committed to Git | Offline encrypted vault only; `@ethara.ai` blocked in local global Git hook (never hardcoded in public source). |
| **Denial of Service** | GitHub org suspension, account lockout, or `track-b-sn` breaking Track A CI | Periodic offline `git bundle` backup; keep `track-b-sn` `continue-on-error: true` per `ADR-0009`. |
| **Elevation of Privilege** | Static PAT leak (`HOMEBREW_TAP_TOKEN`, `CARGO_REGISTRY_TOKEN`) or `watch.yml` top-level write scope | Move `watch.yml` write perms to `track-upstream`; disable `publish_registries` until `v0.1.0` OIDC + short-lived GitHub App tokens. |

### Residual Risks, Failure Modes (`FMEA`), and Planning Costs

| Risk / Failure Mode | Severity | Mitigation and Fallback Trigger |
| :--- | :---: | :--- |
| Employer refuses PIIA waiver for `25aefaa0` / `adb75978` | High | Escalate to counsel (`OQ-S3`); avoid assigning disputed founding files to a commercial entity until cleared. |
| Juniper Networks sends C&D over `srx` prefix | High | Execute planned CLI/crate prefix rename before `v0.1.0` GA if `OQ-S3` returns red. |
| `crates.io` squatting of unpublished crate names | Medium | Publish real `0.1.0-alpha` core crates (excluding `srx-ui` until `OQ-S4` closes) without empty placeholder squatting. |
| GitHub org suspension / lockout (SPOF) | High | Maintain periodic offline signed `git bundle` archives; evaluate secondary mirror at `v0.1.0+`. |
| Solo Room A/B exposure or LLM memorization | Medium | Disclose procedural limit honestly; evict `zed` (`GPL-3.0`); review diffs before landing. |
| Closed-source derivative ships under `Apache-2.0` | Accepted | Expected trade-off of permissive licensing; enforce `TRADEMARKS.md` (Section 6) and `NOTICE` (Section 4(d)). |
| Outbound `GPL-2.0-only` link incompatibility | Accepted | Keep `GPL-2.0-only` targets behind out-of-process `Interop`. |

**Planning Cost Estimate (`0.0.1` vs `v0.1.0+`, pending counsel quotes):**

* **`0.0.1`:** Two FIDO2 hardware keys (`~$100–$160`), offline backup drive (`~$80–$150`), and initial legal consultation scoping `OQ-S3` (`$1k–$5k`).
* **`v0.1.0+`:** GitHub Team/Enterprise plan for private-repo ruleset/environment controls, multi-class trademark filings, and Steward-Owned Purpose Trust formation (`$15k–$100k+` total depending on jurisdictions and classes).

---

## Non-Functional Requirements

* **Security and privacy:** Keep private keys, hardware serials, recovery codes, and custodian PII strictly in an offline encrypted vault. Keep personal employer-domain blocks in local global Git hooks, not public code.
* **Performance:** Keep `.githooks/commit-msg` and `guard.rs` checks under `50 ms` per commit.
* **Rollout and rollback:** Land changes in strict Phase 0 to Phase 3 order so no gate blocks itself mid-cutover. Retain the pre-cutover `v0.0.1` tag for clean reference.

---

## Additional Resources

* [principles/cleanroom.md](../principles/cleanroom.md) (`P-01`) and [principles/provenance.md](../principles/provenance.md) (`P-05`).
* [design/business.md](./business.md) — Two-pillar model, Trinity Artifact Taxonomy, and `sharbh-enterprise` boundary.
* [design/gtm.md](./gtm.md) — Commercial GTM strategy and launch channels.
* [adr/0009-shulini.md](../adr/0009-shulini.md), [adr/0014-platforms.md](../adr/0014-platforms.md), [adr/0019-licensing.md](../adr/0019-licensing.md), and [adr/0020-commercial.md](../adr/0020-commercial.md).

---

## Future Improvements

* **`SharbhDev/.github` centralized CI hub (Shipped):** `reusable-provenance.yml` (`ffc26e7`) enforces all 8 sovereignty gates on every PR across all ten public repositories. Daily `org-parity-audit.yml` verifies license, 10 required files, `REUSE.toml` globs, 40-char SHA pins, top-level workflow permissions, `.srx/allowed_signers`, `CODEOWNERS`, and `SECURITY.md` fingerprints (`10/10 PASS`, run `51853652914`). Local pure-Rust guards run inside `srx-xtask`, `sn-xtask`, and `pn-xtask`.
* **CI-only keyed-HMAC negative-hash check:** Evaluate a blind CI service with minimum non-boilerplate span threshold `k`, `P-04` two-halves calibration, and opaque ticket responses (zero rival text in repos) plus `DSSE` context receipts.
* **`v0.1.0` OIDC Trusted Publishing and tap automation:** Bootstrap initial `crates.io` crate records safely, then bind OIDC (`id-token: write`) and replace static `HOMEBREW_TAP_TOKEN`/`SCOOP_BUCKET_TOKEN` with short-lived GitHub App tokens.
* **`v0.1.0` Steward-Owned Purpose Trust:** Form the anti-capture brand entity and transition to `>= 5` vetted Core Maintainers with employer-acquisition recusal, funding disclosures, and removal votes.
* **Secondary Git mirror:** Add an automated read-only off-GitHub mirror complementing offline `git bundle` backups.

---

## Detailed Implementation Plan

Execute edits inside a dedicated worktree under `~/Knowledge/worktrees/sharbh-sovereignty-cutover`. Do not add shell scripts under `scripts/` or `benches/`. Resolve `OQ-S2`, `OQ-S5`, `OQ-S6`, and `OQ-S7` before Phase 2.

### Phase 0 — Local Hygiene and Audits (Non-Blocking)

1. **Local primary workspace cleanup**
   * Run `git status --short` and `git log -n 2 origin/main..HEAD` first so no unrelated work is lost.
   * Confirm `ff8a9fa7` (`Added Zed`) is unpushed. Reset via `git fetch origin && git reset --hard origin/main`. Delete `.git/modules/zed` and the `zed` checkout.
2. **Sibling repository history audits (`OQ-S1`)**
   * Run `git log --all --format='%H %ae %ce %G? %s'` in `SharbhDev/shulni`, `SharbhDev/prangri`, and `SharbhDev/gateway`. Record findings offline.
3. **Offline account and counsel setup (`OQ-S3`)**
   * Provision two FIDO2 hardware keys (one daily, one offline safe) and a separate Tier 2 Organization Owner account. Enable DNS registrar lock and DNSSEC. Save recovery codes in the offline vault. Create an offline signed `git bundle` backup. Start employer waiver and trademark counsel review.

### Phase 1 — Leaf Wing and Sibling Repositories

4. **`shulni/`, `prangri/`, `gateway/`, and `hub/` legal root files**
   * Update `LICENSE` (`Apache-2.0`; `Apache-2.0 WITH LLVM-exception` on `sn-base` crates once `OQ-S1` maps paths).
   * Add verbatim `DCO` 1.1, trimmed Section 4(d) `NOTICE` (`Sarvex Jatasra`), `TRADEMARKS.md`, explicit `REUSE.toml` (no `**` catch-all), `.srx/allowed_signers`, and path-locked `.github/CODEOWNERS`.
   * Do not add an invalid `license:` key to any Flutter `pubspec.yaml` (pub.dev reads `LICENSE`; annotate assets in `REUSE.toml`).

### Phase 2 — Flagship `SharbhDev/sharbh` Atomic Cutover

#### 2A. Normative Documents, Rules, and Legal Root Files

5. **Sequential licensing ADR (historical Phase 2 note; landed as [ADR-0019](../adr/0019-licensing.md)) and `adr/README.md`** (Create / Modify)
   * Note: Slots `0015`–`0018` were taken on `origin/main` (`OQ-S2`), so the licensing ADR landed as [ADR-0019](../adr/0019-licensing.md) and commercial shifted to [ADR-0020](../adr/0020-commercial.md).
   * Update the index table in `adr/README.md` (`ADR-0007` `OPA/Z3`, `ADR-0013` scope, and `MIT` license cells for `ADR-0009`, `0012`, `0013`, `0014`, plus `0015` if applicable).
6. **`design/sovereignty.md`** (Modify)
   * Change `Status` to `Accepted` once `OQ-S2`–`OQ-S7` resolve. (`design/README.md:41` already registers this file.)
7. **`principles/cleanroom.md`, `principles/provenance.md`, and conflicting docs** (Modify)
   * Update `P-01` license text, `Zlib` list (`zlib-rs`, `foldhash`, `slotmap`), and `6-crate deny allowlist` (matching `validate.rs`). Add DCO/`REUSE.toml` provenance notes to `P-05`.
   * Update `MIT` / `srx`-mark / crate-count wording in `README.md` (`License-MIT`, `15 ADRs`, font/ADR labels), `CONTRIBUTING.md` (`MIT` rules, First-PR Quickstart under 30 lines, `DCO` 1.1 summary), `GOVERNANCE.md` (human vs. LLM cold reviewers), `MAINTAINERS.md` (remove obsolete `OPA`), `SECURITY.md` (public signing fingerprints and IP/key-compromise triage), `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `adr/0009-shulini.md`, `adr/0012-font.md`, `adr/0013-arcade.md`, `adr/0014-platforms.md`, `adr/0015-plugin.md` (if citing `MIT`), `design/business.md`, `design/platforms.md`, `design/icons.md`, and `design/sharbh.md` (per `OQ-S5` and `OQ-S6`).
   * Record the public provenance note for `25aefaa0` and `adb75978` referencing `OQ-S3`.
8. **`LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`** (Create / Modify)
   * Replace `LICENSE` with verbatim `Apache-2.0` (`Copyright 2026 Sarvex Jatasra`).
   * Trim `NOTICE` to legal Section 4(d) notices only (`Lucide` `ISC` until [icons.md](./icons.md) cutover, `Unicode-3.0`, `Zlib`, Zone 2 `rscode` and `vendor/` notices).
   * Add verbatim `DCO` 1.1, `TRADEMARKS.md` (Section 6 carve-out, `srx` caveat, SVG master note), and explicit `REUSE.toml` (no `**` catch-all).
9. **`.github/CODEOWNERS` and `.github/PULL_REQUEST_TEMPLATE.md`** (Modify)
   * Lock `.github/workflows/`, `LICENSE`, `NOTICE`, `DCO`, `TRADEMARKS.md`, `REUSE.toml`, `GOVERNANCE.md`, `deny.toml`, `.srx/allowed_signers`, `vendor/`, `crates/srx-{sandbox,policy,pqc-sys}/`, and `build.rs` to `@sarvex`.
   * Update license and binary-fixture checkboxes in `.github/PULL_REQUEST_TEMPLATE.md`.
10. **`.agents/rules/sharbh.md` and rendered rule outputs** (Modify + Render)
    * Keep zero `srx:sync` markers inside `.agents/rules/sharbh.md`.
    * Update license wording, `Zlib` list (`zlib-rs`, `foldhash`, `slotmap`), and lines `88,90` founder-email rule (aligning with `guard.rs`).
    * Run `cargo xtask flow agents render` to regenerate `AGENTS.md`, `GEMINI.md`, `.claude/rules/sharbh.md`, and `.cursor/rules/sharbh.mdc`.

#### 2B. Submodules, Manifests, `vendor/`, and Attributed Source

11. **`.gitmodules`, `.gitignore`, `.git/config`** (Modify)
    * Delete `zed`, `rscode`, `opencode`, and `orca` entries (and `.git/modules/{zed,rscode,opencode,orca}`).
    * Convert `shulni`, `prangri`, `gateway`, and `hub` URLs to `https://github.com/SharbhDev/{shulni,prangri,gateway,hub}.git`.
    * Remove unused `/yantra/`, `/trinity/`, and `/mycelium/` entries from `.gitignore`.
12. **15 Cargo manifests (`Cargo.toml` and 14 excluded crates)** (Modify)
    * Update `license = "MIT"` to `license = "Apache-2.0"` across `Cargo.toml` and `crates/srx-{arcade-sys,arcade,docgen,dossier,flow,font,pqc-sys,research,site,track,xtask}/Cargo.toml` (workspace members inherit `license.workspace = true`).
    * Standardize `authors` to `"Sarvex Jatasra <sarvex.jatasra@gmail.com>"` across all 12 manifests. Add `repository = "https://github.com/SharbhDev/sharbh"` to `crates/srx-pqc-sys/Cargo.toml`.
13. **`vendor/` and `crates/srx-editor/` Zone 2 notices** (Modify)
    * Set `publish = false` in `vendor/gpui_platform_apple/Cargo.toml` and `vendor/zed-font-kit/Cargo.toml`. Confirm `LICENSE-MIT` and `LICENSE-APACHE` remain intact in `vendor/zed-font-kit/`.
    * Add `Apache-2.0` Section 4(b) modification headers (format: `Modified 2026-12-XX by Sarvex Jatasra: <summary>.`) to modified files in `vendor/gpui_platform_apple/` (`build.rs`, `src/gpui_platform_apple.rs`) and `vendor/zed-font-kit/src/sources/fs.rs`.
    * Add Zone 2 `rscode` (`Apache-2.0`) attribution headers to `crates/srx-editor/src/diff.rs` and `crates/srx-editor/src/tokens.rs`.

#### 2C. Pure-Rust Tooling, Packagers, Hooks, and Site

14. **`crates/srx-xtask/src/validate.rs`, `hook.rs`, `main.rs`, and `.githooks/commit-msg`** (Modify / Create)
    * Update `check_workspace_hygiene` (`validate.rs:139`) to expect `license = "Apache-2.0"` on root `Cargo.toml` (and add check for `license.workspace = true` on members or literal `Apache-2.0` on excluded crates).
    * Remove rival directories from `SKIP_DIRS` (`validate.rs:252-268`; keep `shulni`, `prangri`, `gateway`, `hub`, `node_modules`).
    * Add `check_gitmodules_allowlist` allowing only `https://github.com/SharbhDev/{shulni,prangri,gateway,hub}.git` and rejecting unlisted nested `.git` directories.
    * Make `check_allowed_signers` (`validate.rs:641-645`) push an error when `.srx/allowed_signers` is missing or malformed.
    * Share one `HOOK_NAMES` constant (`["pre-commit", "commit-msg", "pre-push", "reference-transaction"]`) across `validate.rs` and `hook.rs` (`install_hooks()` and dispatch). Update `hook.rs` usage strings and `main.rs:45`.
    * Create `.githooks/commit-msg` matching `.githooks/pre-commit` (`exec cargo xtask hook commit-msg "$@"`). Strip `#` comment lines, respect merge/revert/fixup settings, and require at least one `Signed-off-by: Name <email>` trailer.
15. **`crates/srx-flow/src/guard.rs` and `crates/srx-flow/src/queue.rs`** (Modify)
    * In `guard.rs`: fail closed on empty `user.email` / `GIT_AUTHOR_EMAIL` / `GIT_COMMITTER_EMAIL` / `EMAIL`. Enforce `sarvex.jatasra@gmail.com` only when `user.signingkey` matches the founder key in `.srx/allowed_signers`. Keep personal employer-domain blocks in a local global Git hook (never hardcoded in public `guard.rs`).
    * In `queue.rs`: confine unsigned workers to `refs/refinery/staging/<slug>` (block in `pre-push`), remove `git push origin {VERIFIED_REF}:main`, and emit `git commit-tree <tree> -p origin/main -S` with an explicit message file carrying `Signed-off-by:` trailers (no invalid `-s`) and `Refinery-Attestation: sha256:<manifest_sha256>`.
16. **`crates/srx-docgen/src/check.rs` and `crates/srx-docgen/src/tokens.rs`** (Modify)
    * Remove rival directories from `check.rs:38-41` `SKIP_DIRS` (keep `shulni`, `prangri`, `gateway`, `hub`, `plan`).
    * Update `check.rs:1174-1180` core-license assertion from `MIT` to `Apache-2.0`.
    * Keep `LICENSE`, `DCO`, `NOTICE`, and `TRADEMARKS.md` on an explicit Legal-Text Exemption List (do not add `DCO` to `PUBLIC_DOCS`, which feeds only `check_public_jargon`).
    * Update `render_tokens_rs()` in `tokens.rs` only if generated file comments change (otherwise `REUSE.toml` covers `brand/generated/tokens.rs`).
17. **`crates/srx-xtask/src/package/{deb,linux,windows,fonts,macos,manifests,mod,relay,rpm,web}.rs`, `about.toml`, `crates/srx-verify/src/sbom.rs`, and `crates/srx-site/src/routes.rs`** (Modify)
    * Update the 11 Sharbh package and OCI license fields from `MIT` to `Apache-2.0` (`deb.rs` `.PKGINFO` and `render_rpm_spec`; `manifests.rs` Homebrew, Scoop, WinGet, AUR `PKGBUILD`, AUR `.SRCINFO`, Nix; `relay.rs` `Containerfile.relay`; `rpm.rs` `RPMTAG_LICENSE`; `web.rs` `Containerfile`).
    * Copy `LICENSE` (and optionally `TRADEMARKS.md`) into `/usr/share/doc/sharbh/` via `package/linux.rs` and `package/windows.rs` (`render_cli_wxs`). Add Chocolatey `<license type="expression">Apache-2.0</license>` in `manifests.rs`. Update font license labels (`fonts.rs`, `macos.rs`, `mod.rs`, `manifests.rs`, `routes.rs:404,625,2766-2769`) per `OQ-S5`. Review maintainer emails emitted in `deb.rs` and `manifests.rs`.
    * Update `about.toml` policy text to match `Apache-2.0`. (No change needed to `crates/srx-xtask/src/attest.rs` `ALLOWED_ABOUT_LICENSES`, which already allows `Apache-2.0`.)
    * Update `crates/srx-verify/src/sbom.rs:22` to restrict `CC-BY-4.0` to doc and model-weight component types (leave `sbom.rs:229` `Zlib` rule unchanged; it already matches `deny.toml`).
    * **Do not** change `crates/srx-site/src/cli.rs` `default_origin()` or `.github/workflows/pages.yml` origin URL (`validate_origin()` forbids `'/'`, and both already pass `--origin https://sharbhdev.github.io --base-path /sharbh`).

#### 2D. Supply-Chain Policy and GitHub Workflows

18. **`deny.toml` and `.github/dependabot.yml`** (Modify)
    * Flip `deny.toml:5` to `all-features = true` only after confirming target triples (`[graph].targets`) and handling banned optional features (`bolero-kani`). Keep `cargo deny --manifest-path` checks for all 14 excluded crates.
    * Enable Cargo updates in `.github/dependabot.yml` (aligned with `OQ-S7`).
19. **All 9 workflows under `.github/workflows/{bench-interop,ci,docs,miri,pages,release,soak,watch,website}.yml`** (Modify)
    * Pin every `uses:` entry to a full 40-character commit SHA. Set top-level `permissions: contents: read`.
    * In `ci.yml`: keep `continue-on-error: true` on `track-b-sn` ([ADR-0009](../adr/0009-shulini.md)); split `cargo-deny --all-features` and `reuse lint` (pinned `fsfe/reuse-action` SHA) into a standalone blocking job. Add a `.gitmodules` allowlist check and `prx` regression check.
    * In `watch.yml`: move `contents: write` and `pull-requests: write` onto `track-upstream` and switch `sharbh-watch-bot` email to a noreply bot address.
    * In `release.yml`: fail closed if `SHARBH_RELEASE_SSH_KEY` is missing; lock `assemble-and-release` to signed `refs/tags/v*` inside protected `release` Environment; disable `publish_registries` until `v0.1.0` and `OQ-S4` close; remove `|| echo "WARNING"` (require idempotent crates.io version checks when re-enabled); switch `sharbh-release-bot` email to a noreply bot address.

### Phase 3 — Local Tooling Refresh and Rulesets

20. **Install hooks and tighten GitHub settings**
    * Run `cargo xtask install-hooks` and `cargo xtask install-tools` so `0755` permissions apply to `.githooks/commit-msg` and `~/.local/bin/srx-*` matches updated hooks.
    * Enable GitHub branch/organization rulesets on `main` only after Phase 2 CI checks pass (matching `OQ-S7` merge rule and pinned `SharbhDev` status checks).

### Verification Plan

* **Build and Lint:** Run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` (plus each modified excluded crate).
* **Tests:** Run `cargo test --workspace` and tests in `crates/srx-xtask/tests/`, `crates/srx-flow/tests/`, `crates/srx-docgen/tests/`, `crates/srx-verify/tests/`, and `crates/srx-site/tests/{hardening,integration}.rs`:
  * External email passes `guard.rs`; empty email and founder key with non-founder email fail closed.
  * Missing `.srx/allowed_signers` fails `validate.rs` (tested inside a temporary directory, never deleting the real file).
  * Missing `Signed-off-by:` fails `.githooks/commit-msg`; `users.noreply.github.com` passes.
  * Unlisted submodule URL fails `check_gitmodules_allowlist`; `{shulni, prangri, gateway, hub}` HTTPS URLs pass.
  * `queue.rs` `promote_manifest` omits `-s` on `git commit-tree`, preserves `Signed-off-by:` trailers, and contains no `{VERIFIED_REF}:main` push.
  * `sbom.rs` rejects `CC-BY-4.0` on executable crates and allows it on doc/weight artifacts.
  * `vendor/` manifests set `publish = false` and patched files contain Section 4(b) notices; package outputs emit `Apache-2.0`.
* **License, Docs, and Agent Checks:**
  * `cargo deny check --all-features` at root and via `--manifest-path` across all 14 excluded crates (no banned licenses or crates such as `MPL-2.0`, `GPL`, or `openssl-sys`).
  * `reuse lint` passes against root `REUSE.toml` with zero uncovered files and no `**` catch-all glob.
  * `cargo xtask docs check`, `cargo xtask track check`, `cargo xtask validate`, and `cargo xtask flow agents check`.
* **Workflow Checks:** Verify zero mutable action tags, zero `sarvex.jatasra@gmail.com` in bot commits, `watch.yml` permissions compile cleanly, and `release.yml` fails closed on missing `SHARBH_RELEASE_SSH_KEY` (validated via actionlint / static check without pushing a `v*` tag).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies verifiable authorization boundaries for repository provenance and maintainer release gates. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults anchor clean-room separation and signed commit enforcement. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation reinforces sovereignty boundaries against untrusted upstream inputs. |
