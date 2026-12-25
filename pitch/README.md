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

<!-- srx:sync:start:pitch_readme_media -->
Download the signed `.pptx`, `.pdf`, `.mp4`, `.m4a`, `.opus`, `.vtt`, and checksum assets from [`pitch-v0.0.1-r5`](https://github.com/SharbhDev/sharbh/releases/tag/pitch-v0.0.1-r5) (`SHA256SUMS` digest `a2999564e6a4`). Audio provenance: Kokoro-82M INT8 (Apache-2.0) local neural narration.

https://github.com/user-attachments/assets/2a4a2815-9c7b-4dc9-84e3-d514aa394561

<p align="center">
  <a href="https://sharbh.dev/assets/pitch/media/e6c770862c7c1d597bf72bff3560aee0c7462ed892a448ab8686f4f2d5f50e5d-sharbh-pitch.mp4"><strong>Watch 1080p Video (.mp4)</strong></a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/e0dff8329416279f8a1897751463cd28f692e37aa78b7cb9ad51c85080869ce1-sharbh-pitch.m4a">Listen Audio (.m4a)</a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/5b2476879917d1fc8ca918a0b954556b4528fdc51aea4d663723eb21867bcaa9-sharbh-pitch.opus">Listen Audio (.opus)</a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/a9dce047d506b00d11a0448f23cffbc004b9811a41da9e558de4e7d791436054-captions.vtt">Captions (.vtt)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/sharbh-pitch-0.0.1.pptx">PowerPoint (.pptx)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/sharbh-pitch-0.0.1.pdf">Tagged PDF (.pdf)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/SHA256SUMS">SHA256SUMS</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/SHA256SUMS.sig">SHA256SUMS.sig</a> &middot;
  <a href="https://sharbh.dev/investors/">Interactive Web Deck</a>
</p>

### Slide Gallery (Adaptive Light & Dark SVGs)

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-01-light.svg" /><img alt="Slide 01: Vision — One local-first Rust workspace for isolated code agents" src="./assets/slide-01.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-02-light.svg" /><img alt="Slide 02: Problem — Fragmented agent stacks leak secrets, memory, and trust" src="./assets/slide-02.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-03-light.svg" /><img alt="Slide 03: Architecture — Single-hop Cedar gate, OS sandbox, and credential proxy" src="./assets/slide-03.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-04-light.svg" /><img alt="Slide 04: Verification — Deterministic checks and blind holdout tests stop false passes" src="./assets/slide-04.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-05-light.svg" /><img alt="Slide 05: Performance Targets — Microkernel budgets replace heavy browser runtimes" src="./assets/slide-05.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-06-light.svg" /><img alt="Slide 06: Current Evidence — Live srx scan, srx wrap, and srx demo offline proofs" src="./assets/slide-06.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-07-light.svg" /><img alt="Slide 07: Commercial Model — Open Apache-2.0 runtime plus self-hosted enterprise bundles" src="./assets/slide-07.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-08-light.svg" /><img alt="Slide 08: Go-to-Market — Audit with srx scan, confine with srx wrap, and prove with srx demo" src="./assets/slide-08.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-09-light.svg" /><img alt="Slide 09: Milestones — Evidence-gated checkpoints before expansion" src="./assets/slide-09.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="./assets/slide-10-light.svg" /><img alt="Slide 10: Sharbh Labs — 90/10 priority with stop-loss gates for Prangri and Shulni" src="./assets/slide-10.svg" width="720" /></picture></p>

<!-- srx:sync:end:pitch_readme_media -->

Verify `SHA256SUMS` against `.srx/allowed_signers` before use:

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
6. **Current Evidence** (`traction_honest`, `Shipped 0.0.1`) — Live `srx scan`, `srx wrap`, and `srx demo` offline proofs plus clean-room audits at `0.0.1`.
7. **Commercial Model** (`business_model`, `Target Model — Pre-Revenue`) — Open `Apache-2.0` runtime plus self-hosted enterprise bundles.
8. **Go-to-Market** (`business_model`, `Target Model — Pre-Revenue`) — Audit with `srx scan`, confine agents with `srx wrap`, and prove with `srx demo` before enterprise pilots.
9. **Milestones** (`traction_honest`, `Target Budget`) — Evidence-gated checkpoints before expansion.
10. **Sharbh Labs** (`labs_trinity`, `Gated R&D`, anchor `#labs`) — `90/10` priority with stop-loss gates for `Prangri` and `Shulni`.

## Contact

Send informational questions to `investors@sharbh.dev`. Do not send source code, API keys, or confidential data to this address.
