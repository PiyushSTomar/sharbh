//! Rust and Shulni (`.sn`) programming ligature outlines and OpenType `GSUB` rules.

use crate::latin::{
    FontStyle, FontWeight, GeneratedGlyph, GlyphMetricMode, TypefaceMaster, draw_ampersand_outline,
};
use crate::outline::{GlyphOutline, MONO_ADVANCE, X_HEIGHT};

/// Ligature definition mapping an ASCII operator sequence to a continuous glyph.
#[derive(Debug, Clone)]
pub struct LigatureSpec {
    pub sequence: &'static str,
    pub glyph: GeneratedGlyph,
}

/// Builds all 19 canonical Rust and Shulni (`.sn`) coding ligatures.
/// Three-character sequences precede two-character prefixes for longest-match `GSUB` lookup.
#[must_use]
pub fn build_coding_ligatures(weight: FontWeight, style: FontStyle) -> Vec<LigatureSpec> {
    let master = TypefaceMaster::new(weight, style, GlyphMetricMode::Mono);
    let v = master.v_stem * 0.86;
    let h = master.h_bar * 0.86;
    let d = master.diag_stem * 0.86;
    let s = d;
    let cy = f64::from(X_HEIGHT) * 0.58;
    let cap = master.cap;
    let desc = master.desc;
    let cell = f64::from(MONO_ADVANCE);
    let italic_pivot = f64::from(X_HEIGHT) * 0.35;

    let mut out = Vec::with_capacity(19);
    let mut push = |seq: &'static str, name: &str, mut outline: GlyphOutline| {
        if style.is_italic() {
            outline.shear_italic(master.slant_tan, italic_pivot);
        }
        let cells = seq.len() as u16;
        out.push(LigatureSpec {
            sequence: seq,
            glyph: GeneratedGlyph {
                name: name.to_owned(),
                codepoints: Vec::new(),
                advance: MONO_ADVANCE * cells,
                outline,
            },
        });
    };

    // --- 3-character sequences ---
    // === (strict triple bar)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        for dy in [-230.0, 0.0, 230.0] {
            o.add_hbar(160.0, w - 160.0, cy + dy, h * 0.92);
        }
        push("===", "lig_triple_eq", o);
    }
    // <-> (bidirectional arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        o.add_hbar(200.0 + d * 0.65, w - 200.0 - d * 0.65, cy, h);
        o.add_stroke_polyline_flat(&[(620.0, cy + 340.0), (200.0, cy), (620.0, cy - 340.0)], d);
        o.add_stroke_polyline_flat(
            &[
                (w - 620.0, cy + 340.0),
                (w - 200.0, cy),
                (w - 620.0, cy - 340.0),
            ],
            d,
        );
        push("<->", "lig_bidir_arrow", o);
    }
    // ..= (inclusive range)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 3.0;
        o.add_circle(480.0, 140.0, s * 0.66, true);
        o.add_circle(1220.0, 140.0, s * 0.66, true);
        o.add_hbar(1820.0, w - 180.0, cy + 160.0, h);
        o.add_hbar(1820.0, w - 180.0, cy - 160.0, h);
        push("..=", "lig_range_eq", o);
    }

    // --- 2-character sequences ---
    // -> (right thin arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_hbar(180.0, w - 200.0 - d * 0.65, cy, h);
        o.add_stroke_polyline_flat(
            &[
                (w - 680.0, cy + 360.0),
                (w - 200.0, cy),
                (w - 680.0, cy - 360.0),
            ],
            d,
        );
        push("->", "lig_arrow_right", o);
    }
    // => (fat arrow / match arm)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_hbar(180.0, w - 380.0, cy + 160.0, h);
        o.add_hbar(180.0, w - 380.0, cy - 160.0, h);
        o.add_stroke_polyline_flat(
            &[
                (w - 720.0, cy + 400.0),
                (w - 200.0, cy),
                (w - 720.0, cy - 400.0),
            ],
            d * 0.96,
        );
        push("=>", "lig_fat_arrow", o);
    }
    // <- (left thin arrow)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_hbar(200.0 + d * 0.65, w - 180.0, cy, h);
        o.add_stroke_polyline_flat(&[(680.0, cy + 360.0), (200.0, cy), (680.0, cy - 360.0)], d);
        push("<-", "lig_arrow_left", o);
    }
    // :: (path separator harmonized with single ':')
    {
        let mut o = GlyphOutline::empty();
        let r = (master.v_stem * 0.54)
            .clamp(72.0, if master.v_stem > 200.0 { 138.0 } else { 104.0 })
            * 0.96;
        for x in [cell * 0.72, cell * 1.28] {
            o.add_circle(x, f64::from(X_HEIGHT) * 0.14 + r, r, true);
            o.add_circle(x, f64::from(X_HEIGHT) * 0.78 - r, r, true);
        }
        push("::", "lig_path_sep", o);
    }
    // |> (Shulni forward pipe)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_vstem(420.0, desc * 0.55, cap * 0.92, v * 0.94);
        o.add_polygon(
            &[(760.0, cy + 360.0), (w - 220.0, cy), (760.0, cy - 360.0)],
            true,
        );
        push("|>", "lig_pipe_fwd", o);
    }
    // <| (Shulni backward pipe)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_vstem(w - 420.0, desc * 0.55, cap * 0.92, v * 0.94);
        o.add_polygon(
            &[
                (w - 760.0, cy + 360.0),
                (220.0, cy),
                (w - 760.0, cy - 360.0),
            ],
            true,
        );
        push("<|", "lig_pipe_bwd", o);
    }
    // != (not equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_hbar(220.0, w - 220.0, cy + 170.0, h);
        o.add_hbar(220.0, w - 220.0, cy - 170.0, h);
        o.add_stroke_segment(cell * 0.62, cy - 420.0, cell * 1.38, cy + 420.0, d * 0.92);
        push("!=", "lig_not_eq", o);
    }
    // == (double equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_hbar(200.0, w - 200.0, cy + 170.0, h);
        o.add_hbar(200.0, w - 200.0, cy - 170.0, h);
        push("==", "lig_eq_eq", o);
    }
    // <= (less than or equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_polyline_flat(
            &[
                (w - 280.0, cy + 400.0),
                (260.0, cy + 120.0),
                (w - 280.0, cy - 160.0),
            ],
            d * 0.94,
        );
        o.add_hbar(260.0, w - 280.0, cy - 360.0, h);
        push("<=", "lig_le", o);
    }
    // >= (greater than or equal)
    {
        let mut o = GlyphOutline::empty();
        let w = cell * 2.0;
        o.add_stroke_polyline_flat(
            &[
                (280.0, cy + 400.0),
                (w - 260.0, cy + 120.0),
                (280.0, cy - 160.0),
            ],
            d * 0.94,
        );
        o.add_hbar(280.0, w - 260.0, cy - 360.0, h);
        push(">=", "lig_ge", o);
    }
    // .. (exclusive range)
    {
        let mut o = GlyphOutline::empty();
        o.add_circle(cell * 0.62, 140.0, s * 0.68, true);
        o.add_circle(cell * 1.38, 140.0, s * 0.68, true);
        push("..", "lig_range", o);
    }
    // && (paired tightened ampersands — unambiguous logical AND)
    {
        let mut o = GlyphOutline::empty();
        let mut left = draw_ampersand_outline(master, 1120.0);
        left.scale_and_translate(1.0, 1.0, 120.0, 0.0);
        let mut right = draw_ampersand_outline(master, 1120.0);
        right.scale_and_translate(1.0, 1.0, 1160.0, 0.0);
        o.merge(left);
        o.merge(right);
        push("&&", "lig_logic_and", o);
    }
    // || (logical or)
    {
        let mut o = GlyphOutline::empty();
        o.add_vstem(cell * 0.72, desc * 0.75, cap * 1.02, v * 0.92);
        o.add_vstem(cell * 1.28, desc * 0.75, cap * 1.02, v * 0.92);
        push("||", "lig_logic_or", o);
    }
    // // (line comment)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(360.0, desc * 0.55, 1100.0, cap * 0.98, s * 0.86);
        o.add_stroke_segment(1260.0, desc * 0.55, 2000.0, cap * 0.98, s * 0.86);
        push("//", "lig_slash_slash", o);
    }
    // /* (block comment open)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(
            280.0,
            desc * 0.55,
            f64::from(crate::outline::X_HEIGHT),
            cap * 0.98,
            s * 0.88,
        );
        let cx = 1660.0;
        let star_y = cy + 50.0;
        let r = 320.0;
        for k in 0..3 {
            let a = (k as f64) * std::f64::consts::PI / 3.0 + std::f64::consts::FRAC_PI_2;
            let ca = crate::math::cos(a);
            let sa = crate::math::sin(a);
            o.add_stroke_segment(
                cx - r * ca,
                star_y - r * sa,
                cx + r * ca,
                star_y + r * sa,
                d * 0.80,
            );
        }
        push("/*", "lig_comment_open", o);
    }
    // */ (block comment close)
    {
        let mut o = GlyphOutline::empty();
        let cx = 740.0;
        let star_y = cy + 50.0;
        let r = 320.0;
        for k in 0..3 {
            let a = (k as f64) * std::f64::consts::PI / 3.0 + std::f64::consts::FRAC_PI_2;
            let ca = crate::math::cos(a);
            let sa = crate::math::sin(a);
            o.add_stroke_segment(
                cx - r * ca,
                star_y - r * sa,
                cx + r * ca,
                star_y + r * sa,
                d * 0.80,
            );
        }
        o.add_stroke_segment(1320.0, desc * 0.55, 2120.0, cap * 0.98, s * 0.88);
        push("*/", "lig_comment_close", o);
    }

    out
}
