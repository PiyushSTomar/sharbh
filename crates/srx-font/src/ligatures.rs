//! Rust and Shulni (`.sn`) programming ligature outlines and OpenType `GSUB` rules.

use crate::latin::{FontStyle, FontWeight, GeneratedGlyph};

/// Ligature definition mapping an ASCII operator sequence to a continuous glyph.
#[derive(Debug, Clone)]
pub struct LigatureSpec {
    pub sequence: &'static str,
    pub glyph: GeneratedGlyph,
}

/// Builds all 19 canonical Rust and Shulni (`.sn`) coding ligatures from declarative
/// zero-overlap Wave 9 Phase 1 masters. Three-character sequences precede two-character
/// prefixes for longest-match `GSUB` lookup.
#[must_use]
pub fn build_coding_ligatures(weight: FontWeight, style: FontStyle) -> Vec<LigatureSpec> {
    crate::masters::ligatures::build_mono_coding_ligatures(weight, style)
}
