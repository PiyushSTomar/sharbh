# Sharbh Workspace Rules

## 1. Product Posture — Clean-Room Reverse-Engineer and Supersede in Pure Rust

* Analyze rival ADEs, terminals, multiplexers, editors, orchestrators, CLI agents, review bots, and voice tools. Build first-party pure-Rust replacements inside Sharbh. Do not wrap rival tools as the primary runtime.
* Study public specifications, wire protocols, observable UX, benchmarks, and open-source designs. Build lower idle-RSS, lower-latency, memory-safe Rust equivalents.
* **Clean-room license boundary:** Keep Sharbh core code under `Apache-2.0` (`LICENSE`), with zero relicensing CLA (DCO-only via `Signed-off-by:`).
* **Cargo license allowlist:** Allow only `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, or `Apache-2.0 WITH LLVM-exception`. Allow `CC-BY-4.0` strictly for specification documents and external model weights with attribution. Allow `Unicode-3.0` strictly for transitive data-table crates with `NOTICE` attribution. Add crate-scoped `[[licenses.clarify]]` plus `[[licenses.exceptions]]` for `ring` (`MIT AND ISC AND OpenSSL`). Scope `CDLA-Permissive-2.0` (`webpki-roots >= 0.26.11`) strictly to crates that pull it transitively through `iroh` or `rustls-platform-verifier`. Scope `Zlib` strictly to `zlib-rs` (transitive via `gix`), `foldhash`, and `slotmap` with `NOTICE` attribution.
* **Excluded licenses:** Do not copy source code, prompts, templates, or verbatim schemas from incompatible repos. This includes proprietary, copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), `BSD-4-Clause`, and all-rights-reserved repos. It also excludes source-available licenses (`SUL-1.0`, `FSL`, `BSL`, `ELv2`, `Commons Clause`, `Semgrep Rules License v1.0`).
* **ASD-STE100 IP boundary:** Do not copy, commit, or redistribute copyrighted ASD-STE100 Issue 9 specification text or official ASD dictionary files.
* **Latest technology baseline:** Use stable Rust (`Edition 2024`, Cargo resolver `3`, `1.100.x`, rolling MSRV `1.92.0+`). Support `WASI 0.3`, `MCP Apps`, `ACP v2`, `Git 3.0`, `HTTP/3`, and `WebTransport`.
* **Pure-Rust automation and packaging:** Write all Sharbh runtime code, build automation, packaging, and benchmark fixtures in pure Rust (`crates/srx-xtask`, invoked with `cargo xtask`). Do not add `.sh`, `.bash`, or `.ps1` scripts under `scripts/` or `benches/`. Keep `.githooks/*` as minimal POSIX trampolines that call `cargo xtask hook`. Do not invoke ad-hoc `python`, `python3`, `ruby`, `perl`, `node`, or `php` one-liners for validation, parsing, or log filtering; use `cargo xtask`, Rust tools, or minimal POSIX utilities.
* **Track B compiler exception (ADR-0009):** Keep Track A pure Rust with zero Track B build or runtime dependency. Excluded Track B submodule `./shulni` (`shulni/crates/srx-sn`) may emit strict ISO C11 (`-std=c11 -pedantic-errors -Werror`) under `adr/0009-shulini.md`. GUI toolkit artifacts (`prangri/probes/sbc`, `prangri/wave2/sbc`) live in submodule `./prangri`.
* **Principle of sensible defaults:** Ship zero-config, fail-closed, progressive-disclosure defaults across all six surfaces. Never let untrusted repository configs weaken security.

## 2. Canonical Verdict and Architecture Boundary

Assign exactly one verdict tier to each external tool, crate, protocol, or infrastructure project:

* **`Supersede` (Build First-Party in Rust):** Build a native Rust replacement for each key ADE surface and agent workflow. Examples include terminals, multiplexers, editors, orchestrators, worktree DAGs, memory systems, sidecar critique, diff review, voice UX, local model routers, collaboration UIs, and STE-100 linters.
* **`Foundation` (Reuse Permissive OSS, CNCF, Open Formats, and Protocols):** Reuse commodity blocks that do not differentiate the product. Examples include permissive crates: `tokio`, `rustls`, `ropey`, `tree-sitter`, `alacritty_terminal`, `wasmtime`, `cedar-policy`, `iroh`, `loro`, `llguidance`, `mistral.rs`, and `harper-core`. Examples also include Git formats, OCI, Kubernetes/CNCF, and open specs (`MCP`, `ACP`, `LSP`, `DAP`, `SCIP`, `OTLP`, `SARIF`, `WASI`).
  * Wrap every `Foundation` crate behind a first-party Sharbh trait. If a crate lacks needed features, fork permissive code with attribution. Alternatively, build a clean-room pure-Rust library crate. Document trade-offs, fork paths, and future plans in `adr/`.
* **`Interop` (Optional External Targets Only):** Invoke external ecosystems that Sharbh does not replace. Examples include Xcode, Unity, Godot, Figma, Postgres/Dolt/Neon, `git` CLI (`GPL-2.0`), and `cvc5` (`BSD-3-Clause`). They also include `duckdb` CLI, Lean 4, Verus, Kani, and remote K8s cluster runners. Also allow optional BYO-subscription `ACP` escape hatches. Do not use `Interop` targets as the primary runtime.
* **`Disqualified`:** Exclude tools from code, prompt, template, schema, or runtime linkage due to incompatible licenses, compromised supply chains, or archived status. Still analyze public observable UX and unique functional concepts to build clean-room pure-Rust `Apache-2.0` equivalents inside `srx`.

## 3. Design and Dossier Conventions (`design/`)

* **Single-word naming:** Prefer single-word names for files, folders, modules, and identifiers. Keep standard ecosystem names (`README.md`, `AGENTS.md`, `LICENSE`, `NOTICE`, `SECURITY.md`, `CONDUCT.md`, `CONTRIBUTING.md`, `SUPPORT.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `VERSION`, `Cargo.toml`, `SKILL.md`, `scripts/*`, `.github/*`). Also keep upstream tool slugs (`dossiers/<tool-slug>/README.md`) and sequential 4-digit ADR names (`adr/NNNN-<slug>.md`, matching `# ADR-NNNN: <Title>`).
* **Three-letter binary prefix and Trika roots:** Use two-letter Trika roots `sr` (Sharbh), `pn` (Prangri), and `sn` (Shulni). Name Sharbh binaries and crates with `srx` (`srx` CLI, `srxd` daemon, `srx-*` workers and crates) and config `.srx/`. Track B `srx-sbc` and `srx-gui` follow the `srx` prefix (no `prx` prefix).
* **Trika artifact routing:**
  * Store all new programming language (`Shulni` / `.sn`) artifacts in `./shulni/` (`SharbhDev/shulni`). This includes design docs, specs, ADRs, compiler crates, probes, benchmarks, and drafts.
  * Store all GUI toolkit (`Prangri` / `pn`) artifacts in `./prangri/` (`SharbhDev/prangri`). This includes toolkit design docs, renderer audits, specs, ADRs, SBC probes and waves, future toolkit crates, and drafts.
  * Keep Track A Sharbh ADE crates, cross-surface specs, and Sharbh ADRs in `sharbh`. Maintain `Active Pointer` stubs with HTTPS links to `SharbhDev/shulni` and `SharbhDev/prangri`.
* **Full surface and feature audits:** Audit each tool across `CLI`, `TUI`, `Desktop GUI`, `IDE`, `Web`, `Mobile`, `Tablet`, and `TV`. Include hidden flags and community wrappers.
* Store Sharbh technical design Markdown files inside `design/` and external tool dossiers inside `dossiers/`:
  * Design index: `design/README.md`
  * Landscape matrix: `design/landscape.md`
  * Concept brief (name it after the concept, not `concepts_brief.md`): `design/sharbh.md`
  * Business model and commercial boundary: `design/business.md`
  * Per-tool dossiers: `dossiers/<tool-slug>/README.md`
  * Dossier catalog and sources ledger: `dossiers/README.md` and `dossiers/sources.md`
  * Core principles: `principles/README.md` (`P-01`–`P-15`, single-word lowercase files `principles/<slug>.md`; non-normative brainstorm ledger in `design/principles.md`). Precedence: `Rank 1` Hard Boundary (`P-01`–`P-03`) > `Rank 2` Epistemic Integrity (`P-04`–`P-06`) > `Rank 3` Runtime Architecture (`P-07`–`P-13`, incl. `language`, `toolkit`, `inference`) > `Rank 4` Human Experience (`P-14`–`P-15`).
  * Architecture Decision Records: `adr/README.md`
  * Technical design stays in `design/`; graphics and brand design live in `brand/` (`brand/DESIGN.md`, `brand/tokens.toml`, `brand/ICONOGRAPHY.md`, `brand/VOICE.md`, `brand/print/`, `brand/generated/`, `brand/fonts/`, and `brand/assets/`).
  * Iconography standard: `brand/ICONOGRAPHY.md`
  * Feature matrix, freeze ledger, and specs: `features/README.md`, `features/matrix.md`, `features/freeze.md`, `features/ledger.yaml`, and `features/unified.md`
  * Parallel workflow brief: `design/workflows.md`
  * Executable developer journeys and 6-surface wireframes: `journeys/README.md` (`cargo xtask journeys <sync|check|verify>`)
  * Normative crate specifications: `specs/README.md`
  * Packaging scripts: `scripts/README.md`
* Use `## How Sharbh Surpasses or Uses This` in every per-tool dossier. Do not use `## Sharbh Integration Strategy`. Document these three subsections:
  1. What makes the tool effective today.
  2. How Sharbh outperforms or replaces it in pure Rust (or why Sharbh uses it as `Foundation` or `Interop`).
  3. Structural weaknesses that Sharbh refuses to inherit.
* Include six standard analytical frameworks across all dossiers and Sharbh strategic docs: `SWOT Analysis`, `STRIDE Threat Model`, `Competitive Positioning and TCO`, `Jobs-to-be-Done, Personas, and Switching Costs`, `Failure-Mode and Effects Analysis (FMEA)`, and `Go-to-Market (GTM) Strategy`. Track coverage with `cargo xtask design audit` and `cargo xtask design queue --missing-frameworks`. Enforce completion across all dossiers with `cargo xtask design check --strict`.
* Write all design documents in ASD-STE100 Issue 9 style. Follow Section 4.
* Use GitHub-compatible Mermaid diagrams (`flowchart TD` or `flowchart LR`). Do not use ASCII diagrams. Quote node labels that hold punctuation. Do not put HTML tags or angle brackets inside labels.
* **Data format preference (YAML over JSON):** Prefer YAML (`.yaml`) over JSON (`.json`) for human-readable configs, manifests, and repository data ledgers (`features/ledger.yaml`, `research/catalog.yaml`, `research/papers.yaml`, `.agents/hooks.yaml`). Keep JSON only where external wire protocols, canonical hashing, or third-party CLI runtimes mandate it (RFC 8785 `JCS`, `JSON-RPC`/`MCP`/`ACP`, `JSONL` append logs, and rendered `.claude/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`, `.gemini/settings.json`).
* Store verified literature records (`research/catalog.yaml`), protocol rules (`research/protocol.md`), PRISMA-S receipts (`research/receipts.jsonl`), BibTeX, and 12 domain briefs in `research/`. Do not edit generated views by hand; run `cargo xtask research sync` and `cargo xtask research check`. Do not commit copyrighted third-party PDF files (keep local full-text cache in gitignored `.srx/research-cache/`). Write every arXiv reference as a clickable Markdown link to `https://arxiv.org/abs/<id>`. Do not write plain arXiv IDs.

## 4. ASD-STE100 (Simplified Technical English, Issue 9) Writing Standard

Follow ASD-STE100 Issue 9 strictly in all Sharbh Markdown documents, ADRs, specifications, `SKILL.md` files, CLI help text, UI labels, and error messages.

* **Procedural sentences:** Limit each sentence to 20 words. Use active voice and imperative mood. Give one instruction per sentence, unless two actions occur at the same time.
* **Descriptive sentences:** Limit each sentence to 25 words. Use active voice and simple tenses only (present, past, future, infinitive, imperative). Do not use `-ing` verb forms except inside declared Technical Names (`TN`).
* **Noun clusters:** Limit each noun cluster to 3 words. Declared Technical Names are exempt.
* **Controlled vocabulary:** Use one word for one meaning. Use one term for each concept. Declare project Technical Names (`TN`) and Technical Verbs (`TV`) in `.srx/ste-glossary.toml` (mirrored in Section 20 of `design/landscape.md` until `.srx/ste-glossary.toml` lands).
* **Standardized doc headers and auto-sync:** Add `# Title`, `Author`, `Version` (aligned to `VERSION`), `Status`, and `Standard: ASD-STE100 Issue 9` to each authored doc. This covers `design/*.md`, `dossiers/*.md`, `brand/*.md`, `specs/*.md`, `adr/*.md`, `principles/*.md`, `features/*.md`, `journeys/*.md`, `research/*.md`, and `scripts/README.md`. Wrap derived counts, versions, and tables in `<!-- srx:sync:start:<id> -->` and `<!-- srx:sync:end:<id> -->` markers. Run `cargo xtask docs sync`, `cargo xtask docs check` (`srx-docgen`, zero external crates), and `cargo xtask research check` (`srx-research`, zero external crates). Enable `.githooks/pre-commit` with `cargo xtask install-hooks` so commits update and verify docs automatically. In parallel Refinery worker mode, worker `pre-commit` hooks run per-file checks only and Refinery runs `cargo xtask docs sync` once per batch.
* **Forbidden style:** Remove contractions, slang, idioms, promotional adjectives, and decorative adverbs. Remove filler verbs such as `utilize`, `leverage`, and `ensure`.
* **IP boundary:** ASD owns copyright and EU Trademark `017966390` over ASD-STE100 Issue 9 text and its official dictionary (`asd-ste100.org`). Do not commit, bundle, or redistribute copyrighted ASD dictionary files. Let users supply a local dictionary path at runtime.

## 5. Interaction Preference

* Use the native `ask_question` tool for alignment and handoff questions. Prefix Option 0 with `(Recommended)`.

## 6. Versioning, Git Commit, and Push Rules

* Treat `VERSION` as the single source for repository SemVer (`MAJOR.MINOR.PATCH` plus optional `-alpha.N`, `-beta.N`, `-rc.N`).
* Keep `VERSION` at `0.0.1` during pre-ADE design, specification, tooling, and foundation work. Use `0.0.x` only for explicit internal checkpoints.
* Reserve `0.1.0-alpha.N`, `0.1.0-beta.N`, and `0.1.0-rc.N` strictly for usable ADE candidates that pass the `cargo xtask` readiness gate.
* Reserve `0.1.0` for the first usable multi-surface Sharbh ADE GA (`38` crates across Checkpoints `0A`–`0J` per `design/roadmap.md`). Use `0.2.0` to `0.4.0` for later minor releases and `1.0.0` for GA freeze.
* Do not edit crate versions by hand. Run `cargo xtask version sync`, `cargo xtask version check`, or `cargo xtask release prepare`.
* Sign release tags (`vMAJOR.MINOR.PATCH` or prerelease tags) with SSH per `tag.gpgsign=true`.
* Make small atomic commits right after each verified milestone passes checks. Group each commit around one logical change.
* Use repo-local name `Sarvex ☠ Jatasra` (`@sarvex`) and email `sarvex.jatasra@gmail.com` for maintainer Sharbh commits, disclosures, and community docs.
* Keep `user.signingkey`, `gpg.format=ssh`, `commit.gpgsign=true`, and `pull.rebase=true` from `~/.gitconfig`. Do not pass `--no-gpg-sign`.
* Push verified signed commits to `origin/main` after each logical batch passes checks. Do not force-push `main`.
* Create a dedicated Git worktree under `~/Knowledge/worktrees/sharbh-<slug>` for each agent session or parallel task. Do not use `/tmp` or share the primary `main` working tree across concurrent sessions.
* Verify `git config user.name` and `git config user.email` match the contributor's `Signed-off-by:` DCO identity (or `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` when using the maintainer signing key) inside every Sharbh worktree before each commit.
* Run `.githooks/pre-commit` and workspace checks inside the dedicated worktree. Do not pass `--no-verify` or `--no-gpg-sign`.
* Rebase verified atomic commits onto `origin/main` per `pull.rebase=true`, push periodically without force-push, and remove the worktree once pushed.
* Direct maintainer commits use `commit.gpgsign=true`. Unattended parallel workers inside Refinery create unsigned local commits; one human SSH-signed wave commit promotes them onto `origin/main`.
* Keep all canonical agent instructions under `.agents/` (`.agents/rules/sharbh.md`, `.agents/doors/*.md`, `.agents/skills/`, and `.agents/hooks.yaml`). Render across the Core 6 agent runtimes with `cargo xtask flow agents render` (or `doors render`), and verify zero drift with `cargo xtask flow agents check`.
