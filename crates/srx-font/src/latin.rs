//! Clean-room geometric-grotesque Latin, Greek, status, Box Drawing, and Block Element generator.
//!
//! Emits both proportional Normal (`ui-sans`) metrics and strict fixed-width `1200` Mono metrics.

use crate::outline::{
    ASCENDER, CAP_HEIGHT, DESCENDER, GlyphOutline, ITALIC_SLANT_TAN, MONO_ADVANCE, OVERSHOOT,
    X_HEIGHT,
};

/// Font slope/style selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyle {
    Upright,
    Italic,
}

impl FontStyle {
    #[must_use]
    pub const fn is_italic(self) -> bool {
        matches!(self, Self::Italic)
    }

    #[must_use]
    pub const fn subfamily(self, weight: FontWeight) -> &'static str {
        match (weight, self) {
            (FontWeight::Regular, Self::Upright) => "Regular",
            (FontWeight::Bold, Self::Upright) => "Bold",
            (FontWeight::Regular, Self::Italic) => "Italic",
            (FontWeight::Bold, Self::Italic) => "Bold Italic",
        }
    }

    #[must_use]
    pub const fn file_suffix(self, weight: FontWeight) -> &'static str {
        match (weight, self) {
            (FontWeight::Regular, Self::Upright) => "Regular",
            (FontWeight::Bold, Self::Upright) => "Bold",
            (FontWeight::Regular, Self::Italic) => "Italic",
            (FontWeight::Bold, Self::Italic) => "BoldItalic",
        }
    }
}

/// Font weight selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Regular,
    Bold,
}

impl FontWeight {
    #[must_use]
    pub const fn stroke(self) -> f64 {
        match self {
            Self::Regular => 196.0,
            Self::Bold => 290.0,
        }
    }

    #[must_use]
    pub const fn os2_weight_class(self) -> u16 {
        match self {
            Self::Regular => 400,
            Self::Bold => 700,
        }
    }

    #[must_use]
    pub const fn subfamily(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::Bold => "Bold",
        }
    }

    #[must_use]
    pub const fn svg_stroke_px(self) -> f64 {
        match self {
            Self::Regular => 1.55,
            Self::Bold => 2.15,
        }
    }
}

/// Parametric neo-grotesque typeface master controlling stem weight, contrast,
/// overshoot, ink traps, slant, cursive italic anatomy, and native Mono metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypefaceMaster {
    pub v_stem: f64,
    pub h_bar: f64,
    pub diag_stem: f64,
    pub overshoot: f64,
    pub cap: f64,
    pub xh: f64,
    pub desc: f64,
    pub ink_trap: f64,
    pub slant_tan: f64,
    pub cursive: bool,
    pub mono: bool,
}

impl TypefaceMaster {
    #[must_use]
    pub const fn new(weight: FontWeight, style: FontStyle, metric_mode: GlyphMetricMode) -> Self {
        let (v_stem, h_bar, diag_stem, ink_trap) = match weight {
            FontWeight::Regular => (196.0, 168.0, 182.0, 22.0),
            FontWeight::Bold => (290.0, 248.0, 268.0, 32.0),
        };
        let slant_tan = if style.is_italic() {
            ITALIC_SLANT_TAN
        } else {
            0.0
        };
        Self {
            v_stem,
            h_bar,
            diag_stem,
            overshoot: OVERSHOOT as f64,
            cap: CAP_HEIGHT as f64,
            xh: X_HEIGHT as f64,
            desc: -380.0,
            ink_trap,
            slant_tan,
            cursive: style.is_italic(),
            mono: matches!(metric_mode, GlyphMetricMode::Mono),
        }
    }
}

/// Latin glyph metric mode: proportional Normal vs strict single-cell Mono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphMetricMode {
    Proportional,
    Mono,
}

/// Single generated glyph ready for SFNT packing.
#[derive(Debug, Clone)]
pub struct GeneratedGlyph {
    pub name: String,
    pub codepoints: Vec<u32>,
    pub advance: u16,
    pub outline: GlyphOutline,
}

/// Generates the `.notdef` glyph (always glyph ID 0).
#[must_use]
pub fn build_notdef(weight: FontWeight) -> GeneratedGlyph {
    let w = weight.stroke() * 0.72;
    let mut o = GlyphOutline::empty();
    o.add_stroke_rect(140.0, 0.0, 1060.0, f64::from(CAP_HEIGHT), w);
    o.add_stroke_segment(160.0, 40.0, 1040.0, f64::from(CAP_HEIGHT) - 40.0, w * 0.75);
    o.add_stroke_segment(1040.0, 40.0, 160.0, f64::from(CAP_HEIGHT) - 40.0, w * 0.75);
    GeneratedGlyph {
        name: ".notdef".to_owned(),
        codepoints: Vec::new(),
        advance: MONO_ADVANCE,
        outline: o,
    }
}

/// Generates full Latin, BMP Greek/math/status, Box Drawing, and Block Elements.
///
/// Box Drawing (`U+2500..=U+257F`) and Block Elements (`U+2580..=U+259F`) stay strictly
/// upright even in `FontStyle::Italic` so terminal grid lines join cleanly.
#[must_use]
pub fn build_latin_and_symbols(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> Vec<GeneratedGlyph> {
    let mut glyphs = Vec::with_capacity(300);
    let italic_pivot = f64::from(X_HEIGHT) * 0.35;

    // Space and NBSP
    let space_adv = match metric_mode {
        GlyphMetricMode::Mono => MONO_ADVANCE,
        GlyphMetricMode::Proportional => 480,
    };
    glyphs.push(GeneratedGlyph {
        name: "space".to_owned(),
        codepoints: vec![0x0020, 0x00A0],
        advance: space_adv,
        outline: GlyphOutline::empty(),
    });

    let master = TypefaceMaster::new(weight, style, metric_mode);
    // Printable ASCII 0x21..=0x7E
    for cp in 0x0021u32..=0x007Eu32 {
        let ch = char::from_u32(cp).unwrap_or('?');
        let (raw_w, mut o) = draw_ascii_with_master(ch, master);
        let advance = match metric_mode {
            GlyphMetricMode::Mono => {
                // Phase 1 Mono masters encode intentional optical sidebearings inside [0, 1228].
                if style.is_italic() {
                    o.shear_italic(master.slant_tan, italic_pivot);
                }
                MONO_ADVANCE
            }
            GlyphMetricMode::Proportional => {
                if style.is_italic() {
                    o.shear_italic(master.slant_tan, italic_pivot);
                }
                raw_w
            }
        };
        glyphs.push(GeneratedGlyph {
            name: ascii_glyph_name(ch),
            codepoints: vec![cp],
            advance,
            outline: o,
        });
    }

    // Core Greek, math, arrows, and Sharbh BMP status symbols
    let extras: &[(u32, &str)] = &[
        (0x00B0, "degree"),
        (0x00B1, "plusminus"),
        (0x00D7, "multiply"),
        (0x00F7, "divide"),
        (0x0394, "Delta"),
        (0x03A6, "Phi"),
        (0x03A8, "Psi"),
        (0x03BB, "lambda"),
        (0x03C8, "psi"),
        (0x2013, "endash"),
        (0x2014, "emdash"),
        (0x2026, "ellipsis"),
        (0x2190, "arrowleft"),
        (0x2191, "arrowup"),
        (0x2192, "arrowright"),
        (0x2193, "arrowdown"),
        (0x2194, "arrowboth"),
        (0x2195, "arrowupdn"),
        (0x25CB, "circle_open"),
        (0x25CF, "circle_filled"),
        (0x25D0, "circle_half"),
        (0x25C8, "diamond_inner"),
        (0x25C6, "diamond_filled"),
        (0x25CE, "bullseye"),
        (0x25C9, "fisheye"),
        (0x25A1, "square_open"),
        (0x25A3, "square_inner"),
        (0x25B2, "triangle_up"),
        (0x25BC, "triangle_down"),
        (0x25B6, "triangle_right"),
        (0x25C0, "triangle_left"),
        (0x25D4, "quarter_circle"),
        (0x25E9, "square_half"),
        (0x25CC, "circle_dotted"),
        (0x25EB, "square_bisect"),
        (0x2610, "ballot_box"),
        (0x2611, "ballot_check"),
        (0x2612, "ballot_x"),
        (0x26A0, "warning"),
        (0x26A1, "lightning"),
        (0x2713, "check"),
        (0x2717, "cross"),
        (0x2716, "cross_heavy"),
        (0x27F3, "cw_arrow"),
        (0x2297, "circle_x"),
        (0x2298, "circle_slash"),
        (0x229E, "square_plus"),
        (0x22A0, "square_x"),
        (0x2299, "circle_dot"),
        (0x231B, "hourglass"),
        (0x25F7, "clock_quad"),
        (0x25F4, "circle_ul"),
        (0x26B7, "key_glyph"),
        (0x00A7, "section"),
        (0x00B7, "middot"),
    ];
    for &(cp, name) in extras {
        let mut o = draw_extra_symbol(cp, master);
        if style.is_italic() {
            o.shear_italic(ITALIC_SLANT_TAN, italic_pivot);
        }
        let adv = match metric_mode {
            GlyphMetricMode::Mono => {
                o.center_in_advance(MONO_ADVANCE);
                MONO_ADVANCE
            }
            GlyphMetricMode::Proportional => {
                let b = o.bbox();
                let natural = ((f64::from(b.x_max) - f64::from(b.x_min)) + 200.0)
                    .clamp(700.0, f64::from(MONO_ADVANCE));
                let target = natural.round() as u16;
                o.center_in_advance(target);
                target
            }
        };
        glyphs.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance: adv,
            outline: o,
        });
    }

    // Full Box Drawing block U+2500..=U+257F (128 glyphs), exact edge-to-edge cell alignment.
    for cp in 0x2500u32..=0x257Fu32 {
        let o = draw_box_char(cp, weight);
        glyphs.push(GeneratedGlyph {
            name: format!("uni{cp:04X}"),
            codepoints: vec![cp],
            advance: MONO_ADVANCE,
            outline: o,
        });
    }

    // Full Block Elements U+2580..=U+259F (32 glyphs), exact edge-to-edge cell alignment.
    for cp in 0x2580u32..=0x259Fu32 {
        let o = draw_block_char(cp);
        glyphs.push(GeneratedGlyph {
            name: format!("uni{cp:04X}"),
            codepoints: vec![cp],
            advance: MONO_ADVANCE,
            outline: o,
        });
    }

    glyphs
}

fn ascii_glyph_name(ch: char) -> String {
    if ch.is_ascii_alphanumeric() {
        ch.to_string()
    } else {
        format!("uni{:04X}", ch as u32)
    }
}

/// Draws a neo-grotesque ampersand contour inside width `w` (shared with `ligatures.rs` for `&&`).
pub(crate) fn draw_ampersand_outline(master: TypefaceMaster, w: f64) -> GlyphOutline {
    let mut o = GlyphOutline::empty();
    let v = master.v_stem * 0.90;
    let h = master.h_bar * 0.88;
    let cap = master.cap;
    let ov = master.overshoot;
    // Smooth upper bowl with optical contrast
    o.add_squircle_ring(
        w * 0.45,
        cap * 0.77,
        w * 0.19,
        cap * 0.21,
        v * 0.95,
        h * 0.80,
        0.24,
    );
    // Flowing lower S-loop into right exit sweep via single continuous flat-capped cubic chain
    o.add_cubic_chain_flat(
        &[
            (
                (w * 0.56, cap * 0.62),
                (w * 0.34, cap * 0.50),
                (w * 0.14, cap * 0.40),
                (w * 0.15, cap * 0.22),
            ),
            (
                (w * 0.15, cap * 0.22),
                (w * 0.15, 0.0 - ov),
                (w * 0.36, -ov),
                (w * 0.50, -ov * 0.4),
            ),
            (
                (w * 0.50, -ov * 0.4),
                (w * 0.68, cap * 0.02),
                (w * 0.78, cap * 0.22),
                (w * 0.87, cap * 0.44),
            ),
        ],
        v * 0.95,
        12,
    );
    // Diagonal crossing leg terminating at baseline
    o.add_stroke_segment(w * 0.38, cap * 0.60, w * 0.88, 0.0, master.diag_stem * 0.84);
    o
}

/// Draws one ASCII glyph driven by `TypefaceMaster` (neo-grotesque contrast, overshoot,
/// native `1200`-Mono proportions, and true cursive italic lowercase).
pub(crate) fn draw_ascii_with_master(ch: char, master: TypefaceMaster) -> (u16, GlyphOutline) {
    if master.mono && ('\x21'..='\x7E').contains(&ch) {
        let weight = if master.v_stem >= 240.0 {
            FontWeight::Bold
        } else {
            FontWeight::Regular
        };
        return crate::masters::compile_mono_ascii_upright(ch, weight, master.cursive);
    }
    let v = master.v_stem;
    let h = master.h_bar;
    let d = master.diag_stem;
    let s = d;
    let ov = master.overshoot;
    let cap = master.cap;
    let xh = master.xh;
    let desc = master.desc;
    let mono = master.mono;
    let cursive = master.cursive;
    let mut o = GlyphOutline::empty();
    let pad = if mono { 104.0 } else { 88.0 };
    let dot_r = (v * 0.54).clamp(72.0, if v > 200.0 { 138.0 } else { 104.0 });

    let adv: f64 = match ch {
        'A' => {
            let w = f64::from(MONO_ADVANCE);
            let p = if mono { 104.0 } else { pad + 24.0 };
            o.add_stroke_polyline_flat(
                &[(p, 0.0), (w * 0.5, cap - h * 0.06), (w - p, 0.0)],
                d * 0.94,
            );
            o.add_hbar(w * 0.25, w * 0.75, cap * 0.34, h * 0.92);
            w
        }
        'B' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            let sx = pad + v * 0.42;
            let right_max = w - pad;
            let mid_y = cap * 0.53;
            let top_r = right_max - 48.0;
            let top_rx = (cap - mid_y) * 0.50;
            let top_cx = (top_r - top_rx).max(sx + 80.0);
            let bot_rx = mid_y * 0.50;
            let bot_cx = (right_max - bot_rx).max(sx + 100.0);
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, top_cx, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, bot_cx, mid_y, h * 0.90);
            o.add_hbar(sx - v * 0.48, bot_cx, h * 0.48, h * 0.96);
            o.add_stroke_arc_flat(
                top_cx,
                (cap + mid_y) * 0.5 - h * 0.24,
                top_rx,
                (cap - mid_y) * 0.5 - h * 0.24,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
                v * 0.96,
                16,
            );
            o.add_stroke_arc_flat(
                bot_cx,
                mid_y * 0.5 + h * 0.24,
                bot_rx,
                mid_y * 0.5 - h * 0.24,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
                v * 0.96,
                16,
            );
            w
        }
        'C' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_stroke_arc_flat(
                w * 0.54,
                cap * 0.5,
                w * 0.40,
                cap * 0.50 + ov - h * 0.45,
                0.68,
                2.0 * std::f64::consts::PI - 0.68,
                v * 0.92,
                24,
            );
            w
        }
        'D' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            let sx = pad + v * 0.42;
            let ry = cap * 0.5 - h * 0.48;
            let arc_cx = w * 0.50;
            let rx = (w - pad - v * 0.48) - arc_cx;
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, arc_cx, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, arc_cx, h * 0.48, h * 0.96);
            o.add_stroke_arc_flat(
                arc_cx,
                cap * 0.5,
                rx,
                ry,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
                v * 0.92,
                20,
            );
            w
        }
        'E' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = pad + v * 0.45;
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, w - pad, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, w - pad - 100.0, cap * 0.52, h * 0.92);
            o.add_hbar(sx - v * 0.48, w - pad, h * 0.48, h * 0.96);
            w
        }
        'F' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            let sx = pad + v * 0.45;
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, w - pad, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, w - pad - 110.0, cap * 0.52, h * 0.92);
            w
        }
        'G' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            o.add_stroke_arc_flat(
                w * 0.52,
                cap * 0.5,
                w * 0.39,
                cap * 0.50 + ov - h * 0.45,
                0.68,
                2.0 * std::f64::consts::PI - 0.14,
                v * 0.92,
                24,
            );
            let rx = w - pad - v * 0.45;
            o.add_hbar(w * 0.54, rx + v * 0.48, cap * 0.47, h * 0.92);
            o.add_vstem(rx, 0.0, cap * 0.47 + h * 0.46, v * 0.92);
            w
        }
        'H' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            let lx = pad + v * 0.45;
            let rx = w - pad - v * 0.45;
            o.add_vstem(lx, 0.0, cap, v * 0.96);
            o.add_vstem(rx, 0.0, cap, v * 0.96);
            o.add_hbar(lx, rx, cap * 0.52, h * 0.94);
            w
        }
        'I' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 620.0 };
            let sp = if mono { 240.0 } else { pad };
            o.add_vstem(w * 0.5, 0.0, cap, v * 0.96);
            o.add_hbar(sp, w - sp, cap - h * 0.48, h * 0.94);
            o.add_hbar(sp, w - sp, h * 0.48, h * 0.94);
            w
        }
        'J' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 900.0 };
            let rx = w - pad - v * 0.52;
            let lx = pad + v * 0.62;
            o.add_vstem(rx, cap * 0.30, cap, v * 0.96);
            o.add_stroke_arc_flat(
                (lx + rx) * 0.5,
                cap * 0.30,
                (rx - lx) * 0.5,
                cap * 0.30 + ov - h * 0.45,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.92,
                16,
            );
            if mono {
                o.add_hbar(w * 0.36, rx + v * 0.48, cap - h * 0.48, h * 0.90);
            }
            w
        }
        'K' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            let sx = pad + v * 0.45;
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_stroke_segment(w - pad - 20.0, cap, sx + v * 0.1, cap * 0.42, d * 0.90);
            o.add_stroke_segment(w * 0.42, cap * 0.56, w - pad, 0.0, d * 0.90);
            w
        }
        'L' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 980.0 };
            let sx = pad + v * 0.45;
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, w - pad, h * 0.48, h * 0.96);
            w
        }
        'M' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1500.0
            };
            let mp = if mono { 104.0 } else { pad + v * 0.22 };
            let ms = if mono { v * 0.95 } else { v * 0.92 };
            let lx = mp + ms * 0.45;
            let rx = w - mp - ms * 0.45;
            let trap = master.ink_trap;
            o.add_vstem(lx, 0.0, cap, ms);
            o.add_vstem(rx, 0.0, cap, ms);
            o.add_stroke_polyline_flat(
                &[(lx, cap - trap), (w * 0.5, cap * 0.24), (rx, cap - trap)],
                if mono { d * 0.82 } else { d * 0.88 },
            );
            w
        }
        'N' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            let lx = pad + v * 0.45;
            let rx = w - pad - v * 0.45;
            let trap = master.ink_trap;
            o.add_vstem(lx, 0.0, cap, v * 0.94);
            o.add_vstem(rx, 0.0, cap, v * 0.94);
            o.add_stroke_segment(lx + trap * 0.4, cap - trap, rx - trap * 0.4, trap, d * 0.90);
            w
        }
        'O' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1220.0
            };
            let cx = w * 0.5;
            let cy = cap * 0.5;
            let rx = w * 0.5 - pad;
            let ry = cap * 0.5 + ov;
            o.add_squircle_ring(cx, cy, rx, ry, v * 0.96, h * 0.94, 0.28);
            w
        }
        'P' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1100.0
            };
            let sx = pad + v * 0.45;
            let mid_y = cap * 0.48;
            let rx = (cap - mid_y) * 0.50;
            let cx = (w - pad - rx).max(sx + 100.0);
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, cx, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, cx, mid_y, h * 0.92);
            o.add_stroke_arc_flat(
                cx,
                (cap + mid_y) * 0.5 - h * 0.24,
                rx,
                (cap - mid_y) * 0.5 - h * 0.24,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
                v * 0.96,
                16,
            );
            w
        }
        'Q' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1220.0
            };
            let cx = w * 0.5;
            let cy = cap * 0.5;
            let rx = w * 0.5 - pad;
            let ry = cap * 0.5 + ov;
            o.add_squircle_ring(cx, cy, rx, ry, v * 0.96, h * 0.94, 0.28);
            o.add_stroke_segment(w * 0.58, cap * 0.26, w - pad + 10.0, -70.0, d * 0.88);
            w
        }
        'R' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            let sx = pad + v * 0.45;
            let mid_y = cap * 0.49;
            let rx = (cap - mid_y) * 0.50;
            let cx = (w - pad - rx).max(sx + 100.0);
            o.add_vstem(sx, 0.0, cap, v * 0.96);
            o.add_hbar(sx - v * 0.48, cx, cap - h * 0.48, h * 0.96);
            o.add_hbar(sx - v * 0.48, cx, mid_y, h * 0.92);
            o.add_stroke_arc_flat(
                cx,
                (cap + mid_y) * 0.5 - h * 0.24,
                rx,
                (cap - mid_y) * 0.5 - h * 0.24,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_2,
                v * 0.96,
                16,
            );
            o.add_stroke_segment(w * 0.54, mid_y, w - pad, 0.0, d * 0.90);
            w
        }
        'S' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1080.0
            };
            let hw = v * 0.44;
            let lx = pad + hw;
            let rx = w - pad - hw;
            let top_y = cap + ov - hw;
            let bot_y = -ov + hw;
            o.add_cubic_chain_flat(
                &[
                    (
                        (rx - 28.0, cap * 0.80),
                        (rx - 18.0, top_y),
                        (lx + 40.0, top_y + 8.0),
                        (lx + 20.0, cap * 0.77),
                    ),
                    (
                        (lx + 20.0, cap * 0.77),
                        (lx, cap * 0.54),
                        (rx, cap * 0.50),
                        (rx, cap * 0.24),
                    ),
                    (
                        (rx, cap * 0.24),
                        (rx, bot_y - 8.0),
                        (lx + 20.0, bot_y),
                        (lx, cap * 0.21),
                    ),
                ],
                v * 0.96,
                12,
            );
            w
        }
        'T' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            o.add_hbar(pad - 10.0, w - pad + 10.0, cap - h * 0.48, h * 0.96);
            o.add_vstem(w * 0.5, 0.0, cap, v * 0.96);
            w
        }
        'U' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            let lx = pad + v * 0.45;
            let rx = w - pad - v * 0.45;
            o.add_vstem(lx, cap * 0.34, cap, v * 0.96);
            o.add_vstem(rx, cap * 0.34, cap, v * 0.96);
            o.add_stroke_arc_flat(
                w * 0.5,
                cap * 0.34,
                (rx - lx) * 0.5,
                cap * 0.34 + ov - h * 0.45,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.92,
                16,
            );
            w
        }
        'V' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1160.0
            };
            o.add_stroke_polyline_flat(
                &[
                    (pad + 20.0, cap),
                    (w * 0.5, h * 0.06),
                    (w - pad - 20.0, cap),
                ],
                d * 0.94,
            );
            w
        }
        'W' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1520.0
            };
            let mp = if mono { 104.0 } else { pad };
            o.add_stroke_polyline_flat(
                &[
                    (mp, cap),
                    (w * 0.28, h * 0.06),
                    (w * 0.50, cap * 0.66 - master.ink_trap),
                    (w * 0.72, h * 0.06),
                    (w - mp, cap),
                ],
                if mono { d * 0.82 } else { d * 0.88 },
            );
            w
        }
        'X' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1140.0
            };
            o.add_stroke_segment(pad + 20.0, cap, w - pad - 20.0, 0.0, d * 0.94);
            o.add_stroke_segment(w - pad - 20.0, cap, pad + 20.0, 0.0, d * 0.94);
            w
        }
        'Y' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1140.0
            };
            o.add_stroke_polyline_flat(
                &[
                    (pad + 20.0, cap),
                    (w * 0.5, cap * 0.48),
                    (w - pad - 20.0, cap),
                ],
                d * 0.94,
            );
            o.add_vstem(w * 0.5, 0.0, cap * 0.48, v * 0.96);
            w
        }
        'Z' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            o.add_hbar(pad, w - pad, cap - h * 0.48, h * 0.96);
            o.add_hbar(pad, w - pad, h * 0.48, h * 0.96);
            o.add_stroke_segment(w - pad - 20.0, cap - h * 0.4, pad + 20.0, h * 0.4, d * 0.90);
            w
        }
        'a' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1040.0
            };
            let rx_stem = w - pad - v * 0.45;
            if cursive {
                // Single-storey cursive italic 'a' with squircle bowl and smooth exit flick.
                let bowl_left = pad + 10.0;
                let cx = (bowl_left + rx_stem + v * 0.22) * 0.5;
                let rx = (rx_stem + v * 0.22 - bowl_left) * 0.5;
                o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.5 + ov, v * 0.96, h * 0.95, 0.28);
                o.add_vstem(rx_stem, 150.0, xh, v * 0.96);
                o.add_cubic_ribbon_flat(
                    (rx_stem, 165.0),
                    (rx_stem, 20.0),
                    (rx_stem + 45.0, -ov * 0.4),
                    (w - pad + 40.0, 118.0),
                    v * 0.95,
                    10,
                );
            } else {
                let loop_left = pad + 18.0;
                let loop_cx = (loop_left + rx_stem) * 0.5;
                let loop_rx = (rx_stem - loop_left) * 0.5;
                o.add_stroke_arc_flat(
                    loop_cx,
                    xh * 0.30,
                    loop_rx,
                    xh * 0.30 + ov - h * 0.38,
                    std::f64::consts::FRAC_PI_2 - 0.14,
                    std::f64::consts::PI * 1.96,
                    v * 0.95,
                    16,
                );
                o.add_cubic_chain_flat(
                    &[(
                        (pad + 58.0, xh * 0.80),
                        (w * 0.34, xh + ov - h * 0.22),
                        (rx_stem, xh + ov - h * 0.26),
                        (rx_stem, xh * 0.72),
                    )],
                    v * 0.95,
                    12,
                );
                o.add_vstem(rx_stem, 0.0, xh * 0.74, v * 0.90);
                o.add_hbar(loop_cx - 18.0, rx_stem, xh * 0.56, h * 0.95);
            }
            w
        }
        'b' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = pad + v * 0.45;
            let bowl_left = sx - v * 0.32;
            let bowl_right = w - pad;
            let cx = (bowl_left + bowl_right) * 0.5;
            let rx = (bowl_right - bowl_left) * 0.5;
            o.add_vstem(sx, 0.0, cap, v * 0.92);
            o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.5 + ov, v * 0.96, h * 0.95, 0.28);
            w
        }
        'c' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1000.0
            };
            o.add_stroke_arc_flat(
                w * 0.54,
                xh * 0.5,
                w * 0.36,
                xh * 0.50 + ov - h * 0.44,
                0.70,
                2.0 * std::f64::consts::PI - 0.70,
                v * 0.96,
                20,
            );
            w
        }
        'd' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = w - pad - v * 0.45;
            let bowl_left = pad;
            let bowl_right = sx + v * 0.32;
            let cx = (bowl_left + bowl_right) * 0.5;
            let rx = (bowl_right - bowl_left) * 0.5;
            o.add_vstem(sx, 0.0, cap, v * 0.92);
            o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.5 + ov, v * 0.96, h * 0.95, 0.28);
            w
        }
        'e' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1040.0
            };
            let bar_y = if cursive { xh * 0.54 } else { xh * 0.53 };
            let lower_end = if cursive {
                2.0 * std::f64::consts::PI - 0.62
            } else {
                2.0 * std::f64::consts::PI - 0.72
            };
            let rx = w * 0.36;
            o.add_stroke_arc_flat(
                w * 0.5,
                xh * 0.5,
                rx,
                xh * 0.50 + ov - h * 0.44,
                0.0,
                lower_end,
                v * 0.96,
                24,
            );
            o.add_hbar(w * 0.5 - rx, w * 0.5 + rx, bar_y, h * 0.95);
            w
        }
        'f' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 640.0 };
            let sx = w * 0.48;
            if cursive {
                // Calligraphic descending cursive italic 'f' with crisp flat cuts.
                o.add_vstem(sx, desc * 0.55, cap * 0.82, v * 0.90);
                o.add_stroke_arc_flat(
                    sx + 170.0,
                    cap * 0.82,
                    170.0,
                    cap * 0.18 + ov - h * 0.42,
                    std::f64::consts::FRAC_PI_2 - 0.32,
                    std::f64::consts::PI,
                    v * 0.96,
                    12,
                );
                o.add_stroke_arc_flat(
                    sx - 165.0,
                    desc * 0.55,
                    165.0,
                    110.0,
                    -std::f64::consts::FRAC_PI_2 - 0.15,
                    0.0,
                    v * 0.96,
                    12,
                );
                let cross_l = if mono { 240.0 } else { pad * 0.75 };
                let cross_r = if mono { w - 240.0 } else { w - pad * 0.65 };
                o.add_hbar(cross_l, cross_r, xh - h * 0.1, h * 0.95);
            } else {
                o.add_vstem(sx, 0.0, cap * 0.83, v * 0.90);
                o.add_stroke_arc_flat(
                    sx + 185.0,
                    cap * 0.83,
                    185.0,
                    cap * 0.17 + ov - h * 0.42,
                    std::f64::consts::FRAC_PI_2 - 0.30,
                    std::f64::consts::PI,
                    v * 0.96,
                    10,
                );
                let cross_l = if mono { 260.0 } else { pad * 0.75 };
                let cross_r = if mono { w - 260.0 } else { w - pad * 0.65 };
                o.add_hbar(cross_l, cross_r, xh - h * 0.1, h * 0.95);
            }
            w
        }
        'g' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = w - pad - v * 0.45;
            let bowl_left = pad + 10.0;
            let bowl_right = sx + v * 0.32;
            let cx = (bowl_left + bowl_right) * 0.5;
            let rx = (bowl_right - bowl_left) * 0.5;
            o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.48 + ov, v * 0.96, h * 0.94, 0.28);
            let tail_y = if cursive { desc * 0.58 } else { desc * 0.50 };
            o.add_vstem(sx, tail_y + 40.0, xh, v * 0.90);
            let tail_left = if cursive { pad + 90.0 } else { pad + 60.0 };
            let tail_cx = (tail_left + sx) * 0.5;
            o.add_cubic_ribbon_flat(
                (sx, tail_y + 40.0),
                (sx, desc * 0.96),
                (tail_cx, desc * 1.02),
                (tail_left, desc * 0.74),
                v * 0.95,
                14,
            );
            w
        }
        'h' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1040.0
            };
            let lx = pad + v * 0.45;
            let rx_stem = w - pad - v * 0.45;
            let cx = (lx + rx_stem) * 0.5;
            let arch_rx = (rx_stem - lx) * 0.5;
            o.add_vstem(lx, 0.0, cap, v * 0.92);
            o.add_stroke_arc_flat(
                cx,
                xh * 0.62,
                arch_rx,
                xh * 0.38 + ov - h * 0.42,
                0.0,
                std::f64::consts::PI,
                v * 0.96,
                14,
            );
            o.add_vstem(rx_stem, 0.0, xh * 0.62, v * 0.92);
            w
        }
        'i' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 440.0 };
            let sx = w * 0.5;
            if cursive {
                o.add_vstem(sx, 120.0, xh, v * 0.92);
                if mono {
                    o.add_hbar(w * 0.28, sx + v * 0.4, xh - h * 0.45, h * 0.96);
                }
                o.add_stroke_arc_flat(
                    sx + 115.0,
                    120.0,
                    115.0,
                    105.0,
                    std::f64::consts::PI,
                    std::f64::consts::PI * 1.72,
                    v * 0.96,
                    10,
                );
            } else {
                o.add_vstem(sx, 0.0, xh, v * 0.92);
                if mono {
                    o.add_hbar(w * 0.28, sx + v * 0.4, xh - h * 0.45, h * 0.96);
                    o.add_hbar(w * 0.26, w * 0.74, h * 0.45, h * 0.96);
                }
            }
            o.add_circle(sx, cap * 0.94, dot_r, true);
            w
        }
        'j' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 480.0 };
            let sx = if mono { w * 0.58 } else { w * 0.56 };
            o.add_vstem(sx, desc * 0.35, xh, v * 0.92);
            if mono {
                o.add_hbar(w * 0.32, sx + v * 0.4, xh - h * 0.45, h * 0.96);
            }
            o.add_stroke_arc_flat(
                sx - 180.0,
                desc * 0.35,
                180.0,
                desc.abs() * 0.50,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.96,
                12,
            );
            o.add_circle(sx, cap * 0.94, dot_r, true);
            w
        }
        'k' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 980.0 };
            let sx = pad + v * 0.45;
            o.add_vstem(sx, 0.0, cap, v * 0.92);
            if cursive {
                // Clean neo-grotesque cursive curved upper arm + sweeping exit leg.
                o.add_cubic_ribbon_flat(
                    (sx + 10.0, xh * 0.44),
                    (w * 0.48, xh * 0.62),
                    (w * 0.68, xh * 0.92),
                    (w - pad - 10.0, xh * 0.98),
                    v * 0.95,
                    12,
                );
                o.add_cubic_ribbon_flat(
                    (w * 0.44, xh * 0.54),
                    (w * 0.58, xh * 0.28),
                    (w * 0.72, 18.0),
                    (w - pad + 18.0, 96.0),
                    d * 0.86,
                    12,
                );
            } else {
                o.add_stroke_segment(w - pad, xh, sx + v * 0.1, xh * 0.38, d * 0.88);
                o.add_stroke_segment(w * 0.42, xh * 0.54, w - pad, 0.0, d * 0.90);
            }
            w
        }
        'l' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 440.0 };
            let sx = w * 0.5;
            if cursive {
                if mono {
                    o.add_hbar(w * 0.30, sx + v * 0.4, cap - h * 0.45, h * 0.94);
                }
                o.add_vstem(sx, 145.0, cap, v * 0.92);
                o.add_stroke_arc_flat(
                    sx + 135.0,
                    145.0,
                    135.0,
                    125.0,
                    std::f64::consts::PI,
                    std::f64::consts::PI * 1.72,
                    v * 0.96,
                    10,
                );
            } else {
                o.add_vstem(sx, 0.0, cap, v * 0.92);
                if mono {
                    o.add_hbar(w * 0.28, sx + v * 0.4, cap - h * 0.45, h * 0.94);
                    o.add_hbar(sx - v * 0.4, w * 0.76, h * 0.45, h * 0.94);
                }
            }
            w
        }
        'm' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1500.0
            };
            let mp = if mono { 104.0 } else { pad };
            let ms = if mono { v * 0.95 } else { v * 0.90 };
            let x0 = mp + ms * 0.45;
            let x2 = w - mp - ms * 0.45;
            let x1 = (x0 + x2) * 0.5;
            o.add_vstem(x0, 0.0, xh, ms);
            o.add_stroke_arc_flat(
                (x0 + x1) * 0.5,
                xh * 0.66,
                (x1 - x0) * 0.5,
                xh * 0.34 + ov - h * 0.42,
                0.0,
                std::f64::consts::PI,
                ms * 0.92,
                12,
            );
            o.add_vstem(x1, 0.0, xh * 0.66, ms);
            o.add_stroke_arc_flat(
                (x1 + x2) * 0.5,
                xh * 0.66,
                (x2 - x1) * 0.5,
                xh * 0.34 + ov - h * 0.42,
                0.0,
                std::f64::consts::PI,
                ms * 0.92,
                12,
            );
            o.add_vstem(x2, 0.0, xh * 0.66, ms);
            w
        }
        'n' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1040.0
            };
            let lx = pad + v * 0.45;
            let rx_stem = w - pad - v * 0.45;
            let cx = (lx + rx_stem) * 0.5;
            let arch_rx = (rx_stem - lx) * 0.5;
            o.add_vstem(lx, 0.0, xh, v * 0.92);
            o.add_stroke_arc_flat(
                cx,
                xh * 0.62,
                arch_rx,
                xh * 0.38 + ov - h * 0.42,
                0.0,
                std::f64::consts::PI,
                v * 0.96,
                14,
            );
            o.add_vstem(rx_stem, 0.0, xh * 0.62, v * 0.92);
            w
        }
        'o' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            o.add_squircle_ring(
                w * 0.5,
                xh * 0.5,
                w * 0.5 - pad,
                xh * 0.5 + ov,
                v * 0.90,
                h * 0.96,
                0.28,
            );
            w
        }
        'p' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = pad + v * 0.45;
            let bowl_left = sx - v * 0.32;
            let bowl_right = w - pad;
            let cx = (bowl_left + bowl_right) * 0.5;
            let rx = (bowl_right - bowl_left) * 0.5;
            o.add_vstem(sx, desc, xh, v * 0.92);
            o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.5 + ov, v * 0.96, h * 0.95, 0.28);
            w
        }
        'q' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let sx = w - pad - v * 0.45;
            let bowl_left = pad;
            let bowl_right = sx + v * 0.32;
            let cx = (bowl_left + bowl_right) * 0.5;
            let rx = (bowl_right - bowl_left) * 0.5;
            o.add_vstem(sx, desc, xh, v * 0.92);
            o.add_squircle_ring(cx, xh * 0.5, rx, xh * 0.5 + ov, v * 0.96, h * 0.95, 0.28);
            w
        }
        'r' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 660.0 };
            let lx = if mono { w * 0.28 } else { pad + v * 0.45 };
            let shoulder_r = if mono { w * 0.78 } else { w - pad * 0.85 };
            let cx = (lx + shoulder_r) * 0.5;
            let arch_rx = (shoulder_r - lx) * 0.5;
            o.add_vstem(lx, 0.0, xh, v * 0.92);
            if cursive {
                o.add_cubic_ribbon_flat(
                    (lx + 10.0, xh * 0.60),
                    (lx + arch_rx * 0.55, xh + ov),
                    (shoulder_r - 20.0, xh + ov),
                    (shoulder_r, xh * 0.74),
                    v * 0.96,
                    12,
                );
            } else {
                o.add_stroke_arc_flat(
                    cx,
                    xh * 0.62,
                    arch_rx,
                    xh * 0.38 + ov - h * 0.42,
                    0.38,
                    std::f64::consts::PI,
                    v * 0.96,
                    12,
                );
            }
            w
        }
        's' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            let hw = v * 0.43;
            let lx = pad + hw + 10.0;
            let rx = w - pad - hw - 10.0;
            let top_y = xh + ov - hw;
            let bot_y = -ov + hw;
            o.add_cubic_chain_flat(
                &[
                    (
                        (rx - 20.0, xh * 0.78),
                        (rx - 10.0, top_y),
                        (lx + 20.0, top_y + 8.0),
                        (lx + 15.0, xh * 0.76),
                    ),
                    (
                        (lx + 15.0, xh * 0.76),
                        (lx, xh * 0.52),
                        (rx, xh * 0.50),
                        (rx, xh * 0.25),
                    ),
                    (
                        (rx, xh * 0.25),
                        (rx, bot_y - 8.0),
                        (lx + 15.0, bot_y),
                        (lx, xh * 0.22),
                    ),
                ],
                v * 0.95,
                12,
            );
            w
        }
        't' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 660.0 };
            let sx = w * 0.44;
            o.add_vstem(sx, xh * 0.22, cap * 0.84, v * 0.90);
            o.add_stroke_arc_flat(
                sx + 170.0,
                xh * 0.22,
                170.0,
                xh * 0.22 + ov - h * 0.42,
                std::f64::consts::PI,
                std::f64::consts::PI * 1.65,
                v * 0.96,
                10,
            );
            let cl = if mono { 240.0 } else { pad * 0.85 };
            let cr = if mono { w - 240.0 } else { w - pad * 0.85 };
            o.add_hbar(cl, cr, xh - h * 0.1, h * 0.95);
            w
        }
        'u' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1040.0
            };
            let lx = pad + v * 0.45;
            let rx_stem = w - pad - v * 0.45;
            let cx = (lx + rx_stem) * 0.5;
            let arch_rx = (rx_stem - lx) * 0.5;
            o.add_vstem(lx, xh * 0.38, xh, v * 0.92);
            o.add_stroke_arc_flat(
                cx,
                xh * 0.38,
                arch_rx,
                xh * 0.38 + ov - h * 0.42,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.96,
                14,
            );
            o.add_vstem(rx_stem, 0.0, xh, v * 0.92);
            w
        }
        'v' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            o.add_stroke_polyline_flat(
                &[(pad + 20.0, xh), (w * 0.5, h * 0.06), (w - pad - 20.0, xh)],
                d * 0.90,
            );
            w
        }
        'w' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1440.0
            };
            let mp = if mono { 104.0 } else { pad };
            o.add_stroke_polyline_flat(
                &[
                    (mp, xh),
                    (w * 0.28, h * 0.06),
                    (w * 0.50, xh * 0.70 - master.ink_trap),
                    (w * 0.72, h * 0.06),
                    (w - mp, xh),
                ],
                if mono { d * 0.95 } else { d * 0.96 },
            );
            w
        }
        'x' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1000.0
            };
            o.add_stroke_segment(pad + 20.0, xh, w - pad - 20.0, 0.0, d * 0.90);
            o.add_stroke_segment(w - pad - 20.0, xh, pad + 20.0, 0.0, d * 0.90);
            w
        }
        'y' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            if cursive {
                // Smooth cursive U-bowl flowing into sweeping descender tail.
                let lx = pad + v * 0.45;
                let rx = w - pad - v * 0.45;
                o.add_vstem(lx, xh * 0.44, xh, v * 0.96);
                o.add_stroke_arc_flat(
                    w * 0.5,
                    xh * 0.44,
                    (rx - lx) * 0.5,
                    xh * 0.40,
                    std::f64::consts::PI,
                    2.0 * std::f64::consts::PI,
                    v * 0.96,
                    12,
                );
                o.add_vstem(rx, desc * 0.42, xh, v * 0.96);
                o.add_cubic_ribbon_flat(
                    (rx, desc * 0.40),
                    (rx, desc * 0.85),
                    (w * 0.52, desc * 0.92),
                    (lx + 40.0, desc * 0.68),
                    v * 0.95,
                    12,
                );
            } else {
                o.add_stroke_polyline_flat(
                    &[(pad + 20.0, xh), (w * 0.50, h * 0.06), (w - pad - 20.0, xh)],
                    d * 0.90,
                );
                o.add_stroke_segment(w * 0.50, 0.0, w * 0.30, desc, d * 0.90);
            }
            w
        }
        'z' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            o.add_hbar(pad + 10.0, w - pad - 10.0, xh - h * 0.45, h * 0.90);
            o.add_hbar(pad + 10.0, w - pad - 10.0, h * 0.45, h * 0.90);
            o.add_stroke_segment(w - pad - 30.0, xh - h * 0.4, pad + 30.0, h * 0.4, d * 0.88);
            w
        }
        // Tabular digits 0-9 (consistent 1120 advance in Normal, 1200 in Mono)
        '0' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_squircle_ring(
                w * 0.5,
                cap * 0.5,
                w * 0.36,
                cap * 0.50 + ov,
                v * 0.92,
                h * 0.88,
                0.28,
            );
            // Clean thin slashed zero keeps counter open at 12-14 px.
            o.add_stroke_segment(w * 0.28, cap * 0.18, w * 0.72, cap * 0.82, d * 0.44);
            w
        }
        '1' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_vstem(w * 0.54, 0.0, cap, v * 0.96);
            o.add_stroke_segment(w * 0.26, cap * 0.76, w * 0.54, cap - h * 0.25, d * 0.86);
            o.add_hbar(w * 0.22, w * 0.86, h * 0.46, h * 0.90);
            w
        }
        '2' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_cubic_chain_flat(
                &[
                    (
                        (w * 0.20, cap * 0.78),
                        (w * 0.24, cap + ov - h * 0.40),
                        (w * 0.54, cap + ov - h * 0.40),
                        (w * 0.78, cap * 0.82),
                    ),
                    (
                        (w * 0.78, cap * 0.82),
                        (w * 0.88, cap * 0.64),
                        (w * 0.72, cap * 0.44),
                        (w * 0.18, h * 0.65),
                    ),
                ],
                v * 0.96,
                14,
            );
            o.add_hbar(w * 0.16, w * 0.88, h * 0.46, h * 0.90);
            w
        }
        '3' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_stroke_arc_flat(
                w * 0.49,
                cap * 0.74,
                w * 0.31,
                cap * 0.26 + ov - h * 0.42,
                -std::f64::consts::FRAC_PI_2,
                std::f64::consts::PI * 0.86,
                v * 0.96,
                14,
            );
            o.add_stroke_arc_flat(
                w * 0.49,
                cap * 0.26,
                w * 0.36,
                cap * 0.26 + ov - h * 0.42,
                -std::f64::consts::PI * 0.86,
                std::f64::consts::FRAC_PI_2,
                v * 0.96,
                14,
            );
            w
        }
        '4' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_vstem(w * 0.72, 0.0, cap, v * 0.92);
            o.add_stroke_segment(w * 0.72, cap - h * 0.2, w * 0.16, cap * 0.34, d * 0.88);
            o.add_hbar(w * 0.14, w * 0.90, cap * 0.34, h * 0.90);
            w
        }
        '5' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            let hw = v * 0.44;
            o.add_hbar(w * 0.22, w * 0.84, cap - h * 0.46, h * 0.90);
            o.add_vstem(w * 0.22 + hw * 0.65, cap * 0.54, cap, v * 0.96);
            o.add_cubic_chain_flat(
                &[
                    (
                        (w * 0.22 + hw * 0.65, cap * 0.56),
                        (w * 0.45, cap * 0.66),
                        (w * 0.84, cap * 0.56),
                        (w * 0.84, cap * 0.30),
                    ),
                    (
                        (w * 0.84, cap * 0.30),
                        (w * 0.84, -ov + hw),
                        (w * 0.45, -ov + hw),
                        (w * 0.19, cap * 0.12),
                    ),
                ],
                v * 0.96,
                12,
            );
            w
        }
        '6' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_squircle_ring(
                w * 0.50,
                cap * 0.30,
                w * 0.34,
                cap * 0.30 + ov,
                v * 0.96,
                h * 0.94,
                0.26,
            );
            o.add_cubic_ribbon_flat(
                (w * 0.18, cap * 0.35),
                (w * 0.20, cap * 0.72),
                (w * 0.46, cap + ov * 0.5),
                (w * 0.76, cap - h * 0.25),
                v * 0.96,
                12,
            );
            w
        }
        '7' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_hbar(w * 0.16, w * 0.86, cap - h * 0.46, h * 0.92);
            o.add_cubic_ribbon_flat(
                (w * 0.84, cap - h * 0.35),
                (w * 0.62, cap * 0.56),
                (w * 0.44, cap * 0.28),
                (w * 0.35, 0.0),
                d * 0.90,
                12,
            );
            w
        }
        '8' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_squircle_ring(
                w * 0.50,
                cap * 0.75,
                w * 0.29,
                cap * 0.25 + ov * 0.6,
                v * 0.95,
                h * 0.78,
                0.26,
            );
            o.add_squircle_ring(
                w * 0.50,
                cap * 0.27,
                w * 0.35,
                cap * 0.27 + ov,
                v * 0.95,
                h * 0.80,
                0.26,
            );
            w
        }
        '9' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o.add_squircle_ring(
                w * 0.50,
                cap * 0.70,
                w * 0.34,
                cap * 0.30 + ov,
                v * 0.96,
                h * 0.94,
                0.26,
            );
            o.add_cubic_ribbon_flat(
                (w * 0.82, cap * 0.65),
                (w * 0.80, cap * 0.28),
                (w * 0.54, -ov * 0.5),
                (w * 0.24, h * 0.25),
                v * 0.96,
                12,
            );
            w
        }
        // Punctuation and programming operators
        '.' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 460.0 };
            o.add_circle(w * 0.5, dot_r, dot_r, true);
            w
        }
        ',' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 460.0 };
            o.add_circle(w * 0.52, dot_r, dot_r * 0.92, true);
            o.add_cubic_ribbon_flat(
                (w * 0.54, dot_r * 0.9),
                (w * 0.55, -80.0),
                (w * 0.45, -185.0),
                (w * 0.30, -245.0),
                dot_r * 0.88,
                10,
            );
            w
        }
        ':' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 460.0 };
            o.add_circle(w * 0.5, xh * 0.14 + dot_r, dot_r * 0.96, true);
            o.add_circle(w * 0.5, xh * 0.78 - dot_r, dot_r * 0.96, true);
            w
        }
        ';' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 460.0 };
            o.add_circle(w * 0.52, dot_r, dot_r * 0.92, true);
            o.add_cubic_ribbon_flat(
                (w * 0.54, dot_r * 0.9),
                (w * 0.55, -80.0),
                (w * 0.45, -185.0),
                (w * 0.30, -245.0),
                dot_r * 0.88,
                10,
            );
            o.add_circle(w * 0.52, xh * 0.78 - dot_r, dot_r * 0.96, true);
            w
        }
        '!' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 460.0 };
            o.add_vstem(w * 0.5, cap * 0.30, cap, v * 0.90);
            o.add_circle(w * 0.5, dot_r, dot_r * 0.96, true);
            w
        }
        '?' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            o.add_stroke_arc_flat(
                w * 0.5,
                cap * 0.74,
                w * 0.28,
                cap * 0.26 + ov - h * 0.42,
                -0.30,
                std::f64::consts::PI - 0.15,
                v * 0.96,
                14,
            );
            o.add_cubic_ribbon_flat(
                (w * 0.76, cap * 0.66),
                (w * 0.72, cap * 0.50),
                (w * 0.50, cap * 0.46),
                (w * 0.50, cap * 0.30),
                v * 0.96,
                10,
            );
            o.add_circle(w * 0.50, dot_r, dot_r * 0.96, true);
            w
        }
        '-' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 900.0 };
            o.add_hbar(pad + 20.0, w - pad - 20.0, xh * 0.58, h * 0.88);
            w
        }
        '_' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            o.add_hbar(40.0, w - 40.0, -220.0, h * 0.96);
            w
        }
        '+' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            o.add_hbar(pad, w - pad, xh * 0.58, h * 0.90);
            o.add_vstem(w * 0.5, xh * 0.58 - 380.0, xh * 0.58 + 380.0, v * 0.96);
            w
        }
        '=' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            o.add_hbar(pad, w - pad, xh * 0.76, h * 0.88);
            o.add_hbar(pad, w - pad, xh * 0.38, h * 0.88);
            w
        }
        '<' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            o.add_stroke_polyline_flat(
                &[
                    (w - pad - 30.0, cap * 0.74),
                    (pad + 30.0, xh * 0.58),
                    (w - pad - 30.0, cap * 0.14),
                ],
                d * 0.88,
            );
            w
        }
        '>' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            o.add_stroke_polyline_flat(
                &[
                    (pad + 30.0, cap * 0.74),
                    (w - pad - 30.0, xh * 0.58),
                    (pad + 30.0, cap * 0.14),
                ],
                d * 0.88,
            );
            w
        }
        '/' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 760.0 };
            o.add_stroke_segment(
                pad + 40.0,
                desc * 0.65,
                w - pad - 40.0,
                cap * 1.02,
                d * 0.86,
            );
            w
        }
        '\\' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 760.0 };
            o.add_stroke_segment(
                pad + 40.0,
                cap * 1.02,
                w - pad - 40.0,
                desc * 0.65,
                d * 0.86,
            );
            w
        }
        '|' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 480.0 };
            o.add_vstem(w * 0.5, desc * 0.90, cap * 1.06, v * 0.95);
            w
        }
        '(' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 580.0 };
            let cx = if mono { w * 0.86 } else { w * 1.32 };
            let rx = if mono { 460.0 } else { w * 0.96 };
            o.add_stroke_arc_flat(
                cx,
                cap * 0.44,
                rx,
                cap * 0.72,
                std::f64::consts::PI - 0.88,
                std::f64::consts::PI + 0.88,
                v * 0.95,
                16,
            );
            w
        }
        ')' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 580.0 };
            let cx = if mono { w * 0.14 } else { -w * 0.32 };
            let rx = if mono { 460.0 } else { w * 0.96 };
            o.add_stroke_arc_flat(cx, cap * 0.44, rx, cap * 0.72, -0.88, 0.88, v * 0.95, 16);
            w
        }
        '[' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 600.0 };
            let lx = if mono { 340.0 } else { 180.0 };
            let rx = if mono { 860.0 } else { w - 120.0 };
            o.add_vstem(lx, desc * 0.72, cap * 1.04, v * 0.95);
            o.add_hbar(lx - v * 0.42, rx, cap * 1.04 - h * 0.41, h * 0.94);
            o.add_hbar(lx - v * 0.42, rx, desc * 0.72 + h * 0.41, h * 0.94);
            w
        }
        ']' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 600.0 };
            let lx = if mono { 340.0 } else { 120.0 };
            let rx = if mono { 860.0 } else { w - 180.0 };
            o.add_vstem(rx, desc * 0.72, cap * 1.04, v * 0.95);
            o.add_hbar(lx, rx + v * 0.42, cap * 1.04 - h * 0.41, h * 0.94);
            o.add_hbar(lx, rx + v * 0.42, desc * 0.72 + h * 0.41, h * 0.94);
            w
        }
        '{' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 720.0 };
            let mid_x = if mono { 580.0 } else { 340.0 };
            let tip_x = if mono { 300.0 } else { 130.0 };
            let end_x = if mono { 860.0 } else { w - 130.0 };
            let mid_y = cap * 0.42;
            o.add_cubic_chain_flat(
                &[
                    (
                        (end_x, cap * 1.02),
                        (mid_x + 40.0, cap * 1.02),
                        (mid_x, cap * 0.90),
                        (mid_x, cap * 0.74),
                    ),
                    (
                        (mid_x, cap * 0.74),
                        (mid_x, cap * 0.56),
                        (mid_x - 40.0, mid_y + 30.0),
                        (tip_x, mid_y),
                    ),
                    (
                        (tip_x, mid_y),
                        (mid_x - 40.0, mid_y - 30.0),
                        (mid_x, cap * 0.28),
                        (mid_x, cap * 0.10),
                    ),
                    (
                        (mid_x, cap * 0.10),
                        (mid_x, desc * 0.58),
                        (mid_x + 40.0, desc * 0.72),
                        (end_x, desc * 0.72),
                    ),
                ],
                v * 0.95,
                10,
            );
            w
        }
        '}' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 720.0 };
            let mid_x = if mono { 620.0 } else { 380.0 };
            let tip_x = if mono { 900.0 } else { 590.0 };
            let end_x = if mono { 340.0 } else { 130.0 };
            let mid_y = cap * 0.42;
            o.add_cubic_chain_flat(
                &[
                    (
                        (end_x, cap * 1.02),
                        (mid_x - 40.0, cap * 1.02),
                        (mid_x, cap * 0.90),
                        (mid_x, cap * 0.74),
                    ),
                    (
                        (mid_x, cap * 0.74),
                        (mid_x, cap * 0.56),
                        (mid_x + 40.0, mid_y + 30.0),
                        (tip_x, mid_y),
                    ),
                    (
                        (tip_x, mid_y),
                        (mid_x + 40.0, mid_y - 30.0),
                        (mid_x, cap * 0.28),
                        (mid_x, cap * 0.10),
                    ),
                    (
                        (mid_x, cap * 0.10),
                        (mid_x, desc * 0.58),
                        (mid_x - 40.0, desc * 0.72),
                        (end_x, desc * 0.72),
                    ),
                ],
                v * 0.95,
                10,
            );
            w
        }
        '\'' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 420.0 };
            o.add_vstem(w * 0.5, cap * 0.66, cap, v * 0.95);
            w
        }
        '"' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 640.0 };
            o.add_vstem(w * 0.34, cap * 0.66, cap, v * 0.95);
            o.add_vstem(w * 0.66, cap * 0.66, cap, v * 0.95);
            w
        }
        '`' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 640.0 };
            o.add_stroke_segment(w * 0.34, cap * 1.02, w * 0.68, cap * 0.74, d * 0.84);
            w
        }
        '~' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1020.0
            };
            o.add_cubic_ribbon_flat(
                (pad, xh * 0.54),
                (w * 0.36, xh * 0.90),
                (w * 0.64, xh * 0.24),
                (w - pad, xh * 0.62),
                v * 0.95,
                16,
            );
            w
        }
        '^' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 940.0 };
            o.add_stroke_polyline_flat(
                &[
                    (pad + 60.0, cap * 0.66),
                    (w * 0.5, cap),
                    (w - pad - 60.0, cap * 0.66),
                ],
                d * 0.82,
            );
            w
        }
        '*' => {
            let w = if mono { f64::from(MONO_ADVANCE) } else { 960.0 };
            let cx = w * 0.5;
            let cy = cap * 0.68;
            let r = 320.0;
            for k in 0..3 {
                let a = (k as f64) * std::f64::consts::PI / 3.0 + std::f64::consts::FRAC_PI_2;
                let ca = crate::math::cos(a);
                let sa = crate::math::sin(a);
                o.add_stroke_segment(cx - r * ca, cy - r * sa, cx + r * ca, cy + r * sa, d * 0.78);
            }
            w
        }
        '#' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1140.0
            };
            o.add_stroke_segment(w * 0.32, cap * 0.04, w * 0.44, cap * 0.96, d * 0.84);
            o.add_stroke_segment(w * 0.62, cap * 0.04, w * 0.74, cap * 0.96, d * 0.84);
            o.add_hbar(pad + 10.0, w - pad - 10.0, cap * 0.66, h * 0.95);
            o.add_hbar(pad - 10.0, w - pad - 30.0, cap * 0.32, h * 0.95);
            w
        }
        '$' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1060.0
            };
            let hw = v * 0.42;
            let lx = pad + hw + 10.0;
            let rx = w - pad - hw - 10.0;
            o.add_cubic_chain_flat(
                &[
                    (
                        (rx - 20.0, cap * 0.80),
                        (rx - 15.0, cap * 0.96),
                        (lx + 20.0, cap * 0.96),
                        (lx + 15.0, cap * 0.74),
                    ),
                    (
                        (lx + 15.0, cap * 0.74),
                        (lx, cap * 0.52),
                        (rx, cap * 0.48),
                        (rx, cap * 0.24),
                    ),
                    (
                        (rx, cap * 0.24),
                        (rx, cap * 0.04),
                        (lx + 20.0, cap * 0.04),
                        (lx, cap * 0.20),
                    ),
                ],
                v * 0.80,
                12,
            );
            o.add_vstem(w * 0.5, -140.0, cap * 1.10, v * 0.66);
            w
        }
        '%' => {
            let w = f64::from(MONO_ADVANCE);
            o.add_stroke_segment(w * 0.22, 0.0, w * 0.78, cap, d * 0.80);
            o.add_squircle_ring(w * 0.28, cap * 0.76, 195.0, 205.0, v * 0.62, h * 0.58, 0.24);
            o.add_squircle_ring(w * 0.72, cap * 0.24, 195.0, 205.0, v * 0.62, h * 0.58, 0.24);
            w
        }
        '&' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1120.0
            };
            o = draw_ampersand_outline(master, w);
            w
        }
        '@' => {
            let w = if mono {
                f64::from(MONO_ADVANCE)
            } else {
                1240.0
            };
            o.add_stroke_arc_flat(
                w * 0.50,
                cap * 0.48,
                w * 0.39,
                cap * 0.49 + ov - h * 0.35,
                -0.60,
                2.0 * std::f64::consts::PI - 0.15,
                v * 0.68,
                24,
            );
            o.add_squircle_ring(w * 0.49, cap * 0.46, 220.0, 235.0, v * 0.62, h * 0.56, 0.24);
            o.add_vstem(w * 0.69, cap * 0.24, cap * 0.70, v * 0.62);
            w
        }
        _ => {
            o.add_stroke_rect(120.0, 0.0, 880.0, cap, s * 0.75);
            1000.0
        }
    };

    (adv.round() as u16, o)
}

fn draw_extra_symbol(cp: u32, master: TypefaceMaster) -> GlyphOutline {
    let v = master.v_stem;
    let h = master.h_bar;
    let d = master.diag_stem;
    let s = d * 0.90;
    let cx = 600.0;
    let cy = 620.0;
    let mut o = GlyphOutline::empty();
    match cp {
        0x00B0 => o.add_ring(cx, 1280.0, 175.0, (175.0 - s * 0.65).max(30.0)),
        0x00B1 => {
            o.add_hbar(220.0, 980.0, 760.0, h * 0.88);
            o.add_vstem(cx, 380.0, 1140.0, v * 0.96);
            o.add_hbar(220.0, 980.0, 180.0, h * 0.88);
        }
        0x00D7 => {
            o.add_stroke_segment(260.0, 280.0, 940.0, 960.0, d * 0.90);
            o.add_stroke_segment(940.0, 280.0, 260.0, 960.0, d * 0.90);
        }
        0x00F7 => {
            o.add_hbar(200.0, 1000.0, cy, h * 0.88);
            o.add_circle(cx, cy + 320.0, s * 0.72, true);
            o.add_circle(cx, cy - 320.0, s * 0.72, true);
        }
        0x0394 => {
            o.add_stroke_polyline(
                &[(160.0, 40.0), (cx, 1440.0), (1040.0, 40.0)],
                d * 0.94,
                true,
            );
        }
        0x03A6 => {
            o.add_vstem(cx, 0.0, 1460.0, v * 0.92);
            o.add_squircle_ring(cx, 730.0, 390.0, 415.0, v * 0.90, h * 0.96, 0.26);
        }
        0x03A8 => {
            o.add_vstem(cx, 0.0, 1460.0, v * 0.92);
            o.add_stroke_arc_flat(
                cx,
                920.0,
                380.0,
                380.0,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.96,
                16,
            );
            o.add_vstem(220.0, 920.0, 1320.0, v * 0.90);
            o.add_vstem(980.0, 920.0, 1320.0, v * 0.90);
        }
        0x03BB => {
            o.add_stroke_segment(240.0, 1440.0, 960.0, 0.0, d * 0.90);
            o.add_stroke_segment(620.0, 740.0, 220.0, 0.0, d * 0.90);
        }
        0x03C8 => {
            o.add_vstem(cx, -260.0, 1080.0, v * 0.90);
            o.add_stroke_arc_flat(
                cx,
                660.0,
                340.0,
                360.0,
                std::f64::consts::PI,
                2.0 * std::f64::consts::PI,
                v * 0.96,
                14,
            );
            o.add_vstem(260.0, 660.0, 1060.0, v * 0.96);
            o.add_vstem(940.0, 660.0, 1060.0, v * 0.96);
        }
        0x2013 => o.add_hbar(120.0, 1080.0, cy, h * 0.88),
        0x2014 => o.add_hbar(0.0, f64::from(MONO_ADVANCE), cy, h * 0.88),
        0x2026 => {
            o.add_circle(220.0, 120.0, s * 0.65, true);
            o.add_circle(600.0, 120.0, s * 0.65, true);
            o.add_circle(980.0, 120.0, s * 0.65, true);
        }
        0x2190 => {
            o.add_hbar(160.0 + s * 0.55, 1060.0, cy, h * 0.90);
            o.add_stroke_polyline_flat(
                &[(480.0, cy + 320.0), (160.0, cy), (480.0, cy - 320.0)],
                d * 0.90,
            );
        }
        0x2191 => {
            o.add_vstem(cx, 120.0, 1180.0 - s * 0.55, v * 0.90);
            o.add_stroke_polyline_flat(
                &[(cx - 300.0, 860.0), (cx, 1180.0), (cx + 300.0, 860.0)],
                d * 0.90,
            );
        }
        0x2192 => {
            o.add_hbar(140.0, 1040.0 - s * 0.55, cy, h * 0.90);
            o.add_stroke_polyline_flat(
                &[(720.0, cy + 320.0), (1040.0, cy), (720.0, cy - 320.0)],
                d * 0.90,
            );
        }
        0x2193 => {
            o.add_vstem(cx, 120.0 + s * 0.55, 1180.0, v * 0.90);
            o.add_stroke_polyline_flat(
                &[(cx - 300.0, 440.0), (cx, 120.0), (cx + 300.0, 440.0)],
                d * 0.90,
            );
        }
        0x2194 => {
            o.add_hbar(120.0 + s * 0.55, 1080.0 - s * 0.55, cy, h * 0.88);
            o.add_stroke_polyline_flat(
                &[(380.0, cy + 280.0), (120.0, cy), (380.0, cy - 280.0)],
                d * 0.88,
            );
            o.add_stroke_polyline_flat(
                &[(820.0, cy + 280.0), (1080.0, cy), (820.0, cy - 280.0)],
                d * 0.88,
            );
        }
        0x2195 => {
            o.add_vstem(cx, 120.0 + s * 0.55, 1180.0 - s * 0.55, v * 0.96);
            o.add_stroke_polyline_flat(
                &[(cx - 260.0, 920.0), (cx, 1180.0), (cx + 260.0, 920.0)],
                d * 0.88,
            );
            o.add_stroke_polyline_flat(
                &[(cx - 260.0, 380.0), (cx, 120.0), (cx + 260.0, 380.0)],
                d * 0.88,
            );
        }
        0x25CB | 0x25CC => o.add_ring(cx, cy, 420.0, 420.0 - s * 0.86),
        0x25CF => o.add_circle(cx, cy, 410.0, true),
        0x25D0 | 0x25D4 => {
            o.add_ring(cx, cy, 420.0, 420.0 - s * 0.82);
            o.add_polygon(
                &[(cx, cy - 410.0), (cx - 410.0, cy), (cx, cy + 410.0)],
                true,
            );
        }
        0x25C8 => {
            o.add_stroke_polyline(
                &[
                    (cx, cy + 430.0),
                    (cx + 430.0, cy),
                    (cx, cy - 430.0),
                    (cx - 430.0, cy),
                ],
                s * 0.78,
                true,
            );
            o.add_polygon(
                &[
                    (cx, cy + 200.0),
                    (cx + 200.0, cy),
                    (cx, cy - 200.0),
                    (cx - 200.0, cy),
                ],
                true,
            );
        }
        0x25C6 => o.add_polygon(
            &[
                (cx, cy + 430.0),
                (cx + 430.0, cy),
                (cx, cy - 430.0),
                (cx - 430.0, cy),
            ],
            true,
        ),
        0x25CE | 0x25C9 | 0x2299 => {
            o.add_ring(cx, cy, 430.0, 430.0 - s * 0.78);
            o.add_circle(cx, cy, 180.0, true);
        }
        0x25A1 | 0x2610 => o.add_stroke_rect(200.0, 220.0, 1000.0, 1020.0, s * 0.82),
        0x25A3 => {
            o.add_stroke_rect(180.0, 200.0, 1020.0, 1040.0, s * 0.78);
            o.add_rect(380.0, 400.0, 820.0, 840.0, true);
        }
        0x25B2 => o.add_polygon(&[(cx, 1040.0), (160.0, 200.0), (1040.0, 200.0)], true),
        0x25BC => o.add_polygon(&[(cx, 200.0), (160.0, 1040.0), (1040.0, 1040.0)], true),
        0x25B6 => o.add_polygon(&[(240.0, 180.0), (1020.0, cy), (240.0, 1060.0)], true),
        0x25C0 => o.add_polygon(&[(960.0, 180.0), (180.0, cy), (960.0, 1060.0)], true),
        0x25E9 | 0x25EB => {
            o.add_stroke_rect(180.0, 200.0, 1020.0, 1040.0, s * 0.78);
            o.add_polygon(&[(180.0, 1040.0), (1020.0, 1040.0), (180.0, 200.0)], true);
        }
        0x2611 => {
            o.add_stroke_rect(180.0, 200.0, 1020.0, 1040.0, s * 0.76);
            o.add_stroke_polyline_flat(&[(320.0, 620.0), (520.0, 400.0), (880.0, 860.0)], s * 0.80);
        }
        0x2612 | 0x22A0 => {
            o.add_stroke_rect(180.0, 200.0, 1020.0, 1040.0, s * 0.76);
            o.add_stroke_segment(320.0, 340.0, 880.0, 900.0, s * 0.74);
            o.add_stroke_segment(880.0, 340.0, 320.0, 900.0, s * 0.74);
        }
        0x229E => {
            o.add_stroke_rect(180.0, 200.0, 1020.0, 1040.0, s * 0.76);
            o.add_stroke_segment(340.0, cy, 860.0, cy, s * 0.76);
            o.add_stroke_segment(cx, 360.0, cx, 880.0, s * 0.76);
        }
        0x26A0 => {
            o.add_stroke_polyline(
                &[(cx, 1080.0), (140.0, 180.0), (1060.0, 180.0)],
                s * 0.82,
                true,
            );
            o.add_stroke_segment(cx, 780.0, cx, 460.0, s * 0.78);
            o.add_circle(cx, 310.0, s * 0.45, true);
        }
        0x26A1 => {
            o.add_polygon(
                &[
                    (700.0, 1140.0),
                    (280.0, 600.0),
                    (600.0, 600.0),
                    (460.0, 120.0),
                    (920.0, 700.0),
                    (600.0, 700.0),
                ],
                true,
            );
        }
        0x2713 => o.add_stroke_polyline_flat(
            &[(180.0, 620.0), (470.0, 280.0), (1020.0, 1040.0)],
            s * 0.96,
        ),
        0x2717 | 0x2716 => {
            o.add_stroke_segment(240.0, 260.0, 960.0, 980.0, s * 0.96);
            o.add_stroke_segment(960.0, 260.0, 240.0, 980.0, s * 0.96);
        }
        0x27F3 => {
            o.add_stroke_arc_flat(
                cx,
                640.0,
                430.0,
                430.0,
                0.4,
                2.0 * std::f64::consts::PI - 0.6,
                s * 0.86,
                20,
            );
            o.add_stroke_polyline_flat(
                &[(835.0, 1050.0), (1010.0, 815.0), (745.0, 755.0)],
                s * 0.76,
            );
        }
        0x2297 => {
            o.add_ring(cx, cy, 430.0, 430.0 - s * 0.78);
            o.add_stroke_segment(330.0, 350.0, 870.0, 890.0, s * 0.74);
            o.add_stroke_segment(870.0, 350.0, 330.0, 890.0, s * 0.74);
        }
        0x2298 => {
            o.add_ring(cx, cy, 430.0, 430.0 - s * 0.78);
            o.add_stroke_segment(310.0, 330.0, 890.0, 910.0, s * 0.78);
        }
        0x231B => {
            o.add_stroke_polyline(
                &[
                    (260.0, 1080.0),
                    (940.0, 1080.0),
                    (260.0, 180.0),
                    (940.0, 180.0),
                ],
                s * 0.82,
                true,
            );
        }
        0x25F7 | 0x25F4 => {
            o.add_ring(cx, cy, 420.0, 420.0 - s * 0.78);
            o.add_stroke_segment(cx, cy, cx, cy + 280.0, s * 0.76);
            o.add_stroke_segment(cx, cy, cx + 240.0, cy, s * 0.76);
        }
        0x26B7 => {
            o.add_ring(380.0, cy, 220.0, (220.0 - s * 0.72).max(24.0));
            o.add_stroke_segment(590.0, cy, 1040.0, cy, s * 0.80);
            o.add_stroke_segment(880.0, cy, 880.0, cy - 220.0, s * 0.76);
        }
        0x00A7 => {
            o.add_stroke_arc_flat(
                cx,
                1135.0,
                265.0,
                250.0,
                0.35,
                std::f64::consts::PI * 1.42,
                s * 0.78,
                14,
            );
            o.add_squircle_ring(cx, 675.0, 275.0, 260.0, v * 0.72, h * 0.68, 0.24);
            o.add_stroke_arc_flat(
                cx,
                215.0,
                265.0,
                250.0,
                std::f64::consts::PI + 0.35,
                std::f64::consts::PI * 2.42,
                s * 0.78,
                14,
            );
        }
        0x00B7 => o.add_circle(cx, cy, s * 0.78, true),
        _ => o.add_stroke_rect(220.0, 240.0, 980.0, 1000.0, s * 0.72),
    }
    o
}

/// Draws full-cell Box Drawing characters (`U+2500..=U+257F`) with seamless edge alignment.
fn draw_box_char(cp: u32, weight: FontWeight) -> GlyphOutline {
    let mut o = GlyphOutline::empty();
    let w_cell = f64::from(MONO_ADVANCE);
    let y0 = f64::from(DESCENDER);
    let y1 = f64::from(ASCENDER);
    let cx = w_cell * 0.5;
    let cy = (y0 + y1) * 0.5;
    let light = match weight {
        FontWeight::Regular => 108.0,
        FontWeight::Bold => 148.0,
    };
    let heavy = light * 1.85;

    let add_h = |o: &mut GlyphOutline, x_start: f64, x_end: f64, t: f64, y_off: f64| {
        o.add_rect(
            x_start,
            cy + y_off - t * 0.5,
            x_end,
            cy + y_off + t * 0.5,
            true,
        );
    };
    let add_v = |o: &mut GlyphOutline, y_start: f64, y_end: f64, t: f64, x_off: f64| {
        o.add_rect(
            cx + x_off - t * 0.5,
            y_start,
            cx + x_off + t * 0.5,
            y_end,
            true,
        );
    };

    // Arms encoding: (left, right, up, down) where 0=none, 1=light, 2=heavy, 3=double.
    let arms: Option<(u8, u8, u8, u8)> = match cp {
        0x2500 => Some((1, 1, 0, 0)),
        0x2501 => Some((2, 2, 0, 0)),
        0x2502 => Some((0, 0, 1, 1)),
        0x2503 => Some((0, 0, 2, 2)),
        0x250C => Some((0, 1, 0, 1)),
        0x250D => Some((0, 2, 0, 1)),
        0x250E => Some((0, 1, 0, 2)),
        0x250F => Some((0, 2, 0, 2)),
        0x2510 => Some((1, 0, 0, 1)),
        0x2511 => Some((2, 0, 0, 1)),
        0x2512 => Some((1, 0, 0, 2)),
        0x2513 => Some((2, 0, 0, 2)),
        0x2514 => Some((0, 1, 1, 0)),
        0x2515 => Some((0, 2, 1, 0)),
        0x2516 => Some((0, 1, 2, 0)),
        0x2517 => Some((0, 2, 2, 0)),
        0x2518 => Some((1, 0, 1, 0)),
        0x2519 => Some((2, 0, 1, 0)),
        0x251A => Some((1, 0, 2, 0)),
        0x251B => Some((2, 0, 2, 0)),
        0x251C => Some((0, 1, 1, 1)),
        0x2520 => Some((0, 1, 2, 2)),
        0x2523 => Some((0, 2, 2, 2)),
        0x2524 => Some((1, 0, 1, 1)),
        0x2528 => Some((1, 0, 2, 2)),
        0x252B => Some((2, 0, 2, 2)),
        0x252C => Some((1, 1, 0, 1)),
        0x252F => Some((2, 2, 0, 1)),
        0x2533 => Some((2, 2, 0, 2)),
        0x2534 => Some((1, 1, 1, 0)),
        0x2537 => Some((2, 2, 1, 0)),
        0x253B => Some((2, 2, 2, 0)),
        0x253C => Some((1, 1, 1, 1)),
        0x254B => Some((2, 2, 2, 2)),
        0x2550 => Some((3, 3, 0, 0)),
        0x2551 => Some((0, 0, 3, 3)),
        0x2554 => Some((0, 3, 0, 3)),
        0x2557 => Some((3, 0, 0, 3)),
        0x255A => Some((0, 3, 3, 0)),
        0x255D => Some((3, 0, 3, 0)),
        0x2560 => Some((0, 3, 3, 3)),
        0x2563 => Some((3, 0, 3, 3)),
        0x2566 => Some((3, 3, 0, 3)),
        0x2569 => Some((3, 3, 3, 0)),
        0x256C => Some((3, 3, 3, 3)),
        0x2574 => Some((1, 0, 0, 0)),
        0x2575 => Some((0, 0, 1, 0)),
        0x2576 => Some((0, 1, 0, 0)),
        0x2577 => Some((0, 0, 0, 1)),
        0x2578 => Some((2, 0, 0, 0)),
        0x2579 => Some((0, 0, 2, 0)),
        0x257A => Some((0, 2, 0, 0)),
        0x257B => Some((0, 0, 0, 2)),
        0x257C => Some((1, 2, 0, 0)),
        0x257D => Some((0, 0, 1, 2)),
        0x257E => Some((2, 1, 0, 0)),
        0x257F => Some((0, 0, 2, 1)),
        _ => None,
    };

    if let Some((l, r, u, d)) = arms {
        const BLEED_X: f64 = 16.0;
        const BLEED_Y: f64 = 12.0;
        let gap = light * 1.45;
        let dbl_t = light * 0.85;
        let dbl_half = dbl_t * 0.5;
        let thick = |k: u8| if k == 2 { heavy } else { light };
        if l == r && l > 0 && u == 0 && d == 0 {
            if l == 3 {
                add_h(&mut o, -BLEED_X, w_cell + BLEED_X, dbl_t, gap);
                add_h(&mut o, -BLEED_X, w_cell + BLEED_X, dbl_t, -gap);
            } else {
                add_h(&mut o, -BLEED_X, w_cell + BLEED_X, thick(l), 0.0);
            }
            return o;
        }
        if u == d && u > 0 && l == 0 && r == 0 {
            if u == 3 {
                add_v(&mut o, y0 - BLEED_Y, y1 + BLEED_Y, dbl_t, -gap);
                add_v(&mut o, y0 - BLEED_Y, y1 + BLEED_Y, dbl_t, gap);
            } else {
                add_v(&mut o, y0 - BLEED_Y, y1 + BLEED_Y, thick(u), 0.0);
            }
            return o;
        }
        if l == 3 {
            let x_end_up = if u == 3 {
                cx - gap + dbl_half
            } else if r == 3 {
                cx
            } else if d == 3 {
                cx + gap + dbl_half
            } else {
                cx + thick(u.max(d)) * 0.5
            };
            let x_end_dn = if d == 3 {
                cx - gap + dbl_half
            } else if r == 3 {
                cx
            } else if u == 3 {
                cx + gap + dbl_half
            } else {
                cx + thick(u.max(d)) * 0.5
            };
            add_h(&mut o, -BLEED_X, x_end_up, dbl_t, gap);
            add_h(&mut o, -BLEED_X, x_end_dn, dbl_t, -gap);
        } else if l > 0 {
            let x_end = if u == 3 || d == 3 {
                cx + gap + dbl_half
            } else {
                cx + thick(u.max(d)) * 0.5
            };
            add_h(&mut o, -BLEED_X, x_end, thick(l), 0.0);
        }
        if r == 3 {
            let x_start_up = if u == 3 {
                cx + gap - dbl_half
            } else if l == 3 {
                cx
            } else if d == 3 {
                cx - gap - dbl_half
            } else {
                cx - thick(u.max(d)) * 0.5
            };
            let x_start_dn = if d == 3 {
                cx + gap - dbl_half
            } else if l == 3 {
                cx
            } else if u == 3 {
                cx - gap - dbl_half
            } else {
                cx - thick(u.max(d)) * 0.5
            };
            add_h(&mut o, x_start_up, w_cell + BLEED_X, dbl_t, gap);
            add_h(&mut o, x_start_dn, w_cell + BLEED_X, dbl_t, -gap);
        } else if r > 0 {
            let x_start = if u == 3 || d == 3 {
                cx - gap - dbl_half
            } else {
                cx - thick(u.max(d)) * 0.5
            };
            add_h(&mut o, x_start, w_cell + BLEED_X, thick(r), 0.0);
        }
        if u == 3 {
            let y_start_l = if l == 3 {
                cy + gap - dbl_half
            } else if d == 3 {
                cy
            } else if r == 3 {
                cy - gap - dbl_half
            } else {
                cy - thick(l.max(r)) * 0.5
            };
            let y_start_r = if r == 3 {
                cy + gap - dbl_half
            } else if d == 3 {
                cy
            } else if l == 3 {
                cy - gap - dbl_half
            } else {
                cy - thick(l.max(r)) * 0.5
            };
            add_v(&mut o, y_start_l, y1 + BLEED_Y, dbl_t, -gap);
            add_v(&mut o, y_start_r, y1 + BLEED_Y, dbl_t, gap);
        } else if u > 0 {
            let y_start = if l == 3 || r == 3 {
                cy - gap - dbl_half
            } else {
                cy - thick(l.max(r)) * 0.5
            };
            add_v(&mut o, y_start, y1 + BLEED_Y, thick(u), 0.0);
        }
        if d == 3 {
            let y_end_l = if l == 3 {
                cy - gap + dbl_half
            } else if u == 3 {
                cy
            } else if r == 3 {
                cy + gap + dbl_half
            } else {
                cy + thick(l.max(r)) * 0.5
            };
            let y_end_r = if r == 3 {
                cy - gap + dbl_half
            } else if u == 3 {
                cy
            } else if l == 3 {
                cy + gap + dbl_half
            } else {
                cy + thick(l.max(r)) * 0.5
            };
            add_v(&mut o, y0 - BLEED_Y, y_end_l, dbl_t, -gap);
            add_v(&mut o, y0 - BLEED_Y, y_end_r, dbl_t, gap);
        } else if d > 0 {
            let y_end = if l == 3 || r == 3 {
                cy + gap + dbl_half
            } else {
                cy + thick(l.max(r)) * 0.5
            };
            add_v(&mut o, y0 - BLEED_Y, y_end, thick(d), 0.0);
        }
        return o;
    }

    // Rounded corners U+256D..=U+2570 with flat-cut quadratic-Bezier quarter-arcs and seam-bleed stems.
    const BLEED_X: f64 = 16.0;
    const BLEED_Y: f64 = 12.0;
    match cp {
        0x256D => {
            o.add_optical_arc_flat(
                cx + 320.0,
                cy - 320.0,
                320.0,
                320.0,
                std::f64::consts::FRAC_PI_2,
                std::f64::consts::PI,
                light,
                light,
            );
            add_h(&mut o, cx + 320.0, w_cell + BLEED_X, light, 0.0);
            add_v(&mut o, y0 - BLEED_Y, cy - 320.0, light, 0.0);
        }
        0x256E => {
            o.add_optical_arc_flat(
                cx - 320.0,
                cy - 320.0,
                320.0,
                320.0,
                0.0,
                std::f64::consts::FRAC_PI_2,
                light,
                light,
            );
            add_h(&mut o, -BLEED_X, cx - 320.0, light, 0.0);
            add_v(&mut o, y0 - BLEED_Y, cy - 320.0, light, 0.0);
        }
        0x256F => {
            o.add_optical_arc_flat(
                cx - 320.0,
                cy + 320.0,
                320.0,
                320.0,
                -std::f64::consts::FRAC_PI_2,
                0.0,
                light,
                light,
            );
            add_h(&mut o, -BLEED_X, cx - 320.0, light, 0.0);
            add_v(&mut o, cy + 320.0, y1 + BLEED_Y, light, 0.0);
        }
        0x2570 => {
            o.add_optical_arc_flat(
                cx + 320.0,
                cy + 320.0,
                320.0,
                320.0,
                std::f64::consts::PI,
                std::f64::consts::PI * 1.5,
                light,
                light,
            );
            add_h(&mut o, cx + 320.0, w_cell + BLEED_X, light, 0.0);
            add_v(&mut o, cy + 320.0, y1 + BLEED_Y, light, 0.0);
        }
        // Diagonals U+2571..=U+2573 (box-clipped strictly to bleed bounds)
        0x2571..=0x2573 => {
            let lx = -BLEED_X;
            let rx = w_cell + BLEED_X;
            let by = y0 - BLEED_Y;
            let ty = y1 + BLEED_Y;
            let span_x = rx - lx;
            let span_y = ty - by;
            let diag_len = (span_x * span_x + span_y * span_y).sqrt();
            let hw = light * 0.5;
            let hx = hw * diag_len / span_y;
            let hy = hw * diag_len / span_x;
            if cp == 0x2571 || cp == 0x2573 {
                o.add_polygon(
                    &[
                        (lx, by),
                        (lx + hx, by),
                        (rx, ty - hy),
                        (rx, ty),
                        (rx - hx, ty),
                        (lx, by + hy),
                    ],
                    true,
                );
            }
            if cp == 0x2572 || cp == 0x2573 {
                o.add_polygon(
                    &[
                        (lx, ty),
                        (lx + hx, ty),
                        (rx, by + hy),
                        (rx, by),
                        (rx - hx, by),
                        (lx, ty - hy),
                    ],
                    true,
                );
            }
        }
        // Dashed / mixed variants cleanly synthesize continuous or dashed lines.
        _ => {
            if (0x2504..=0x250B).contains(&cp) {
                if cp.is_multiple_of(2) {
                    add_h(&mut o, 0.0, 340.0, light, 0.0);
                    add_h(&mut o, 460.0, 760.0, light, 0.0);
                    add_h(&mut o, 880.0, w_cell, light, 0.0);
                } else {
                    add_v(&mut o, y0, y0 + 500.0, light, 0.0);
                    add_v(&mut o, y0 + 750.0, y0 + 1250.0, light, 0.0);
                    add_v(&mut o, y0 + 1500.0, y1, light, 0.0);
                }
            } else {
                add_h(&mut o, 0.0, w_cell, light, 0.0);
                add_v(&mut o, y0, y1, light, 0.0);
            }
        }
    }
    o
}

/// Draws full-cell Block Elements (`U+2580..=U+259F`) with calibrated seam bleed.
fn draw_block_char(cp: u32) -> GlyphOutline {
    const BLEED_X: f64 = 16.0;
    const BLEED_Y: f64 = 12.0;
    let mut o = GlyphOutline::empty();
    let w = f64::from(MONO_ADVANCE);
    let y0 = f64::from(DESCENDER);
    let y1 = f64::from(ASCENDER);
    let h = y1 - y0;
    let mut add_bled = |x0: f64, by: f64, x1: f64, ty: f64| {
        let lx = if x0 <= 0.5 { x0 - BLEED_X } else { x0 };
        let rx = if x1 >= w - 0.5 { x1 + BLEED_X } else { x1 };
        let b = if by <= y0 + 0.5 { by - BLEED_Y } else { by };
        let t = if ty >= y1 - 0.5 { ty + BLEED_Y } else { ty };
        o.add_rect(lx, b, rx, t, true);
    };
    match cp {
        0x2580 => add_bled(0.0, y0 + h * 0.5, w, y1),
        0x2581..=0x2588 => {
            let eighths = f64::from(cp - 0x2580);
            add_bled(0.0, y0, w, y0 + h * (eighths / 8.0));
        }
        0x2589..=0x258F => {
            let eighths = f64::from(0x2590 - cp);
            add_bled(0.0, y0, w * (eighths / 8.0), y1);
        }
        0x2590 => add_bled(w * 0.5, y0, w, y1),
        0x2591..=0x2593 => {
            let density = match cp {
                0x2591 => 2,
                0x2592 => 3,
                _ => 4,
            };
            let cell = 240.0;
            let dot = 60.0 + f64::from(density) * 28.0;
            let mut y = y0;
            let mut row = 0usize;
            while y < y1 - 20.0 {
                let mut x = if row.is_multiple_of(2) {
                    0.0
                } else {
                    cell * 0.5
                };
                while x < w - 20.0 {
                    o.add_rect(x, y, (x + dot).min(w), (y + dot).min(y1), true);
                    x += cell;
                }
                y += cell;
                row += 1;
            }
        }
        0x2594 => add_bled(0.0, y1 - h / 8.0, w, y1),
        0x2595 => add_bled(w - w / 8.0, y0, w, y1),
        0x2596 => add_bled(0.0, y0, w * 0.5, y0 + h * 0.5),
        0x2597 => add_bled(w * 0.5, y0, w, y0 + h * 0.5),
        0x2598 => add_bled(0.0, y0 + h * 0.5, w * 0.5, y1),
        0x2599 => {
            add_bled(0.0, y0, w * 0.5, y1);
            add_bled(w * 0.5, y0, w, y0 + h * 0.5);
        }
        0x259A => {
            add_bled(0.0, y0 + h * 0.5, w * 0.5, y1);
            add_bled(w * 0.5, y0, w, y0 + h * 0.5);
        }
        0x259B => {
            add_bled(0.0, y0 + h * 0.5, w, y1);
            add_bled(0.0, y0, w * 0.5, y0 + h * 0.5);
        }
        0x259C => {
            add_bled(0.0, y0 + h * 0.5, w, y1);
            add_bled(w * 0.5, y0, w, y0 + h * 0.5);
        }
        0x259D => add_bled(w * 0.5, y0 + h * 0.5, w, y1),
        0x259E => {
            add_bled(w * 0.5, y0 + h * 0.5, w, y1);
            add_bled(0.0, y0, w * 0.5, y0 + h * 0.5);
        }
        0x259F => {
            add_bled(w * 0.5, y0, w, y1);
            add_bled(0.0, y0, w * 0.5, y0 + h * 0.5);
        }
        _ => add_bled(0.0, y0, w, y1),
    }
    o
}
