# Logseq (`logseq/logseq`)

* **Category:** Track 3 — Code Editors & Full IDEs
* **Source / Distribution:** [logseq/logseq](https://github.com/logseq/logseq) *(`logseq.com`)*
* **Access & License:** Open-source copyleft, **`AGPL-3.0-or-later`** *(clean-room UX analysis only; zero code, template, prompt, or schema reuse)*
* **Language / Stack:** ClojureScript, Electron, React, DataScript, plain-text Markdown and Org-mode files
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Logseq** (`logseq/logseq`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `logseq/logseq` | SPDX `AGPL-3.0-or-later` | verified `2026-12-26` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Ships no headless agent or CI command-line runner. |
| **TUI** | None | Graphical Electron and web client only; zero SSH terminal UI. |
| **Desktop GUI** | Full (Electron) | Cross-platform desktop app built on Electron and ClojureScript. |
| **IDE** | None | Not a code editor, LSP client, debugger, or terminal workbench. |
| **Web** | Partial | Browser demo and publish export; lacks full local filesystem access without File System Access API. |
| **Mobile** | Companion | iOS and Android apps with file sync; separate mobile packaging. |
| **Tablet** | Companion | Shares mobile codebase with touch layout adjustments. |
| **TV** | None | Ships no 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Graph configuration (`logseq/config.edn`):** Controls `:pages-directory`, `:journals-directory`, `:preferred-format`, `:preferred-workflow`, custom shortcuts, and plugin macros.
* **Custom scripts and styles:** `custom.js` and `custom.css` execute inside the Electron renderer context when present in a graph directory.
* **Plugin marketplace:** Third-party plugins run JavaScript in sandboxed iframes or host contexts with broad graph API access.

---

## Core Concepts and Technical Mechanisms

* **Block-based outliner:** Every bullet item forms a node that supports indent, outdent, folding, and zoom-in breadcrumbs.
* **Bidirectional links and references:** `[[page]]` links create automatic linked backlinks and lazy unlinked-mention scans.
* **Block references and embeds:** `((block-uuid))` references inline another block; Logseq writes inline `id:: <uuid>` properties into Markdown files.
* **Daily journals:** Time-ordered journal pages act as the default entry stream for notes, tasks, and links.
* **Structured queries:** Flat and Datalog-style `{{query ...}}` clauses filter pages, tasks, and `key:: value` properties.
* **Right sidebar stack:** Users pin multiple pages and block references side by side for reference while writing.
* **Task state workflow:** Supports `:now` / `:later` and `:todo` / `:doing` / `:done` markers with optional `SCHEDULED:` and `DEADLINE:` timestamps.
* **Page and block properties:** Stores `key:: value` metadata at the top of pages or bullets (`alias::`, `tags::`, `public::`).
* **Assets directory:** Stores pasted images and PDFs inside `assets/` referenced via relative Markdown links.
* **Export and publish formats:** Exports static HTML/Markdown bundles and supports read-only publishing with template overrides.

```mermaid
flowchart LR
  Files["Plain Markdown / Org Files (pages/, journals/)"] --> Parser["ClojureScript Block Parser"]
  Parser --> Db["In-Memory DataScript Graph"]
  Db --> Ui["Electron Renderer UI (custom.js, Plugins)"]
```

---

## Release Notes and Feature Evolution

* **File-graph baseline (`0.10.x` line):** Ships plain-text Markdown and Org-mode vaults (`pages/`, `journals/`, `assets/`) with DataScript indexing and plugin marketplace support.
* **Database-graph exploration:** Upstream development explores SQLite-backed graph storage alongside file-graph import/export; Sharbh tracks only observable plain-text outliner behavior and refuses proprietary or `AGPL-3.0` storage schemas.

---

## Application Settings, Keybindings, and Configuration Schema

* **Primary file (`logseq/config.edn`):**
  * `:pages-directory` / `:journals-directory` — Relative directory names inside the vault root.
  * `:preferred-format` — `:markdown` or `:org` (Sharbh emits a warning for `:org`).
  * `:preferred-workflow` — `:now` or `:todo` task-state workflow.
  * `:shortcuts` — Map of logical action names (for example `ui/toggle-right-sidebar`) to key chords.
  * `:custom.js`, `:custom.css`, `:macros`, `:default-queries`, `:view` — Rejected and stripped by Sharbh's passive importer (`crates/srx-kit/src/logseq.rs`).

---

## Developer Workflow Analysis

1. **Daily capture:** Engineers open the daily journal page, add nested bullets, and tag related modules with `[[page]]` links.
2. **Context retrieval:** Developers jump to a topic page, review linked backlinks and unlinked mentions, and pin reference pages into the right sidebar stack.
3. **Task triage:** Flat or Datalog `{{query ...}}` clauses aggregate `TODO` and `DONE` blocks across journal dates and page properties.
4. **Sharbh parity gap closed:** Sharbh integrates the same journal, backlink, flat-query, and `BlockStack` workflow directly next to Git worktrees, `MultiBuffer`, diffs, PTYs, and agent runs (`design/outliner.md`).

---

## Empirical Metrics and Benchmarks

| Metric | Logseq | Sharbh Clean-Room Target |
| :--- | :--- | :--- |
| **Desktop idle RAM** | `Unmeasured` (Electron process) | `<= 180 MiB` base PSS |
| **Graph indexer idle RSS** | `Unmeasured` (DataScript in renderer) | `< 30 MiB` RSS (lazy `srx-index`) |
| **SSH TUI RSS** | `N/A` (no TUI) | `< 30 MiB` RSS (`srx-tui`) |
| **Flat query latency** | `Unmeasured` | `<= 50 ms` (`<= 1,000` rows) |
| **Frame 0 cold start** | `Unmeasured` | `< 100 ms` warm-shader |
| **Passive `config.edn` limits** | `N/A` | `1 MiB` max, depth `16`, `2,048` entries |

---

## Security Posture, CVEs, and User Pain Points

* **Executable vault configuration:** Untrusted repositories containing `custom.js`, `custom.css`, or plugins widen the renderer execution surface inside Electron.
* **Secret exposure in plain notes:** Engineers frequently paste tokens or curl commands into daily journals; without redaction, global indexes and sync services expose credentials.
* **Git diff noise from inline IDs:** Automatic `id:: <uuid>` insertion creates noisy diffs and merge conflicts on shared Markdown files.
* **Public CVE audit:** No specific CVE number is cited here without an NVD lookup; Sharbh applies defensive parsing (`O_NOFOLLOW`, EDN depth/size caps, BiDi stripping, and `LinearSecretMatcher` redaction).

---

## Architectural Trade-offs and Limitations

* **Plain text versus rich querying:** Pure Markdown keeps files portable across editors and Git, but DataScript/Datalog indexing duplicates state in RAM and slows startup on large folders.
* **Outliner versus code editor:** Bullet-tree editing optimizes prose capture, yet breaks down on multi-cursor code edits, LSP diagnostics, diff review, and raw PTY workflows.
* **License constraint:** `AGPL-3.0-or-later` prevents embedding or linking Logseq code into `Apache-2.0` Sharbh crates (`ADR-0019`).

---

## SWOT Analysis

| Dimension | Assessment |
| :--- | :--- |
| **Strengths** | Local-first plain Markdown files; fast outliner keyboard navigation; automatic backlinks; strong daily journal workflow; active community. |
| **Weaknesses** | `AGPL-3.0-or-later` license blocks core reuse; Electron runtime increases memory footprint; inline `id:: <uuid>` writes create noisy Git diffs; no terminal, LSP, or agent execution layer. |
| **Opportunities** | Developers want local-first notes, backlinks, and journals inside the same zero-duplication workspace as code, diffs, and agent runs. |
| **Threats** | Graph-database migrations risk split state against plain files; untrusted `custom.js` and plugins widen attack surfaces; large monorepos slow DataScript startup. |

---

## Competitive Positioning and TCO

Logseq competes with Obsidian (proprietary), Dendron (archived), and Foam (`MIT`) in personal knowledge management. It does not compete directly with code editors, terminals, or multi-agent orchestrators.

| Dimension | Logseq | Direct Category Rivals | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `AGPL-3.0-or-later`; optional paid `Logseq Sync` | Obsidian proprietary + paid sync; Foam `MIT` | Open `Apache-2.0` core + local files |
| **Idle Footprint** | `Unmeasured` (separate Electron desktop process) | Obsidian Electron; Foam shares VS Code | `< 50 MiB` idle `srxd`; `<= 180 MiB` Desktop PSS |
| **Offline / Air-Gap** | Local-first files; plugins/sync use network | Local-first files; optional cloud sync | `AirgapLocal` default |
| **Extensibility** | JS plugins, `custom.js`, `custom.css`, macros | JS/TS plugins | Passive `config.edn` import + `WASI 0.3` / `MCP` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Primary persona:** Engineers and researchers who keep daily engineering journals, architecture notes, and linked task agendas in plain Markdown.
* **Core job:** Capture thoughts quickly, link them to related topics, and retrieve context later without leaving local files.
* **Switching costs:** Low for plain `.md` files (`pages/` and `journals/`); moderate for graphs that rely heavily on Datalog queries, `:custom.js`, `:macros`, or third-party JavaScript plugins.

---

## STRIDE Threat Model

| Threat | Mechanism in Logseq | Sharbh Clean-Room Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged links or plugins mimic core UI dialogs. | Sharbh isolates `Zone 0` approvals and strips untrusted HTML/CSS/scripts (`INV-SURF-02`). |
| **Tampering** | Concurrent edits or `custom.js` silently alter files. | Sharbh uses hash-guarded patch writes (`expected_blake3`) and strips `:custom.js`, `:custom.css`, `:macros`, and `:default-queries` on import. |
| **Repudiation** | Unattributed plugin or macro writes lack audit trails. | Sharbh records causal edits through `srxd` audit logs and `DeltaLog`. |
| **Information Disclosure** | Graphs store tokens or keys in plain notes indexed globally. | Sharbh runs `LinearSecretMatcher` (`K-INV-12`) before persistence, index writes, and prompt inclusion. |
| **Denial of Service** | Deeply nested embeds or unbounded DataScript queries stall the UI. | Sharbh enforces bounded EDN import caps (`1 MiB`, depth `16`, `2,048` entries) and capped flat queries (`<= 50 ms`). |
| **Elevation of Privilege** | `custom.js` or untrusted repo configs run arbitrary code in Electron. | Sharbh refuses runtime script execution and treats repository configs as tighten-only (`UntrustedExternal`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Impact | Detection | Mitigation |
| :--- | :--- | :--- | :--- |
| Inline `id:: <uuid>` pollutes Git diffs | Noisy commits and merge conflicts on tracked repos | Diff review and `srx-docgen` checks | Never auto-inject UUIDs into normal repository Markdown files. |
| Naive `pages/` detection misclassifies web repos | Next.js, Nuxt, or Astro repos open as note vaults | Vault marker check | Require explicit `.srx/vault.toml` or `logseq/config.edn` marker. |
| Large EDN config exhausts parser memory | Freeze or crash on import | Import cap check | Reject `config.edn` above `1 MiB`, nesting depth `16`, or `2,048` entries. |
| Datalog query stalls UI thread | Dropped frames during typing | Query latency metric | Restrict queries to bounded flat filters inside lazy `srx-index`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual researchers, engineers, and privacy-focused teams managing plain-text knowledge graphs. |
| **Positioning & Messaging** | Open-source, local-first outliner positioned against proprietary note apps. |
| **Pricing, Packaging & Monetization** | Free `AGPL-3.0-or-later` app; optional paid `Logseq Sync` subscription. |
| **Sales Motion & Adoption Loop** | Community-led PLG downloads, shared templates, and third-party plugins. |
| **Ecosystem, Partnerships & Moats** | Plain Markdown/Org files reduce lock-in; plugin marketplace and Datalog queries drive retention. |
| **Retention, Expansion & Risks** | Electron footprint, inline UUID diff noise, and `AGPL-3.0` obligations limit enterprise embedding. |

### Sharbh Counter-GTM Playbook

* **Wedge & target trigger:** Offer one-way passive read-only import of `logseq/config.edn` (`crates/srx-kit/src/logseq.rs`) so developers keep existing plain-text folders without lock-in.
* **Migration & proof-of-value:** Deliver journals, backlinks, flat queries, and `BlockStack` inside the same native `Apache-2.0` Rust ADE across `Desktop`, `TUI`, `0 B JS` `Web`, `Mobile`, `CLI`, and read-only `--kiosk-tv` (`design/outliner.md`, `design/view.md`).

---

## How Sharbh Surpasses or Uses This

### What Makes Logseq Effective Today

Logseq keeps notes in local plain-text files with fast keyboard outlining, daily journals, bidirectional `[[page]]` backlinks, property filters, and a pinnable right sidebar stack.

### How Sharbh Outperforms or Uses It

Sharbh marks Logseq **`Disqualified`** because of its **`AGPL-3.0-or-later`** license and enforces a strict clean-room `Apache-2.0` boundary with zero copied code, templates, prompts, or Datalog schemas. Sharbh studies only observable user workflows and implements clean-room pure-Rust equivalents inside [outliner.md](../../design/outliner.md) (`FF-227`–`FF-230`, `CMD_GRAPH_*` `0x0810..=0x0817`, `crates/srx-kit/src/outliner.rs`, `crates/srx-kit/src/logseq.rs`, `crates/srx-index/src/{graph,query,store}.rs`, and `crates/srx/src/notes.rs`) plus lean tab retirement and jump routing in [view.md](../../design/view.md).

### Structural Weaknesses Sharbh Refuses to Inherit

* **No `AGPL-3.0` contamination:** Core Sharbh stays `Apache-2.0` (`ADR-0019`) with `#![forbid(unsafe_code)]`.
* **No Electron runtime bloat:** Desktop stays within `<= 180 MiB` PSS, `srx-index` runs lazily (`< 30 MiB` RSS), and `srx-tui` runs over SSH (`< 30 MiB` RSS).
* **No `custom.js` or untrusted script execution:** Passive `config.edn` import strips `:custom.js`, `:custom.css`, `:macros`, `:default-queries`, and `:view`.
* **No silent UUID diff noise:** Normal repository Markdown files stay lossless without injected `id:: <uuid>` properties.

---

## Primary Sources

* [logseq/logseq](https://github.com/logseq/logseq) — Upstream repository (`AGPL-3.0-or-later`)
* [Logseq License](https://github.com/logseq/logseq/blob/master/LICENSE.md) — `AGPL-3.0-or-later` license boundary
* [Logseq Releases](https://github.com/logseq/logseq/releases) — Release history (`0.10.x` file-graph line)
* [Logseq Documentation](https://docs.logseq.com/) — Observable feature and `config.edn` format reference

---

## Cross-References

* [Outliner Core Design](../../design/outliner.md)
* [Desktop Tab Retirement and Jump Routing](../../design/view.md)
* [Dossier Catalog](../README.md)
* [Licensing ADR](../../adr/0019-licensing.md)
