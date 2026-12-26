//! Renderer-agnostic headless widget state models (`design/reliability.md` Phase 2A).

use serde::{Deserialize, Serialize};

/// Maximum nodes held by a [`VirtualTreeModel`].
pub const MAX_TREE_NODES: usize = 50_000;

/// Maximum visual indentation depth for tree rows.
pub const MAX_TREE_INDENT_DEPTH: u8 = 8;

/// Headless text-input model with UTF-8 char-boundary safe cursor operations.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextInputModel {
    pub text: String,
    pub cursor_byte: usize,
    pub selection_anchor_byte: Option<usize>,
    pub scroll_x_cols: usize,
    pub multiline: bool,
}

impl TextInputModel {
    /// Creates an empty text-input model.
    #[must_use]
    pub const fn new(multiline: bool) -> Self {
        Self {
            text: String::new(),
            cursor_byte: 0,
            selection_anchor_byte: None,
            scroll_x_cols: 0,
            multiline,
        }
    }

    /// Clamps `cursor_byte` and `selection_anchor_byte` onto valid UTF-8 char boundaries.
    pub fn clamp_cursor(&mut self) {
        self.cursor_byte = clamp_char_boundary(&self.text, self.cursor_byte);
        if let Some(anchor) = self.selection_anchor_byte {
            self.selection_anchor_byte = Some(clamp_char_boundary(&self.text, anchor));
        }
    }

    /// Inserts `input` at the cursor (stripping `\r`/`\n` when `!self.multiline`).
    pub fn insert_str(&mut self, input: &str) {
        self.clamp_cursor();
        let filtered: String = if self.multiline {
            input.to_owned()
        } else {
            input.chars().filter(|&c| c != '\n' && c != '\r').collect()
        };
        if filtered.is_empty() {
            return;
        }
        self.text.insert_str(self.cursor_byte, &filtered);
        self.cursor_byte = self.cursor_byte.saturating_add(filtered.len());
        self.selection_anchor_byte = None;
    }

    /// Deletes one Unicode scalar before the cursor.
    pub fn backspace(&mut self) {
        self.clamp_cursor();
        if self.cursor_byte == 0 {
            return;
        }
        let prev = prev_char_boundary(&self.text, self.cursor_byte);
        self.text.drain(prev..self.cursor_byte);
        self.cursor_byte = prev;
        self.selection_anchor_byte = None;
    }

    /// Moves the cursor left by one Unicode scalar.
    pub fn move_left(&mut self) {
        self.clamp_cursor();
        self.cursor_byte = prev_char_boundary(&self.text, self.cursor_byte);
        self.selection_anchor_byte = None;
    }

    /// Moves the cursor right by one Unicode scalar.
    pub fn move_right(&mut self) {
        self.clamp_cursor();
        if self.cursor_byte >= self.text.len() {
            return;
        }
        if let Some(ch) = self.text[self.cursor_byte..].chars().next() {
            self.cursor_byte = self.cursor_byte.saturating_add(ch.len_utf8());
        }
        self.selection_anchor_byte = None;
    }
}

fn clamp_char_boundary(s: &str, byte_idx: usize) -> usize {
    let mut out = byte_idx.min(s.len());
    while out > 0 && !s.is_char_boundary(out) {
        out -= 1;
    }
    out
}

fn prev_char_boundary(s: &str, byte_idx: usize) -> usize {
    let mut out = clamp_char_boundary(s, byte_idx);
    if out == 0 {
        return 0;
    }
    out -= 1;
    while out > 0 && !s.is_char_boundary(out) {
        out -= 1;
    }
    out
}

/// Single flattened row entry inside a [`VirtualTreeModel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualTreeNode {
    pub id: String,
    pub depth: u8,
    pub expandable: bool,
    pub expanded: bool,
}

/// Bounded virtualized tree model capped at [`MAX_TREE_NODES`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VirtualTreeModel {
    pub nodes: Vec<VirtualTreeNode>,
}

impl VirtualTreeModel {
    /// Creates an empty virtual tree model.
    #[must_use]
    pub const fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Clamps visual indentation depth to [`MAX_TREE_INDENT_DEPTH`].
    #[must_use]
    pub const fn clamped_depth(depth: u8) -> u8 {
        if depth > MAX_TREE_INDENT_DEPTH {
            MAX_TREE_INDENT_DEPTH
        } else {
            depth
        }
    }

    /// Appends `node`, returning `false` when [`MAX_TREE_NODES`] has been reached.
    pub fn push_node(&mut self, mut node: VirtualTreeNode) -> bool {
        if self.nodes.len() >= MAX_TREE_NODES {
            return false;
        }
        node.depth = Self::clamped_depth(node.depth);
        self.nodes.push(node);
        true
    }

    /// Returns the visible slice starting at `scroll_row` for `viewport_rows`.
    #[must_use]
    pub fn visible_slice(&self, scroll_row: usize, viewport_rows: usize) -> &[VirtualTreeNode] {
        let start = scroll_row.min(self.nodes.len());
        let end = start.saturating_add(viewport_rows).min(self.nodes.len());
        &self.nodes[start..end]
    }
}

/// Clamped centered modal rectangle returned by [`ModalLayoutModel::clamp_to_viewport`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModalRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub scrollable: bool,
}

/// Viewport-clamping layout specification for modal dialogs and popovers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModalLayoutModel {
    pub desired_w: u32,
    pub desired_h: u32,
    pub margin_px: u32,
    pub dismissible_by_scrim: bool,
}

impl ModalLayoutModel {
    /// Clamps the modal inside `(viewport_w, viewport_h)` while leaving `margin_px` on each side.
    #[must_use]
    pub fn clamp_to_viewport(&self, viewport_w: u32, viewport_h: u32) -> ModalRect {
        let max_w = viewport_w.saturating_sub(self.margin_px.saturating_mul(2));
        let max_h = viewport_h.saturating_sub(self.margin_px.saturating_mul(2));
        let width = self.desired_w.min(max_w);
        let height = self.desired_h.min(max_h);
        let scrollable = self.desired_h > max_h;
        let x = viewport_w.saturating_sub(width) / 2;
        let y = viewport_h.saturating_sub(height) / 2;
        ModalRect {
            x,
            y,
            width,
            height,
            scrollable,
        }
    }
}
