//! Passive one-way JSON/JSONC Sublime Text importers (`FF-176`).
//!
//! Imports `.sublime-keymap`, `.sublime-project`, and `.sublime-macro` strictly on explicit
//! user action. Rejects oversized/deep inputs, blocks `SafetyCapsuleLock` overrides, filters
//! sensitive/protected project folders through `srx-policy`, ignores `build_systems`, and
//! isolates unsupported commands inside [`ImportReport`].

use crate::overlay::{KeybindingRule, SafetyCapsuleLock};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use srx_editor::{DeclarativeMacro, EditorMacroOp, JsoncDocument, MAX_MACRO_STEPS};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

/// Maximum input bytes accepted by passive Sublime JSON/JSONC importers (`1 MiB`).
pub const MAX_SUBLIME_IMPORT_BYTES: usize = 1024 * 1024;

/// Maximum JSON nesting depth permitted during Sublime import.
pub const MAX_SUBLIME_JSON_DEPTH: usize = 16;

/// Maximum array/object entries permitted during Sublime import.
pub const MAX_SUBLIME_ENTRIES: usize = 2_048;

/// Maximum UTF-8 bytes accepted in a single `.sublime-snippet` `<content>` body (`64 KiB`).
pub const MAX_SUBLIME_SNIPPET_CONTENT_BYTES: usize = 64 * 1024;

/// Structured outcome summary returned by every passive Sublime importer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub imported_count: u32,
    pub skipped_commands: Vec<String>,
    pub rejected_paths: Vec<String>,
    pub blocked_safety_chords: Vec<String>,
}

/// Errors emitted by passive Sublime JSON/JSONC importers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SublimeImportError {
    #[error("sublime import exceeds maximum size ({limit} bytes)")]
    TooLarge { limit: usize },
    #[error("sublime import exceeds maximum nesting depth ({limit})")]
    DepthExceeded { limit: usize },
    #[error("sublime import parse error: {0}")]
    Parse(String),
    #[error("sublime import I/O error: {0}")]
    Io(String),
}

fn parse_bounded_jsonc(raw: &str) -> Result<Value, SublimeImportError> {
    if raw.len() > MAX_SUBLIME_IMPORT_BYTES {
        return Err(SublimeImportError::TooLarge {
            limit: MAX_SUBLIME_IMPORT_BYTES,
        });
    }
    let _doc = JsoncDocument::parse(raw)
        .map_err(|e| SublimeImportError::Parse(format!("invalid JSONC: {e}")))?;
    let stripped = JsoncDocument::strip_comments(raw)
        .map_err(|e| SublimeImportError::Parse(format!("comment strip failed: {e}")))?;
    let value: Value =
        serde_json::from_str(&stripped).map_err(|e| SublimeImportError::Parse(e.to_string()))?;
    if json_depth(&value) > MAX_SUBLIME_JSON_DEPTH {
        return Err(SublimeImportError::DepthExceeded {
            limit: MAX_SUBLIME_JSON_DEPTH,
        });
    }
    Ok(value)
}

fn json_depth(val: &Value) -> usize {
    match val {
        Value::Array(items) => 1 + items.iter().map(json_depth).max().unwrap_or(0),
        Value::Object(map) => 1 + map.values().map(json_depth).max().unwrap_or(0),
        _ => 0,
    }
}

fn map_sublime_command(cmd: &str) -> Option<&'static str> {
    match cmd {
        "find_under_expand" => Some("editor.add_next_match"),
        "find_under_expand_skip" => Some("editor.skip_next_match"),
        "find_all_under" => Some("editor.select_all_matches"),
        "soft_undo" => Some("editor.soft_undo"),
        "soft_redo" => Some("editor.soft_redo"),
        "split_selection_into_lines" => Some("editor.split_selection_into_lines"),
        "show_overlay" => Some("goto.anything"),
        "show_panel" => Some("find.in_files"),
        "toggle_bookmark" => Some("editor.toggle_bookmark"),
        "next_bookmark" => Some("editor.next_bookmark"),
        "prev_bookmark" => Some("editor.prev_bookmark"),
        "reindent" => Some("editor.reindent"),
        "wrap_lines" => Some("editor.wrap_paragraph"),
        "permute_lines" => Some("editor.permute_lines"),
        "toggle_distraction_free" => Some("view.distraction_free"),
        _ => None,
    }
}

fn normalize_sublime_chord(raw: &str) -> String {
    raw.replace("super+", "Primary+")
        .replace("ctrl+", "Ctrl+")
        .replace("alt+", "Alt+")
        .replace("shift+", "Shift+")
        .replace("primary+", "Primary+")
        .replace("escape", "Esc")
}

/// Passively imports allowlisted `.sublime-keymap` JSONC entries.
pub fn import_sublime_keymap_jsonc(
    raw: &str,
) -> Result<(Vec<KeybindingRule>, ImportReport), SublimeImportError> {
    let val = parse_bounded_jsonc(raw)?;
    let Some(items) = val.as_array() else {
        return Err(SublimeImportError::Parse(
            ".sublime-keymap root must be a JSON array".to_owned(),
        ));
    };
    let mut rules = Vec::new();
    let mut report = ImportReport::default();

    for entry in items.iter().take(MAX_SUBLIME_ENTRIES) {
        let Some(cmd) = entry.get("command").and_then(Value::as_str) else {
            continue;
        };
        let Some(keys) = entry.get("keys").and_then(Value::as_array) else {
            continue;
        };
        let raw_chord = keys
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(" ");
        let chord = normalize_sublime_chord(&raw_chord);
        if chord.is_empty() {
            continue;
        }
        if SafetyCapsuleLock::is_reserved_safety_chord(&chord) {
            report.blocked_safety_chords.push(chord);
            continue;
        }
        let Some(mapped) = map_sublime_command(cmd) else {
            report.skipped_commands.push(cmd.to_owned());
            continue;
        };
        rules.push(KeybindingRule {
            chord,
            mode: None,
            when: None,
            command_id: mapped.to_owned(),
        });
        report.imported_count = report.imported_count.saturating_add(1);
    }

    Ok((rules, report))
}

fn is_security_sensitive_setting(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    lower.contains("sandbox")
        || lower.contains("security")
        || lower.contains("exec")
        || lower.contains("build")
        || lower.contains("env")
        || lower.contains("plugin")
        || lower.contains("telemetry")
}

/// Return tuple for [`import_sublime_project_jsonc`].
pub type ImportedSublimeProject = (Vec<String>, BTreeMap<String, Value>, ImportReport);

/// Passively imports safe folders and editor preferences from `.sublime-project` JSONC.
///
/// Ignores `build_systems`. Rejects sensitive/protected paths and requires `allow_external_roots`
/// for folders outside `project_root`.
pub fn import_sublime_project_jsonc(
    raw: &str,
    project_root: &str,
    allow_external_roots: bool,
) -> Result<ImportedSublimeProject, SublimeImportError> {
    let val = parse_bounded_jsonc(raw)?;
    let Some(obj) = val.as_object() else {
        return Err(SublimeImportError::Parse(
            ".sublime-project root must be a JSON object".to_owned(),
        ));
    };
    let mut folders = Vec::new();
    let mut settings = BTreeMap::new();
    let mut report = ImportReport::default();

    if obj.contains_key("build_systems") {
        report.skipped_commands.push("build_systems".to_owned());
    }

    let root_norm = Path::new(project_root);
    if let Some(arr) = obj.get("folders").and_then(Value::as_array) {
        for item in arr.iter().take(MAX_SUBLIME_ENTRIES) {
            let Some(path_str) = item.get("path").and_then(Value::as_str) else {
                continue;
            };
            let is_external = path_str.contains("..")
                || (Path::new(path_str).is_absolute()
                    && !Path::new(path_str).starts_with(root_norm));
            if is_external && !allow_external_roots {
                report.rejected_paths.push(path_str.to_owned());
                continue;
            }
            if !is_external
                && (srx_policy::is_sensitive_search_path(path_str)
                    || srx_policy::is_protected_path(path_str))
            {
                report.rejected_paths.push(path_str.to_owned());
                continue;
            }
            // Also guard absolute/external paths by basename/segments when allowed.
            let lower = path_str.to_ascii_lowercase();
            if lower.contains("/.ssh") || lower.ends_with("/.env") || lower.contains("/.git") {
                report.rejected_paths.push(path_str.to_owned());
                continue;
            }
            folders.push(path_str.to_owned());
            report.imported_count = report.imported_count.saturating_add(1);
        }
    }

    if let Some(map) = obj.get("settings").and_then(Value::as_object) {
        for (k, v) in map.iter().take(MAX_SUBLIME_ENTRIES) {
            if is_security_sensitive_setting(k) {
                report.skipped_commands.push(format!("setting:{k}"));
                continue;
            }
            match k.as_str() {
                "tab_size"
                | "translate_tabs_to_spaces"
                | "word_wrap"
                | "rulers"
                | "font_size"
                | "draw_minimap_border"
                | "trim_trailing_white_space_on_save" => {
                    settings.insert(k.clone(), v.clone());
                    report.imported_count = report.imported_count.saturating_add(1);
                }
                _ => {
                    report.skipped_commands.push(format!("setting:{k}"));
                }
            }
        }
    }

    Ok((folders, settings, report))
}

/// Passively imports allowlisted `.sublime-macro` steps into a closed [`DeclarativeMacro`].
pub fn import_sublime_macro_jsonc(
    raw: &str,
    name: &str,
) -> Result<(DeclarativeMacro, ImportReport), SublimeImportError> {
    let val = parse_bounded_jsonc(raw)?;
    let Some(items) = val.as_array() else {
        return Err(SublimeImportError::Parse(
            ".sublime-macro root must be a JSON array".to_owned(),
        ));
    };
    let mut steps = Vec::new();
    let mut report = ImportReport::default();

    for entry in items.iter().take(MAX_MACRO_STEPS.min(MAX_SUBLIME_ENTRIES)) {
        let Some(cmd) = entry.get("command").and_then(Value::as_str) else {
            continue;
        };
        let op = match cmd {
            "insert" => entry
                .get("args")
                .and_then(|a| a.get("characters"))
                .and_then(Value::as_str)
                .map(|s| EditorMacroOp::InsertText { text: s.to_owned() }),
            "find_under_expand" => Some(EditorMacroOp::AddNextMatch),
            "find_under_expand_skip" => Some(EditorMacroOp::SkipNextMatch),
            "find_all_under" => Some(EditorMacroOp::SelectAllMatches),
            "toggle_bookmark" => Some(EditorMacroOp::ToggleBookmark),
            "find_next" => Some(EditorMacroOp::FindNext),
            "find_prev" => Some(EditorMacroOp::FindPrev),
            "reindent" => Some(EditorMacroOp::Reindent),
            _ => None,
        };
        if let Some(op) = op {
            steps.push(op);
            report.imported_count = report.imported_count.saturating_add(1);
        } else {
            report.skipped_commands.push(cmd.to_owned());
        }
    }

    Ok((
        DeclarativeMacro {
            name: name.to_owned(),
            steps,
        },
        report,
    ))
}

/// Passively imported `.sublime-snippet` definition (zero DTD/XXE/entity expansion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SublimeSnippet {
    pub content: String,
    pub tab_trigger: String,
    pub scope: Option<String>,
    pub description: Option<String>,
}

impl SublimeSnippet {
    /// Converts this imported Sublime snippet into a shared [`crate::ZedSnippetEntry`].
    #[must_use]
    pub fn to_zed_snippet_entry(&self) -> crate::ZedSnippetEntry {
        crate::ZedSnippetEntry {
            name: self
                .description
                .clone()
                .unwrap_or_else(|| self.tab_trigger.clone()),
            prefixes: vec![self.tab_trigger.clone()],
            body: self.content.clone(),
            description: self.description.clone(),
        }
    }
}

/// One scoped syntax rule inside a passively imported `.sublime-color-scheme`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SublimeColorRule {
    pub name: Option<String>,
    pub scope: String,
    pub foreground: Option<String>,
    pub background: Option<String>,
    pub font_style: Option<String>,
}

/// Passively imported `.sublime-color-scheme` JSONC palette and rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SublimeColorScheme {
    pub name: String,
    pub variables: BTreeMap<String, String>,
    pub globals: BTreeMap<String, String>,
    pub rules: Vec<SublimeColorRule>,
    /// `true` when both `globals.foreground` and `globals.background` exist and pass WCAG AA (`>= 4.5`).
    pub wcag_aa_globals_ok: Option<bool>,
}

fn is_forbidden_control_or_bidi(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
        )
}

fn sanitize_metadata_line(raw: &str, max_len: usize) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if is_forbidden_control_or_bidi(ch) {
            continue;
        }
        if out.len() + ch.len_utf8() > max_len {
            break;
        }
        out.push(ch);
    }
    out
}

fn decode_xml_basic_entities(raw: &str) -> Result<String, SublimeImportError> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(idx) = rest.find('&') {
        out.push_str(&rest[..idx]);
        let after = &rest[idx + 1..];
        let Some(semi) = after.find(';') else {
            return Err(SublimeImportError::Parse(
                "unterminated XML entity reference".to_owned(),
            ));
        };
        let entity = &after[..semi];
        match entity {
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "amp" => out.push('&'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            other => {
                return Err(SublimeImportError::Parse(format!(
                    "unsupported XML entity `&{other};`"
                )));
            }
        }
        rest = &after[semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

fn extract_xml_tag_body<'a>(
    xml: &'a str,
    tag: &str,
) -> Result<Option<&'a str>, SublimeImportError> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let Some(start) = xml.find(&open) else {
        return Ok(None);
    };
    let after_open = &xml[start + open.len()..];
    if after_open.contains(&open) {
        return Err(SublimeImportError::Parse(format!(
            "duplicate <{tag}> element"
        )));
    }
    let Some(end) = after_open.find(&close) else {
        return Err(SublimeImportError::Parse(format!(
            "unclosed <{tag}> element"
        )));
    };
    Ok(Some(&after_open[..end]))
}

fn decode_snippet_content(raw_body: &str) -> Result<String, SublimeImportError> {
    let trimmed = raw_body.trim();
    let inner = if let Some(after_start) = trimmed.strip_prefix("<![CDATA[") {
        let Some(end) = after_start.find("]]>") else {
            return Err(SublimeImportError::Parse(
                "unterminated CDATA section".to_owned(),
            ));
        };
        if !after_start[end + 3..].trim().is_empty() {
            return Err(SublimeImportError::Parse(
                "unexpected trailing content after CDATA".to_owned(),
            ));
        }
        after_start[..end].to_owned()
    } else {
        decode_xml_basic_entities(trimmed)?
    };
    if inner.is_empty() {
        return Err(SublimeImportError::Parse(
            "snippet <content> must not be empty".to_owned(),
        ));
    }
    if inner.len() > MAX_SUBLIME_SNIPPET_CONTENT_BYTES {
        return Err(SublimeImportError::TooLarge {
            limit: MAX_SUBLIME_SNIPPET_CONTENT_BYTES,
        });
    }
    Ok(inner)
}

/// Passively imports a `.sublime-snippet` XML document without DTD, XXE, or entity expansion.
pub fn import_sublime_snippet_xml(
    raw: &str,
) -> Result<(SublimeSnippet, ImportReport), SublimeImportError> {
    if raw.len() > MAX_SUBLIME_IMPORT_BYTES {
        return Err(SublimeImportError::TooLarge {
            limit: MAX_SUBLIME_IMPORT_BYTES,
        });
    }
    let upper = raw.to_ascii_uppercase();
    for forbidden in ["<!DOCTYPE", "<!ENTITY", "<?XML-STYLESHEET", "<!ELEMENT"] {
        if upper.contains(forbidden) {
            return Err(SublimeImportError::Parse(format!(
                "forbidden XML construct `{forbidden}`"
            )));
        }
    }
    let Some(snippet_body) = extract_xml_tag_body(raw, "snippet")? else {
        return Err(SublimeImportError::Parse(
            "missing <snippet> root element".to_owned(),
        ));
    };
    // Reject unexpected excessive tag nesting inside <snippet>.
    let max_depth = snippet_body.matches('<').count();
    if max_depth > MAX_SUBLIME_JSON_DEPTH * 2 {
        return Err(SublimeImportError::DepthExceeded {
            limit: MAX_SUBLIME_JSON_DEPTH,
        });
    }
    let Some(raw_content) = extract_xml_tag_body(snippet_body, "content")? else {
        return Err(SublimeImportError::Parse(
            "missing <content> element".to_owned(),
        ));
    };
    let content = decode_snippet_content(raw_content)?;
    let Some(raw_trigger) = extract_xml_tag_body(snippet_body, "tabTrigger")? else {
        return Err(SublimeImportError::Parse(
            "missing <tabTrigger> element".to_owned(),
        ));
    };
    let tab_trigger = sanitize_metadata_line(&decode_xml_basic_entities(raw_trigger)?, 128);
    if tab_trigger.is_empty() {
        return Err(SublimeImportError::Parse(
            "snippet <tabTrigger> must not be empty".to_owned(),
        ));
    }
    let scope = match extract_xml_tag_body(snippet_body, "scope")? {
        Some(s) => {
            let clean = sanitize_metadata_line(&decode_xml_basic_entities(s)?, 256);
            (!clean.is_empty()).then_some(clean)
        }
        None => None,
    };
    let description = match extract_xml_tag_body(snippet_body, "description")? {
        Some(d) => {
            let clean = sanitize_metadata_line(&decode_xml_basic_entities(d)?, 256);
            (!clean.is_empty()).then_some(clean)
        }
        None => None,
    };

    let report = ImportReport {
        imported_count: 1,
        ..ImportReport::default()
    };
    Ok((
        SublimeSnippet {
            content,
            tab_trigger,
            scope,
            description,
        },
        report,
    ))
}

fn normalize_hex_color(raw: &str) -> Option<String> {
    let hex = raw.trim().strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let lower = hex.to_ascii_lowercase();
    match lower.len() {
        3 => {
            let mut out = String::with_capacity(7);
            out.push('#');
            for ch in lower.chars() {
                out.push(ch);
                out.push(ch);
            }
            Some(out)
        }
        6 | 8 => Some(format!("#{lower}")),
        _ => None,
    }
}

fn parse_rgb_triplet(hex: &str) -> Option<srx_icons::palette::Rgb> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 && h.len() != 8 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(srx_icons::palette::Rgb { r, g, b })
}

fn resolve_scheme_color(raw: &str, variables: &BTreeMap<String, String>) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(hex) = normalize_hex_color(trimmed) {
        return Some(hex);
    }
    let inner = trimmed.strip_prefix("var(")?.strip_suffix(')')?.trim();
    // Single-pass lookup prevents recursive variable cycles.
    variables.get(inner).cloned()
}

fn sanitize_font_style(raw: &str) -> Option<String> {
    let allowed = raw
        .split_whitespace()
        .filter(|tok| matches!(*tok, "bold" | "italic" | "underline" | "stippled_underline"))
        .collect::<Vec<_>>();
    (!allowed.is_empty()).then(|| allowed.join(" "))
}

/// Passively imports a `.sublime-color-scheme` JSONC file with strict hex validation and WCAG AA check.
pub fn import_sublime_color_scheme_jsonc(
    raw: &str,
) -> Result<(SublimeColorScheme, ImportReport), SublimeImportError> {
    let value = parse_bounded_jsonc(raw)?;
    let Some(obj) = value.as_object() else {
        return Err(SublimeImportError::Parse(
            "color scheme root must be a JSON object".to_owned(),
        ));
    };
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .map(|s| sanitize_metadata_line(s, 128))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Imported Sublime Scheme".to_owned());

    let mut report = ImportReport::default();
    let mut variables = BTreeMap::new();
    if let Some(vars_obj) = obj.get("variables").and_then(Value::as_object) {
        for (k, v) in vars_obj.iter().take(MAX_SUBLIME_ENTRIES) {
            let Some(val_str) = v.as_str() else {
                report.skipped_commands.push(format!("variable:{k}"));
                continue;
            };
            if let Some(hex) = normalize_hex_color(val_str) {
                variables.insert(sanitize_metadata_line(k, 64), hex);
            } else {
                report.skipped_commands.push(format!("variable:{k}"));
            }
        }
    }

    let mut globals = BTreeMap::new();
    if let Some(globals_obj) = obj.get("globals").and_then(Value::as_object) {
        for (k, v) in globals_obj.iter().take(MAX_SUBLIME_ENTRIES) {
            let Some(val_str) = v.as_str() else {
                report.skipped_commands.push(format!("global:{k}"));
                continue;
            };
            if let Some(hex) = resolve_scheme_color(val_str, &variables) {
                globals.insert(sanitize_metadata_line(k, 64), hex);
                report.imported_count = report.imported_count.saturating_add(1);
            } else {
                report.skipped_commands.push(format!("global:{k}"));
            }
        }
    }

    let mut rules = Vec::new();
    if let Some(rule_items) = obj.get("rules").and_then(Value::as_array) {
        for (idx, item) in rule_items.iter().take(MAX_SUBLIME_ENTRIES).enumerate() {
            let Some(rule_obj) = item.as_object() else {
                report.skipped_commands.push(format!("rule:{idx}"));
                continue;
            };
            let Some(raw_scope) = rule_obj.get("scope").and_then(Value::as_str) else {
                report
                    .skipped_commands
                    .push(format!("rule:{idx}:missing_scope"));
                continue;
            };
            let scope = sanitize_metadata_line(raw_scope, 256);
            if scope.is_empty() {
                report
                    .skipped_commands
                    .push(format!("rule:{idx}:empty_scope"));
                continue;
            }
            let rule_name = rule_obj
                .get("name")
                .and_then(Value::as_str)
                .map(|s| sanitize_metadata_line(s, 128))
                .filter(|s| !s.is_empty());
            let foreground = match rule_obj.get("foreground").and_then(Value::as_str) {
                Some(raw_fg) => match resolve_scheme_color(raw_fg, &variables) {
                    Some(hex) => Some(hex),
                    None => {
                        report
                            .skipped_commands
                            .push(format!("rule:{idx}:foreground"));
                        None
                    }
                },
                None => None,
            };
            let background = match rule_obj.get("background").and_then(Value::as_str) {
                Some(raw_bg) => match resolve_scheme_color(raw_bg, &variables) {
                    Some(hex) => Some(hex),
                    None => {
                        report
                            .skipped_commands
                            .push(format!("rule:{idx}:background"));
                        None
                    }
                },
                None => None,
            };
            let font_style = match rule_obj.get("font_style").and_then(Value::as_str) {
                Some(raw_fs) => match sanitize_font_style(raw_fs) {
                    Some(fs) => Some(fs),
                    None => {
                        report
                            .skipped_commands
                            .push(format!("rule:{idx}:font_style"));
                        None
                    }
                },
                None => None,
            };
            rules.push(SublimeColorRule {
                name: rule_name,
                scope,
                foreground,
                background,
                font_style,
            });
            report.imported_count = report.imported_count.saturating_add(1);
        }
    }

    let wcag_aa_globals_ok = match (globals.get("foreground"), globals.get("background")) {
        (Some(fg), Some(bg)) => match (parse_rgb_triplet(fg), parse_rgb_triplet(bg)) {
            (Some(fg_rgb), Some(bg_rgb)) => {
                Some(srx_icons::palette::contrast_ratio(fg_rgb, bg_rgb) >= 4.5)
            }
            _ => None,
        },
        _ => None,
    };

    Ok((
        SublimeColorScheme {
            name,
            variables,
            globals,
            rules,
            wcag_aa_globals_ok,
        },
        report,
    ))
}

/// Renders imported keybindings and preferences as `<config_dir>/sublime.toml`.
pub fn render_imported_sublime_toml(
    rules: &[KeybindingRule],
    settings: &BTreeMap<String, Value>,
) -> String {
    let mut out = String::from(
        "# Generated by passive Sublime importer (loaded below UserGlobal).\n\n[settings]\n",
    );
    for (k, v) in settings {
        out.push_str(&format!("{k} = {v}\n"));
    }
    for rule in rules {
        out.push_str(&format!(
            "\n[[keybindings]]\nchord = {:?}\ncommand = {:?}\n",
            rule.chord, rule.command_id
        ));
    }
    out
}

/// Renders imported keybindings, settings, snippets, and color schemes as `<config_dir>/sublime.toml`.
pub fn render_imported_sublime_bundle_toml(
    rules: &[KeybindingRule],
    settings: &BTreeMap<String, Value>,
    snippets: &[SublimeSnippet],
    schemes: &[SublimeColorScheme],
) -> String {
    let mut out = render_imported_sublime_toml(rules, settings);
    for snip in snippets {
        out.push_str(&format!(
            "\n[[snippets]]\ntab_trigger = {:?}\ncontent = {:?}\n",
            snip.tab_trigger, snip.content
        ));
        if let Some(scope) = &snip.scope {
            out.push_str(&format!("scope = {scope:?}\n"));
        }
        if let Some(desc) = &snip.description {
            out.push_str(&format!("description = {desc:?}\n"));
        }
    }
    for scheme in schemes {
        out.push_str(&format!(
            "\n[[color_schemes]]\nname = {:?}\nglobals_count = {}\nrules_count = {}\n",
            scheme.name,
            scheme.globals.len(),
            scheme.rules.len()
        ));
        if let Some(ok) = scheme.wcag_aa_globals_ok {
            out.push_str(&format!("wcag_aa_globals_ok = {ok}\n"));
        }
        if !scheme.globals.is_empty() {
            out.push_str("[color_schemes.globals]\n");
            for (k, v) in &scheme.globals {
                out.push_str(&format!("{k:?} = {v:?}\n"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymap_importer_blocks_safety_chords_and_isolates_unknown() {
        let raw = r#"[
            // comment
            { "keys": ["super+d"], "command": "find_under_expand" },
            { "keys": ["alt+a"], "command": "find_under_expand" },
            { "keys": ["ctrl+x"], "command": "run_arbitrary_plugin" }
        ]"#;
        let (rules, report) = match import_sublime_keymap_jsonc(raw) {
            Ok(v) => v,
            Err(err) => panic!("import failed: {err}"),
        };
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].command_id, "editor.add_next_match");
        assert_eq!(report.blocked_safety_chords.len(), 1);
        assert_eq!(report.skipped_commands, vec!["run_arbitrary_plugin"]);
    }

    #[test]
    fn project_importer_rejects_sensitive_and_external_folders_and_build_systems() {
        let raw = r#"{
            "folders": [
                { "path": "src" },
                { "path": ".ssh" },
                { "path": "../outside-repo" }
            ],
            "settings": { "tab_size": 4, "exec_timeout": 1 },
            "build_systems": [{ "name": "evil", "cmd": ["sh"] }]
        }"#;
        let (folders, settings, report) = match import_sublime_project_jsonc(raw, "/ws/app", false)
        {
            Ok(v) => v,
            Err(err) => panic!("import failed: {err}"),
        };
        assert_eq!(folders, vec!["src"]);
        assert_eq!(report.rejected_paths, vec![".ssh", "../outside-repo"]);
        assert!(settings.contains_key("tab_size"));
        assert!(!settings.contains_key("exec_timeout"));
        assert!(
            report
                .skipped_commands
                .contains(&"build_systems".to_owned())
        );
    }

    #[test]
    fn snippet_xml_importer_handles_cdata_entities_and_rejects_xxe() {
        let valid = r#"<snippet>
            <content><![CDATA[fn ${1:name}() { println!("hi"); }]]></content>
            <tabTrigger>fn_hi</tabTrigger>
            <scope>source.rust</scope>
            <description>Function &amp; greeting</description>
        </snippet>"#;
        let (snip, report) = import_sublime_snippet_xml(valid)
            .unwrap_or_else(|e| panic!("snippet import failed: {e}"));
        assert_eq!(snip.tab_trigger, "fn_hi");
        assert_eq!(snip.scope.as_deref(), Some("source.rust"));
        assert_eq!(snip.description.as_deref(), Some("Function & greeting"));
        assert!(snip.content.contains("${1:name}"));
        assert_eq!(report.imported_count, 1);

        for bad in [
            r#"<!DOCTYPE foo [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><snippet><content>&xxe;</content><tabTrigger>x</tabTrigger></snippet>"#,
            r#"<snippet><content>&unknown;</content><tabTrigger>x</tabTrigger></snippet>"#,
            r#"<snippet><content>   </content><tabTrigger>x</tabTrigger></snippet>"#,
            r#"<snippet><content>ok</content><tabTrigger></tabTrigger></snippet>"#,
            r#"<?xml-stylesheet type="text/xsl" href="evil.xsl"?><snippet><content>ok</content><tabTrigger>x</tabTrigger></snippet>"#,
        ] {
            assert!(
                import_sublime_snippet_xml(bad).is_err(),
                "expected rejection for {bad}"
            );
        }
    }

    #[test]
    fn color_scheme_importer_resolves_vars_checks_wcag_and_skips_css_funcs() {
        let raw = r##"{
            // comment
            "name": "Sharbh Test",
            "variables": {
                "bg": "#1e1e2e",
                "fg": "#cdd6f4",
                "accent": "#89b4fa",
                "bad_cycle": "var(bad_cycle)",
                "bad_fn": "color(red alpha(50%))"
            },
            "globals": {
                "background": "var(bg)",
                "foreground": "var(fg)",
                "caret": "var(bad_fn)"
            },
            "rules": [
                {
                    "name": "Keyword",
                    "scope": "keyword.control",
                    "foreground": "var(accent)",
                    "font_style": "bold italic"
                },
                {
                    "name": "BadRule",
                    "scope": "comment",
                    "foreground": "rgb(1, 2, 3)",
                    "font_style": "blink"
                }
            ]
        }"##;
        let (scheme, report) = import_sublime_color_scheme_jsonc(raw)
            .unwrap_or_else(|e| panic!("color scheme import failed: {e}"));
        assert_eq!(scheme.name, "Sharbh Test");
        assert_eq!(
            scheme.globals.get("background").map(String::as_str),
            Some("#1e1e2e")
        );
        assert_eq!(
            scheme.globals.get("foreground").map(String::as_str),
            Some("#cdd6f4")
        );
        assert_eq!(scheme.wcag_aa_globals_ok, Some(true));
        assert_eq!(scheme.rules.len(), 2);
        assert_eq!(scheme.rules[0].foreground.as_deref(), Some("#89b4fa"));
        assert_eq!(scheme.rules[0].font_style.as_deref(), Some("bold italic"));
        assert!(scheme.rules[1].foreground.is_none());
        assert!(scheme.rules[1].font_style.is_none());
        assert!(
            report
                .skipped_commands
                .contains(&"variable:bad_cycle".to_owned())
        );
        assert!(
            report
                .skipped_commands
                .contains(&"variable:bad_fn".to_owned())
        );
        assert!(report.skipped_commands.contains(&"global:caret".to_owned()));
        assert!(
            report
                .skipped_commands
                .contains(&"rule:1:foreground".to_owned())
        );
        assert!(
            report
                .skipped_commands
                .contains(&"rule:1:font_style".to_owned())
        );
    }

    #[test]
    fn sublime_bundle_toml_and_zed_snippet_conversion_parse_cleanly() {
        let (snip, _) = import_sublime_snippet_xml(
            r#"<snippet><content><![CDATA[fn ${1:run}() {}]]></content><tabTrigger>fnr</tabTrigger><scope>source.rust</scope><description>Run fn</description></snippet>"#,
        )
        .unwrap_or_else(|e| panic!("snippet: {e}"));
        let zed = snip.to_zed_snippet_entry();
        assert_eq!(zed.name, "Run fn");
        assert_eq!(zed.prefixes, vec!["fnr"]);
        assert_eq!(zed.body, "fn ${1:run}() {}");
        assert_eq!(zed.description.as_deref(), Some("Run fn"));

        let (scheme, _) = import_sublime_color_scheme_jsonc(
            r##"{ "name": "Dark", "globals": { "background": "#101018", "foreground": "#f0f0f8" }, "rules": [{ "scope": "keyword", "foreground": "#89b4fa" }] }"##,
        )
        .unwrap_or_else(|e| panic!("scheme: {e}"));
        let toml = render_imported_sublime_bundle_toml(&[], &BTreeMap::new(), &[snip], &[scheme]);
        assert!(toml.contains("[[snippets]]"));
        assert!(toml.contains("[[color_schemes]]"));
        assert!(
            toml.parse::<toml_edit::DocumentMut>().is_ok(),
            "rendered bundle TOML must parse cleanly:\n{toml}"
        );
    }
}
