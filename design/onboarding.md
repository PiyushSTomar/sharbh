# Trika Open-Source Developer Onboarding (`sharbh`, `prangri`, `shulni`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-26
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **References:** [Master Architecture](./architecture.md) | [Tier-2 Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Web Platform Design](./portal.md) | [Roadmap](./roadmap.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design defines a standalone-cloneable open-source onboarding system across the three Trika repositories: **Sharbh** (`sharbh`), **Prangri** (`prangri`), and **Shulni** (`shulni`). It covers repository `learn/` guides, root `README.md` entrypoints, `CONTRIBUTING.md`, `.agents/doors/` command templates, zero-dependency `cargo xtask` automation, static websites (`srx-site`, `pn-site`, `sn-site`), and Tier-2 Flagship Arcade links (`*-flagship`).

Every repository serves three audiences from minute zero without forcing them through one serial funnel:

1. **Tool adopters** who want to run a local smoke check in under 5 minutes.
2. **External open-source contributors** who want to build, test, and open a DCO pull request from a standard GitHub fork.
3. **AI-assisted developers** who work through `.agents/doors/` templates inside supported agent runtimes.

Delivery splits into three ordered milestones:

* **Phase 1A (Unblock External Contributors):** Remove maintainer hardcoding, fix standalone `prangri` pre-commit hooks, align `learn/`, `README.md`, `CONTRIBUTING.md`, `/start`, and `/learn/` website hubs across all three repositories.
* **Phase 1B (Front-Door and Local Exercises):** Add the read-only `/onboard` door, the zero-dependency `cargo xtask learn` sandboxed kata runner, CI starter-fail/solution-pass checks, and static `/learn/` kata catalog pages.
* **Phase 2 (Tier-2 Flagship Arcade Integration):** Wire `README.md`, `learn/`, and website `/learn/` hubs directly to the existing `*-flagship` WebGL2 PBR games ([design/flagship.md](./flagship.md)) while Stage-8 `*-arcade` stays frozen.

### Key Terms

| Term | Plain-English Definition |
| :--- | :--- |
| **Trika** | The three linked repositories: `sharbh` (pure-Rust agent environment), `prangri` (GUI toolkit), and `shulni` (systems language). |
| **DCO (`Signed-off-by:`)** | Developer Certificate of Origin trailer in Git commit messages that confirms contribution rights under `Apache-2.0` without a CLA. |
| **Front-Door** | A canonical prompt template under `.agents/doors/*.md` (such as `/start` or `/onboard`) rendered across supported coding agents. |
| **Kata** | A small local coding exercise with an intentionally broken starter, a verified reference solution, and an automated check. |
| **Learn Sandbox** | A gitignored scratch directory (`.srx/learn-sandbox/<id>/`) where learners edit kata files without dirtying `git status`. |
| **Stage-8 Arcade** | Existing 18 corridor triage games in `crates/{srx,pn,sn}-arcade` (`<= 2,500` SLOC, `<= 5 KiB` GLSL, frozen in maintenance mode). |
| **Tier-2 Flagship** | Isolated clean-room WebGL2 PBR multi-genre crates (`crates/{srx,pn,sn}-flagship` and `*-flagship-sys`) specified in [design/flagship.md](./flagship.md). |
| **Active Pointer** | An HTTPS link in a parent repository that points to canonical documents in sibling standalone repositories (`SharbhDev/prangri`, `SharbhDev/shulni`). |

---

## The Problem

External developers who clone `sharbh`, `prangri`, or `shulni` today hit five concrete failures before their first commit:

1. **Maintainer identity and path lock-in:** Front-doors (`.agents/doors/{start,land}.md`), intern guides (`prangri/learn/intern.md`, `shulni/learn/intern.md`), `CONTRIBUTING.md`, and `crates/srx-flow/src/worktree.rs` hardcode `sarvex.jatasra@gmail.com`, `~/Knowledge/worktrees/*`, or mandatory SSH signing (`commit.gpgsign=true`). External fork contributors fail immediately.
2. **Broken standalone Prangri hooks:** `prangri/crates/pn-xtask/src/hook.rs` delegates `agents::check` to an external `srx-flow` binary (`flow.rs`). A standalone clone of `SharbhDev/prangri` lacks `srx-flow`, so `cargo xtask hook pre-commit` fails on every commit.
3. **Drifted and asymmetric documentation:** `sharbh/learn/` has no `README.md` or `quickstart.md`, `shulni/learn/` has no `quickstart.md`, `sharbh/CONTRIBUTING.md` lacks an ASD-STE100 metadata header, and `sharbh/learn/intern.md` still cites `MIT` instead of `Apache-2.0` plus stale ADR/crate counts and `0 B` JS claims across both sites. Root `README.md` files omit local `learn/` entrypoints.
4. **Audience collision and jargon wall:** First-screen pages mix undefined internal terms (`Trika`, `Trishula`, `Cedar`, `CAS`, `StranglerSeam`, `3-Stratum`, `Refinery`, `ASD-STE100`) and force tool adopters, bug-fix contributors, and AI-agent users through one serial governance checklist.
5. **No CI-verified local practice loop and disconnected games:** None of the three repositories ship an offline hands-on exercise runner verified against `0.0.1` crates. Existing browser games sit isolated from local repository drills, and mutating Stage-8 `*-arcade` crates would breach their hard 95%-saturated CI byte and SLOC ceilings.

This design resolves all five failures through a phased `1A -> 1B -> Phase 2` rollout that unblocks external forks first, adds a zero-dependency sandboxed kata runner second, and connects onboarding to the existing `*-flagship` WebGL2 PBR games third.

---

## Goals

### Phase 1A: Unblock External Contributors, Docs, `README.md`, and Websites

* **Fork-ready contributor flow:** External contributors pass `/start`, pre-commit hooks, and CI on standard GitHub fork branches using any valid Git identity plus a DCO `Signed-off-by:` trailer. Maintainer email (`sarvex.jatasra@gmail.com`), SSH signing, and `~/Knowledge/worktrees/` checks activate only on maintainer identity or `SRX_MAINTAINER=1`.
* **Standalone repository autonomy:** `sharbh`, `prangri`, and `shulni` each pass `cargo xtask docs check`, `cargo xtask agents check` (or `flow agents check`), `cargo xtask hook pre-commit`, and website checks offline on a standalone clone with zero cross-submodule binaries (`pn-xtask` embeds self-contained `agents render`/`check`).
* **Symmetric `learn/`, `README.md`, and `CONTRIBUTING.md`:** All three repositories ship identical `learn/` layouts (`README.md`, `quickstart.md`, `intern.md`, `developer.md`, `architect.md`, `manager.md`) with ASD-STE100 headers, plain-English glosses on first use, zero license/count drift, and HTTPS Active Pointers to sibling repos. Every root `README.md` links directly to `./learn/README.md`, `./learn/quickstart.md`, contributor-first `/start`, and the live `/learn/` portal.
* **Three-door website hubs:** `srx-site` (`sharbh.dev`), `pn-site` (`prangri.dev`), and `sn-site` (`shulni.dev`) render the minute-0 three-door split (`Run it in 5 minutes`, `Submit your first PR`, `Work with an AI agent`) on `/learn/`, ingest `learn/quickstart.md`, cross-link sibling `/learn/` portals, and keep `0 B` JS / `0 B` WASM on hubs and `gh-pages` with `site.css <= 32 KiB` gzip.
* **Automated fork verification:** CI in all three repositories runs a synthetic external-contributor test (standalone clone, standard branch, non-maintainer Git author, DCO commit, zero `srx-flow` on `PATH` for `prangri`).

### Phase 1B: `/onboard` Front-Door and Zero-Dependency `cargo xtask learn`

* **Zero external `xtask` dependencies:** `srx-xtask`, `pn-xtask`, and `sn-xtask` keep empty `[dependencies]` tables and forbid `unsafe`, `unwrap`, and `expect`.
* **Clean gitignored sandbox:** `cargo xtask learn` copies starters into gitignored `.srx/learn-sandbox/<id>/` across all three repositories so practice edits never dirty `git status` or fail `REUSE.toml` and `pre-commit` checks.
* **Fast offline leaf-crate execution:** Every kata binds strictly to fast leaf crates (`srx-proto`, `srx-policy`, `pn-core`, `pn-layout`, `sn-base`, `srx-sn`), shares `CARGO_TARGET_DIR=<repo>/target`, runs `--offline`, and completes full CI verification (`cargo xtask learn check --json`, proving every starter fails and every solution passes) in `<= 90 s` per repository.
* **Standalone `prangri` offline rule:** `pn-xtask learn` defaults to pure-Rust oracle katas and enables `.sn` katas only when `SRX_SN_BIN` is set.
* **STRIDE sandbox hardening:** Kata execution enforces `O_NOFOLLOW`, canonical path confinement under `.srx/learn-sandbox/`, `env_clear` (minimal `PATH`, `CARGO_HOME`, `RUSTUP_HOME`), `--offline`, and bounded timeouts and output caps.
* **Read-only `/onboard` door and static web catalog:** All three repositories ship a read-only `.agents/doors/onboard.md` (`<= 3,500 B`, ASD-STE100 compliant) rendered across the Core 6 agent runtimes, and each website renders `learn/katas.yaml` as a `0 B` JS / `0 B` WASM catalog on `/learn/`.

### Phase 2: Tier-2 Flagship Arcade Onboarding Integration

* **Route through `*-flagship` (WebGL2-only):** Connect `learn/`, `README.md`, and website `/learn/` hubs directly to the existing `*-flagship` / `*-flagship-sys` WebGL2 PBR games (`metro`/`vault`, `forge`/`crucible`, `skyrail`/`prism`) defined in [design/flagship.md](./flagship.md).
* **Bidirectional conversion loop:** Each flagship game exposes an `Under the Hood` drawer link back to the corresponding repository `learn/quickstart.md` and `cargo xtask learn` kata while keeping Stage-8 `*-arcade` frozen and hub plus `gh-pages` routes at `0 B` JS / `0 B` WASM.

---

## Non-Goals

* Modifying Stage-8 `*-arcade` crates (`srx-arcade`, `pn-arcade`, `sn-arcade`) or raising their CI SLOC, GLSL, or `boot.js` ceilings.
* Cloning commercial game trademarks, characters, levels, or copyrighted art, audio, or binary textures into Git.
* Adding dual WebGPU/WGSL renderers, external game engines, or JavaScript toolchains (`Bevy`, `wgpu`, `wasm-bindgen`, npm).
* Adding external Cargo crate dependencies to `srx-xtask`, `pn-xtask`, or `sn-xtask`.
* Expanding `*-flagship` beyond the Runner and Match-3 vertical slice in [design/flagship.md](./flagship.md) before Phase 1 and the `sharbh` vertical slice ship.
* Requiring SSH commit signing or `~/Knowledge/worktrees/` for external open-source pull requests.
* Weakening `0 B` JS / `0 B` WASM enforcement on hub routes or `gh-pages`.

---

## Open Questions

None. All three technical questions from Step 2 are resolved in the Technical Plan below (paired `starter/` and `solution/` directories, self-contained `agents.rs` parity via shared test vectors, and a dedicated `0 B` JS `/learn/katas/` web route).

---

## Critical User Journeys (CUJs)

### CUJ 1: External Developer Runs a 5-Minute Tool Smoke Check (Phase 1A)

* **Given:** A developer clones `sharbh`, `prangri`, or `shulni` standalone with stable Rust `1.92.0+` and zero maintainer setup or sibling submodules.
* **When:** The developer opens root `README.md`, clicks `learn/quickstart.md`, and runs the single listed offline smoke command (`cargo run -p srx -- demo --json`, `cargo run --bin srx-gui -- gates --json`, or `cargo run -p srx-sn -- --help` + smoke compile).
* **Then:** The command finishes in under 5 minutes without asking for Git worktrees, DCO configuration, SSH keys, or `$SN_BIN` cross-repo binaries.

### CUJ 2: External Fork Contributor Opens a First Verified DCO Pull Request (Phase 1A)

* **Given:** An external contributor forks `sharbh`, `prangri`, or `shulni` on GitHub, creates a normal feature branch (`feat/fix-doc`), and configures their own Git `user.name` and `user.email` with no SSH signing key and no `srx-flow` binary on `PATH`.
* **When:** The contributor runs `cargo xtask install-hooks`, edits one file, runs `cargo xtask docs check` (or targeted `cargo test`), and commits with `git commit -s`.
* **Then:** `.githooks/pre-commit` and `.githooks/commit-msg` pass cleanly without requesting `sarvex.jatasra@gmail.com`, `~/Knowledge/worktrees/`, or SSH signatures, while rejecting any commit that omits `Signed-off-by:`.

### CUJ 3: AI-Assisted Developer Uses `/onboard` and `/start` Across Any Core-6 Runtime (Phase 1A–1B)

* **Given:** A contributor opens `sharbh`, `prangri`, or `shulni` in Claude Code, Codex, Cursor, Gemini CLI, OpenCode, or Antigravity.
* **When:** The contributor invokes `/onboard` to inspect the repository map and pick a track, then invokes `/start <slug>` to begin a task.
* **Then:** `/onboard` performs read-only triage and lists concrete next commands without editing files; `/start` checks only a non-empty Git identity and portable branch/worktree rules unless maintainer mode is detected.

### CUJ 4: Learner Completes a Sandboxed Kata Offline Without Dirtying Git (Phase 1B)

* **Given:** A contributor clones any Trika repository and runs `cargo xtask learn next` offline.
* **When:** The runner materializes the active kata inside `.srx/learn-sandbox/<id>/`, shows a failing check (`red`), the learner edits the sandbox file, and reruns `cargo xtask learn check <id>`.
* **Then:** The runner compiles against the shared `target/` cache (`--offline`, cleared environment, bounded timeout), flips the kata status from `red` to `green`, leaves `git status` completely clean, and CI verifies `cargo xtask learn check --all --json` proves starter-fails and solution-passes in `<= 90 s`.

### CUJ 5: Web Visitor Moves From Flagship Game to Local Onboarding (Phase 1A–Phase 2)

* **Given:** A developer visits `sharbh.dev/learn/`, `prangri.dev/learn/`, or `shulni.dev/learn/` (or opens an airlocked Tier-2 Flagship route such as `/learn/play/metro/`).
* **When:** The visitor inspects the `0 B` JS / `0 B` WASM `/learn/` three-door hub or opens the `Under the Hood` drawer inside a `*-flagship` game.
* **Then:** The hub loads with zero JavaScript and `site.css <= 32 KiB` gzip, links directly to the matching `quickstart.md` and `cargo xtask learn` command, and `gh-pages` mirrors stay `0 B` JS / `0 B` WASM on every route.

---

## Technical Plan (Architecture)

Each Trika repository (`sharbh`, `prangri`, `shulni`) stays self-contained when cloned standalone. Shared contracts hold through identical file layouts, zero-dependency pure-Rust runners, shared test vectors, and SHA-256 engine parity checks rather than cross-submodule runtime dependencies.

### Component Topology and Data Flow

```mermaid
flowchart LR
    Readme["Root README.md"] --> LearnHub["learn/README.md (3-Door Split)"]
    LearnHub --> Quick["learn/quickstart.md (5-Min Smoke)"]
    LearnHub --> Contrib["CONTRIBUTING.md (DCO + Fork Rules)"]
    LearnHub --> Doors[".agents/doors/ (/start, /onboard)"]
    LearnHub --> Katas["learn/katas.yaml + starter/ + solution/"]
    Doors --> Render["xtask / srx-flow agents render"]
    Render --> Core6["Core 6 Agent Runtimes"]
    Katas --> Runner["cargo xtask learn (Zero-Dep Pure Rust)"]
    Runner --> Sandbox[".srx/learn-sandbox/ (Gitignored)"]
    Sandbox --> Target["Shared target/ (--offline)"]
    LearnHub --> Site["srx-site / pn-site / sn-site"]
    Katas --> Site
    Site --> WebHub["/learn/ + /learn/katas/ (0 B JS)"]
    Site --> Flagship["*-flagship WebGL2 PBR Airlock"]
    Flagship -->|"Under the Hood link"| WebHub
```

### 1. Phase 1A Architecture: Contributor-First Identity, Hooks, Docs, `README.md`, and Websites

#### Maintainer vs. Contributor Execution Mode

Every hook and front-door defaults to **Contributor Mode** and activates **Maintainer Mode** only when `SRX_MAINTAINER=1` is set or `git config user.email` matches an entry in `.srx/allowed_signers` (such as `sarvex.jatasra@gmail.com`).

| Rule | Contributor Mode (Default) | Maintainer Mode (`SRX_MAINTAINER=1` or `.srx/allowed_signers`) |
| :--- | :--- | :--- |
| **Git identity** | Any non-empty `user.name` and `user.email`. | Must match maintainer identity in `.srx/allowed_signers`. |
| **DCO trailer** | `Signed-off-by:` required in `commit-msg` and CI. | `Signed-off-by:` required in `commit-msg` and CI. |
| **SSH commit signing** | Optional on forks. | Required (`gpg.format=ssh`, `commit.gpgsign=true`). |
| **Branch / worktree** | Standard fork branch or portable worktree path. | Dedicated worktree under `$SRX_WORKTREE_ROOT` or `~/Knowledge/worktrees/`. |
| **Pre-commit scope** | Fast staged-file checks (docs headers, `.agents/` drift, forbidden files). | Full maintainer sync (`docs sync`, `agents check`, `research`, `journeys`). |

In `crates/srx-flow/src/worktree.rs`, `write_ghost_snapshot` reads the repository Git `user.name` and `user.email` with a neutral local fallback (`srx-snapshot@localhost`) instead of hardcoding `sarvex.jatasra@gmail.com`. `resolve_worktree_root` continues to resolve `$SRX_WORKTREE_ROOT` before falling back to `<repo-parent>/worktrees`.

#### Self-Contained `pn-xtask` Agent Renderer and `sn-xtask` Alignment

* Replace the 11-line `srx-flow` delegator in `prangri/crates/pn-xtask/src/agents.rs` with a self-contained zero-dependency renderer.
* Align both `prangri/crates/pn-xtask/src/agents.rs` and `shulni/crates/sn-xtask/src/agents.rs` with the `srx-flow/src/doors.rs` projection contract: `AGENTS.md`, `GEMINI.md`, `.claude/{rules,commands,skills}`, `.cursor/{rules,commands}`, `.opencode/commands`, `.gemini/commands`, and `.agents/skills`.
* Enforce `manual: true` frontmatter passthrough, generated-file headers, `MAX_DOOR_BYTES = 3_500`, and ASD-STE100 contraction/filler checks in both crates, verified against identical inline unit test vectors.
* Keep `pn-xtask flow` as an optional maintainer passthrough when `srx-flow` exists locally, and remove all calls from `pn-xtask/src/hook.rs` to external `srx-flow`.

#### Symmetric `learn/`, `README.md`, `CONTRIBUTING.md`, and `/start`

* Standardize the `learn/` directory across all three repositories:
  * `learn/README.md`: Minute-0 three-door split (`Run it in 5 minutes`, `Submit your first PR`, `Work with an AI agent`), plain-English glosses, role table, and HTTPS Active Pointers to the two sibling repositories.
  * `learn/quickstart.md`: One standalone offline smoke command per repository with zero worktree, DCO, SSH, or `$SN_BIN` prerequisites (`cargo run -p srx -- demo --json`, `cargo run --bin srx-gui -- gates --json`, and `cargo run -p srx-sn` smoke check).
  * `learn/{intern,developer,architect,manager}.md`: Fix `MIT` -> `Apache-2.0`, stale ADR/crate counts (wrapped in `<!-- srx:sync:start:... -->`), and `0 B` JS static-vs-airlock accuracy in `sharbh/learn/intern.md`; remove `~/Knowledge/worktrees/` and mandatory SSH assumptions from `prangri` and `shulni` intern guides; link to `CONTRIBUTING.md` instead of duplicating checklists.
* Add the ASD-STE100 metadata header to `sharbh/CONTRIBUTING.md` and document the Contributor Mode vs. Maintainer Mode table across all three `CONTRIBUTING.md` files.
* Update root `README.md` in `sharbh`, `prangri`, and `shulni` with a top-level **Start Here (5 Minutes)** section linking `./learn/README.md`, `./learn/quickstart.md`, `./CONTRIBUTING.md`, contributor-first `/start`, and the live website `/learn/` URL.
* Update `.agents/doors/{start,land}.md` across all three repositories to use Contributor Mode by default and gate maintainer email/SSH checks explicitly.

#### Static Websites (`srx-site`, `pn-site`, `sn-site`) Phase 1A

* **`srx-site` (`sharbh.dev`):** Ingest `learn/README.md` and `learn/quickstart.md` in `crates/srx-site/src/ingest.rs`; render the minute-0 three-door hero at the top of `/learn/` above existing persona tracks in `crates/srx-site/src/learn.rs`; emit `/learn/quickstart/` and cross-link `https://prangri.dev/learn/` and `https://shulni.dev/learn/`.
* **`pn-site` (`prangri.dev`):** Add a `/learn/` hub route rendering the three-door split, quickstart, role guides, and Trika portal links while keeping existing `/docs/learn/` and `/docs/learn/<slug>/` routes intact for backward compatibility.
* **`sn-site` (`shulni.dev`):** Add the three-door split and `/learn/quickstart/` entrypoint to `/learn/` alongside existing `crates/sn-site/drills/*.yaml` and `/learn/studio/`, plus links to `https://sharbh.dev/learn/` and `https://prangri.dev/learn/`.
* **Invariants:** All `/learn/` hubs and all `gh-pages` targets emit `0 B` JS and `0 B` WASM under `script-src 'none'`; `site.css` stays `<= 32 KiB` gzip.

### 2. Phase 1B Architecture: `/onboard` Front-Door, `cargo xtask learn`, and `/learn/katas/`

#### Read-Only `/onboard` Front-Door

* Add `.agents/doors/onboard.md` (`manual: true`, `<= 3,500 B`, ASD-STE100 compliant) in all three repositories and render it across the Core 6 agent runtimes.
* `/onboard` executes strictly read-only inspection (`rustc --version`, `git status`, `cargo xtask learn list`, and `plan/` next task), presents the three-door choice, and prints exact next commands without writing files.

#### Zero-Dependency `learn/katas.yaml` Manifest and Storage Layout

Each kata lives under `learn/katas/<id>/` with paired `starter/` and `solution/` directories (resolving Open Question 1: zero patcher code, portable across Linux/macOS/Windows, and directly readable). Root `Cargo.toml` in each repository excludes `learn/katas/*` from `[workspace]`, `cargo fmt`, and `cargo clippy --workspace`.

`learn/katas.yaml` uses the flat YAML subset already parsed by `crates/srx-xtask/src/journeys/yaml.rs` (zero external crates):

```yaml
katas:
  - id: cedar-deny-ssh
    title: Block host SSH key reads with Cedar
    track: contributor
    runner: cargo_test
    leaf_crates: [srx-policy]
    starter_dir: learn/katas/cedar-deny-ssh/starter
    solution_dir: learn/katas/cedar-deny-ssh/solution
    timeout_secs: 30
    requires: ""
    hint: Add a forbid rule matching resource path ~/.ssh/* in policy.cedar.
```

#### `cargo xtask learn` Runner and STRIDE Sandbox Isolation

All three `xtask` crates (`srx-xtask`, `pn-xtask`, `sn-xtask`) add a zero-dependency `learn` module exposing identical subcommands:

* `cargo xtask learn list` — Print kata IDs, tracks, leaf crates, and local sandbox pass status.
* `cargo xtask learn next` — Materialize the next incomplete kata into `.srx/learn-sandbox/<id>/` and run its starter check (`red`).
* `cargo xtask learn start <id>` — Materialize a specific kata into `.srx/learn-sandbox/<id>/`.
* `cargo xtask learn check [<id> | --all] [--solutions] [--json]` — Verify learner sandbox edits or run full CI verification.
* `cargo xtask learn hint <id>` — Print the kata hint from `learn/katas.yaml`.
* `cargo xtask learn reset <id>` — Delete and re-copy `.srx/learn-sandbox/<id>/` from `starter_dir`.

Execution and security controls:

1. **Gitignored sandbox:** Add `.srx/learn-sandbox/` to `.gitignore` in all three repositories so `git status`, `REUSE.toml`, and `validate.rs` stay clean.
2. **Fast offline compilation:** When materializing a Rust kata, the runner injects `[workspace]` into the sandbox `Cargo.toml`, rewrites `path = "../../crates/<leaf>"` to absolute paths for allowed leaf crates (`srx-proto`, `srx-policy`, `pn-core`, `pn-layout`, `sn-base`, `srx-sn`), copies root `Cargo.lock`, sets `CARGO_TARGET_DIR=<repo>/target`, and runs `cargo test --offline --locked`.
3. **Standalone `prangri` offline rule:** Katas with `requires: SRX_SN_BIN` run when `SRX_SN_BIN` is present and emit `status: "skipped_missing_tool"` without failing when `SRX_SN_BIN` is unset.
4. **STRIDE hardening:** Enforce `O_NOFOLLOW` on file copies/resets, canonical path confinement inside `.srx/learn-sandbox/`, `Command::env_clear()` with an explicit minimal allowlist (`PATH`, `CARGO_HOME`, `RUSTUP_HOME`, `CARGO_TARGET_DIR`, optional `SRX_SN_BIN`), bounded timeout (`<= 60 s`, reusing `run_command_status_bounded`), and capped stdout/stderr capture (`<= 64 KiB`).
5. **CI anti-rot receipts:** `cargo xtask learn check --all --solutions --json` runs every `starter_dir` (must exit non-zero) and every `solution_dir` (must exit `0`) in ephemeral `.srx/learn-sandbox/_ci/<id>/{starter,solution}` folders, emitting JSONL lines (`kata_id`, `runner`, `starter_rc`, `solution_rc`, `elapsed_ms`, `status`, `stderr_tail`) under a `<= 90 s` CI budget per repository.

#### Dedicated Static Web Kata Catalog (`/learn/katas/`)

Resolves Open Question 3: `srx-site`, `pn-site`, and `sn-site` parse `learn/katas.yaml` at build time and render a dedicated `0 B` JS / `0 B` WASM catalog page at `/learn/katas/`, linked from `/learn/`. Each card displays the kata title, track badge, leaf crate, concept summary, and copyable `cargo xtask learn start <id>` command.

### 3. Phase 2 Architecture: Tier-2 Flagship Arcade (`*-flagship`) Onboarding Integration

* **Engine boundary:** Stage-8 `crates/{srx,pn,sn}-arcade` stay untouched. All clean-room multi-genre WebGL2 PBR games (`metro`/`vault`, `forge`/`crucible`, `skyrail`/`prism`) execute inside `crates/{srx,pn,sn}-flagship` and `*-flagship-sys` per [design/flagship.md](./flagship.md) (`<= 10,000` SLOC, `<= 500 KiB` WASM gz, `<= 24 KiB` GLSL, `<= 12 KiB` `boot.js` gz, `RGBM` fallback, `cargo xtask flagship sync --check`).
* **Zero-JS `Under the Hood` conversion links:** Extend each repository's `WorldPack` metadata (or static site route descriptor) with `quickstart_href` (`/learn/quickstart/`) and `kata_cmd` (`cargo xtask learn start <id>`). The static HTML `Under the Hood` drawer rendered by `srx-site`, `pn-site`, and `sn-site` around each airlocked flagship page displays those links without adding bytes to `boot.js`.
* **Symmetric `README.md` and `/learn/` links:** Root `README.md` and `/learn/` in all three repositories list each repository's two Tier-2 Flagship routes beside its local kata track, while `gh-pages` continues to reject `--flagship-dir` and ship `0 B` JS / `0 B` WASM.

---

## Alternatives Considered

### Alternative A: Mutate Stage-8 `*-arcade` Crates in Place for Multi-Genre PBR Games

* **Pros:** Reuses existing `/learn/play/{cedar,undo,tokens,lattice,swarm,voice}/` routes and avoids adding new crate names.
* **Cons:** Stage-8 crates already sit above 95% of hard CI budgets (`2,490 / 2,500` SLOC, `4.75 / 5.0 KiB` GLSL, `4.02 / 4.096 KiB` gzip `boot.js`) and enforce literal corridor shader and `boot.js` test needles. Raising those ceilings would regress all 18 Stage-8 games and duplicate the isolated `*-flagship` architecture in [design/flagship.md](./flagship.md).
* **Reason for Rejection:** Rejected after codebase audit; all realistic multi-genre WebGL2 PBR games route through `*-flagship` while Stage-8 `*-arcade` stays frozen.

### Alternative B: Dual WebGPU (WGSL) and WebGL2 (GLSL) Browser Shaders

* **Pros:** Exposes modern compute and render pipeline features on desktop Chrome and Edge.
* **Cons:** Dual WGSL/GLSL shader strings plus runtime feature-detection glue breach the `12 KiB` gzip `boot.js` ceiling, fragment Safari and mid-tier Android testing, and contradict [design/flagship.md](./flagship.md) Non-Goals.
* **Reason for Rejection:** Rejected by author: WebGL2-only procedural PBR with `RGBM` fallback meets all visual targets inside strict static-site budgets.

### Alternative C: Tracked In-Place Kata Files or Unshared Per-Kata `target/` Directories

* **Pros:** Removes the sandbox copy step or isolates Cargo artifacts per kata.
* **Cons:** Editing tracked kata files in place dirties `git status` and triggers `pre-commit` and `REUSE.toml` failures when contributors open their first pull request. Separate unshared `target/` directories recompile crates such as `cedar-policy` for every kata, breaking both the 5-minute quickstart and the `<= 90 s` CI budget.
* **Reason for Rejection:** Rejected by author: gitignored `.srx/learn-sandbox/<id>/` paired with shared `CARGO_TARGET_DIR=<repo>/target` and `--offline` keeps `git status` clean and compiles fast.

### Alternative D: Require SSH Signing and `~/Knowledge/worktrees/` for External Contributors

* **Pros:** Enforces one uniform Git setup across maintainers and external contributors.
* **Cons:** External developers on standard GitHub forks without SSH signing configured fail on step one before submitting a single line of code.
* **Reason for Rejection:** Rejected by author: external pull requests require only a valid Git identity and DCO `Signed-off-by:` trailer; SSH signing and dedicated maintainer worktrees stay gated to Maintainer Mode.

### Alternative E: Ship Phase 1A and Phase 1B in One Unphased Milestone

* **Pros:** Delivers docs, hooks, `/onboard`, and `cargo xtask learn` together in a single batch.
* **Cons:** Delays urgent external-contributor unblocking (`pn-xtask` hook failure, maintainer hardcoding, missing `sharbh/learn/README.md`, drifted `MIT` license text) while building and testing the zero-dependency kata runner across three repositories.
* **Reason for Rejection:** Rejected by author: Phase 1A unblocks forks, docs, `README.md`, and websites immediately, and Phase 1B follows with `/onboard` and `cargo xtask learn`.

### Alternative F: Cut `cargo xtask learn` and `/onboard` Completely (Minimal 20% Scope)

* **Pros:** Eliminates zero-dependency kata runner maintenance across `srx-xtask`, `pn-xtask`, and `sn-xtask` and avoids adding a new `/onboard` door.
* **Cons:** Leaves newcomers with passive reading and full-workspace issues instead of short, red-to-green hands-on drills tied directly to core invariants.
* **Reason for Rejection:** Rejected by author: both capabilities stay in scope, sequenced behind Phase 1A as Phase 1B with strict leaf-crate and `<= 90 s` CI caps.

### Alternative G: Expand `*-flagship` Beyond Runner and Match-3 Inside This Design

* **Pros:** Defines a broader multi-genre roadmap (such as factory builders or puzzle boards) upfront.
* **Cons:** Pulls graphics engine design into onboarding before Phase 1 ships and before the initial `sharbh` Runner/Match-3 vertical slice proves mobile frame budgets.
* **Reason for Rejection:** Deferred by author: additional clean-room genres wait until Phase 1 and the `sharbh` flagship slice ship.

---

## Non-Functional Requirements

* **Security and Privacy (STRIDE):**
  * `cargo xtask learn` executes learner and PR-modified code strictly inside canonicalized `.srx/learn-sandbox/` paths using `O_NOFOLLOW` on copies and resets to prevent symlink traversal into tracked files.
  * Subprocess execution clears the host environment (`Command::env_clear()`) and passes only `PATH`, `CARGO_HOME`, `RUSTUP_HOME`, `CARGO_TARGET_DIR`, and optional `SRX_SN_BIN`, always with `--offline` and bounded timeouts (`<= 60 s`) plus `<= 64 KiB` output caps.
  * Hub pages (`/learn/`, `/learn/katas/`, `/learn/play/`) and all `gh-pages` builds enforce `script-src 'none'` (`0 B` JS / `0 B` WASM), zero cookies, and zero third-party telemetry.
* **Performance and Build Budgets:**
  * Phase 1A standalone quickstart smoke check completes in `< 5 min` on a cold clone.
  * Phase 1B `cargo xtask learn check --all --solutions --json` completes in `<= 90 s` per repository on warm `CARGO_TARGET_DIR`.
  * Static website `site.css` stays `<= 32 KiB` gzip across `sharbh.dev`, `prangri.dev`, and `shulni.dev`; `*-flagship` routes preserve all [design/flagship.md](./flagship.md) budgets with `0 B` added to `boot.js`.
* **Rollout, Backward Compatibility, and Rollback:**
  * Existing `learn/*.md` paths and `prangri.dev/docs/learn/` URLs remain valid so external links never break.
  * `SRX_MAINTAINER=1` and `.srx/allowed_signers` preserve full maintainer checks with zero weakening of maintainer SSH signing or `main` branch protection.
  * Phase 1A, Phase 1B, and Phase 2 land in independent atomic pull requests per repository so any phase rolls back cleanly without reverting prior phases.
* **Standards and Accessibility:**
  * All authored Markdown docs and `.agents/doors/*.md` templates (`<= 3,500 B`) comply with ASD-STE100 Issue 9, `docs check`, `agents check`, and `REUSE.toml`.
  * All website `/learn/` cards pair status labels with non-color icons and preserve contrast floors (`4.5:1` text, `7:1` focus rings).

---

### Additional Resources

* [Tier-2 Flagship Arcade Design](./flagship.md)
* [Web Platform Design](./portal.md)
* [Master Architecture](./architecture.md)
* [Workspace Rules](../AGENTS.md)
* [Prangri Repository](https://github.com/SharbhDev/prangri) and [Shulni Repository](https://github.com/SharbhDev/shulni)

### Future Improvements

* **Additional clean-room `*-flagship` genres:** After Phase 1 and the Runner/Match-3 vertical slice ship, add orthogonal genres (such as a policy inspection desk or layout-grid puzzle) under the `FlagshipGame` and `WorldPack` trait boundary.
* **Interactive terminal kata watcher:** Add an optional `cargo xtask learn watch` polling loop (pure stdlib `mtime` check, zero external crates) once static `learn next`/`check` usage validates contributor demand.

---

## Detailed Implementation Plan

All changes execute in three ordered phases (`Phase 1A -> Phase 1B -> Phase 2`). Each Trika repository (`sharbh`, standalone submodule `prangri/` at `SharbhDev/prangri`, and standalone submodule `shulni/` at `SharbhDev/shulni`) lands its own atomic pull requests so every repository stays standalone-cloneable.

### Target Files to Create/Modify

#### Phase 1A — Unblock External Contributors, Symmetric Docs, `README.md`, and Websites

##### A1. Sharbh (`sharbh`)

1. **`crates/srx-flow/src/worktree.rs` (Modify)**
   * **Type / Scope:** Rust library (`srx-flow`)
   * **Proposed Changes:** Remove hardcoded `sarvex.jatasra@gmail.com` in `write_ghost_snapshot`; read repository `user.name` and `user.email` with neutral local fallback `srx-snapshot@localhost`. Keep `resolve_worktree_root` portable (`SRX_WORKTREE_ROOT` then `<repo-parent>/worktrees`).
2. **`crates/srx-flow/src/guard.rs` (Modify)**
   * **Type / Scope:** Rust library (`srx-flow`)
   * **Proposed Changes:** Expose `ExecutionMode` (`Contributor` default, `Maintainer` when `SRX_MAINTAINER=1` or `user.email` matches `.srx/allowed_signers`). In `Contributor` mode, verify non-empty Git identity and DCO `Signed-off-by:` without requiring SSH commit signing or maintainer email.
3. **`crates/srx-xtask/src/hook.rs` (Modify)**
   * **Type / Scope:** Zero-dep Rust automation (`srx-xtask`)
   * **Proposed Changes:** Gate full maintainer `pre-commit` sync (`srx-research --strict`, full `journeys`) and SSH signing behind `Maintainer` mode. In `Contributor` mode, run fast staged-file checks (`docs check` on touched docs, `agents check` on touched `.agents/`, forbidden-file check) and enforce DCO `Signed-off-by:` in `commit-msg`. Add unit tests covering external fork commits.
4. **`.agents/doors/start.md` and `.agents/doors/land.md` (Modify) + rendered Core-6 projections**
   * **Type / Scope:** Canonical front-doors
   * **Proposed Changes:** Replace mandatory `user.email == sarvex.jatasra@gmail.com`, `~/Knowledge/worktrees/`, and SSH checks with Contributor Mode defaults; gate maintainer checks behind explicit maintainer detection. Run `cargo xtask flow agents render` to update `.claude/`, `.cursor/`, `.gemini/`, `.opencode/`, and `.agents/skills/`.
5. **`learn/README.md` and `learn/quickstart.md` (Create)**
   * **Type / Scope:** ASD-STE100 onboarding documentation
   * **Proposed Changes:** Create `learn/README.md` with the minute-0 three-door table (`Run in 5 minutes`, `Submit your first PR`, `Work with an AI agent`), plain-English term glosses, role handbook index, and HTTPS Active Pointers to `SharbhDev/prangri` and `SharbhDev/shulni`. Create `learn/quickstart.md` with one standalone offline smoke command (`cargo run -p srx -- demo --json`) needing zero worktrees or DCO setup.
6. **`learn/intern.md`, `learn/developer.md`, `learn/architect.md`, `learn/manager.md` (Modify)**
   * **Type / Scope:** ASD-STE100 role handbooks
   * **Proposed Changes:** Fix `MIT` -> `Apache-2.0` drift, replace stale ADR/crate counts with `<!-- srx:sync:start:... -->` markers, align static-vs-airlock JS/WASM statements, remove hardcoded `~/Knowledge/worktrees/` paths, and link to `../CONTRIBUTING.md` instead of duplicating checklists.
7. **`CONTRIBUTING.md` and `README.md` (Modify)**
   * **Type / Scope:** Root repository entrypoints
   * **Proposed Changes:** Add ASD-STE100 metadata header and Contributor Mode vs. Maintainer Mode table to `CONTRIBUTING.md`. Add a prominent **Start Here (5 Minutes)** section to `README.md` linking `./learn/README.md`, `./learn/quickstart.md`, `./CONTRIBUTING.md`, contributor-first `/start`, and `https://sharbh.dev/learn/`.
8. **`crates/srx-docgen/src/check.rs` and `crates/srx-docgen/src/render.rs` (Modify)**
   * **Type / Scope:** Zero-dep doc sync/validator (`srx-docgen`)
   * **Proposed Changes:** Register new sync markers for `learn/README.md` and `learn/intern.md` so crate/ADR counts stay automatically synced.
9. **`crates/srx-site/src/ingest.rs`, `crates/srx-site/src/learn.rs`, `crates/srx-site/src/routes.rs`, `crates/srx-site/src/verify.rs` (Modify)**
   * **Type / Scope:** Static portal generator (`sharbh.dev`)
   * **Proposed Changes:** Ingest `learn/README.md` and `learn/quickstart.md`, emit `/learn/quickstart/`, render the minute-0 three-door hero at the top of `/learn/` with Trika cross-portal links (`https://prangri.dev/learn/`, `https://shulni.dev/learn/`), and assert `0 B` JS / `0 B` WASM plus `site.css <= 32 KiB` gzip in `verify.rs`.
10. **`.github/workflows/ci.yml` (Modify)**
    * **Type / Scope:** CI verification
    * **Proposed Changes:** Add an `external-fork-smoke` job verifying a non-maintainer Git identity, standard branch, `cargo xtask install-hooks`, and a DCO `git commit -s` without SSH signing.

##### A2. Prangri (`prangri/` — `SharbhDev/prangri`)

11. **`prangri/crates/pn-xtask/src/agents.rs` (Modify)**
    * **Type / Scope:** Zero-dep Rust automation (`pn-xtask`)
    * **Proposed Changes:** Replace the 11-line `srx-flow` delegator with a self-contained zero-dependency Core-6 renderer supporting `manual: true`, generated headers, `MAX_DOOR_BYTES = 3_500`, ASD-STE100 contraction/filler checks, and shared inline unit test vectors.
12. **`prangri/crates/pn-xtask/src/hook.rs` and `prangri/crates/pn-xtask/src/flow.rs` (Modify)**
    * **Type / Scope:** Zero-dep Rust automation (`pn-xtask`)
    * **Proposed Changes:** Remove `srx-flow` dependency from `hook.rs` (`agents::check` runs locally); add Contributor Mode vs. Maintainer Mode detection in `pre-commit` and `commit-msg` (DCO required, SSH signing and `~/Knowledge/worktrees/` maintainer-only). Keep `flow.rs` strictly for optional explicit `cargo xtask flow` calls.
13. **`prangri/.agents/doors/start.md` and `prangri/.agents/doors/land.md` (Modify) + rendered Core-6 projections**
    * **Type / Scope:** Canonical front-doors
    * **Proposed Changes:** Add `manual: true`, remove hardcoded `~/Knowledge/worktrees/` and mandatory SSH signing for contributors, and run `cargo xtask agents render`.
14. **`prangri/learn/README.md`, `prangri/learn/quickstart.md`, `prangri/learn/intern.md`, `prangri/CONTRIBUTING.md`, `prangri/README.md` (Modify)**
    * **Type / Scope:** Onboarding documentation and root entrypoints
    * **Proposed Changes:** Add the minute-0 three-door split and Trika Active Pointers to `learn/README.md`; remove unguarded `$SN_BIN` assumptions from `learn/quickstart.md` so `cargo run --bin srx-gui -- gates --json` works 100% standalone; remove maintainer path/SSH lock-in from `learn/intern.md` and `CONTRIBUTING.md`; add **Start Here (5 Minutes)** links to `prangri/README.md`.
15. **`prangri/crates/pn-site/src/prangri/routes.rs`, `prangri/crates/pn-site/src/prangri/ingest.rs`, `prangri/crates/pn-site/src/core/verify.rs` (Modify)**
    * **Type / Scope:** Static portal generator (`prangri.dev`)
    * **Proposed Changes:** Add a `0 B` JS `/learn/` hub route (three-door split, quickstart, role guides, Trika links) while preserving `/docs/learn/` and `/docs/learn/<slug>/` for backward compatibility; verify `0 B` JS/WASM on hubs and `gh-pages` plus `site.css <= 32 KiB` gzip.
16. **`prangri/.github/workflows/ci.yml` (Modify)**
    * **Type / Scope:** CI verification
    * **Proposed Changes:** Add `external-fork-smoke` job verifying standalone clone with zero `srx-flow` on `PATH`, `cargo xtask install-hooks`, `cargo xtask agents check`, and DCO commit without SSH signing.

##### A3. Shulni (`shulni/` — `SharbhDev/shulni`)

17. **`shulni/crates/sn-xtask/src/agents.rs` and `shulni/crates/sn-xtask/src/hook.rs` (Modify)**
    * **Type / Scope:** Zero-dep Rust automation (`sn-xtask`)
    * **Proposed Changes:** Align `agents.rs` with `pn-xtask` and `srx-flow` (`manual: true`, generated headers, `MAX_DOOR_BYTES = 3_500`, contraction/filler checks, identical unit test vectors). Add Contributor Mode vs. Maintainer Mode detection in `hook.rs`.
18. **`shulni/.agents/doors/start.md` and `shulni/.agents/doors/land.md` (Modify) + rendered Core-6 projections**
    * **Type / Scope:** Canonical front-doors
    * **Proposed Changes:** Add `manual: true`, apply Contributor Mode defaults, and run `cargo xtask agents render`.
19. **`shulni/learn/quickstart.md` (Create) and `shulni/learn/README.md`, `shulni/learn/intern.md`, `shulni/CONTRIBUTING.md`, `shulni/README.md` (Modify)**
    * **Type / Scope:** Onboarding documentation and root entrypoints
    * **Proposed Changes:** Create `learn/quickstart.md` (standalone `cargo run -p srx-sn` smoke compile), add minute-0 three-door split and Active Pointers to `learn/README.md`, remove maintainer path/SSH lock-in from `learn/intern.md` and `CONTRIBUTING.md`, and add **Start Here (5 Minutes)** links to `shulni/README.md`.
20. **`shulni/crates/sn-site/src/routes.rs`, `shulni/crates/sn-site/src/ingest.rs`, `shulni/crates/sn-site/src/verify.rs` (Modify)**
    * **Type / Scope:** Static portal generator (`shulni.dev`)
    * **Proposed Changes:** Ingest `learn/quickstart.md`, render `/learn/quickstart/` and the minute-0 three-door split on `/learn/` beside existing `drills/*.yaml` and `/learn/studio/`, add Trika portal links, and enforce `0 B` JS/WASM hubs and `site.css <= 32 KiB` gzip.
21. **`shulni/.github/workflows/ci.yml` (Modify)**
    * **Type / Scope:** CI verification
    * **Proposed Changes:** Add `external-fork-smoke` job verifying standalone clone, `cargo xtask install-hooks`, and DCO commit without SSH signing.

#### Phase 1B — `/onboard` Front-Door, `cargo xtask learn`, and `/learn/katas/`

##### B1. Across All Three Repositories (`sharbh`, `prangri/`, `shulni/`)

22. **`.gitignore` and `Cargo.toml` in `sharbh`, `prangri/`, `shulni/` (Modify)**
    * **Type / Scope:** Workspace and Git configuration
    * **Proposed Changes:** Add `.srx/learn-sandbox/` to `.gitignore` so sandbox edits never dirty `git status` or fail `REUSE.toml`. Add `learn/katas/*` to `[workspace].exclude` in each root `Cargo.toml`.
23. **`.agents/doors/onboard.md` in `sharbh`, `prangri/`, `shulni/` (Create) + rendered Core-6 projections**
    * **Type / Scope:** Canonical read-only front-door (`<= 3,500 B`, `manual: true`)
    * **Proposed Changes:** Add read-only `/onboard` template guiding adopters, contributors, and AI users through toolchain inspection, `cargo xtask learn list`, and `plan/` starter tasks. Render across Core 6 runtimes and register `/onboard` in `CONTRIBUTING.md` and `README.md`.
24. **`crates/srx-xtask/src/learn.rs`, `prangri/crates/pn-xtask/src/learn.rs`, `shulni/crates/sn-xtask/src/learn.rs` (Create) + `main.rs` wiring (Modify)**
    * **Type / Scope:** Zero-dep pure-Rust kata runner (`[dependencies]` empty)
    * **Proposed Changes:** Implement `list`, `next`, `start <id>`, `check [<id> | --all] [--solutions] [--json]`, `hint <id>`, and `reset <id>` reusing flat YAML parsing (`journeys/yaml.rs` subset) and bounded command execution. Enforce `.srx/learn-sandbox/` canonical confinement, `O_NOFOLLOW`, `Command::env_clear()` minimal allowlist, `--offline --locked`, shared `CARGO_TARGET_DIR`, `<= 60 s` timeout, `<= 64 KiB` output cap, and JSONL CI receipts. Gate `requires: SRX_SN_BIN` gracefully in `pn-xtask`.
25. **`learn/katas.yaml` and initial leaf-crate katas under `learn/katas/<id>/{starter,solution}/` in `sharbh`, `prangri/`, `shulni/` (Create)**
    * **Type / Scope:** CI-verified hands-on exercises (3–4 katas per repo)
    * **Proposed Changes:**
      * `sharbh`: katas binding `srx-proto` and `srx-policy` (Cedar deny rule, secret redaction check, CAS checkpoint assertion).
      * `prangri`: pure-Rust katas binding `pn-core` and `pn-layout` (constraint box solve, hit-test order, contrast guard) plus one optional `SRX_SN_BIN` kata.
      * `shulni`: katas binding `sn-base` and `srx-sn` (arena lifetime bound, explicit effect row, `Secret<T>` opacity check).
26. **`crates/srx-site/src/{ingest,learn,routes}.rs`, `prangri/crates/pn-site/src/prangri/{ingest,routes}.rs`, `shulni/crates/sn-site/src/{ingest,routes}.rs` (Modify)**
    * **Type / Scope:** Static portal generators
    * **Proposed Changes:** Parse `learn/katas.yaml` at build time and render a `0 B` JS / `0 B` WASM `/learn/katas/` page linked from `/learn/`, plus document `/onboard` on contributor pages.
27. **`.github/workflows/ci.yml` in `sharbh`, `prangri/`, `shulni/` (Modify)**
    * **Type / Scope:** CI anti-rot gate
    * **Proposed Changes:** Add `cargo xtask learn check --all --solutions --json` step asserting every starter fails, every solution passes, and elapsed runtime stays `<= 90 s` per repository.

#### Phase 2 — Tier-2 Flagship Arcade (`*-flagship`) Onboarding Integration

28. **`crates/srx-flagship/src/world.rs` (Modify), plus `prangri/crates/pn-flagship/src/world.rs` and `shulni/crates/sn-flagship/src/world.rs` (Modify once Phase 2 Trinity parity lands per `design/flagship.md`)**
    * **Type / Scope:** Excluded WebGL2 PBR flagship crates (`Stage-8 *-arcade` untouched)
    * **Proposed Changes:** Add static `quickstart_href` and `kata_cmd` metadata fields to `WorldPack` descriptors for `metro`/`vault`, `forge`/`crucible`, and `skyrail`/`prism`.
29. **`crates/srx-site/src/routes.rs`, `prangri/crates/pn-site/src/prangri/routes.rs`, `shulni/crates/sn-site/src/routes.rs` (Modify)**
    * **Type / Scope:** Static portal generators
    * **Proposed Changes:** Render `quickstart_href` and `kata_cmd` links inside the static HTML `Under the Hood` drawer on airlocked `/learn/play/*` flagship pages (`0 B` added to `boot.js`), and cross-link the two flagship titles from `/learn/` and `/learn/katas/`.
30. **`README.md` and `learn/README.md` in `sharbh`, `prangri/`, `shulni/` (Modify)**
    * **Type / Scope:** Root and learn entrypoints
    * **Proposed Changes:** List each repository's two Tier-2 Flagship routes symmetrically beside its local `cargo xtask learn` track while maintaining `gh-pages` `0 B` JS / `0 B` WASM separation.

---

### Verification Plan

Run these checks independently inside each standalone repository (`sharbh`, `prangri`, `shulni`):

* **Compilation and Workspace Safety:**
  * `cargo check --workspace` and `cargo test --workspace` (confirm `learn/katas/*` stays excluded and builds cleanly).
  * `cargo test -p srx-xtask` / `cargo test -p pn-xtask` / `cargo test -p sn-xtask` (unit tests for Contributor/Maintainer mode, `agents.rs` test vectors, flat YAML parser, and sandbox path confinement).
* **Static Analysis, Style, and Compliance:**
  * `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` (zero `unsafe`, `unwrap`, or `expect` in `*-xtask`).
  * `cargo xtask docs check` (ASD-STE100 headers, sync markers, zero broken links across `README.md`, `CONTRIBUTING.md`, `learn/`).
  * `cargo xtask flow agents check` (`sharbh`) and `cargo xtask agents check` (`prangri`, `shulni`, verified with no `srx-flow` on `PATH`).
  * `cargo xtask validate` (`sharbh`) and `REUSE.toml` license checks (confirm `.srx/learn-sandbox/` is ignored).
* **External Fork E2E Smoke (Phase 1A):**
  * Run synthetic non-maintainer fork commit test: fresh branch, non-maintainer Git `user.name`/`user.email`, no SSH key, `cargo xtask install-hooks`, verify `git commit` without `-s` fails on DCO and `git commit -s` succeeds.
* **Kata Anti-Rot Verification (Phase 1B):**
  * `cargo xtask learn check --all --solutions --json` — assert exit `0`, every `starter_rc != 0`, every `solution_rc == 0`, total duration `<= 90 s`, and `git status --porcelain` empty afterward.
* **Website and Flagship Gate Verification (Phase 1A–Phase 2):**
  * `cargo xtask site check` (`sharbh`, `prangri`, `shulni`) for both `--target website` and `--target gh-pages`: assert `/learn/`, `/learn/quickstart/`, `/learn/katas/`, `/learn/play/`, and all `gh-pages` routes emit `0 B` JS / `0 B` WASM under `script-src 'none'`, `site.css <= 32 KiB` gzip, and `prangri.dev/docs/learn/` links resolve.
  * In Phase 2: `cargo xtask flagship sync --check` and verify `*-flagship` `boot.js` gzip (`<= 12 KiB`), WASM (`<= 500 KiB`), GLSL (`<= 24 KiB`), and Stage-8 `*-arcade` gates remain green.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults and least privilege ground `O_NOFOLLOW`, `env_clear()`, `--offline`, and `script-src 'none'` hub routes. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds the `srx-policy` leaf-crate onboarding katas and deny-rule checks in `sharbh`. |
| [`2310.06770`](https://arxiv.org/abs/2310.06770) | `baseline` | [agents](../research/agents.md) | Executable repository-level task resolution grounds `cargo xtask learn` automated kata checks. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test overfitting motivates CI checks requiring every kata starter to fail and every solution to pass. |

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
