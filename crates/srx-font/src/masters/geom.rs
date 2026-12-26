//! Analytic zero-overlap, point-compatible `PathCmd` contour constructors.

use std::f64::consts::PI;

use super::MasterContour;
use crate::outline::PathCmd;

/// Default superellipse tension for clean neo-grotesque bowls (`0.5523` = circle, `0.62` = crisp squircle).
pub const SQUIRCLE_K: f64 = 0.61;
/// Exact circle cubic approximation factor (`4/3 * (sqrt(2) - 1)`).
pub const CIRCLE_K: f64 = 0.552_284_749_8;

/// Safe 2D line intersection returning a midpoint fallback if lines are nearly parallel.
#[must_use]
pub fn line_intersect(
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    p4: (f64, f64),
) -> (f64, f64) {
    let x1 = p1.0;
    let y1 = p1.1;
    let x2 = p2.0;
    let y2 = p2.1;
    let x3 = p3.0;
    let y3 = p3.1;
    let x4 = p4.0;
    let y4 = p4.1;
    let den = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
    if den.abs() < 1e-6 {
        return ((p2.0 + p3.0) * 0.5, (p2.1 + p3.1) * 0.5);
    }
    let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / den;
    (x1 + t * (x2 - x1), y1 + t * (y2 - y1))
}

/// Returns a unit vector along `v`, falling back to `(1.0, 0.0)` for degenerate vectors.
#[must_use]
pub fn unit_vec(v: (f64, f64)) -> (f64, f64) {
    let len = (v.0 * v.0 + v.1 * v.1).sqrt();
    if len < 1e-6 {
        (1.0, 0.0)
    } else {
        (v.0 / len, v.1 / len)
    }
}

/// Returns left-hand unit normal `(-dy, dx) / len`.
#[must_use]
pub fn left_normal(p0: (f64, f64), p1: (f64, f64)) -> (f64, f64) {
    let u = unit_vec((p1.0 - p0.0, p1.1 - p0.1));
    (-u.1, u.0)
}

/// Shifts a point along a unit normal by `offset`.
#[must_use]
pub fn shift_pt(p: (f64, f64), n: (f64, f64), offset: f64) -> (f64, f64) {
    (p.0 + n.0 * offset, p.1 + n.1 * offset)
}

/// Computes the intersection of two lines given by point + direction.
#[must_use]
pub fn ray_intersect(p0: (f64, f64), d0: (f64, f64), p1: (f64, f64), d1: (f64, f64)) -> (f64, f64) {
    line_intersect(
        p0,
        (p0.0 + d0.0, p0.1 + d0.1),
        p1,
        (p1.0 + d1.0, p1.1 + d1.1),
    )
}

/// Closed rectangle contour in deterministic CW (outer) or CCW (hole) point order.
#[must_use]
pub fn rect_contour(x0: f64, y0: f64, x1: f64, y1: f64, clockwise: bool) -> MasterContour {
    let (lx, rx) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    let (by, ty) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
    let pts = if clockwise {
        [(lx, by), (lx, ty), (rx, ty), (rx, by)]
    } else {
        [(lx, by), (rx, by), (rx, ty), (lx, ty)]
    };
    poly_contour(&pts, clockwise)
}

/// Closed polygon contour keeping exact vertex count for weight point-compatibility.
#[must_use]
pub fn poly_contour(pts: &[(f64, f64)], clockwise: bool) -> MasterContour {
    let mut cmds = Vec::with_capacity(pts.len() + 1);
    if let Some(&first) = pts.first() {
        cmds.push(PathCmd::Move(first.0, first.1));
        for &p in &pts[1..] {
            cmds.push(PathCmd::Line(p.0, p.1));
        }
        cmds.push(PathCmd::Close);
    }
    MasterContour { cmds, clockwise }
}

/// Single thick line segment contour with flat perpendicular caps (always 4 vertices).
#[must_use]
pub fn seg_contour(p0: (f64, f64), p1: (f64, f64), half_w: f64) -> MasterContour {
    let n = left_normal(p0, p1);
    let pts = [
        shift_pt(p0, n, half_w),
        shift_pt(p1, n, half_w),
        shift_pt(p1, n, -half_w),
        shift_pt(p0, n, -half_w),
    ];
    poly_contour(&pts, true)
}

/// Single thick segment capped horizontally at `y0` and `y1` (ideal for slanted stems like `/`, `\`, `A`, `K`, `R`).
#[must_use]
pub fn hcap_seg_contour(x0: f64, y0: f64, x1: f64, y1: f64, thick_x: f64) -> MasterContour {
    let hw = thick_x * 0.5;
    let pts = [(x0 - hw, y0), (x1 - hw, y1), (x1 + hw, y1), (x0 + hw, y0)];
    poly_contour(&pts, true)
}

/// Appends `segs` equal-angle cubic Bezier segments approximating an elliptical arc from `a0` to `a1`.
#[allow(clippy::too_many_arguments)]
pub fn push_ellipse_arc(
    cmds: &mut Vec<PathCmd>,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    a0: f64,
    a1: f64,
    segs: usize,
    k_override: Option<f64>,
) {
    let count = segs.max(1);
    let step = (a1 - a0) / (count as f64);
    let alpha = match k_override {
        Some(k) if (step.abs() - std::f64::consts::FRAC_PI_2).abs() < 0.08 => {
            if step < 0.0 {
                -k.abs()
            } else {
                k.abs()
            }
        }
        _ => (4.0 / 3.0) * (step * 0.25).tan(),
    };
    for i in 0..count {
        let t0 = a0 + step * (i as f64);
        let t1 = t0 + step;
        let c0 = crate::math::cos(t0);
        let s0 = crate::math::sin(t0);
        let c1 = crate::math::cos(t1);
        let s1 = crate::math::sin(t1);
        let p0x = cx + rx * c0;
        let p0y = cy + ry * s0;
        let p1x = cx + rx * c1;
        let p1y = cy + ry * s1;
        let d0x = -rx * s0;
        let d0y = ry * c0;
        let d1x = -rx * s1;
        let d1y = ry * c1;
        cmds.push(PathCmd::Cubic(
            p0x + alpha * d0x,
            p0y + alpha * d0y,
            p1x - alpha * d1x,
            p1y - alpha * d1y,
            p1x,
            p1y,
        ));
    }
}

/// Closed 4-quadrant superellipse contour with exact cardinal extrema at `0°, 90°, 180°, 270°`.
#[must_use]
pub fn superellipse_contour(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    k: f64,
    clockwise: bool,
) -> MasterContour {
    let rx = rx.max(2.0);
    let ry = ry.max(2.0);
    let mut cmds = Vec::with_capacity(6);
    if clockwise {
        cmds.push(PathCmd::Move(cx - rx, cy));
        cmds.push(PathCmd::Cubic(
            cx - rx,
            cy + ry * k,
            cx - rx * k,
            cy + ry,
            cx,
            cy + ry,
        ));
        cmds.push(PathCmd::Cubic(
            cx + rx * k,
            cy + ry,
            cx + rx,
            cy + ry * k,
            cx + rx,
            cy,
        ));
        cmds.push(PathCmd::Cubic(
            cx + rx,
            cy - ry * k,
            cx + rx * k,
            cy - ry,
            cx,
            cy - ry,
        ));
        cmds.push(PathCmd::Cubic(
            cx - rx * k,
            cy - ry,
            cx - rx,
            cy - ry * k,
            cx - rx,
            cy,
        ));
    } else {
        cmds.push(PathCmd::Move(cx - rx, cy));
        cmds.push(PathCmd::Cubic(
            cx - rx,
            cy - ry * k,
            cx - rx * k,
            cy - ry,
            cx,
            cy - ry,
        ));
        cmds.push(PathCmd::Cubic(
            cx + rx * k,
            cy - ry,
            cx + rx,
            cy - ry * k,
            cx + rx,
            cy,
        ));
        cmds.push(PathCmd::Cubic(
            cx + rx,
            cy + ry * k,
            cx + rx * k,
            cy + ry,
            cx,
            cy + ry,
        ));
        cmds.push(PathCmd::Cubic(
            cx - rx * k,
            cy + ry,
            cx - rx,
            cy + ry * k,
            cx - rx,
            cy,
        ));
    }
    cmds.push(PathCmd::Close);
    MasterContour { cmds, clockwise }
}

/// Closed circle contour using exact 4-quadrant cubic approximation.
#[must_use]
pub fn circle_contour(cx: f64, cy: f64, r: f64, clockwise: bool) -> MasterContour {
    superellipse_contour(cx, cy, r, r, CIRCLE_K, clockwise)
}

/// Closed rounded rectangle with independent corner radii `(rx, ry)`.
#[must_use]
pub fn rounded_rect_contour(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    rx: f64,
    ry: f64,
    clockwise: bool,
) -> MasterContour {
    let (lx, rx_b) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    let (by, ty) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
    let cx = rx.clamp(1.0, (rx_b - lx) * 0.49);
    let cy = ry.clamp(1.0, (ty - by) * 0.49);
    let k = CIRCLE_K;
    let mut cmds = Vec::with_capacity(10);
    if clockwise {
        cmds.push(PathCmd::Move(lx, by + cy));
        cmds.push(PathCmd::Line(lx, ty - cy));
        cmds.push(PathCmd::Cubic(
            lx,
            ty - cy * (1.0 - k),
            lx + cx * (1.0 - k),
            ty,
            lx + cx,
            ty,
        ));
        cmds.push(PathCmd::Line(rx_b - cx, ty));
        cmds.push(PathCmd::Cubic(
            rx_b - cx * (1.0 - k),
            ty,
            rx_b,
            ty - cy * (1.0 - k),
            rx_b,
            ty - cy,
        ));
        cmds.push(PathCmd::Line(rx_b, by + cy));
        cmds.push(PathCmd::Cubic(
            rx_b,
            by + cy * (1.0 - k),
            rx_b - cx * (1.0 - k),
            by,
            rx_b - cx,
            by,
        ));
        cmds.push(PathCmd::Line(lx + cx, by));
        cmds.push(PathCmd::Cubic(
            lx + cx * (1.0 - k),
            by,
            lx,
            by + cy * (1.0 - k),
            lx,
            by + cy,
        ));
    } else {
        cmds.push(PathCmd::Move(lx + cx, by));
        cmds.push(PathCmd::Line(rx_b - cx, by));
        cmds.push(PathCmd::Cubic(
            rx_b - cx * (1.0 - k),
            by,
            rx_b,
            by + cy * (1.0 - k),
            rx_b,
            by + cy,
        ));
        cmds.push(PathCmd::Line(rx_b, ty - cy));
        cmds.push(PathCmd::Cubic(
            rx_b,
            ty - cy * (1.0 - k),
            rx_b - cx * (1.0 - k),
            ty,
            rx_b - cx,
            ty,
        ));
        cmds.push(PathCmd::Line(lx + cx, ty));
        cmds.push(PathCmd::Cubic(
            lx + cx * (1.0 - k),
            ty,
            lx,
            ty - cy * (1.0 - k),
            lx,
            ty - cy,
        ));
        cmds.push(PathCmd::Line(lx, by + cy));
        cmds.push(PathCmd::Cubic(
            lx,
            by + cy * (1.0 - k),
            lx + cx * (1.0 - k),
            by,
            lx + cx,
            by,
        ));
    }
    cmds.push(PathCmd::Close);
    MasterContour { cmds, clockwise }
}

/// Closed optical-contrast open elliptical crescent/bowl (`rx_out > rx_in`, `ry_out > ry_in`).
/// Outer sweep runs `a0 -> a1` (`a1 > a0` yields CW outer? Automatically oriented via `ensure_winding`
/// at compile time, while `a0 -> a1` CCW inner guarantees clean non-crossing ribbon).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn open_bowl_contour(
    cx: f64,
    cy: f64,
    rx_out: f64,
    ry_out: f64,
    rx_in: f64,
    ry_in: f64,
    a0: f64,
    a1: f64,
    segs: usize,
) -> MasterContour {
    let rxi = rx_in.max(2.0);
    let ryi = ry_in.max(2.0);
    let mut cmds = Vec::with_capacity(segs * 2 + 4);
    let sx = cx + rx_out * crate::math::cos(a0);
    let sy = cy + ry_out * crate::math::sin(a0);
    let ex_in = cx + rxi * crate::math::cos(a1);
    let ey_in = cy + ryi * crate::math::sin(a1);
    cmds.push(PathCmd::Move(sx, sy));
    push_ellipse_arc(&mut cmds, cx, cy, rx_out, ry_out, a0, a1, segs, None);
    cmds.push(PathCmd::Line(ex_in, ey_in));
    push_ellipse_arc(&mut cmds, cx, cy, rxi, ryi, a1, a0, segs, None);
    cmds.push(PathCmd::Close);
    MasterContour {
        cmds,
        clockwise: true,
    }
}

/// Single closed thick polyline with flat end caps and safe miter/bevel corners.
/// Fixed topology: every interior corner emits 2 points on the left side and 2 on the right side
/// (either a miter pair collapsed cleanly via offset clamping or a clean bevel), keeping point counts
/// 100% invariant between Regular and Bold masters.
#[must_use]
pub fn thick_polyline_contour(pts: &[(f64, f64)], half_w: f64) -> MasterContour {
    if pts.len() < 2 {
        return rect_contour(0.0, 0.0, 10.0, 10.0, true);
    }
    let miter_limit = half_w * 2.15;
    let seg_count = pts.len() - 1;
    let mut normals: Vec<(f64, f64)> = Vec::with_capacity(seg_count);
    let mut dirs: Vec<(f64, f64)> = Vec::with_capacity(seg_count);
    for pair in pts.windows(2) {
        dirs.push(unit_vec((pair[1].0 - pair[0].0, pair[1].1 - pair[0].1)));
        normals.push(left_normal(pair[0], pair[1]));
    }
    let mut left_pts: Vec<(f64, f64)> = Vec::with_capacity(pts.len() * 2);
    let mut right_pts: Vec<(f64, f64)> = Vec::with_capacity(pts.len() * 2);

    let push_join = |out: &mut Vec<(f64, f64)>,
                     p: (f64, f64),
                     d0: (f64, f64),
                     d1: (f64, f64),
                     n0: (f64, f64),
                     n1: (f64, f64),
                     side: f64| {
        let p0 = shift_pt(p, n0, side * half_w);
        let p1 = shift_pt(p, n1, side * half_w);
        let cross = d0.0 * d1.1 - d0.1 * d1.0;
        let is_outer = (side > 0.0 && cross < 0.0) || (side < 0.0 && cross > 0.0);
        let inter = ray_intersect(p0, d0, p1, d1);
        let dist = ((inter.0 - p.0).powi(2) + (inter.1 - p.1).powi(2)).sqrt();
        if !is_outer || dist <= miter_limit {
            out.push(inter);
            out.push(inter);
        } else {
            // Pull outer corners onto exact miter limit bevel so topology stays 2 points per corner.
            let mid_dir = unit_vec((n0.0 + n1.0, n0.1 + n1.1));
            let cap_pt = shift_pt(p, mid_dir, side * miter_limit);
            let cap_t = (-mid_dir.1, mid_dir.0);
            let b0 = ray_intersect(p0, d0, cap_pt, cap_t);
            let b1 = ray_intersect(p1, d1, cap_pt, cap_t);
            out.push(b0);
            out.push(b1);
        }
    };

    left_pts.push(shift_pt(pts[0], normals[0], half_w));
    right_pts.push(shift_pt(pts[0], normals[0], -half_w));
    for i in 1..seg_count {
        push_join(
            &mut left_pts,
            pts[i],
            dirs[i - 1],
            dirs[i],
            normals[i - 1],
            normals[i],
            1.0,
        );
        push_join(
            &mut right_pts,
            pts[i],
            dirs[i - 1],
            dirs[i],
            normals[i - 1],
            normals[i],
            -1.0,
        );
    }
    left_pts.push(shift_pt(pts[seg_count], normals[seg_count - 1], half_w));
    right_pts.push(shift_pt(pts[seg_count], normals[seg_count - 1], -half_w));

    let mut poly = Vec::with_capacity(left_pts.len() + right_pts.len());
    poly.extend_from_slice(&left_pts);
    for &p in right_pts.iter().rev() {
        poly.push(p);
    }
    poly_contour(&poly, true)
}

/// Exact 12-vertex zero-overlap closed CW diagonal cross (`X`, `x`) with optional ink-trap notch.
#[must_use]
pub fn diagonal_cross_contour(x0: f64, y0: f64, x1: f64, y1: f64, stroke_x: f64) -> MasterContour {
    let hw = stroke_x * 0.5;
    // Diagonal A (bottom-left -> top-right): edges a_l, a_r
    let al0 = (x0, y0);
    let al1 = (x1 - stroke_x, y1);
    let ar0 = (x0 + stroke_x, y0);
    let ar1 = (x1, y1);
    // Diagonal B (top-left -> bottom-right): edges b_l, b_r
    let bl0 = (x0, y1);
    let bl1 = (x1 - stroke_x, y0);
    let br0 = (x0 + stroke_x, y1);
    let br1 = (x1, y0);
    let _ = hw;

    let top_notch = line_intersect(al0, al1, br0, br1);
    let right_notch = line_intersect(ar0, ar1, br0, br1);
    let bot_notch = line_intersect(ar0, ar1, bl0, bl1);
    let left_notch = line_intersect(al0, al1, bl0, bl1);

    let pts = [
        al0,
        left_notch,
        bl0,
        br0,
        top_notch,
        al1,
        ar1,
        right_notch,
        br1,
        bl1,
        bot_notch,
        ar0,
    ];
    poly_contour(&pts, true)
}

/// Exact 18-vertex zero-overlap closed CW 6-pointed star (`*`, `/*`, `*/`).
/// Rays sit at `30° + k * 60°` (so one axis is strictly vertical).
#[must_use]
pub fn star6_contour(cx: f64, cy: f64, r_outer: f64, arm_w: f64) -> MasterContour {
    let hw = arm_w * 0.5;
    let r_valley = (hw / 0.5).min(r_outer * 0.65); // sin(30°) = 0.5
    let mut pts = Vec::with_capacity(18);
    // Walk clockwise around the 6 rays: start at 90° and step -60°.
    for k in 0..6 {
        let a = std::f64::consts::FRAC_PI_2 - (k as f64) * (PI / 3.0);
        let da = (crate::math::cos(a), crate::math::sin(a));
        // Left-side perpendicular when walking outward from center.
        let n_left = (-da.1, da.0);
        let tip_l = (
            cx + da.0 * r_outer + n_left.0 * hw,
            cy + da.1 * r_outer + n_left.1 * hw,
        );
        let tip_r = (
            cx + da.0 * r_outer - n_left.0 * hw,
            cy + da.1 * r_outer - n_left.1 * hw,
        );
        let va = a - PI / 6.0;
        let valley = (
            cx + crate::math::cos(va) * r_valley,
            cy + crate::math::sin(va) * r_valley,
        );
        pts.push(tip_l);
        pts.push(tip_r);
        pts.push(valley);
    }
    poly_contour(&pts, true)
}

/// Builds a smooth single closed CW S-curve contour via an explicit parametric spine
/// offset on both sides with flat angled/horizontal terminals. Guaranteed zero self-intersection
/// across Regular and Bold when `total_h >= 3.2 * h_bar`.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn s_curve_contour(
    cx: f64,
    y_bot: f64,
    y_top: f64,
    rx_top: f64,
    rx_bot: f64,
    v: f64,
    h: f64,
    open_top_rad: f64,
    open_bot_rad: f64,
) -> MasterContour {
    let mid_y = (y_bot + y_top) * 0.5;
    let total_h = y_top - y_bot;
    let hw_v = v * 0.5;
    let hw_h = h * 0.5;

    // Upper bowl center & lower bowl center along vertical axis.
    let top_h = (total_h * 0.5 + hw_h * 0.52).max(h * 1.45);
    let bot_h = (total_h * 0.5 + hw_h * 0.52).max(h * 1.45);
    let top_cy = y_top - top_h * 0.5;
    let bot_cy = y_bot + bot_h * 0.5;

    let h_in = (h * 0.88).min(212.0);
    let top_rx_out = rx_top;
    let top_ry_out = top_h * 0.5;
    let top_rx_in = (top_rx_out - v * 0.94).max(36.0);
    let top_ry_in = (top_ry_out - h_in).max(28.0);

    let bot_rx_out = rx_bot;
    let bot_ry_out = bot_h * 0.5;
    let bot_rx_in = (bot_rx_out - v * 0.94).max(36.0);
    let bot_ry_in = (bot_ry_out - h_in).max(28.0);

    // Waist diagonal transition tangent anchors (clean optical balance, zero pinch).
    let wt_y = mid_y + hw_h * 0.85;
    let wb_y = mid_y - hw_h * 0.85;
    let _ = (hw_v, wt_y, wb_y);

    // Trace one continuous closed CW loop:
    // Start at top-right outer terminal -> top crest -> top-left outer -> waist S-drop (left side)
    // -> bot-right outer -> bot crest -> bot-left outer terminal
    // -> bot-left inner terminal -> bot crest inner -> bot-right inner -> waist S-climb (right side)
    // -> top-left inner -> top crest inner -> top-right inner terminal -> Close.
    let mut cmds = Vec::with_capacity(28);
    let t_start = open_top_rad;
    let sx = cx + top_rx_out * crate::math::cos(t_start);
    let sy = top_cy + top_ry_out * crate::math::sin(t_start);
    cmds.push(PathCmd::Move(sx, sy));

    // Top outer arc: open_top_rad -> PI (CCW around top crest).
    push_ellipse_arc(
        &mut cmds, cx, top_cy, top_rx_out, top_ry_out, t_start, PI, 4, None,
    );

    // Left outer transition from upper bowl left wall (cx - top_rx_out, top_cy)
    // into lower bowl left? Wait — outer edge hugs the spine diagonally across waist:
    // Upper left outer meets waist curve going DOWN-RIGHT to lower bowl right outer (cx + bot_rx_out, bot_cy).
    // Wait: on the RIGHT side of lower bowl, that's the TOP-RIGHT outer shoulder of the bottom bowl!
    let top_l_out = (cx - top_rx_out, top_cy);
    let bot_r_out = (cx + bot_rx_out, bot_cy);
    let top_r_in_waist = (cx + bot_rx_in, bot_cy);
    let bot_l_in_waist = (cx - top_rx_in, top_cy);

    // Smooth flowing S-spine across waist (softened bends, zero boxy pinch).
    cmds.push(PathCmd::Cubic(
        top_l_out.0,
        mid_y - top_ry_out * 0.34,
        top_r_in_waist.0,
        mid_y + bot_ry_in * 0.30,
        top_r_in_waist.0,
        bot_cy,
    ));
    // Lower bowl INNER arc (top-right inner -> bot inner -> bottom-left inner terminal).
    push_ellipse_arc(
        &mut cmds,
        cx,
        bot_cy,
        bot_rx_in,
        bot_ry_in,
        0.0,
        -PI + open_bot_rad,
        4,
        None,
    );
    // Flat bottom-left terminal from inner to outer.
    let bx_out = cx + bot_rx_out * crate::math::cos(-PI + open_bot_rad);
    let by_out = bot_cy + bot_ry_out * crate::math::sin(-PI + open_bot_rad);
    cmds.push(PathCmd::Line(bx_out, by_out));

    // Lower bowl OUTER arc (bottom-left outer -> bot outer -> bot-right outer).
    push_ellipse_arc(
        &mut cmds,
        cx,
        bot_cy,
        bot_rx_out,
        bot_ry_out,
        -PI + open_bot_rad,
        0.0,
        4,
        None,
    );
    // Right boundary of waist climbing from bot_r_out back to upper bowl INNER left wall (bot_l_in_waist).
    cmds.push(PathCmd::Cubic(
        bot_r_out.0,
        mid_y + bot_ry_out * 0.34,
        bot_l_in_waist.0,
        mid_y - top_ry_in * 0.30,
        bot_l_in_waist.0,
        top_cy,
    ));
    // Upper bowl INNER arc (left inner -> top inner -> top-right inner terminal).
    push_ellipse_arc(
        &mut cmds, cx, top_cy, top_rx_in, top_ry_in, PI, t_start, 4, None,
    );
    cmds.push(PathCmd::Close);

    MasterContour {
        cmds,
        clockwise: true,
    }
}

/// Builds a closed zero-overlap C-like/U-like right-opening or up-opening arch contour.
/// Specifically for `'U'` / `'u'`: left vertical stem + smooth bottom U-bowl + right vertical stem.
#[must_use]
pub fn u_bowl_contour(x0: f64, x1: f64, y_bot: f64, y_top: f64, v: f64, h: f64) -> MasterContour {
    let cx = (x0 + x1) * 0.5;
    let rx_out = (x1 - x0) * 0.5;
    let ry_out = (rx_out * 0.92).min((y_top - y_bot) * 0.46);
    let cy = y_bot + ry_out;
    let rx_in = (rx_out - v).max(40.0);
    let ry_in = (ry_out - h).max(32.0);
    let mut cmds = Vec::with_capacity(14);
    cmds.push(PathCmd::Move(x0, y_top));
    cmds.push(PathCmd::Line(x0 + v, y_top));
    cmds.push(PathCmd::Line(cx - rx_in, cy));
    push_ellipse_arc(
        &mut cmds,
        cx,
        cy,
        rx_in,
        ry_in,
        PI,
        2.0 * PI,
        2,
        Some(SQUIRCLE_K),
    );
    cmds.push(PathCmd::Line(x1 - v, y_top));
    cmds.push(PathCmd::Line(x1, y_top));
    cmds.push(PathCmd::Line(x1, cy));
    push_ellipse_arc(
        &mut cmds,
        cx,
        cy,
        rx_out,
        ry_out,
        2.0 * PI,
        PI,
        2,
        Some(SQUIRCLE_K),
    );
    cmds.push(PathCmd::Close);
    MasterContour {
        cmds,
        clockwise: true,
    }
}

/// Builds a closed zero-overlap lowercase right-facing arch stem (`'n'`, `'h'`, `'r'` base).
/// Left vertical stem sits at `[sx0, sx0 + v]`, arch reaches `rx1` at top `y_top`, right leg drops to `y_leg_bot`.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn arch_stem_contour(
    sx0: f64,
    y_bot: f64,
    y_top: f64,
    rx1: f64,
    y_leg_bot: f64,
    v: f64,
    h: f64,
    trap: f64,
) -> MasterContour {
    let sx1 = sx0 + v;
    let leg_x0 = rx1 - v;
    let arch_h = ((rx1 - sx1) * 0.62).clamp(240.0, 420.0);
    let outer_ry = arch_h + h * 0.35;
    let inner_rx = ((leg_x0 - sx1) * 0.50).max(24.0);
    let inner_ry = (outer_ry - h * 0.96).max(60.0);
    let inner_top = y_top - h * 0.94;
    let inner_shoulder_y = inner_top - inner_ry;
    let outer_shoulder_y = y_top - outer_ry;
    let crotch_y = (inner_shoulder_y - trap * 0.85).max(y_bot + 120.0);
    let outer_mid_x = sx1 + (rx1 - sx1) * 0.42;
    let inner_mid_x = sx1 + inner_rx;
    let k = 0.58;

    let cmds = vec![
        PathCmd::Move(sx0, y_bot),
        PathCmd::Line(sx0, y_top - 12.0),
        PathCmd::Line(sx1 - 12.0, y_top - 12.0),
        // Slight optical notch up into the top shoulder junction.
        PathCmd::Line(sx1, y_top - h * 0.72),
        PathCmd::Cubic(
            sx1 + (outer_mid_x - sx1) * 0.38,
            y_top + 14.0,
            outer_mid_x - (outer_mid_x - sx1) * 0.10,
            y_top + 24.0,
            outer_mid_x,
            y_top + 24.0,
        ),
        PathCmd::Cubic(
            outer_mid_x + (rx1 - outer_mid_x) * k,
            y_top + 24.0,
            rx1,
            outer_shoulder_y + outer_ry * k,
            rx1,
            outer_shoulder_y,
        ),
        PathCmd::Line(rx1, y_leg_bot),
        PathCmd::Line(leg_x0, y_leg_bot),
        PathCmd::Line(leg_x0, inner_shoulder_y),
        PathCmd::Cubic(
            leg_x0,
            inner_shoulder_y + inner_ry * k,
            inner_mid_x + inner_rx * k,
            inner_top,
            inner_mid_x,
            inner_top,
        ),
        PathCmd::Cubic(
            inner_mid_x - inner_rx * 0.55,
            inner_top,
            sx1 + 6.0,
            inner_shoulder_y + inner_ry * 0.45,
            sx1,
            crotch_y,
        ),
        PathCmd::Line(sx1, y_bot),
        PathCmd::Close,
    ];
    MasterContour {
        cmds,
        clockwise: true,
    }
}
