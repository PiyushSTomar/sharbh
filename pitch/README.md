# Sharbh Trinity Pitch Source (`pitch/`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active
* **Date:** 2026-12-23
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Pitch Design](../design/pitch.md) | [Concept Brief](../design/sharbh.md) | [Business Model](../design/business.md) | [Venture Readiness](../design/venture.md) | [Diligence Guide](../design/diligence.md) | [Sovereignty Defense](../design/sovereignty.md)

> [!NOTE]
> Informational thesis only. This folder does not offer or sell securities. At version `0.0.1`, Sharbh is pre-revenue and pre-incorporation under single-project ownership.

> [!IMPORTANT]
> **Legal Scope Note:** Automated checks in this repository are software checks only. They are not legal advice.

## Web Deck

Open the zero-JS slide deck and `16:9` print view at [sharbh.dev/investors/](https://sharbh.dev/investors/).

## Published Release

Download the signed `.pptx`, `.pdf`, `.mp4`, `.m4a`, `.opus`, `.vtt`, and checksum assets from [pitch-v0.0.1-r4](https://github.com/SharbhDev/sharbh/releases/tag/pitch-v0.0.1-r4). Verify `SHA256SUMS` against `.srx/allowed_signers` before use:

```text
ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@sharbh -n file -s SHA256SUMS.sig < SHA256SUMS
```

## Source Files

* [`deck.yaml`](./deck.yaml) — Canonical `10`-slide deck definition across `6` fixed layouts.
* [`script.yaml`](./script.yaml) — Canonical narration script and WebVTT captions matched 1:1 to `deck.yaml`.
* [`release.yaml`](./release.yaml) — Signed GitHub Release manifest that pins the active pitch media set.
* [`assets/slide-01.svg`](./assets/slide-01.svg) through [`assets/slide-10.svg`](./assets/slide-10.svg) — Geometric `Register A` diagrams with zero embedded scripts or external URLs.

Git history stores text and small geometric SVGs only. Binary `.pdf`, `.pptx`, audio, video, and font files are excluded from Git by `cargo xtask validate`.

## Build and Media Commands

Run `crates/srx-pitch` through `cargo xtask pitch`:

```text
cargo xtask pitch check
cargo xtask pitch stage-fonts --cache-dir .srx/pitch-cache/fonts
cargo xtask pitch build --out-dir dist/pitch
cargo xtask pitch script-sheet --out dist/pitch/recording-guide.md
cargo xtask pitch synth-audio --out-dir .srx/pitch-cache/audio --model .srx/pitch-cache/kokoro/kokoro-v1.0.int8.onnx --voices .srx/pitch-cache/kokoro/voices-v1.0.bin --voice am_michael
cargo xtask pitch render-media --audio-dir .srx/pitch-cache/audio --out-dir dist/pitch/media
cargo xtask pitch package-release --version 0.0.1 --revision 1 --audio-dir .srx/pitch-cache/audio --narration-source "Kokoro-82M INT8 (Apache-2.0) local neural narration" --out-dir dist/pitch/release --write-manifest dist/pitch/release/release.yaml
cargo xtask pitch verify-release --dir dist/pitch/release
```

## Narration Audio and Rollback

* Provide founder voice clips or synthesize locally with open-weight `Kokoro-82M` INT8 (`Apache-2.0`) via `cargo xtask pitch synth-audio`.
* Disclose the active audio provenance using `--narration-source` when packaging a release.
* Name clips `<slide_id>-<sha12>.wav` (or `<slide_id>.wav`, `.m4a`, `.flac`).
* Run `cargo xtask pitch script-sheet` to print exact `script_sha256` digests and target durations.
* Keep `.pptx` and `.pdf` on signed GitHub Releases (`pitch-v<VERSION>-r<N>`).
* Serve only `.mp4`, `.m4a`, `.opus`, `.vtt`, and `.png` posters (`<= 8 MiB` each) from Cloudflare Pages.
* Revert `pitch/release.yaml` with `git revert <commit>` and push to `main` to roll back a release.

## Slide Index

1. **Vision** (`hero_split`, `Product Concept`) — One local-first Rust workspace for isolated code agents.
2. **Problem** (`problem_grid`, `Shipped 0.0.1`) — Fragmented agent stacks leak secrets, memory, and trust.
3. **Architecture** (`architecture_flow`, `Product Concept`) — Single-hop policy gate, OS sandbox, and credential proxy.
4. **Verification** (`architecture_flow`, `Product Concept`) — Deterministic checks and blind holdout tests stop false passes.
5. **Performance Targets** (`traction_honest`, `Target Budget`) — Microkernel budgets replace heavy browser runtimes.
6. **Current Evidence** (`traction_honest`, `Shipped 0.0.1`) — Public specs, clean-room audits, and verified literature at `0.0.1`.
7. **Commercial Model** (`business_model`, `Target Model — Pre-Revenue`) — Open `Apache-2.0` runtime plus self-hosted enterprise bundles.
8. **Go-to-Market** (`business_model`, `Target Model — Pre-Revenue`) — Bottom-up CLI adoption into regulated enterprise pilots.
9. **Milestones** (`traction_honest`, `Target Budget`) — Evidence-gated checkpoints before expansion.
10. **Sharbh Labs** (`labs_trinity`, `Gated R&D`, anchor `#labs`) — `90/10` priority with stop-loss gates for `Prangri` and `Shulni`.

## Contact

Send informational questions to `investors@sharbh.dev`. Do not send source code, API keys, or confidential data to this address.
