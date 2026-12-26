//! Canonical `wasm32`-clean dual-grammar Logseq Outliner Core parser and lossless edit engine.
//!
//! Used by both `srx-editor` (Desktop/TUI/Web Live-Preview) and `srx-index`
//! (`default-features = false`, zero C `tree-sitter` dependency).
//! Keeps non-bullet repository Markdown (`README.md`, `design/*.md`, `plan/**`) untouched.

use crate::buffer::TextEdit;
use serde::{Deserialize, Serialize};
use srx_proto::ByteOffset;
use std::ops::Range;
use thiserror::Error;

/// Maximum document byte size parsed into the structured `BlockTree` (`600 KiB`).
pub const MAX_OUTLINER_BYTES: usize = 600 * 1024;

/// Maximum transitive `((block-uuid))` transclusion recursion depth.
pub const MAX_TRANSCLUSION_DEPTH: u8 = 4;

/// Errors returned by slug validation and outliner helpers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OutlinerError {
    #[error("page slug must not be empty")]
    EmptySlug,
    #[error("page slug contains invalid path traversal or separator characters")]
    InvalidSlugPath,
    #[error("page slug contains control or invisible characters")]
    InvalidSlugChars,
    #[error("page slug matches a Windows reserved device name: {0}")]
    ReservedDeviceName(String),
}

/// Document grammar mode for dual-grammar lossless parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum DocumentGrammar {
    /// Indented bullet tree inside a marked File Graph (`pages/`, `journals/`).
    BulletOutliner = 0,
    /// Standard prose Markdown kept intact without bullet rewriting or `id::` injection.
    ProseSections = 1,
    /// Org-mode outline inside a marked File Graph (`.org`; passive `#+BEGIN_SRC`, zero Babel exec).
    OrgOutliner = 2,
}

/// Task status markers recognized at the start of a block body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskMarker {
    Todo,
    Doing,
    Done,
    Later,
    Now,
    Waiting,
    Cancelled,
}

impl TaskMarker {
    /// Returns the uppercase keyword stored in Markdown.
    pub const fn as_keyword(self) -> &'static str {
        match self {
            Self::Todo => "TODO",
            Self::Doing => "DOING",
            Self::Done => "DONE",
            Self::Later => "LATER",
            Self::Now => "NOW",
            Self::Waiting => "WAITING",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// Returns the next task state in the standard click cycle.
    pub const fn next_cycle(self) -> Self {
        match self {
            Self::Todo => Self::Doing,
            Self::Doing => Self::Done,
            Self::Done => Self::Todo,
            Self::Later => Self::Now,
            Self::Now => Self::Done,
            Self::Waiting => Self::Doing,
            Self::Cancelled => Self::Todo,
        }
    }

    /// Parses a leading task keyword followed by whitespace or end-of-line.
    pub fn parse_leading(text: &str) -> Option<(Self, usize)> {
        let candidates = [
            ("CANCELLED", Self::Cancelled),
            ("WAITING", Self::Waiting),
            ("DOING", Self::Doing),
            ("LATER", Self::Later),
            ("TODO", Self::Todo),
            ("DONE", Self::Done),
            ("NOW", Self::Now),
        ];
        for (kw, marker) in candidates {
            if let Some(rest) = text.strip_prefix(kw)
                && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t'))
            {
                return Some((marker, kw.len()));
            }
        }
        None
    }
}

/// Inferred type for a `key:: value` block property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropertyType {
    Text,
    Number,
    Date,
    Bool,
    Url,
    Ref,
}

/// Parsed `key:: value` property attached to a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockProperty {
    pub key: String,
    pub value: String,
    pub prop_type: PropertyType,
}

/// Link target extracted from a block for indexing.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OutlinerLinkKind {
    Page,
    Tag,
    Alias,
    Block,
    Plan,
}

/// Directed link edge emitted by parsing a block.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OutlinerLink {
    pub kind: OutlinerLinkKind,
    pub target: String,
}

/// Styled inline span produced for Live-Preview rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    WikiLink(String),
    Tag(String),
    BlockRef(String),
    EmbedCode(String),
    EmbedThread(String),
    EmbedTerminal(String),
    Url(String),
}

/// Single parsed block inside a [`BlockTree`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlinerBlock {
    /// Full byte span including indentation and bullet marker.
    pub byte_range: Range<ByteOffset>,
    /// Editable body byte span excluding leading indentation and bullet marker.
    pub content_range: Range<ByteOffset>,
    pub line_start: usize,
    pub line_end: usize,
    pub depth: u16,
    pub parent: Option<usize>,
    pub explicit_uuid: Option<String>,
    pub task_state: Option<TaskMarker>,
    /// `1` = `[#A]`, `2` = `[#B]`, `3` = `[#C]`.
    pub priority: Option<u8>,
    pub properties: Vec<BlockProperty>,
    pub links: Vec<OutlinerLink>,
    pub spans: Vec<InlineSpan>,
}

/// Parsed dual-grammar document representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockTree {
    pub grammar: DocumentGrammar,
    /// `true` when input exceeded [`MAX_OUTLINER_BYTES`] and skipped structured parsing.
    pub raw_fallback: bool,
    pub blocks: Vec<OutlinerBlock>,
}

/// Live-Preview display view for one block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockPreview<'a> {
    Raw(&'a str),
    Rendered(&'a [InlineSpan]),
}

/// Returns `true` when `rel_path` sits under `pages/` or `journals/`.
fn is_vault_note_path(rel_path: &str) -> bool {
    let trimmed = rel_path.trim().replace('\\', "/");
    let stripped = trimmed
        .strip_prefix("./")
        .or_else(|| trimmed.strip_prefix('/'))
        .unwrap_or(&trimmed);
    let lower = stripped.to_ascii_lowercase();
    lower.starts_with("pages/") || lower.starts_with("journals/")
}

/// Detects `BulletOutliner` vs. `ProseSections` strictly without false positives.
///
/// Bare `pages/` directories outside a marked vault (e.g., Next.js/Nuxt/Astro repos)
/// always classify as `ProseSections`.
pub fn detect_document_grammar(
    rel_path: &str,
    in_marked_vault: bool,
    text: &str,
) -> DocumentGrammar {
    if !in_marked_vault {
        return DocumentGrammar::ProseSections;
    }
    let normalized = rel_path.trim().replace('\\', "/");
    let stripped = normalized
        .strip_prefix("./")
        .or_else(|| normalized.strip_prefix('/'))
        .unwrap_or(&normalized);
    let lower = stripped.to_ascii_lowercase();
    if lower.starts_with("plan/")
        || text.contains("<!-- srx:sync:start:")
        || text.contains("<!-- srx:plan:meta")
    {
        return DocumentGrammar::ProseSections;
    }
    if lower.ends_with(".org") {
        return DocumentGrammar::OrgOutliner;
    }
    if !is_vault_note_path(stripped) {
        return DocumentGrammar::ProseSections;
    }

    let mut in_fence = false;
    let mut saw_body = false;
    let mut in_front_matter = true;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            saw_body = true;
            in_front_matter = false;
            continue;
        }
        if in_fence {
            continue;
        }
        if parse_property_line(trimmed).is_some() {
            continue;
        }
        in_front_matter = false;
        saw_body = true;
        if !(trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed == "-"
            || trimmed == "*")
        {
            return DocumentGrammar::ProseSections;
        }
    }
    let _ = (saw_body, in_front_matter);
    DocumentGrammar::BulletOutliner
}

/// Validates and normalizes a Logseq page slug safely across macOS, Linux, and Windows.
pub fn normalize_page_slug(raw: &str) -> Result<String, OutlinerError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(OutlinerError::EmptySlug);
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}'))
    {
        return Err(OutlinerError::InvalidSlugChars);
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
    {
        return Err(OutlinerError::InvalidSlugPath);
    }
    let stem = trimmed.split('.').next().unwrap_or(trimmed);
    let upper = stem.to_ascii_uppercase();
    let is_reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_reserved {
        return Err(OutlinerError::ReservedDeviceName(upper));
    }
    Ok(trimmed.to_lowercase())
}

/// Returns `true` only for safe `http://` and `https://` property URLs.
pub fn is_safe_property_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    (lower.starts_with("https://") && trimmed.len() > "https://".len())
        || (lower.starts_with("http://") && trimmed.len() > "http://".len())
}

/// Parses a single `key:: value` property line if valid.
fn parse_property_line(trimmed: &str) -> Option<BlockProperty> {
    let (key_raw, val_raw) = trimmed.split_once("::")?;
    let key = key_raw.trim();
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return None;
    }
    let value = val_raw.trim();
    let prop_type = infer_property_type(value);
    Some(BlockProperty {
        key: key.to_ascii_lowercase(),
        value: value.to_owned(),
        prop_type,
    })
}

fn infer_property_type(value: &str) -> PropertyType {
    if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false") {
        return PropertyType::Bool;
    }
    if is_iso_date(value) {
        return PropertyType::Date;
    }
    if value.starts_with("[[") && value.ends_with("]]") {
        return PropertyType::Ref;
    }
    if is_safe_property_url(value) {
        return PropertyType::Url;
    }
    if !value.is_empty() && value.parse::<f64>().is_ok() {
        return PropertyType::Number;
    }
    PropertyType::Text
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn parse_priority(text: &str) -> Option<u8> {
    if text.starts_with("[#A]") {
        Some(1)
    } else if text.starts_with("[#B]") {
        Some(2)
    } else if text.starts_with("[#C]") {
        Some(3)
    } else {
        None
    }
}

fn leading_indent_cols(line: &str) -> (usize, u16) {
    let mut byte_idx = 0usize;
    let mut cols = 0usize;
    for ch in line.chars() {
        match ch {
            ' ' => {
                byte_idx += 1;
                cols += 1;
            }
            '\t' => {
                byte_idx += 1;
                cols += 2;
            }
            _ => break,
        }
    }
    (byte_idx, (cols / 2) as u16)
}

fn parse_inline_and_links(text: &str) -> (Vec<InlineSpan>, Vec<OutlinerLink>) {
    let mut spans = Vec::new();
    let mut links = Vec::new();
    let mut plain = String::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;

    let flush_plain = |plain: &mut String, spans: &mut Vec<InlineSpan>| {
        if !plain.is_empty() {
            spans.push(InlineSpan::Text(std::mem::take(plain)));
        }
    };

    while i < bytes.len() {
        if text[i..].starts_with("[[")
            && let Some(rel_end) = text[i + 2..].find("]]")
        {
            let target = &text[i + 2..i + 2 + rel_end];
            if !target.is_empty() {
                flush_plain(&mut plain, &mut spans);
                let kind = if target.to_ascii_lowercase().starts_with("plan/") {
                    OutlinerLinkKind::Plan
                } else {
                    OutlinerLinkKind::Page
                };
                links.push(OutlinerLink {
                    kind,
                    target: target.to_owned(),
                });
                spans.push(InlineSpan::WikiLink(target.to_owned()));
                i += 2 + rel_end + 2;
                continue;
            }
        }
        if text[i..].starts_with("((")
            && let Some(rel_end) = text[i + 2..].find("))")
        {
            let uuid = &text[i + 2..i + 2 + rel_end];
            if !uuid.is_empty() {
                flush_plain(&mut plain, &mut spans);
                links.push(OutlinerLink {
                    kind: OutlinerLinkKind::Block,
                    target: uuid.to_owned(),
                });
                spans.push(InlineSpan::BlockRef(uuid.to_owned()));
                i += 2 + rel_end + 2;
                continue;
            }
        }
        if text[i..].starts_with("{{")
            && let Some(rel_end) = text[i + 2..].find("}}")
        {
            let macro_body = text[i + 2..i + 2 + rel_end].trim();
            if let Some(arg) = macro_body.strip_prefix("embed-code ") {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::EmbedCode(arg.trim().to_owned()));
                i += 2 + rel_end + 2;
                continue;
            }
            if let Some(arg) = macro_body.strip_prefix("embed-thread ") {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::EmbedThread(arg.trim().to_owned()));
                i += 2 + rel_end + 2;
                continue;
            }
            if let Some(arg) = macro_body.strip_prefix("embed-terminal ") {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::EmbedTerminal(arg.trim().to_owned()));
                i += 2 + rel_end + 2;
                continue;
            }
        }
        if bytes[i] == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()) && i + 1 < bytes.len()
        {
            let rest = &text[i + 1..];
            let len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/')))
                .unwrap_or(rest.len());
            if len > 0 {
                let tag = &rest[..len];
                flush_plain(&mut plain, &mut spans);
                links.push(OutlinerLink {
                    kind: OutlinerLinkKind::Tag,
                    target: tag.to_owned(),
                });
                spans.push(InlineSpan::Tag(tag.to_owned()));
                i += 1 + len;
                continue;
            }
        }
        if bytes[i] == b'`'
            && let Some(rel_end) = text[i + 1..].find('`')
        {
            flush_plain(&mut plain, &mut spans);
            spans.push(InlineSpan::Code(text[i + 1..i + 1 + rel_end].to_owned()));
            i += 1 + rel_end + 1;
            continue;
        }
        if text[i..].starts_with("**")
            && let Some(rel_end) = text[i + 2..].find("**")
        {
            flush_plain(&mut plain, &mut spans);
            spans.push(InlineSpan::Bold(text[i + 2..i + 2 + rel_end].to_owned()));
            i += 2 + rel_end + 2;
            continue;
        }
        if bytes[i] == b'*'
            && let Some(rel_end) = text[i + 1..].find('*')
            && rel_end > 0
        {
            flush_plain(&mut plain, &mut spans);
            spans.push(InlineSpan::Italic(text[i + 1..i + 1 + rel_end].to_owned()));
            i += 1 + rel_end + 1;
            continue;
        }
        if (text[i..].starts_with("https://") || text[i..].starts_with("http://"))
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
        {
            let rest = &text[i..];
            let len = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let url = &rest[..len];
            if is_safe_property_url(url) {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Url(url.to_owned()));
                i += len;
                continue;
            }
        }
        if let Some(ch) = text[i..].chars().next() {
            plain.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    flush_plain(&mut plain, &mut spans);
    (spans, links)
}

/// Parses a Markdown document slice into a lossless dual-grammar [`BlockTree`].
pub fn parse_outliner(rel_path: &str, in_marked_vault: bool, text: &str) -> BlockTree {
    let grammar = detect_document_grammar(rel_path, in_marked_vault, text);
    if text.len() > MAX_OUTLINER_BYTES {
        return BlockTree {
            grammar,
            raw_fallback: true,
            blocks: Vec::new(),
        };
    }

    if grammar == DocumentGrammar::OrgOutliner {
        return parse_org_outliner(text);
    }

    let mut blocks: Vec<OutlinerBlock> = Vec::new();
    let mut stack: Vec<(u16, usize)> = Vec::new();
    let mut line_start_byte = 0usize;

    for (line_idx, raw_seg) in text.split_inclusive('\n').enumerate() {
        let content_no_nl = raw_seg
            .strip_suffix("\r\n")
            .or_else(|| raw_seg.strip_suffix('\n'))
            .unwrap_or(raw_seg);
        let seg_end = line_start_byte + raw_seg.len();
        let trimmed = content_no_nl.trim();

        match grammar {
            DocumentGrammar::BulletOutliner => {
                let (indent_bytes, depth) = leading_indent_cols(content_no_nl);
                let after_indent = &content_no_nl[indent_bytes..];
                if let Some(rest) = after_indent
                    .strip_prefix("- ")
                    .or_else(|| after_indent.strip_prefix("* "))
                    .or_else(|| (after_indent == "-" || after_indent == "*").then_some(""))
                {
                    while stack.last().is_some_and(|(d, _)| *d >= depth) {
                        stack.pop();
                    }
                    let parent = stack.last().map(|(_, idx)| *idx);
                    let marker_bytes = after_indent.len() - rest.len();
                    let body_start = line_start_byte + indent_bytes + marker_bytes;
                    let body_end = line_start_byte + content_no_nl.len();

                    let (task_state, after_task) = match TaskMarker::parse_leading(rest) {
                        Some((marker, len)) => (Some(marker), rest[len..].trim_start()),
                        None => (None, rest),
                    };
                    let priority = parse_priority(after_task);
                    let (spans, links) = parse_inline_and_links(rest);

                    let idx = blocks.len();
                    blocks.push(OutlinerBlock {
                        byte_range: ByteOffset(line_start_byte as u64)..ByteOffset(seg_end as u64),
                        content_range: ByteOffset(body_start as u64)..ByteOffset(body_end as u64),
                        line_start: line_idx,
                        line_end: line_idx,
                        depth,
                        parent,
                        explicit_uuid: None,
                        task_state,
                        priority,
                        properties: Vec::new(),
                        links,
                        spans,
                    });
                    stack.push((depth, idx));
                } else if let Some(prop) = parse_property_line(trimmed)
                    && let Some(last) = blocks.last_mut()
                {
                    if prop.key == "id" && !prop.value.is_empty() {
                        last.explicit_uuid = Some(prop.value.clone());
                    }
                    if prop.key == "alias" || prop.key == "aliases" {
                        for alias in prop.value.split(',') {
                            let a = alias.trim();
                            if !a.is_empty() {
                                last.links.push(OutlinerLink {
                                    kind: OutlinerLinkKind::Alias,
                                    target: a.to_owned(),
                                });
                            }
                        }
                    }
                    last.properties.push(prop);
                    last.byte_range.end = ByteOffset(seg_end as u64);
                    last.line_end = line_idx;
                } else if !trimmed.is_empty()
                    && let Some(last) = blocks.last_mut()
                {
                    last.byte_range.end = ByteOffset(seg_end as u64);
                    last.line_end = line_idx;
                }
            }
            DocumentGrammar::OrgOutliner => {}
            DocumentGrammar::ProseSections => {
                if !trimmed.is_empty() {
                    let body_end = line_start_byte + content_no_nl.len();
                    let (spans, links) = parse_inline_and_links(content_no_nl);
                    let mut properties = Vec::new();
                    if let Some(prop) = parse_property_line(trimmed) {
                        properties.push(prop);
                    }
                    blocks.push(OutlinerBlock {
                        byte_range: ByteOffset(line_start_byte as u64)..ByteOffset(seg_end as u64),
                        content_range: ByteOffset(line_start_byte as u64)
                            ..ByteOffset(body_end as u64),
                        line_start: line_idx,
                        line_end: line_idx,
                        depth: 0,
                        parent: None,
                        explicit_uuid: None,
                        task_state: None,
                        priority: None,
                        properties,
                        links,
                        spans,
                    });
                }
            }
        }

        line_start_byte = seg_end;
    }

    BlockTree {
        grammar,
        raw_fallback: false,
        blocks,
    }
}

/// Parses an Org-mode document inside a marked vault passively with zero Babel code execution.
pub fn parse_org_outliner(text: &str) -> BlockTree {
    if text.len() > MAX_OUTLINER_BYTES {
        return BlockTree {
            grammar: DocumentGrammar::OrgOutliner,
            raw_fallback: true,
            blocks: Vec::new(),
        };
    }

    let mut blocks: Vec<OutlinerBlock> = Vec::new();
    let mut stack: Vec<(u16, usize)> = Vec::new();
    let mut line_start_byte = 0usize;
    let mut in_props_drawer = false;
    let mut in_src_block = false;

    for (line_idx, raw_seg) in text.split_inclusive('\n').enumerate() {
        let content_no_nl = raw_seg
            .strip_suffix("\r\n")
            .or_else(|| raw_seg.strip_suffix('\n'))
            .unwrap_or(raw_seg);
        let seg_end = line_start_byte + raw_seg.len();
        let trimmed = content_no_nl.trim();
        let upper = trimmed.to_ascii_uppercase();

        if upper.starts_with("#+BEGIN_SRC") {
            in_src_block = true;
            if let Some(last) = blocks.last_mut() {
                last.byte_range.end = ByteOffset(seg_end as u64);
                last.line_end = line_idx;
            }
            line_start_byte = seg_end;
            continue;
        }
        if in_src_block {
            if upper.starts_with("#+END_SRC") {
                in_src_block = false;
            }
            if let Some(last) = blocks.last_mut() {
                last.byte_range.end = ByteOffset(seg_end as u64);
                last.line_end = line_idx;
            }
            line_start_byte = seg_end;
            continue;
        }

        if upper == ":PROPERTIES:" {
            in_props_drawer = true;
            if let Some(last) = blocks.last_mut() {
                last.byte_range.end = ByteOffset(seg_end as u64);
                last.line_end = line_idx;
            }
            line_start_byte = seg_end;
            continue;
        }
        if in_props_drawer {
            if upper == ":END:" {
                in_props_drawer = false;
            } else if let Some(rest) = trimmed.strip_prefix(':')
                && let Some((raw_k, raw_v)) = rest.split_once(':')
                && let Some(last) = blocks.last_mut()
            {
                let key = raw_k.trim().to_ascii_lowercase();
                let value = raw_v.trim().to_owned();
                if key == "id" && !value.is_empty() {
                    last.explicit_uuid = Some(value.clone());
                }
                if !key.is_empty() {
                    last.properties.push(BlockProperty {
                        key,
                        value,
                        prop_type: PropertyType::Text,
                    });
                }
            }
            if let Some(last) = blocks.last_mut() {
                last.byte_range.end = ByteOffset(seg_end as u64);
                last.line_end = line_idx;
            }
            line_start_byte = seg_end;
            continue;
        }

        let stars = content_no_nl.bytes().take_while(|&b| b == b'*').count();
        if (1..=6).contains(&stars) && content_no_nl.as_bytes().get(stars) == Some(&b' ') {
            let depth = u16::try_from(stars - 1).unwrap_or(0);
            while stack.last().is_some_and(|(d, _)| *d >= depth) {
                stack.pop();
            }
            let parent = stack.last().map(|(_, idx)| *idx);
            let body_start = line_start_byte + stars + 1;
            let body_end = line_start_byte + content_no_nl.len();
            let rest = &content_no_nl[stars + 1..];

            let (task_state, after_task) = match TaskMarker::parse_leading(rest) {
                Some((marker, len)) => (Some(marker), rest[len..].trim_start()),
                None => (None, rest),
            };
            let priority = parse_priority(after_task);
            let (mut spans, mut links) = parse_inline_and_links(rest);
            parse_org_links_and_tags(rest, &mut spans, &mut links);

            let idx = blocks.len();
            blocks.push(OutlinerBlock {
                byte_range: ByteOffset(line_start_byte as u64)..ByteOffset(seg_end as u64),
                content_range: ByteOffset(body_start as u64)..ByteOffset(body_end as u64),
                line_start: line_idx,
                line_end: line_idx,
                depth,
                parent,
                explicit_uuid: None,
                task_state,
                priority,
                properties: Vec::new(),
                links,
                spans,
            });
            stack.push((depth, idx));
        } else if let Some(title_val) = trimmed
            .strip_prefix("#+TITLE:")
            .or_else(|| trimmed.strip_prefix("#+title:"))
        {
            let body_end = line_start_byte + content_no_nl.len();
            let value = title_val.trim().to_owned();
            blocks.push(OutlinerBlock {
                byte_range: ByteOffset(line_start_byte as u64)..ByteOffset(seg_end as u64),
                content_range: ByteOffset(line_start_byte as u64)..ByteOffset(body_end as u64),
                line_start: line_idx,
                line_end: line_idx,
                depth: 0,
                parent: None,
                explicit_uuid: None,
                task_state: None,
                priority: None,
                properties: vec![BlockProperty {
                    key: "title".to_owned(),
                    value,
                    prop_type: PropertyType::Text,
                }],
                links: Vec::new(),
                spans: vec![InlineSpan::Text(content_no_nl.to_owned())],
            });
        } else if !trimmed.is_empty()
            && let Some(last) = blocks.last_mut()
        {
            let (_, extra_links) = parse_inline_and_links(content_no_nl);
            for l in extra_links {
                if !last.links.contains(&l) {
                    last.links.push(l);
                }
            }
            parse_org_links_and_tags(content_no_nl, &mut last.spans, &mut last.links);
            last.byte_range.end = ByteOffset(seg_end as u64);
            last.line_end = line_idx;
        }

        line_start_byte = seg_end;
    }

    BlockTree {
        grammar: DocumentGrammar::OrgOutliner,
        raw_fallback: false,
        blocks,
    }
}

fn parse_org_links_and_tags(
    text: &str,
    spans: &mut Vec<InlineSpan>,
    links: &mut Vec<OutlinerLink>,
) {
    let mut rest = text;
    while let Some(open) = rest.find("[[file:") {
        let after_open = &rest[open + 7..];
        let Some(close) = after_open.find("]]") else {
            break;
        };
        let inner = &after_open[..close];
        let target = inner
            .split_once("][")
            .map(|(t, _)| t)
            .unwrap_or(inner)
            .trim();
        let slug = target
            .rsplit('/')
            .next()
            .unwrap_or(target)
            .trim_end_matches(".org")
            .trim_end_matches(".md");
        if !slug.is_empty() {
            let link = OutlinerLink {
                kind: OutlinerLinkKind::Page,
                target: slug.to_ascii_lowercase(),
            };
            if !links.contains(&link) {
                links.push(link);
            }
            spans.push(InlineSpan::WikiLink(slug.to_owned()));
        }
        rest = &after_open[close + 2..];
    }

    let trimmed = text.trim_end();
    if let Some(last_ws) = trimmed.rfind(|c: char| c.is_whitespace()) {
        let tail = &trimmed[last_ws + 1..];
        if tail.len() >= 3 && tail.starts_with(':') && tail.ends_with(':') && !tail.contains(' ') {
            for tag in tail.trim_matches(':').split(':') {
                if !tag.is_empty()
                    && tag
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                {
                    let link = OutlinerLink {
                        kind: OutlinerLinkKind::Tag,
                        target: tag.to_ascii_lowercase(),
                    };
                    if !links.contains(&link) {
                        links.push(link);
                    }
                    spans.push(InlineSpan::Tag(tag.to_owned()));
                }
            }
        }
    }
}

/// Returns raw Markdown for focused/raw-mode blocks and styled spans for unfocused blocks.
pub fn live_preview_for_block<'a>(
    text: &'a str,
    block: &'a OutlinerBlock,
    is_focused: bool,
    raw_mode: bool,
) -> BlockPreview<'a> {
    if is_focused || raw_mode {
        let start = block.content_range.start.0 as usize;
        let end = (block.content_range.end.0 as usize).min(text.len());
        if start <= end && text.is_char_boundary(start) && text.is_char_boundary(end) {
            return BlockPreview::Raw(&text[start..end]);
        }
    }
    BlockPreview::Rendered(&block.spans)
}

/// Produces a minimal two-space indent [`TextEdit`] for a `BulletOutliner` block.
pub fn indent_block_edit(tree: &BlockTree, block_idx: usize) -> Option<TextEdit> {
    if tree.grammar != DocumentGrammar::BulletOutliner {
        return None;
    }
    let block = tree.blocks.get(block_idx)?;
    let start = block.byte_range.start;
    Some(TextEdit {
        range: start..start,
        replacement: String::from("  "),
    })
}

/// Produces a minimal outdent [`TextEdit`] removing up to two leading spaces or one tab.
pub fn outdent_block_edit(text: &str, tree: &BlockTree, block_idx: usize) -> Option<TextEdit> {
    if tree.grammar != DocumentGrammar::BulletOutliner {
        return None;
    }
    let block = tree.blocks.get(block_idx)?;
    let start = block.byte_range.start.0 as usize;
    let slice = text.get(start..)?;
    let remove = if slice.starts_with("  ") {
        2usize
    } else if slice.starts_with('\t') || slice.starts_with(' ') {
        1usize
    } else {
        return None;
    };
    Some(TextEdit {
        range: ByteOffset(start as u64)..ByteOffset((start + remove) as u64),
        replacement: String::new(),
    })
}

/// Cycles a block's leading task marker (`TODO -> DOING -> DONE -> TODO`).
pub fn toggle_task_edit(text: &str, tree: &BlockTree, block_idx: usize) -> Option<TextEdit> {
    let block = tree.blocks.get(block_idx)?;
    let marker = block.task_state?;
    let start = block.content_range.start.0 as usize;
    let end = (block.content_range.end.0 as usize).min(text.len());
    let body = text.get(start..end)?;
    let (_, len) = TaskMarker::parse_leading(body)?;
    Some(TextEdit {
        range: ByteOffset(start as u64)..ByteOffset((start + len) as u64),
        replacement: marker.next_cycle().as_keyword().to_owned(),
    })
}

/// Replaces only a block's editable body range without touching indentation or bullet syntax.
pub fn replace_block_body_edit(
    tree: &BlockTree,
    block_idx: usize,
    new_body: &str,
) -> Option<TextEdit> {
    let block = tree.blocks.get(block_idx)?;
    Some(TextEdit {
        range: block.content_range.clone(),
        replacement: new_body.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buffer::{RopeBuffer, TextBuffer};
    use proptest::prelude::*;

    #[test]
    fn bare_pages_outside_marked_vault_stays_prose_sections() {
        let doc = "- item one\n- item two\n";
        assert_eq!(
            detect_document_grammar("pages/index.md", false, doc),
            DocumentGrammar::ProseSections
        );
        let tree = parse_outliner("pages/index.md", false, doc);
        assert_eq!(tree.grammar, DocumentGrammar::ProseSections);
        assert!(indent_block_edit(&tree, 0).is_none());
    }

    #[test]
    fn sync_markers_and_plan_files_stay_prose_sections() {
        let sync_doc = "- bullet\n<!-- srx:sync:start:counts -->\n<!-- srx:sync:end:counts -->\n";
        assert_eq!(
            detect_document_grammar("pages/doc.md", true, sync_doc),
            DocumentGrammar::ProseSections
        );
        let plan_doc = "- task bullet\n";
        assert_eq!(
            detect_document_grammar("plan/tasks/t-01.md", true, plan_doc),
            DocumentGrammar::ProseSections
        );
    }

    #[test]
    fn bullet_outliner_parses_links_props_tasks_embeds_and_hierarchy() {
        let doc = "- TODO [#A] Review [[Architecture]] #design ((1111-2222)) {{embed-code src/lib.rs:10}} {{embed-thread thr-1}} {{embed-terminal build}}\n  id:: abc-123\n  owner:: sarvex\n  - Child note https://sharbh.dev\n";
        let tree = parse_outliner("journals/2026_12_26.md", true, doc);
        assert_eq!(tree.grammar, DocumentGrammar::BulletOutliner);
        assert!(!tree.raw_fallback);
        assert_eq!(tree.blocks.len(), 2);
        let b0 = &tree.blocks[0];
        assert_eq!(b0.depth, 0);
        assert_eq!(b0.parent, None);
        assert_eq!(b0.explicit_uuid.as_deref(), Some("abc-123"));
        assert_eq!(b0.task_state, Some(TaskMarker::Todo));
        assert_eq!(b0.priority, Some(1));
        assert!(
            b0.links
                .iter()
                .any(|l| l.kind == OutlinerLinkKind::Page && l.target == "Architecture")
        );
        assert!(
            b0.links
                .iter()
                .any(|l| l.kind == OutlinerLinkKind::Tag && l.target == "design")
        );
        assert!(
            b0.links
                .iter()
                .any(|l| l.kind == OutlinerLinkKind::Block && l.target == "1111-2222")
        );
        assert!(
            b0.spans
                .iter()
                .any(|s| matches!(s, InlineSpan::EmbedCode(v) if v == "src/lib.rs:10"))
        );
        assert!(
            b0.spans
                .iter()
                .any(|s| matches!(s, InlineSpan::EmbedThread(v) if v == "thr-1"))
        );
        assert!(
            b0.spans
                .iter()
                .any(|s| matches!(s, InlineSpan::EmbedTerminal(v) if v == "build"))
        );
        assert_eq!(tree.blocks[1].depth, 1);
        assert_eq!(tree.blocks[1].parent, Some(0));

        assert!(matches!(
            live_preview_for_block(doc, b0, true, false),
            BlockPreview::Raw(_)
        ));
        assert!(matches!(
            live_preview_for_block(doc, b0, false, false),
            BlockPreview::Rendered(_)
        ));
    }

    #[test]
    fn raw_fallback_triggers_above_600_kib() {
        let oversized = "- a\n".repeat((MAX_OUTLINER_BYTES / 4) + 16);
        assert!(oversized.len() > MAX_OUTLINER_BYTES);
        let tree = parse_outliner("journals/2026_12_26.md", true, &oversized);
        assert!(tree.raw_fallback);
        assert!(tree.blocks.is_empty());
    }

    #[test]
    fn slug_and_url_safety_guards_reject_traversal_reserved_and_unsafe_schemes() {
        assert_eq!(
            normalize_page_slug("My Note").ok().as_deref(),
            Some("my note")
        );
        assert!(normalize_page_slug("../etc/passwd").is_err());
        assert!(normalize_page_slug("foo/bar").is_err());
        assert!(normalize_page_slug("CON").is_err());
        assert!(normalize_page_slug("nul.md").is_err());
        assert!(is_safe_property_url("https://sharbh.dev"));
        assert!(is_safe_property_url("http://localhost:3000"));
        assert!(!is_safe_property_url("javascript:alert(1)"));
        assert!(!is_safe_property_url("file:///etc/passwd"));
        assert!(!is_safe_property_url("data:text/html,hi"));
    }

    #[test]
    fn task_toggle_and_indent_outdent_produce_exact_edits() {
        let doc = "- TODO Ship core\n";
        let tree = parse_outliner("journals/2026_12_26.md", true, doc);
        let mut buf = RopeBuffer::from_str(doc);
        let Some(toggle) = toggle_task_edit(doc, &tree, 0) else {
            panic!("missing toggle edit");
        };
        assert!(buf.apply_batch(buf.rev(), &[toggle]).is_ok());
        assert_eq!(
            buf.slice_utf8(ByteOffset(0)..buf.len_bytes())
                .unwrap_or_default(),
            "- DOING Ship core\n"
        );

        let Some(indent) = indent_block_edit(&tree, 0) else {
            panic!("missing indent edit");
        };
        let mut buf2 = RopeBuffer::from_str(doc);
        assert!(buf2.apply_batch(buf2.rev(), &[indent]).is_ok());
        let indented = buf2
            .slice_utf8(ByteOffset(0)..buf2.len_bytes())
            .unwrap_or_default();
        assert_eq!(indented, "  - TODO Ship core\n");

        let tree2 = parse_outliner("journals/2026_12_26.md", true, &indented);
        let Some(outdent) = outdent_block_edit(&indented, &tree2, 0) else {
            panic!("missing outdent edit");
        };
        assert!(buf2.apply_batch(buf2.rev(), &[outdent]).is_ok());
        assert_eq!(
            buf2.slice_utf8(ByteOffset(0)..buf2.len_bytes())
                .unwrap_or_default(),
            doc
        );
    }

    proptest! {
        #[test]
        fn prose_body_replace_preserves_surrounding_lines(
            prefix in "[a-zA-Z0-9😀]{1,12}",
            body in "[a-zA-Z0-9 🚀]{1,24}",
            next in "[a-zA-Z0-9 ]{0,12}",
        ) {
            let doc = format!("{prefix}\n{next}\n");
            let tree = parse_outliner("README.md", false, &doc);
            if let Some(edit) = replace_block_body_edit(&tree, 0, &body) {
                let mut buf = RopeBuffer::from_str(&doc);
                prop_assert!(buf.apply_batch(buf.rev(), &[edit]).is_ok());
                let updated = buf
                    .slice_utf8(ByteOffset(0)..buf.len_bytes())
                    .unwrap_or_default();
                let expected_suffix = format!("\n{next}\n");
                prop_assert!(updated.contains(&body));
                prop_assert!(updated.ends_with(&expected_suffix));
            }
        }
    }

    #[test]
    fn org_outliner_parses_headlines_drawers_links_tags_and_passive_src() {
        let org = "#+TITLE: Architecture Notes\n* TODO [#A] Core Design :rust:arch:\n:PROPERTIES:\n:ID: org-uuid-1\n:OWNER: sarvex\n:END:\nSee [[file:specs/proto.org][Proto Spec]] and ((1111-2222)).\n#+BEGIN_SRC sh\nrm -rf / # never executed\n#+END_SRC\n** DONE Subtask\n";
        assert_eq!(
            detect_document_grammar("pages/arch.org", false, org),
            DocumentGrammar::ProseSections
        );
        let tree = parse_outliner("pages/arch.org", true, org);
        assert_eq!(tree.grammar, DocumentGrammar::OrgOutliner);
        assert!(!tree.raw_fallback);
        assert_eq!(tree.blocks.len(), 3);
        let h1 = &tree.blocks[1];
        assert_eq!(h1.depth, 0);
        assert_eq!(h1.task_state, Some(TaskMarker::Todo));
        assert_eq!(h1.priority, Some(1));
        assert_eq!(h1.explicit_uuid.as_deref(), Some("org-uuid-1"));
        assert!(
            h1.properties
                .iter()
                .any(|p| p.key == "owner" && p.value == "sarvex")
        );
        assert!(
            h1.links
                .iter()
                .any(|l| l.kind == OutlinerLinkKind::Tag && l.target == "rust")
        );
        assert!(
            h1.links
                .iter()
                .any(|l| l.kind == OutlinerLinkKind::Page && l.target == "proto")
        );
        let h2 = &tree.blocks[2];
        assert_eq!(h2.depth, 1);
        assert_eq!(h2.parent, Some(1));
        assert_eq!(h2.task_state, Some(TaskMarker::Done));

        let big = "* item\n".repeat((MAX_OUTLINER_BYTES / 7) + 16);
        let big_tree = parse_outliner("pages/big.org", true, &big);
        assert_eq!(big_tree.grammar, DocumentGrammar::OrgOutliner);
        assert!(big_tree.raw_fallback);
    }
}
