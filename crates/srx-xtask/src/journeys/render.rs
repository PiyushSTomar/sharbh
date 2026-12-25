//! Deterministic pure-`std` emitters for `contracts.json`, 6 surface SVG atlases,
//! `journeys/diagrams.md` (`flowchart LR`), and `journeys/README.md` summary block.

use super::schema::{JourneyFlow, JourneysRepo, Maturity, SURFACES, ScreenFile, ScreenSpec};
use super::yaml::{json_escape_str, read_regular_utf8_capped};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;

pub const MAX_SVG_BYTES: usize = 64 * 1024;
const SUMMARY_START: &str = "<!-- srx:journeys:start:summary -->";
const SUMMARY_END: &str = "<!-- srx:journeys:end:summary -->";
const DIAGRAMS_START: &str = "<!-- srx:journeys:start:diagrams -->";
const DIAGRAMS_END: &str = "<!-- srx:journeys:end:diagrams -->";

#[derive(Debug, Clone)]
pub struct Palette {
    pub bg: String,
    pub panel: String,
    pub elevated: String,
    pub border: String,
    pub fg: String,
    pub muted: String,
    pub accent: String,
    pub warn: String,
    pub ok: String,
    pub danger: String,
}

impl Palette {
    pub fn from_brand_tokens(repo_root: &Path) -> Result<Self, String> {
        let path = repo_root.join("brand/tokens.toml");
        let text = read_regular_utf8_capped(&path, 512 * 1024)?;
        let mut hex = BTreeMap::new();
        let mut in_anchors_hex = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.starts_with('[') {
                in_anchors_hex = line == "[anchors.hex]";
                continue;
            }
            if !in_anchors_hex || line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let val = v.trim().trim_matches('"').to_owned();
                hex.insert(k.trim().to_owned(), val);
            }
        }
        let get = |key: &str| -> Result<String, String> {
            hex.get(key)
                .cloned()
                .ok_or_else(|| format!("Missing '{key}' under [anchors.hex] in brand/tokens.toml."))
        };
        Ok(Self {
            bg: get("deep-void-dark")?,
            panel: get("obsidian-slate-dark")?,
            elevated: get("elevated-slate")?,
            border: get("iron-border")?,
            fg: get("silver-crescent-dark")?,
            muted: get("muted-ash-dark")?,
            accent: get("storm-cobalt-dark")?,
            warn: get("molten-amber-dark")?,
            ok: get("emerald-seal-dark")?,
            danger: get("crimson-fury-dark")?,
        })
    }
}

pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

fn mermaid_label(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push('\''),
            '<' => out.push_str("lt "),
            '>' => out.push_str("gt "),
            '\n' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out.trim().to_owned()
}

pub fn render_contracts_json(repo: &JourneysRepo) -> String {
    let mut out = String::from("{\n  \"schema_version\": 1,\n  \"surfaces\": {\n");
    for (si, (sname, sf)) in repo.screen_files.iter().enumerate() {
        let _ = writeln!(out, "    \"{}\": {{", sname);
        let _ = writeln!(
            out,
            "      \"canvas_width\": {},\n      \"canvas_height\": {},\n      \"screens\": [",
            sf.canvas_width, sf.canvas_height
        );
        for (sci, sc) in sf.screens.iter().enumerate() {
            out.push_str("        {\n");
            out.push_str("          \"id\": ");
            json_escape_str(&sc.id, &mut out);
            out.push_str(",\n          \"title\": ");
            json_escape_str(&sc.title, &mut out);
            out.push_str(",\n          \"mode\": ");
            json_escape_str(&sc.mode, &mut out);
            out.push_str(",\n          \"viewport_note\": ");
            json_escape_str(&sc.viewport_note, &mut out);
            out.push_str(",\n          \"slots\": [\n");
            for (sli, sl) in sc.slots.iter().enumerate() {
                out.push_str("            { \"id\": ");
                json_escape_str(&sl.id, &mut out);
                out.push_str(", \"label\": ");
                json_escape_str(&sl.label, &mut out);
                out.push_str(", \"role\": ");
                json_escape_str(&sl.role, &mut out);
                out.push_str(", \"parent\": ");
                match &sl.parent {
                    Some(p) => json_escape_str(p, &mut out),
                    None => out.push_str("null"),
                }
                let _ = write!(
                    out,
                    ", \"rect\": {{ \"x\": {}, \"y\": {}, \"w\": {}, \"h\": {} }}, \"z_layer\": {}, \"anchor\": ",
                    sl.rect.x, sl.rect.y, sl.rect.w, sl.rect.h, sl.z_layer
                );
                json_escape_str(&sl.anchor, &mut out);
                out.push_str(" }");
                if sli + 1 < sc.slots.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("          ]\n        }");
            if sci + 1 < sf.screens.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      ]\n    }");
        if si + 1 < repo.screen_files.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  },\n  \"journeys\": [\n");
    for (ji, flow) in repo.flows.values().enumerate() {
        out.push_str("    {\n      \"id\": ");
        json_escape_str(&flow.id, &mut out);
        out.push_str(",\n      \"slug\": ");
        json_escape_str(&flow.slug, &mut out);
        out.push_str(",\n      \"title\": ");
        json_escape_str(&flow.title, &mut out);
        out.push_str(",\n      \"initial_state\": ");
        json_escape_str(&flow.initial_state, &mut out);
        out.push_str(",\n      \"states\": [\n");
        for (idx, st) in flow.states.iter().enumerate() {
            out.push_str("        { \"id\": ");
            json_escape_str(&st.id, &mut out);
            out.push_str(", \"label\": ");
            json_escape_str(&st.label, &mut out);
            out.push_str(", \"kind\": ");
            json_escape_str(st.kind.as_str(), &mut out);
            out.push_str(" }");
            if idx + 1 < flow.states.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      ],\n      \"transitions\": [\n");
        for (idx, tr) in flow.transitions.iter().enumerate() {
            out.push_str("        { \"id\": ");
            json_escape_str(&tr.id, &mut out);
            out.push_str(", \"from\": ");
            json_escape_str(&tr.from, &mut out);
            out.push_str(", \"to\": ");
            json_escape_str(&tr.to, &mut out);
            out.push_str(", \"event\": ");
            json_escape_str(&tr.event, &mut out);
            let _ = write!(out, ", \"mutating\": {} }}", tr.mutating);
            if idx + 1 < flow.transitions.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      ],\n      \"forbidden_transitions\": [\n");
        for (idx, ft) in flow.forbidden_transitions.iter().enumerate() {
            out.push_str("        { \"id\": ");
            json_escape_str(&ft.id, &mut out);
            out.push_str(", \"from\": ");
            json_escape_str(&ft.from, &mut out);
            out.push_str(", \"event\": ");
            json_escape_str(&ft.event, &mut out);
            out.push_str(", \"expected_outcome\": ");
            json_escape_str(&ft.expected_outcome, &mut out);
            out.push_str(", \"invariant_id\": ");
            json_escape_str(&ft.invariant_id, &mut out);
            out.push_str(", \"surfaces\": [");
            for (si, s) in ft.surfaces.iter().enumerate() {
                if si > 0 {
                    out.push_str(", ");
                }
                json_escape_str(s, &mut out);
            }
            out.push_str("] }");
            if idx + 1 < flow.forbidden_transitions.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      ],\n      \"surfaces\": {\n");
        for (si, (sname, b)) in flow.surfaces.iter().enumerate() {
            out.push_str("        ");
            json_escape_str(sname, &mut out);
            out.push_str(": { \"projection\": ");
            json_escape_str(b.projection.as_str(), &mut out);
            out.push_str(", \"verification_tier\": ");
            json_escape_str(b.verification_tier.as_str(), &mut out);
            out.push_str(", \"maturity\": ");
            json_escape_str(b.maturity.as_str(), &mut out);
            out.push_str(", \"screens\": [");
            for (ci, sc_id) in b.screens.iter().enumerate() {
                if ci > 0 {
                    out.push_str(", ");
                }
                json_escape_str(sc_id, &mut out);
            }
            out.push_str("], \"receipt_id\": ");
            match &b.test_ref {
                Some(tr) => json_escape_str(&tr.receipt_id, &mut out),
                None => out.push_str("null"),
            }
            out.push_str(" }");
            if si + 1 < flow.surfaces.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("      }\n    }");
        if ji + 1 < repo.flows.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]\n}\n");
    out
}

pub fn render_surface_svg(
    sf: &ScreenFile,
    pal: &Palette,
    wired_screens: &BTreeMap<String, bool>,
) -> Result<String, String> {
    let cols = 2i64;
    let card_w = 560i64;
    let card_h = 340i64;
    let header_h = 72i64;
    let pad = 24i64;
    let rows = ((sf.screens.len() as i64) + cols - 1) / cols;
    let total_w = pad + cols * (card_w + pad);
    let total_h = header_h + pad + rows * (card_h + pad);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total_w} {total_h}\" width=\"{total_w}\" height=\"{total_h}\" role=\"img\" aria-label=\"Sharbh {} wireframe atlas\">",
        xml_escape(&sf.surface)
    );
    let _ = writeln!(
        out,
        "  <rect x=\"0\" y=\"0\" width=\"{total_w}\" height=\"{total_h}\" fill=\"{}\"/>",
        pal.bg
    );
    let _ = writeln!(
        out,
        "  <text x=\"{pad}\" y=\"36\" fill=\"{}\" font-family=\"monospace\" font-size=\"20\" font-weight=\"700\">Sharbh {} Wireframes</text>",
        pal.fg,
        xml_escape(&sf.surface.to_ascii_uppercase())
    );
    let _ = writeln!(
        out,
        "  <text x=\"{pad}\" y=\"56\" fill=\"{}\" font-family=\"monospace\" font-size=\"12\">Generated by cargo xtask journeys sync | Canvas {}x{} | Integer 4px grid</text>",
        pal.muted, sf.canvas_width, sf.canvas_height
    );

    for (idx, sc) in sf.screens.iter().enumerate() {
        let col = (idx as i64) % cols;
        let row = (idx as i64) / cols;
        let ox = pad + col * (card_w + pad);
        let oy = header_h + pad + row * (card_h + pad);
        let is_wired = wired_screens.get(&sc.id).copied().unwrap_or(false);
        render_screen_card(&mut out, sf, sc, ox, oy, card_w, card_h, is_wired, pal);
    }

    out.push_str("</svg>\n");
    if out.len() > MAX_SVG_BYTES {
        return Err(format!(
            "Generated SVG for '{}' exceeds {MAX_SVG_BYTES} bytes ({} bytes).",
            sf.surface,
            out.len()
        ));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn render_screen_card(
    out: &mut String,
    sf: &ScreenFile,
    sc: &ScreenSpec,
    ox: i64,
    oy: i64,
    card_w: i64,
    card_h: i64,
    is_wired: bool,
    pal: &Palette,
) {
    let badge_color = if is_wired { &pal.ok } else { &pal.warn };
    let badge_label = if is_wired { "WIRED" } else { "PLANNED" };
    let _ = writeln!(
        out,
        "  <rect x=\"{ox}\" y=\"{oy}\" width=\"{card_w}\" height=\"{card_h}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        pal.panel, pal.border
    );
    let _ = writeln!(
        out,
        "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"monospace\" font-size=\"13\" font-weight=\"700\">{} ({})</text>",
        ox + 12,
        oy + 22,
        pal.fg,
        xml_escape(&sc.title),
        xml_escape(&sc.id)
    );
    let _ = writeln!(
        out,
        "  <rect x=\"{}\" y=\"{}\" width=\"68\" height=\"18\" rx=\"4\" fill=\"{badge_color}\"/>",
        ox + card_w - 80,
        oy + 10
    );
    let _ = writeln!(
        out,
        "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"monospace\" font-size=\"10\" font-weight=\"700\" text-anchor=\"middle\">{badge_label}</text>",
        ox + card_w - 46,
        oy + 23,
        pal.bg
    );
    let _ = writeln!(
        out,
        "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"monospace\" font-size=\"10\">{} | {}</text>",
        ox + 12,
        oy + 38,
        pal.muted,
        xml_escape(&sc.mode),
        xml_escape(&sc.viewport_note)
    );

    let area_x = ox + 12;
    let area_y = oy + 48;
    let area_w = card_w - 24;
    let area_h = card_h - 60;
    let _ = writeln!(
        out,
        "  <rect x=\"{area_x}\" y=\"{area_y}\" width=\"{area_w}\" height=\"{area_h}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        pal.bg, pal.border
    );

    let mut slots = sc.slots.clone();
    slots.sort_by_key(|s| (s.z_layer, s.rect.y, s.rect.x));
    for sl in slots {
        let sx = area_x + (sl.rect.x * area_w) / sf.canvas_width;
        let sy = area_y + (sl.rect.y * area_h) / sf.canvas_height;
        let sw = ((sl.rect.w * area_w) / sf.canvas_width).max(20);
        let sh = ((sl.rect.h * area_h) / sf.canvas_height).max(16);
        let stroke = match sl.role.as_str() {
            "safety" => &pal.danger,
            "overlay" => &pal.warn,
            "primary" | "stage" => &pal.accent,
            "badge" | "status" => &pal.ok,
            _ => &pal.border,
        };
        let fill = if sl.z_layer > 0 {
            &pal.elevated
        } else {
            &pal.panel
        };
        let dash = if sl.role == "overscan" {
            " stroke-dasharray=\"4,4\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  <rect x=\"{sx}\" y=\"{sy}\" width=\"{sw}\" height=\"{sh}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"1\"{dash}/>"
        );
        if sw >= 60 && sh >= 20 {
            let label = xml_escape(&truncate_label(&sl.label, (sw / 7) as usize));
            let _ = writeln!(
                out,
                "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"monospace\" font-size=\"9\">{label}</text>",
                sx + 4,
                sy + 12,
                pal.fg
            );
            if sw >= 88 && sh >= 32 {
                let raw_anchor = if sl.z_layer > 0 {
                    format!("#{} z{}", sl.anchor, sl.z_layer)
                } else {
                    format!("#{}", sl.anchor)
                };
                let anchor_lbl = xml_escape(&truncate_label(&raw_anchor, (sw / 6) as usize));
                let _ = writeln!(
                    out,
                    "  <text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"monospace\" font-size=\"8\">{anchor_lbl}</text>",
                    sx + 4,
                    sy + 23,
                    pal.muted
                );
            }
        }
    }
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    let cap = max_chars.max(4);
    let count = s.chars().count();
    if count <= cap {
        s.to_owned()
    } else {
        let take = cap.saturating_sub(2);
        let mut out: String = s.chars().take(take).collect();
        out.push_str("..");
        out
    }
}

pub fn render_diagrams_block(repo: &JourneysRepo) -> String {
    let mut out = String::new();
    out.push_str(DIAGRAMS_START);
    out.push('\n');
    for flow in repo.flows.values() {
        let _ = writeln!(out, "## {}: {} (`{}`)\n", flow.id, flow.title, flow.slug);
        let _ = writeln!(out, "{}\n", flow.summary);
        out.push_str("```mermaid\nflowchart LR\n");
        for st in &flow.states {
            let nid = format!("{}_{}", flow.id, st.id);
            let lbl = mermaid_label(&format!("{} ({})", st.label, st.kind.as_str()));
            let _ = writeln!(out, "  {nid}[\"{lbl}\"]");
        }
        for tr in &flow.transitions {
            let from_id = format!("{}_{}", flow.id, tr.from);
            let to_id = format!("{}_{}", flow.id, tr.to);
            let lbl = mermaid_label(&tr.event);
            let _ = writeln!(out, "  {from_id} -->|\"{lbl}\"| {to_id}");
        }
        for ft in &flow.forbidden_transitions {
            let from_id = format!("{}_{}", flow.id, ft.from);
            let block_id = format!("{}_deny_{}", flow.id, ft.id);
            let blbl = mermaid_label(&format!(
                "DENY {}: {}",
                ft.invariant_id, ft.expected_outcome
            ));
            let elbl = mermaid_label(&format!("{} blocked", ft.event));
            let _ = writeln!(out, "  {block_id}[\"{blbl}\"]");
            let _ = writeln!(out, "  {from_id} -.->|\"{elbl}\"| {block_id}");
        }
        out.push_str("```\n\n");
    }
    out.push_str(DIAGRAMS_END);
    out.push('\n');
    out
}

pub fn render_summary_block(repo: &JourneysRepo) -> String {
    let mut wired_count = 0usize;
    let mut planned_count = 0usize;
    let mut denied_count = 0usize;
    for flow in repo.flows.values() {
        for b in flow.surfaces.values() {
            match b.maturity {
                Maturity::Wired => wired_count += 1,
                Maturity::Planned => planned_count += 1,
            }
            if b.projection == super::schema::Projection::PolicyDenied {
                denied_count += 1;
            }
        }
    }

    let journey_count = repo.flows.len();
    let total_cells = wired_count + planned_count;
    let mut out = String::new();
    out.push_str(SUMMARY_START);
    out.push('\n');
    let _ = writeln!(
        out,
        "* **Journeys:** `{journey_count}` | **Surface cells:** `{total_cells}` (`{wired_count}` wired, `{planned_count}` planned, `{denied_count}` policy-denied) | **Wireframe SVGs:** `6` atlases"
    );
    out.push('\n');
    out.push_str("| ID | Journey | Desktop | TUI | Web | Mobile | CLI | TV |\n");
    out.push_str("| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |\n");
    for flow in repo.flows.values() {
        let _ = write!(out, "| `{}` | {} |", flow.id, flow.title);
        for s in SURFACES {
            let cell = flow.surfaces.get(s).map_or("missing", |b| {
                if b.projection == super::schema::Projection::PolicyDenied
                    && b.maturity == Maturity::Wired
                {
                    "wired (deny)"
                } else if b.projection == super::schema::Projection::PolicyDenied {
                    "planned (deny)"
                } else {
                    b.maturity.as_str()
                }
            });
            let _ = write!(out, " `{cell}` |");
        }
        out.push('\n');
    }
    out.push('\n');
    out.push_str("### Generated Surface Wireframe Atlases\n\n");
    for s in SURFACES {
        let _ = writeln!(
            out,
            "* [{s}.svg](./generated/svg/{s}.svg) — canonical `{s}` screen wireframes"
        );
    }
    out.push_str(SUMMARY_END);
    out.push('\n');
    out
}

pub fn wired_screen_map(repo: &JourneysRepo, surface: &str) -> BTreeMap<String, bool> {
    let mut map = BTreeMap::new();
    for flow in repo.flows.values() {
        if let Some(b) = flow.surfaces.get(surface) {
            for sc_id in &b.screens {
                let entry = map.entry(sc_id.clone()).or_insert(false);
                if b.maturity == Maturity::Wired {
                    *entry = true;
                }
            }
        }
    }
    map
}

pub fn replace_marker_block(
    doc: &str,
    start: &str,
    end: &str,
    replacement: &str,
) -> Result<String, String> {
    let s_idx = doc
        .find(start)
        .ok_or_else(|| format!("Missing sync marker '{start}'."))?;
    let e_idx = doc
        .find(end)
        .ok_or_else(|| format!("Missing sync marker '{end}'."))?;
    if e_idx <= s_idx {
        return Err(format!("Marker '{end}' appears before '{start}'."));
    }
    let after_end = e_idx + end.len();
    let tail_start = if doc.as_bytes().get(after_end) == Some(&b'\n') {
        after_end + 1
    } else {
        after_end
    };
    let mut out = String::with_capacity(doc.len() + replacement.len());
    out.push_str(&doc[..s_idx]);
    out.push_str(replacement);
    out.push_str(&doc[tail_start..]);
    Ok(out)
}

pub fn expected_outputs(
    repo_root: &Path,
    repo: &JourneysRepo,
) -> Result<BTreeMap<String, String>, String> {
    let pal = Palette::from_brand_tokens(repo_root)?;
    let mut outputs = BTreeMap::new();
    outputs.insert(
        "journeys/generated/contracts.json".to_owned(),
        render_contracts_json(repo),
    );
    for s in SURFACES {
        let sf = repo
            .screen_files
            .get(s)
            .ok_or_else(|| format!("Missing screen file for surface '{s}'."))?;
        let wmap = wired_screen_map(repo, s);
        let svg = render_surface_svg(sf, &pal, &wmap)?;
        outputs.insert(format!("journeys/generated/svg/{s}.svg"), svg);
    }

    let readme_path = repo_root.join("journeys/README.md");
    let readme_cur = read_regular_utf8_capped(&readme_path, 512 * 1024)?;
    let readme_next = replace_marker_block(
        &readme_cur,
        SUMMARY_START,
        SUMMARY_END,
        &render_summary_block(repo),
    )?;
    outputs.insert("journeys/README.md".to_owned(), readme_next);

    let diag_path = repo_root.join("journeys/diagrams.md");
    let diag_cur = read_regular_utf8_capped(&diag_path, 512 * 1024)?;
    let diag_next = replace_marker_block(
        &diag_cur,
        DIAGRAMS_START,
        DIAGRAMS_END,
        &render_diagrams_block(repo),
    )?;
    outputs.insert("journeys/diagrams.md".to_owned(), diag_next);

    Ok(outputs)
}

pub fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| format!("Cannot create temp file {}: {e}", tmp.display()))?;
    f.write_all(content.as_bytes())
        .map_err(|e| format!("Cannot write {}: {e}", tmp.display()))?;
    f.sync_all()
        .map_err(|e| format!("Cannot sync {}: {e}", tmp.display()))?;
    drop(f);
    fs::rename(&tmp, path).map_err(|e| format!("Cannot replace {}: {e}", path.display()))?;
    Ok(())
}

#[allow(dead_code)]
fn _keep_flow_ref(_: &JourneyFlow) {}
