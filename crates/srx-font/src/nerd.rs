//! Clean-room Apache-2.0 Nerd Font v3 and Sharbh Trinity (`U+E900..=U+E936`) PUA icon catalog.
//!
//! Every glyph is original first-party Sharbh geometric vector art on a 24x24 grid.
//! Zero code, outlines, or templates are copied from proprietary or copyleft icon sets.

use crate::ir::{
    ARC_SWEEP, OP_ARC_TO, OP_CIRCLE, OP_CUBIC_TO, OP_LINE_TO, OP_MOVE_TO, OP_ROUNDED_RECT, q, q4,
    ql,
};
use crate::latin::{FontWeight, GeneratedGlyph};
use crate::outline::{ASCENDER, DESCENDER, GlyphOutline, MONO_ADVANCE};
use crate::svg::{IconWidthMode, compile_ir_icon};

pub use crate::trinity_vectors::{SHARBH_PUA_END, SHARBH_PUA_START};

/// Canonical Sharbh Trinity PUA glyph definitions sourced directly from shared packed vector IR.
pub const SHARBH_PUA_SPECS: &[(u32, &str, &[u8])] = crate::trinity_vectors::TRINITY_VECTORS;

/// Builds all clean-room Apache-2.0 Nerd Font v3 and Sharbh Trinity PUA glyphs.
#[must_use]
pub fn build_nerd_font_glyphs(weight: FontWeight, mode: IconWidthMode) -> Vec<GeneratedGlyph> {
    let mut glyphs = Vec::with_capacity(220);
    let stroke = weight.svg_stroke_px();

    // 1. Sharbh Trinity PUA block (U+E900..=U+E936, 55 glyphs from shared packed IR)
    for &(cp, name, bytecode) in SHARBH_PUA_SPECS {
        glyphs.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance: mode.icon_advance(),
            outline: compile_ir_icon(bytecode, mode, stroke),
        });
    }

    // 2. Powerline & Powerline Extra symbols (edge-to-edge full line height)
    let pl_adv = match mode {
        IconWidthMode::Mono => MONO_ADVANCE,
        IconWidthMode::Normal => 1200,
    };
    for cp in [
        0xE0A0u32, 0xE0A1, 0xE0A2, 0xE0A3, 0xE0B0, 0xE0B1, 0xE0B2, 0xE0B3, 0xE0B4, 0xE0B5, 0xE0B6,
        0xE0B7, 0xE0B8, 0xE0B9, 0xE0BA, 0xE0BB, 0xE0BC, 0xE0BD, 0xE0BE, 0xE0BF, 0xE0C0, 0xE0C1,
        0xE0C2, 0xE0C3, 0xE0C4, 0xE0C5, 0xE0C6, 0xE0C7, 0xE0C8, 0xE0CA, 0xE0CC, 0xE0CD, 0xE0CE,
        0xE0CF, 0xE0D0, 0xE0D1, 0xE0D2, 0xE0D4, 0xE0D6, 0xE0D7,
    ] {
        let (adv, outline) = build_powerline_glyph(cp, pl_adv, mode, stroke);
        glyphs.push(GeneratedGlyph {
            name: format!("pl_{cp:04X}"),
            codepoints: vec![cp],
            advance: adv,
            outline,
        });
    }

    // 3. Nerd Font v3 compatibility icon ranges (Seti/Custom, Devicons, Codicons, FA, Octicons, MDI Astral)
    for &(cp, name, bytecode) in NERD_V3_COMPAT_SPECS {
        glyphs.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance: mode.icon_advance(),
            outline: compile_ir_icon(bytecode, mode, stroke),
        });
    }

    glyphs
}

fn build_powerline_glyph(
    cp: u32,
    pl_adv: u16,
    mode: IconWidthMode,
    stroke: f64,
) -> (u16, GlyphOutline) {
    const BLEED_X: f64 = 16.0;
    const BLEED_Y: f64 = 12.0;
    let w = f64::from(pl_adv);
    let y0 = f64::from(DESCENDER) - BLEED_Y;
    let y1 = f64::from(ASCENDER) + BLEED_Y;
    let x0 = -BLEED_X;
    let x1 = w + BLEED_X;
    let ym = (y0 + y1) * 0.5;
    let t = 96.0;
    let mut o = GlyphOutline::empty();

    match cp {
        // Branch, LN, Lock, CN
        0xE0A0 => {
            const PL_BRANCH: &[u8] = &[
                OP_CIRCLE,
                q(7),
                q(6),
                ql(2, 1),
                OP_CIRCLE,
                q(7),
                q(18),
                ql(2, 1),
                OP_CIRCLE,
                q(17),
                q(8),
                ql(2, 1),
                OP_MOVE_TO,
                q(7),
                q4(8, 1),
                OP_LINE_TO,
                q(7),
                q4(15, 3),
                OP_MOVE_TO,
                q(7),
                q(15),
                OP_CUBIC_TO,
                q(7),
                q(11),
                q(17),
                q(13),
                q(17),
                q4(10, 1),
            ];
            return (
                mode.icon_advance(),
                compile_ir_icon(PL_BRANCH, mode, stroke),
            );
        }
        0xE0A1 => {
            const PL_LN: &[u8] = &[
                OP_MOVE_TO,
                q(4),
                q(6),
                OP_LINE_TO,
                q(4),
                q(18),
                OP_LINE_TO,
                q(10),
                q(18),
                OP_MOVE_TO,
                q(13),
                q(18),
                OP_LINE_TO,
                q(13),
                q(6),
                OP_LINE_TO,
                q(20),
                q(18),
                OP_LINE_TO,
                q(20),
                q(6),
            ];
            return (mode.icon_advance(), compile_ir_icon(PL_LN, mode, stroke));
        }
        0xE0A2 => {
            const PL_LOCK: &[u8] = &[
                OP_ROUNDED_RECT,
                q(5),
                q(11),
                ql(14, 0),
                ql(9, 0),
                ql(0, 0),
                OP_MOVE_TO,
                q(8),
                q(11),
                OP_LINE_TO,
                q(8),
                q(7),
                OP_ARC_TO,
                ql(4, 0),
                ql(4, 0),
                ARC_SWEEP,
                q(16),
                q(7),
                OP_LINE_TO,
                q(16),
                q(11),
            ];
            return (mode.icon_advance(), compile_ir_icon(PL_LOCK, mode, stroke));
        }
        0xE0A3 => {
            const PL_CN: &[u8] = &[
                OP_MOVE_TO,
                q(11),
                q(6),
                OP_LINE_TO,
                q(5),
                q(6),
                OP_LINE_TO,
                q(5),
                q(18),
                OP_LINE_TO,
                q(11),
                q(18),
                OP_MOVE_TO,
                q(13),
                q(18),
                OP_LINE_TO,
                q(13),
                q(6),
                OP_LINE_TO,
                q(20),
                q(18),
                OP_LINE_TO,
                q(20),
                q(6),
            ];
            return (mode.icon_advance(), compile_ir_icon(PL_CN, mode, stroke));
        }
        // Solid right/left triangles
        0xE0B0 => o.add_polygon(&[(x0, y0), (x1, ym), (x0, y1)], true),
        0xE0B1 => o.add_stroke_polyline(
            &[(0.0, y0 + t * 0.5), (w, ym), (0.0, y1 - t * 0.5)],
            t,
            false,
        ),
        0xE0B2 => o.add_polygon(&[(x1, y0), (x0, ym), (x1, y1)], true),
        0xE0B3 => {
            o.add_stroke_polyline(&[(w, y0 + t * 0.5), (0.0, ym), (w, y1 - t * 0.5)], t, false)
        }
        // Right/left semicircles
        0xE0B4 => {
            let mut pts = vec![(x0, y1), (x0, y0)];
            for i in 0..=12 {
                let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (i as f64) / 12.0;
                pts.push((
                    x1 * crate::math::cos(a).max(0.0),
                    ym + (y1 - ym) * crate::math::sin(a),
                ));
            }
            o.add_polygon(&pts, true);
        }
        0xE0B5 => o.add_stroke_arc(
            0.0,
            ym,
            w,
            (y1 - ym) - t * 0.5,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2,
            t,
            16,
        ),
        0xE0B6 => {
            let mut pts = vec![(x1, y0), (x1, y1)];
            for i in 0..=12 {
                let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * (i as f64) / 12.0;
                pts.push((
                    w + (w + BLEED_X) * crate::math::cos(a).min(0.0),
                    ym + (y1 - ym) * crate::math::sin(a),
                ));
            }
            o.add_polygon(&pts, true);
        }
        0xE0B7 => o.add_stroke_arc(
            w,
            ym,
            w,
            (y1 - ym) - t * 0.5,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI * 1.5,
            t,
            16,
        ),
        // Diagonal triangles (lower/upper)
        0xE0B8 | 0xE0BE => o.add_polygon(&[(x0, y0), (x1, y0), (x0, y1)], true),
        0xE0B9 | 0xE0BF => o.add_stroke_segment(0.0, y1 - t * 0.5, w, y0 + t * 0.5, t),
        0xE0BA | 0xE0BC => o.add_polygon(&[(x0, y0), (x1, y0), (x1, y1)], true),
        0xE0BB | 0xE0BD => o.add_stroke_segment(0.0, y0 + t * 0.5, w, y1 - t * 0.5, t),
        // Flames / waves / pixelated dividers (clean geometric approximations)
        0xE0C0 | 0xE0C8 => {
            o.add_polygon(
                &[
                    (0.0, y0),
                    (w * 0.6, y0 + (y1 - y0) * 0.2),
                    (w * 0.35, ym),
                    (w, ym + (y1 - y0) * 0.15),
                    (w * 0.55, y1 * 0.85),
                    (0.0, y1),
                ],
                true,
            );
        }
        0xE0C1..=0xE0C3 => {
            o.add_polygon(&[(w, y0), (w * 0.35, ym), (w, y1)], true);
        }
        0xE0C4 | 0xE0C5 => {
            let step = (y1 - y0) / 6.0;
            for r in 0..6 {
                let ry = y0 + (r as f64) * step;
                let rw = if r % 2 == 0 { w } else { w * 0.55 };
                o.add_rect(0.0, ry, rw, ry + step * 0.9, true);
            }
        }
        0xE0C6 | 0xE0C7 => {
            let step = (y1 - y0) / 6.0;
            for r in 0..6 {
                let ry = y0 + (r as f64) * step;
                let lx = if r % 2 == 0 { 0.0 } else { w * 0.45 };
                o.add_rect(lx, ry, w, ry + step * 0.9, true);
            }
        }
        // Honeycomb / waveform / trapezoids / lego
        0xE0CC | 0xE0CD => {
            o.add_polygon(
                &[
                    (0.0, y0),
                    (w * 0.65, y0),
                    (w, y0 + (y1 - y0) * 0.25),
                    (w * 0.65, ym),
                    (w, y0 + (y1 - y0) * 0.75),
                    (w * 0.65, y1),
                    (0.0, y1),
                ],
                true,
            );
        }
        0xE0CE | 0xE0CF => {
            o.add_rect(0.0, y0, w, y1, true);
            o.add_rect(w * 0.25, y0 + 260.0, w * 0.75, y1 - 260.0, false);
        }
        0xE0D0 | 0xE0D1 => {
            o.add_rect(0.0, y0, w * 0.7, y1, true);
            o.add_rect(w * 0.7, y0 + 420.0, w, y1 - 420.0, true);
        }
        0xE0D2 | 0xE0D4 => o.add_polygon(&[(0.0, y0), (w * 0.7, y0), (w, y1), (0.0, y1)], true),
        0xE0D6 => o.add_polygon(&[(0.0, y0), (w, ym), (0.0, y1)], true),
        0xE0D7 => o.add_polygon(&[(w, y0), (0.0, ym), (w, y1)], true),
        _ => o.add_polygon(&[(0.0, y0), (w, ym), (0.0, y1)], true),
    }

    (pl_adv, o)
}

/// Core Nerd Font v3 PUA compatibility glyphs (original clean-room Apache-2.0 vectors).
/// Spans Seti-UI, Devicons, Codicons, Font Awesome, Octicons, and Plane-15 Material Design Icons.
/// Canonical clean-room Nerd Font v3 compatibility icon definitions sourced from shared packed IR.
pub const NERD_V3_COMPAT_SPECS: &[(u32, &str, &[u8])] = crate::nerd_vectors::NERD_V3_COMPAT_VECTORS;
