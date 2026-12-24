# ADR-0013: Procedural 3D Developer Arcade (`srx-arcade`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-22
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9

## Context

Sharbh needs short interactive games on `sharbh.dev/learn/play/cedar/` that teach real Cedar containment invariants and attract developers organically. Heavy engines (`Bevy`, `wgpu`, `wasm-bindgen`) violate the zero-dependency policy, exceed payload budgets, and require tracked `.js` files.

## Decision

1. **Standalone Excluded Crate Split:** Add `crates/srx-arcade` (`unsafe_code = "forbid"`, `0` external crates) and `crates/srx-arcade-sys` (`unsafe_code = "deny"`, `<= 200` SLOC, `0` external crates) to root `[workspace].exclude`. The core `38 + 3 + 0 + 3 = 44` runtime crate partition stays unchanged.
2. **Safety Allowlists:** Register `srx-arcade-sys` in `UNSAFE_DENY_ALLOWLIST` (`crates/srx-xtask/src/validate.rs`) and `ALLOWED_UNSAFE_LEAF_CRATES` (`crates/srx-verify/src/bench.rs`). Require `// SAFETY:` comments within 8 lines of every `unsafe` block. Store engine state in `std::sync::Mutex<Option<ArcadeEngine>>`.
3. **Stage 8 Minimum Viable Architecture (MVA):** Ship one **WebGL2** backend (`GLSL ES 3.00`, `<= 5_120 B`), semantic HTML and CSS DOM HUD reusing `assets/site.css` tokens, lightweight WebAudio oscillator cues, keyboard/mouse and optional standard Gamepad input, `SplitMix64` UTC daily seeds, and clipboard Foundry Rank Summary text. Cap M1 and M2 at `<= 2_500` non-test SLOC, `<= 163_840 B` gzip `.wasm` (`512_000 B` hard cap), and `<= 4_096 B` gzip `boot.js`.
4. **Six-Export Command-Buffer ABI:** Expose `arcade_init`, `arcade_resize`, `arcade_tick`, `arcade_render`, `arcade_cmd_ptr`, and `arcade_input_ptr` with a `#[repr(C)]` `ArcadeHeader` and explicit return codes (`0` to `3`). Generate `boot.js` inside `crates/srx-arcade/src/boot.rs` using `core::mem::offset_of!`.
5. **Route-Scoped Security Airlock:** Enable 3D WASM only on `sharbh.dev/learn/play/cedar/*` when `--arcade-dir <dir>` is passed to `srx-site`. Keep all other `sharbh.dev` routes and all of `sharbhdev.github.io/sharbh` at `0 B` JS and `0 B` WASM with `script-src 'none'`. Detach only `! Content-Security-Policy` in Cloudflare `_headers` and pin both `boot.js` and `srx_arcade.wasm` with `sha256-...` SRI digests via `srx_research::sha256::sha256_bytes`.
6. **Progressive Enhancement:** Render the classic pure-HTML/CSS drill in normal DOM (no `<noscript>`). Hide it via class `arcade-active` only after WebGL2 starts.
7. **Trinity Ownership:** Keep Sharbh ADE games in `sharbh`. Keep future Shulni (`srx-sn-arcade`) and Prangri (`srx-pn-arcade`) games in [SharbhDev/shulni](https://github.com/SharbhDev/shulni) and [SharbhDev/prangri](https://github.com/SharbhDev/prangri) with zero Track A dependency.
8. **CI Secret Isolation:** Split `.github/workflows/website.yml` into a secretless `build` job and an artifact-only `deploy` job.

## Trade-offs

* **Single WebGL2 backend:** Drops WebGPU and Canvas2D failover to stay under `<= 2_500` SLOC; the normal-DOM pure-CSS drill handles WebGL2 failure.
* **DOM HUD and synth cues:** Avoids custom GPU bitmap fonts, PCM synthesis, and `COOP`/`COEP` headers at the cost of HTML overlay layout over `<canvas>`.
* **Deferred replay and submodule aggregation:** Defers `#r=` ghost replay, PNG export, `export-itch`, and submodule game compilation until Title 1 (`cedar`) validates developer conversion.

## Alternatives Considered

* **Origin-isolated `play.sharbh.dev` (static or Workers/D1):** Splits SEO links or adds backend ops and moderation cost.
* **`Bevy` or `wgpu`:** Exceeds `<= 163_840 B` gzip and expands `cargo-deny` surface.
* **Whole-crate `unsafe_code = "deny"`:** Weakens safety checks across the entire engine instead of one `<= 200` SLOC leaf.
* **WASM on GitHub Pages:** Violates `0 B` JS and `0 B` WASM docs posture and eats the `32 MiB` cap.

## Exit Trigger

Promote Titles 2 to 4 (`undo`, `tokens`, `lattice`) only after `CEDAR: BREACH` shows positive developer referral metrics. Trigger WebGPU only if profiling shows WebGL2 limits on target laptops. Trigger submodule aggregation when `SharbhDev/shulni` or `SharbhDev/prangri` publishes its first playable crate.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` policy semantics define the containment invariants taught in `CEDAR: BREACH`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` capability separation models the route-scoped security airlock for 3D WASM. |
| [`2406.13352v3`](https://arxiv.org/abs/2406.13352v3) | `baseline` | [security](../research/security.md) | AgentDojo provides an indirect-injection baseline for security drill scenarios. |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | `threat` | [security](../research/security.md) | Indirect prompt injection motivates strict `script-src 'none'` isolation on docs routes. |

## Cross-References

* [Arcade Design Document](../design/arcade.md)
* [Unified Web Platform Design](../design/portal.md)
* [Workspace Rules](../AGENTS.md)
