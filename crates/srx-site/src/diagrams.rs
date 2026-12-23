use crate::ingest::{SUBTRACK_DEFS, ToolRow};
use crate::markdown::html_escape;
use std::collections::BTreeMap;

/// Minimal inline geometric Sharbh crest (Trishula + Chandra crescent + swept blades).
/// Zero `<style>` tags, zero inline `style=`, zero nested `<svg>`.
pub fn render_hero_crest_svg() -> &'static str {
    r#"<svg class="hero-crest" viewBox="0 0 120 120" width="56" height="56" role="img" aria-label="Sharbh Trishula and Crescent crest">
  <rect class="crest-tile" x="8" y="8" width="104" height="104" rx="24" fill="none" stroke-width="1.5"/>
  <path class="crest-stroke crest-wing" d="M48 68 C34 58 24 46 18 34 C25 52 35 66 48 76" fill="none" stroke-width="2" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-wing" d="M72 68 C86 58 96 46 102 34 C95 52 85 66 72 76" fill="none" stroke-width="2" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M60 18 L60 98" fill="none" stroke-width="2.6" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M44 36 C44 50 51 54 60 54 C69 54 76 50 76 36" fill="none" stroke-width="2.4" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-moon" d="M45 64 C48 76 53 81 60 81 C67 81 72 76 75 64" fill="none" stroke-width="2.4" stroke-linecap="round" pathLength="100"/>
</svg>"#
}

/// Symmetric 3-tier inline-SVG IPC and blind-relay bus (`0 B JS`, CSS `stroke-dashoffset` flow).
/// Top: 6 equal-width surfaces -> Center: full-width `srxd` rail -> Bottom: 3 equal-width pillars.
pub fn render_ipc_topology_svg() -> &'static str {
    r#"<svg class="topo-svg" viewBox="0 0 960 400" width="960" height="400" role="img" aria-label="Sharbh symmetric three-tier srxd IPC and blind-relay topology">
  <!-- Top tier vertical conduits (6 equal-width surfaces -> srxd) -->
  <path class="ipc-wire wire-cli" d="M95 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold wire-cli" pathLength="100" d="M95 82 V156" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-tui" d="M249 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold pkt-d2 wire-tui" pathLength="100" d="M249 82 V156" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-gui" d="M403 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-gold pkt-d3 wire-gui" pathLength="100" d="M403 82 V156" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-web" d="M557 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-info pkt-d2 wire-web" pathLength="100" d="M557 82 V156" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-mob" d="M711 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-info pkt-d4 wire-mob" pathLength="100" d="M711 82 V156" fill="none" stroke-width="2.6"/>
  <path class="ipc-wire wire-tv" d="M865 82 V156" fill="none" stroke-width="1.6"/>
  <path class="ipc-packet pkt-ok pkt-d5 wire-tv" pathLength="100" d="M865 82 V156" fill="none" stroke-width="2.6"/>
  <!-- Bottom tier vertical conduits (srxd -> 3 equal-width enforcement/storage/relay pillars) -->
  <path class="ipc-wire wire-core" d="M170 242 V304" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-ok pkt-d2 wire-core" pathLength="100" d="M170 242 V304" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-cas" d="M480 242 V304" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-gold pkt-d3 wire-cas" pathLength="100" d="M480 242 V304" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-relay" d="M790 242 V304" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-info pkt-d4 wire-relay" pathLength="100" d="M790 242 V304" fill="none" stroke-width="2.8"/>
  <!-- Top tier: 6 equal-width surfaces (width=142, gap=12, x=24..936) -->
  <g class="topo-node topo-node-cli"><rect x="24" y="24" width="142" height="58" rx="10"/><text x="95" y="49" text-anchor="middle" class="topo-title">CLI (srx)</text><text x="95" y="67" text-anchor="middle" class="topo-sub">Local UDS / Pipe</text></g>
  <g class="topo-node topo-node-tui"><rect x="178" y="24" width="142" height="58" rx="10"/><text x="249" y="49" text-anchor="middle" class="topo-title">TUI (srx-tui)</text><text x="249" y="67" text-anchor="middle" class="topo-sub">PTY Session Mux</text></g>
  <g class="topo-node topo-node-gui"><rect x="332" y="24" width="142" height="58" rx="10"/><text x="403" y="49" text-anchor="middle" class="topo-title">Desktop GUI</text><text x="403" y="67" text-anchor="middle" class="topo-sub">GPU Editor + SHM</text></g>
  <g class="topo-node topo-node-web"><rect x="486" y="24" width="142" height="58" rx="10"/><text x="557" y="49" text-anchor="middle" class="topo-title">app.sharbh.dev</text><text x="557" y="67" text-anchor="middle" class="topo-sub">Zero Trust Web</text></g>
  <g class="topo-node topo-node-mob"><rect x="640" y="24" width="142" height="58" rx="10"/><text x="711" y="49" text-anchor="middle" class="topo-title">Mobile / Tablet</text><text x="711" y="67" text-anchor="middle" class="topo-sub">QUIC + QR Pair</text></g>
  <g class="topo-node topo-node-tv"><rect x="794" y="24" width="142" height="58" rx="10"/><text x="865" y="49" text-anchor="middle" class="topo-title">TV Kiosk</text><text x="865" y="67" text-anchor="middle" class="topo-sub">Read-Only LAN</text></g>
  <!-- Center tier: full-width sovereign kernel rail -->
  <g class="topo-node topo-core"><rect x="24" y="156" width="912" height="86" rx="14"/><text x="480" y="191" text-anchor="middle" class="topo-core-title">srxd — Sovereign Workspace Daemon</text><text x="480" y="218" text-anchor="middle" class="topo-badge">Typed IPC  ·  Zero Host Keys in Child Env  ·  Local-First Runtime</text></g>
  <!-- Bottom tier: 3 equal-width pillars (width=292, gap=18, x=24..936) -->
  <g class="topo-node topo-node-core"><rect x="24" y="304" width="292" height="72" rx="12"/><text x="170" y="335" text-anchor="middle" class="topo-title">Cedar Policy Gate</text><text x="170" y="357" text-anchor="middle" class="topo-sub">Fail-Closed · Tier 1–3 Sandbox</text></g>
  <g class="topo-node topo-node-cas"><rect x="334" y="304" width="292" height="72" rx="12"/><text x="480" y="335" text-anchor="middle" class="topo-title">CAS /undo Store</text><text x="480" y="357" text-anchor="middle" class="topo-sub">HolisticCheckpoint · Monotonic Audit</text></g>
  <g class="topo-node topo-node-relay"><rect x="644" y="304" width="292" height="72" rx="12"/><text x="790" y="335" text-anchor="middle" class="topo-title">srx-relay → app.sharbh.dev</text><text x="790" y="357" text-anchor="middle" class="topo-sub">Tunnel Live · E2EE v0.3.0</text></g>
</svg>"#
}

/// Theme-aware proportional verdict distribution stacked bar (`vbar-*` CSS classes).
pub fn render_verdict_bar_svg(sup: usize, fnd: usize, int: usize, dis: usize) -> String {
    let total = (sup + fnd + int + dis).max(1) as f64;
    let w_sup = ((sup as f64 / total) * 1000.0).round() as u32;
    let w_fnd = ((fnd as f64 / total) * 1000.0).round() as u32;
    let w_int = ((int as f64 / total) * 1000.0).round() as u32;
    let x_fnd = w_sup;
    let x_int = x_fnd + w_fnd;
    let x_dis = x_int + w_int;
    let w_dis = 1000u32.saturating_sub(x_dis);
    format!(
        "<svg class=\"verdict-bar-svg\" viewBox=\"0 0 1000 22\" preserveAspectRatio=\"none\" role=\"img\" aria-label=\"Tool verdict distribution\">\
<rect class=\"vbar-sup\" x=\"0\" y=\"0\" width=\"{w_sup}\" height=\"22\"/>\
<rect class=\"vbar-fnd\" x=\"{x_fnd}\" y=\"0\" width=\"{w_fnd}\" height=\"22\"/>\
<rect class=\"vbar-int\" x=\"{x_int}\" y=\"0\" width=\"{w_int}\" height=\"22\"/>\
<rect class=\"vbar-dis\" x=\"{x_dis}\" y=\"0\" width=\"{w_dis}\" height=\"22\"/>\
</svg>"
    )
}

/// Clickable 20-subtrack × 4-verdict stacked heatmap SVG generated from live `ToolRow` data.
pub fn render_subtrack_heatmap_svg(
    tools: &[ToolRow],
    prefix: &str,
    href: &dyn Fn(&str) -> String,
) -> String {
    let mut counts: BTreeMap<&str, (usize, usize, usize, usize)> = BTreeMap::new();
    for (id, _) in SUBTRACK_DEFS {
        counts.insert(*id, (0, 0, 0, 0));
    }
    for t in tools {
        let entry = counts.entry(t.subtrack_id).or_insert((0, 0, 0, 0));
        match t.verdict_code {
            "sup" => entry.0 += 1,
            "fnd" => entry.1 += 1,
            "int" => entry.2 += 1,
            _ => entry.3 += 1,
        }
    }
    let max_row = counts
        .values()
        .map(|(a, b, c, d)| a + b + c + d)
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let bar_x = 250.0f64;
    let bar_max_w = 515.0f64;
    let row_h = 22usize;
    let height = SUBTRACK_DEFS.len() * row_h + 24;

    let mut out = format!(
        "<svg class=\"heatmap-svg\" viewBox=\"0 0 840 {height}\" width=\"840\" height=\"{height}\" role=\"group\" aria-label=\"20-subtrack tool verdict heatmap\">\n"
    );
    for (idx, (id, label)) in SUBTRACK_DEFS.iter().enumerate() {
        let (sup, fnd, int, dis) = counts.get(id).copied().unwrap_or((0, 0, 0, 0));
        let sum = sup + fnd + int + dis;
        let y = 10 + idx * row_h;
        let w_sup = ((sup as f64 / max_row) * bar_max_w).round() as u32;
        let w_fnd = ((fnd as f64 / max_row) * bar_max_w).round() as u32;
        let w_int = ((int as f64 / max_row) * bar_max_w).round() as u32;
        let w_dis = ((dis as f64 / max_row) * bar_max_w).round() as u32;
        let x1 = bar_x as u32;
        let x2 = x1 + w_sup;
        let x3 = x2 + w_fnd;
        let x4 = x3 + w_int;
        let track_url = href(&format!("{prefix}/track/{id}/"));
        let title_attr = format!(
            "{label}: {sum} tools ({sup} Supersede, {fnd} Foundation, {int} Interop, {dis} Disqualified)"
        );
        out.push_str(&format!(
            "<a href=\"{}\"><g class=\"hm-row\"><title>{}</title>\
<rect class=\"hm-bg\" x=\"4\" y=\"{y}\" width=\"832\" height=\"18\" rx=\"4\"/>\
<text class=\"hm-label\" x=\"12\" y=\"{}\">{}</text>\
<rect class=\"vbar-sup\" x=\"{x1}\" y=\"{}\" width=\"{w_sup}\" height=\"12\" rx=\"2\"/>\
<rect class=\"vbar-fnd\" x=\"{x2}\" y=\"{}\" width=\"{w_fnd}\" height=\"12\"/>\
<rect class=\"vbar-int\" x=\"{x3}\" y=\"{}\" width=\"{w_int}\" height=\"12\"/>\
<rect class=\"vbar-dis\" x=\"{x4}\" y=\"{}\" width=\"{w_dis}\" height=\"12\" rx=\"2\"/>\
<text class=\"hm-count\" x=\"824\" y=\"{}\" text-anchor=\"end\">{sum}</text>\
</g></a>\n",
            html_escape(&track_url),
            html_escape(&title_attr),
            y + 13,
            html_escape(label),
            y + 3,
            y + 3,
            y + 3,
            y + 3,
            y + 13
        ));
    }
    out.push_str("</svg>\n");
    out
}

/// Hard node cap matching `srx-kit` `PlanBoardModel` (`VER-SURF-60`).
pub const MAX_MERMAID_NODES: usize = 250;
/// Hard byte cap for Mermaid DAG source (`32 KiB`, `VER-SURF-60`).
pub const MAX_MERMAID_BYTES: usize = 32 * 1024;

/// Axis-aligned bounding box of a laid-out Mermaid node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// Returns `true` if two bounding boxes overlap (strictly positive intersection area).
pub fn rects_overlap(a: LayoutRect, b: LayoutRect) -> bool {
    a.x < b.x.saturating_add(b.w)
        && a.x.saturating_add(a.w) > b.x
        && a.y < b.y.saturating_add(b.h)
        && a.y.saturating_add(a.h) > b.y
}

/// Strips dangerous Mermaid directives (`click`, `href`, `%%{init}%%`, URLs, raw HTML) (`VER-SURF-60`).
/// Returns `None` if `raw` exceeds `MAX_MERMAID_BYTES`.
pub fn sanitize_mermaid_block(raw: &str) -> Option<String> {
    if raw.len() > MAX_MERMAID_BYTES {
        return None;
    }
    let mut kept = Vec::new();
    for line in raw.lines() {
        if line.chars().any(|c| {
            (c.is_control() && c != '\t')
                || matches!(
                    c,
                    '\u{202A}'..='\u{202E}'
                        | '\u{2066}'..='\u{2069}'
                        | '\u{200E}'
                        | '\u{200F}'
                        | '\u{061C}'
                        | '\u{FEFF}'
                )
        }) {
            continue;
        }
        let trimmed = line.trim();
        let blocked = is_dangerous_mermaid_segment(trimmed)
            || trimmed
                .split(';')
                .any(|seg| is_dangerous_mermaid_segment(seg.trim()));
        if blocked {
            continue;
        }
        kept.push(line);
    }
    Some(kept.join("\n"))
}

fn is_dangerous_mermaid_segment(segment: &str) -> bool {
    let lower = segment.to_ascii_lowercase();
    let stripped_arrows = segment
        .replace("-.->", "")
        .replace("-->", "")
        .replace("==>", "")
        .replace("->", "");
    lower == "click"
        || lower.starts_with("click ")
        || lower.starts_with("click\t")
        || lower.starts_with("%%{")
        || lower.contains("href")
        || lower.contains("javascript:")
        || lower.contains("vbscript:")
        || lower.contains("data:")
        || lower.contains("url(")
        || lower.contains("callback")
        || lower.contains("&#")
        || ((lower.starts_with("classdef")
            || lower.starts_with("style")
            || lower.starts_with("linkstyle"))
            && (lower.contains("http") || lower.contains("url(")))
        || segment.contains('<')
        || stripped_arrows.contains('>')
}

#[derive(Debug, Clone)]
struct FlowEdge {
    from: usize,
    to: usize,
    dashed: bool,
    cycle: bool,
}

#[derive(Debug, Clone)]
struct FlowSubgraph {
    label: String,
    members: Vec<usize>,
}

/// Pure-Rust Sugiyama layered DAG compiler for Mermaid flowcharts (`VER-SURF-60`).
/// Returns laid-out node bounding boxes (for zero-overlap verification) and inline SVG.
pub fn compile_mermaid_layout(src: &str) -> Option<(Vec<LayoutRect>, String)> {
    let clean = sanitize_mermaid_block(src)?;
    let mut lines = clean
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("%%"));
    let header = lines.next()?;
    let h_upper = header.to_ascii_uppercase();
    let is_lr = if h_upper.starts_with("FLOWCHART LR")
        || h_upper.starts_with("FLOWCHART RL")
        || h_upper.starts_with("GRAPH LR")
        || h_upper.starts_with("GRAPH RL")
    {
        true
    } else if h_upper.starts_with("FLOWCHART TD")
        || h_upper.starts_with("FLOWCHART TB")
        || h_upper.starts_with("GRAPH TD")
        || h_upper.starts_with("GRAPH TB")
    {
        false
    } else {
        return None;
    };

    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<FlowEdge> = Vec::new();
    let mut subgraphs: Vec<FlowSubgraph> = Vec::new();
    let mut sg_stack: Vec<usize> = Vec::new();

    for line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("classdef ")
            || lower.starts_with("style ")
            || lower.starts_with("linkstyle ")
            || lower.starts_with("class ")
            || lower.starts_with("direction ")
        {
            continue;
        }
        if lower.starts_with("subgraph ") {
            let rest = line[9..].trim();
            let (_id, lbl) = parse_node_token(rest);
            let idx = subgraphs.len();
            subgraphs.push(FlowSubgraph {
                label: lbl,
                members: Vec::new(),
            });
            sg_stack.push(idx);
            continue;
        }
        if lower == "end" {
            sg_stack.pop();
            continue;
        }

        let segments = split_edge_segments(line);
        if segments.len() == 1 {
            // Standalone node declaration (e.g., P4["Plane 04: Six Surfaces"]).
            for part in split_fanout(segments[0].1) {
                let _ = upsert_node_tracked(&mut nodes, part, &mut subgraphs, &sg_stack);
            }
            continue;
        }

        let mut prev_group: Vec<usize> = Vec::new();
        for (i, (sep, raw_part)) in segments.iter().enumerate() {
            let cleaned = strip_edge_label(raw_part);
            let mut cur_group = Vec::new();
            for part in split_fanout(cleaned) {
                if let Some(id) = upsert_node_tracked(&mut nodes, part, &mut subgraphs, &sg_stack) {
                    cur_group.push(id);
                }
            }
            if i > 0 {
                let dashed = *sep == "-.->";
                for &from in &prev_group {
                    for &to in &cur_group {
                        edges.push(FlowEdge {
                            from,
                            to,
                            dashed,
                            cycle: false,
                        });
                    }
                }
            }
            prev_group = cur_group;
        }
    }

    let n = nodes.len();
    if n == 0 || n > MAX_MERMAID_NODES {
        return None;
    }

    // 1. Bounded longest-path layering + cycle edge detection.
    let mut layer = vec![0usize; n];
    let max_iters = n.clamp(1, MAX_MERMAID_NODES);
    for _ in 0..max_iters {
        let mut changed = false;
        for e in &edges {
            let cand = layer[e.from] + 1;
            if cand > layer[e.to] && cand <= max_iters {
                layer[e.to] = cand;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for e in &mut edges {
        if e.from == e.to || layer[e.from] >= layer[e.to] {
            e.cycle = true;
        }
    }
    let max_layer = layer.iter().copied().max().unwrap_or(0);
    let num_layers = max_layer + 1;

    // 2. Barycenter crossing reduction (2 deterministic forward/backward sweeps).
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); num_layers];
    for (idx, &l) in layer.iter().enumerate() {
        layers[l].push(idx);
    }
    let mut pos_in_layer = vec![0usize; n];
    let refresh_pos = |ls: &[Vec<usize>], pos: &mut [usize]| {
        for group in ls {
            for (rank, &nid) in group.iter().enumerate() {
                pos[nid] = rank;
            }
        }
    };
    refresh_pos(&layers, &mut pos_in_layer);

    for _ in 0..2 {
        for l in 1..num_layers {
            layers[l].sort_by(|&a, &b| {
                let ba = barycenter(a, l - 1, &edges, &layer, &pos_in_layer, false);
                let bb = barycenter(b, l - 1, &edges, &layer, &pos_in_layer, false);
                ba.total_cmp(&bb).then_with(|| a.cmp(&b))
            });
            refresh_pos(&layers, &mut pos_in_layer);
        }
        for l in (0..max_layer).rev() {
            layers[l].sort_by(|&a, &b| {
                let ba = barycenter(a, l + 1, &edges, &layer, &pos_in_layer, true);
                let bb = barycenter(b, l + 1, &edges, &layer, &pos_in_layer, true);
                ba.total_cmp(&bb).then_with(|| a.cmp(&b))
            });
            refresh_pos(&layers, &mut pos_in_layer);
        }
    }

    // 3. Dynamic sizing & guaranteed zero-overlap coordinates.
    let node_h = 44usize;
    let max_chars = if is_lr { 30 } else { 44 };
    let labels: Vec<String> = nodes
        .iter()
        .map(|(_, l)| truncate_label(l, max_chars))
        .collect();
    let widths: Vec<usize> = labels
        .iter()
        .map(|l| (l.chars().count() * 8 + 36).clamp(124, 380))
        .collect();

    let mut rects = vec![
        LayoutRect {
            x: 0,
            y: 0,
            w: 0,
            h: node_h,
        };
        n
    ];

    let pad = 24usize;
    let (svg_w, svg_h) = if !is_lr {
        let gap_x = 24usize;
        let gap_y = 48usize;
        let row_widths: Vec<usize> = layers
            .iter()
            .map(|group| {
                if group.is_empty() {
                    0
                } else {
                    group.iter().map(|&id| widths[id]).sum::<usize>()
                        + gap_x * group.len().saturating_sub(1)
                }
            })
            .collect();
        let max_row_w = row_widths.iter().copied().max().unwrap_or(160);
        let total_w = max_row_w + pad * 2;
        for (l_idx, group) in layers.iter().enumerate() {
            let mut x = (total_w - row_widths[l_idx]) / 2;
            let y = pad + l_idx * (node_h + gap_y);
            for &nid in group {
                rects[nid] = LayoutRect {
                    x,
                    y,
                    w: widths[nid],
                    h: node_h,
                };
                x += widths[nid] + gap_x;
            }
        }
        let total_h = pad * 2 + num_layers * node_h + max_layer * gap_y;
        (total_w, total_h)
    } else {
        let gap_x = 48usize;
        let gap_y = 22usize;
        let col_widths: Vec<usize> = layers
            .iter()
            .map(|group| group.iter().map(|&id| widths[id]).max().unwrap_or(112))
            .collect();
        let col_heights: Vec<usize> = layers
            .iter()
            .map(|group| {
                if group.is_empty() {
                    0
                } else {
                    group.len() * node_h + gap_y * group.len().saturating_sub(1)
                }
            })
            .collect();
        let max_col_h = col_heights.iter().copied().max().unwrap_or(node_h);
        let total_h = max_col_h + pad * 2;
        let mut x = pad;
        for (l_idx, group) in layers.iter().enumerate() {
            let col_w = col_widths[l_idx];
            let mut y = (total_h - col_heights[l_idx]) / 2;
            for &nid in group {
                let nx = x + (col_w - widths[nid]) / 2;
                rects[nid] = LayoutRect {
                    x: nx,
                    y,
                    w: widths[nid],
                    h: node_h,
                };
                y += node_h + gap_y;
            }
            x += col_w + gap_x;
        }
        let total_w = x - gap_x + pad;
        (total_w, total_h)
    };

    // 4. Emit pure-geometry SVG (zero <defs>, zero duplicate IDs, zero inline style=").
    let mut out = format!(
        "<svg class=\"mmd-svg\" viewBox=\"0 0 {svg_w} {svg_h}\" width=\"{svg_w}\" height=\"{svg_h}\" role=\"img\" aria-label=\"Flowchart diagram\">\n"
    );

    // Optional subgraph frames (only drawn if padded box avoids non-member nodes).
    for sg in &subgraphs {
        if sg.members.is_empty() {
            continue;
        }
        let min_x = sg
            .members
            .iter()
            .map(|&i| rects[i].x)
            .min()
            .unwrap_or(0)
            .saturating_sub(12);
        let min_y = sg
            .members
            .iter()
            .map(|&i| rects[i].y)
            .min()
            .unwrap_or(0)
            .saturating_sub(20);
        let max_x = sg
            .members
            .iter()
            .map(|&i| rects[i].x + rects[i].w)
            .max()
            .unwrap_or(0)
            + 12;
        let max_y = sg
            .members
            .iter()
            .map(|&i| rects[i].y + rects[i].h)
            .max()
            .unwrap_or(0)
            + 10;
        let gbox = LayoutRect {
            x: min_x,
            y: min_y,
            w: max_x.saturating_sub(min_x),
            h: max_y.saturating_sub(min_y),
        };
        let collides_foreign =
            (0..n).any(|idx| !sg.members.contains(&idx) && rects_overlap(gbox, rects[idx]));
        if !collides_foreign {
            out.push_str(&format!(
                "<g class=\"mmd-group\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"12\"/><text x=\"{}\" y=\"{}\">{}</text></g>\n",
                gbox.x,
                gbox.y,
                gbox.w,
                gbox.h,
                gbox.x + 10,
                gbox.y + 13,
                html_escape(&truncate_label(&sg.label, 28))
            ));
        }
    }

    // Cubic Bezier edges + pure-geometry arrowheads.
    for e in &edges {
        let a = rects[e.from];
        let b = rects[e.to];
        let is_dashed = e.dashed || e.cycle;
        let edge_cls = if is_dashed {
            "mmd-edge mmd-edge--dashed"
        } else {
            "mmd-edge"
        };
        let arr_cls = if is_dashed {
            "mmd-arrow mmd-arrow--dashed"
        } else {
            "mmd-arrow"
        };
        if !is_lr {
            let x1 = a.x + a.w / 2;
            let y1 = a.y + a.h;
            let x2 = b.x + b.w / 2;
            let y2 = b.y;
            let mid_y = (y1 as isize + y2 as isize) / 2;
            out.push_str(&format!(
                "<path class=\"{edge_cls}\" d=\"M{x1} {y1} C{x1} {mid_y}, {x2} {mid_y}, {x2} {y2}\"/>\n"
            ));
            let ay = y2.saturating_sub(6);
            out.push_str(&format!(
                "<polygon class=\"{arr_cls}\" points=\"{x2},{y2} {},{ay} {},{ay}\"/>\n",
                x2.saturating_sub(4),
                x2.saturating_add(4)
            ));
        } else {
            let x1 = a.x + a.w;
            let y1 = a.y + a.h / 2;
            let x2 = b.x;
            let y2 = b.y + b.h / 2;
            let mid_x = (x1 as isize + x2 as isize) / 2;
            out.push_str(&format!(
                "<path class=\"{edge_cls}\" d=\"M{x1} {y1} C{mid_x} {y1}, {mid_x} {y2}, {x2} {y2}\"/>\n"
            ));
            let ax = x2.saturating_sub(6);
            out.push_str(&format!(
                "<polygon class=\"{arr_cls}\" points=\"{x2},{y2} {ax},{} {ax},{}\"/>\n",
                y2.saturating_sub(4),
                y2.saturating_add(4)
            ));
        }
    }

    for (idx, display) in labels.iter().enumerate() {
        let r = rects[idx];
        out.push_str(&format!(
            "<g class=\"mmd-node\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>\n",
            r.x,
            r.y,
            r.w,
            r.h,
            r.x + r.w / 2,
            r.y + r.h / 2 + 4,
            html_escape(display)
        ));
    }
    out.push_str("</svg>\n");
    Some((rects, out))
}

/// Pure-Rust compiler for Mermaid `flowchart` / `graph` blocks (delegates to Sugiyama engine).
pub fn render_mermaid_flowchart_svg(src: &str) -> Option<String> {
    compile_mermaid_layout(src).map(|(_, svg)| svg)
}

fn barycenter(
    node: usize,
    adj_layer: usize,
    edges: &[FlowEdge],
    layer: &[usize],
    pos_in_layer: &[usize],
    use_outgoing: bool,
) -> f64 {
    let mut sum = 0usize;
    let mut count = 0usize;
    for e in edges {
        let neighbor = if use_outgoing && e.from == node && layer[e.to] == adj_layer {
            Some(e.to)
        } else if !use_outgoing && e.to == node && layer[e.from] == adj_layer {
            Some(e.from)
        } else {
            None
        };
        if let Some(nb) = neighbor {
            sum += pos_in_layer[nb];
            count += 1;
        }
    }
    if count == 0 {
        pos_in_layer[node] as f64
    } else {
        sum as f64 / count as f64
    }
}

fn split_edge_segments(line: &str) -> Vec<(&'static str, &str)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut bracket_depth = 0usize;
    let mut start = 0usize;
    let mut pending_sep: &'static str = "";
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes {
            match b {
                b'[' | b'(' | b'{' => {
                    bracket_depth += 1;
                    i += 1;
                    continue;
                }
                b']' | b')' | b'}' => {
                    bracket_depth = bracket_depth.saturating_sub(1);
                    i += 1;
                    continue;
                }
                _ => {}
            }
            if bracket_depth == 0 {
                let tail = &line[i..];
                let mut matched = false;
                for sep in ["-.->", "==>", "-->", "---"] {
                    if tail.starts_with(sep) {
                        out.push((pending_sep, line[start..i].trim()));
                        pending_sep = sep;
                        i += sep.len();
                        start = i;
                        matched = true;
                        break;
                    }
                }
                if matched {
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push((pending_sep, line[start..].trim()));
    out
}

fn split_fanout(raw: &str) -> Vec<&str> {
    let bytes = raw.as_bytes();
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut bracket_depth = 0usize;
    let mut start = 0usize;
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'"' {
            in_quotes = !in_quotes;
            continue;
        }
        if !in_quotes {
            match b {
                b'[' | b'(' | b'{' => bracket_depth += 1,
                b']' | b')' | b'}' => bracket_depth = bracket_depth.saturating_sub(1),
                b'&' if bracket_depth == 0 => {
                    let s = raw[start..i].trim();
                    if !s.is_empty() {
                        out.push(s);
                    }
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    let tail = raw[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn strip_edge_label(raw: &str) -> &str {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('|')
        && let Some(end) = rest.find('|')
    {
        return rest[end + 1..].trim();
    }
    s
}

fn parse_node_token(raw: &str) -> (String, String) {
    let s = raw.trim();
    if s.is_empty() {
        return (String::new(), String::new());
    }
    let split_pos = s.find(['[', '(', '{']);
    if let Some(pos) = split_pos {
        let id = s[..pos].trim();
        let rest = s[pos..].trim();
        let inner = rest
            .strip_prefix("([")
            .and_then(|t| t.strip_suffix("])"))
            .or_else(|| rest.strip_prefix("((").and_then(|t| t.strip_suffix("))")))
            .or_else(|| rest.strip_prefix('[').and_then(|t| t.strip_suffix(']')))
            .or_else(|| rest.strip_prefix('(').and_then(|t| t.strip_suffix(')')))
            .or_else(|| rest.strip_prefix('{').and_then(|t| t.strip_suffix('}')))
            .unwrap_or(rest);
        let label = inner.trim().trim_matches('"').trim();
        if !id.is_empty() {
            return (
                id.to_owned(),
                if label.is_empty() {
                    id.to_owned()
                } else {
                    label.to_owned()
                },
            );
        }
        return (label.to_owned(), label.to_owned());
    }
    let clean = s.trim_matches('"').trim();
    (clean.to_owned(), clean.to_owned())
}

fn upsert_node_tracked(
    nodes: &mut Vec<(String, String)>,
    raw: &str,
    subgraphs: &mut [FlowSubgraph],
    sg_stack: &[usize],
) -> Option<usize> {
    let (id, label) = parse_node_token(raw);
    if id.is_empty() {
        return None;
    }
    let idx = if let Some(pos) = nodes.iter().position(|(k, _)| k == &id) {
        if nodes[pos].1 == id && label != id {
            nodes[pos].1 = label;
        }
        pos
    } else {
        let new_idx = nodes.len();
        nodes.push((id, label));
        new_idx
    };
    if let Some(&active_sg) = sg_stack.last()
        && !subgraphs[active_sg].members.contains(&idx)
    {
        subgraphs[active_sg].members.push(idx);
    }
    Some(idx)
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_owned();
    }
    let p: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{p}…")
}

/// Reactive inline SVG for Cedar Policy Gatekeeper Console.
pub fn render_cedar_shield_svg() -> &'static str {
    r#"<svg class="cedar-shield-svg" viewBox="0 0 380 108" width="380" height="108" role="img" aria-label="Cedar Policy Gatekeeper shield state">
  <rect class="cs-box" x="10" y="30" width="96" height="48" rx="10"/>
  <text x="58" y="51" text-anchor="middle" class="topo-title">srx-agent</text>
  <text x="58" y="67" text-anchor="middle" class="topo-sub">Tool Request</text>
  <line class="cs-beam" pathLength="100" x1="106" y1="54" x2="162" y2="54" stroke-width="2.5"/>
  <path class="cs-shield" d="M190 16 L222 28 V54 C222 72 208 86 190 93 C172 86 158 72 158 54 V28 Z"/>
  <text x="190" y="58" text-anchor="middle" class="topo-title">GATE</text>
  <line class="cs-out" pathLength="100" x1="222" y1="54" x2="274" y2="54" stroke-width="2.5"/>
  <rect class="cs-box" x="274" y="30" width="96" height="48" rx="10"/>
  <text x="322" y="51" text-anchor="middle" class="topo-title">Host / Net</text>
  <text x="322" y="67" text-anchor="middle" class="topo-sub">Fail-Closed</text>
  <line class="cs-audit" pathLength="100" x1="190" y1="93" x2="190" y2="106" stroke-width="2"/>
</svg>"#
}

/// Reactive inline SVG concentric rings for Trishula 3-Axis Containment Deck.
pub fn render_trishula_rings_svg() -> &'static str {
    r#"<svg class="trishula-svg" viewBox="0 0 260 260" width="260" height="260" role="img" aria-label="Trishula concentric containment rings">
  <circle class="tr-egress" cx="130" cy="130" r="108" fill="none" stroke-width="4" pathLength="100"/>
  <circle class="tr-sandbox" cx="130" cy="130" r="76" fill="none" stroke-width="4" pathLength="100"/>
  <circle class="tr-autonomy" cx="130" cy="130" r="42" fill="none" stroke-width="3.5" pathLength="100"/>
  <circle class="tr-core" cx="130" cy="130" r="14"/>
  <text x="130" y="16" text-anchor="middle" class="topo-badge">EGRESS</text>
  <text x="130" y="48" text-anchor="middle" class="topo-badge">SANDBOX</text>
  <text x="130" y="82" text-anchor="middle" class="topo-badge">AUTONOMY</text>
  <text x="130" y="135" text-anchor="middle" class="tr-core-lbl">AGENT</text>
</svg>"#
}

/// Shared integer 2:1 dimetric projection helper.
/// Requires `(a + b)` even so every projected coordinate lands on exact integers.
fn iso_pt(ox: i32, oy: i32, a: i32, b: i32, z: i32) -> (i32, i32) {
    debug_assert!((a + b).rem_euclid(2) == 0, "iso_pt requires even a+b");
    (ox + (a - b), oy + (a + b).div_euclid(2) - z)
}

fn iso_quad(ox: i32, oy: i32, pts: [(i32, i32, i32); 4], cls: &str) -> String {
    let mut d = String::new();
    for (idx, (a, b, z)) in pts.into_iter().enumerate() {
        let (x, y) = iso_pt(ox, oy, a, b, z);
        if idx > 0 {
            d.push(' ');
        }
        d.push_str(&format!("{x},{y}"));
    }
    format!("<polygon class=\"{cls}\" points=\"{d}\"/>")
}

#[allow(clippy::too_many_arguments)]
fn iso_box(
    ox: i32,
    oy: i32,
    a0: i32,
    b0: i32,
    z0: i32,
    da: i32,
    db: i32,
    dz: i32,
    top_cls: &str,
    left_cls: &str,
    right_cls: &str,
) -> String {
    let a1 = a0 + da;
    let b1 = b0 + db;
    let z1 = z0 + dz;
    let right = iso_quad(
        ox,
        oy,
        [(a1, b0, z0), (a1, b1, z0), (a1, b1, z1), (a1, b0, z1)],
        right_cls,
    );
    let left = iso_quad(
        ox,
        oy,
        [(a0, b1, z0), (a1, b1, z0), (a1, b1, z1), (a0, b1, z1)],
        left_cls,
    );
    let top = iso_quad(
        ox,
        oy,
        [(a0, b0, z1), (a1, b0, z1), (a1, b1, z1), (a0, b1, z1)],
        top_cls,
    );
    format!("{right}{left}{top}")
}

#[allow(clippy::too_many_arguments)]
fn iso_pad(ox: i32, oy: i32, a0: i32, b0: i32, z: i32, da: i32, db: i32, cls: &str) -> String {
    let a1 = a0 + da;
    let b1 = b0 + db;
    iso_quad(
        ox,
        oy,
        [(a0, b0, z), (a1, b0, z), (a1, b1, z), (a0, b1, z)],
        cls,
    )
}

fn iso_arrow(x0: i32, y0: i32, x1: i32, y1: i32, line_cls: &str, head_cls: &str) -> String {
    let dx = (x1 - x0) as f64;
    let dy = (y1 - y0) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let ux = dx / len;
    let uy = dy / len;
    let bx = x1 as f64 - ux * 8.0;
    let by = y1 as f64 - uy * 8.0;
    let px = -uy * 4.0;
    let py = ux * 4.0;
    let p1x = (bx + px).round() as i32;
    let p1y = (by + py).round() as i32;
    let p2x = (bx - px).round() as i32;
    let p2y = (by - py).round() as i32;
    format!(
        "<line class=\"{line_cls}\" x1=\"{x0}\" y1=\"{y0}\" x2=\"{}\" y2=\"{}\"/>\
<polygon class=\"{head_cls}\" points=\"{x1},{y1} {p1x},{p1y} {p2x},{p2y}\"/>",
        bx.round() as i32,
        by.round() as i32
    )
}

/// SC-01 Hero 4-plane isometric runtime stack (`252×202`, zero `<text>`).
pub fn render_hero_stack_svg() -> String {
    let p1 = iso_box(
        126,
        128,
        0,
        0,
        0,
        58,
        58,
        12,
        "iso-top",
        "iso-left",
        "iso-right",
    );
    let p2 = iso_box(
        126,
        128,
        0,
        0,
        30,
        58,
        58,
        12,
        "iso-top",
        "iso-left",
        "iso-right",
    );
    let p3 = iso_box(
        126,
        128,
        0,
        0,
        60,
        58,
        58,
        14,
        "iso-accent-top hstack-p3",
        "iso-accent-left hstack-p3",
        "iso-accent-right hstack-p3",
    );
    let p4 = iso_box(
        126,
        128,
        0,
        0,
        92,
        58,
        58,
        12,
        "iso-hi-top",
        "iso-left",
        "iso-right",
    );
    let core = iso_pad(126, 128, 22, 22, 75, 14, 14, "iso-core-pad");
    let leads = "<g class=\"hstack-leads\">\
<path class=\"hg-wire\" d=\"M0 59 H68\"/>\
<path class=\"hg-wire\" d=\"M0 90 H68\"/>\
<path class=\"hg-wire\" d=\"M0 121 H68\"/>\
<path class=\"hg-wire\" d=\"M0 151 H68\"/>\
<path class=\"hg-wire\" d=\"M184 59 H252\"/>\
<path class=\"hg-wire\" d=\"M184 90 H252\"/>\
<path class=\"hg-wire--danger\" d=\"M184 121 H252\"/>\
<path class=\"hg-wire\" d=\"M184 151 H252\"/>\
<path class=\"hg-march hg-march-info\" d=\"M0 59 H68\"/>\
<path class=\"hg-march hg-march-accent hg-d1\" d=\"M0 90 H68\"/>\
<path class=\"hg-march hg-march-accent hg-d2\" d=\"M0 121 H68\"/>\
<path class=\"hg-march hg-march-ok hg-d1\" d=\"M0 151 H68\"/>\
<path class=\"hg-march hg-march-ok\" d=\"M184 59 H252\"/>\
<path class=\"hg-march hg-march-info hg-d1\" d=\"M184 90 H252\"/>\
<path class=\"hg-march hg-march-danger hg-d2\" d=\"M184 121 H252\"/>\
<path class=\"hg-march hg-march-ok hg-d2\" d=\"M184 151 H252\"/>\
</g>";
    let pins = "<g class=\"hstack-leads\">\
<circle class=\"hg-node\" cx=\"68\" cy=\"59\" r=\"3.2\"/>\
<circle class=\"hg-node hg-node--accent\" cx=\"68\" cy=\"90\" r=\"3.2\"/>\
<circle class=\"hg-node\" cx=\"68\" cy=\"121\" r=\"3.2\"/>\
<circle class=\"hg-node\" cx=\"68\" cy=\"151\" r=\"3.2\"/>\
<circle class=\"hg-node\" cx=\"184\" cy=\"59\" r=\"3.2\"/>\
<circle class=\"hg-node\" cx=\"184\" cy=\"90\" r=\"3.2\"/>\
<circle class=\"hg-node hg-node--danger\" cx=\"184\" cy=\"121\" r=\"3.2\"/>\
<circle class=\"hg-node\" cx=\"184\" cy=\"151\" r=\"3.2\"/>\
</g>";
    format!(
        "<svg class=\"hstack-svg\" viewBox=\"0 0 252 202\" width=\"252\" height=\"202\" aria-hidden=\"true\">\
{leads}{p1}{p2}{p3}{core}{p4}{pins}\
</svg>"
    )
}

/// SC-01 Hero left gutter connectors (`64×202`, zero `<text>`).
pub fn render_hero_gutter_left_svg() -> &'static str {
    r#"<svg class="hg-svg" viewBox="0 0 64 202" width="64" height="202" preserveAspectRatio="none" aria-hidden="true">
<path class="hg-wire" d="M0 22 C32 22, 32 59, 64 59"/>
<path class="hg-wire" d="M0 75 C32 75, 32 90, 64 90"/>
<path class="hg-wire" d="M0 128 C32 128, 32 121, 64 121"/>
<path class="hg-wire" d="M0 181 C32 181, 32 151, 64 151"/>
<path class="hg-march hg-march-info" d="M0 22 C32 22, 32 59, 64 59"/>
<path class="hg-march hg-march-accent hg-d1" d="M0 75 C32 75, 32 90, 64 90"/>
<path class="hg-march hg-march-accent hg-d2" d="M0 128 C32 128, 32 121, 64 121"/>
<path class="hg-march hg-march-ok hg-d1" d="M0 181 C32 181, 32 151, 64 151"/>
</svg>"#
}

/// SC-01 Hero right gutter connectors (`64×202`, zero `<text>`).
pub fn render_hero_gutter_right_svg() -> &'static str {
    r#"<svg class="hg-svg" viewBox="0 0 64 202" width="64" height="202" preserveAspectRatio="none" aria-hidden="true">
<path class="hg-wire" d="M0 59 C32 59, 32 22, 64 22"/>
<path class="hg-wire" d="M0 90 C32 90, 32 75, 64 75"/>
<path class="hg-wire--danger" d="M0 121 C16 121, 18 128, 32 128"/>
<path class="hg-wire--blocked" d="M38 128 H64"/>
<path class="hg-wire" d="M0 151 C32 151, 32 181, 64 181"/>
<path class="hg-march hg-march-ok" d="M0 59 C32 59, 32 22, 64 22"/>
<path class="hg-march hg-march-info hg-d1" d="M0 90 C32 90, 32 75, 64 75"/>
<path class="hg-march hg-march-danger hg-d2" d="M0 121 C16 121, 18 128, 32 128"/>
<path class="hg-march hg-march-ok hg-d2" d="M0 151 C32 151, 32 181, 64 181"/>
<line class="hg-deny-bar" x1="32" y1="116" x2="32" y2="140"/>
<circle class="hg-deny-dot" cx="32" cy="128" r="4"/>
</svg>"#
}

/// SC-03 How-It-Works depth-split isometric step artwork (`240×176`, zero `<text>`).
pub fn render_hw_step_svg(step: usize) -> String {
    let body = match step {
        1 => {
            let base = iso_pad(120, 44, 0, 0, 0, 56, 56, "hw-base-pad");
            let src = iso_box(
                120,
                44,
                4,
                20,
                2,
                16,
                16,
                16,
                "iso-accent-top",
                "iso-accent-left",
                "iso-accent-right",
            );
            let l1 = iso_box(
                120,
                44,
                36,
                4,
                2,
                16,
                16,
                12,
                "iso-top",
                "iso-left",
                "iso-right",
            );
            let l2 = iso_box(
                120,
                44,
                36,
                22,
                2,
                16,
                16,
                16,
                "iso-hi-top",
                "iso-left",
                "iso-right",
            );
            let l3 = iso_box(
                120,
                44,
                36,
                40,
                2,
                16,
                16,
                10,
                "iso-top",
                "iso-left",
                "iso-right",
            );
            let (sx, sy) = iso_pt(120, 44, 20, 28, 18);
            let (a1x, a1y) = iso_pt(120, 44, 36, 12, 14);
            let (a2x, a2y) = iso_pt(120, 44, 36, 30, 18);
            let (a3x, a3y) = iso_pt(120, 44, 36, 48, 12);
            format!(
                "{base}<g class=\"hw-lift hw-lift-1\">{src}</g>\
{}{}{}\
<g class=\"hw-lift hw-lift-1\">{l1}{l2}{l3}</g>",
                iso_arrow(sx, sy, a1x, a1y, "hw-wire", "hw-head"),
                iso_arrow(sx, sy, a2x, a2y, "hw-wire hw-wire-accent", "hw-head-accent"),
                iso_arrow(sx, sy, a3x, a3y, "hw-wire", "hw-head"),
            )
        }
        2 => {
            let outer = iso_pad(120, 48, 0, 0, 0, 56, 56, "hw-fence-pad");
            let mid = iso_pad(120, 48, 10, 10, 8, 36, 36, "hw-base-pad");
            let core = iso_box(
                120,
                48,
                18,
                18,
                12,
                20,
                20,
                22,
                "iso-hi-top",
                "iso-left",
                "iso-right",
            );
            let lock = iso_pad(120, 48, 24, 24, 35, 8, 8, "iso-core-pad");
            format!("{outer}{mid}<g class=\"hw-lift hw-lift-2\">{core}{lock}</g>")
        }
        3 => {
            let track = iso_pad(120, 52, 0, 0, 0, 56, 56, "hw-base-pad");
            let ok_tok = iso_box(
                120,
                52,
                38,
                10,
                4,
                12,
                12,
                12,
                "iso-ok-top",
                "iso-ok-left",
                "iso-ok-right",
            );
            let gate = iso_box(
                120,
                52,
                26,
                2,
                2,
                6,
                52,
                34,
                "iso-accent-top",
                "iso-accent-left",
                "iso-accent-right",
            );
            let deny_tok = iso_box(
                120,
                52,
                8,
                32,
                4,
                12,
                12,
                12,
                "iso-danger-top",
                "iso-danger-left",
                "iso-danger-right",
            );
            format!("{track}{ok_tok}<g class=\"hw-lift hw-lift-3\">{gate}</g>{deny_tok}")
        }
        _ => {
            let base = iso_pad(120, 58, 0, 0, 0, 56, 56, "hw-base-pad");
            let c0 = iso_box(
                120,
                58,
                6,
                20,
                2,
                12,
                16,
                16,
                "iso-top",
                "iso-left",
                "iso-right",
            );
            let c1 = iso_box(
                120,
                58,
                22,
                20,
                2,
                12,
                16,
                22,
                "iso-ok-top",
                "iso-ok-left",
                "iso-ok-right",
            );
            let c2 = iso_box(
                120,
                58,
                38,
                20,
                2,
                12,
                16,
                28,
                "iso-hi-top",
                "iso-left",
                "iso-right",
            );
            let (p2x, p2y) = iso_pt(120, 58, 44, 28, 34);
            let (p1x, p1y) = iso_pt(120, 58, 28, 28, 28);
            let arc = format!(
                "<path class=\"hw-undo-arc\" d=\"M{p2x} {p2y} C{p2x} 16, {p1x} 16, {p1x} {p1y}\"/>\
<polygon class=\"hw-head-info\" points=\"{p1x},{} {},{} {},{}\"/>",
                p1y + 4,
                p1x - 4,
                p1y - 4,
                p1x + 4,
                p1y - 4,
            );
            format!("{base}{c0}<g class=\"hw-lift hw-lift-4\">{c1}</g>{c2}{arc}")
        }
    };
    format!(
        "<svg class=\"hw-svg\" viewBox=\"0 0 240 176\" width=\"240\" height=\"176\" aria-hidden=\"true\">{body}</svg>"
    )
}

/// SC-05 Architecture low-opacity isometric watermark (`120×96`, zero `<text>`).
pub fn render_arch_watermark_svg(kind: usize) -> String {
    let body = match kind {
        0 => iso_box(
            60, 28, 12, 12, 0, 32, 32, 12, "wm-top", "wm-left", "wm-right",
        ),
        1 => {
            let a = iso_box(
                60, 28, 6, 12, 0, 20, 28, 14, "wm-top", "wm-left", "wm-right",
            );
            let b = iso_box(
                60, 28, 30, 12, 0, 20, 28, 14, "wm-top", "wm-left", "wm-right",
            );
            format!("{a}{b}")
        }
        2 => iso_box(
            60, 30, 18, 18, 0, 20, 20, 26, "wm-top", "wm-left", "wm-right",
        ),
        _ => {
            let p1 = iso_pad(60, 26, 6, 6, 0, 44, 44, "wm-top");
            let p2 = iso_pad(60, 26, 14, 14, 16, 28, 28, "wm-top");
            format!("{p1}{p2}")
        }
    };
    format!(
        "<svg class=\"arch-wm\" viewBox=\"0 0 120 96\" width=\"120\" height=\"96\" aria-hidden=\"true\">{body}</svg>"
    )
}

/// SC-05 Architecture desktop dual-lane SVG bus (`76×320`, zero `<text>`).
/// Left lane `x=22` is the runtime stack spine; right lane `x=54` is the assurance trunk.
pub fn render_arch_bus_svg(row: usize) -> &'static str {
    match row {
        1 => {
            r#"<svg class="arch-bus" viewBox="0 0 76 320" width="76" height="160" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
<path class="arch-wire" d="M0 160 H22"/>
<path class="arch-wire" d="M22 160 V320"/>
<path class="arch-wire" d="M22 160 H54"/>
<path class="arch-wire" d="M54 160 H76"/>
<path class="arch-wire" d="M54 160 V320"/>
<path class="arch-m arch-sp-r1" d="M0 160 H22 V320"/>
<path class="arch-m arch-r1-ver" d="M22 160 H76"/>
<path class="arch-m arch-r1-tr" d="M54 160 V320"/>
<circle class="arch-pin arch-pin-sp" cx="22" cy="160" r="3"/>
<circle class="arch-pin arch-pin-tr" cx="54" cy="160" r="3"/>
</svg>"#
        }
        2 => {
            r#"<svg class="arch-bus" viewBox="0 0 76 320" width="76" height="160" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
<path class="arch-wire" d="M22 0 V160"/>
<path class="arch-wire" d="M0 160 H22"/>
<path class="arch-wire" d="M22 160 V320"/>
<path class="arch-wire" d="M22 160 H54"/>
<path class="arch-wire" d="M54 160 H76"/>
<path class="arch-wire" d="M54 0 V160"/>
<path class="arch-wire" d="M54 160 V320"/>
<path class="arch-m arch-sp-r2u" d="M22 0 V160"/>
<path class="arch-m arch-sp-r2tap" d="M0 160 H22"/>
<path class="arch-m arch-sp-r2d" d="M22 160 V320"/>
<path class="arch-m arch-r2-br" d="M22 160 H54"/>
<path class="arch-m arch-r2-cmp" d="M54 160 H76"/>
<path class="arch-m arch-r2-tru" d="M54 0 V160"/>
<path class="arch-m arch-r2-trd" d="M54 160 V320"/>
<g class="arch-stop"><line class="hg-deny-bar" x1="12" y1="174" x2="32" y2="174"/><circle class="hg-deny-dot" cx="22" cy="174" r="3.5"/></g>
<circle class="arch-pin arch-pin-p3" cx="22" cy="160" r="3"/>
<circle class="arch-pin arch-pin-tr" cx="54" cy="160" r="3"/>
</svg>"#
        }
        3 => {
            r#"<svg class="arch-bus" viewBox="0 0 76 320" width="76" height="160" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
<path class="arch-wire" d="M22 0 V320"/>
<path class="arch-wire" d="M0 160 H22"/>
<path class="arch-wire" d="M22 160 H54"/>
<path class="arch-wire" d="M54 0 V160"/>
<path class="arch-wire" d="M54 160 H76"/>
<path class="arch-m arch-sp-r3" d="M22 0 V320"/>
<path class="arch-m arch-sp-r3tap" d="M0 160 H22"/>
<path class="arch-m arch-r3-tru" d="M54 0 V160"/>
<path class="arch-m arch-r3-br" d="M22 160 H54"/>
<path class="arch-m arch-r3-aud" d="M54 160 H76"/>
<circle class="arch-pin arch-pin-p2" cx="22" cy="160" r="3"/>
<circle class="arch-pin arch-pin-aud" cx="54" cy="160" r="3"/>
</svg>"#
        }
        _ => {
            r#"<svg class="arch-bus" viewBox="0 0 76 320" width="76" height="160" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
<path class="arch-wire" d="M22 0 V160 H0"/>
<path class="arch-m arch-sp-r4" d="M22 0 V160 H0"/>
<line class="arch-seal" x1="64" y1="146" x2="64" y2="174"/>
<line class="arch-seal" x1="68" y1="150" x2="68" y2="170"/>
<circle class="arch-pin arch-pin-p1" cx="22" cy="160" r="3"/>
</svg>"#
        }
    }
}

/// SC-05 Architecture compact mobile connector (`120×14`, zero `<text>`).
pub fn render_arch_mobile_bus_svg(row: usize) -> &'static str {
    match row {
        1 => {
            r#"<svg class="arch-m-bus" viewBox="0 0 120 14" width="120" height="14" aria-hidden="true"><path class="arch-wire" d="M8 7 H112"/><path class="arch-m arch-r1-ver" d="M8 7 H112"/></svg>"#
        }
        2 => {
            r#"<svg class="arch-m-bus" viewBox="0 0 120 14" width="120" height="14" aria-hidden="true"><path class="arch-wire" d="M8 7 H112"/><path class="arch-m arch-r2-cmp" d="M8 7 H112"/><g class="arch-stop"><line class="hg-deny-bar" x1="60" y1="2" x2="60" y2="12"/><circle class="hg-deny-dot" cx="60" cy="7" r="2.8"/></g></svg>"#
        }
        3 => {
            r#"<svg class="arch-m-bus" viewBox="0 0 120 14" width="120" height="14" aria-hidden="true"><path class="arch-wire" d="M8 7 H112"/><path class="arch-m arch-r3-aud" d="M8 7 H112"/></svg>"#
        }
        _ => {
            r#"<svg class="arch-m-bus" viewBox="0 0 120 14" width="120" height="14" aria-hidden="true"><line class="arch-seal" x1="56" y1="2" x2="56" y2="12"/><line class="arch-seal" x1="64" y1="2" x2="64" y2="12"/></svg>"#
        }
    }
}

/// SC-04 Compare 5-station flow schematic (`1000×48`, zero `<text>`).
pub fn render_compare_flow_svg(with_sharbh: bool) -> &'static str {
    if with_sharbh {
        r#"<svg class="cmp-flow" viewBox="0 0 1000 48" width="1000" height="48" preserveAspectRatio="xMidYMid meet" aria-hidden="true">
<path class="cmp-rail" vector-effect="non-scaling-stroke" d="M24 6 H976"/>
<path class="cmp-rail" vector-effect="non-scaling-stroke" d="M24 42 H976"/>
<path class="cmp-gate" vector-effect="non-scaling-stroke" d="M94 14 V34"/>
<path class="cmp-gate" vector-effect="non-scaling-stroke" d="M297 14 V34"/>
<path class="cmp-gate" vector-effect="non-scaling-stroke" d="M500 14 V34"/>
<path class="cmp-gate" vector-effect="non-scaling-stroke" d="M703 14 V34"/>
<path class="cmp-gate" vector-effect="non-scaling-stroke" d="M906 14 V34"/>
<path class="cmp-wire" vector-effect="non-scaling-stroke" d="M94 24 H906"/>
<path class="cmp-bus-ok" vector-effect="non-scaling-stroke" d="M94 24 H906"/>
<path class="cmp-stop" vector-effect="non-scaling-stroke" d="M500 24 V39"/>
<path class="cmp-stop" vector-effect="non-scaling-stroke" d="M490 39 H510"/>
<path class="cmp-undo" vector-effect="non-scaling-stroke" d="M703 24 V12 H906 V24"/>
<circle class="hg-node" cx="94" cy="24" r="3.5"/>
<circle class="hg-node" cx="297" cy="24" r="3.5"/>
<circle class="hg-node" cx="500" cy="24" r="3.5"/>
<circle class="hg-node" cx="703" cy="24" r="3.5"/>
<circle class="hg-node" cx="906" cy="24" r="3.5"/>
</svg>"#
    } else {
        r#"<svg class="cmp-flow" viewBox="0 0 1000 48" width="1000" height="48" preserveAspectRatio="xMidYMid meet" aria-hidden="true">
<path class="cmp-wire-leak" vector-effect="non-scaling-stroke" d="M94 24 H906"/>
<path class="cmp-wire-leak" vector-effect="non-scaling-stroke" d="M297 24 V0"/>
<path class="cmp-wire-leak" vector-effect="non-scaling-stroke" d="M500 24 V48"/>
<path class="cmp-wire-leak" vector-effect="non-scaling-stroke" d="M703 24 V0"/>
<path class="cmp-wire-leak" vector-effect="non-scaling-stroke" d="M906 24 V48"/>
<path class="cmp-bus-leak" vector-effect="non-scaling-stroke" d="M94 24 H906"/>
<path class="cmp-bus-leak" vector-effect="non-scaling-stroke" d="M297 24 V0"/>
<path class="cmp-bus-leak" vector-effect="non-scaling-stroke" d="M500 24 V48"/>
<path class="cmp-bus-leak" vector-effect="non-scaling-stroke" d="M703 24 V0"/>
<path class="cmp-bus-leak" vector-effect="non-scaling-stroke" d="M906 24 V48"/>
<circle class="hg-node hg-node--danger" cx="94" cy="24" r="4"/>
<circle class="hg-node hg-node--danger" cx="297" cy="24" r="4"/>
<circle class="hg-node hg-node--danger" cx="500" cy="24" r="4"/>
<circle class="hg-node hg-node--danger" cx="703" cy="24" r="4"/>
<circle class="hg-node hg-node--danger" cx="906" cy="24" r="4"/>
</svg>"#
    }
}

/// SC-06 Budgets in-flow static 11-strand Cobalt + Rust wave (`1280×96`, zero `<text>`).
pub fn render_budgets_wave_svg() -> String {
    let mut paths = String::new();
    for i in 0..11 {
        let y = 16 + i * 7;
        let amp = 14 + (i % 4) * 4;
        let cls = if i == 4 || i == 7 {
            "silk-strand silk-strand--rust"
        } else {
            "silk-strand silk-strand--cobalt"
        };
        paths.push_str(&format!(
            "<path class=\"{cls}\" d=\"M0 {y} C320 {}, 640 {}, 960 {}, 1280 {y}\"/>",
            y - amp,
            y + amp,
            y - amp / 2
        ));
    }
    format!(
        "<svg class=\"silk silk--wave\" viewBox=\"0 0 1280 96\" width=\"1280\" height=\"96\" preserveAspectRatio=\"none\" aria-hidden=\"true\">{paths}</svg>"
    )
}

/// SC-07 Audit card single-path ribbon header (`400×112`, zero `<text>`).
pub fn render_audit_card_silk_svg(variant: &str) -> String {
    let path = match variant {
        "info" => "M0 78 C110 20, 260 98, 400 34",
        "ok" => "M0 64 C130 98, 270 16, 400 58",
        _ => "M0 84 C120 34, 240 28, 400 72",
    };
    let cls = match variant {
        "info" => "silk-ribbon silk-ribbon--info",
        "ok" => "silk-ribbon silk-ribbon--ok",
        _ => "silk-ribbon silk-ribbon--accent",
    };
    format!(
        "<svg class=\"silk silk--card\" viewBox=\"0 0 400 112\" width=\"400\" height=\"112\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path class=\"{cls}\" d=\"{path}\"/></svg>"
    )
}

/// SC-10 Trinity repository seam bridge (`48×48`, zero `<text>`).
/// Left seam (`true`) is an optional trait adapter; right seam (`false`) is a static neutral air-gap.
pub fn render_trinity_seam_svg(optional_adapter: bool) -> &'static str {
    if optional_adapter {
        r#"<svg class="trin-seam-svg" viewBox="0 0 48 48" width="48" height="48" aria-hidden="true">
<path class="trin-wire" d="M4 24 H34"/>
<path class="trin-march" d="M4 24 H34"/>
<path class="trin-wall" d="M34 12 H40 V36 H34"/>
<circle class="hg-node" cx="34" cy="24" r="3"/>
</svg>"#
    } else {
        r#"<svg class="trin-seam-svg" viewBox="0 0 48 48" width="48" height="48" aria-hidden="true">
<line class="trin-wall" x1="18" y1="10" x2="18" y2="38"/>
<line class="trin-wall" x1="30" y1="10" x2="30" y2="38"/>
</svg>"#
    }
}

/// SC-10 Trinity shared-baseline isometric solids (`120×84`, zero `<text>`).
pub fn render_trinity_solid_svg(pillar: usize) -> String {
    let pad = iso_pad(60, 32, 0, 0, 0, 44, 44, "trin-pad");
    let solid = match pillar {
        0 => {
            let b = iso_box(
                60,
                32,
                6,
                6,
                2,
                32,
                32,
                8,
                "iso-info-top",
                "iso-info-left",
                "iso-info-right",
            );
            let w1 = iso_box(
                60,
                32,
                8,
                8,
                12,
                16,
                24,
                6,
                "iso-hi-top",
                "iso-left",
                "iso-right",
            );
            let w2 = iso_box(
                60,
                32,
                26,
                12,
                12,
                12,
                18,
                10,
                "iso-info-top",
                "iso-info-left",
                "iso-info-right",
            );
            format!("{b}<g class=\"trin-lift\">{w1}{w2}</g>")
        }
        1 => {
            let base = iso_box(
                60,
                32,
                6,
                6,
                2,
                32,
                32,
                18,
                "iso-hi-top",
                "iso-left",
                "iso-right",
            );
            let cap = iso_pad(60, 32, 16, 16, 21, 12, 12, "iso-core-pad trin-glow");
            format!("{base}{cap}")
        }
        _ => {
            let a = iso_box(
                60,
                32,
                6,
                6,
                2,
                14,
                14,
                22,
                "iso-ok-top",
                "iso-ok-left",
                "iso-ok-right",
            );
            let b = iso_box(
                60,
                32,
                24,
                6,
                2,
                14,
                14,
                14,
                "iso-top",
                "iso-left",
                "iso-right",
            );
            let c = iso_box(
                60,
                32,
                14,
                24,
                2,
                16,
                14,
                10,
                "iso-accent-top",
                "iso-accent-left",
                "iso-accent-right",
            );
            format!("{a}{b}{c}")
        }
    };
    format!(
        "<svg class=\"trin-svg\" viewBox=\"0 0 120 84\" width=\"120\" height=\"84\" aria-hidden=\"true\">{pad}{solid}</svg>"
    )
}

/// Reactive inline SVG commit DAG for CAS Time-Travel `/undo` Console.
pub fn render_cas_dag_svg() -> &'static str {
    r#"<svg class="dag-svg" viewBox="0 0 640 130" width="640" height="130" role="img" aria-label="CAS HolisticCheckpoint DAG timeline">
  <line class="dag-edge" x1="70" y1="54" x2="190" y2="54" stroke-width="2.5"/>
  <line class="dag-edge" x1="190" y1="54" x2="320" y2="54" stroke-width="2.5"/>
  <line class="dag-edge dag-edge-undo" x1="320" y1="54" x2="450" y2="54" stroke-width="2.5"/>
  <path class="dag-edge dag-edge-branch" d="M190 54 C240 54, 250 102, 320 102 L560 102" fill="none" stroke-width="2.2"/>
  <g class="dag-node dag-c0"><circle cx="70" cy="54" r="15"/><text x="70" y="59" text-anchor="middle">C0</text><text x="70" y="84" text-anchor="middle" class="topo-sub">Human</text></g>
  <g class="dag-node dag-c1"><circle cx="190" cy="54" r="15"/><text x="190" y="59" text-anchor="middle">C1</text><text x="190" y="84" text-anchor="middle" class="topo-sub">Clean</text></g>
  <g class="dag-node dag-c2"><circle cx="320" cy="54" r="15"/><text x="320" y="59" text-anchor="middle">C2</text><text x="320" y="84" text-anchor="middle" class="topo-sub">Rogue</text></g>
  <g class="dag-node dag-c3"><circle cx="450" cy="54" r="15"/><text x="450" y="59" text-anchor="middle">C3</text><text x="450" y="84" text-anchor="middle" class="topo-sub">/undo</text></g>
  <g class="dag-node dag-b1"><circle cx="560" cy="102" r="15"/><text x="560" y="107" text-anchor="middle">B1</text><text x="560" y="126" text-anchor="middle" class="topo-sub">Branch</text></g>
</svg>"#
}

#[cfg(test)]
mod tests {
    use super::{
        iso_pt, render_arch_bus_svg, render_arch_mobile_bus_svg, render_arch_watermark_svg,
        render_audit_card_silk_svg, render_budgets_wave_svg, render_compare_flow_svg,
        render_hero_gutter_left_svg, render_hero_gutter_right_svg, render_hero_stack_svg,
        render_hw_step_svg, render_ipc_topology_svg, render_trinity_seam_svg,
        render_trinity_solid_svg,
    };

    #[test]
    fn v4_homepage_svgs_are_text_free_and_csp_clean() {
        let hero_stack = render_hero_stack_svg();
        let hw1 = render_hw_step_svg(1);
        let hw2 = render_hw_step_svg(2);
        let hw3 = render_hw_step_svg(3);
        let hw4 = render_hw_step_svg(4);
        let wm0 = render_arch_watermark_svg(0);
        let wm1 = render_arch_watermark_svg(1);
        let wm2 = render_arch_watermark_svg(2);
        let wm3 = render_arch_watermark_svg(3);
        let wave = render_budgets_wave_svg();
        let silk_a = render_audit_card_silk_svg("accent");
        let silk_i = render_audit_card_silk_svg("info");
        let silk_o = render_audit_card_silk_svg("ok");
        let tr0 = render_trinity_solid_svg(0);
        let tr1 = render_trinity_solid_svg(1);
        let tr2 = render_trinity_solid_svg(2);

        for (name, svg) in [
            ("hero_stack", hero_stack.as_str()),
            ("hero_gutter_l", render_hero_gutter_left_svg()),
            ("hero_gutter_r", render_hero_gutter_right_svg()),
            ("hw1", hw1.as_str()),
            ("hw2", hw2.as_str()),
            ("hw3", hw3.as_str()),
            ("hw4", hw4.as_str()),
            ("wm0", wm0.as_str()),
            ("wm1", wm1.as_str()),
            ("wm2", wm2.as_str()),
            ("wm3", wm3.as_str()),
            ("wave", wave.as_str()),
            ("silk_a", silk_a.as_str()),
            ("silk_i", silk_i.as_str()),
            ("silk_o", silk_o.as_str()),
            ("tr0", tr0.as_str()),
            ("tr1", tr1.as_str()),
            ("tr2", tr2.as_str()),
            ("arch_bus_1", render_arch_bus_svg(1)),
            ("arch_bus_2", render_arch_bus_svg(2)),
            ("arch_bus_3", render_arch_bus_svg(3)),
            ("arch_bus_4", render_arch_bus_svg(4)),
            ("arch_mbus_1", render_arch_mobile_bus_svg(1)),
            ("arch_mbus_2", render_arch_mobile_bus_svg(2)),
            ("arch_mbus_3", render_arch_mobile_bus_svg(3)),
            ("arch_mbus_4", render_arch_mobile_bus_svg(4)),
            ("cmp_with", render_compare_flow_svg(true)),
            ("cmp_without", render_compare_flow_svg(false)),
            ("trin_seam_opt", render_trinity_seam_svg(true)),
            ("trin_seam_gap", render_trinity_seam_svg(false)),
        ] {
            assert!(!svg.contains("<text"), "{name} must be text-free");
            assert!(!svg.contains("<defs"), "{name} defs");
            assert!(!svg.contains("<pattern"), "{name} pattern");
            assert!(!svg.contains("<marker"), "{name} marker");
            assert!(!svg.contains("style="), "{name} style");
            assert!(!svg.contains("id="), "{name} id");
            assert!(!svg.contains('#'), "{name} raw hex");
        }
        assert_eq!(iso_pt(100, 50, 10, 10, 0), (100, 60));
        assert_eq!(iso_pt(100, 50, 20, 0, 10), (120, 50));
    }

    #[test]
    fn ipc_topology_text_fits_inside_node_rects() {
        let svg = render_ipc_topology_svg();
        for line in svg.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with("<g class=\"topo-node") {
                continue;
            }
            let Some(w_start) = trimmed.find("width=\"") else {
                continue;
            };
            let rest = &trimmed[w_start + 7..];
            let Some(w_end) = rest.find('"') else {
                continue;
            };
            let rect_w: f64 = rest[..w_end].parse().unwrap_or(0.0);
            let mut scan = trimmed;
            while let Some(t_pos) = scan.find("<text ") {
                scan = &scan[t_pos..];
                let Some(gt) = scan.find('>') else { break };
                let Some(close) = scan.find("</text>") else {
                    break;
                };
                let label = &scan[gt + 1..close];
                let char_px = if scan[..gt].contains("topo-core-title") {
                    11.5
                } else if scan[..gt].contains("topo-title") {
                    7.4
                } else {
                    6.4
                };
                let est = label.chars().count() as f64 * char_px + 20.0;
                assert!(
                    est <= rect_w,
                    "SVG text '{label}' est width {est:.1}px exceeds rect width {rect_w:.1}px"
                );
                scan = &scan[close + 7..];
            }
        }
    }
}
