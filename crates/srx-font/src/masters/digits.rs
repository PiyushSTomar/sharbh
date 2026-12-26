//! Declarative zero-overlap, point-compatible Mono masters for digits `'0'..='9'`.

use std::f64::consts::PI;

use super::geom::{
    SQUIRCLE_K, line_intersect, poly_contour, push_ellipse_arc, rect_contour, seg_contour,
    superellipse_contour,
};
use super::{MasterContour, MasterGlyph, MonoMetrics};
use crate::outline::PathCmd;

/// Builds the point-compatible Mono master for one ASCII digit `'0'..='9'`.
#[must_use]
pub fn build_digit(ch: char, m: MonoMetrics) -> MasterGlyph {
    let adv = m.adv as u16;
    let w = m.adv;
    let cap = m.cap;
    let v = m.v;
    let h = m.h;
    let d = m.d;
    let ov = m.ov;
    let cx = w * 0.5;

    let contours = match ch {
        // --- Digits 0..=9 ---
        '0' => digit_zero(cx, cap, w, v, h, ov),
        '1' => digit_one(cx, cap, v, h),
        '2' => digit_two(cx, cap, w, v, h, ov),
        '3' => digit_three(cx, cap, w, v, h, ov),
        '4' => digit_four(w, cap, v, h, d),
        '5' => digit_five(w, cap, v, h, ov),
        '6' => digit_six(cx, cap, w, v, h, ov),
        '7' => digit_seven(w, cap, h, d),
        '8' => digit_eight(cx, cap, w, v, h, ov),
        '9' => digit_nine(cx, cap, w, v, h, ov),
        _ => vec![rect_contour(260.0, 0.0, w - 260.0, cap, true)],
    };

    MasterGlyph {
        contours,
        advance: adv,
    }
}

fn digit_zero(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let rx_o = w * 0.5 - 104.0;
    let ry_o = cap * 0.5 + ov;
    let wall_x = (v * 0.96).min(248.0);
    let wall_y = (h * 0.90).min(212.0);
    let rx_i = (rx_o - wall_x).max(180.0);
    let ry_i = (ry_o - wall_y).max(290.0);
    let cy = cap * 0.5;
    // Crisp inner diagonal slash strictly inside counter with generous Bold Italic clearance.
    let sx = (rx_i * 0.50).min(156.0);
    let sy = (ry_i * 0.46).min(246.0);
    let slash_hw = (v * 0.21).clamp(38.0, 48.0);
    vec![
        superellipse_contour(cx, cy, rx_o, ry_o, SQUIRCLE_K, true),
        superellipse_contour(cx, cy, rx_i, ry_i, 0.56, false),
        seg_contour((cx - sx, cy - sy), (cx + sx, cy + sy), slash_hw),
    ]
}

fn digit_one(cx: f64, cap: f64, v: f64, h: f64) -> Vec<MasterContour> {
    let sx0 = cx - v * 0.42;
    let sx1 = sx0 + v;
    let sf = h * 0.94;
    let flag_l = 240.0;
    let base_l = 230.0;
    let base_r = cx * 2.0 - 210.0;
    vec![poly_contour(
        &[
            (base_l, 0.0),
            (base_l, sf),
            (sx0, sf),
            (sx0, cap - sf - 150.0),
            (flag_l, cap - sf - 230.0),
            (flag_l, cap - 170.0),
            (sx0 + 10.0, cap),
            (sx1, cap),
            (sx1, sf),
            (base_r, sf),
            (base_r, 0.0),
        ],
        true,
    )]
}

fn digit_two(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let lx = 132.0;
    let rx = w - 132.0;
    let top_cy = cap - 400.0;
    let rx_o = (rx - lx) * 0.5;
    let ry_o = 400.0 + ov;
    let rx_i = (rx_o - v * 0.92).max(120.0);
    let ry_i = (ry_o - h * 0.92).max(120.0);
    let mut cmds = Vec::with_capacity(20);
    cmds.push(PathCmd::Move(lx, 0.0));
    cmds.push(PathCmd::Line(lx, h * 0.96));
    // Upper-left edge of diagonal climbs to INNER right of top arch (never crossing outer arch).
    cmds.push(PathCmd::Cubic(
        lx + 150.0,
        270.0,
        cx + rx_i - 20.0,
        620.0,
        cx + rx_i,
        top_cy,
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        top_cy,
        rx_i,
        ry_i,
        0.0,
        PI - 0.14,
        2,
        Some(0.55),
    );
    cmds.push(PathCmd::Line(
        cx + rx_o * crate::math::cos(PI - 0.14),
        top_cy + ry_o * crate::math::sin(PI - 0.14),
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        top_cy,
        rx_o,
        ry_o,
        PI - 0.14,
        0.0,
        2,
        Some(0.58),
    );
    // Lower-right edge of diagonal drops from OUTER right of top arch to base bar top.
    cmds.push(PathCmd::Cubic(
        rx,
        600.0,
        lx + v * 1.15 + 150.0,
        250.0,
        lx + v * 1.12,
        h * 0.96,
    ));
    cmds.push(PathCmd::Line(rx, h * 0.96));
    cmds.push(PathCmd::Line(rx, 0.0));
    cmds.push(PathCmd::Close);
    vec![MasterContour {
        cmds,
        clockwise: true,
    }]
}

fn digit_three(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let lx = 138.0;
    let rx = w - 128.0;
    let mid_y = cap * 0.53;
    let top_cy = (cap + ov + mid_y) * 0.5;
    let bot_cy = (mid_y - ov) * 0.5;
    let top_ry = (cap + ov - mid_y) * 0.5;
    let bot_ry = (mid_y + ov) * 0.5;
    let rx_o = (rx - lx) * 0.5;
    let top_rx_i = (rx_o - v * 0.92).max(110.0);
    let bot_rx_i = (rx_o - v * 0.92).max(110.0);
    let top_ry_i = (top_ry - h * 0.88).max(70.0);
    let bot_ry_i = (bot_ry - h * 0.88).max(70.0);
    let waist_l = cx - 90.0;
    let a_top = PI - 0.42;
    let a_bot = -PI + 0.42;

    let mut cmds = Vec::with_capacity(22);
    cmds.push(PathCmd::Move(
        cx + rx_o * crate::math::cos(a_top),
        top_cy + top_ry * crate::math::sin(a_top),
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        top_cy,
        rx_o,
        top_ry,
        a_top,
        -0.35,
        2,
        Some(0.56),
    );
    cmds.push(PathCmd::Line(rx - 20.0, mid_y + 12.0));
    push_ellipse_arc(
        &mut cmds,
        cx,
        bot_cy,
        rx_o,
        bot_ry,
        0.35,
        a_bot,
        2,
        Some(0.56),
    );
    cmds.push(PathCmd::Line(
        cx + bot_rx_i * crate::math::cos(a_bot),
        bot_cy + bot_ry_i * crate::math::sin(a_bot),
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        bot_cy,
        bot_rx_i,
        bot_ry_i,
        a_bot,
        0.42,
        2,
        Some(0.54),
    );
    cmds.push(PathCmd::Line(waist_l, mid_y - h * 0.42));
    cmds.push(PathCmd::Line(waist_l, mid_y + h * 0.42));
    push_ellipse_arc(
        &mut cmds,
        cx,
        top_cy,
        top_rx_i,
        top_ry_i,
        -0.42,
        a_top,
        2,
        Some(0.54),
    );
    cmds.push(PathCmd::Close);
    vec![MasterContour {
        cmds,
        clockwise: true,
    }]
}

fn digit_four(w: f64, cap: f64, v: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let lx = 78.0;
    let rx = w - 78.0;
    let stem_x1 = rx - 128.0;
    let stem_x0 = stem_x1 - v;
    let bar_y0 = cap * 0.27;
    let bar_y1 = bar_y0 + (h * 0.92).min(220.0);
    let apex_l = stem_x0 - 44.0;
    let outer = poly_contour(
        &[
            (lx, bar_y0),
            (lx, bar_y1),
            (apex_l, cap),
            (stem_x1, cap),
            (stem_x1, bar_y1),
            (rx, bar_y1),
            (rx, bar_y0),
            (stem_x1, bar_y0),
            (stem_x1, 0.0),
            (stem_x0, 0.0),
            (stem_x0, bar_y0),
        ],
        true,
    );
    let tri_l = line_intersect(
        (lx + d * 0.90, bar_y1),
        (apex_l + d * 0.78, cap),
        (0.0, bar_y1),
        (w, bar_y1),
    );
    let tri_top = (stem_x0, cap - h * 1.05);
    let inner = poly_contour(&[tri_l, (stem_x0, bar_y1), tri_top], false);
    vec![outer, inner]
}

fn digit_five(w: f64, cap: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let lx = 152.0;
    let rx = w - 128.0;
    let cx = (lx + rx) * 0.5;
    let mid_top = cap * 0.62;
    let cy_b = (mid_top - ov) * 0.5;
    let ry_o = (mid_top + ov) * 0.5;
    let rx_o = (rx - lx) * 0.5;
    let rx_i = (rx_o - v * 0.92).max(110.0);
    let ry_i = (ry_o - h * 0.90).max(80.0);
    let a_end = -PI + 0.44;
    let stem_l = lx + 12.0;
    let stem_r = stem_l + v * 0.92;
    let a_out_start = ((stem_r - cx) / rx_o).clamp(-0.96, 0.25).acos();
    let y_out_start = cy_b + ry_o * crate::math::sin(a_out_start);
    let a_in_end = ((stem_l - cx) / rx_i).clamp(-0.98, -0.10).acos();
    let in_end_pt = (
        cx + rx_i * crate::math::cos(a_in_end),
        cy_b + ry_i * crate::math::sin(a_in_end),
    );
    let mut cmds = Vec::with_capacity(22);
    cmds.push(PathCmd::Move(stem_l, cap));
    cmds.push(PathCmd::Line(rx - 40.0, cap));
    cmds.push(PathCmd::Line(rx - 40.0, cap - h * 0.94));
    cmds.push(PathCmd::Line(stem_r, cap - h * 0.94));
    cmds.push(PathCmd::Line(stem_r, y_out_start));
    push_ellipse_arc(&mut cmds, cx, cy_b, rx_o, ry_o, a_out_start, a_end, 4, None);
    cmds.push(PathCmd::Line(
        cx + rx_i * crate::math::cos(a_end),
        cy_b + ry_i * crate::math::sin(a_end),
    ));
    push_ellipse_arc(&mut cmds, cx, cy_b, rx_i, ry_i, a_end, a_in_end, 4, None);
    cmds.push(PathCmd::Line(stem_l, in_end_pt.1));
    cmds.push(PathCmd::Close);
    vec![MasterContour {
        cmds,
        clockwise: true,
    }]
}

fn digit_six(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let lx = 132.0;
    let rx = w - 132.0;
    let cy_b = cap * 0.30;
    let ry_o = cap * 0.30 + ov;
    let rx_o = (rx - lx) * 0.5;
    let mut outer = Vec::with_capacity(14);
    outer.push(PathCmd::Move(lx, cy_b));
    outer.push(PathCmd::Cubic(
        lx,
        cap * 0.72,
        cx - 120.0,
        cap + ov,
        rx - 140.0,
        cap + ov,
    ));
    outer.push(PathCmd::Line(rx - 140.0, cap + ov - h * 0.94));
    outer.push(PathCmd::Cubic(
        cx + 20.0,
        cap + ov - h * 0.94,
        lx + v * 0.98,
        cap * 0.76,
        lx + v * 0.94,
        cy_b + ry_o * 0.85,
    ));
    push_ellipse_arc(
        &mut outer,
        cx,
        cy_b,
        rx_o,
        ry_o,
        PI * 0.56,
        -PI,
        3,
        Some(0.58),
    );
    outer.push(PathCmd::Close);

    let irx = (rx_o - v * 0.94).max(110.0);
    let iry = (ry_o - h * 0.94).max(110.0);
    let inner = superellipse_contour(cx, cy_b, irx, iry, 0.56, false);
    vec![
        MasterContour {
            cmds: outer,
            clockwise: true,
        },
        inner,
    ]
}

fn digit_seven(w: f64, cap: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let lx = 128.0;
    let rx = w - 128.0;
    let diag_l = line_intersect(
        (lx + 150.0, 0.0),
        (rx - d * 1.12, cap - h),
        (0.0, cap - h),
        (w, cap - h),
    );
    vec![poly_contour(
        &[
            (lx, cap),
            (rx, cap),
            (rx, cap - h * 0.96),
            (lx + 150.0 + d * 1.12, 0.0),
            (lx + 150.0, 0.0),
            diag_l,
            (lx, cap - h),
        ],
        true,
    )]
}

fn digit_eight(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    let rx_top = w * 0.5 - 128.0;
    let rx_bot = w * 0.5 - 106.0;
    let mid_y = cap * 0.52;
    let top_cy = (cap + ov + mid_y) * 0.5;
    let bot_cy = (mid_y - ov) * 0.5;
    let top_ry = (cap + ov - mid_y) * 0.5;
    let bot_ry = (mid_y + ov) * 0.5;
    let pinch_rx = (rx_top - 48.0).max(v * 0.72);
    let v_in = (v * 0.84).min(238.0);
    let h_in = (h * 0.80).min(194.0);
    let outer = MasterContour {
        cmds: vec![
            PathCmd::Move(cx - rx_top, top_cy),
            PathCmd::Cubic(
                cx - rx_top,
                top_cy + top_ry * 0.58,
                cx - rx_top * 0.58,
                cap + ov,
                cx,
                cap + ov,
            ),
            PathCmd::Cubic(
                cx + rx_top * 0.58,
                cap + ov,
                cx + rx_top,
                top_cy + top_ry * 0.58,
                cx + rx_top,
                top_cy,
            ),
            PathCmd::Cubic(
                cx + rx_top,
                mid_y + 40.0,
                cx + pinch_rx,
                mid_y + 20.0,
                cx + pinch_rx,
                mid_y,
            ),
            PathCmd::Cubic(
                cx + pinch_rx,
                mid_y - 20.0,
                cx + rx_bot,
                bot_cy + bot_ry * 0.75,
                cx + rx_bot,
                bot_cy,
            ),
            PathCmd::Cubic(
                cx + rx_bot,
                bot_cy - bot_ry * 0.58,
                cx + rx_bot * 0.58,
                -ov,
                cx,
                -ov,
            ),
            PathCmd::Cubic(
                cx - rx_bot * 0.58,
                -ov,
                cx - rx_bot,
                bot_cy - bot_ry * 0.58,
                cx - rx_bot,
                bot_cy,
            ),
            PathCmd::Cubic(
                cx - rx_bot,
                bot_cy + bot_ry * 0.75,
                cx - pinch_rx,
                mid_y - 20.0,
                cx - pinch_rx,
                mid_y,
            ),
            PathCmd::Cubic(
                cx - pinch_rx,
                mid_y + 20.0,
                cx - rx_top,
                mid_y + 40.0,
                cx - rx_top,
                top_cy,
            ),
            PathCmd::Close,
        ],
        clockwise: true,
    };
    let top_in = superellipse_contour(
        cx,
        (mid_y + h_in * 0.44 + cap + ov - h_in * 0.90) * 0.5,
        (rx_top - v_in).max(120.0),
        ((cap + ov - h_in * 0.90 - (mid_y + h_in * 0.44)) * 0.5).max(88.0),
        0.55,
        false,
    );
    let bot_in = superellipse_contour(
        cx,
        (-ov + h_in * 0.90 + mid_y - h_in * 0.44) * 0.5,
        (rx_bot - v_in).max(136.0),
        ((mid_y - h_in * 0.44 - (-ov + h_in * 0.90)) * 0.5).max(96.0),
        0.55,
        false,
    );
    vec![outer, top_in, bot_in]
}

fn digit_nine(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    // Rotate verified zero-overlap '6' by 180 degrees around cell center (cx, cap * 0.5).
    let mut contours = digit_six(cx, cap, w, v, h, ov);
    let rx = |x: f64| 2.0 * cx - x;
    let ry = |y: f64| cap - y;
    for c in &mut contours {
        for cmd in &mut c.cmds {
            match cmd {
                PathCmd::Move(x, y) | PathCmd::Line(x, y) => {
                    *x = rx(*x);
                    *y = ry(*y);
                }
                PathCmd::Quad(ax, ay, x, y) => {
                    *ax = rx(*ax);
                    *ay = ry(*ay);
                    *x = rx(*x);
                    *y = ry(*y);
                }
                PathCmd::Cubic(ax, ay, bx, by, x, y) => {
                    *ax = rx(*ax);
                    *ay = ry(*ay);
                    *bx = rx(*bx);
                    *by = ry(*by);
                    *x = rx(*x);
                    *y = ry(*y);
                }
                PathCmd::Close => {}
            }
        }
    }
    contours
}
