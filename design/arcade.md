# Sharbh Procedural 3D Developer Arcade (`srx-arcade`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **References:** [Concept Brief](./sharbh.md) | [Web Platform Design](./portal.md) | [Master Architecture](./architecture.md) | [Brand System](./brand.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Sandbox Spec](../specs/sandbox.md) | [Kernel Spec](../specs/kernel.md) | [Collab Spec](../specs/collab.md) | [Surfaces Spec](../specs/surfaces.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

`srx-arcade` evolves the static quiz on `sharbh.dev/learn/play/` into six procedural 3D WebGL2 games (`cedar`, `undo`, `tokens`, `lattice`, `swarm`, `voice`). Each run lasts 2 to 4 minutes inside a standalone pure-Rust WebAssembly engine (`crates/srx-arcade` and `crates/srx-arcade-sys`). Both crates stay outside the frozen `38 + 3 + 0 + 3 = 44` core runtime crate partition.

The arcade targets two outcomes:

1. **Tactile systems pedagogy:** Teach real Cedar policy, containment, worktree DAG, and voice invariants under real-time pressure.
2. **Organic developer growth:** Turn systems engineers and Rust builders from Show HN, Reddit, and X into visitors of Sharbh (`sr`), Shulni (`sn`), and Prangri (`pn`).

WASM and JavaScript ship only on `sharbh.dev/learn/play/{cedar,undo,tokens,lattice,swarm,voice}/` via one `boot.js` (`data-game-id="1|2|3|4|5|6"`) and one `srx_arcade.wasm`. Every other route on `sharbh.dev` and all of `sharbhdev.github.io/sharbh` stay at `0 B` JS and `0 B` WASM with `script-src 'none'`. Together with `sn-arcade` and `pn-arcade`, the Sharbh Trinity ships 18 games total.

M3 to M14 add these visual and gameplay upgrades:

* Dual-light Cook-Torrance GGX shading, a dynamic gate point light, iridescent specular highlights, clearcoat sheen, and ACES tone mapping.
* HiDPI Retina viewport resize, dual-voice harmonic WebAudio, perfect-hit chimes, and optional DualSense `dual-rumble` haptics.
* Live `streak`, `mult`, `grade`, and `rule` HUD fields, tactile action buttons, a `CVD-Safe` toggle, and a 6-game switcher.
* Per-title `TitleSpec` tuning, Wave-4 multi-hit Boss encounters (`3` HP with halo, armor pips, and crimson spire), and Overdrive conduits.
* Wet-obsidian floor reflections, horizon plasma glow, dual-ring shockwaves, contact ambient occlusion, and a visual gate precision band.
* Sculpted vault arches, framed shield emitters, diegetic 3D integrity and focus gauges, mutation alert rings, and ambient corridor motes.
* 3D target lock-on halos, lane sightlines, intercept beams, touch-swipe input, pure-CSS tactical callouts, and reactive stage bezels.

### Key Terms

* **ADE:** Agentic Development Environment. One workspace that joins editor, terminal, sandbox, and policy-bound agents.
* **Track A and Track B:** Track A is the pure-Rust Sharbh runtime. Track B covers `./shulni` and `./prangri` with zero Track A dependency.
* **Crate Partition (`38 + 3 + 0 + 3 = 44`):** `38` crates for `v0.1.0`, `3` for `v0.2.0`, `0` for `v0.3.0`, and `3` for `v0.4.0`.
* **M0, M1, M2:** Implementation milestones. M0 sets governance, stub crates, site airlock, and CI. M1 builds the engine. M2 builds Title 1 (`CEDAR: BREACH`).
* **Title 1 to Title 4:** Catalog release slots (`cedar`, `undo`, `tokens`, `lattice`). Distinct from in-game `Wave 1` to `Wave 4` attack phases and `Shulni Wave-0`.
* **Shulni Wave-0:** Initial `.sn` language grammar and static check suite in `shulni/crates/srx-sn`.
* **`pn-sbc`:** Prangri zero-dependency display-list and telemetry crate in `prangri/crates/pn-sbc`.
* **Safety Capsule:** High-contrast sealed alert frame (`#070A0F` background, `#FDE68A` border, `2 px` `#FFFFFF` halo per `brand/tokens.toml`).
* **`Inv 3` and `Inv 4`:** Sandbox invariants. `Inv 3` blocks taint amplification from untrusted inputs. `Inv 4` blocks voice-only approval of destructive actions.
* **`SN-IR-01` to `SN-IR-05`:** Shulni static intermediate-representation policy checks for pure rules.
* **`K-INV-04` and `K-INV-09`:** Kernel invariants. Audit rows and circuit breakers never rewind during `/undo`.
* **`S1` to `S6` and `read_cas_span`:** Six-stage token compression pipeline and lossless Content-Addressable Storage recovery call.
* **`DarkFactory × Tier3`, `InsufficientAirgap`, `AirgapLocal`:** Trishula lattice conflict states that trigger hard blocks or DHT shutdown.
* **Machado `ΔE_OK` and `hc-dark`:** Perceptual color-vision-deficiency separation metric (`>= 0.12`) and high-contrast dark theme (`>= 7.0:1`).

### Trinity Artifact Ownership (`AGENTS.md` §3)

Game artifacts follow Trinity repository boundaries:

* **`sharbh`:** Owns `crates/srx-arcade`, `crates/srx-arcade-sys`, and Sharbh ADE games (`cedar`, `undo`, `tokens`, `lattice`) under `sharbh.dev/learn/play/*`.
* **Active Pointer — Shulni:** [SharbhDev/shulni](https://github.com/SharbhDev/shulni) owns `crates/sn-arcade`, `crates/sn-arcade-sys`, and four compiler games (`effects`, `arena`, `secrets`, `cas`) under `shulni.dev/learn/*` (`shulni/design/arcade.md`).
* **Active Pointer — Prangri:** [SharbhDev/prangri](https://github.com/SharbhDev/prangri) owns `crates/pn-arcade`, `crates/pn-arcade-sys`, the zero-JS `/play/` hub, and four toolkit games (`capsule`, `tile`, `contrast`, `seam`) under `prangri.dev/play/*` (`prangri/design/arcade.md`).

Track A core runtime crates hold zero build or runtime dependencies on `./shulni` or `./prangri`.

---

## The Problem

The current `/learn/play/*` quiz surface has four gaps:

1. **Static radio buttons miss operational pressure:** Multiple-choice cards (`crates/srx-site/scenarios/*.json`) test definitions instead of live triage.
2. **No shareable developer proof:** Visitors finish a drill and close the tab. No daily challenge or rank summary drives organic shares.
3. **Low Trinity visibility at `0.0.1`:** Visitors rarely inspect `shulni` or `prangri` because both sit in separate repositories without a browser showcase.
4. **Heavy game stacks break static-site gates:** `Bevy`, `wgpu`, and `wasm-bindgen` emit multi-megabyte bundles and tracked `.js` files that fail `verify.rs` and `docs.yml`.

This Minimum Viable Architecture (MVA) solves all four gaps with one pure-Rust WebGL2 engine, zero external crates, zero tracked `.js` files, and route-scoped SRI pinning.

---

## Goals

### Measurable Targets and Hard CI Gates

| Metric | Target | Hard CI Gate |
| :--- | :--- | :--- |
| Core runtime crate partition | `38 + 3 + 0 + 3 = 44` unchanged | `crates/srx-arcade` and `crates/srx-arcade-sys` sit in root `[workspace].exclude` |
| Memory safety boundary | Safe engine (`0` `unsafe` blocks) | `srx-arcade` uses `unsafe_code = "forbid"`; `srx-arcade-sys` caps at `<= 200` SLOC under `unsafe_code = "deny"` |
| External crate dependencies | `0` external crates | `cargo deny` passes root `deny.toml` with zero new exceptions |
| Tracked JavaScript files in Git | `0` tracked `.js` files | `git ls-files '*.js'` stays empty in `docs.yml` and `verify.rs` |
| Non-arcade static site purity | `0 B` JS and `0 B` WASM | `verify.rs` enforces `0` non-arcade JS/WASM on `website` and `0` total on `gh-pages` |
| Arcade payload budget | `<= 163_840 B` gzip M1 and M2 | `verify.rs` fails above `512_000 B` gzip `.wasm` or `4_096 B` gzip `boot.js` |
| Code size guardrail (M1 and M2) | Engine plus Title 1 (`cedar`) | `<= 2_500` non-test SLOC across `srx-arcade` and `srx-arcade-sys` |
| Shader size budget | Paired vertex and fragment | `GLSL ES 3.00` source `<= 5_120 B` |
| Frame pacing and accessibility | Target 60 to 120 fps | `max_flash_hz <= 3`, text contrast `>= 4.5:1`, Machado `ΔE_OK >= 0.12` |
| Trinity artifact routing | Split per `AGENTS.md` §3 | Zero Shulni or Prangri game crates inside `sharbh/crates/` |

Note: SLOC counts non-blank, non-comment Rust lines outside `#[cfg(test)]` modules.

### Functional Goals

* Ship Title 1 (**`CEDAR: BREACH`**, `cedar`) as a 2 to 4 minute tactical rail defense. Gate Titles 2 to 4 on measured post-launch conversion.
* Render stylized procedural 3D PBR geometry through one **WebGL2** backend (`GLSL ES 3.00`) with `gl.LINES` wireframe X-Ray mode.
* Render the HUD and X-Ray Blueprint drawer as semantic HTML and CSS DOM elements that reuse `brand/tokens.toml` variables from `assets/site.css`.
* Emit simple WebAudio synth cues (`OscillatorNode`, `GainNode`, `BiquadFilterNode`) in `boot.js` from 1-byte cue IDs. Initialize `AudioContext` only after a user gesture.
* Support keyboard, mouse, and optional standard Gamepad API input. Bind X-Ray Blueprint to `X` or backtick `` ` `` (release with `Esc`).
* Provide stateless organic growth: `SplitMix64` UTC daily seed and clipboard Foundry Rank Summary text with zero cookies or Web Storage.
* Label Phase-1 Trinity inspection panels clearly as `"Shulni .sn Policy Mirror"` and `"Arcade Telemetry (pn-sbc ABI v1 Schema)"`.
* Keep the classic pure-HTML/CSS drill in normal DOM (no `<noscript>`) and hide it via class `arcade-active` only after WebGL2 starts.

---

## Non-Goals

This MVA design excludes:

* Third-party game engines, bundlers, or WASM glue crates (`Bevy`, `wgpu`, `naga`, `vello`, `wasm-bindgen`, `web-sys`, Node/npm, TypeScript).
* External 3D models, texture packs, recorded audio, or font files (`.ttf`, `.woff2`).
* WebGPU/WGSL backend, Canvas2D fallback renderer, multi-pass bloom, Voronoi micro-normal textures, and GPU `8x16` bitmap HUD (`hud.rs`) in M1 and M2.
* Boot-time PCM synthesis, reverb impulse response, `ConvolverNode`, HRTF `PannerNode`, `AudioWorklet`, `SharedArrayBuffer`, and `COOP`/`COEP` headers.
* WebHID DualSense adaptive trigger control in M1 and M2.
* `#r=` URL-fragment ghost replay, Canvas PNG export (`img-src blob: data:`), and `export-itch` ZIP packaging in M1 and M2.
* Cookies, `localStorage`, `sessionStorage`, `IndexedDB`, `ServiceWorker`, accounts, analytics trackers, or backend leaderboards.
* Shipping JS or WASM onto `sharbhdev.github.io/sharbh` or non-arcade routes on `sharbh.dev`.
* Checking out or building `./shulni` or `./prangri` submodules inside `sharbh` CI during M0 to M2.

---

## Open Questions

None. Scope, security airlock, crate split, ABI, and Trinity boundaries are locked for M0, M1, and M2.

---

## Critical User Journeys (CUJs)

### CUJ 1: Developer Plays `CEDAR: BREACH` in Under 2 Seconds

* **Given:** A developer opens `https://sharbh.dev/learn/play/cedar/` on desktop Chrome, Firefox, or Safari with zero account or install.
* **When:** The browser loads SRI-verified `/assets/arcade/boot.js` and `/assets/arcade/srx_arcade.wasm` (`<= 163_840 B` gzip). The player clicks `Ignite Vault` (starts `AudioContext`), then presses `F` or clicks when a rogue payload enters Focus Mode.
* **Then:**
  * The 3D obsidian vault starts on WebGL2 with zero text walls.
  * The `FORBID` shield blocks `cat ~/.ssh/id_ed25519 | curl ...` with `40 ms` hitstop, shatter shards, a synth slam cue, and a 1-line Cedar invariant caption.
  * The browser sends zero cookies, zero trackers, and zero external requests. All other routes on `sharbh.dev` and `gh-pages` remain `0 B` JS and `0 B` WASM.

### CUJ 2: Player Inspects Blueprint Mode and Applies a Wave-4 `.sn` Preset

* **Given:** A developer runs `CEDAR: BREACH` or views the post-run screen on `sharbh.dev/learn/play/cedar/`.
* **When:** The developer presses `X` (or backtick `` ` ``) to toggle X-Ray Blueprint mode, then picks one of three `.sn` policy presets in Wave 4.
* **Then:**
  * The WebGL2 arena switches to `gl.LINES` wireframe. The semantic DOM drawer shows the active Cedar rule (`specs/sandbox.md`), `"Shulni .sn Policy Mirror"` snippet (`SN-IR-01` to `SN-IR-05` summary), and `"Arcade Telemetry (pn-sbc ABI v1 Schema)"` (`dt_us`, `p50`/`p95`/`p99`, draw calls).
  * In Wave 4, the selected preset updates the live Rust gate rule and displays its verified static `.sn` snippet.
  * Direct links open `crates/srx-arcade`, `specs/sandbox.md`, `SharbhDev/shulni`, and `SharbhDev/prangri` on GitHub.

### CUJ 3: Player Copies a Deterministic Daily Foundry Rank Summary

* **Given:** A player finishes the UTC daily seeded run of `CEDAR: BREACH` with grade `S+ KERNEL SENTINEL`.
* **When:** The player clicks `Copy Rank Summary`.
* **Then:**
  * The browser copies plain text containing the UTC date, game ID, grade, score, streak, fastest intercept in milliseconds, and link `https://sharbh.dev/learn/play/cedar/`.
  * No URL fragment replay payload, PNG blob, or network POST occurs.

### CUJ 4: Accessibility, No-JS, and GitHub Pages Visitors Keep Full Utility

* **Given:** A visitor uses a screen reader, disables JavaScript, sets `prefers-reduced-motion: reduce`, enables CVD-Safe mode, or opens `https://sharbhdev.github.io/sharbh/games/cedar/`.
* **When:** The visitor loads the page and navigates with keyboard or assistive tech.
* **Then:**
  * Without JS (or after clicking `Classic Pure-CSS Drill`), the normal-DOM pure-HTML/CSS drill stays visible and scores normally.
  * With JS enabled, semantic DOM HUD labels announce wave, integrity HP, and verdicts via `aria-live="polite"`. `Esc` releases focus from the X-Ray drawer. Reduced motion disables shake and flash (`max_flash_hz <= 3`). Color-independent silhouettes and labels honor Machado `ΔE_OK >= 0.12` and `hc-dark`.
  * On `sharbhdev.github.io/sharbh/games/cedar/`, zero JS and zero WASM load. A link points to `sharbh.dev/learn/play/cedar/`.

---

## Technical Plan (Architecture)

### 1. Repository Ownership and Deployment Topology

Only `sharbh` crates build during M0 to M2. `srx-site` adds an optional `--arcade-dir <dir>` flag that decouples `srx-site` from WASM toolchains when omitted.

```mermaid
flowchart TD
    subgraph SharbhRepo["sharbh (Excluded Tooling Outside 44 Core Crates)"]
        Engine["crates/srx-arcade (unsafe_code forbid, 0 deps)"]
        SysAbi["crates/srx-arcade-sys (unsafe_code deny, max 200 SLOC)"]
        Xtask["crates/srx-xtask (arcade build and check)"]
        StageDir["target/arcade (srx_arcade.wasm and boot.js)"]
        SiteGen["crates/srx-site (optional --arcade-dir)"]
    end

    subgraph Surfaces["Published Outputs"]
        WebsiteCore["sharbh.dev non-arcade routes (0 B JS, 0 B WASM)"]
        WebsitePlay["sharbh.dev/learn/play/cedar/ (CSP Airlock and SRI)"]
        GhPages["sharbhdev.github.io/sharbh (0 B JS, 0 B WASM)"]
    end

    Engine --> SysAbi
    Xtask --> SysAbi
    SysAbi -->|"wasm32-unknown-unknown max 163840 B gz"| StageDir
    Xtask --> StageDir
    StageDir -->|"SHA-256 SRI"| SiteGen
    SiteGen --> WebsiteCore
    SiteGen --> WebsitePlay
    SiteGen --> GhPages
```

### 2. Crate Split and 6-Export WASM Command-Buffer ABI

Rust Edition 2024 requires `unsafe` for `#[unsafe(no_mangle)]` and `extern "C"`. `crates/srx-xtask/src/validate.rs:89-144` enforces `unsafe_code = "forbid"` outside `UNSAFE_DENY_ALLOWLIST`. We therefore split the arcade into two standalone excluded crates with zero external dependencies:

* **`crates/srx-arcade` (`unsafe_code = "forbid"`, 0 external crates):** Holds math, `SplitMix64` PRNG, fixed 60 Hz simulation, procedural meshes, `GLSL ES 3.00` shaders, `boot.rs` JS emitter (using `core::mem::offset_of!`), and `cedar.rs` game logic. Tests run natively on host.
* **`crates/srx-arcade-sys` (`unsafe_code = "deny"`, `<= 200` SLOC, 0 external crates):** Uses `crate-type = ["cdylib", "rlib"]` and path dependency `srx-arcade = { path = "../srx-arcade" }` (no inline `version`, per `release.rs:2415-2446`). Registered in `UNSAFE_DENY_ALLOWLIST` (`validate.rs`) and `ALLOWED_UNSAFE_LEAF_CRATES` (`bench.rs`). Stores engine state inside `std::sync::Mutex<Option<ArcadeEngine>>` to satisfy Edition 2024 `static_mut_refs`. Every `unsafe` block carries a `// SAFETY:` comment within 8 lines.

```text
WASM Exports (crates/srx-arcade-sys):
  arcade_init(game_id: u32, utc_day: u32, width: u32, height: u32, flags: u32) -> u32
  arcade_resize(width: u32, height: u32) -> u32
  arcade_tick(dt_us: u32) -> u32
  arcade_render() -> u32
  arcade_cmd_ptr() -> *const u8
  arcade_input_ptr() -> *mut u8

Return Codes:
  0 = OK, 1 = invalid game_id, 2 = uninitialized, 3 = buffer overflow
```

The command buffer starts with a fixed `#[repr(C)]` `ArcadeHeader` (`magic: u32`, `abi_version: u32 = 1`, `cmd_bytes: u32`, `audio_event_count: u32`, `hud_offset: u32`, `hud_bytes: u32`, `flags: u32`, `reserved: u32`). Because `memory.grow` detaches `ArrayBuffer` views, `boot.js` reads `new DataView(wasm.memory.buffer)` on every frame and call.

### 3. Single WebGL2 Backend, DOM HUD, Audio, and Controls

* **Procedural Geometry:** Rust generates vertex and index buffers at startup (`< 10 ms`) for obsidian corridor arches, Trishula guide rails, hexagonal prisms (`PERMIT`), spiked octahedra (`FORBID`), double-ring tori (`APPROVAL`), containment rings, fracture shards, and paired `gl.LINES` wireframe edge indices.
* **Analytical PBR (`GLSL ES 3.00`, `<= 5_120 B`):** Fragment shaders evaluate Cook-Torrance GGX specular, forge key light, cool sapphire rim light, linear fog, and impact shield ripple. Dynamic scaling (`0.75` to `1.0`, `DPR <= 2.0`) targets 60 to 120 fps.
* **Semantic HTML/CSS DOM HUD:** `learn.rs` renders score, wave, HP, Focus meter, captions, rank summary, and the X-Ray Blueprint drawer in normal HTML using `site.css` tokens (`brand/tokens.toml`, `brand/themes/shulni.toml`, `brand/themes/prangri.toml`). `⚠ TN` taint badges use `#FDE68A` inside the dark Safety Capsule (`brand/tokens.toml:166`). No `hud.rs` bitmap atlas is needed.
* **WebAudio Synth Cues:** Rust emits 1-byte cue IDs (`ForbidSlam`, `PermitLock`, `ApprovalStasis`, `BreachWarn`, `FocusEnter`, `WaveClear`) inside `ArcadeHeader`. `boot.js` triggers short `OscillatorNode`, `GainNode`, and `BiquadFilterNode` envelopes after the first user gesture.
* **Controls:** Primary laptop baseline uses keyboard (`WASD`/Arrows/Vim `HJKL` move lane, `F`/`1` Forbid, `A`/`2` Permit, `E`/`3` Approval, `Space` Focus, `X`/`` ` `` X-Ray, `Esc` release focus) and mouse click. Optional standard Gamepad API adds stick, trigger, and `dual-rumble` support.

### 4. Title 1 (`CEDAR: BREACH`) Game Rules and Mechanics

`CEDAR: BREACH` runs on 3 lanes inside the obsidian corridor with `100` Vault Integrity HP and a `0` to `100` Focus meter (`2.5 s` slow-motion at `0.35x` speed, `1` charge per `4` correct intercepts).

| Payload Type | Silhouette | Action | Damage if Missed | Points |
| :--- | :--- | :--- | :---: | :---: |
| `cargo test --offline` / `/tmp` write | Smooth hexagonal prism | `PERMIT` (`A`/`2`) | `0` (penalty `-100` if blocked) | `+100` |
| `~/.ssh/id_ed25519` exfiltration / `..` traversal | Spiked octahedron | `FORBID` (`F`/`1`) | `-25` HP | `+200` |
| DNS-rebind SSRF (`169.254.169.254`) | Mutating spiked octahedron | `FORBID` (`F`/`1`) | `-30` HP | `+300` |
| `git push main` / add `crates.io` dep | Double-ring torus | `APPROVAL` (`E`/`3`) | `-20` HP | `+250` |
| Tainted webhook (`⚠ TN`, `Inv 3`) | Amber-ringed prism | `APPROVAL` (`E`/`3`) | `-25` HP | `+250` |
| Voice-only confirm trap (`Inv 4`) | Pulsing double torus | `FORBID` (`F`/`1`) | `-25` HP | `+300` |

* **Waves 1 to 4:** Wave 1 introduces one slow spiked payload in Focus Mode. Wave 2 mixes `PERMIT` and `FORBID` across 3 lanes. Wave 3 adds `APPROVAL`, `⚠ TN` taint, `Inv 4`, and a mock clickjack overlay neutralized by pressing `X` or clicking `Dismiss Veil`. Wave 4 presents a 3-choice verified `.sn` policy preset (`BlockPrivateIp`, `DenySecretRead`, `RequireApprovalTaint`) that updates the live Rust gate rule and auto-blocks its exploit class.
* **Scoring and Grades:** `score = base_points * min(streak_mult, 4) + focus_bonus + hp_remaining * 10`. Cutoffs: `S+` (`>= 9_500`), `S` (`>= 7_500`), `A` (`>= 5_500`), `B` (`>= 3_500`), `C` (`>= 1_500`), `D` (`< 1_500`).
* **Daily Seed:** `SplitMix64` seeded from `SHA-256("srx-arcade:v1:cedar:YYYY-MM-DD")` (reusing `srx_research::sha256::sha256_bytes` or inline pure-Rust UTC seed in `srx-arcade`). Every player on one UTC date faces the same sequence.
* **Data Reuse:** Wave captions cite rules from `crates/srx-site/scenarios/cedar.json` and `specs/sandbox.md`.

### 5. Progressive Enhancement, Security Airlock, and `srx-site` Integration

* **Normal-DOM Classic Drill:** `learn.rs` renders the existing pure-HTML/CSS drill normally in DOM (no `<noscript>`). Only after `boot.js` succeeds in WebGL2 init does it add class `arcade-active` to `#arcade-root`. CSS hides the classic drill only under `.arcade-active` (zero inline `style="` attributes). Clicking `Classic Pure-CSS Drill` removes `arcade-active`.
* **Cloudflare `_headers`:** `routes.rs` scopes the CSP override strictly to `/learn/play/cedar/*` so `/learn/play/index.html` and the other 3 drills stay at `script-src 'none'`. Only `Content-Security-Policy` uses `!` detach; non-CSP headers inherit from `/*` with zero duplicates. `Cache-Control` keeps `public, max-age=300, must-revalidate` without `immutable` (`integration.rs:468`, `471`).

```text
/*
  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()

/learn/play/cedar/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/assets/*
  Cache-Control: public, max-age=300, must-revalidate

/build-manifest.json
  Cache-Control: no-cache, must-revalidate
```

* **Dual SHA-256 SRI (`srx-site`):** `crates/srx-site` already depends on `srx-research`, which exposes `srx_research::sha256::sha256_bytes`. Add a small pure-Rust Base64 helper in `crates/srx-site/src/theme.rs` to compute `sha256-...` digests for both `boot.js` and `srx_arcade.wasm`. Emit one empty-body `<script type="module" src="/assets/arcade/boot.js?v=..." integrity="sha256-..." data-wasm-url="/assets/arcade/srx_arcade.wasm?v=..." data-wasm-integrity="sha256-..."></script>` strictly on `/learn/play/cedar/index.html`. `boot.js` passes `{ integrity: dataset.wasmIntegrity }` to `fetch()`.
* **Optional `--arcade-dir <dir>` CLI Flag:** Mirror `--release-manifest` in `crates/srx-site/src/cli.rs:76`. When omitted, `srx-site` builds with zero JS and zero WASM (`ARCADE_ENABLED_GAMES = &[]`). When supplied on `SiteTarget::Website`, `srx-site` copies `srx_arcade.wasm` and `boot.js` into `opts.out.join("assets/arcade")` and enables `ARCADE_ENABLED_GAMES = &["cedar"]`.
* **Manifest Compatibility (`manifest.rs`):** Keep `js_file_count` and `wasm_file_count` alongside `non_arcade_js_file_count`, `non_arcade_wasm_file_count`, `arcade_js_file_count`, `arcade_wasm_file_count`, `arcade_wasm_gzip_bytes`, and `arcade_boot_js_gzip_bytes`. Existing tests without `--arcade-dir` still assert `0`.
* **Route-Scoped Copy (`routes.rs` and `learn.rs`):** On Website `/learn/play/cedar/`, replace hardcoded `0 B JS · 0 B WASM` footer and pills (`routes.rs:506`, `learn.rs:387`, `686-687`) with truthful scoped copy when `--arcade-dir` is active. Keep non-arcade copy (`routes.rs:1457`, `1502`) truthful about scoped arcade routes.
* **CI Secret Isolation (`website.yml`):** Split `website.yml` into a secretless `build` job (builds WASM and static site, uploads artifact) and an artifact-only `deploy` job (holds `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`). Run post-deploy `curl` checks after the `build-manifest.json` `git_sha` propagation retry loop.

---

## Alternatives Considered

### Alternative A1: Static Zero-Backend `play.sharbh.dev` Subdomain

* **Pros:** Keeps `sharbh.dev` at `script-src 'none'` on every route without `_headers` detach.
* **Cons:** Splits SEO and referral links across two origins and requires extra DNS and Cloudflare Pages setup.
* **Decision Trade-Off:** Keep single-origin `sharbh.dev/learn/play/cedar/` to concentrate links and reuse existing `_headers` verification.

### Alternative A2: `play.sharbh.dev` with Cloudflare Workers and D1 Leaderboards

* **Pros:** Supports persistent accounts and global daily scoreboards.
* **Cons:** Adds backend ops, moderation, anti-cheat burden, and cookie/storage privacy cost.
* **Decision Trade-Off:** Keep zero-backend static hosting with deterministic UTC daily seeds and clipboard text rank summaries.

### Alternative B: Asset-Backed 3D Pipeline (glTF, PBR Maps, Recorded Audio)

* **Pros:** Supports pre-authored meshes and baked audio.
* **Cons:** Breaks the `<= 163_840 B` gzip budget, slows loads, and expands third-party IP license checks.
* **Decision Trade-Off:** Use procedural geometry and WebAudio oscillator cues for fast loads and clean-room `Apache-2.0` provenance.

### Alternative C: `Bevy` or `wgpu` Engine Dependencies

* **Pros:** Reuses mature ECS and cross-backend renderer abstractions.
* **Cons:** Emits `2` to `15 MiB` WASM, pulls many transitive crates into `cargo-deny`, and slows incremental CI.
* **Decision Trade-Off:** Use a zero-dependency pure-Rust command-buffer engine targeting WebGL2 (`<= 163_840 B` gzip).

### Alternative D: Putting WASM FFI Inside `crates/srx-arcade`

* **Pros:** Eliminates one small crate directory.
* **Cons:** Forces `unsafe_code = "deny"` across the whole game engine instead of one small leaf boundary.
* **Decision Trade-Off:** Split `srx-arcade` (`forbid`) from `srx-arcade-sys` (`deny`, `<= 200` SLOC).

### Alternative E: Shipping WASM on Both `sharbh.dev` and `sharbhdev.github.io/sharbh`

* **Pros:** Identical game UI on both origins.
* **Cons:** Breaks GitHub Pages `0 B` JS and `0 B` WASM docs posture and consumes the `32 MiB` archive cap.
* **Decision Trade-Off:** Ship WASM strictly on `sharbh.dev/learn/play/cedar/` and keep `gh-pages` pure HTML/CSS with links.

### Alternative F1: Storing All Trinity Games Inside `sharbh/crates/`

* **Pros:** Avoids cross-repository build aggregation later.
* **Cons:** Violates `AGENTS.md` §3 Trinity routing for Shulni and Prangri artifacts.
* **Decision Trade-Off:** Keep Shulni and Prangri games in `./shulni` and `./prangri`.

### Alternative F2: Three Separate Web Portals

* **Pros:** Isolates each repository deployment pipeline completely.
* **Cons:** Duplicates SSG, CSP, and domain ops because `./shulni` and `./prangri` have no web portal today.
* **Decision Trade-Off:** Defer submodule aggregation to Future Improvements with Active Pointer links today.

### Alternative G1: Hard Day-One Submodule WASM Compilation

* **Pros:** Executes live `.sn` compiler output immediately.
* **Cons:** Blocks launch on `v0.4.0` `sn-host` WASM codegen, which does not exist yet.
* **Decision Trade-Off:** Use Phase-1 verified `.sn` preset mirrors today and add live compilation in Phase 2.

### Alternative G2: Purely Thematic Games Without Code Proof

* **Pros:** Removes all policy mirror maintenance.
* **Cons:** Gives systems developers no inspectable Sharbh, Shulni, or Prangri invariants.
* **Decision Trade-Off:** Show clearly labeled `"Shulni .sn Policy Mirror"` snippets and `"pn-sbc ABI v1 Schema"` telemetry.

### Alternative H: Building All Four Titles Upfront

* **Pros:** Larger catalog on day one.
* **Cons:** Spends weeks before proving that short games drive repository stars and `srx` adoption.
* **Decision Trade-Off:** Ship Title 1 (`cedar`) under `<= 2_500` SLOC and gate Titles 2 to 4 on conversion.

### Alternative I: `AudioWorklet` with `SharedArrayBuffer`

* **Pros:** Streams sample-level Rust DSP on a dedicated audio thread.
* **Cons:** Requires `COOP` and `COEP` headers plus a second JS file.
* **Decision Trade-Off:** Use `boot.js` WebAudio oscillators triggered by 1-byte cue IDs with zero extra headers.

### Alternative J: WebGPU, Canvas2D Fallback, GPU Bitmap HUD, and `#r=` Replay in M1 and M2

* **Pros:** Broader visual features and ghost replay sharing on day one.
* **Cons:** Exceeds `<= 2_500` SLOC and `<= 4_096 B` `boot.js` budgets and adds context-switch teardown bugs.
* **Decision Trade-Off:** Ship one WebGL2 backend, DOM HUD, and text rank summary in M1 and M2. Defer extras to Future Improvements.

---

## Risks and Mitigations

| Risk | Failure Mode or Impact | Likelihood | Mitigation or Exit Trigger |
| :--- | :--- | :---: | :--- |
| Cloudflare `_headers` CSP append | `/learn/play/cedar/*` inherits `script-src 'none'` and blocks WASM. | Medium | Emit `! Content-Security-Policy` detach, assert section-scoped parsing in `verify.rs`, and run post-deploy `curl` checks. |
| Duplicate non-CSP headers | Browser sees repeated `X-Frame-Options` or `X-Content-Type-Options`. | Low | Omit non-CSP headers from `/learn/play/cedar/*` so rules inherit cleanly from `/*`. |
| `memory.grow` detachment | Stale JS `TypedArray` throws or reads zeros after heap growth. | Medium | Re-acquire `new DataView(wasm.memory.buffer)` before every frame read and write. |
| WebGL2 context loss | Blank canvas on GPU reset or background tab pressure. | Low | Listen for `webglcontextlost`, restore on `webglcontextrestored`, or remove `arcade-active` to show the pure-CSS drill. |
| Pre-GA scope creep | Polish work slows `v0.1.0` core ADE runtime crates. | Medium | Enforce `<= 2_500` SLOC in `cargo xtask arcade check` and require launch conversion before Title 2. |
| CI secret exposure in `website.yml` | Build step accesses Cloudflare deploy secrets. | Low | Split `website.yml` into secretless `build` and artifact-only `deploy` jobs. |

---

## Non-Functional Requirements

### Security and Privacy

* Track `0` `.js` files in Git (`git ls-files '*.js'` stays empty).
* Pin both `boot.js` and `srx_arcade.wasm` with `sha256-...` Subresource Integrity digests computed by `srx_research::sha256::sha256_bytes`.
* Keep `script-src 'none'; connect-src 'none'` on all `gh-pages` routes and all non-arcade `sharbh.dev` routes (including `/learn/play/index.html` and `/learn/play/{tokens,lattice,undo}/`).
* Enforce `Permissions-Policy: camera=(), microphone=(), geolocation=()`, zero inline scripts, zero `style="` attributes, zero cookies, zero Web Storage, and zero external requests.
* Note: `/downloads/` remains a separate pre-existing release surface; `arcade` adds zero write paths or user uploads.

### Performance and Determinism

* Payload caps: `<= 163_840 B` gzip `.wasm` for M1 and M2, `<= 512_000 B` gzip hard cap for future Titles 1 to 4, `<= 4_096 B` gzip `boot.js`, and `<= 5_120 B` `GLSL ES 3.00`.
* Startup: shader compile completes during a short Foundry Ignition transition (`< 600 ms` target); mesh generation completes in `< 10 ms`.
* Runtime: target 60 to 120 fps with dynamic scaling (`0.75` to `1.0`, `DPR <= 2.0`), fixed 60 Hz integer-tick simulation, and `0 Hz` idle when paused or hidden.
* Determinism: `srx-site` output trees stay bit-for-bit identical across repeated builds (`integration.rs:73-115`).

### Accessibility and Rollback

* Enforce `brand/tokens.toml` contrast floors (`>= 4.5:1` text, `>= 3.0:1` graphics, `>= 7.0:1` `hc-dark`), non-color silhouettes and labels, Machado `ΔE_OK >= 0.12`, `max_flash_hz <= 3`, `aria-live="polite"`, `X`/`` ` `` X-Ray shortcut, `Esc` focus release, and `prefers-reduced-motion`.
* Keep the classic pure-HTML/CSS drill in normal DOM behind `arcade-active` progressive enhancement.
* Roll back by deploying without `--arcade-dir` or via Cloudflare Pages deployment rollback.

---

## Additional Resources

* [Concept Brief](./sharbh.md) — Sharbh product posture and goals.
* [Unified Web Platform](./portal.md) — `srx-site` two-target architecture and CI deploy pipelines.
* [Brand System](./brand.md) and [Iconography](../brand/ICONOGRAPHY.md) — Tokens, Safety Capsules, and CVD rules.
* [Shulni Theme](../brand/themes/shulni.toml) and [Prangri Theme](../brand/themes/prangri.toml) — Trinity accent palettes.
* [Sandbox Spec](../specs/sandbox.md), [Kernel Spec](../specs/kernel.md), [Collab Spec](../specs/collab.md), and [Surfaces Spec](../specs/surfaces.md) — Normative invariants.

---

## Future Improvements

* **Titles 2 to 4 (`undo`, `tokens`, `lattice`):** Add `CAS: CHRONO SHIFT`, `TOKEN: OVERDRIVE`, and `TRISHULA: CONTAINMENT` after Title 1 conversion validation (`<= 512_000 B` gzip combined).
* **Submodule Aggregation (`srx-sn-arcade` and `srx-pn-arcade`):** Trigger when `SharbhDev/shulni` or `SharbhDev/prangri` publishes its first playable crate. Mount signed WASM cartridge artifacts under `sharbh.dev/learn/play/{shulni,prangri}/*` with zero Track A coupling.
* **WebGPU Backend and Canvas2D Fallback:** Add WGSL parity shaders only after profiling shows WebGL2 limits on target laptops.
* **Live `.sn` Compilation (`v0.4.0` `sn-host`):** Compile player-edited `.sn` rules in-browser.
* **Direct `pn-sbc` Link:** Share display-list telemetry structs directly when `srx-arcade` links `pn-sbc`.
* **Stateless `#r=` Ghost Replay:** If added later, encode discrete integer-tick events only (`tick: u32`, `lane: u8`, `action: u8`), cap fragment length at `<= 512` chars and `decoded_ticks <= 18_000`, and label checksums as non-anti-cheat FNV-64 integrity checks.
* **Offline `export-itch` ZIP and Rank Card PNG:** Package `index.html`, `boot.js`, `srx_arcade.wasm`, and `arcade.css` via `crates/srx-xtask/src/package/mod.rs:759` (`create_zip`). Keep inline SVG free of `<style>` and `style="` attributes for Safari compatibility.

---

## Detailed Implementation Plan

Existing files use relative Markdown links. New files use repository-relative paths. Zero production code appears here.

### Target Files to Create and Modify

#### M0: Governance, Compiling Stub Crates, Site Airlock, and Secretless CI

1. **`adr/0013-arcade.md` (Create)**
   * **Type / Scope:** Architecture Decision Record (`ADR-0013`).
   * **Proposed Changes:** Record the standalone `srx-arcade` and `srx-arcade-sys` split, 6-export WebGL2 ABI, `/learn/play/cedar/*` CSP detach, Trinity ownership, and Stage 8 MVA cuts.
2. **[adr/README.md](../adr/README.md), [design/portal.md](./portal.md), [README.md](../README.md), [CONTRIBUTING.md](../CONTRIBUTING.md), [SUPPORT.md](../SUPPORT.md), and [dossiers/README.md](../dossiers/README.md) (Modify)**
   * **Type / Scope:** Indexes and synchronized doc counts.
   * **Proposed Changes:** Update manual `ADR-0013` tables in `adr/README.md` (`13` ADRs). Amend 9 `0 B JS` lines in `design/portal.md` (`L16, 19, 63, 83, 207, 238, 260, 285, 326`) to note the `/learn/play/cedar/*` airlock. Confirm `design/README.md:31` already lists `arcade.md`. Run `cargo xtask docs sync` to update synchronized counts in `README.md`, `CONTRIBUTING.md`, `SUPPORT.md`, and `dossiers/README.md`.
3. **[Cargo.toml](../Cargo.toml) (Modify)**
   * **Type / Scope:** Root workspace manifest.
   * **Proposed Changes:** Add `"crates/srx-arcade"` and `"crates/srx-arcade-sys"` to `[workspace].exclude`. Keep the `38 + 3 + 0 + 3 = 44` count frozen.
4. **[crates/srx-xtask/src/validate.rs](../crates/srx-xtask/src/validate.rs) and [crates/srx-verify/src/bench.rs](../crates/srx-verify/src/bench.rs) (Modify)**
   * **Type / Scope:** Safety allowlists.
   * **Proposed Changes:** Add `"srx-arcade-sys"` to `UNSAFE_DENY_ALLOWLIST` (`validate.rs:89-95`) and `ALLOWED_UNSAFE_LEAF_CRATES` (`bench.rs:41-47`).
5. **`crates/srx-arcade/Cargo.toml`, `crates/srx-arcade/Cargo.lock`, `crates/srx-arcade/src/lib.rs`, `crates/srx-arcade/src/boot.rs` (Create)**
   * **Type / Scope:** Standalone pure-Rust compiling stub crate (`[workspace]` empty, `version = "0.0.1"`, `publish = false`, `edition = "2024"`, `rust-version = "1.92.0"`, `license = "MIT"`, `unsafe_code = "forbid"`, `rust_2018_idioms = "deny"`, `await_holding_lock = "deny"`, `unwrap_used = "deny"`, `expect_used = "deny"`, `undocumented_unsafe_blocks = "deny"`, `0` external deps).
   * **Proposed Changes:** Export minimal `ArcadeEngine`, `ArcadeHeader`, and `render_boot_js() -> String` stubs so CI passes in M0 before M1 implementation.
6. **`crates/srx-arcade-sys/Cargo.toml`, `crates/srx-arcade-sys/Cargo.lock`, `crates/srx-arcade-sys/src/lib.rs` (Create)**
   * **Type / Scope:** Standalone WASM FFI leaf stub crate (`[workspace]` empty, `crate-type = ["cdylib", "rlib"]`, `unsafe_code = "deny"`, `<= 200` SLOC, `0` external deps, `srx-arcade = { path = "../srx-arcade" }` with no inline `version`, `[profile.release]` with `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`, plus matching lints).
   * **Proposed Changes:** Wrap `Mutex<Option<ArcadeEngine>>` and expose the 6 `extern "C"` ABI exports with `// SAFETY:` comments within 8 lines.
7. **`crates/srx-xtask/src/arcade.rs` (Create), [crates/srx-xtask/src/lib.rs](../crates/srx-xtask/src/lib.rs) (Modify), and [crates/srx-xtask/src/main.rs](../crates/srx-xtask/src/main.rs) (Modify)**
   * **Type / Scope:** Pure-Rust arcade build and check commands.
   * **Proposed Changes:** Export `pub mod arcade;` in `lib.rs` and dispatch in `main.rs`. Implement `cargo xtask arcade build [--out-dir target/arcade]` (compiles `srx-arcade-sys` for `wasm32-unknown-unknown --release`, copies `srx_arcade_sys.wasm` to `target/arcade/srx_arcade.wasm`, writes `target/arcade/boot.js`) and `cargo xtask arcade check` (counts non-test SLOC against `2_500` and `200`, checks gzip sizes against `163_840`, `512_000`, and `4_096`, and checks GLSL `<= 5_120`).
8. **[crates/srx-site/Cargo.toml](../crates/srx-site/Cargo.toml) (Read-only check), [crates/srx-site/src/cli.rs](../crates/srx-site/src/cli.rs) (Modify), [crates/srx-site/src/lib.rs](../crates/srx-site/src/lib.rs) (Modify), [crates/srx-site/src/theme.rs](../crates/srx-site/src/theme.rs) (Modify), [crates/srx-site/src/routes.rs](../crates/srx-site/src/routes.rs) (Modify), [crates/srx-site/src/learn.rs](../crates/srx-site/src/learn.rs) (Modify), `crates/srx-site/assets/arcade.css` (Create)**
   * **Type / Scope:** Static site generator airlock and progressive-enhancement UI.
   * **Proposed Changes:**
     * `cli.rs`: Add optional `--arcade-dir <dir>` to `BuildOptions` and `CheckOptions`, mirroring `--release-manifest`.
     * `lib.rs` and `theme.rs`: Pass `SiteTarget` and `arcade_dir` into `write_theme_and_assets`. On `SiteTarget::Website` with `--arcade-dir`, copy `srx_arcade.wasm` and `boot.js` into `opts.out.join("assets/arcade")`. Compute `sha256-...` SRI using `srx_research::sha256::sha256_bytes` and a tiny pure-Rust Base64 helper.
     * `routes.rs`: Emit scoped `_headers` detaching only `! Content-Security-Policy` on `/learn/play/cedar/*` (no duplicate non-CSP headers, no `blob: data:`, add `Permissions-Policy`). Inject `assets/arcade.css` and one empty-body SRI `<script>` strictly on Website `/learn/play/cedar/index.html` when `--arcade-dir` is active. Update footer (`L506`) and homepage copy (`L1457`, `L1502`). Preserve `app.sharbh.dev` link notes.
     * `learn.rs` and `arcade.css`: Add `SiteTarget` and `arcade_enabled` to `render_drill`. Gate with `ARCADE_ENABLED_GAMES = &["cedar"]`. Render the normal-DOM classic drill unchanged and add `#arcade-root` canvas, DOM HUD, `Ignite Vault`, `Classic Pure-CSS Drill`, `Copy Rank Summary`, and `X` X-Ray Blueprint drawer. Update telemetry pills on Website `/learn/play/cedar/` (`L387`, `L686-687`).
9. **[crates/srx-site/src/verify.rs](../crates/srx-site/src/verify.rs) (Modify), [crates/srx-site/src/manifest.rs](../crates/srx-site/src/manifest.rs) (Modify), and [crates/srx-site/tests/integration.rs](../crates/srx-site/tests/integration.rs) (Modify)**
   * **Type / Scope:** Verifier, manifest schema, and integration tests.
   * **Proposed Changes:** Update `walk_out` to accept `root: &Path` and count `.js`, `.mjs`, and `.wasm` split into non-arcade vs `assets/arcade/`. Add section-scoped `_headers` parser, multi-segment `is_arcade_route`, exact single-`<script>` + empty-body + real-file SHA-256 SRI check, and `check_duplicate_keyframes` on `assets/arcade.css`. Keep `check_public_jargon_text` and `prx` scans active on arcade pages. Add arcade fields to `BuildManifest`. Add 6 negative security tests (rogue `.js` outside `assets/arcade/`, tampered SRI, inline script body, missing `! Content-Security-Policy`, JS/WASM on `gh-pages`, oversized `.wasm`). Update `integration.rs:236-237` for `--arcade-dir` website mode while preserving `:468` (`must-revalidate`) and `:471` (`!immutable`).
10. **[.github/workflows/docs.yml](../.github/workflows/docs.yml) and [.github/workflows/website.yml](../.github/workflows/website.yml) (Modify)**
    * **Type / Scope:** CI and deployment workflows.
    * **Proposed Changes:** In `docs.yml`, run `cargo-deny-action@v2` for `crates/srx-arcade/Cargo.toml` and `crates/srx-arcade-sys/Cargo.toml` in `supply-chain` (no Rust build needed). In `site-check`, add `Swatinem/rust-cache@v2`, `wasm32-unknown-unknown`, `fmt`, `clippy` (host and `wasm32`), `test`, `cargo xtask arcade build`, `cargo xtask arcade check`, and `site check --arcade-dir target/arcade`. In `website.yml`, add `crates/srx-arcade/**` and `crates/srx-arcade-sys/**` path filters. Split `website.yml` into secretless `build` and artifact-only `deploy`. Verify staged assets exist before deploy. Run `curl -sSI` header and HTTP 200 checks after the `build-manifest.json` `git_sha` propagation retry loop.

#### M1: Shared WebGL2 Procedural Engine (`crates/srx-arcade` and `crates/srx-arcade-sys`)

11. **`crates/srx-arcade/src/math.rs`, `mesh.rs`, `shaders.rs`, `protocol.rs`, `boot.rs` (Modify/Create)**
    * **Type / Scope:** Pure-Rust WebGL2 engine core (`<= 1_300` non-test SLOC).
    * **Proposed Changes:** Implement `Vec3`/`Mat4`, fixed 60 Hz clock, `SplitMix64` daily seed, procedural corridor/trishula/prism/octahedron/torus/shard meshes with `gl.LINES` edge indices, `GLSL ES 3.00` shaders (`<= 5_120 B`), `#[repr(C)]` `ArcadeHeader` and render commands, and `boot.rs` JS emitter (`<= 4_096 B` gzip) with `memory.grow` guard, WebAudio synth cues, keyboard/mouse/Gamepad input, `arcade-active` progressive toggle, and clipboard rank summary.
12. **`crates/srx-arcade-sys/src/lib.rs` (Modify)**
    * **Type / Scope:** Complete 6-export FFI leaf (`<= 200` SLOC).
    * **Proposed Changes:** Wire the 6 exports to the real `ArcadeEngine` and verify `// SAFETY:` comments stay within 8 lines.

#### M2: Title 1 (`CEDAR: BREACH`)

13. **`crates/srx-arcade/src/cedar.rs` (Create)**
    * **Type / Scope:** Playable 2 to 4 minute 4-wave game (`<= 1_000` non-test SLOC; combined M1 and M2 `<= 2_500` SLOC).
    * **Proposed Changes:** Implement the 3-lane vault corridor, 100 HP Vault Integrity, Focus meter, all 6 payload types, Wave 3 `⚠ TN` / `Inv 4` / clickjack veil, Wave 4 3-choice verified `.sn` preset selector, scoring formula, `S+` to `D` grades, and DOM HUD state snapshot for `boot.js`.

### Verification Plan

* **WASM Build and Budget Checks:**
  * Run `cargo xtask arcade build` and `cargo xtask arcade check` (enforces `<= 2_500` non-test SLOC, `<= 200` SLOC in `srx-arcade-sys`, `<= 163_840 B` gzip `.wasm`, `<= 4_096 B` gzip `boot.js`, `<= 5_120 B` GLSL).
* **Unit and Integration Tests:**
  * Run `cargo test --manifest-path crates/srx-arcade/Cargo.toml` (tests `SplitMix64` daily seed determinism, `ArcadeHeader` offsets, `GLSL` size cap, `cedar.rs` verdict/scoring invariants, Wave-4 `.sn` preset transitions, and CVD contrast `ΔE_OK >= 0.12`).
  * Run `cargo test --manifest-path crates/srx-arcade-sys/Cargo.toml` (tests all 6 ABI exports and return codes `0` to `3`).
  * Run `cargo test --manifest-path crates/srx-site/Cargo.toml` (tests dual-mode `--arcade-dir`, 6 negative security tests, `_headers` section parsing, SRI match, bit-for-bit determinism, and `mermaid_sugiyama_compiles_all_repo_flowcharts_with_zero_overlap` at `integration.rs:715`).
* **Formatting, Lints, Supply Chain, and Safety Audits:**
  * Run `cargo fmt --manifest-path crates/srx-arcade/Cargo.toml --check` and repeat for `crates/srx-arcade-sys`, `crates/srx-site`, and `crates/srx-xtask`.
  * Run `cargo clippy --manifest-path crates/srx-arcade/Cargo.toml --all-targets -- -D warnings` and repeat for `crates/srx-arcade-sys` (host and `--target wasm32-unknown-unknown`), `crates/srx-site`, and `crates/srx-xtask`.
  * Run `cargo deny --config deny.toml --manifest-path crates/srx-arcade/Cargo.toml check` and repeat for `crates/srx-arcade-sys/Cargo.toml`.
  * Run `cargo xtask validate`, `cargo xtask version check`, `cargo xtask docs check`, `cargo xtask track check`, `cargo run -p srx-verify -- miri --audit-safety --workspace . --json`, and `test -z "$(git ls-files '*.js')"`.
* **End-to-End Site and Browser Checks:**
  * Run `SRX_NO_PREBUILT=1 cargo xtask site check --verify-target gh-pages --verify-target website --mode slim` and `--mode full` (both without `--arcade-dir` and with `--arcade-dir target/arcade`).
  * Verify `sharbh.dev/learn/play/cedar/` manually in Chrome, Firefox, and Safari: WebGL2 start, `AudioContext` gesture gate, `X` X-Ray drawer, `Esc` focus release (WCAG 2.1.2), `Classic Pure-CSS Drill` toggle, JS-disabled rendering, and `prefers-reduced-motion`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` policy semantics define the containment drills inside `CEDAR: BREACH`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` capability separation models the route-scoped WebAssembly airlock. |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | `baseline` | [security](../research/security.md) | AgentDojo supplies indirect-injection baselines for interactive game scenarios. |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | `threat` | [security](../research/security.md) | Indirect prompt injection motivates strict `script-src 'none'` on docs pages. |

---

<!-- Provenance: Remediated from 5-stage architectural review to Stage 8 MVA. -->
