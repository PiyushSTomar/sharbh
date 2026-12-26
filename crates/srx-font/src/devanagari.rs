//! Core geometric Devanagari script generator (`U+0900..=U+097F`) for Sharbh Apache-2.0 Nerd Fonts.
//!
//! Uses a unified Shirorekha (headline bar) at `y = 1220` so connected words such as
//! `शरभ`, `शूलिनी`, and `प्रत्यङ्गिरा` align continuously along the top bar.

use crate::latin::{FontStyle, FontWeight, GeneratedGlyph, GlyphMetricMode};
use crate::outline::{GlyphOutline, ITALIC_SLANT_TAN, MONO_ADVANCE, X_HEIGHT};
use std::f64::consts::PI;

const SHIRO_Y: f64 = 1220.0;
const BASE_Y: f64 = 80.0;

const fn deva_stroke(weight: FontWeight) -> f64 {
    match weight {
        FontWeight::Regular => 182.0,
        FontWeight::Bold => 268.0,
    }
}

fn add_shirorekha(o: &mut GlyphOutline, x0: f64, x1: f64, s: f64) {
    let h = s * 0.88;
    let lx = if x0 <= 1.0 { x0 - 18.0 } else { x0 };
    let rx = if x1 >= 419.0 { x1 + 18.0 } else { x1 };
    o.add_rect(lx, SHIRO_Y - h, rx, SHIRO_Y, true);
}

fn add_stem(o: &mut GlyphOutline, x: f64, y0: f64, y1: f64, s: f64) {
    o.add_stroke_segment(x, y0, x, y1, s * 0.90);
}

fn add_nukta(o: &mut GlyphOutline, cx: f64, cy: f64, s: f64) {
    o.add_circle(cx, cy, (s * 0.50).max(48.0), true);
}

fn add_matra_top_stroke(o: &mut GlyphOutline, x: f64, lean_left: f64, s: f64) {
    o.add_cubic_ribbon_flat(
        (x, SHIRO_Y - 12.0),
        (x - lean_left * 0.45, SHIRO_Y + 190.0),
        (x - lean_left * 0.95, SHIRO_Y + 320.0),
        (x - lean_left - 135.0, SHIRO_Y + 335.0),
        s * 0.78,
        12,
    );
}

fn add_loop(o: &mut GlyphOutline, cx: f64, cy: f64, r: f64, s: f64) {
    o.add_ring(cx, cy, r, (r - s * 0.72).max(40.0));
}

/// Draws a single Devanagari glyph; returns `(advance, is_combining, outline)`.
fn draw_deva(
    cp: u32,
    weight: FontWeight,
    metric_mode: GlyphMetricMode,
) -> (u16, bool, GlyphOutline) {
    let s = deva_stroke(weight);
    let mut o = GlyphOutline::empty();
    let w = f64::from(MONO_ADVANCE);
    let mid = (SHIRO_Y + BASE_Y) * 0.5;
    let stem_x = 890.0;

    match cp {
        // Signs U+0901..=U+0903
        0x0901 => {
            // ँ Chandrabindu (combining)
            o.add_stroke_arc_flat(
                -580.0,
                SHIRO_Y + 230.0,
                210.0,
                120.0,
                PI * 1.1,
                PI * 1.9,
                s * 0.68,
                12,
            );
            o.add_circle(-580.0, SHIRO_Y + 290.0, (s * 0.44).max(44.0), true);
            return (0, true, o);
        }
        0x0902 => {
            // ं Anusvara (combining)
            o.add_circle(-580.0, SHIRO_Y + 220.0, (s * 0.58).max(56.0), true);
            return (0, true, o);
        }
        0x0903 => {
            // ः Visarga (spacing)
            add_loop(&mut o, 420.0, mid + 240.0, 130.0, s * 0.80);
            add_loop(&mut o, 420.0, mid - 200.0, 130.0, s * 0.80);
            return (840, false, o);
        }
        // Independent Vowels U+0905..=U+0914
        0x0905 => {
            // अ
            add_shirorekha(&mut o, 560.0, w, s);
            add_stem(&mut o, 920.0, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(520.0, mid, 920.0, mid, s * 0.84);
            o.add_stroke_arc_flat(
                360.0,
                mid + 220.0,
                200.0,
                190.0,
                -PI * 0.4,
                PI * 1.1,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                380.0,
                mid - 210.0,
                240.0,
                230.0,
                -PI * 0.9,
                PI * 0.55,
                s * 0.86,
                14,
            );
            return (MONO_ADVANCE, false, o);
        }
        0x0906 => {
            // आ
            add_shirorekha(&mut o, 520.0, w, s);
            add_stem(&mut o, 760.0, BASE_Y, SHIRO_Y, s);
            add_stem(&mut o, 1020.0, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(460.0, mid, 760.0, mid, s * 0.82);
            o.add_stroke_arc_flat(
                320.0,
                mid + 220.0,
                175.0,
                190.0,
                -PI * 0.4,
                PI * 1.1,
                s * 0.84,
                14,
            );
            o.add_stroke_arc_flat(
                340.0,
                mid - 210.0,
                210.0,
                230.0,
                -PI * 0.9,
                PI * 0.55,
                s * 0.84,
                14,
            );
            return (MONO_ADVANCE, false, o);
        }
        0x0907 | 0x0908 => {
            // इ ई
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 190.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                520.0,
                mid + 180.0,
                240.0,
                170.0,
                PI * 0.4,
                PI * 1.5,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                560.0,
                mid - 160.0,
                260.0,
                190.0,
                -PI * 0.5,
                PI * 0.5,
                s * 0.86,
                14,
            );
            o.add_stroke_polyline_flat(
                &[
                    (640.0, mid - 340.0),
                    (420.0, BASE_Y + 40.0),
                    (840.0, BASE_Y - 40.0),
                ],
                s * 0.82,
            );
            if cp == 0x0908 {
                o.add_stroke_arc_flat(
                    660.0,
                    SHIRO_Y + 120.0,
                    220.0,
                    220.0,
                    PI * 0.1,
                    PI * 0.95,
                    s * 0.78,
                    12,
                );
            }
            return (MONO_ADVANCE, false, o);
        }
        0x0909 | 0x090A => {
            // उ ऊ
            add_shirorekha(&mut o, 0.0, w, s);
            o.add_stroke_arc_flat(
                520.0,
                mid + 240.0,
                240.0,
                210.0,
                -PI * 0.4,
                PI * 0.95,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                540.0,
                mid - 210.0,
                290.0,
                250.0,
                -PI * 0.9,
                PI * 0.5,
                s * 0.86,
                14,
            );
            if cp == 0x090A {
                o.add_stroke_polyline_flat(
                    &[
                        (790.0, mid - 20.0),
                        (990.0, mid - 160.0),
                        (1040.0, BASE_Y + 40.0),
                    ],
                    s * 0.82,
                );
            }
            return (MONO_ADVANCE, false, o);
        }
        0x090B | 0x090C => {
            // ऋ ऌ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 580.0, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[(200.0, mid + 260.0), (580.0, mid), (200.0, mid - 240.0)],
                s * 0.84,
            );
            o.add_stroke_segment(580.0, mid, 880.0, mid + 240.0, s * 0.82);
            o.add_stroke_arc_flat(
                860.0,
                mid - 140.0,
                190.0,
                240.0,
                -PI * 0.8,
                PI * 0.85,
                s * 0.82,
                14,
            );
            if cp == 0x090C {
                o.add_stroke_segment(220.0, BASE_Y, 960.0, BASE_Y, s * 0.72);
            }
            return (MONO_ADVANCE, false, o);
        }
        0x090D | 0x090F | 0x0910 => {
            // ऍ ए ऐ
            add_shirorekha(&mut o, 0.0, w, s);
            o.add_stroke_polyline_flat(
                &[(300.0, SHIRO_Y), (300.0, mid - 60.0), (620.0, BASE_Y)],
                s * 0.88,
            );
            o.add_stroke_polyline_flat(
                &[(880.0, SHIRO_Y), (880.0, mid + 80.0), (620.0, mid - 40.0)],
                s * 0.86,
            );
            if cp == 0x0910 {
                add_matra_top_stroke(&mut o, 760.0, 180.0, s);
            } else if cp == 0x090D {
                o.add_stroke_arc_flat(
                    600.0,
                    SHIRO_Y + 230.0,
                    210.0,
                    120.0,
                    PI * 1.1,
                    PI * 1.9,
                    s * 0.68,
                    12,
                );
            }
            return (MONO_ADVANCE, false, o);
        }
        0x0911 | 0x0913 | 0x0914 => {
            // ऑ ओ औ
            add_shirorekha(&mut o, 520.0, w, s);
            add_stem(&mut o, 760.0, BASE_Y, SHIRO_Y, s);
            add_stem(&mut o, 1020.0, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(460.0, mid, 760.0, mid, s * 0.82);
            o.add_stroke_arc_flat(
                320.0,
                mid + 220.0,
                175.0,
                190.0,
                -PI * 0.4,
                PI * 1.1,
                s * 0.84,
                14,
            );
            o.add_stroke_arc_flat(
                340.0,
                mid - 210.0,
                210.0,
                230.0,
                -PI * 0.9,
                PI * 0.55,
                s * 0.84,
                14,
            );
            match cp {
                0x0911 => o.add_stroke_arc_flat(
                    1020.0,
                    SHIRO_Y + 230.0,
                    200.0,
                    120.0,
                    PI * 1.1,
                    PI * 1.9,
                    s * 0.68,
                    12,
                ),
                0x0913 => add_matra_top_stroke(&mut o, 1020.0, 220.0, s),
                _ => {
                    add_matra_top_stroke(&mut o, 920.0, 210.0, s);
                    add_matra_top_stroke(&mut o, 1080.0, 180.0, s);
                }
            }
            return (MONO_ADVANCE, false, o);
        }
        // Consonants U+0915..=U+0939 + 0929, 0931, 0933, 0934
        0x0915 => {
            // क
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 390.0, mid, 210.0, s);
            o.add_stroke_arc_flat(
                790.0,
                mid - 40.0,
                220.0,
                240.0,
                -PI * 0.45,
                PI * 0.95,
                s * 0.86,
                14,
            );
        }
        0x0916 => {
            // ख
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[
                    (220.0, SHIRO_Y),
                    (430.0, mid + 40.0),
                    (220.0, mid - 120.0),
                    (540.0, BASE_Y + 80.0),
                    (stem_x, BASE_Y + 180.0),
                ],
                s * 0.84,
            );
            add_loop(&mut o, 710.0, mid - 40.0, 175.0, s * 0.86);
        }
        0x0917 => {
            // ग
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_stem(&mut o, 460.0, mid - 180.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                340.0,
                mid - 180.0,
                140.0,
                140.0,
                PI * 0.2,
                PI * 1.9,
                s * 0.84,
                12,
            );
        }
        0x0918 => {
            // घ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                440.0,
                mid + 180.0,
                220.0,
                180.0,
                PI * 0.5,
                PI * 1.55,
                s * 0.86,
                12,
            );
            o.add_stroke_arc_flat(
                520.0,
                mid - 170.0,
                280.0,
                200.0,
                PI * 0.7,
                PI * 1.95,
                s * 0.86,
                14,
            );
            o.add_stroke_segment(790.0, mid - 140.0, stem_x, mid - 80.0, s * 0.82);
        }
        0x0919 => {
            // ङ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 190.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                540.0,
                mid + 190.0,
                240.0,
                160.0,
                PI * 0.4,
                PI * 1.5,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                560.0,
                mid - 170.0,
                260.0,
                210.0,
                -PI * 0.9,
                PI * 0.5,
                s * 0.86,
                14,
            );
            add_nukta(&mut o, 990.0, mid + 30.0, s);
        }
        0x091A => {
            // च
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(190.0, mid + 120.0, 560.0, mid + 120.0, s * 0.86);
            o.add_stroke_arc_flat(
                620.0,
                mid - 100.0,
                280.0,
                230.0,
                PI * 0.9,
                PI * 2.0,
                s * 0.86,
                14,
            );
        }
        0x091B => {
            // छ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 690.0, mid + 240.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                440.0,
                mid + 220.0,
                220.0,
                190.0,
                PI * 0.4,
                PI * 1.5,
                s * 0.84,
                14,
            );
            o.add_stroke_arc_flat(
                480.0,
                mid - 160.0,
                270.0,
                240.0,
                PI * 0.7,
                PI * 2.2,
                s * 0.86,
                16,
            );
            add_loop(&mut o, 760.0, mid - 130.0, 150.0, s * 0.80);
        }
        0x091C => {
            // ज
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(560.0, mid + 60.0, stem_x, mid + 60.0, s * 0.86);
            o.add_stroke_arc_flat(
                380.0,
                mid - 40.0,
                230.0,
                270.0,
                PI * 0.95,
                PI * 2.15,
                s * 0.86,
                14,
            );
        }
        0x091D => {
            // झ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 960.0, BASE_Y, SHIRO_Y, s);
            add_stem(&mut o, 420.0, SHIRO_Y - 190.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                360.0,
                mid + 180.0,
                190.0,
                150.0,
                PI * 0.4,
                PI * 1.5,
                s * 0.82,
                12,
            );
            o.add_stroke_arc_flat(
                390.0,
                mid - 140.0,
                220.0,
                180.0,
                -PI * 0.5,
                PI * 0.5,
                s * 0.82,
                12,
            );
            o.add_stroke_segment(620.0, mid, 960.0, mid, s * 0.82);
        }
        0x091E => {
            // ञ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(620.0, mid + 40.0, stem_x, mid + 40.0, s * 0.84);
            o.add_stroke_arc_flat(
                360.0,
                mid,
                260.0,
                260.0,
                -PI * 0.65,
                PI * 0.72,
                s * 0.86,
                16,
            );
        }
        0x091F => {
            // ट
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 220.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                600.0,
                mid - 80.0,
                340.0,
                360.0,
                PI * 0.45,
                PI * 1.85,
                s * 0.90,
                18,
            );
        }
        0x0920 => {
            // ठ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 220.0, SHIRO_Y, s);
            add_loop(&mut o, 600.0, mid - 110.0, 340.0, s);
        }
        0x0921 => {
            // ड
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 190.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                540.0,
                mid + 190.0,
                240.0,
                160.0,
                PI * 0.4,
                PI * 1.5,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                560.0,
                mid - 170.0,
                260.0,
                220.0,
                -PI * 0.9,
                PI * 0.5,
                s * 0.86,
                14,
            );
        }
        0x0922 => {
            // ढ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, SHIRO_Y - 220.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                600.0,
                mid - 60.0,
                340.0,
                350.0,
                PI * 0.45,
                PI * 1.85,
                s * 0.90,
                18,
            );
            add_loop(&mut o, 760.0, BASE_Y + 210.0, 145.0, s * 0.82);
        }
        0x0923 => {
            // ण
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 940.0, BASE_Y, SHIRO_Y, s);
            add_stem(&mut o, 240.0, mid - 60.0, SHIRO_Y, s);
            add_stem(&mut o, 640.0, mid - 60.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(440.0, mid - 60.0, 200.0, 260.0, PI, PI * 2.0, s * 0.88, 14);
        }
        0x0924 => {
            // त
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(360.0, mid + 140.0, stem_x, mid + 140.0, s * 0.86);
            o.add_stroke_arc_flat(
                420.0,
                BASE_Y + 210.0,
                220.0,
                360.0,
                PI * 0.45,
                PI * 1.25,
                s * 0.86,
                14,
            );
        }
        0x0925 => {
            // थ
            add_shirorekha(&mut o, 540.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 330.0, mid + 240.0, 175.0, s * 0.82);
            o.add_stroke_arc_flat(
                480.0,
                mid - 40.0,
                240.0,
                250.0,
                PI * 0.65,
                PI * 1.9,
                s * 0.86,
                14,
            );
            o.add_stroke_segment(680.0, mid - 120.0, stem_x, mid - 80.0, s * 0.82);
        }
        0x0926 => {
            // द
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 620.0, SHIRO_Y - 210.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                560.0,
                mid - 10.0,
                300.0,
                330.0,
                PI * 0.45,
                PI * 1.85,
                s * 0.90,
                18,
            );
            o.add_stroke_polyline_flat(
                &[(760.0, BASE_Y + 260.0), (880.0, BASE_Y - 10.0)],
                s * 0.84,
            );
        }
        0x0927 => {
            // ध
            add_shirorekha(&mut o, 560.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 330.0, mid + 240.0, 170.0, s * 0.82);
            o.add_stroke_arc_flat(
                490.0,
                mid + 60.0,
                220.0,
                170.0,
                PI * 0.6,
                PI * 1.5,
                s * 0.82,
                12,
            );
            o.add_stroke_arc_flat(
                540.0,
                mid - 180.0,
                260.0,
                200.0,
                PI * 0.8,
                PI * 1.95,
                s * 0.86,
                14,
            );
        }
        0x0928 | 0x0929 => {
            // न ऩ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_segment(360.0, mid + 60.0, stem_x, mid + 60.0, s * 0.86);
            add_loop(&mut o, 310.0, mid - 10.0, 150.0, s * 0.82);
            if cp == 0x0929 {
                add_nukta(&mut o, 540.0, BASE_Y - 10.0, s);
            }
        }
        0x092A => {
            // प
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[
                    (260.0, SHIRO_Y),
                    (260.0, mid - 140.0),
                    (stem_x, mid - 140.0),
                ],
                s * 0.90,
            );
        }
        0x092B => {
            // फ
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 600.0, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[(220.0, SHIRO_Y), (220.0, mid - 80.0), (600.0, mid - 80.0)],
                s * 0.88,
            );
            o.add_stroke_arc_flat(
                800.0,
                mid - 40.0,
                220.0,
                250.0,
                -PI * 0.45,
                PI * 0.95,
                s * 0.86,
                14,
            );
        }
        0x092C => {
            // ब
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 510.0, mid, 320.0, s * 0.90);
            o.add_stroke_segment(280.0, mid + 180.0, 740.0, mid - 180.0, s * 0.80);
        }
        0x092D => {
            // भ
            add_shirorekha(&mut o, 520.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 330.0, mid + 280.0, 165.0, s * 0.82);
            o.add_stroke_polyline_flat(
                &[
                    (480.0, mid + 260.0),
                    (480.0, BASE_Y + 120.0),
                    (240.0, mid - 120.0),
                    (stem_x, mid - 120.0),
                ],
                s * 0.86,
            );
        }
        0x092E => {
            // म
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[
                    (360.0, SHIRO_Y),
                    (360.0, mid - 140.0),
                    (stem_x, mid - 140.0),
                ],
                s * 0.88,
            );
            o.add_stroke_segment(200.0, mid - 140.0, 360.0, mid - 140.0, s * 0.86);
            add_loop(&mut o, 290.0, mid - 140.0, 130.0, s * 0.78);
        }
        0x092F => {
            // य
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                380.0,
                mid + 180.0,
                220.0,
                190.0,
                -PI * 0.4,
                PI * 0.85,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                490.0,
                mid - 180.0,
                290.0,
                210.0,
                PI * 0.75,
                PI * 2.0,
                s * 0.86,
                14,
            );
        }
        0x0930 | 0x0931 => {
            // र ऱ
            add_shirorekha(&mut o, 0.0, w, s);
            o.add_stroke_arc_flat(
                520.0,
                mid + 180.0,
                280.0,
                240.0,
                -PI * 0.55,
                PI * 0.65,
                s * 0.90,
                14,
            );
            o.add_stroke_segment(460.0, mid - 50.0, 820.0, BASE_Y, s * 0.90);
            if cp == 0x0931 {
                add_nukta(&mut o, 360.0, BASE_Y + 40.0, s);
            }
        }
        0x0932 => {
            // ल
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                330.0,
                mid - 120.0,
                210.0,
                240.0,
                PI * 0.25,
                PI * 1.5,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                680.0,
                mid - 60.0,
                210.0,
                220.0,
                PI * 0.1,
                PI * 1.25,
                s * 0.86,
                14,
            );
        }
        0x0933 | 0x0934 => {
            // ळ ऴ
            add_shirorekha(&mut o, 0.0, w, s);
            o.add_stroke_arc_flat(
                340.0,
                mid - 100.0,
                200.0,
                240.0,
                PI * 0.35,
                PI * 1.55,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                720.0,
                mid + 40.0,
                260.0,
                280.0,
                -PI * 0.5,
                PI * 1.15,
                s * 0.86,
                16,
            );
            add_stem(&mut o, 720.0, mid + 320.0, SHIRO_Y, s);
            if cp == 0x0934 {
                add_nukta(&mut o, 600.0, BASE_Y - 10.0, s);
            }
        }
        0x0935 => {
            // व
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 530.0, mid - 20.0, 320.0, s * 0.90);
        }
        0x0936 => {
            // श: open upper-left loop + sweeping flat-cut curved belly + crisp tail
            add_shirorekha(&mut o, 560.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            add_loop(&mut o, 290.0, 965.0, 130.0, s * 0.78);
            o.add_cubic_chain_flat(
                &[(
                    (405.0, 990.0),
                    (635.0, 995.0),
                    (660.0, 620.0),
                    (255.0, 390.0),
                )],
                s * 0.84,
                16,
            );
            o.add_stroke_segment(265.0, 415.0, 660.0, BASE_Y, s * 0.84);
        }
        0x0937 => {
            // ष
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_polyline_flat(
                &[
                    (260.0, SHIRO_Y),
                    (260.0, mid - 140.0),
                    (stem_x, mid - 140.0),
                ],
                s * 0.88,
            );
            o.add_stroke_segment(260.0, mid + 220.0, stem_x, mid - 220.0, s * 0.82);
        }
        0x0938 => {
            // स
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                340.0,
                mid + 200.0,
                210.0,
                220.0,
                -PI * 0.55,
                PI * 0.65,
                s * 0.86,
                14,
            );
            o.add_stroke_segment(280.0, mid - 20.0, 560.0, BASE_Y, s * 0.86);
            o.add_stroke_segment(480.0, mid + 20.0, stem_x, mid + 20.0, s * 0.82);
        }
        0x0939 => {
            // ह
            add_shirorekha(&mut o, 0.0, w, s);
            add_stem(&mut o, 620.0, SHIRO_Y - 210.0, SHIRO_Y, s);
            o.add_stroke_arc_flat(
                540.0,
                mid + 140.0,
                240.0,
                170.0,
                PI * 0.45,
                PI * 1.5,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                590.0,
                mid - 180.0,
                280.0,
                210.0,
                PI * 0.25,
                PI * 1.5,
                s * 0.86,
                14,
            );
        }
        // Nukta (combining) and Avagraha
        0x093C => {
            add_nukta(&mut o, -580.0, BASE_Y - 90.0, s);
            return (0, true, o);
        }
        0x093D => {
            // ऽ Avagraha
            o.add_stroke_arc_flat(
                440.0,
                mid + 180.0,
                200.0,
                190.0,
                -PI * 0.5,
                PI * 0.75,
                s * 0.84,
                14,
            );
            o.add_stroke_arc_flat(
                460.0,
                mid - 190.0,
                220.0,
                200.0,
                PI * 0.6,
                PI * 2.0,
                s * 0.84,
                14,
            );
            return (920, false, o);
        }
        // Dependent Vowel Signs (Matras) & Virama U+093E..=U+094D
        0x093E => {
            // ा (spacing)
            let (matra_adv, shiro_w, stem_x_m) = match metric_mode {
                GlyphMetricMode::Mono => (MONO_ADVANCE, f64::from(MONO_ADVANCE), 600.0),
                GlyphMetricMode::Proportional => (620, 620.0, 310.0),
            };
            add_shirorekha(&mut o, 0.0, shiro_w, s);
            add_stem(&mut o, stem_x_m, BASE_Y, SHIRO_Y, s);
            return (matra_adv, false, o);
        }
        0x093F => {
            // ि (spacing) — ground arch directly into Shirorekha and reach following consonant stem.
            let (matra_adv, shiro_w, stem_x_m, rx, ry) = match metric_mode {
                GlyphMetricMode::Mono => {
                    (MONO_ADVANCE, f64::from(MONO_ADVANCE), 600.0, 720.0, 305.0)
                }
                GlyphMetricMode::Proportional => (620, 620.0, 310.0, 570.0, 295.0),
            };
            add_shirorekha(&mut o, 0.0, shiro_w, s);
            add_stem(&mut o, stem_x_m, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(stem_x_m + rx, SHIRO_Y - 12.0, rx, ry, 0.0, PI, s * 0.80, 16);
            return (matra_adv, false, o);
        }
        0x0940 => {
            // ी (spacing) — ground arch directly into Shirorekha and reach preceding consonant.
            let (matra_adv, shiro_w, stem_x_m, rx, ry) = match metric_mode {
                GlyphMetricMode::Mono => {
                    (MONO_ADVANCE, f64::from(MONO_ADVANCE), 600.0, 455.0, 290.0)
                }
                GlyphMetricMode::Proportional => (620, 620.0, 310.0, 330.0, 285.0),
            };
            add_shirorekha(&mut o, 0.0, shiro_w, s);
            add_stem(&mut o, stem_x_m, BASE_Y, SHIRO_Y, s);
            o.add_stroke_arc_flat(stem_x_m - rx, SHIRO_Y - 12.0, rx, ry, 0.0, PI, s * 0.80, 16);
            return (matra_adv, false, o);
        }
        0x0941 => {
            // ु (combining below)
            o.add_stroke_arc_flat(
                -560.0,
                BASE_Y - 120.0,
                150.0,
                110.0,
                -PI * 0.2,
                PI * 1.15,
                s * 0.72,
                12,
            );
            return (0, true, o);
        }
        0x0942 => {
            // ू (combining below)
            o.add_stroke_arc_flat(
                -560.0,
                BASE_Y - 120.0,
                150.0,
                110.0,
                PI * 0.1,
                PI * 1.8,
                s * 0.72,
                12,
            );
            o.add_stroke_segment(-460.0, BASE_Y - 180.0, -290.0, BASE_Y - 260.0, s * 0.70);
            return (0, true, o);
        }
        0x0943 => {
            // ृ (combining below)
            o.add_stroke_arc_flat(
                -520.0,
                BASE_Y - 130.0,
                160.0,
                120.0,
                PI * 0.5,
                PI * 1.65,
                s * 0.70,
                12,
            );
            return (0, true, o);
        }
        0x0944 => {
            // ॄ (combining below)
            o.add_stroke_arc_flat(
                -560.0,
                BASE_Y - 100.0,
                150.0,
                95.0,
                PI * 0.5,
                PI * 1.65,
                s * 0.66,
                12,
            );
            o.add_stroke_arc_flat(
                -560.0,
                BASE_Y - 240.0,
                150.0,
                95.0,
                PI * 0.5,
                PI * 1.65,
                s * 0.66,
                12,
            );
            return (0, true, o);
        }
        0x0945 => {
            // ॅ (combining above)
            o.add_stroke_arc_flat(
                -580.0,
                SHIRO_Y + 230.0,
                200.0,
                120.0,
                PI * 1.1,
                PI * 1.9,
                s * 0.68,
                12,
            );
            return (0, true, o);
        }
        0x0947 => {
            // े (combining above)
            add_matra_top_stroke(&mut o, -420.0, 190.0, s);
            return (0, true, o);
        }
        0x0948 => {
            // ै (combining above)
            add_matra_top_stroke(&mut o, -490.0, 190.0, s);
            add_matra_top_stroke(&mut o, -320.0, 170.0, s);
            return (0, true, o);
        }
        0x094B => {
            // ो (spacing)
            let (matra_adv, shiro_w, stem_x_m) = match metric_mode {
                GlyphMetricMode::Mono => (MONO_ADVANCE, f64::from(MONO_ADVANCE), 600.0),
                GlyphMetricMode::Proportional => (620, 620.0, 310.0),
            };
            add_shirorekha(&mut o, 0.0, shiro_w, s);
            add_stem(&mut o, stem_x_m, BASE_Y, SHIRO_Y, s);
            add_matra_top_stroke(&mut o, stem_x_m, 200.0, s);
            return (matra_adv, false, o);
        }
        0x094C => {
            // ौ (spacing)
            let (matra_adv, shiro_w, stem_x_m) = match metric_mode {
                GlyphMetricMode::Mono => (MONO_ADVANCE, f64::from(MONO_ADVANCE), 600.0),
                GlyphMetricMode::Proportional => (620, 620.0, 310.0),
            };
            add_shirorekha(&mut o, 0.0, shiro_w, s);
            add_stem(&mut o, stem_x_m, BASE_Y, SHIRO_Y, s);
            add_matra_top_stroke(&mut o, stem_x_m - 70.0, 200.0, s);
            add_matra_top_stroke(&mut o, stem_x_m + 90.0, 180.0, s);
            return (matra_adv, false, o);
        }
        0x094D => {
            // ् Virama / Halant (combining below)
            o.add_stroke_segment(-620.0, BASE_Y - 20.0, -390.0, BASE_Y - 210.0, s * 0.72);
            return (0, true, o);
        }
        // Sacred Om ॐ
        0x0950 => {
            o.add_stroke_arc_flat(
                360.0,
                mid + 190.0,
                210.0,
                190.0,
                -PI * 0.45,
                PI * 1.05,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                380.0,
                mid - 200.0,
                240.0,
                220.0,
                -PI * 0.9,
                PI * 0.55,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                860.0,
                mid - 80.0,
                230.0,
                280.0,
                -PI * 0.7,
                PI * 0.65,
                s * 0.86,
                16,
            );
            o.add_stroke_segment(590.0, mid, 760.0, mid + 90.0, s * 0.80);
            o.add_stroke_arc_flat(
                620.0,
                SHIRO_Y + 210.0,
                240.0,
                120.0,
                PI * 1.1,
                PI * 1.9,
                s * 0.72,
                12,
            );
            o.add_circle(620.0, SHIRO_Y + 290.0, (s * 0.48).max(48.0), true);
            return (MONO_ADVANCE, false, o);
        }
        // Nukta consonants U+0958..=U+095F (क़ ख़ ग़ ज़ ड़ ढ़ फ़ य़)
        0x0958..=0x095F => {
            let base_cp = match cp {
                0x0958 => 0x0915,
                0x0959 => 0x0916,
                0x095A => 0x0917,
                0x095B => 0x091C,
                0x095C => 0x0921,
                0x095D => 0x0922,
                0x095E => 0x092B,
                _ => 0x092F,
            };
            let (_, _, mut base_o) = draw_deva(base_cp, weight, metric_mode);
            add_nukta(&mut base_o, 560.0, BASE_Y - 110.0, s);
            return (MONO_ADVANCE, false, base_o);
        }
        // Danda । and Double Danda ॥
        0x0964 => {
            add_stem(&mut o, 320.0, BASE_Y - 40.0, SHIRO_Y + 40.0, s);
            return (640, false, o);
        }
        0x0965 => {
            add_stem(&mut o, 320.0, BASE_Y - 40.0, SHIRO_Y + 40.0, s);
            add_stem(&mut o, 640.0, BASE_Y - 40.0, SHIRO_Y + 40.0, s);
            return (960, false, o);
        }
        // Devanagari Digits ०..=९ (U+0966..=U+096F)
        0x0966 => {
            add_loop(&mut o, 600.0, mid, 320.0, s * 0.92);
        }
        0x0967 => {
            add_loop(&mut o, 540.0, mid + 180.0, 190.0, s * 0.84);
            o.add_stroke_polyline_flat(
                &[
                    (720.0, mid + 140.0),
                    (720.0, BASE_Y + 240.0),
                    (420.0, BASE_Y),
                ],
                s * 0.88,
            );
        }
        0x0968 => {
            o.add_stroke_arc_flat(
                560.0,
                mid + 180.0,
                240.0,
                230.0,
                -PI * 0.45,
                PI * 1.0,
                s * 0.88,
                14,
            );
            o.add_stroke_polyline_flat(
                &[
                    (620.0, mid - 30.0),
                    (380.0, BASE_Y + 120.0),
                    (840.0, BASE_Y),
                ],
                s * 0.86,
            );
        }
        0x0969 => {
            o.add_stroke_arc_flat(
                520.0,
                mid + 200.0,
                230.0,
                200.0,
                -PI * 0.45,
                PI * 1.0,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                540.0,
                mid - 170.0,
                250.0,
                210.0,
                -PI * 0.85,
                PI * 0.55,
                s * 0.86,
                14,
            );
            o.add_stroke_segment(740.0, BASE_Y + 100.0, 880.0, BASE_Y - 20.0, s * 0.80);
        }
        0x096A => {
            o.add_stroke_polyline_flat(
                &[(300.0, SHIRO_Y - 40.0), (860.0, BASE_Y + 40.0)],
                s * 0.88,
            );
            o.add_stroke_polyline_flat(
                &[(860.0, SHIRO_Y - 40.0), (300.0, BASE_Y + 40.0)],
                s * 0.88,
            );
            add_loop(&mut o, 580.0, mid - 20.0, 140.0, s * 0.72);
        }
        0x096B => {
            o.add_stroke_polyline_flat(
                &[
                    (320.0, SHIRO_Y - 120.0),
                    (320.0, mid - 100.0),
                    (840.0, mid - 100.0),
                ],
                s * 0.88,
            );
            add_stem(&mut o, 840.0, BASE_Y + 120.0, SHIRO_Y - 120.0, s);
            o.add_stroke_segment(760.0, mid - 140.0, 920.0, BASE_Y, s * 0.84);
        }
        0x096C => {
            o.add_stroke_arc_flat(
                560.0,
                mid + 200.0,
                230.0,
                190.0,
                PI * 0.45,
                PI * 1.55,
                s * 0.86,
                14,
            );
            o.add_stroke_arc_flat(
                580.0,
                mid - 170.0,
                250.0,
                210.0,
                PI * 0.65,
                PI * 1.95,
                s * 0.86,
                14,
            );
            o.add_stroke_segment(790.0, mid - 20.0, 860.0, SHIRO_Y - 80.0, s * 0.82);
        }
        0x096D => {
            add_loop(&mut o, 600.0, BASE_Y + 260.0, 250.0, s * 0.88);
            o.add_stroke_segment(600.0, BASE_Y + 510.0, 600.0, SHIRO_Y - 60.0, s * 0.88);
        }
        0x096E => {
            o.add_stroke_polyline_flat(
                &[
                    (820.0, SHIRO_Y - 60.0),
                    (340.0, mid - 40.0),
                    (620.0, BASE_Y + 80.0),
                ],
                s * 0.90,
            );
        }
        0x096F => {
            add_loop(&mut o, 540.0, mid + 140.0, 240.0, s * 0.86);
            o.add_stroke_segment(780.0, mid + 140.0, 780.0, BASE_Y, s * 0.88);
        }
        // Abbreviation sign ॰ and High Spacing Dot ॱ
        0x0970 => {
            add_loop(&mut o, 420.0, mid + 220.0, 165.0, s * 0.78);
            return (840, false, o);
        }
        0x0971 => {
            add_nukta(&mut o, 420.0, SHIRO_Y - 220.0, s * 1.15);
            return (840, false, o);
        }
        0x0972 => {
            // ॲ Chandra A
            let (_, _, mut base_o) = draw_deva(0x0905, weight, metric_mode);
            base_o.add_stroke_arc_flat(
                720.0,
                SHIRO_Y + 230.0,
                200.0,
                120.0,
                PI * 1.1,
                PI * 1.9,
                s * 0.68,
                12,
            );
            return (MONO_ADVANCE, false, base_o);
        }
        _ => {
            add_shirorekha(&mut o, 0.0, w, s);
            o.add_stroke_rect(260.0, BASE_Y + 80.0, 940.0, SHIRO_Y - 180.0, s * 0.84);
        }
    }
    (MONO_ADVANCE, false, o)
}

/// Builds core Devanagari (`U+0900..=U+097F`, ~90 glyphs).
#[must_use]
pub fn build_devanagari(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> Vec<GeneratedGlyph> {
    let entries: &[(u32, &str)] = &[
        (0x0901, "deva_candrabindu"),
        (0x0902, "deva_anusvara"),
        (0x0903, "deva_visarga"),
        (0x0905, "deva_a"),
        (0x0906, "deva_aa"),
        (0x0907, "deva_i"),
        (0x0908, "deva_ii"),
        (0x0909, "deva_u"),
        (0x090A, "deva_uu"),
        (0x090B, "deva_rvocalic"),
        (0x090C, "deva_lvocalic"),
        (0x090D, "deva_ecandra"),
        (0x090F, "deva_e"),
        (0x0910, "deva_ai"),
        (0x0911, "deva_ocandra"),
        (0x0913, "deva_o"),
        (0x0914, "deva_au"),
        (0x0915, "deva_ka"),
        (0x0916, "deva_kha"),
        (0x0917, "deva_ga"),
        (0x0918, "deva_gha"),
        (0x0919, "deva_nga"),
        (0x091A, "deva_ca"),
        (0x091B, "deva_cha"),
        (0x091C, "deva_ja"),
        (0x091D, "deva_jha"),
        (0x091E, "deva_nya"),
        (0x091F, "deva_tta"),
        (0x0920, "deva_ttha"),
        (0x0921, "deva_dda"),
        (0x0922, "deva_ddha"),
        (0x0923, "deva_nna"),
        (0x0924, "deva_ta"),
        (0x0925, "deva_tha"),
        (0x0926, "deva_da"),
        (0x0927, "deva_dha"),
        (0x0928, "deva_na"),
        (0x0929, "deva_nnna"),
        (0x092A, "deva_pa"),
        (0x092B, "deva_pha"),
        (0x092C, "deva_ba"),
        (0x092D, "deva_bha"),
        (0x092E, "deva_ma"),
        (0x092F, "deva_ya"),
        (0x0930, "deva_ra"),
        (0x0931, "deva_rra"),
        (0x0932, "deva_la"),
        (0x0933, "deva_lla"),
        (0x0934, "deva_llla"),
        (0x0935, "deva_va"),
        (0x0936, "deva_sha"),
        (0x0937, "deva_ssa"),
        (0x0938, "deva_sa"),
        (0x0939, "deva_ha"),
        (0x093C, "deva_nukta"),
        (0x093D, "deva_avagraha"),
        (0x093E, "deva_matra_aa"),
        (0x093F, "deva_matra_i"),
        (0x0940, "deva_matra_ii"),
        (0x0941, "deva_matra_u"),
        (0x0942, "deva_matra_uu"),
        (0x0943, "deva_matra_r"),
        (0x0944, "deva_matra_rr"),
        (0x0945, "deva_matra_ecandra"),
        (0x0947, "deva_matra_e"),
        (0x0948, "deva_matra_ai"),
        (0x094B, "deva_matra_o"),
        (0x094C, "deva_matra_au"),
        (0x094D, "deva_virama"),
        (0x0950, "deva_om"),
        (0x0958, "deva_qa"),
        (0x0959, "deva_khha"),
        (0x095A, "deva_ghha"),
        (0x095B, "deva_za"),
        (0x095C, "deva_dddha"),
        (0x095D, "deva_rha"),
        (0x095E, "deva_fa"),
        (0x095F, "deva_yya"),
        (0x0964, "deva_danda"),
        (0x0965, "deva_ddanda"),
        (0x0966, "deva_zero"),
        (0x0967, "deva_one"),
        (0x0968, "deva_two"),
        (0x0969, "deva_three"),
        (0x096A, "deva_four"),
        (0x096B, "deva_five"),
        (0x096C, "deva_six"),
        (0x096D, "deva_seven"),
        (0x096E, "deva_eight"),
        (0x096F, "deva_nine"),
        (0x0970, "deva_abbrev"),
        (0x0971, "deva_high_dot"),
        (0x0972, "deva_chandra_a"),
    ];

    let pivot_y = f64::from(X_HEIGHT) * 0.35;
    let mut out = Vec::with_capacity(entries.len());
    for &(cp, name) in entries {
        let (raw_adv, is_combining, mut o) = draw_deva(cp, weight, metric_mode);
        if style.is_italic() {
            o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
        }
        let advance = if is_combining {
            0
        } else {
            match metric_mode {
                GlyphMetricMode::Mono => MONO_ADVANCE,
                GlyphMetricMode::Proportional => raw_adv,
            }
        };
        out.push(GeneratedGlyph {
            name: name.to_owned(),
            codepoints: vec![cp],
            advance,
            outline: o,
        });
    }
    out
}

/// Devanagari conjunct ligature mapping a 3-codepoint `C + Virama + C` sequence to a glyph.
#[derive(Debug, Clone)]
pub struct DevanagariLigature {
    pub sequence: &'static [u32],
    pub glyph: GeneratedGlyph,
}

/// Builds 12 canonical Devanagari conjunct ligatures (`GSUB` `akhn`/`cjct`/`liga`)
/// with unified Shirorekha headline bar at `y = 1220`.
#[must_use]
pub fn build_devanagari_conjuncts(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> Vec<DevanagariLigature> {
    let s = deva_stroke(weight);
    let w = f64::from(MONO_ADVANCE);
    let mid = (SHIRO_Y + BASE_Y) * 0.5;
    let pivot_y = f64::from(X_HEIGHT) * 0.35;

    let mut out = Vec::with_capacity(12);
    let mut push = |seq: &'static [u32], name: &str, prop_adv: u16, mut o: GlyphOutline| {
        if style.is_italic() {
            o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
        }
        let advance = match metric_mode {
            GlyphMetricMode::Mono => MONO_ADVANCE,
            GlyphMetricMode::Proportional => prop_adv,
        };
        out.push(DevanagariLigature {
            sequence: seq,
            glyph: GeneratedGlyph {
                name: name.to_owned(),
                codepoints: Vec::new(),
                advance,
                outline: o,
            },
        });
    };

    // 1. क्ष (kssa): क + ् + ष
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 920.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 340.0, mid + 180.0, 170.0, s * 0.80);
        o.add_stroke_polyline_flat(
            &[
                (480.0, mid + 120.0),
                (260.0, mid - 120.0),
                (540.0, BASE_Y + 60.0),
            ],
            s * 0.82,
        );
        o.add_stroke_segment(480.0, mid + 40.0, 920.0, mid + 40.0, s * 0.78);
        push(&[0x0915, 0x094D, 0x0937], "deva_kssa", MONO_ADVANCE, o);
    }
    // 2. त्र (tra): त + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 860.0, BASE_Y, SHIRO_Y, s);
        o.add_stroke_polyline_flat(&[(260.0, mid + 240.0), (860.0, mid + 80.0)], s * 0.86);
        o.add_stroke_polyline_flat(&[(860.0, mid + 60.0), (280.0, BASE_Y + 40.0)], s * 0.86);
        push(&[0x0924, 0x094D, 0x0930], "deva_tra", 1120, o);
    }
    // 3. ज्ञ (jna): ज + ् + ञ
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 900.0, BASE_Y, SHIRO_Y, s);
        o.add_stroke_segment(500.0, mid + 160.0, 900.0, mid + 160.0, s * 0.82);
        o.add_stroke_arc_flat(
            420.0,
            mid - 40.0,
            210.0,
            190.0,
            -PI * 0.35,
            PI * 1.15,
            s * 0.80,
            14,
        );
        o.add_stroke_polyline_flat(
            &[
                (260.0, mid - 200.0),
                (480.0, BASE_Y + 20.0),
                (300.0, BASE_Y - 120.0),
            ],
            s * 0.78,
        );
        push(&[0x091C, 0x094D, 0x091E], "deva_jna", 1180, o);
    }
    // 4. श्र (shra): श + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 920.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 330.0, mid + 240.0, 150.0, s * 0.80);
        o.add_stroke_arc_flat(
            460.0,
            mid + 40.0,
            210.0,
            220.0,
            -PI * 0.5,
            PI * 0.65,
            s * 0.82,
            14,
        );
        o.add_stroke_segment(620.0, mid - 40.0, 920.0, mid + 20.0, s * 0.76);
        o.add_stroke_segment(920.0, mid - 120.0, 420.0, BASE_Y - 40.0, s * 0.80);
        push(&[0x0936, 0x094D, 0x0930], "deva_shra", MONO_ADVANCE, o);
    }
    // 5. द्व (dva): द + ् + व
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 620.0, mid + 240.0, SHIRO_Y, s);
        o.add_stroke_arc_flat(
            470.0,
            mid + 40.0,
            240.0,
            220.0,
            PI * 0.35,
            PI * 1.65,
            s * 0.84,
            14,
        );
        add_loop(&mut o, 660.0, BASE_Y + 210.0, 190.0, s * 0.80);
        add_stem(&mut o, 850.0, BASE_Y - 40.0, BASE_Y + 410.0, s * 0.84);
        push(&[0x0926, 0x094D, 0x0935], "deva_dva", 1160, o);
    }
    // 6. क्त (kta): क + ् + त
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 580.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 330.0, mid, 210.0, s * 0.82);
        o.add_stroke_arc_flat(
            820.0,
            mid - 80.0,
            220.0,
            240.0,
            -PI * 0.15,
            PI * 1.15,
            s * 0.82,
            14,
        );
        push(&[0x0915, 0x094D, 0x0924], "deva_kta", MONO_ADVANCE, o);
    }
    // 7. प्र (pra): प + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 880.0, BASE_Y, SHIRO_Y, s);
        o.add_stroke_polyline_flat(
            &[(280.0, SHIRO_Y), (280.0, mid - 80.0), (880.0, mid - 80.0)],
            s * 0.86,
        );
        o.add_stroke_segment(880.0, mid - 120.0, 420.0, BASE_Y - 40.0, s * 0.82);
        push(&[0x092A, 0x094D, 0x0930], "deva_pra", 1140, o);
    }
    // 8. क्र (kra): क + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 580.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 340.0, mid + 20.0, 210.0, s * 0.82);
        o.add_stroke_arc_flat(
            790.0,
            mid - 40.0,
            190.0,
            210.0,
            -PI * 0.25,
            PI * 0.95,
            s * 0.80,
            12,
        );
        o.add_stroke_segment(580.0, mid - 100.0, 260.0, BASE_Y - 40.0, s * 0.80);
        push(&[0x0915, 0x094D, 0x0930], "deva_kra", 1180, o);
    }
    // 9. स्त (sta): स + ् + त
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 920.0, BASE_Y, SHIRO_Y, s);
        o.add_stroke_arc_flat(
            320.0,
            mid + 120.0,
            170.0,
            200.0,
            -PI * 0.45,
            PI * 0.65,
            s * 0.80,
            12,
        );
        o.add_stroke_segment(220.0, mid - 40.0, 440.0, BASE_Y + 40.0, s * 0.78);
        o.add_stroke_segment(420.0, mid + 40.0, 920.0, mid + 40.0, s * 0.80);
        o.add_stroke_polyline_flat(&[(640.0, mid + 40.0), (600.0, BASE_Y + 40.0)], s * 0.80);
        push(&[0x0938, 0x094D, 0x0924], "deva_sta", MONO_ADVANCE, o);
    }
    // 10. द्र (dra): द + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 680.0, mid + 240.0, SHIRO_Y, s);
        o.add_stroke_arc_flat(
            520.0,
            mid + 20.0,
            260.0,
            240.0,
            PI * 0.35,
            PI * 1.65,
            s * 0.84,
            14,
        );
        o.add_stroke_segment(720.0, mid - 120.0, 320.0, BASE_Y - 50.0, s * 0.82);
        o.add_stroke_segment(640.0, mid - 160.0, 880.0, BASE_Y - 40.0, s * 0.82);
        push(&[0x0926, 0x094D, 0x0930], "deva_dra", 1120, o);
    }
    // 11. द्य (dya): द + ् + य
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 880.0, BASE_Y, SHIRO_Y, s);
        o.add_stroke_arc_flat(
            420.0,
            mid + 120.0,
            210.0,
            190.0,
            PI * 0.35,
            PI * 1.65,
            s * 0.82,
            14,
        );
        o.add_stroke_polyline_flat(
            &[
                (420.0, mid - 70.0),
                (540.0, BASE_Y + 60.0),
                (880.0, BASE_Y + 120.0),
            ],
            s * 0.82,
        );
        push(&[0x0926, 0x094D, 0x092F], "deva_dya", 1180, o);
    }
    // 12. न्त (nta): न + ् + त
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, 920.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 290.0, mid + 20.0, 130.0, s * 0.78);
        o.add_stroke_segment(420.0, mid + 20.0, 920.0, mid + 20.0, s * 0.82);
        o.add_stroke_polyline_flat(&[(620.0, mid + 20.0), (580.0, BASE_Y + 40.0)], s * 0.80);
        push(&[0x0928, 0x094D, 0x0924], "deva_nta", MONO_ADVANCE, o);
    }

    out
}

/// Combining Devanagari marks positioned above the Shirorekha headline bar (`GPOS` class `0`).
pub const DEVA_ABOVE_MARKS: &[(u32, i16, i16)] = &[
    (0x0901, -580, 1220),
    (0x0902, -580, 1220),
    (0x0945, -520, 1220),
    (0x0947, -420, 1220),
    (0x0948, -420, 1220),
];

/// Combining Devanagari marks positioned below the baseline (`GPOS` class `1`).
pub const DEVA_BELOW_MARKS: &[(u32, i16, i16)] = &[
    (0x093C, -580, 80),
    (0x0941, -560, 80),
    (0x0942, -560, 80),
    (0x0943, -560, 80),
    (0x0944, -560, 80),
    (0x094D, -520, 80),
];

/// Anchor coordinate for the Devanagari Repha combining mark (`GPOS` class `0`, above Shirorekha).
pub const DEVA_REPHA_ANCHOR: (i16, i16) = (-460, 1220);

/// Anchor coordinate for the Devanagari subjoined Rakar combining mark (`GPOS` class `1`, below baseline).
pub const DEVA_RAKAR_ANCHOR: (i16, i16) = (-520, 80);

/// Builds the zero-advance Devanagari Repha (`rphf`) combining mark glyph (`र + ्`)
/// positioned above the Shirorekha headline bar at `y = 1220`.
#[must_use]
pub fn build_devanagari_repha_mark(weight: FontWeight, style: FontStyle) -> GeneratedGlyph {
    let s = deva_stroke(weight);
    let pivot_y = f64::from(X_HEIGHT) * 0.35;
    let mut o = GlyphOutline::empty();
    o.add_stroke_segment(-460.0, SHIRO_Y - 10.0, -460.0, SHIRO_Y + 210.0, s * 0.72);
    o.add_stroke_arc_flat(
        -350.0,
        SHIRO_Y + 220.0,
        110.0,
        110.0,
        PI * 0.15,
        PI * 1.05,
        s * 0.72,
        12,
    );
    if style.is_italic() {
        o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
    }
    GeneratedGlyph {
        name: "deva_repha".to_owned(),
        codepoints: Vec::new(),
        advance: 0,
        outline: o,
    }
}

/// Builds the zero-advance Devanagari subjoined Rakar (`blwf`) combining mark glyph (`् + र`)
/// for consonants that do not carry a dedicated `vatu` conjunct ligature.
#[must_use]
pub fn build_devanagari_rakar_mark(weight: FontWeight, style: FontStyle) -> GeneratedGlyph {
    let s = deva_stroke(weight);
    let pivot_y = f64::from(X_HEIGHT) * 0.35;
    let mut o = GlyphOutline::empty();
    o.add_stroke_segment(-360.0, BASE_Y + 300.0, -680.0, BASE_Y - 30.0, s * 0.76);
    if style.is_italic() {
        o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
    }
    GeneratedGlyph {
        name: "deva_rakar".to_owned(),
        codepoints: Vec::new(),
        advance: 0,
        outline: o,
    }
}

/// Builds 3 additional sculpted Devanagari Rakar conjuncts (`ग्र ब्र भ्र`) for `vatu` shaping.
/// Combined with `त्र श्र प्र क्र द्र` from [`build_devanagari_conjuncts`], Sharbh ships 8 dedicated Rakar forms.
#[must_use]
pub fn build_devanagari_rakar_forms(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> Vec<DevanagariLigature> {
    let s = deva_stroke(weight);
    let w = f64::from(MONO_ADVANCE);
    let mid = (SHIRO_Y + BASE_Y) * 0.5;
    let stem_x = 890.0;
    let pivot_y = f64::from(X_HEIGHT) * 0.35;

    let mut out = Vec::with_capacity(3);
    let mut push = |seq: &'static [u32], name: &str, prop_adv: u16, mut o: GlyphOutline| {
        if style.is_italic() {
            o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
        }
        let advance = match metric_mode {
            GlyphMetricMode::Mono => MONO_ADVANCE,
            GlyphMetricMode::Proportional => prop_adv,
        };
        out.push(DevanagariLigature {
            sequence: seq,
            glyph: GeneratedGlyph {
                name: name.to_owned(),
                codepoints: Vec::new(),
                advance,
                outline: o,
            },
        });
    };

    // 1. ग्र (gra): ग + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
        add_stem(&mut o, 460.0, mid - 180.0, SHIRO_Y, s);
        o.add_stroke_arc_flat(
            340.0,
            mid - 180.0,
            140.0,
            140.0,
            PI * 0.2,
            PI * 1.9,
            s * 0.84,
            12,
        );
        o.add_stroke_segment(stem_x, mid - 100.0, 440.0, BASE_Y - 40.0, s * 0.80);
        push(&[0x0917, 0x094D, 0x0930], "deva_gra", 1160, o);
    }
    // 2. ब्र (bra): ब + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 0.0, w, s);
        add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 510.0, mid, 320.0, s * 0.90);
        o.add_stroke_segment(280.0, mid + 180.0, 740.0, mid - 180.0, s * 0.80);
        o.add_stroke_segment(stem_x, mid - 100.0, 420.0, BASE_Y - 40.0, s * 0.80);
        push(&[0x092C, 0x094D, 0x0930], "deva_bra", 1180, o);
    }
    // 3. भ्र (bhra): भ + ् + र
    {
        let mut o = GlyphOutline::empty();
        add_shirorekha(&mut o, 520.0, w, s);
        add_stem(&mut o, stem_x, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 330.0, mid + 280.0, 165.0, s * 0.82);
        o.add_stroke_polyline_flat(
            &[
                (480.0, mid + 260.0),
                (480.0, BASE_Y + 120.0),
                (240.0, mid - 120.0),
                (stem_x, mid - 120.0),
            ],
            s * 0.86,
        );
        o.add_stroke_segment(stem_x, mid - 120.0, 420.0, BASE_Y - 40.0, s * 0.80);
        push(&[0x092D, 0x094D, 0x0930], "deva_bhra", 1180, o);
    }

    out
}

/// Builds the context-widened pre-base Devanagari vowel sign `ि` (`GSUB` `pres` feature)
/// whose sweeping top arch spans across a half-form or halant cluster plus following base consonant.
#[must_use]
pub fn build_devanagari_matra_i_wide(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> GeneratedGlyph {
    let s = deva_stroke(weight);
    let pivot_y = f64::from(X_HEIGHT) * 0.35;
    let mut o = GlyphOutline::empty();
    let (adv, shiro_w, sx, span, ry, segs) = match metric_mode {
        GlyphMetricMode::Mono => (
            MONO_ADVANCE,
            f64::from(MONO_ADVANCE),
            600.0,
            2640.0,
            345.0,
            22,
        ),
        GlyphMetricMode::Proportional => (620, 620.0, 310.0, 1940.0, 330.0, 20),
    };
    add_shirorekha(&mut o, 0.0, shiro_w, s);
    add_stem(&mut o, sx, BASE_Y, SHIRO_Y, s);
    o.add_stroke_arc_flat(
        sx + span * 0.5,
        SHIRO_Y - 12.0,
        span * 0.5,
        ry,
        0.0,
        PI,
        s * 0.80,
        segs,
    );
    if style.is_italic() {
        o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
    }
    GeneratedGlyph {
        name: "deva_matra_i_wide".to_owned(),
        codepoints: Vec::new(),
        advance: adv,
        outline: o,
    }
}

/// Builds 16 canonical Devanagari half-forms (`GSUB` `half` feature, `C + Virama`)
/// with unified Shirorekha headline bar at `y = 1220` and right vertical stem omitted.
#[must_use]
pub fn build_devanagari_half_forms(
    weight: FontWeight,
    style: FontStyle,
    metric_mode: GlyphMetricMode,
) -> Vec<DevanagariLigature> {
    let s = deva_stroke(weight);
    let mid = (SHIRO_Y + BASE_Y) * 0.5;
    let pivot_y = f64::from(X_HEIGHT) * 0.35;

    let mut out = Vec::with_capacity(16);
    let mut push =
        |seq: &'static [u32], name: &str, prop_adv: u16, shiro_x0: f64, mut o: GlyphOutline| {
            match metric_mode {
                GlyphMetricMode::Mono => {
                    let shift = (f64::from(MONO_ADVANCE) - f64::from(prop_adv)) * 0.55;
                    o.scale_and_translate(1.0, 1.0, shift, 0.0);
                    let left = if shiro_x0 == 0.0 {
                        0.0
                    } else {
                        shiro_x0 + shift
                    };
                    add_shirorekha(&mut o, left, f64::from(MONO_ADVANCE), s);
                }
                GlyphMetricMode::Proportional => {
                    add_shirorekha(&mut o, shiro_x0, f64::from(prop_adv), s);
                }
            }
            if style.is_italic() {
                o.shear_italic(ITALIC_SLANT_TAN * 0.65, pivot_y);
            }
            let advance = match metric_mode {
                GlyphMetricMode::Mono => MONO_ADVANCE,
                GlyphMetricMode::Proportional => prop_adv,
            };
            out.push(DevanagariLigature {
                sequence: seq,
                glyph: GeneratedGlyph {
                    name: name.to_owned(),
                    codepoints: Vec::new(),
                    advance,
                    outline: o,
                },
            });
        };

    // 1. क् (ka half)
    {
        let mut o = GlyphOutline::empty();
        add_stem(&mut o, 580.0, BASE_Y, SHIRO_Y, s);
        add_loop(&mut o, 360.0, mid, 200.0, s * 0.84);
        o.add_stroke_segment(580.0, mid, 820.0, mid, s * 0.80);
        push(&[0x0915, 0x094D], "deva_ka_half", 840, 0.0, o);
    }
    // 2. ख् (kha half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_arc_flat(
            360.0,
            mid + 200.0,
            190.0,
            190.0,
            -PI * 0.35,
            PI * 0.85,
            s * 0.82,
            12,
        );
        o.add_stroke_polyline_flat(
            &[(230.0, mid - 20.0), (490.0, BASE_Y + 60.0), (780.0, mid)],
            s * 0.82,
        );
        push(&[0x0916, 0x094D], "deva_kha_half", 820, 0.0, o);
    }
    // 3. ग् (ga half)
    {
        let mut o = GlyphOutline::empty();
        add_stem(&mut o, 420.0, BASE_Y + 140.0, SHIRO_Y, s);
        add_loop(&mut o, 290.0, BASE_Y + 190.0, 140.0, s * 0.80);
        push(&[0x0917, 0x094D], "deva_ga_half", 760, 0.0, o);
    }
    // 4. च् (ca half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(180.0, mid + 120.0, 560.0, mid + 120.0, s * 0.82);
        o.add_stroke_arc_flat(
            480.0,
            mid - 90.0,
            210.0,
            210.0,
            PI * 0.7,
            PI * 1.95,
            s * 0.82,
            12,
        );
        push(&[0x091A, 0x094D], "deva_ca_half", 800, 0.0, o);
    }
    // 5. ज् (ja half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(460.0, mid + 120.0, 780.0, mid + 120.0, s * 0.82);
        o.add_stroke_arc_flat(
            360.0,
            mid - 40.0,
            220.0,
            220.0,
            -PI * 0.9,
            PI * 0.35,
            s * 0.82,
            12,
        );
        push(&[0x091C, 0x094D], "deva_ja_half", 800, 0.0, o);
    }
    // 6. त् (ta half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_segment(360.0, mid + 140.0, 760.0, mid + 140.0, s * 0.84);
        o.add_stroke_arc_flat(
            410.0,
            BASE_Y + 210.0,
            200.0,
            280.0,
            PI * 0.45,
            PI * 1.45,
            s * 0.82,
            12,
        );
        push(&[0x0924, 0x094D], "deva_ta_half", 780, 0.0, o);
    }
    // 7. थ् (tha half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 310.0, mid + 210.0, 130.0, s * 0.80);
        o.add_stroke_arc_flat(
            460.0,
            mid - 60.0,
            200.0,
            220.0,
            PI * 0.35,
            PI * 1.75,
            s * 0.82,
            12,
        );
        push(&[0x0925, 0x094D], "deva_tha_half", 800, 240.0, o);
    }
    // 8. न् (na half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 290.0, mid, 140.0, s * 0.80);
        o.add_stroke_segment(420.0, mid, 760.0, mid, s * 0.84);
        push(&[0x0928, 0x094D], "deva_na_half", 760, 0.0, o);
    }
    // 9. प् (pa half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_polyline_flat(
            &[(260.0, SHIRO_Y), (260.0, mid - 120.0), (740.0, mid - 120.0)],
            s * 0.84,
        );
        push(&[0x092A, 0x094D], "deva_pa_half", 760, 0.0, o);
    }
    // 10. ब् (ba half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 420.0, mid, 240.0, s * 0.84);
        o.add_stroke_segment(250.0, mid + 170.0, 590.0, mid - 170.0, s * 0.78);
        push(&[0x092C, 0x094D], "deva_ba_half", 780, 0.0, o);
    }
    // 11. भ् (bha half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 280.0, mid + 200.0, 120.0, s * 0.80);
        add_stem(&mut o, 400.0, BASE_Y + 120.0, mid + 160.0, s * 0.82);
        o.add_stroke_segment(260.0, mid - 40.0, 780.0, mid - 40.0, s * 0.82);
        push(&[0x092D, 0x094D], "deva_bha_half", 800, 240.0, o);
    }
    // 12. म् (ma half)
    {
        let mut o = GlyphOutline::empty();
        add_stem(&mut o, 360.0, BASE_Y + 120.0, SHIRO_Y, s * 0.84);
        add_loop(&mut o, 280.0, mid - 100.0, 120.0, s * 0.80);
        o.add_stroke_segment(360.0, mid - 100.0, 760.0, mid - 100.0, s * 0.82);
        push(&[0x092E, 0x094D], "deva_ma_half", 780, 0.0, o);
    }
    // 13. ल् (la half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_arc_flat(
            310.0,
            mid - 80.0,
            190.0,
            210.0,
            PI * 0.3,
            PI * 1.45,
            s * 0.82,
            12,
        );
        o.add_stroke_arc_flat(
            590.0,
            mid - 30.0,
            180.0,
            190.0,
            -PI * 0.1,
            PI * 1.05,
            s * 0.82,
            12,
        );
        push(&[0x0932, 0x094D], "deva_la_half", 820, 0.0, o);
    }
    // 14. व् (va half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 410.0, mid, 230.0, s * 0.84);
        push(&[0x0935, 0x094D], "deva_va_half", 740, 0.0, o);
    }
    // 15. श् (sha half)
    {
        let mut o = GlyphOutline::empty();
        add_loop(&mut o, 320.0, mid + 210.0, 140.0, s * 0.80);
        o.add_stroke_arc_flat(
            440.0,
            mid + 20.0,
            210.0,
            220.0,
            -PI * 0.5,
            PI * 0.65,
            s * 0.82,
            12,
        );
        o.add_stroke_segment(260.0, mid - 120.0, 620.0, BASE_Y + 40.0, s * 0.80);
        push(&[0x0936, 0x094D], "deva_sha_half", 800, 0.0, o);
    }
    // 16. स् (sa half)
    {
        let mut o = GlyphOutline::empty();
        o.add_stroke_arc_flat(
            320.0,
            mid + 120.0,
            180.0,
            200.0,
            -PI * 0.45,
            PI * 0.65,
            s * 0.82,
            12,
        );
        o.add_stroke_segment(220.0, mid - 40.0, 440.0, BASE_Y + 60.0, s * 0.80);
        o.add_stroke_segment(420.0, mid + 40.0, 780.0, mid + 40.0, s * 0.82);
        push(&[0x0938, 0x094D], "deva_sa_half", 800, 0.0, o);
    }

    out
}
