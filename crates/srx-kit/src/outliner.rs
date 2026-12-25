//! Unconditional `wasm32`-clean Outliner DTOs and view models (zero `srx-editor` linkage).

use serde::{Deserialize, Serialize};
use srx_proto::GraphNeighborsResp;

/// Maximum references retained in the `BlockStack` right-drawer stack.
pub const MAX_BLOCK_STACK_REFS: usize = 32;

/// Action requested through a cross-surface `OutlinerFrameRequest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlinerFrameAction {
    OpenJournal,
    OpenPage,
    Query,
    Backlinks,
    Neighbors,
    AppendBlock,
    PatchBlock,
}

/// Cross-surface Outliner request DTO (`srx-web`, `srx-mobile`, `srx-ui`, `srx-tui`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutlinerFrameRequest {
    pub vault_root: String,
    pub action: OutlinerFrameAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query_expr: Option<String>,
    #[serde(default)]
    pub include_unlinked: bool,
    #[serde(default)]
    pub depth: u8,
    #[serde(default)]
    pub limit: u32,
}

/// Cross-surface Outliner summary response DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutlinerFrameResponse {
    pub graph_rev: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rel_path: Option<String>,
    pub blocks_rendered: u32,
    pub backlink_count: u32,
    pub neighbor_count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<String>,
}

/// One pinned reference card inside `ToolId::BlockStack`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockStackRef {
    pub slug: String,
    pub rel_path: String,
    pub ord: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explicit_uuid: Option<String>,
    pub title: String,
    pub preview_redacted: String,
}

/// Ordered, deduplicated `BlockStack` drawer state bounded by [`MAX_BLOCK_STACK_REFS`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockStackState {
    pub refs: Vec<BlockStackRef>,
}

impl BlockStackState {
    /// Creates an empty `BlockStack` state.
    pub const fn new() -> Self {
        Self { refs: Vec::new() }
    }

    /// Inserts `item` at the top, deduplicating by `(slug, ord)` and capping length.
    pub fn push_dedup(&mut self, item: BlockStackRef) {
        self.refs
            .retain(|r| !(r.slug == item.slug && r.ord == item.ord));
        self.refs.insert(0, item);
        if self.refs.len() > MAX_BLOCK_STACK_REFS {
            self.refs.truncate(MAX_BLOCK_STACK_REFS);
        }
    }

    /// Removes the card at `idx` if present.
    pub fn remove(&mut self, idx: usize) -> Option<BlockStackRef> {
        if idx < self.refs.len() {
            Some(self.refs.remove(idx))
        } else {
            None
        }
    }

    /// Moves card `idx` one slot closer to the top.
    pub fn move_up(&mut self, idx: usize) -> bool {
        if idx > 0 && idx < self.refs.len() {
            self.refs.swap(idx, idx - 1);
            true
        } else {
            false
        }
    }

    /// Moves card `idx` one slot closer to the bottom.
    pub fn move_down(&mut self, idx: usize) -> bool {
        if idx + 1 < self.refs.len() {
            self.refs.swap(idx, idx + 1);
            true
        } else {
            false
        }
    }
}

/// One node rendered inside the 1–2 hop neighbor explorer tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeighborTreeNode {
    pub slug: String,
    pub title: String,
    pub hop: u8,
    pub grammar: u8,
}

/// One directed edge rendered inside the 1–2 hop neighbor explorer tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeighborTreeEdge {
    pub src_slug: String,
    pub dst_slug: String,
    pub kind: String,
}

/// Cross-surface 1–2 hop neighbor explorer tree model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeighborTreeModel {
    pub center_slug: String,
    pub max_depth: u8,
    pub nodes: Vec<NeighborTreeNode>,
    pub edges: Vec<NeighborTreeEdge>,
    pub truncated: bool,
}

impl NeighborTreeModel {
    /// Converts a daemon `GraphNeighborsResp` into a surface-ready tree model.
    pub fn from_proto(
        resp: &GraphNeighborsResp,
        center_slug: impl Into<String>,
        max_depth: u8,
    ) -> Self {
        Self {
            center_slug: center_slug.into(),
            max_depth: max_depth.clamp(1, 2),
            nodes: resp
                .nodes
                .iter()
                .map(|n| NeighborTreeNode {
                    slug: n.slug.clone(),
                    title: n.title.clone(),
                    hop: n.hop,
                    grammar: n.grammar,
                })
                .collect(),
            edges: resp
                .edges
                .iter()
                .map(|e| NeighborTreeEdge {
                    src_slug: e.src_slug.clone(),
                    dst_slug: e.dst_slug.clone(),
                    kind: e.kind.clone(),
                })
                .collect(),
            truncated: resp.has_more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outliner_dtos_round_trip_and_deny_unknown_fields() {
        let req = OutlinerFrameRequest {
            vault_root: "/vault".to_owned(),
            action: OutlinerFrameAction::Query,
            target: None,
            query_expr: Some("{{query (task TODO)}}".to_owned()),
            include_unlinked: false,
            depth: 1,
            limit: 50,
        };
        let encoded = serde_json::to_string(&req).unwrap_or_default();
        assert!(!encoded.contains("target"));
        assert_eq!(
            serde_json::from_str::<OutlinerFrameRequest>(&encoded).ok(),
            Some(req)
        );
        let bad = r#"{"vault_root":"/v","action":"open_journal","extra":1}"#;
        assert!(serde_json::from_str::<OutlinerFrameRequest>(bad).is_err());

        let resp = OutlinerFrameResponse {
            graph_rev: 9,
            active_slug: Some("daily".to_owned()),
            rel_path: Some("journals/2026_12_26.md".to_owned()),
            blocks_rendered: 12,
            backlink_count: 3,
            neighbor_count: 4,
            diagnostic: None,
        };
        let resp_json = serde_json::to_string(&resp).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<OutlinerFrameResponse>(&resp_json).ok(),
            Some(resp)
        );
    }

    #[test]
    fn block_stack_state_deduplicates_reorders_and_bounds() {
        let mut stack = BlockStackState::new();
        for idx in 0..(MAX_BLOCK_STACK_REFS + 5) {
            stack.push_dedup(BlockStackRef {
                slug: format!("p{idx}"),
                rel_path: format!("pages/p{idx}.md"),
                ord: 0,
                explicit_uuid: None,
                title: format!("Page {idx}"),
                preview_redacted: "body".to_owned(),
            });
        }
        assert_eq!(stack.refs.len(), MAX_BLOCK_STACK_REFS);
        assert_eq!(stack.refs[0].slug, format!("p{}", MAX_BLOCK_STACK_REFS + 4));

        let dup = stack.refs[3].clone();
        let dup_slug = dup.slug.clone();
        stack.push_dedup(dup);
        assert_eq!(stack.refs.len(), MAX_BLOCK_STACK_REFS);
        assert_eq!(stack.refs[0].slug, dup_slug);

        assert!(stack.move_down(0));
        assert_eq!(stack.refs[1].slug, dup_slug);
        assert!(stack.move_up(1));
        assert_eq!(stack.refs[0].slug, dup_slug);
        assert!(stack.remove(0).is_some());
        assert_eq!(stack.refs.len(), MAX_BLOCK_STACK_REFS - 1);
    }
}
