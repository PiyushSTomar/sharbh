# Source-Verified Reference and Task Documentation

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

This design defines a source-verified documentation system across **Sharbh (`srx`)**, **Prangri (`pn`)**, and **Shulni (`sn`)**. It pairs a machine-checked canonical fact manifest (`.srx/reference-facts.yaml`) with metadata-verified task cookbooks and troubleshooting guides inside `learn/`.

Every website (`sharbh.dev`, `prangri.dev`, `shulni.dev`, and `gh-pages`) renders `/reference/` hubs, partitioned reference subpages, and a fully expanded `Ctrl+F` `/docs/search/` index as `0 B` JS / `0 B` WASM static HTML. Core repositories keep zero cross-repo Cargo dependencies, zero committed generated `reference/*.md` drift, and strict `VERSION 0.0.1` honesty (`P-04`).

## The Problem

All three Trika repositories already contain extensive architectural briefs, specs, ADRs, principles, dossiers, and research records. What breaks down for an external developer or contributor today is **operational accuracy and lookup speed**:

1. **No canonical shipped-only reference contract:** `srx` (`crates/srx/src/main.rs`, 7,220 lines) parses 6 flattened `clap` command groups across ~29 modules without exporting a machine-readable schema. `srx-sn` stores diagnostic code strings as untyped literals across 6+ modules. `prangri` has `.srx/abi-golden.yaml` for C11 headers, yet no unified CLI and gate schema for `srx-gui` and `srx-sbc`.
2. **Live documentation drift:** `prangri/README.md` cites `SRX_CORE_BACKEND`, while `prangri/learn/quickstart.md` cites `SRX_GUI_BACKEND=dual`. `sharbh/README.md` places live `0.0.1` `srx` subcommands (`scan`, `init`, `wrap`, `demo`, `doctor`) under a planned `v0.1.0` heading. `sn-site/src/waves.rs:307` documents four negative-invariant fixtures while executing five.
3. **Zero-dep `xtask` cannot scrape Rust source safely:** `srx-xtask`, `srx-docgen`, `pn-xtask`, and `sn-xtask` enforce empty `[dependencies]` for fast offline `pre-commit` checks. Regex scrapers fail silently on `clap` macros, `#[cfg]` gates, and multi-line C11 headers; compiling the 44-crate `sharbh` workspace inside `pre-commit` violates commit latency limits (`CARGO_CAPTURE_TIMEOUT = 120s`).
4. **Fragmented reference routes and `0 B` JS lookup gaps:** `shulni.dev` already serves `/reference/`, `prangri.dev` splits reference across `/crates/`, `/glossary/`, and `/proofs/`, and `sharbh.dev` has no `/reference/` route. CSS `display: none` filters and closed `<details>` blocks hide error codes from browser `Ctrl+F`.
5. **No verified task cookbooks or troubleshooting cards:** Existing `learn/` guides focus on onboarding and persona overviews. They lack symptom-matched Troubleshooting Cards and metadata-checked `verify=cmd` shell blocks that prevent flags, paths, and error codes from rotting silently.

## Goals

* **Canonical fact manifest (`.srx/reference-facts.yaml`):** Generate and golden-test shipped `0.0.1` CLI commands, flags, exit codes, diagnostic codes, C11 ABIs, crates, and stdlib items inside each owning repo's existing `cargo test`.
* **Fast offline verification (`< 50 ms`):** Validate `learn/` citations, code fences, and frontmatter inside zero-dependency `cargo xtask docs check` with zero workspace rebuilds and zero Rust regex scraping.
* **Path A live reference routes (`0 B` JS / `0 B` WASM):** Render partitioned `/reference/` hubs and subpages (`<= 60 KiB` gzip per page) directly inside `srx-site`, `pn-site`, and `sn-site` for both `website` and `gh-pages` targets, with zero committed generated `reference/*.md` files.
* **Native `Ctrl+F` discoverability:** Ship a single-page, fully expanded `/docs/search/` Master Symbol Index on all three portals (`<= 120 KiB` gzip) with deterministic, never-renumbered anchor IDs and zero `display: none` hiding.
* **Metadata-verified flat `learn/` cookbooks:** Add `learn/troubleshooting.md` and task-specific `learn/cookbook-<task>.md` files using YAML `verify:` frontmatter, tagged `verify=cmd` / `verify=external` / `verify=output` code fences, and 4-part Troubleshooting Cards.
* **Shipped-only `0.0.1` honesty (`P-04`):** Tag every manifest entry as `shipped`, `scaffold`, or `deferred` (cross-checked against `DEFERRED.md`), and fail CI if any `learn/` cookbook presents a deferred command as live.
* **Fix live drift:** Reconcile `SRX_CORE_BACKEND` vs `SRX_GUI_BACKEND` in `prangri`, clarify shipped `0.0.1` `srx` CLI status in `sharbh`, and fix `sn-site/src/waves.rs` fixture count text.

## Non-Goals

* **No committed generated `reference/*.md` tree:** Rejected in favor of Path A (`.srx/reference-facts.yaml` rendered directly by `*-site`) to avoid `REUSE.toml` churn and STE-100 false positives on raw signatures.
* **No nested `learn/cookbooks/` subfolder:** Rejected in favor of flat 2-level `learn/troubleshooting.md` and `learn/cookbook-<task>.md` files to reuse existing `srx-docgen` and `verify_corpus_propagation` logic without a recursive traversal rewrite.
* **No execution of slow or optional tools in default CI:** Do not run `$SN_BIN`, `cvc5`, or SBC hardware commands during `pre-commit` or offline cookbook validation.
* **No JavaScript search or `rustdoc` bundles on Tier-1 routes:** Keep `script-src 'none'` (`0 B` JS / `0 B` WASM) on all `/reference/`, `/learn/` doc, `/docs/search/`, and `gh-pages` routes. Existing opt-in airlocked studio and arcade islands on `*.dev` stay unchanged.
* **No cross-repo Cargo dependencies:** Track A (`sharbh`) remains build-independent from Track B (`prangri` and `shulni`).
* **No `v0.1.0+` speculative documentation:** Do not document unbuilt Sharbh ADE GUI or daemon features as shipped `0.0.1` commands.

## Open Questions

* **None blocking implementation.** Minor schema details (exact YAML field ordering and diagnostic code prefix regex per repo) are specified in the Technical Plan and Detailed Implementation Plan.

## Critical User Journeys (CUJs)

### CUJ 1: Developer Diagnoses a Compiler or Tooling Error (`0 B` JS Lookup)
* **Given:** A developer runs `srx-sn check` or `cargo xtask docs check` and receives a diagnostic code (such as `EFF_LEAK` or `SN_NO_TRAP_VIOLATION`) and exit code `1`.
* **When:** The developer opens `https://shulni.dev/docs/search/` or `https://shulni.dev/reference/errors/#EFF_LEAK` in a browser (with JavaScript disabled) and presses `Ctrl+F` for the exact error code.
* **Then:** The browser matches the visible, uncollapsed entry immediately, showing the `FixKind`, auto-fixability (`srx-sn fix`), plain-English cause, and a direct link to the matching 4-part card in `learn/troubleshooting.md`.

### CUJ 2: Contributor Adds or Renames a CLI Flag Without Drifting Docs
* **Given:** A contributor edits a `clap` flag in `sharbh/crates/srx/src/main.rs` or a subcommand in `shulni/crates/srx-sn/src/main.rs` and forgets to update `learn/cookbook-*.md`.
* **When:** The contributor runs `cargo test` (and `cargo xtask docs check` in `pre-commit`).
* **Then:** The crate's golden test fails because live CLI introspection no longer matches `.srx/reference-facts.yaml`. After regenerating the manifest, `cargo xtask docs check` emits a deterministic `file:line [REF_BROKEN_FLAG]` error pointing to the stale flag inside the cookbook.

### CUJ 3: External User Builds Their First `0.0.1` Artifact Offline
* **Given:** An external developer clones `shulni`, `prangri`, or `sharbh` with only stable Rust `1.92.0+` installed (no `$SN_BIN`, no `cvc5`, no `srx-flow`).
* **When:** The developer follows `learn/quickstart.md` and one flat `learn/cookbook-<task>.md` guide.
* **Then:** Every `verify=cmd` command exists in `.srx/reference-facts.yaml` with `maturity: shipped`, states its prerequisite and expected success signal, and completes cleanly without hitting unshipped `v0.1.0+` stubs or undocumented environment variables.

### CUJ 4: Contributor Hits a First-Commit Hook or Signing Failure
* **Given:** A contributor on a fresh fork commits without `-s` or edits a doc with a banned filler verb or broken link.
* **When:** The contributor pastes the verbatim error line into `learn/troubleshooting.md` (or searches `/learn/troubleshooting/`).
* **Then:** A Troubleshooting Card matches the exact error string in code formatting, explains the cause in 1–2 ASD-STE100 sentences, gives numbered imperative fix steps, and provides a verify command.

## Technical Plan (Architecture)

### 1. System Data Flow

Each repository operates standalone with zero cross-repo Cargo dependencies. Owned source crates publish deterministic facts during normal `cargo test`; zero-dependency `*-xtask` validates `learn/` cookbooks offline in milliseconds; and `*-site` renders partitioned `0 B` JS / `0 B` WASM HTML pages.

```mermaid
flowchart TD
    Src["Owned Crates (srx, srx-sn, pn-shell, abi)"] --> Test["cargo test Golden Parity Gate"]
    Test --> Facts[".srx/reference-facts.yaml (Sorted, Deterministic)"]
    Deferred["DEFERRED.md and .srx/gates.yaml"] --> Xtask["Zero-Dep cargo xtask docs check"]
    Facts --> Xtask
    Learn["Flat learn/ Guides and Cookbooks"] --> Xtask
    Facts --> Site["*-site Static Generator (0 B JS)"]
    Learn --> Site
    Site --> Ref["/reference/ Hub and Subpages (max 60 KiB gz)"]
    Site --> Search["/docs/search/ Flat Ctrl+F Index (max 120 KiB gz)"]
```

### 2. Canonical Fact Manifest (`.srx/reference-facts.yaml`)

One versioned YAML schema serves all three repositories (zero Rust or C AST regex scraping inside `*-xtask`):

```yaml
schema: 1
repo: shulni          # sharbh | prangri | shulni
version: "0.0.1"
binaries:
  - name: srx-sn
    maturity: shipped # shipped | scaffold | deferred
    subcommands:
      - name: check
        path: "srx-sn check"
        anchor: "srx-sn-check"
        maturity: shipped
        summary: "Type-check and effect-check one .sn source file."
        flags:
          - name: "--json"
            value_kind: none # none | string | enum
            values: []
            maturity: shipped
        exit_codes:
          - code: 0
            meaning: "Checks passed."
          - code: 1
            meaning: "Compile or verification error."
diagnostics:
  - code: EFF_LEAK
    anchor: "EFF_LEAK"
    maturity: shipped
    category: effect
    fix_kind: capability_change
    auto_fixable: false
    summary: "Function invokes an effect absent from its declared row."
    troubleshooting_anchor: "/learn/troubleshooting/#EFF_LEAK"
env_vars:
  - name: SRX_SN_BIN
    anchor: "SRX_SN_BIN"
    maturity: shipped
    summary: "Path to pinned srx-sn binary for optional Wave 2/3 parity."
crates:
  - name: srx-sn
    workspace_member: true
    maturity: shipped
    summary: "Zero-dependency Stage 1 bootstrap compiler."
```

* **Determinism rules:** Sort every list lexicographically by primary key (`name`, `code`, or `path`). Scrub host-dependent defaults (such as `$HOME` or absolute paths) during introspection.
* **Per-repo emitters (all verified inside existing `cargo test`):**
  * **`shulni`:** Consolidate `srx-sn`'s 20 imperative subcommands and scattered diagnostic string literals into `pub const SUBCOMMANDS` and `pub const DIAG_CODES` inside `crates/srx-sn/` (extending `crates/srx-sn/src/guide.rs`). Keep `std` only. Unit tests compare live runtime tables and `guide::render_stdlib_index()` against `.srx/reference-facts.yaml`.
  * **`prangri`:** Add a `pub const CLI_COMMANDS` and `GATE_DESCRIPTORS` table inside `crates/pn-shell/` (covering `srx-gui` and `srx-sbc`), reconcile `SRX_CORE_BACKEND` vs `SRX_GUI_BACKEND`, and reference the existing `.srx/abi-golden.yaml` (`crates/pn-xtask/src/abi.rs`) for all 20 Wave 2/3 C11 headers.
  * **`sharbh`:** Introspect `Cli::command()` via `clap::CommandFactory` (already imported in `crates/srx/src/main.rs`), `STE_RULE_CATALOG` (`crates/srx-lint/src/lib.rs`), and `CMD_*` / `EDITOR_EXIT_*` constants (`crates/srx-proto/src/daemon_rpc.rs`) inside a `cargo test` golden parity test.
* **Shipped-only negative gate:** Cross-check `maturity: shipped` items against `DEFERRED.md` and `.srx/gates.yaml`. Reject builds where a `deferred` feature is tagged `shipped`. Record extracted counts (`cli_commands`, `diagnostics`, `env_vars`, `crates`, `verified_citations`) in each site's `build-manifest.json` and fail closed on zero extracted items.

### 3. Metadata-Verified Flat `learn/` Cookbooks and Troubleshooting

All new guides stay flat at depth 2 inside `learn/` (`learn/troubleshooting.md`, `learn/cookbook-<task>.md`) to match existing `srx-docgen::is_header_required` (`parts.len() == 2`) and `verify_corpus_propagation` scans with zero recursive traversal rewrite.

#### A. Required YAML Frontmatter (`learn/troubleshooting.md`, `learn/cookbook-*.md`)

```yaml
---
diataxis: howto        # tutorial | howto
scope: shipped_001
paths:
  - "crates/srx-sn/probes/blood/main.sn"
symbols:
  - "srx-sn"
diagnostics:
  - "EFF_LEAK"
---
```

* `paths`: Verified as regular non-symlink files or directories confined to the canonical repository root (using `O_NOFOLLOW` and capped UTF-8 reads).
* `symbols` and `diagnostics`: Exact lookups against `.srx/reference-facts.yaml`.

#### B. Tagged Code-Fence Contract (Zero False Positives / Zero False Negatives)

Every fenced shell block (`sh`, `bash`, `console`) inside `learn/troubleshooting.md` and `learn/cookbook-*.md` must declare one explicit tag:

* ```` ```sh verify=cmd ````: Zero-dependency lexer parses each command line into `(binary, subcommand..., flags...)` and checks existence, flag arity, enum values, and `maturity: shipped` against `.srx/reference-facts.yaml`. Optional external prerequisites add `requires=sn-bin`, `requires=c11`, or `requires=cvc5`.
* ```` ```sh verify=external ```` or ```` ```sh verify=output ````: Reserved for external tools (`git`, `rustup`, `gzip`) or terminal output transcripts. Rejected if any command line invokes a Trika binary (`srx`, `srxd`, `srx-sn`, `srx-gui`, `srx-sbc`, or `cargo xtask`).
* Bare untagged ```` ```sh ```` blocks inside `learn/troubleshooting.md` and `learn/cookbook-*.md` fail `cargo xtask docs check`.

#### C. Inline Diagnostic Token Gate and Error Format

Any inline code span matching a repository diagnostic prefix (`SN-E[0-9]+`, `STE-[0-9]+`, `EFF_LEAK`, `SN_IR_[0-9]+`, `SN_INV_[0-9]+`, `C11_NO_CRYPTO`, `SN_NO_TRAP_VIOLATION`) must exist in `.srx/reference-facts.yaml`. Validator failures emit deterministic triage diagnostics:

```text
learn/cookbook-wrap.md:42 [REF_BROKEN_FLAG] unknown flag '--legacy' for 'srx wrap'. Run 'cargo xtask docs check' after updating the cookbook or regenerating '.srx/reference-facts.yaml'.
```

Error codes: `REF_MISSING_META`, `REF_UNTAGGED_FENCE`, `REF_EXTERNAL_HAS_TRIKA_CMD`, `REF_BROKEN_CMD`, `REF_BROKEN_FLAG`, `REF_DEFERRED_ITEM`, `REF_BROKEN_PATH`, `REF_BROKEN_SYMBOL`, `REF_BROKEN_DIAG`.

#### D. ASD-STE100 Issue 9 Dual-Zone Rules & Troubleshooting Card Schema

* Register common developer nouns (`Troubleshooting`, `Quickstart`, `Cookbook`, `Subcommand`, `Exit code`, `Lockfile`, `Toolchain`, `Worktree`, `Symlink`, `Reproducer`, `ABI header`, `Diagnostic code`) in `.srx/ste-glossary.toml` across all three repos.
* Exempt verbatim terminal error strings, flags, env vars, and code blocks from STE-100 word/grammar checks.
* Require every entry in `learn/troubleshooting.md` to use the 4-part Troubleshooting Card schema:
  1. **Exact Error / Symptom** (verbatim code block + exit code + stable `#<CODE>` anchor)
  2. **Cause** (1–2 active-voice sentences, `<= 25` words each)
  3. **Fix** (numbered imperative steps, `<= 20` words each)
  4. **Verify** (tagged `verify=cmd` or `verify=external` command + expected success output)

### 4. Static Portal Architecture (`0 B` JS / `0 B` WASM)

#### A. Symmetric URL Map (`Website` and `GhPages`)

| Canonical Route | Source | Notes |
| :--- | :--- | :--- |
| `/reference/` | `.srx/reference-facts.yaml` | Hub summarizing shipped `0.0.1` CLI, errors, crates, env vars, and repo-specific sections. Preserves `shulni.dev/reference/` live widgets and `/spec/*` downloads. |
| `/reference/cli/` | `.srx/reference-facts.yaml` | Partitioned by binary/command group if a single page exceeds `60 KiB` gzip (e.g., `sharbh` uses `/reference/cli/<group>/`). |
| `/reference/errors/` | `.srx/reference-facts.yaml` | Flat, uncollapsed diagnostic/error table with `#<CODE>` anchors, `FixKind`, auto-fix flag, and links to `/learn/troubleshooting/#<CODE>`. |
| `/reference/crates/` | `.srx/reference-facts.yaml` | Live workspace and excluded crate inventory. `prangri.dev` adds 301 redirect from legacy `/crates/` (or renders canonical link). |
| `/reference/abi/` | `.srx/abi-golden.yaml` | `prangri` and `shulni` C11 ABI headers, `SRX_ABI_VERSION`, `_Static_assert` counts, and exports. |
| `/docs/search/` | Facts + `learn/` + docs index | Single-page, fully expanded `Ctrl+F` Master Symbol Index (`<= 120 KiB` gzip). No `display: none` or closed `<details>` hiding searchable rows. Cross-links sibling Trika `/docs/search/` pages at top. |
| `/learn/troubleshooting/` | `learn/troubleshooting.md` | 4-part Troubleshooting Cards with stable `#<CODE>` anchors. |
| `/learn/cookbook-<task>/` | `learn/cookbook-<task>.md` | Flat task cookbooks; avoids collision with Shulni's flat `/learn/{effects,arena,secrets,cas,ffi,pqc,studio,forge,crucible,anvil}/` routes. |

#### B. Budget, Security, and Verifier Guardrails

* **Gzip caps:** Keep every generated `/reference/*` page `<= 60 KiB` gzip (soft warn threshold across all 3 verifiers; hard cap `150 KiB`). Cap `/docs/search/` at `<= 120 KiB` gzip.
* **CSS budget:** Reuse existing `tokens.css` and `nx.css` table, pill, and card classes (`0 B` added to global `site.css`, well under `32 KiB` gzip hard cap).
* **`llms-full.txt` & total size caps:** Exclude bulk `.srx/reference-facts.yaml` tables from `llms-full.txt` (link `/reference/` and `/spec/*.yaml` from `llms.txt` instead) to stay below `sn-site`'s `512 KiB` `LLMS_FULL_MAX_BYTES` cap. Scope `sn-site` doc sidebars to the active section to eliminate `O(N^2)` HTML growth against `pn-site`'s `12 MiB` and `sn-site`/`srx-site`'s `25 MiB` `gh-pages` caps.
* **HTML safety & escaping:** Escape `<`, `>`, `&`, and `|`, reject control/BiDi characters, and wrap all generated reference and cookbook HTML bodies in `<!--email_off-->...<!--/email_off-->` so `@no_trap`, `@fn:0`, and `Signed-off-by:` pass `pn-site` and `sn-site` email-obfuscation guards.
* **Sharbh jargon & `SRX` consumer guard:** Add `/reference/` to `is_raw_corpus_page` (or scope technical identifiers inside `<code>` spans) in `crates/srx-site/src/verify.rs` so uppercase `SRX_*` env vars and CLI tokens pass verification.
* **CSP invariant:** All `/reference/*`, `/docs/search/`, `/learn/troubleshooting/`, `/learn/cookbook-*`, and `gh-pages` routes strictly enforce `script-src 'none'` (`0 B` JS / `0 B` WASM). Existing opt-in airlocked studio and arcade islands on `*.dev` remain untouched.
* **Shared `pre-commit` trigger:** Add `.srx/reference-facts.yaml` to `plan.docs` triggers inside `select_pre_commit_checks()` across `pn-xtask` and `sn-xtask` (`srx-xtask` runs `srx-docgen check`). Leave `.rs -> .srx/reference-facts.yaml` drift checking to `cargo test` in CI so `pre-commit` stays fast.

### 5. Cross-Repo Conformance Without Coupling

Keep `srx-xtask`/`srx-docgen`, `pn-xtask`, and `sn-xtask` as independent zero-dependency crates. Enforce identical frontmatter, fence-tag, and error-code rules via a mirrored declarative conformance fixture suite (sample Markdown + sample `reference-facts.yaml` + expected `REF_*` diagnostic output) tested in all three repositories.

## Alternatives Considered

### Alternative A: Checked-In Flat `reference/*.md` Files (Path B)

* **Pros:** Readable directly on GitHub without visiting `sharbh.dev`, `prangri.dev`, or `shulni.dev`.
* **Cons:** Requires adding `"reference/**"` to all three `REUSE.toml` files (bare `**` forbidden), updating `HEADER_DIRS`/`DOC_DIRS` and `is_raw_corpus_page`, risks ASD-STE100 false positives on raw C11/CLI signatures, and duplicates `.srx/reference-facts.yaml` inside Git.
* **Reason for Rejection:** Rejected by author: Path A (`.srx/reference-facts.yaml` rendered directly into `*-site` `/reference/` routes, with compact summaries inside existing `<!-- srx:sync:* -->` blocks) avoids committed generated Markdown drift, `REUSE.toml` churn, and STE-100 noise on raw signatures.

### Alternative B: Nested `learn/cookbooks/<task>.md` Subfolder

* **Pros:** Groups task cookbooks under a dedicated folder on GitHub and produces `/learn/cookbooks/<task>/` URLs.
* **Cons:** Breaks depth-2 assumptions in `sharbh/crates/srx-docgen/src/check.rs::is_header_required` (`parts.len() == 2`), `pn-site/src/core/verify.rs::verify_corpus_propagation`, and `sn-site/src/verify.rs::verify_corpus_propagation`, requiring a recursive traversal rewrite across all three repositories.
* **Reason for Rejection:** Rejected by author: Flat `learn/troubleshooting.md` and `learn/cookbook-<task>.md` files reuse existing 2-level rules with zero traversal rewrite while still avoiding collisions with Shulni's flat lab slugs.

### Alternative C: Zero-Dependency Rust Source Regex Scraping in `*-xtask`

* **Pros:** Avoids adding golden manifest tests inside workspace crates.
* **Cons:** Fails silently on `clap` derive macros, `#[command(flatten)]`, `#[cfg]` gates, imperative `match` parsers, and multi-line C11 declarations.
* **Reason for Rejection:** Rejected during Goldfish review: Split-phase `.srx/reference-facts.yaml` introspection inside `cargo test` gives exact semantic fidelity with zero regex fragility and keeps `pre-commit` fast.

### Alternative D: Compiling Workspace Binaries Inside `pre-commit`

* **Pros:** Queries live `--help` output directly during every commit without committing a golden manifest.
* **Cons:** Pulls `clap`, `cedar-policy`, bundled `rusqlite`, `ring`, `tree-sitter`, `hyper`, and `ed25519-dalek` into cold builds (30–120+ seconds), risking `CARGO_CAPTURE_TIMEOUT = 120s` and breaking Refinery worker isolation.
* **Reason for Rejection:** Rejected during Goldfish review: Reading committed `.srx/reference-facts.yaml` inside `xtask` keeps `pre-commit` under `50 ms` while `cargo test` enforces live parity in CI.

### Alternative E: Executable Cookbook CI Running Every Shell Block

* **Pros:** Proves runtime output semantics for every command snippet in `learn/`.
* **Cons:** Slows PR feedback and fails on optional or hardware-dependent toolchains (`$SN_BIN`, `cvc5`, ARM SBC boards).
* **Reason for Rejection:** Rejected by author: Static verification of `verify=cmd` blocks against `.srx/reference-facts.yaml` catches stale commands, flags, enums, paths, and error codes offline in milliseconds.

### Alternative F: Standard JavaScript `rustdoc` Search Bundles on Main Portals

* **Pros:** Off-the-shelf fuzzy substring search for Rust crate APIs.
* **Cons:** Violates the `script-src 'none'` (`0 B` JS / `0 B` WASM) contract on Tier-1 documentation routes and `gh-pages`.
* **Reason for Rejection:** Rejected by author: Partitioned `/reference/` pages plus a flat, fully expanded `Ctrl+F` `/docs/search/` index deliver zero-JS lookup inside existing site budgets.

### Alternative G: Untagged Prose Backtick Scraping for Cookbook Verification

* **Pros:** Requires no fence tags or YAML frontmatter in `learn/`.
* **Cons:** Generates high false positives on user filenames/env vars and false negatives on stale flags inside untagged shell blocks.
* **Reason for Rejection:** Rejected during Goldfish review: Explicit `verify:` frontmatter and `verify=cmd` / `verify=external` / `verify=output` tags eliminate both false positives and false negatives.

### Alternative H: Unfiltered Reference Table Dumps in `llms-full.txt`

* **Pros:** Places every CLI flag and error code inline inside a single text file for LLMs.
* **Cons:** Breaches `sn-site`'s `LLMS_FULL_MAX_BYTES = 512 KiB` hard cap and degrades context efficiency for 7B–14B local models.
* **Reason for Rejection:** Rejected during Goldfish review: Keep `llms-full.txt` focused on authored architecture/guides and link `/reference/` and `/spec/*.yaml` from `llms.txt`.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security & Privacy:** All `learn/` path validations must use `O_NOFOLLOW`, regular-file checks, canonical repo-root confinement, and bounded UTF-8 reads (`read_regular_utf8_capped`). All generated `/reference/` and `/docs/search/` HTML must escape `<`, `>`, `&`, and `|`, reject control/BiDi characters, wrap body content in `<!--email_off-->...<!--/email_off-->`, and preserve `script-src 'none'` (`0 B` JS / `0 B` WASM).
* **Performance & Budgets:** Offline `cargo xtask docs check` completes in `< 50 ms` on `.srx/reference-facts.yaml` and `learn/` without compiling workspace binaries. Every `/reference/*` HTML page stays `<= 60 KiB` gzip (hard fail `150 KiB`). `/docs/search/` stays `<= 120 KiB` gzip. Global `site.css` adds `0 B` (reuses `tokens.css`/`nx.css`; hard cap `32 KiB` gzip). `llms-full.txt` stays `<= 512 KiB` (`sn-site`), and `gh-pages` stays within `12 MiB` (`pn-site`) and `25 MiB` (`sn-site`, `srx-site`).
* **Rollout & Rollback:** Execute independently leaf-first (`shulni` → `prangri` → `sharbh`) in 4 small phases (guardrails → facts/reference → `learn/` cookbooks → portal links). Every phase is independently revertible via a single `git revert`. Outbound cross-portal links from `sharbh.dev` land only after target routes deploy on `shulni.dev` and `prangri.dev`.

### Additional Resources

* [onboarding.md](./onboarding.md) — Phase 1A contributor onboarding, `agents_core.rs`, and `/learn/` hubs.
* `prangri/.srx/abi-golden.yaml` and `prangri/crates/pn-xtask/src/abi.rs` — existing golden manifest pattern reused here.
* `shulni/crates/srx-sn/src/guide.rs` — existing compiler-owned reference exporter extended here.

### Future Improvements

* **Selective Tier-2 cookbook smoke suite:** Execute pure-Rust `verify=cmd` blocks tagged `smoke=offline` inside a nightly or opt-in CI job once `sharbh` Checkpoints `0A`–`0C` ship.
* **Interactive cross-Trika WASM search island:** Optional opt-in fuzzy search island (outside Tier-1 routes and `gh-pages`) if total symbol count exceeds comfortable `Ctrl+F` scrolling past `v0.4.0`.
* **Auto-generated `reference/*.md` export on demand:** Optional `cargo xtask docs export-ref` command for offline tarball releases without committing generated Markdown into Git.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Roll out independently leaf-first (**Phase 1: `shulni`** → **Phase 2: `prangri`** → **Phase 3: `sharbh`** → **Phase 4: Cross-Portal Links**). Each batch passes all repo checks before the next starts and reverts cleanly with one `git revert`.

### Target Files to Create/Modify

#### Batch 1 — `shulni` (`SharbhDev/shulni`)

1. **`crates/srx-sn/src/guide.rs`** (Modify)
   * **Type / Scope:** Compiler-owned reference registry (`std` only, zero external deps).
   * **Proposed Changes:** Add `pub const SUBCOMMANDS` (20 live subcommands, flags, arities, exit codes `0..=3`, `maturity: shipped`) and `pub const DIAG_CODES` (consolidating all `Diagnostic.code` literals from `frontend.rs`, `ir.rs`, `c11.rs`, `wasm.rs`, `cas.rs`, `pkg.rs`, `mono.rs` with `FixKind`, `auto_fixable`, and plain-English summary). Add `render_reference_facts_yaml() -> String` returning deterministic, sorted `schema: 1` YAML.
2. **`crates/srx-sn/src/{frontend,ir,c11,wasm,cas,pkg}.rs`** (Modify)
   * **Type / Scope:** Compiler diagnostic emitters.
   * **Proposed Changes:** Replace scattered raw diagnostic string literals with constants exported from `guide::DIAG_CODES` (zero runtime behavior change; eliminates silent code drift).
3. **`.srx/reference-facts.yaml`** (Create)
   * **Type / Scope:** Canonical fact manifest (`schema: 1`, `repo: shulni`, `version: "0.0.1"`).
   * **Proposed Changes:** Committed output of `guide::render_reference_facts_yaml()`, covering `srx-sn`, `sn-verify`, `sn-lsp`, `sn-xtask`, all `DIAG_CODES`, env vars (`SRX_SN_CC`, `SRX_SN_BIN`, etc.), and workspace crates.
4. **`crates/srx-sn/tests/reference_facts.rs`** (Create)
   * **Type / Scope:** Golden parity unit/integration test.
   * **Proposed Changes:** Assert `render_reference_facts_yaml() == include_str!("../../../.srx/reference-facts.yaml")`, assert every `DIAG_CODES` entry has a non-empty summary and valid anchor, and fail on zero extracted entries.
5. **`.srx/ste-glossary.toml`** (Create/Modify)
   * **Type / Scope:** ASD-STE100 Technical Name (`TN`) registry.
   * **Proposed Changes:** Register `Troubleshooting`, `Quickstart`, `Cookbook`, `Subcommand`, `Exit code`, `Lockfile`, `Toolchain`, `Worktree`, `Symlink`, `Reproducer`, `ABI header`, and `Diagnostic code`.
6. **`crates/sn-xtask/src/refcheck.rs`** (Create) & **`crates/sn-xtask/src/lib.rs`** (Modify)
   * **Type / Scope:** Zero-dependency offline cookbook and manifest validator.
   * **Proposed Changes:** Parse `.srx/reference-facts.yaml`, validate `verify:` YAML frontmatter on `learn/troubleshooting.md` and `learn/cookbook-*.md`, lex `verify=cmd` shell blocks against CLI grammar, reject Trika binaries inside `verify=external`/`verify=output`, reject bare untagged `sh` blocks, validate inline diagnostic prefixes, enforce `DEFERRED.md` negative gate, check `paths` with `O_NOFOLLOW` + canonical root confinement + capped UTF-8 read, and emit `file:line [REF_BROKEN_<KIND>]` diagnostics.
7. **`crates/sn-xtask/src/docs.rs`** & **`crates/sn-xtask/src/hook.rs`** (Modify)
   * **Type / Scope:** Hook and docs-check integration.
   * **Proposed Changes:** Invoke `refcheck::check(repo_root)` inside `docs::check`, exempt verbatim code spans from STE-100 prose lint, and add `.srx/reference-facts.yaml` to `plan.docs` triggers inside `select_pre_commit_checks()`.
8. **`crates/sn-xtask/tests/fixtures/refcheck/`** (Create)
   * **Type / Scope:** Declarative conformance fixture suite (mirrored verbatim across all 3 repos).
   * **Proposed Changes:** Add sample `facts.yaml`, valid cookbook/troubleshooting MD, and negative fixtures for every `REF_*` error code (`REF_MISSING_META`, `REF_UNTAGGED_FENCE`, `REF_EXTERNAL_HAS_TRIKA_CMD`, `REF_BROKEN_CMD`, `REF_BROKEN_FLAG`, `REF_DEFERRED_ITEM`, `REF_BROKEN_PATH`, `REF_BROKEN_SYMBOL`, `REF_BROKEN_DIAG`).
9. **`learn/troubleshooting.md`**, **`learn/cookbook-check.md`**, **`learn/cookbook-c11.md`** (Create) & **`learn/README.md`**, **`learn/quickstart.md`** (Modify)
   * **Type / Scope:** Flat Diátaxis user documentation (`scope: shipped_001`).
   * **Proposed Changes:** Author 4-part Troubleshooting Cards keyed by real `DIAG_CODES` and hook errors (`commit-msg`, `docs check`), plus step-by-step cookbooks for checking a `.sn` module and emitting strict ISO C11, all with `verify:` frontmatter and tagged shell blocks. Link them from `learn/README.md` and `learn/quickstart.md`.
10. **`crates/sn-site/src/waves.rs`** (Modify)
    * **Type / Scope:** Drift fix.
    * **Proposed Changes:** Update line 307 comment from "4 real negative-invariant fixtures" to "5 real negative-invariant fixtures".
11. **`crates/sn-site/src/{ingest.rs,routes.rs,verify.rs}`** (Modify)
    * **Type / Scope:** Static portal routes (`0 B` JS / `0 B` WASM, both `website` and `gh-pages`).
    * **Proposed Changes:** Ingest `.srx/reference-facts.yaml`; preserve `/reference/` hub widgets and `/spec/*` downloads while adding partitioned `/reference/cli/`, `/reference/errors/`, `/reference/crates/` pages (`<= 60 KiB` gzip each, `<!--email_off-->` wrapped); add single-page flat `Ctrl+F` `/docs/search/` index (`<= 120 KiB` gzip, zero `display: none` or closed `<details>`); scope doc sidebar to the active section; exclude bulk reference tables from `llms-full.txt` (keep `<= 512 KiB`) and link them from `llms.txt`; emit `extracted_counts` in `build-manifest.json`; and add `learn/troubleshooting.md` + `learn/cookbook-*.md` routes without colliding with `/learn/{effects,arena,...}` lab slugs.

#### Batch 2 — `prangri` (`SharbhDev/prangri`)

12. **`crates/pn-shell/src/ref_catalog.rs`** (Create) & **`crates/pn-shell/src/lib.rs`** (Modify)
    * **Type / Scope:** Owned CLI, env-var, and gate catalog (`#![forbid(unsafe_code)]`, zero deps).
    * **Proposed Changes:** Declare `pub const CLI_COMMANDS` (covering `srx-gui` and `srx-sbc`), `pub const ENV_VARS` (resolving `SRX_CORE_BACKEND` vs `SRX_GUI_BACKEND` canonically), and `render_reference_facts_yaml()` merging the 22 live gate descriptors from `crates/pn-shell/src/gates.rs`.
13. **`.srx/reference-facts.yaml`** (Create) & **`crates/pn-shell/tests/reference_facts.rs`** (Create)
    * **Type / Scope:** Canonical fact manifest + golden parity test.
    * **Proposed Changes:** Commit sorted `schema: 1` YAML and verify parity in `cargo test`. Cross-reference `.srx/abi-golden.yaml` for all 20 Wave 2/3 C11 headers.
14. **`.srx/ste-glossary.toml`** (Create/Modify)
    * **Type / Scope:** ASD-STE100 Technical Name (`TN`) registry (matching Batch 1 terms).
15. **`crates/pn-xtask/src/refcheck.rs`** (Create), **`crates/pn-xtask/src/{lib.rs,docs.rs,hook.rs}`** (Modify), **`crates/pn-xtask/tests/fixtures/refcheck/`** (Create)
    * **Type / Scope:** Zero-dependency offline validator + mirrored conformance fixtures.
    * **Proposed Changes:** Mirror Batch 1 `refcheck` rules and declarative conformance fixtures; trigger `plan.docs` when `.srx/reference-facts.yaml` is staged.
16. **`learn/troubleshooting.md`**, **`learn/cookbook-gates.md`**, **`learn/cookbook-abi.md`** (Create) & **`README.md`**, **`learn/README.md`**, **`learn/quickstart.md`** (Modify)
    * **Type / Scope:** Flat Diátaxis docs + live drift fix.
    * **Proposed Changes:** Fix `SRX_CORE_BACKEND` vs `SRX_GUI_BACKEND` mismatch between `README.md` and `learn/quickstart.md`. Author 4-part Troubleshooting Cards (ABI drift, `REUSE.toml`, DCO hook, optional `$SN_BIN`), gate inspection cookbook, and Wave 2/3 C11 ABI cookbook.
17. **`crates/pn-site/src/prangri/{ingest.rs,routes.rs}`** & **`crates/pn-site/src/core/verify.rs`** (Modify)
    * **Type / Scope:** Static portal routes (`0 B` JS / `0 B` WASM, both `website` and `gh-pages`).
    * **Proposed Changes:** Add `/reference/`, `/reference/cli/`, `/reference/errors/`, `/reference/crates/`, `/reference/abi/` (from `.srx/abi-golden.yaml`), and upgrade `/docs/search/` into a flat `Ctrl+F` Master Symbol Index (`<= 120 KiB` gzip). Add `301` redirects in `_redirects` (or canonical `<link>` on `gh-pages`) from legacy `/crates/` and `/glossary/` where consolidated. Wrap generated body HTML in `<!--email_off-->`, enforce `<= 60 KiB` gzip per `/reference/*` page, keep `gh-pages` under `12 MiB`, exclude bulk tables from `llms-full.txt` (add `LLMS_FULL_MAX_BYTES = 512 KiB`), and expose `learn/troubleshooting.md` + `learn/cookbook-*.md` at `/learn/troubleshooting/` and `/learn/cookbook-<task>/`.

#### Batch 3 — `sharbh` (`SharbhDev/sharbh`)

18. **`crates/srx/src/ref_export.rs`** (Create) & **`crates/srx/src/main.rs`** (Modify)
    * **Type / Scope:** Live `clap::CommandFactory` fact exporter.
    * **Proposed Changes:** Introspect `Cli::command()` (all 6 flattened groups: `Core`, `Orch`, `Platform`, `Ops`, `Agent`, `Host`), scrub host-dependent defaults, assign `maturity: shipped | scaffold | deferred` cross-checked against `DEFERRED.md` and `design/roadmap.md`, merge `STE_RULE_CATALOG` (`crates/srx-lint/src/lib.rs`) and `CMD_*`/`EDITOR_EXIT_*` (`crates/srx-proto/src/daemon_rpc.rs`), and emit deterministic `.srx/reference-facts.yaml`.
19. **`.srx/reference-facts.yaml`** (Create) & **`crates/srx/tests/reference_facts.rs`** (Create)
    * **Type / Scope:** Canonical fact manifest + golden parity test.
    * **Proposed Changes:** Commit sorted `schema: 1` YAML and verify `Cli::command()` + `srx-lint` + `srx-proto` parity during `cargo test`.
20. **`.srx/ste-glossary.toml`** (Create/Modify)
    * **Type / Scope:** ASD-STE100 Technical Name (`TN`) registry (matching Batches 1–2).
21. **`crates/srx-docgen/src/refcheck.rs`** (Create), **`crates/srx-docgen/src/{lib.rs,check.rs}`** (Modify), **`crates/srx-docgen/tests/fixtures/refcheck/`** (Create)
    * **Type / Scope:** Zero-dependency offline validator + mirrored conformance fixtures.
    * **Proposed Changes:** Mirror Batches 1–2 `refcheck` rules and declarative conformance fixtures; exempt verbatim code spans from STE-100 prose lint; run inside `cargo xtask docs check`.
22. **`learn/troubleshooting.md`**, **`learn/cookbook-scan.md`**, **`learn/cookbook-wrap.md`** (Create) & **`README.md`**, **`learn/README.md`**, **`learn/quickstart.md`** (Modify)
    * **Type / Scope:** Flat Diátaxis docs + live drift fix.
    * **Proposed Changes:** Reclassify live `0.0.1` `srx` subcommands (`scan`, `init`, `wrap`, `demo`, `doctor`, `audit roi`) accurately in `README.md` instead of labeling them planned `v0.1.0`. Author 4-part Troubleshooting Cards (hook/DCO, `docs check`, `SRX_NO_PREBUILT=1`, macOS `BestEffort` confinement) and cookbooks for `srx scan`/`init` and tighten-only `.srx/policy.cedar` with `srx wrap`.
23. **`crates/srx-site/src/{ingest.rs,learn.rs,routes.rs,verify.rs}`** (Modify)
    * **Type / Scope:** Static portal routes (`0 B` JS / `0 B` WASM, both `website` and `gh-pages`).
    * **Proposed Changes:** Switch `load_learn_handbooks` from hardcoded 4 slugs to flat directory-driven loading (excluding `README.md`), emit `/learn/*` and `/reference/*` symmetrically on **both** `SiteTarget::Website` and `SiteTarget::GhPages`, partition `/reference/cli/<group>/` so every page stays `<= 60 KiB` gzip, add flat `Ctrl+F` `/docs/search/` (`<= 120 KiB` gzip), wrap generated bodies in `<!--email_off-->`, add `/reference/` to `is_raw_corpus_page` (or scope `<code>` identifiers against standalone uppercase `SRX` guard), exclude bulk reference tables from `llms-full.txt` (add `LLMS_FULL_MAX_BYTES = 512 KiB`), and add `/reference/` + `/docs/search/` to `llms.txt` and `build-manifest.json`.

#### Batch 4 — Cross-Portal Links & Index Updates

24. **`design/reference.md`** (Create) & **`design/README.md`** (Modify in `sharbh`)
    * **Type / Scope:** Design canon registration.
    * **Proposed Changes:** Publish this approved design document at `design/reference.md` and register it in `design/README.md`.
25. **Cross-portal link pass (`sn-site`, `pn-site`, `srx-site` `routes.rs`)** (Modify after Batches 1–3 deploy)
    * **Type / Scope:** Cross-Trika `/docs/search/` top-bar links.
    * **Proposed Changes:** Link sibling Trika `/docs/search/` and `/reference/` URLs only after target pages return HTTP `200` on `shulni.dev`, `prangri.dev`, and `sharbh.dev`.

### Verification Plan

Run inside each repo's dedicated worktree (`~/Knowledge/worktrees/<repo>-<slug>`):

* **Compilation / Format / Lint:**
  * `cargo fmt --all -- --check` (plus `--manifest-path` for excluded `*-xtask` and `*-site` crates)
  * `cargo clippy --workspace --all-targets -- -D warnings` (plus `*-xtask` and `*-site`)
* **Unit & Golden Parity Tests:**
  * `shulni`: `cargo test -p srx-sn --test reference_facts` and `cargo test --manifest-path crates/sn-xtask/Cargo.toml`
  * `prangri`: `cargo test -p pn-shell --test reference_facts` and `cargo test --manifest-path crates/pn-xtask/Cargo.toml`
  * `sharbh`: `cargo test -p srx --test reference_facts` and `cargo test --manifest-path crates/srx-docgen/Cargo.toml`
  * Mirrored conformance suite must pass all 9 negative `REF_*` error fixtures plus valid cookbook/troubleshooting fixtures in all 3 repos.
* **Offline Verification & Site Budgets:**
  * `cargo xtask docs check` (must complete `< 50 ms` on manifest/cookbook checks with zero workspace rebuilds)
  * `cargo xtask site check` (both `website` and `gh-pages`: `0 B` JS / `0 B` WASM on `/reference/*`, `/docs/search/`, `/learn/troubleshooting/`, `/learn/cookbook-*`; every `/reference/*` page `<= 60 KiB` gzip; `/docs/search/` `<= 120 KiB` gzip; `site.css <= 32 KiB` gzip; `llms-full.txt <= 512 KiB`; `broken_links=0`; `Duplicate <title>` count `0`; `<!--email_off-->` clean).
* **Manual Check:** Open generated `/docs/search/` with JS disabled in a browser, confirm `Ctrl+F` matches `EFF_LEAK` (`shulni`), `SRX_CORE_BACKEND` (`prangri`), and `srx wrap` (`sharbh`) directly without expanding any panel.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (Proc. IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults and least-privilege constraints ground `O_NOFOLLOW` path confinement, `script-src 'none'` documentation routes, and fail-closed `REF_*` checks. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds tighten-only `.srx/policy.cedar` verification cookbooks (`learn/cookbook-wrap.md`). |
| Jimenez et al., *SWE-bench: Can Language Models Resolve Real-World GitHub Issues?* (ICLR 2024), [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | Repository-level engineering accuracy motivates machine-checked `.srx/reference-facts.yaml` manifests and bounded `llms-full.txt` context budgets. |
| Li et al., *Reward Hacking in Coding Agents* (2025), [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Motivates separating fast zero-dep `pre-commit` static citation checks from mandatory server-side golden parity tests in `cargo test`. |

--------------------------------------------------------------------------------

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
