//! Pure-Rust, `wasm32`-clean text display width, tab expansion, UTF-16 offsets, and overflow packing.

use serde::{Deserialize, Serialize};

/// Returns the terminal cell width (`0`, `1`, or `2`) for one Unicode scalar value.
#[must_use]
pub const fn char_display_width(ch: char) -> usize {
    let cp = ch as u32;
    if matches!(
        cp,
        0x00..=0x1F
            | 0x7F..=0x9F
            | 0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x206F
            | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0xFEFF
            | 0xE0100..=0xE01EF
    ) {
        return 0;
    }
    if matches!(
        cp,
        0x1100..=0x115F
            | 0x2329..=0x232A
            | 0x2600..=0x27BF
            | 0x2E80..=0x303E
            | 0x3040..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1FAFF
            | 0x20000..=0x3FFFD
    ) {
        return 2;
    }
    1
}

/// Returns the total terminal cell width of `s`.
#[must_use]
pub fn display_cell_width(s: &str) -> usize {
    s.chars().map(char_display_width).sum()
}

/// Truncates `s` so its total cell width does not exceed `max_cols`.
#[must_use]
pub fn truncate_to_display_width(s: &str, max_cols: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    for ch in s.chars() {
        let w = char_display_width(ch);
        if used.saturating_add(w) > max_cols {
            break;
        }
        out.push(ch);
        used = used.saturating_add(w);
    }
    out
}

/// Expands `\t` characters to spaces aligned to `tab_width.max(1)` by display column.
#[must_use]
pub fn expand_tabs(s: &str, tab_width: usize) -> String {
    let tw = tab_width.max(1);
    let mut out = String::with_capacity(s.len());
    let mut col = 0usize;
    for ch in s.chars() {
        if ch == '\t' {
            let spaces = tw - (col % tw);
            for _ in 0..spaces {
                out.push(' ');
            }
            col = col.saturating_add(spaces);
        } else if ch == '\n' {
            out.push('\n');
            col = 0;
        } else {
            out.push(ch);
            col = col.saturating_add(char_display_width(ch));
        }
    }
    out
}

/// Returns the length of `s` measured in UTF-16 code units.
#[must_use]
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Converts a UTF-16 code-unit offset into a clamped UTF-8 byte offset on a char boundary.
#[must_use]
pub fn utf16_to_byte_offset(s: &str, utf16_offset: usize) -> usize {
    let mut seen_u16 = 0usize;
    for (byte_idx, ch) in s.char_indices() {
        if seen_u16 >= utf16_offset {
            return byte_idx;
        }
        let next_u16 = seen_u16.saturating_add(ch.len_utf16());
        if next_u16 > utf16_offset {
            return byte_idx;
        }
        seen_u16 = next_u16;
    }
    s.len()
}

/// Converts a UTF-8 byte offset into a UTF-16 code-unit offset.
#[must_use]
pub fn byte_to_utf16_offset(s: &str, byte_offset: usize) -> usize {
    let mut clamped = byte_offset.min(s.len());
    while clamped > 0 && !s.is_char_boundary(clamped) {
        clamped -= 1;
    }
    s[..clamped].encode_utf16().count()
}

/// Describes one bar item for priority-based overflow packing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverflowBarItem {
    pub id: &'static str,
    pub min_width_px: u32,
    pub priority: u8,
}

/// Result returned by [`pack_overflow_bar`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverflowBarResult {
    pub visible_indices: Vec<usize>,
    pub overflow_indices: Vec<usize>,
    pub used_width_px: u32,
}

/// Packs items into `budget_px` by ascending `priority` (lower packs first).
///
/// Returned index lists remain sorted in original visual order.
#[must_use]
pub fn pack_overflow_bar(
    budget_px: u32,
    gap_px: u32,
    items: &[OverflowBarItem],
) -> OverflowBarResult {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&idx| (items[idx].priority, idx));

    let mut visible = vec![false; items.len()];
    let mut used = 0u32;
    let mut visible_count = 0usize;

    for idx in order {
        let gap = if visible_count == 0 { 0 } else { gap_px };
        let candidate = used
            .saturating_add(gap)
            .saturating_add(items[idx].min_width_px);
        if candidate <= budget_px {
            visible[idx] = true;
            used = candidate;
            visible_count += 1;
        }
    }

    let mut visible_indices = Vec::with_capacity(visible_count);
    let mut overflow_indices = Vec::with_capacity(items.len().saturating_sub(visible_count));
    for (idx, is_vis) in visible.into_iter().enumerate() {
        if is_vis {
            visible_indices.push(idx);
        } else {
            overflow_indices.push(idx);
        }
    }

    OverflowBarResult {
        visible_indices,
        overflow_indices,
        used_width_px: used,
    }
}
