# ADR-0004: Text Buffer Line

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** 2026-12-19
* **Scope:** `srx-editor` text storage and offset conversions

## Context

`srx-editor` connects `ropey`, `Tree-sitter` (byte offsets), `LSP` (UTF-16 units), and `ast-grep-core` (byte offsets). Unchecked integer casts corrupt multi-byte Unicode edits. Line-array buffers like `RSCode`'s `Vec<String>` hit syntax cutoffs at 20 MB or 300,000 lines.

Two `ropey` lines qualify: `ropey 1.6.x` (stable, `char` indices) and `ropey 2.0.0-beta.1` (beta, byte indices).

## Decision

Sharbh adopts **`ropey 1.6.x`** (`MIT`, stable) behind an internal `TextBuffer` trait inside `srx-editor`.

Sharbh wraps all buffer coordinates in three distinct Rust newtypes: `ByteOffset`, `CharOffset`, and `Utf16UnitOffset`. Zero raw `usize` indices cross module boundaries between `ropey`, `Tree-sitter`, `ast-grep-core`, and `LSP`.

## Consequences

### Positive

* Stable semver release avoids pre-1.0 beta API churn during `/egm-draft` and initial builds.
* Typed offset newtypes prevent silent UTF-8 / UTF-16 corruption across Unicode text and emojis.
* B-tree rope chunks scale past `Vec<String>` buffers without hitting 20 MB syntax cutoffs.
* Isolated coordinate adapters keep future migration to `ropey 2.0` local to one crate.

### Trade-offs and Mitigations

* `ropey 1.6.x` indexes by `char`, adding `char`-to-byte conversions for `Tree-sitter` and `parley`. Property tests (`proptest`) verify round-trip conversions on multi-byte inputs.
* `ropey` lacks generic `SumTree` metrics for fold heights, soft-wrap heights, and terminal block heights. Sharbh keeps auxiliary height indices behind `TextBuffer` adapters.

## First-Party Library and Fork Path

If `ropey` misses multi-cursor transactions, custom metrics, or byte-native speed, Sharbh may fork `MIT` `ropey` with attribution. Sharbh may also build a clean-room `srx-rope` (`MIT OR Apache-2.0`) B-tree rope with prefix-sum `SumTree` height and line metrics. Sharbh copies zero GPL or AGPL code from Zed or Warp. Under [ADR-0009](./0009-shulini.md), the `TextBuffer` trait wraps `ropey` behind `FoundationBridge` in Wave 2.

## Future Enhancements

* Switch internal storage to `ropey 2.0` byte indices once `2.0.0` stabilizes.
* Support multi-cursor transactional batch edits guarded by `BufferRev` compare-and-swap checks.
* Add `O(log n)` collapsible terminal-block and diff-hunk height indexing over prefix-sum trees.
* Add full Unicode bidirectional text and IME preedit segmentation.
* Add streaming viewport paging for files over `100 MB` without syntax cutoffs.

## Alternatives Rejected

* **`ropey 2.0.0-beta.1` (`MIT`):** Beta status introduces breaking API risk before stabilization.
* **`Vec<String>` (`RSCode` pattern):** Contributes to the 20 MB / 300,000-line syntax cutoff and slow incremental rope edits.

## Exit Trigger

Upgrade to `ropey 2.0.x` (or author `srx-rope`) after `2.0.0` exits beta, passes 60 days of community use, and passes Sharbh's `proptest` offset-equivalence suite.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.1002/spe.4380251203`](https://doi.org/10.1002/spe.4380251203) | `adopt` | [editor](../research/editor.md) | Ropes ground immutable, logarithmic-edit text storage for large buffers. |
| [`10.1145/293677.293678`](https://doi.org/10.1145/293677.293678) | `adopt` | [editor](../research/editor.md) | Incremental parsing keeps syntax trees current after local buffer edits. |
| [`10.1145/3380787.3393680`](https://doi.org/10.1145/3380787.3393680) | `baseline` | [editor](../research/editor.md) | Chronofold models contiguous edit-history storage for collaborative text buffers. |
| [`2612.25200v1`](https://arxiv.org/abs/2612.25200v1) | `validate` | [crdt](../research/crdt.md) | Character-ID text collaboration informs conflict-free shared edits over rope buffers. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0009: Two-Track Architecture](./0009-shulini.md)
* [Editor Research Brief](../research/editor.md)
* [RSCode Dossier](../dossiers/rscode/README.md)
* [ADE Landscape Matrix](../design/landscape.md)
* [Sharbh Concept Brief](../design/sharbh.md)
