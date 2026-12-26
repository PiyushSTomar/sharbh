# Source-Verified Reference and Task Documentation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Design Index](./README.md) | [Onboarding](./onboarding.md) | [AGENTS.md](../AGENTS.md) | [Sharbh Principles](../principles/README.md) | [Shulni](https://github.com/SharbhDev/shulni) | [Prangri](https://github.com/SharbhDev/prangri)

---

## Overview

This design defines source-verified documentation across **Sharbh (`srx`)**, **Prangri (`pn`)**, and **Shulni (`sn`)**.
Each repository keeps a flat, sorted fact manifest (`.srx/reference-facts.yaml`).
Each static site generator renders that manifest as `0 B` JS and `0 B` WASM HTML under `/reference/`.
This approach is **Path A**: zero committed generated `reference/*.md` files inside Git.

Flat task guides (`learn/troubleshooting.md` and `learn/cookbook-<task>.md`) stay inside `learn/`.
Each guide uses YAML metadata and tagged shell fences checked offline against `.srx/reference-facts.yaml`.
Core repositories keep zero cross-repository Cargo dependencies and document only shipped `0.0.1` behavior (`P-04`).

This design sequences **after** [onboarding.md](./onboarding.md) Phase 1A merges across all three repositories.
Reuse [onboarding.md](./onboarding.md) (`Key Terms`) for shared terms (`Trika`, `DCO`, `REUSE.toml`, `ASD-STE100`, `Route-Scoped CSP Airlock`).

---

## The Problem

All three Trika repositories already hold extensive architecture briefs, specs, ADRs, principles, dossiers, and research records.
Five operational gaps remain for external developers and contributors:

1. **No canonical `0.0.1` reference manifest:** `srx` (`crates/srx/src/main.rs`, 7,220 lines) parses 6 flattened `clap` command groups across 29 modules with no exported schema.
   `srx-sn` stores diagnostic codes as inline string literals across 7 modules.
   `prangri` keeps `.srx/abi-golden.yaml` for C11 headers, but lacks a CLI and gate manifest.
2. **Current documentation drift:**
   * `prangri/README.md` cites `SRX_CORE_BACKEND`, while `prangri/learn/quickstart.md` cites `SRX_GUI_BACKEND=dual`.
   * `sharbh/README.md` lists `scan`, `init`, `wrap`, `demo --json`, and `audit roi` under `0.0.1`, but places `srx doctor` under a `v0.1.0` preview block.
   * `shulni/crates/sn-site/src/waves.rs:307` documents `4` negative-invariant fixtures while the code executes `5`.
3. **Zero-dependency `xtask` limits:** `srx-xtask`, `srx-docgen`, `pn-xtask`, and `sn-xtask` have empty `[dependencies]`.
   Regex scrapers miss `clap` macros, `#[cfg]` gates, and multi-line C11 headers.
   Cold workspace builds inside `pre-commit` risk timeout limits (`CARGO_CAPTURE_TIMEOUT = 120s`).
4. **Fragmented reference routes:** `shulni.dev` serves `/reference/`, `prangri.dev` splits reference across `/crates/`, `/glossary/`, and `/proofs/`, and `sharbh.dev` has no `/reference/` route.
   CSS `display: none` filters and closed `<details>` blocks hide symbols from browser `Ctrl+F`.
5. **No verified troubleshooting or cookbooks:** Current `learn/` guides lack 4-part Troubleshooting Cards and metadata-checked shell blocks.

---

## Goals

* Export a flat, sorted `.srx/reference-facts.yaml` manifest inside each repository.
* Verify live parity between code and `.srx/reference-facts.yaml` inside `cargo test`.
* Validate `learn/troubleshooting.md` and `learn/cookbook-<task>.md` offline inside zero-dependency `cargo xtask docs check`.
* Target `< 50 ms` internal `refcheck` runtime (excluding cold `cargo` startup).
* Render one `0 B` JS and `0 B` WASM `/reference/` page per repository on `website` and `gh-pages` targets.
* Render `/reference/abi/` on `prangri.dev` from `.srx/abi-golden.yaml`.
* Render one flat, uncollapsed `/docs/search/` index for native browser `Ctrl+F` (`<= 120 KiB` gzip).
* Reuse one byte-identical `refcheck_core.rs` across `pn-xtask` and `sn-xtask` with SHA-256 parity.
* Reuse existing `srx-docgen` helpers inside `sharbh`.
* Fix the three current drift items across `prangri`, `sharbh`, and `shulni`.
* Resolve canonical environment variables: `SRX_CORE_BACKEND` (retire `SRX_GUI_BACKEND`) and `SRX_SN_BIN` (replace bare `$SN_BIN`).

---

## Non-Goals

* Do not commit generated `reference/*.md` files (Path A renders from `.srx/reference-facts.yaml`).
* Do not nest cookbooks under `learn/cookbooks/` in Phase 1 (keep flat 2-level `learn/cookbook-<task>.md` files).
* Do not export unshipped `srx-proto` `CMD_*` or `EDITOR_EXIT_*` opcodes at `0.0.1` (`P-04`).
* Do not duplicate Shulni's `stdlib` index outside `crates/srx-sn/src/guide.rs`.
* Do not run optional or slow tools (`SRX_SN_BIN`, `cvc5`, ARM SBC hardware) in default CI.
* Do not build a POSIX shell AST parser or wrapper-evasion analyzer inside zero-dependency `xtask`.
* Do not add JavaScript search or `rustdoc` bundles to hub routes or `gh-pages`.
* Do not add cross-repository Cargo dependencies between `sharbh`, `prangri`, and `shulni`.
* Do not replace existing route-scoped CSP airlocks (`studio` and `arcade`) on `*.dev`.

---

## Open Questions

* None. Field order is lexicographical by primary key. Inline diagnostic matching checks exact `DIAG_CODES` strings from `.srx/reference-facts.yaml` with no regex engine.

---

## Critical User Journeys (CUJs)

### CUJ 1: Diagnose a Compiler or Tool Error (`0 B` JS)
* **Given:** A developer runs `srx-sn check` and receives diagnostic code `EFF_LEAK` with exit code `1`.
* **When:** The developer opens `https://shulni.dev/docs/search/` with JavaScript off and presses `Ctrl+F` for `EFF_LEAK`.
* **Then:** The page displays the uncollapsed entry, `FixKind`, auto-fix flag, and a link to `/learn/troubleshooting/#EFF_LEAK`.

### CUJ 2: Rename a CLI Flag Without Doc Drift
* **Given:** A contributor renames a flag in `sharbh/crates/srx/src/main.rs` and forgets to update `learn/cookbook-wrap.md`.
* **When:** The contributor runs `cargo test` and then `cargo xtask docs check`.
* **Then:** The golden test fails until `SRX_UPDATE_FACTS=1 cargo test` updates `.srx/reference-facts.yaml`.
  Then `cargo xtask docs check` prints `file:line [REF_BROKEN_FLAG]` for the stale flag.

### CUJ 3: Build a First `0.0.1` Artifact Offline
* **Given:** A developer clones `shulni`, `prangri`, or `sharbh` with only stable Rust `1.92.0+` installed.
* **When:** The developer follows `learn/quickstart.md` and one `learn/cookbook-<task>.md` guide.
* **Then:** Every `verify=cmd` line matches a `shipped` entry in `.srx/reference-facts.yaml`.
  Each step names its prerequisite and expected success signal.

### CUJ 4: Resolve a First-Commit Hook Failure
* **Given:** A fork contributor commits without `-s` and receives a DCO rejection message.
* **When:** The contributor searches `learn/troubleshooting.md` (or presses `Ctrl+F` on `/learn/troubleshooting/`) with the verbatim error line.
* **Then:** A 4-part Troubleshooting Card matches the exact error, explains the cause, lists fix steps, and gives a verify command.

---

## Technical Plan (Architecture)

### 1. System Data Flow

Each repository operates standalone.
Owned crates publish flat YAML facts during `cargo test`.
Zero-dependency `*-xtask` checks `learn/` files offline.
Static site generators (`*-site`) render `0 B` JS HTML pages.

```mermaid
flowchart TD
    Src["Owned Crates (srx, srx-sn, pn-shell)"] --> Test["cargo test Golden Parity Gate"]
    Deferred["DEFERRED.md (sharbh)"] --> Test
    Test --> Facts[".srx/reference-facts.yaml (Flat, Sorted)"]
    Abi[".srx/abi-golden.yaml (prangri)"] --> Site["*-site Static Generator (0 B JS)"]
    Facts --> Xtask["Zero-Dep refcheck (docs check)"]
    Learn["Flat learn/ Guides and Cookbooks"] --> Xtask
    Facts --> Site
    Learn --> Site
    Site --> Ref["/reference/ and /reference/abi/ (prangri)"]
    Site --> Search["/docs/search/ Flat Ctrl+F Index"]
    Site --> Guides["/learn/troubleshooting/ and Cookbooks"]
```

### 2. Canonical Flat Fact Manifest (`.srx/reference-facts.yaml`)

Use flat, single-line records modeled after `prangri/.srx/abi-golden.yaml` so a minimal line parser reads the manifest safely without YAML anchors or aliases:

```yaml
schema: 1
repo: shulni
version: "0.0.1"
cmd: srx-sn|check|srx-sn-check|shipped|--json|Type-check and effect-check one .sn source file.
diag: EFF_LEAK|effect|capability_change|false|shipped|Function invokes an effect absent from its row.
env: SRX_SN_BIN|shipped|Path to pinned srx-sn binary for optional Wave 2/3 parity.
crate: srx-sn|true|shipped|Zero-dependency Stage 1 bootstrap compiler.
```

* **Sorting:** Sort every record lexicographically by record type and primary key (`cmd`, `crate`, `diag`, `env`).
* **Uniqueness:** Prefix HTML anchor IDs by record type (`cmd-srx-sn-check`, `crate-srx-sn`, `diag-EFF_LEAK`, `env-SRX_SN_BIN`) to avoid collisions on `/docs/search/`.
* **Regeneration command:** Run `SRX_UPDATE_FACTS=1 cargo test --test reference_facts` to rewrite `.srx/reference-facts.yaml`, then commit the diff.
* **Non-empty check:** Golden tests fail if `cmd`, `diag`, or `crate` has zero records, or if `schema != 1` or `repo` mismatches.
* **Per-repository ownership:**
  * **`shulni`:** Put `SUBCOMMANDS` and `DIAG_CODES` inside a dedicated `crates/srx-sn/src/catalog.rs` (not `guide.rs`).
    Update `crates/srx-sn/src/main.rs` dispatch and help output to read `catalog::SUBCOMMANDS`.
    `crates/srx-sn/tests/reference_facts.rs` checks compiler facts only; `sn-xtask` checks excluded `sn-verify`/`sn-xtask`/workspace crate rows from `Cargo.toml` during `docs check`.
  * **`prangri`:** Put `CLI_COMMANDS` (`srx-gui`, `srx-sbc`), canonical `ENV_VARS` (`SRX_CORE_BACKEND`), and static gate IDs (`crates/pn-shell/src/gates.rs`) inside `crates/pn-shell/src/ref_catalog.rs`.
    Keep `crates/pn-shell/src/bin/srx-gui.rs` and `crates/pn-sbc/src/bin/srx-sbc.rs` aligned with `ref_catalog.rs`.
    Keep C11 header facts inside existing `.srx/abi-golden.yaml`.
  * **`sharbh`:** Add `srx-lint.workspace = true` to `crates/srx/Cargo.toml`.
    Add `crates/srx/src/ref_export.rs` to read `Cli::command()` via `clap::CommandFactory` and `STE_RULE_CATALOG` from `srx-lint`.
    Cross-check `maturity: shipped` records against `DEFERRED.md` through existing `srx-docgen::deferred::parse_deferred_md`.
    Do not export `srx-proto` `CMD_*` or `EDITOR_EXIT_*` opcodes at `0.0.1`.

### 3. Metadata-Verified Flat `learn/` Files

Keep `learn/troubleshooting.md` and `learn/cookbook-<task>.md` flat at depth 2 as a pragmatic Phase 1 choice to avoid collisions with Shulni's flat `/learn/{effects,arena,secrets,cas,ffi,pqc,studio,forge,crucible,anvil}/` routes and keep existing depth-2 checks intact.

#### A. Flat YAML Frontmatter

Use flat keys only (no nested `verify:` wrapper):

```yaml
---
diataxis: howto
scope: shipped_001
paths:
  - "crates/srx-sn/probes/blood/main.sn"
symbols:
  - "srx-sn"
diagnostics:
  - "EFF_LEAK"
---
```

* Accepted `diataxis` values: `tutorial`, `howto`, or `troubleshooting`.
* `refcheck` validates each `paths` entry as a non-symlink regular file or directory inside the canonical repository root (using `O_NOFOLLOW` on the final component and canonicalization for parent directories).
* `refcheck` validates `symbols` and `diagnostics` against `.srx/reference-facts.yaml`.

#### B. Tagged Code-Fence Rules

Every fenced `sh`, `bash`, or `console` block inside `learn/troubleshooting.md` and `learn/cookbook-<task>.md` requires one tag:

* ```` ```sh verify=cmd ````: Single-line direct invocation parsed by simple whitespace and quote splitting.
  Check binary, subcommand, flags, and `maturity: shipped` against `.srx/reference-facts.yaml`.
  Optional suffix `requires=SRX_SN_BIN`, `requires=c11`, or `requires=cvc5` documents optional prerequisites.
  Reject pipes, chaining (`&&`, `||`, `;`), subshells, and wrapper commands with `REF_UNSUPPORTED_SHELL`.
* ```` ```sh verify=external ````: External tools only (`git`, `rustup`, `gzip`).
  Reject lines whose command word is a Trika binary (`srx`, `srxd`, `srx-sn`, `srx-gui`, `srx-sbc`, or `cargo xtask`).
* ```` ```sh verify=output ````: Terminal output transcripts.
  Unverified prose (`P-04`); never claim runtime proof.
* Reject untagged `sh`, `bash`, or `console` blocks.

#### C. Trimmed Error-Code Set (5 Codes)

`refcheck` emits deterministic `file:line [<CODE>]` diagnostics:

* `REF_BROKEN_CMD`: Unknown binary or subcommand, deferred command, or Trika command inside `verify=external`.
* `REF_BROKEN_FLAG`: Unknown flag on a `verify=cmd` line.
* `REF_BROKEN_DIAG`: Diagnostic literal in frontmatter or inline code missing from `.srx/reference-facts.yaml`.
* `REF_BROKEN_PATH`: Missing, symlinked, or out-of-root path in frontmatter `paths`.
* `REF_UNSUPPORTED_SHELL`: Untagged shell block, malformed frontmatter, unknown `requires=` key, or multi-step shell syntax inside `verify=cmd`.

#### D. ASD-STE100 Rules and Troubleshooting Card Schema

* Inline code spans and fenced code blocks are already exempt from STE-100 prose checks in all three repositories (`strip_inline_code`).
* Update existing `.srx/ste-glossary.toml` files using each repository's own TOML schema:
  * `sharbh`: top-level `technical_names = [...]`.
  * `prangri`: `[technical_names]` table of `Term = "definition"` pairs.
  * `shulni`: `[technical_names]` table with `terms = [...]`.
* Add `learn/` troubleshooting and cookbook files to `STYLE_STRICT_DOCS` in `sharbh` only after glossary terms land.
* Every entry in `learn/troubleshooting.md` uses the 4-part Troubleshooting Card:
  1. **Exact Error:** verbatim code block, exit code, and `#<CODE>` anchor.
  2. **Cause:** 1–2 active-voice sentences (`<= 25` words each).
  3. **Fix:** numbered imperative steps (`<= 20` words each).
  4. **Verify:** tagged `verify=cmd` or `verify=external` block with expected output.

### 4. Static Portal Design (`0 B` JS / `0 B` WASM)

#### A. Canonical URL Map (`Website` and `GhPages`)

| Canonical Route | Source | Notes |
| :--- | :--- | :--- |
| `/reference/` | `.srx/reference-facts.yaml` | One page per repository at `0.0.1`. Preserves existing static HTML sections and `/spec/*` downloads on `shulni.dev`. |
| `/reference/abi/` | `.srx/abi-golden.yaml` | `prangri` only in Phase 1 (20 Wave 2/3 C11 headers). |
| `/docs/search/` | Facts and docs index | Flat, uncollapsed `Ctrl+F` index (`<= 120 KiB` gzip). No `display: none` or closed `<details>`. |
| `/learn/troubleshooting/` | `learn/troubleshooting.md` | 4-part Troubleshooting Cards with `#<CODE>` anchors. |
| `/learn/cookbook-<task>/` | `learn/cookbook-<task>.md` | Flat task cookbooks; zero collision with Shulni lab routes. |

* **Legacy URL compatibility:** Keep `/crates/` and `/glossary/` live on `prangri.dev` and `gh-pages` (do not use Cloudflare-only `301` redirects). Link them from `/reference/` and use `<link rel="canonical">` where consolidated.
* **`verify_corpus_propagation` alignment:** Update `pn-site` and `sn-site` so flat `learn/troubleshooting.md` and `learn/cookbook-*.md` emit canonical `/learn/<slug>/` routes and keep `/docs/learn/<slug>/` canonicalized with distinct `<title>` strings (or update `verify_corpus_propagation` explicitly to expect `/learn/<slug>/`).
* **`sharbh` `Website` and `GhPages` parity:** Update `srx-site/src/routes.rs` and `verify.rs` so `/learn/*` and `/reference/` render identically on both `SiteTarget::Website` and `SiteTarget::GhPages`.

#### B. Security, Copy, and Budget Rules

* **Escaping:** Escape `&`, `<`, `>`, `"`, and `'` in all HTML text and attribute values. Reject Unicode control and bidirectional override characters.
* **Email guard:** Wrap generated `/reference/`, `/docs/search/`, and `/learn/` HTML bodies in `<!--email_off-->...<!--/email_off-->` and verify on both `Website` and `GhPages`.
* **Do not widen `is_raw_corpus_page`:** Keep `/reference/` out of `is_raw_corpus_page` in `srx-site/src/verify.rs` (`contains_standalone_consumer_srx` already ignores `_`, so `SRX_*` passes while jargon and legacy `prx` checks stay active).
* **Copy gates:** Follow `sn-site/src/verify.rs:527` rules (no `utilize`, `leverage`, `ensure`, `prx`, `Active Scaffold`, or `MIT License` outside `docs/` and `waves/`).
* **Size budgets:** Reuse existing `tokens.css` and `nx.css` classes (`0 B` added to global `site.css`, cap `32 KiB` gzip). Keep each `/reference/` page `<= 60 KiB` gzip (defer subpage partitioning until measured output approaches `60 KiB`). Keep `/docs/search/` `<= 120 KiB` gzip. Leave `llms-full.txt` unchanged (already capped at `512 KiB` in `sn-site/src/verify.rs:74`); link `/reference/` from `llms.txt`.
* **Pre-commit and Refinery hooks:** Add `.srx/reference-facts.yaml` to `plan.docs` triggers in `pn-xtask/src/hook.rs` and `sn-xtask/src/hook.rs` (both land with `onboarding.md`). Update `sharbh/crates/srx-xtask/src/hook.rs` to run `refcheck` during normal commits and Refinery post-batch sync (`SRX_WORKER=1`).
* **JSON format note:** `build-manifest.json` stays `.json` to preserve the existing site manifest contract. Add `cli_commands` and `diagnostics` counts only.

### 5. Shared Core Without Cross-Repository Coupling

Mirror one byte-identical pure-`std` `refcheck_core.rs` across `pn-xtask` and `sn-xtask`, locked with a SHA-256 parity test (same pattern as `agents_core.rs` in [onboarding.md](./onboarding.md)).
In `sharbh`, implement `crates/srx-docgen/src/refcheck.rs` by reusing existing `srx-docgen` helpers (`read_regular_utf8_capped`, `strip_frontmatter`, `update_fence`, `is_within_root`, `parse_deferred_md`).
Test the same 5-code negative fixture set in all three repositories.

---

## Alternatives Considered

### Alternative A: Checked-In Flat `reference/*.md` Files (Path B)
* **Pros:** Readable on GitHub without a browser portal.
* **Cons:** Requires `"reference/**"` in all three `REUSE.toml` files, extra `HEADER_DIRS`/`DOC_DIRS` edits, and risks STE-100 noise on raw signatures.
* **Decision:** Rejected by author. Path A renders `/reference/` from `.srx/reference-facts.yaml` with zero committed generated Markdown drift.

### Alternative B: Nested `learn/cookbooks/<task>.md` Subfolder
* **Pros:** Groups cookbooks in a subfolder on GitHub.
* **Cons:** Requires updates to depth-2 checks in `srx-docgen/src/check.rs`, `pn-site`, and `sn-site`.
* **Decision:** Rejected by author for Phase 1. Flat `learn/cookbook-<task>.md` files avoid collisions with Shulni lab routes without a traversal rewrite.

### Alternative C: Zero-Dependency Rust Source Regex Scraping
* **Pros:** Avoids golden manifest tests in workspace crates.
* **Cons:** Misses `clap` macros, `#[cfg]` gates, imperative match arms, and multi-line C11 headers.
* **Decision:** Rejected. Split-phase `.srx/reference-facts.yaml` reads exact compiler metadata offline.

### Alternative D: Workspace Compilation Inside `pre-commit`
* **Pros:** Reads live `--help` output during each commit.
* **Cons:** Cold workspace builds risk `CARGO_CAPTURE_TIMEOUT = 120s` and break Refinery worker isolation.
* **Decision:** Rejected. Read committed `.srx/reference-facts.yaml` offline in `pre-commit`; check live parity in `cargo test`.

### Alternative E: Full Executable Cookbook CI
* **Pros:** Tests runtime output for every code block.
* **Cons:** Slows PR checks and fails on optional toolchains (`SRX_SN_BIN`, `cvc5`, ARM SBC hardware).
* **Decision:** Rejected by author. Static `verify=cmd` checks catch stale commands, flags, paths, and codes offline.

### Alternative F: JavaScript `rustdoc` Search on Hub Routes
* **Pros:** Built-in fuzzy API search.
* **Cons:** Breaks `script-src 'none'` (`0 B` JS and `0 B` WASM) on hub routes and `gh-pages`.
* **Decision:** Rejected by author. Flat `/docs/search/` supports native `Ctrl+F` with zero JavaScript.

### Alternative G: Three Independent `refcheck.rs` Implementations
* **Pros:** Zero SHA-256 mirror commits.
* **Cons:** Duplicates frontmatter, shell-split, and `O_NOFOLLOW` checks across three crates.
* **Decision:** Rejected. Mirror byte-identical `refcheck_core.rs` across `pn-xtask` and `sn-xtask`, and reuse `srx-docgen` helpers in `sharbh`.

### Alternative H: Full POSIX-Lite Shell Lexer and YAML Anchor Parser
* **Pros:** Parses arbitrary shell pipelines and nested YAML.
* **Cons:** High bug surface inside zero-dependency `xtask` crates.
* **Decision:** Rejected. Use flat single-line manifest records and single-line direct `verify=cmd` invocations.

---

## Risks and Mitigations

*Note: `AGENTS.md` Section 3 reserves the six strategic frameworks (`SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA`, `GTM`) for tool dossiers and strategic documents. This operational tooling design uses a concise risk table.*

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Manifest drift during flag rename | Local `REF_BROKEN_FLAG` confusion before regen | Document `SRX_UPDATE_FACTS=1 cargo test` in error hint and `learn/troubleshooting.md`. |
| Unverified `verify=output` transcripts | Stale output example remains undetected (`P-04`) | Label `verify=output` as unverified prose; add optional Tier-2 smoke checks later. |
| Mutating `verify=cmd` snippet | Valid flag name hides destructive side effect | Require human PR review on cookbook diffs; `verify=cmd` checks syntax, not safety. |
| `sn-site` / `pn-site` copy or `@` gate failure | Build fails on `@no_trap` or banned words | Wrap bodies in `<!--email_off-->` and enforce STE-100 on prose outside code spans. |

---

## Non-Functional Requirements

* **Security & Privacy:** Validate `learn/` `paths` as non-symlink regular files or directories inside the canonical repository root (`O_NOFOLLOW` on final component, bounded UTF-8 reads). Escape `&`, `<`, `>`, `"`, and `'` in all HTML output. Reject Unicode control and bidirectional override characters. Keep `script-src 'none'` (`0 B` JS and `0 B` WASM) on `/reference/`, `/docs/search/`, `/learn/troubleshooting/`, `/learn/cookbook-*`, and `gh-pages`.
* **Performance & Budgets:** Target `< 50 ms` internal `refcheck` runtime (excluding cold `cargo` startup). Target `<= 60 KiB` gzip per `/reference/` page and `<= 120 KiB` gzip for `/docs/search/`. Add `0 B` to global `site.css` (`<= 32 KiB` gzip hard cap). Keep `llms-full.txt` `<= 512 KiB` in `sn-site` and uncompressed `gh-pages` under `12 MiB` (`pn-site`) and `25 MiB` (`sn-site`, `srx-site`).
* **Rollout & Rollback:** Execute **Batch 1 (`shulni`)**, **Batch 2 (`prangri`)**, **Batch 3 (`sharbh`)**, and **Batch 4 (cross-portal links)** in dependency order, one repository at a time. Each batch reverts with one `git revert` when landed as one squashed commit without conflicting follow-up edits.

---

## Additional Resources

* [onboarding.md](./onboarding.md) — Phase 1A contributor onboarding, `agents_core.rs` parity, and `/learn/` hubs.
* [Shulni `guide.rs`](https://github.com/SharbhDev/shulni/blob/main/crates/srx-sn/src/guide.rs) — existing token-budgeted stdlib and grammar exporter.
* [Prangri `abi.rs`](https://github.com/SharbhDev/prangri/blob/main/crates/pn-xtask/src/abi.rs) — existing `.srx/abi-golden.yaml` flat golden manifest pattern.

---

## Future Improvements

* **Selective offline smoke suite:** Run pure-Rust `verify=cmd` blocks in a nightly CI job once Checkpoints `0A`–`0C` ship.
* **Subpage partitioning:** Split `/reference/` or `/docs/search/` only when measured gzip output approaches `60 KiB` or `120 KiB`.
* **Opt-in fuzzy search island:** Add a route-scoped CSP airlock search island only if symbol count exceeds `1,500` entries.

---

## Detailed Implementation Plan

Prerequisite: merge [onboarding.md](./onboarding.md) Phase 1A across `shulni`, `prangri`, and `sharbh` first.
Work inside a portable worktree: `${SRX_WORKTREE_ROOT:-../worktrees}/<repo>-<slug>`.

### Batch 1 — `shulni` (`SharbhDev/shulni`)

1. **`crates/srx-sn/src/catalog.rs`** (Create) and **`crates/srx-sn/src/{lib.rs,main.rs}`** (Modify)
   * Declare `pub const SUBCOMMANDS` (20 subcommands, flags, exit codes `0..=3`, `shipped`).
   * Declare `pub const DIAG_CODES` covering `frontend.rs`, `ir.rs`, `c11.rs`, `wasm.rs`, `cas.rs`, `pkg.rs`, and `mono.rs`.
   * Add `render_reference_facts_yaml() -> String` producing flat, sorted `schema: 1` records for `srx-sn` only.
   * Update `main.rs` dispatch and help text to read `catalog::SUBCOMMANDS`.
2. **`crates/srx-sn/src/{frontend,ir,c11,wasm,cas,pkg,mono}.rs`** (Modify)
   * Replace inline diagnostic string literals (including 7 codes in `mono.rs`) with `catalog::DIAG_CODES` constants.
   * Keep runtime behavior unchanged.
3. **`.srx/reference-facts.yaml`** (Create) and **`crates/srx-sn/tests/reference_facts.rs`** (Create)
   * Commit the output of `render_reference_facts_yaml()` via `SRX_UPDATE_FACTS=1 cargo test -p srx-sn --test reference_facts`.
   * Assert golden equality, `schema: 1`, `repo: shulni`, and non-empty `cmd` and `diag` lists.
4. **`.srx/ste-glossary.toml`** (Modify — existing `[technical_names] terms = [...]` schema)
   * Append `Troubleshooting`, `Quickstart`, `Cookbook`, `Subcommand`, `Exit code`, `Lockfile`, `Toolchain`, `Worktree`, `Symlink`, `Reproducer`, `ABI header`, and `Diagnostic code`.
5. **`crates/sn-xtask/src/refcheck_core.rs`** (Create), **`crates/sn-xtask/src/refcheck.rs`** (Create), **`crates/sn-xtask/src/{lib.rs,docs.rs,hook.rs}`** (Modify)
   * Write pure-`std` `refcheck_core.rs` enforcing flat manifest parsing, flat frontmatter, single-line `verify=cmd` rules, the 5 `REF_*` codes, and `O_NOFOLLOW` root-confined path checks.
   * Lock `EXPECTED_REFCHECK_CORE_SHA256` inside `refcheck.rs` with a parity unit test.
   * Validate excluded `sn-verify`, `sn-xtask`, and workspace crate rows during `docs::check`.
   * Add `.srx/reference-facts.yaml` to `plan.docs` inside `select_pre_commit_checks()`.
6. **`crates/sn-xtask/tests/fixtures/refcheck/`** (Create)
   * Add one valid fixture and 5 negative fixtures covering every `REF_*` code.
7. **`learn/troubleshooting.md`** (Create), **`learn/cookbook-check.md`** (Create), **`learn/README.md`** (Modify), **`learn/quickstart.md`** (Modify)
   * Write 4-part Troubleshooting Cards for compiler `DIAG_CODES` and DCO hook failures.
   * Write `learn/cookbook-check.md` with flat frontmatter and tagged shell blocks.
   * Link both files from `learn/README.md` and `learn/quickstart.md`.
8. **`crates/sn-site/src/waves.rs`** (Modify)
   * Fix line 307 comment from `4` to `5` negative-invariant fixtures.
9. **`crates/sn-site/src/{ingest.rs,routes.rs,manifest.rs,verify.rs}`** (Modify)
   * Ingest `.srx/reference-facts.yaml` and preserve existing `/reference/` static sections and `/spec/*` downloads.
   * Add flat, uncollapsed `Ctrl+F` `/docs/search/` index (`<= 120 KiB` gzip) with type-prefixed anchors.
   * Wrap generated HTML bodies in `<!--email_off-->` and escape `&`, `<`, `>`, `"`, and `'`.
   * Add `cli_commands` and `diagnostics` counts to `build-manifest.json`.
   * Handle `verify_corpus_propagation` and unique `<title>` values for `learn/troubleshooting.md` and `learn/cookbook-check.md`.
   * Keep `/learn/{effects,arena,secrets,cas,ffi,pqc,studio,forge,crucible,anvil}/` untouched.

### Batch 2 — `prangri` (`SharbhDev/prangri`)

10. **`crates/pn-shell/src/ref_catalog.rs`** (Create) and **`crates/pn-shell/src/{lib.rs,gates.rs}`** (Modify)
    * Export static `GATE_IDS` / descriptors from `gates.rs` (22 live gates).
    * Declare `CLI_COMMANDS` for `crates/pn-shell/src/bin/srx-gui.rs` and `crates/pn-sbc/src/bin/srx-sbc.rs`.
    * Declare `SRX_CORE_BACKEND` as the sole canonical backend environment variable.
    * Add `render_reference_facts_yaml() -> String` returning flat, sorted `schema: 1` records.
11. **`.srx/reference-facts.yaml`** (Create) and **`crates/pn-shell/tests/reference_facts.rs`** (Create)
    * Commit manifest via `SRX_UPDATE_FACTS=1 cargo test -p pn-shell --test reference_facts`.
    * Assert golden equality, `schema: 1`, `repo: prangri`, and non-empty records.
12. **`.srx/ste-glossary.toml`** (Modify — existing `[technical_names] Term = "definition"` map schema)
    * Add the same 12 Technical Names with short definitions.
13. **`crates/pn-xtask/src/refcheck_core.rs`** (Create), **`crates/pn-xtask/src/refcheck.rs`** (Create), **`crates/pn-xtask/src/{lib.rs,docs.rs,hook.rs}`** (Modify), **`crates/pn-xtask/tests/fixtures/refcheck/`** (Create), **`REUSE.toml`** (Modify)
    * Mirror byte-identical `refcheck_core.rs` from Batch 1 and lock identical `EXPECTED_REFCHECK_CORE_SHA256`.
    * Add `.srx/reference-facts.yaml` to `plan.docs` inside `select_pre_commit_checks()`.
    * Add explicit `REUSE.toml` entries for `.srx/reference-facts.yaml`, new `learn/*.md` files, and `refcheck` fixtures.
14. **`learn/troubleshooting.md`** (Create), **`learn/cookbook-gates.md`** (Create), **`README.md`** (Modify), **`learn/README.md`** (Modify), **`learn/quickstart.md`** (Modify)
    * Replace `SRX_GUI_BACKEND` with `SRX_CORE_BACKEND` and bare `$SN_BIN` with `SRX_SN_BIN`.
    * Write 4-part Troubleshooting Cards (ABI drift, `REUSE.toml`, DCO hook, optional `SRX_SN_BIN`).
    * Write `learn/cookbook-gates.md` with flat frontmatter and tagged shell blocks.
15. **`crates/pn-site/src/prangri/{ingest.rs,routes.rs}`**, **`crates/pn-site/src/core/verify.rs`** (Modify)
    * Add one `/reference/` page and `/reference/abi/` sourced from `.srx/abi-golden.yaml`.
    * Keep legacy `/crates/` and `/glossary/` live with `<link rel="canonical">` where consolidated.
    * Upgrade `/docs/search/` into a flat `Ctrl+F` index (`<= 120 KiB` gzip) with type-prefixed anchors.
    * Wrap generated HTML bodies in `<!--email_off-->` and escape `&`, `<`, `>`, `"`, and `'`.
    * Update `verify_corpus_propagation` for flat `learn/troubleshooting.md` and `learn/cookbook-gates.md` without duplicate `<title>` failures.
    * Keep uncompressed `gh-pages` under `12 MiB`.

### Batch 3 — `sharbh` (`SharbhDev/sharbh`)

16. **`crates/srx/Cargo.toml`** (Modify), **`crates/srx/src/ref_export.rs`** (Create), **`crates/srx/src/main.rs`** (Modify)
    * Add `srx-lint.workspace = true` to `crates/srx/Cargo.toml`.
    * Introspect `Cli::command()` via `clap::CommandFactory` (all 6 groups) and `STE_RULE_CATALOG` from `srx-lint`.
    * Omit `srx-proto` `CMD_*` and `EDITOR_EXIT_*` opcodes at `0.0.1`.
    * Emit flat, sorted `schema: 1` `.srx/reference-facts.yaml`.
17. **`.srx/reference-facts.yaml`** (Create) and **`crates/srx/tests/reference_facts.rs`** (Create)
    * Commit manifest via `SRX_UPDATE_FACTS=1 cargo test -p srx --test reference_facts`.
    * Assert golden parity and check `maturity: shipped` records against `DEFERRED.md`.
18. **`.srx/ste-glossary.toml`** (Modify — existing top-level `technical_names = [...]` array schema)
    * Append the same 12 Technical Names.
19. **`crates/srx-docgen/src/refcheck.rs`** (Create), **`crates/srx-docgen/src/{lib.rs,check.rs}`** (Modify), **`crates/srx-xtask/src/hook.rs`** (Modify), **`crates/srx-docgen/tests/fixtures/refcheck/`** (Create)
    * Reuse existing `srx-docgen` helpers (`read_regular_utf8_capped`, `strip_frontmatter`, `update_fence`, `is_within_root`, `parse_deferred_md`).
    * Enforce the same 5-code `REF_*` fixture suite.
    * Add `learn/troubleshooting.md` and `learn/cookbook-*.md` to `STYLE_STRICT_DOCS` after glossary update.
    * Wire `refcheck` into `srx-xtask/src/hook.rs` for normal commits and Refinery post-batch sync (`SRX_WORKER=1`).
20. **`learn/troubleshooting.md`** (Create), **`learn/cookbook-wrap.md`** (Create), **`README.md`** (Modify), **`learn/README.md`** (Modify), **`learn/quickstart.md`** (Modify)
    * Update `sharbh/README.md` so `srx doctor` status matches actual `0.0.1` behavior.
    * Write 4-part Troubleshooting Cards (hook/DCO, `docs check`, `SRX_NO_PREBUILT=1`, macOS `BestEffort`).
    * Write `learn/cookbook-wrap.md` covering tighten-only `.srx/policy.cedar` checks.
21. **`crates/srx-site/src/{ingest.rs,learn.rs,routes.rs,manifest.rs,verify.rs}`** (Modify)
    * Update `load_learn_handbooks` to load flat `learn/*.md` files (excluding `README.md`).
    * Emit `/learn/*` and one `/reference/` page on both `SiteTarget::Website` and `SiteTarget::GhPages`.
    * Add flat `Ctrl+F` `/docs/search/` (`<= 120 KiB` gzip) with type-prefixed anchors.
    * Keep `/reference/` out of `is_raw_corpus_page`.
    * Wrap generated bodies in `<!--email_off-->` and verify on both targets.
    * Add `cli_commands` and `diagnostics` counts in `crates/srx-site/src/manifest.rs`.

### Batch 4 — Design Registration and Cross-Portal Links

22. **`design/reference.md`** (Create/Modify), **`design/README.md`** (Modify), **`crates/srx-site/src/ingest.rs`** (Modify), **`crates/srx-site/src/routes.rs`** (Modify)
    * Publish this design document after approval and register it in `design/README.md`.
    * Add `reference` to `load_guide_docs` (`ingest.rs`) and `guide_eyebrow` (`routes.rs`) so existing `srx-site` unit tests pass.
23. **Cross-portal link pass (`sn-site`, `pn-site`, `srx-site` `routes.rs`)** (Modify after Batches 1–3 deploy)
    * Link other Trika `/docs/search/` and `/reference/` pages only after each target URL returns HTTP `200`.

### Verification Plan

* **Format and lint:**
  * Run `cargo fmt --all -- --check` and `cargo fmt --manifest-path <crate>/Cargo.toml -- --check` (including `STANDALONE_FMT_MANIFESTS` in `prangri`, such as `crates/pn-ffi/Cargo.toml`).
  * Run `cargo clippy --workspace --all-targets -- -D warnings` plus excluded `*-xtask`, `srx-docgen`, and `*-site` crates.
* **Golden parity and validator tests:**
  * `shulni`: `cargo test -p srx-sn --test reference_facts` and `cargo test --manifest-path crates/sn-xtask/Cargo.toml`.
  * `prangri`: `cargo test -p pn-shell --test reference_facts` and `cargo test --manifest-path crates/pn-xtask/Cargo.toml`.
  * `sharbh`: `cargo test -p srx --test reference_facts` and `cargo test --manifest-path crates/srx-docgen/Cargo.toml`.
  * Verify `refcheck_core.rs` SHA-256 parity between `pn-xtask` and `sn-xtask`.
  * Confirm all 5 negative `REF_*` fixtures fail with expected codes in each repository.
* **Offline check and static portals:**
  * Run `cargo xtask docs check` (measure internal `refcheck` time against the `< 50 ms` target).
  * `shulni` and `prangri`: run `cargo xtask site check`.
  * `sharbh`: run `SRX_NO_PREBUILT=1 cargo xtask site check --verify-target website --verify-target gh-pages`.
  * Confirm `0 B` JS and `0 B` WASM, `<= 60 KiB` gzip on `/reference/`, `<= 120 KiB` gzip on `/docs/search/`, `site.css <= 32 KiB` gzip, `llms-full.txt <= 512 KiB` (`sn-site`), `broken_links=0`, zero duplicate `<title>` tags, and every generated body wrapped in `<!--email_off-->`.
* **Manual browser check:**
  * Disable JavaScript in a browser.
  * Open `/docs/search/` on each portal.
  * Press `Ctrl+F` for `EFF_LEAK` (`shulni`), `SRX_CORE_BACKEND` (`prangri`), and `srx wrap` (`sharbh`).
  * Confirm each result matches without any panel expansion.

---

## Research Evidence Base

| Paper | Relation | Domain | Design Rationale |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (Proc. IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Fail-safe defaults and least-privilege rules ground `O_NOFOLLOW` path checks, `script-src 'none'` hub routes, and fail-closed `REF_*` checks. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | This paper grounds tighten-only `.srx/policy.cedar` cookbooks (`learn/cookbook-wrap.md`). |
| Jimenez et al., *SWE-bench: Can Language Models Resolve Real-World GitHub Issues?* (ICLR 2024), [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | This paper grounds executable repository-level testing used by golden parity tests and offline checks. |
| Ahmed, Ganhotra, Shinnar et al., *Investigating Test Overfitting on SWE-bench* (2025), [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting risks motivate keeping offline citation checks separate from mandatory `cargo test` golden parity gates. |

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
