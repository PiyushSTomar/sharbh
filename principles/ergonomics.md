# P-14: Sensible Defaults, Calm UX, and Universal Accessibility

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Precedence:** Rank 4 — Human Experience
* **Scope:** Zero-config safe-basin utility, progressive disclosure, calm deterministic tiling, `UndoToast`, `AccessKit`, WCAG, and `cvd_safe` contrast.
* **References:** [Principles Index](./README.md) | [Design Brief](../design/principles.md) | [Sensible Defaults](../features/defaults.md) | [Visual Design System](../brand/DESIGN.md)

---

## 1. Normative Rule

Sharbh works immediately and safely with zero configuration files, zero Docker, and zero cloud accounts. Interfaces stay calm, keyboard-first, deterministic, and accessible across desktop, terminal, web, mobile, tablet, and TV surfaces.

* **Zero-config safe-basin utility:** Boot straight into a productive fail-closed basin (`PairXp`, OS sandbox, `AirgapLocal`) for reading, editing, terminal multiplexing, and local diffs on freshly cloned repos without setup ceremonies.
* **Progressive disclosure:** Show core controls first. Reveal advanced Task DAGs, `Cedar` editors, `WASI` extensions, and cluster burst controls on demand.
* **Calm deterministic layout:** Use predictable tiling panes (`ThreadFirst` to `IdeFull`), motionless status glyphs, turn-scoped diff reviews, and `10 s` `UndoToast` rollbacks. Honor `NO_COLOR`, `TERM=dumb` (ASCII fallback), `SSH_CONNECTION`, `EDITOR`, `XDG_*`, and OS `reduced_motion` flags (`0 ms` animations, `<= 3 Hz` flash limit).
* **Universal accessibility:** Double-buffer screen-reader updates (`AccessKit` `0 ms` input flush, `10–15 Hz` stream coalescing). Meet WCAG contrast floors (`>= 4.5:1` standard, `>= 7.0:1` high-contrast) and color-vision-deficiency separability (`ΔE_OK >= 0.12` across protanopia, deuteranopia, and tritanopia). Never encode safety state with color alone.
* **Local-feedback gate:** Do not promote a strict quality rule into a blocking CI gate until a fast local check gives actionable remediation.

## 2. Mechanism and Current Bindings

* **Owned crates (`>= 2`):** `srx-icons`, `srx-tui`, `srx`, `srx-kit`, `srx-ui`, `srx-mobile`, and `srx-web`.
* **Design tokens:** `brand/themes/*.toml` and `brand/tokens.toml` drive 10 theme families (`22` dark/light themes) composed with `cvd_safe` and `auto_hc`, generated into `brand/generated/tokens.rs`.
* **Current bindings:** `Lucide` (`ISC`) monochrome UI icons; native OS fonts (`0 B` bundled font binaries); `srx config show --defaults` provenance viewer; `Safety Capsule` bracketed text markers in terminals.
* **Out-of-scope / owned elsewhere:** Tighten-only `ConfigLayer` monotonicity lives in `P-02`; cryptographic consent receipts live in `P-03`; rendering-host selection lives in `P-12`.

## 3. Enforcement Gates

| Gate | Status | Owner / Check |
| :--- | :--- | :--- |
| Brand tokens, WCAG contrast, Machado CVD check, and `G13` post-RGB565 `C8` LUT audit | Live | `crates/srx-docgen/tests/brand_tokens.rs` (`cargo xtask docs check`) and `prangri/wave2/sbc` |
| `srx-tui` layout and `NO_COLOR` / ASCII fallback | Live | `crates/srx-tui/` and `crates/srx-icons/` tests |
| `AccessKit` cadence, interactive flush latency, and `38`-signal parity | Live | `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-drive/tests/def_005.rs` (`DEF-005` closed) |
| Mobile, Tablet, TV wallboard, Roadmap DAG, keyboard focus, and `/report` gates (`VER-SURF-07/50/62`) | Live | `crates/srx-kit/tests/kit.rs`, `crates/srx-ui/tests/ui.rs`, `crates/srx-mobile/tests/mobile.rs`, `crates/srx-web/tests/ver_surf_67.rs`, `crates/srx-drive/tests/drive.rs` |
| `36` WCAG JSON themes, `80x24` Kanban parity (`SPC p`), safe repo icon guards (`FF-009`), and `5` passive terminal config importers (`FF-075`) | Live | `crates/srx-tui/tests/tui.rs`, `crates/srx-icons/tests/repo_icon.rs`, `crates/srx-kit/tests/kit.rs` |

## 4. Refused Anti-Patterns

* Desktop pets, animated mascots, isometric RTS/3D agent offices, or infinite 2D zoomable canvas sprawl ([features/wishlist.md](../features/wishlist.md) Section 5).
* Marketing popups, upgrade banners, or repository `.srx/config.toml` files that restyle ADE chrome or relax `reduced_motion`.
* Color-only safety or error states that break monochrome terminals or color-vision-deficient users.
* Unannounced focus stealing inside terminal prompts or modal dialogs.

## 5. Trade-Offs and Conflict Precedence

* **Accepted costs:** Coalescing `AccessKit` at `10–15 Hz` trades exact frame-locked screen-reader snapshots for stable interactive typing latency. Calm monochrome defaults omit decorative motion.
* **Conflict precedence:** Under `M-01` in [principles/README.md](./README.md), `P-14` sits in Rank 4. Fail-closed confinement (`P-02`) and human authority (`P-03`) always take precedence, softened in UX by actionable denial cards and immediate safe-basin utility.

## 6. Evidence Base

### 6.1 Supporting Literature

| Paper | Venue / Year | Domain | Why It Supports `P-14` |
| :--- | :--- | :--- | :--- |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | IEEE TVCG 2009 | [editor](../research/editor.md) | Machado, Oliveira, and Fernandes supply the physiological CVD simulation model enforcing `ΔE_OK >= 0.12`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | AFIPS 1968 | [editor](../research/editor.md) | Miller grounds response-time expectations for calm interactive control. |
| [`2603.05344v3`](https://arxiv.org/abs/2603.05344v3) | arXiv 2026 | [terminal](../research/terminal.md) | Empirical lessons from terminal coding agents validate clean scaffolding and predictable ergonomics. |

### 6.2 Counter-Evidence and Limits

| Paper | Venue / Year | Domain | Limit and Sharbh Mitigation |
| :--- | :--- | :--- | :--- |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | Human Factors 1997 | [agents](../research/agents.md) | Smooth defaults induce automation complacency when risk hides behind calm UI; Sharbh surfaces explicit `Safety Capsule` markers, `BestEffort` badges, and `srx config show --defaults`. |
| [`10.1109/asru65441.2025.11433838`](https://doi.org/10.1109/asru65441.2025.11433838) | IEEE ASRU 2025 | [voice](../research/voice.md) | Full-duplex turn-taking remains error-prone on overlapping speech; Sharbh defaults to explicit push-to-talk (`Hold Fn`/`RightAlt`) with preview staging. |

## 7. Cross-References

* [Principles Index](./README.md) · [Design Brief](../design/principles.md) · [features/defaults.md](../features/defaults.md) · [brand/DESIGN.md](../brand/DESIGN.md) · [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md) · [specs/surfaces.md](../specs/surfaces.md)
