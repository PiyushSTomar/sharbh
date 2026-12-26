//! Declarative zero-overlap, point-compatible Mono masters for ASCII punctuation glyphs.

use std::f64::consts::PI;

use super::geom::{
    SQUIRCLE_K, circle_contour, hcap_seg_contour, open_bowl_contour, poly_contour,
    push_ellipse_arc, rect_contour, s_curve_contour, star6_contour, superellipse_contour,
    thick_polyline_contour,
};
use super::{MasterContour, MasterGlyph, MonoMetrics};
use crate::outline::PathCmd;

/// Builds the point-compatible Mono master for one printable ASCII punctuation character.
#[must_use]
pub fn build_punct(ch: char, m: MonoMetrics) -> MasterGlyph {
    let adv = m.adv as u16;
    let w = m.adv;
    let cap = m.cap;
    let xh = m.xh;
    let desc = m.desc;
    let v = m.v;
    let h = m.h;
    let d = m.d;
    let ov = m.ov;
    let cx = w * 0.5;
    let mid_y = xh * 0.58;
    let dot_r = m.dot_r;

    let contours = match ch {
        // --- Punctuation & operators ---
        '!' => vec![
            poly_contour(
                &[
                    (cx - v * 0.44, 380.0),
                    (cx - v * 0.54, cap),
                    (cx + v * 0.54, cap),
                    (cx + v * 0.44, 380.0),
                ],
                true,
            ),
            circle_contour(cx, dot_r + 12.0, dot_r, true),
        ],
        '"' => vec![
            rect_contour(cx - 285.0, cap - 520.0, cx - 285.0 + v * 0.72, cap, true),
            rect_contour(cx + 285.0 - v * 0.72, cap - 520.0, cx + 285.0, cap, true),
        ],
        '#' => punct_hash(w, cap, v, h),
        '$' => punct_dollar(cx, cap, w, v, h, ov),
        '%' => punct_percent(w, cap, v, h, d),
        '&' => build_ampersand_master(m, w),
        '\'' => vec![rect_contour(
            cx - v * 0.42,
            cap - 520.0,
            cx + v * 0.42,
            cap,
            true,
        )],
        '(' => vec![punct_paren_left(cx, cap * 1.02, desc * 0.65, v, h)],
        ')' => vec![punct_paren_right(cx, cap * 1.02, desc * 0.65, v, h)],
        '*' => vec![star6_contour(cx, cap * 0.64, 380.0, d * 0.72)],
        '+' => punct_plus(cx, mid_y, v, h),
        ',' => vec![punct_comma(cx, dot_r, h)],
        '-' => vec![rect_contour(
            200.0,
            mid_y - h * 0.48,
            w - 200.0,
            mid_y + h * 0.48,
            true,
        )],
        '.' => vec![circle_contour(cx, dot_r + 12.0, dot_r * 1.04, true)],
        '/' => vec![hcap_seg_contour(
            280.0,
            desc * 0.55,
            w - 280.0,
            cap * 1.02,
            d * 1.02,
        )],
        ':' => vec![
            circle_contour(cx, xh * 0.14 + dot_r, dot_r, true),
            circle_contour(cx, xh * 0.80 - dot_r, dot_r, true),
        ],
        ';' => vec![
            punct_comma(cx, dot_r, h),
            circle_contour(cx, xh * 0.80 - dot_r, dot_r, true),
        ],
        '<' => vec![thick_polyline_contour(
            &[
                (w - 190.0, mid_y + 420.0),
                (210.0, mid_y),
                (w - 190.0, mid_y - 420.0),
            ],
            d * 0.46,
        )],
        '=' => vec![
            rect_contour(
                180.0,
                mid_y + 185.0 - h * 0.46,
                w - 180.0,
                mid_y + 185.0 + h * 0.46,
                true,
            ),
            rect_contour(
                180.0,
                mid_y - 185.0 - h * 0.46,
                w - 180.0,
                mid_y - 185.0 + h * 0.46,
                true,
            ),
        ],
        '>' => vec![thick_polyline_contour(
            &[
                (190.0, mid_y + 420.0),
                (w - 210.0, mid_y),
                (190.0, mid_y - 420.0),
            ],
            d * 0.46,
        )],
        '?' => punct_question(cx, cap, w, v, h, ov, dot_r),
        '@' => punct_at(cx, cap, desc, w, v, h),
        '[' => vec![poly_contour(
            &[
                (cx - 210.0, desc * 0.65),
                (cx - 210.0, cap * 1.02),
                (cx + 260.0, cap * 1.02),
                (cx + 260.0, cap * 1.02 - h * 0.88),
                (cx - 210.0 + v * 0.88, cap * 1.02 - h * 0.88),
                (cx - 210.0 + v * 0.88, desc * 0.65 + h * 0.88),
                (cx + 260.0, desc * 0.65 + h * 0.88),
                (cx + 260.0, desc * 0.65),
            ],
            true,
        )],
        '\\' => vec![hcap_seg_contour(
            w - 280.0,
            desc * 0.55,
            280.0,
            cap * 1.02,
            d * 1.02,
        )],
        ']' => vec![poly_contour(
            &[
                (cx - 260.0, desc * 0.65),
                (cx - 260.0, desc * 0.65 + h * 0.88),
                (cx + 210.0 - v * 0.88, desc * 0.65 + h * 0.88),
                (cx + 210.0 - v * 0.88, cap * 1.02 - h * 0.88),
                (cx - 260.0, cap * 1.02 - h * 0.88),
                (cx - 260.0, cap * 1.02),
                (cx + 210.0, cap * 1.02),
                (cx + 210.0, desc * 0.65),
            ],
            true,
        )],
        '^' => vec![thick_polyline_contour(
            &[
                (220.0, cap * 0.56),
                (cx, cap * 0.98),
                (w - 220.0, cap * 0.56),
            ],
            d * 0.44,
        )],
        '_' => vec![rect_contour(
            60.0,
            -240.0,
            w - 60.0,
            -240.0 + h * 0.86,
            true,
        )],
        '`' => vec![hcap_seg_contour(
            cx - 110.0,
            cap,
            cx + 110.0,
            cap - 340.0,
            d * 0.94,
        )],
        '{' => punct_brace_left(cx, cap, desc * 0.65, v * 0.88, h * 0.84),
        '|' => vec![rect_contour(
            cx - v * 0.46,
            desc * 0.72,
            cx + v * 0.46,
            cap * 1.02,
            true,
        )],
        '}' => punct_brace_right(cx, cap, desc * 0.65, v * 0.88, h * 0.84),
        '~' => punct_tilde(cx, mid_y, w, h, d),
        _ => vec![rect_contour(260.0, 0.0, w - 260.0, cap, true)],
    };

    MasterGlyph {
        contours,
        advance: adv,
    }
}

fn punct_hash(w: f64, cap: f64, v: f64, h: f64) -> Vec<MasterContour> {
    // 1 single closed CW outer contour + 1 disjoint inner parallelogram counter (zero overlaps!).
    let sv = v * 0.76;
    let sh = h * 0.76;
    let lean = 156.0;
    let y_bot = 80.0;
    let y_top = cap - 60.0;
    let y1 = cap * 0.35;
    let y2 = cap * 0.67;
    let x_l = 128.0;
    let x_r = w - 128.0;
    let c1_b = 316.0;
    let c2_b = 696.0;

    let col_x = |cb: f64, y: f64| cb + lean * (y - y_bot) / (y_top - y_bot);
    let c1l = |y: f64| (col_x(c1_b, y), y);
    let c1r = |y: f64| (col_x(c1_b + sv, y), y);
    let c2l = |y: f64| (col_x(c2_b, y), y);
    let c2r = |y: f64| (col_x(c2_b + sv, y), y);

    let outer = poly_contour(
        &[
            c1l(y_bot),
            c1l(y1 - sh * 0.5),
            (x_l, y1 - sh * 0.5),
            (x_l, y1 + sh * 0.5),
            c1l(y1 + sh * 0.5),
            c1l(y2 - sh * 0.5),
            (x_l + 32.0, y2 - sh * 0.5),
            (x_l + 32.0, y2 + sh * 0.5),
            c1l(y2 + sh * 0.5),
            c1l(y_top),
            c1r(y_top),
            c1r(y2 + sh * 0.5),
            c2l(y2 + sh * 0.5),
            c2l(y_top),
            c2r(y_top),
            c2r(y2 + sh * 0.5),
            (x_r, y2 + sh * 0.5),
            (x_r, y2 - sh * 0.5),
            c2r(y2 - sh * 0.5),
            c2r(y1 + sh * 0.5),
            (x_r - 32.0, y1 + sh * 0.5),
            (x_r - 32.0, y1 - sh * 0.5),
            c2r(y1 - sh * 0.5),
            c2r(y_bot),
            c2l(y_bot),
            c2l(y1 - sh * 0.5),
            c1r(y1 - sh * 0.5),
            c1r(y_bot),
        ],
        true,
    );
    let inner = poly_contour(
        &[
            c1r(y1 + sh * 0.5),
            c2l(y1 + sh * 0.5),
            c2l(y2 - sh * 0.5),
            c1r(y2 - sh * 0.5),
        ],
        false,
    );
    vec![outer, inner]
}

fn punct_dollar(cx: f64, cap: f64, w: f64, v: f64, h: f64, ov: f64) -> Vec<MasterContour> {
    // Split-bar '$' keeps 3 disjoint zero-overlap contours (ultra-crisp at 12-14px).
    let s = s_curve_contour(
        cx,
        64.0,
        cap - 64.0,
        w * 0.5 - 156.0,
        w * 0.5 - 128.0,
        v * 0.90,
        h * 0.88,
        0.38,
        0.40,
    );
    let bv = v * 0.72;
    let top_bar = rect_contour(cx - bv * 0.5, cap - 34.0, cx + bv * 0.5, cap + 150.0, true);
    let bot_bar = rect_contour(cx - bv * 0.5, -150.0 - ov, cx + bv * 0.5, 34.0, true);
    vec![s, top_bar, bot_bar]
}

fn punct_percent(w: f64, cap: f64, v: f64, h: f64, d: f64) -> Vec<MasterContour> {
    let r_o = 288.0;
    let ring_w = (v * 0.58).min(148.0);
    let r_i = (r_o - ring_w).max(140.0);
    let _ = h;
    let lx = 326.0;
    let rx = w - 326.0;
    vec![
        circle_contour(lx, cap - r_o, r_o, true),
        circle_contour(lx, cap - r_o, r_i, false),
        circle_contour(rx, r_o, r_o, true),
        circle_contour(rx, r_o, r_i, false),
        hcap_seg_contour(260.0, 0.0, w - 260.0, cap, d * 0.72),
    ]
}

/// Builds a 3-contour zero-overlap ampersand (`1` outer CW + `2` disjoint CCW counters),
/// shared with `masters/ligatures.rs` for paired `'&&'` (`6` disjoint contours).
#[must_use]
pub fn build_ampersand_master(m: MonoMetrics, w: f64) -> Vec<MasterContour> {
    let cap = m.cap;
    let v = (m.v * 0.76).min(204.0);
    let h = (m.h * 0.74).min(176.0);
    let ov = m.ov;
    let cx = w * 0.46;
    let top_cy = cap * 0.76;
    let top_rx = w * 0.27;
    let top_ry = cap * 0.24 + ov;
    let bot_cy = cap * 0.29;
    let bot_rx = w * 0.35;
    let bot_ry = cap * 0.30 + ov;
    let waist_y = cap * 0.54;
    let tail_r = w - 92.0;
    let leg_r = w - 82.0;

    let outer = MasterContour {
        cmds: vec![
            PathCmd::Move(cx - top_rx, top_cy),
            PathCmd::Cubic(
                cx - top_rx,
                cap + ov,
                cx + top_rx,
                cap + ov,
                cx + top_rx,
                top_cy,
            ),
            PathCmd::Cubic(
                cx + top_rx,
                waist_y + 40.0,
                cx + 110.0,
                waist_y,
                cx + 90.0,
                waist_y,
            ),
            PathCmd::Line(cx + 220.0, bot_cy + 140.0),
            PathCmd::Line(tail_r - 120.0, bot_cy + 260.0),
            PathCmd::Line(tail_r, bot_cy + 160.0),
            PathCmd::Line(cx + 280.0, bot_cy - 60.0),
            PathCmd::Line(leg_r, 0.0),
            PathCmd::Line(leg_r - v * 0.96, 0.0),
            PathCmd::Line(cx + 150.0, bot_cy - 180.0),
            PathCmd::Cubic(cx + 40.0, -ov, cx - bot_rx, -ov, cx - bot_rx, bot_cy),
            PathCmd::Cubic(
                cx - bot_rx,
                waist_y - 20.0,
                cx - 100.0,
                waist_y,
                cx - 100.0,
                waist_y + 10.0,
            ),
            PathCmd::Cubic(
                cx - top_rx,
                waist_y + 80.0,
                cx - top_rx,
                top_cy - 40.0,
                cx - top_rx,
                top_cy,
            ),
            PathCmd::Close,
        ],
        clockwise: true,
    };
    let top_in = superellipse_contour(
        cx,
        top_cy,
        (top_rx - v * 0.86).max(72.0),
        (top_ry - h * 0.98).max(70.0),
        0.55,
        false,
    );
    let bot_in = superellipse_contour(
        cx - 84.0,
        bot_cy + 8.0,
        (bot_rx - v * 1.32).max(92.0),
        (bot_ry - h * 1.04).max(92.0),
        0.55,
        false,
    );
    vec![outer, top_in, bot_in]
}

fn punct_plus(cx: f64, mid_y: f64, v: f64, h: f64) -> Vec<MasterContour> {
    let rx = 380.0;
    let ry = 380.0;
    let hw = v * 0.44;
    let hh = h * 0.48;
    vec![poly_contour(
        &[
            (cx - hw, mid_y - ry),
            (cx - hw, mid_y - hh),
            (cx - rx, mid_y - hh),
            (cx - rx, mid_y + hh),
            (cx - hw, mid_y + hh),
            (cx - hw, mid_y + ry),
            (cx + hw, mid_y + ry),
            (cx + hw, mid_y + hh),
            (cx + rx, mid_y + hh),
            (cx + rx, mid_y - hh),
            (cx + hw, mid_y - hh),
            (cx + hw, mid_y - ry),
        ],
        true,
    )]
}

fn punct_comma(cx: f64, dot_r: f64, _h: f64) -> MasterContour {
    // Smooth curved cubic comma (>= 12 compiled points, crisp at 12-16px).
    let r = dot_r * 0.96;
    let cy = r + 12.0;
    let tail_x = cx - r * 0.55;
    let tail_y = -245.0;
    let k = 0.55;
    MasterContour {
        cmds: vec![
            PathCmd::Move(cx - r, cy),
            PathCmd::Cubic(cx - r, cy + r * k, cx - r * k, cy + r, cx, cy + r),
            PathCmd::Cubic(cx + r * k, cy + r, cx + r, cy + r * k, cx + r, cy),
            PathCmd::Cubic(
                cx + r,
                cy - 110.0,
                cx + r * 0.55,
                tail_y + 30.0,
                tail_x,
                tail_y,
            ),
            PathCmd::Line(tail_x - r * 0.42, tail_y + 24.0),
            PathCmd::Cubic(
                cx - r * 0.15,
                tail_y + 110.0,
                cx + r * 0.12,
                -20.0,
                cx - r * 0.18,
                cy - r * 0.72,
            ),
            PathCmd::Cubic(
                cx - r * 0.68,
                cy - r * 0.68,
                cx - r,
                cy - r * 0.35,
                cx - r,
                cy,
            ),
            PathCmd::Close,
        ],
        clockwise: true,
    }
}

fn punct_question(
    cx: f64,
    cap: f64,
    w: f64,
    v: f64,
    h: f64,
    ov: f64,
    dot_r: f64,
) -> Vec<MasterContour> {
    let rx_o = w * 0.5 - 156.0;
    let ry_o = 380.0 + ov;
    let cy_t = cap + ov - ry_o;
    let rx_i = (rx_o - v * 0.90).max(110.0);
    let ry_i = (ry_o - h * 0.90).max(100.0);
    let sx0 = cx - v * 0.44;
    let sx1 = sx0 + v * 0.88;
    let mut cmds = Vec::with_capacity(18);
    cmds.push(PathCmd::Move(sx0, 420.0));
    cmds.push(PathCmd::Cubic(
        sx0,
        620.0,
        cx + rx_i * 0.9,
        640.0,
        cx + rx_i,
        cy_t,
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        cy_t,
        rx_i,
        ry_i,
        0.0,
        PI - 0.36,
        2,
        Some(0.54),
    );
    cmds.push(PathCmd::Line(
        cx + rx_o * crate::math::cos(PI - 0.36),
        cy_t + ry_o * crate::math::sin(PI - 0.36),
    ));
    push_ellipse_arc(
        &mut cmds,
        cx,
        cy_t,
        rx_o,
        ry_o,
        PI - 0.36,
        0.0,
        2,
        Some(0.58),
    );
    cmds.push(PathCmd::Cubic(cx + rx_o, 580.0, sx1, 560.0, sx1, 420.0));
    cmds.push(PathCmd::Close);
    vec![
        MasterContour {
            cmds,
            clockwise: true,
        },
        circle_contour(cx, dot_r + 12.0, dot_r, true),
    ]
}

fn punct_paren_left(cx: f64, top: f64, bot: f64, v: f64, _h: f64) -> MasterContour {
    let mid = (top + bot) * 0.5;
    let sw = (v * 0.80).min(230.0);
    let tip_w = sw * 0.86;
    let tip_x = cx + 148.0;
    let outer_x = cx - 220.0;
    let inner_x = outer_x + sw;
    let span = (top - bot) * 0.5;
    MasterContour {
        cmds: vec![
            PathCmd::Move(tip_x, bot),
            PathCmd::Cubic(
                outer_x + 40.0,
                bot + span * 0.28,
                outer_x,
                mid - span * 0.42,
                outer_x,
                mid,
            ),
            PathCmd::Cubic(
                outer_x,
                mid + span * 0.42,
                outer_x + 40.0,
                top - span * 0.28,
                tip_x,
                top,
            ),
            PathCmd::Line(tip_x + tip_w, top),
            PathCmd::Cubic(
                inner_x + 62.0,
                top - span * 0.30,
                inner_x,
                mid + span * 0.40,
                inner_x,
                mid,
            ),
            PathCmd::Cubic(
                inner_x,
                mid - span * 0.40,
                inner_x + 62.0,
                bot + span * 0.30,
                tip_x + tip_w,
                bot,
            ),
            PathCmd::Close,
        ],
        clockwise: true,
    }
}

fn punct_paren_right(cx: f64, top: f64, bot: f64, v: f64, h: f64) -> MasterContour {
    let mut c = punct_paren_left(cx, top, bot, v, h);
    let mx = |x: f64| 2.0 * cx - x;
    for cmd in &mut c.cmds {
        match cmd {
            PathCmd::Move(x, _) | PathCmd::Line(x, _) => *x = mx(*x),
            PathCmd::Quad(ax, _, x, _) => {
                *ax = mx(*ax);
                *x = mx(*x);
            }
            PathCmd::Cubic(ax, _, bx, _, x, _) => {
                *ax = mx(*ax);
                *bx = mx(*bx);
                *x = mx(*x);
            }
            PathCmd::Close => {}
        }
    }
    c
}

fn punct_at(cx: f64, cap: f64, desc: f64, w: f64, v: f64, h: f64) -> Vec<MasterContour> {
    // Disjoint outer spiral C-ring + disjoint inner 'o' counter ring (wide-open Bold counters).
    let cy = (cap + desc * 0.45) * 0.5;
    let rx_o = w * 0.5 - 48.0;
    let ry_o = (cap - desc * 0.45) * 0.5;
    let rv = (v * 0.52).min(138.0);
    let rh = (h * 0.52).min(124.0);
    let outer = open_bowl_contour(
        cx,
        cy,
        rx_o,
        ry_o,
        rx_o - rv,
        ry_o - rh,
        -0.45,
        2.0 * PI - 0.85,
        6,
    );
    let gap_x = 96.0;
    let gap_y = 112.0;
    let irx_o = (rx_o - rv - gap_x).max(200.0);
    let iry_o = (ry_o - rh - gap_y).max(260.0);
    let iv = (v * 0.56).min(148.0);
    let ih = (h * 0.56).min(132.0);
    let in_outer = superellipse_contour(cx, cy, irx_o, iry_o, SQUIRCLE_K, true);
    let in_hole = superellipse_contour(
        cx,
        cy,
        (irx_o - iv).max(96.0),
        (iry_o - ih).max(120.0),
        0.55,
        false,
    );
    vec![outer, in_outer, in_hole]
}

fn punct_brace_left(cx: f64, cap: f64, bot: f64, v: f64, h: f64) -> Vec<MasterContour> {
    let mid = (cap + bot) * 0.5;
    let lx = cx - 260.0;
    let mx = cx - 40.0;
    let rx = cx + 220.0;
    vec![poly_contour(
        &[
            (rx, bot),
            (mx, bot),
            (mx, mid - h * 0.90),
            (lx, mid - h * 0.44),
            (lx, mid + h * 0.44),
            (mx, mid + h * 0.90),
            (mx, cap),
            (rx, cap),
            (rx, cap - h * 0.96),
            (mx + v, cap - h * 0.96),
            (mx + v, mid + h * 0.44),
            (lx + v * 0.96, mid),
            (mx + v, mid - h * 0.44),
            (mx + v, bot + h * 0.96),
            (rx, bot + h * 0.96),
        ],
        true,
    )]
}

fn punct_brace_right(cx: f64, cap: f64, bot: f64, v: f64, h: f64) -> Vec<MasterContour> {
    let mid = (cap + bot) * 0.5;
    let lx = cx - 220.0;
    let mx = cx + 40.0;
    let rx = cx + 260.0;
    vec![poly_contour(
        &[
            (lx, bot),
            (lx, bot + h * 0.96),
            (mx - v, bot + h * 0.96),
            (mx - v, mid - h * 0.44),
            (rx - v * 0.96, mid),
            (mx - v, mid + h * 0.44),
            (mx - v, cap - h * 0.96),
            (lx, cap - h * 0.96),
            (lx, cap),
            (mx, cap),
            (mx, mid + h * 0.90),
            (rx, mid + h * 0.44),
            (rx, mid - h * 0.44),
            (mx, mid - h * 0.90),
            (mx, bot),
        ],
        true,
    )]
}

fn punct_tilde(cx: f64, mid_y: f64, w: f64, h: f64, _d: f64) -> Vec<MasterContour> {
    let hw = h * 0.44;
    let x0 = 148.0;
    let x1 = w - 148.0;
    let amp = 148.0;
    vec![MasterContour {
        cmds: vec![
            PathCmd::Move(x0, mid_y - amp * 0.35 - hw),
            PathCmd::Line(x0, mid_y - amp * 0.35 + hw),
            PathCmd::Cubic(
                cx - 220.0,
                mid_y + amp + hw,
                cx + 60.0,
                mid_y - amp + hw,
                x1,
                mid_y + amp * 0.35 + hw,
            ),
            PathCmd::Line(x1, mid_y + amp * 0.35 - hw),
            PathCmd::Cubic(
                cx + 60.0,
                mid_y - amp - hw,
                cx - 220.0,
                mid_y + amp - hw,
                x0,
                mid_y - amp * 0.35 - hw,
            ),
            PathCmd::Close,
        ],
        clockwise: true,
    }]
}
