//! Declarative zero-overlap, point-compatible Mono masters for all 19 coding ligatures.

use super::geom::{
    circle_contour, hcap_seg_contour, line_intersect, poly_contour, rect_contour, star6_contour,
    thick_polyline_contour,
};
use super::punct::build_ampersand_master;
use super::{MasterContour, MasterGlyph, MonoMetrics, compile_master};
use crate::latin::{FontStyle, FontWeight, GeneratedGlyph};
use crate::ligatures::LigatureSpec;

/// Builds the point-compatible declarative master for one of the 19 coding ligatures.
#[must_use]
pub fn build_mono_ligature_master(seq: &str, m: MonoMetrics) -> MasterGlyph {
    let cell = m.adv;
    let v = m.v * 0.88;
    let h = m.h * 0.88;
    let d = m.d * 0.88;
    let cap = m.cap;
    let desc = m.desc;
    let cy = m.xh * 0.58;
    let cells = seq.len() as f64;
    let w = cell * cells;
    let adv = (m.adv as u16) * (seq.len() as u16);

    let contours = match seq {
        // --- 3-character sequences ---
        "===" => {
            // Generous vertical bar spacing avoids Bold Italic block-merging.
            let step = if m.h > 200.0 { 315.0 } else { 285.0 };
            let bh = (h * 0.78).min(176.0);
            vec![
                rect_contour(
                    160.0,
                    cy - step - bh * 0.5,
                    w - 160.0,
                    cy - step + bh * 0.5,
                    true,
                ),
                rect_contour(160.0, cy - bh * 0.5, w - 160.0, cy + bh * 0.5, true),
                rect_contour(
                    160.0,
                    cy + step - bh * 0.5,
                    w - 160.0,
                    cy + step + bh * 0.5,
                    true,
                ),
            ]
        }
        "<->" => bidir_arrow(w, cy, h, d),
        "..=" => vec![
            circle_contour(480.0, 140.0, m.dot_r * 1.02, true),
            circle_contour(1220.0, 140.0, m.dot_r * 1.02, true),
            rect_contour(
                1820.0,
                cy + 175.0 - h * 0.46,
                w - 180.0,
                cy + 175.0 + h * 0.46,
                true,
            ),
            rect_contour(
                1820.0,
                cy - 175.0 - h * 0.46,
                w - 180.0,
                cy - 175.0 + h * 0.46,
                true,
            ),
        ],

        // --- 2-character sequences ---
        "->" => arrow_right(w, cy, h, d),
        "<-" => arrow_left(w, cy, h, d),
        "=>" => fat_arrow(w, cy, h, d),
        "!=" => not_equal(w, cell, cy, h, d),
        "==" => {
            let dy = if m.h > 200.0 { 205.0 } else { 185.0 };
            vec![
                rect_contour(
                    200.0,
                    cy + dy - h * 0.46,
                    w - 200.0,
                    cy + dy + h * 0.46,
                    true,
                ),
                rect_contour(
                    200.0,
                    cy - dy - h * 0.46,
                    w - 200.0,
                    cy - dy + h * 0.46,
                    true,
                ),
            ]
        }
        "<=" => {
            let bh = (h * 0.82).min(190.0);
            vec![
                thick_polyline_contour(
                    &[
                        (w - 280.0, cy + 445.0),
                        (260.0, cy + 165.0),
                        (w - 280.0, cy - 115.0),
                    ],
                    d * 0.44,
                ),
                rect_contour(
                    260.0,
                    cy - 415.0 - bh * 0.5,
                    w - 280.0,
                    cy - 415.0 + bh * 0.5,
                    true,
                ),
            ]
        }
        ">=" => {
            let bh = (h * 0.82).min(190.0);
            vec![
                thick_polyline_contour(
                    &[
                        (280.0, cy + 445.0),
                        (w - 260.0, cy + 165.0),
                        (280.0, cy - 115.0),
                    ],
                    d * 0.44,
                ),
                rect_contour(
                    280.0,
                    cy - 415.0 - bh * 0.5,
                    w - 260.0,
                    cy - 415.0 + bh * 0.5,
                    true,
                ),
            ]
        }
        "::" => {
            let r = m.dot_r * 0.96;
            vec![
                circle_contour(cell * 0.72, m.xh * 0.14 + r, r, true),
                circle_contour(cell * 0.72, m.xh * 0.80 - r, r, true),
                circle_contour(cell * 1.28, m.xh * 0.14 + r, r, true),
                circle_contour(cell * 1.28, m.xh * 0.80 - r, r, true),
            ]
        }
        "|>" => vec![
            rect_contour(
                420.0 - v * 0.46,
                desc * 0.55,
                420.0 + v * 0.46,
                cap * 0.92,
                true,
            ),
            poly_contour(
                &[(780.0, cy + 360.0), (w - 220.0, cy), (780.0, cy - 360.0)],
                true,
            ),
        ],
        "<|" => vec![
            rect_contour(
                w - 420.0 - v * 0.46,
                desc * 0.55,
                w - 420.0 + v * 0.46,
                cap * 0.92,
                true,
            ),
            poly_contour(
                &[
                    (w - 780.0, cy + 360.0),
                    (220.0, cy),
                    (w - 780.0, cy - 360.0),
                ],
                true,
            ),
        ],
        ".." => vec![
            circle_contour(cell * 0.62, 140.0, m.dot_r * 1.04, true),
            circle_contour(cell * 1.38, 140.0, m.dot_r * 1.04, true),
        ],
        "&&" => {
            let mut left = build_ampersand_master(m, 1120.0);
            let mut right = build_ampersand_master(m, 1120.0);
            shift_contours(&mut left, 116.0, 0.0);
            shift_contours(&mut right, 1220.0, 0.0);
            left.append(&mut right);
            left
        }
        "||" => vec![
            rect_contour(
                cell * 0.72 - v * 0.44,
                desc * 0.72,
                cell * 0.72 + v * 0.44,
                cap * 1.02,
                true,
            ),
            rect_contour(
                cell * 1.28 - v * 0.44,
                desc * 0.72,
                cell * 1.28 + v * 0.44,
                cap * 1.02,
                true,
            ),
        ],
        "//" => vec![
            hcap_seg_contour(360.0, desc * 0.55, 1100.0, cap * 0.98, d * 0.94),
            hcap_seg_contour(1260.0, desc * 0.55, 2000.0, cap * 0.98, d * 0.94),
        ],
        "/*" => vec![
            hcap_seg_contour(280.0, desc * 0.55, 1080.0, cap * 0.98, d * 0.94),
            star6_contour(1680.0, cy + 50.0, 340.0, d * 0.74),
        ],
        "*/" => vec![
            star6_contour(740.0, cy + 50.0, 340.0, d * 0.74),
            hcap_seg_contour(1320.0, desc * 0.55, 2120.0, cap * 0.98, d * 0.94),
        ],
        _ => vec![rect_contour(
            160.0,
            cy - h * 0.5,
            w - 160.0,
            cy + h * 0.5,
            true,
        )],
    };

    MasterGlyph {
        contours,
        advance: adv,
    }
}

/// Builds all 19 canonical coding ligatures in longest-match `GSUB` order.
#[must_use]
pub fn build_mono_coding_ligatures(weight: FontWeight, style: FontStyle) -> Vec<LigatureSpec> {
    let m = MonoMetrics::for_weight(weight);
    let specs: &[(&str, &str)] = &[
        ("===", "lig_triple_eq"),
        ("<->", "lig_bidir_arrow"),
        ("..=", "lig_range_eq"),
        ("->", "lig_arrow_right"),
        ("=>", "lig_fat_arrow"),
        ("<-", "lig_arrow_left"),
        ("::", "lig_path_sep"),
        ("|>", "lig_pipe_fwd"),
        ("<|", "lig_pipe_bwd"),
        ("!=", "lig_not_eq"),
        ("==", "lig_eq_eq"),
        ("<=", "lig_le"),
        (">=", "lig_ge"),
        ("..", "lig_range"),
        ("&&", "lig_logic_and"),
        ("||", "lig_logic_or"),
        ("//", "lig_slash_slash"),
        ("/*", "lig_comment_open"),
        ("*/", "lig_comment_close"),
    ];
    let mut out = Vec::with_capacity(specs.len());
    for &(seq, name) in specs {
        let master = build_mono_ligature_master(seq, m);
        let outline = compile_master(&master, style);
        out.push(LigatureSpec {
            sequence: seq,
            glyph: GeneratedGlyph {
                name: name.to_owned(),
                codepoints: Vec::new(),
                advance: master.advance,
                outline,
            },
        });
    }
    out
}

fn shift_contours(contours: &mut [MasterContour], dx: f64, dy: f64) {
    use crate::outline::PathCmd;
    for c in contours {
        for cmd in &mut c.cmds {
            match cmd {
                PathCmd::Move(x, y) | PathCmd::Line(x, y) => {
                    *x += dx;
                    *y += dy;
                }
                PathCmd::Quad(cx, cy, x, y) => {
                    *cx += dx;
                    *cy += dy;
                    *x += dx;
                    *y += dy;
                }
                PathCmd::Cubic(a, b, c_x, c_y, x, y) => {
                    *a += dx;
                    *b += dy;
                    *c_x += dx;
                    *c_y += dy;
                    *x += dx;
                    *y += dy;
                }
                PathCmd::Close => {}
            }
        }
    }
}

fn arrow_right(w: f64, cy: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let hh = h * 0.48;
    let tip_x = w - 200.0;
    let arm_lx = w - 680.0;
    let arm_y = 370.0;
    let hw = d * 0.56;
    let up_in = line_intersect(
        (arm_lx, cy + arm_y),
        (tip_x, cy),
        (0.0, cy + hh),
        (w, cy + hh),
    );
    let lo_in = line_intersect(
        (arm_lx, cy - arm_y),
        (tip_x, cy),
        (0.0, cy - hh),
        (w, cy - hh),
    );
    let tip_in_u = line_intersect(
        (arm_lx + hw, cy + arm_y),
        (tip_x - hw * 1.4, cy),
        (0.0, cy + hh),
        (w, cy + hh),
    );
    let tip_in_l = line_intersect(
        (arm_lx + hw, cy - arm_y),
        (tip_x - hw * 1.4, cy),
        (0.0, cy - hh),
        (w, cy - hh),
    );
    let _ = (tip_in_u, tip_in_l);
    vec![poly_contour(
        &[
            (180.0, cy - hh),
            (180.0, cy + hh),
            (up_in.0 - hw * 1.15, cy + hh),
            (arm_lx, cy + arm_y),
            (arm_lx + hw * 1.25, cy + arm_y),
            (tip_x, cy),
            (arm_lx + hw * 1.25, cy - arm_y),
            (arm_lx, cy - arm_y),
            (lo_in.0 - hw * 1.15, cy - hh),
        ],
        true,
    )]
}

fn arrow_left(w: f64, cy: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let hh = h * 0.48;
    let tip_x = 200.0;
    let arm_rx = 680.0;
    let arm_y = 370.0;
    let hw = d * 0.56;
    let up_in = line_intersect(
        (arm_rx, cy + arm_y),
        (tip_x, cy),
        (0.0, cy + hh),
        (w, cy + hh),
    );
    let lo_in = line_intersect(
        (arm_rx, cy - arm_y),
        (tip_x, cy),
        (0.0, cy - hh),
        (w, cy - hh),
    );
    vec![poly_contour(
        &[
            (tip_x, cy),
            (arm_rx - hw * 1.25, cy + arm_y),
            (arm_rx, cy + arm_y),
            (up_in.0 + hw * 1.15, cy + hh),
            (w - 180.0, cy + hh),
            (w - 180.0, cy - hh),
            (lo_in.0 + hw * 1.15, cy - hh),
            (arm_rx, cy - arm_y),
            (arm_rx - hw * 1.25, cy - arm_y),
        ],
        true,
    )]
}

fn bidir_arrow(w: f64, cy: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let hh = h * 0.48;
    let ltip = 200.0;
    let rtip = w - 200.0;
    let larm = 620.0;
    let rarm = w - 620.0;
    let arm_y = 350.0;
    let hw = d * 0.56;
    let lup = line_intersect((larm, cy + arm_y), (ltip, cy), (0.0, cy + hh), (w, cy + hh));
    let llo = line_intersect((larm, cy - arm_y), (ltip, cy), (0.0, cy - hh), (w, cy - hh));
    let rup = line_intersect((rarm, cy + arm_y), (rtip, cy), (0.0, cy + hh), (w, cy + hh));
    let rlo = line_intersect((rarm, cy - arm_y), (rtip, cy), (0.0, cy - hh), (w, cy - hh));
    vec![poly_contour(
        &[
            (ltip, cy),
            (larm - hw * 1.25, cy + arm_y),
            (larm, cy + arm_y),
            (lup.0 + hw * 1.15, cy + hh),
            (rup.0 - hw * 1.15, cy + hh),
            (rarm, cy + arm_y),
            (rarm + hw * 1.25, cy + arm_y),
            (rtip, cy),
            (rarm + hw * 1.25, cy - arm_y),
            (rarm, cy - arm_y),
            (rlo.0 - hw * 1.15, cy - hh),
            (llo.0 + hw * 1.15, cy - hh),
            (larm, cy - arm_y),
            (larm - hw * 1.25, cy - arm_y),
        ],
        true,
    )]
}

fn fat_arrow(w: f64, cy: f64, h: f64, d: f64) -> Vec<MasterContour> {
    // 1 outer CW polygon + 1 inner CCW triangular counter (0 overlaps!).
    let bar_dy = 178.0;
    let bh = h * 0.86;
    let lx = 180.0;
    let tip_x = w - 200.0;
    let arm_lx = w - 720.0;
    let arm_y = 410.0;
    let hw = d * 0.56;
    let inner_apex_x = tip_x - hw * 2.15;
    let outer = poly_contour(
        &[
            (lx, cy - bar_dy - bh * 0.5),
            (lx, cy - bar_dy + bh * 0.5),
            (arm_lx - hw * 1.0, cy - bar_dy + bh * 0.5),
            (arm_lx - hw * 1.0, cy + bar_dy - bh * 0.5),
            (lx, cy + bar_dy - bh * 0.5),
            (lx, cy + bar_dy + bh * 0.5),
            (arm_lx - hw * 0.65, cy + bar_dy + bh * 0.5),
            (arm_lx, cy + arm_y),
            (arm_lx + hw * 1.25, cy + arm_y),
            (tip_x, cy),
            (arm_lx + hw * 1.25, cy - arm_y),
            (arm_lx, cy - arm_y),
            (arm_lx - hw * 0.65, cy - bar_dy - bh * 0.5),
        ],
        true,
    );
    let inner_y = (bar_dy - bh * 0.5).max(32.0);
    let inner = poly_contour(
        &[
            (arm_lx + hw * 0.35, cy - inner_y),
            (inner_apex_x, cy),
            (arm_lx + hw * 0.35, cy + inner_y),
        ],
        false,
    );
    vec![outer, inner]
}

fn not_equal(w: f64, cell: f64, cy: f64, h: f64, d: f64) -> Vec<MasterContour> {
    // Single 16-vertex welded CW polygon: 2 horizontal bars crossed by 1 slanted slash (0 overlaps!).
    let lx = 220.0;
    let rx = w - 220.0;
    let bh = h * 0.86;
    let dy = 195.0;
    let u0 = cy + dy - bh * 0.5;
    let u1 = cy + dy + bh * 0.5;
    let l0 = cy - dy - bh * 0.5;
    let l1 = cy - dy + bh * 0.5;
    let sx0 = cell * 0.64;
    let sx1 = cell * 1.36;
    let sy0 = cy - 430.0;
    let sy1 = cy + 430.0;
    let sw = d * 0.92;
    let hw = sw * 0.5;

    let sl = |y: f64| line_intersect((sx0 - hw, sy0), (sx1 - hw, sy1), (0.0, y), (w, y));
    let sr = |y: f64| line_intersect((sx0 + hw, sy0), (sx1 + hw, sy1), (0.0, y), (w, y));

    vec![poly_contour(
        &[
            (lx, l0),
            (lx, l1),
            sl(l1),
            sl(u0),
            (lx, u0),
            (lx, u1),
            sl(u1),
            (sx1 - hw, sy1),
            (sx1 + hw, sy1),
            sr(u1),
            (rx, u1),
            (rx, u0),
            sr(u0),
            sr(l1),
            (rx, l1),
            (rx, l0),
            sr(l0),
            (sx0 + hw, sy0),
            (sx0 - hw, sy0),
            sl(l0),
        ],
        true,
    )]
}
