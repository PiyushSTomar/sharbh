//! Unconditional, `wasm32`-clean default shell and unified tool contracts (`design/workbench.md` Wave 3).
//!
//! This module stays outside `#[cfg(feature = "editor")]` so `srx-mobile` (`default-features = false`),
//! `srx-web` (`wasm32`), `srx-tui`, `srx-ui`, and TV kiosks share identical region, tool, and layout types.

use serde::{Deserialize, Serialize};

use crate::{PaneId, PaneKind};

/// Base ID for [`PartRegion`] panes; IDs stay disjoint from [`crate::LayoutTree`] (`1..=4`).
pub const PART_PANE_ID_BASE: u64 = 0xFFFF_0000_0000_0000;

/// Number of concrete workbench regions managed by the shell.
pub const PART_REGION_COUNT: usize = 6;

/// Canonical landmark regions managed by the shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PartRegion {
    TopBar,
    WorkspaceRail,
    MainStage,
    DiffDrawer,
    TerminalDock,
    StatusBar,
}

impl PartRegion {
    /// All six workbench regions in deterministic focus order.
    pub const ALL: [PartRegion; PART_REGION_COUNT] = [
        Self::TopBar,
        Self::WorkspaceRail,
        Self::MainStage,
        Self::DiffDrawer,
        Self::TerminalDock,
        Self::StatusBar,
    ];

    /// Wave 3 alias for the right-hand contextual tool drawer (`DiffDrawer` slot).
    pub const TOOL_DRAWER: Self = Self::DiffDrawer;

    /// Returns `true` when this region represents the right-hand tool drawer.
    pub const fn is_tool_drawer(self) -> bool {
        matches!(self, Self::DiffDrawer)
    }

    /// Returns the fixed slot index (`0..6`) for this region.
    pub const fn slot_index(self) -> usize {
        match self {
            Self::TopBar => 0,
            Self::WorkspaceRail => 1,
            Self::MainStage => 2,
            Self::DiffDrawer => 3,
            Self::TerminalDock => 4,
            Self::StatusBar => 5,
        }
    }

    /// Returns the disjoint [`PaneId`] for this workbench region.
    pub const fn pane_id(self) -> PaneId {
        PaneId(PART_PANE_ID_BASE + self.slot_index() as u64)
    }

    /// Returns the numeric node ID for accessibility.
    pub const fn node_id(self) -> u64 {
        self.pane_id().0
    }

    /// Returns the short landmark label for assistive technologies.
    pub const fn label(self) -> &'static str {
        match self {
            Self::TopBar => "Top bar",
            Self::WorkspaceRail => "Workspace rail",
            Self::MainStage => "Main stage",
            Self::DiffDrawer => "Diff drawer",
            Self::TerminalDock => "Terminal dock",
            Self::StatusBar => "Status bar",
        }
    }

    /// Maps this region to a [`PaneKind`] for render-guard metrics.
    pub const fn default_pane_kind(self) -> PaneKind {
        match self {
            Self::TopBar => PaneKind::LiveInbox,
            Self::WorkspaceRail => PaneKind::SubagentTree,
            Self::MainStage => PaneKind::Editor,
            Self::DiffDrawer => PaneKind::DiffReview,
            Self::TerminalDock => PaneKind::Terminal,
            Self::StatusBar => PaneKind::ThreadTimeline,
        }
    }
}

/// Canonical user-facing internal tool identifiers (`design/workbench.md` Wave 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolId {
    OpenFile,
    Review,
    Terminal,
    Browser,
    Media,
    Plugins,
    BackgroundTasks,
    BlockStack,
}

/// Canonical orthogonal mount location for a [`ToolId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolMountRegion {
    MainStageEditor,
    RightToolDrawer,
    BottomTerminalDock,
}

impl ToolId {
    /// Returns the canonical serialized slug for this tool.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::OpenFile => "open_file",
            Self::Review => "review",
            Self::Terminal => "terminal",
            Self::Browser => "browser",
            Self::Media => "media",
            Self::Plugins => "plugins",
            Self::BackgroundTasks => "background_tasks",
            Self::BlockStack => "block_stack",
        }
    }

    /// Returns the orthogonal shell mount region for this tool.
    pub const fn mount_region(self) -> ToolMountRegion {
        match self {
            Self::OpenFile => ToolMountRegion::MainStageEditor,
            Self::Terminal => ToolMountRegion::BottomTerminalDock,
            Self::Review
            | Self::Browser
            | Self::Media
            | Self::Plugins
            | Self::BackgroundTasks
            | Self::BlockStack => ToolMountRegion::RightToolDrawer,
        }
    }

    /// Maps legacy `inspector_tab`, `bottom_drawer_tab`, or tool slugs onto [`ToolId`].
    pub fn from_legacy_slug(slug: &str) -> Option<Self> {
        match slug {
            "open_file" | "file" | "files" | "code" | "editor" => Some(Self::OpenFile),
            "review" | "diff" => Some(Self::Review),
            "terminal" | "pty" => Some(Self::Terminal),
            "browser" | "preview" | "preview_browser" => Some(Self::Browser),
            "media" => Some(Self::Media),
            "plugins" => Some(Self::Plugins),
            "background_tasks" | "tasks" | "processes" | "schedules" | "agents" | "subagents"
            | "runs" => Some(Self::BackgroundTasks),
            "block_stack" | "blockstack" | "right_sidebar" => Some(Self::BlockStack),
            _ => None,
        }
    }
}

/// Passive numeric attention counters rendered in `TopBar` badges (`0 Hz` when dormant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolBadgeCounts {
    pub active_tasks: u16,
    pub failed_tasks: u16,
    pub unread_review_hunks: u16,
    pub failed_terminals: u16,
    pub pending_approvals: u16,
}

impl ToolBadgeCounts {
    /// Returns the total attention count across active badge categories.
    pub const fn total_attention(&self) -> u32 {
        self.failed_tasks as u32
            + self.unread_review_hunks as u32
            + self.failed_terminals as u32
            + self.pending_approvals as u32
    }
}

/// Maximum number of retained focus frames in [`FocusRestoreStack`].
pub const MAX_FOCUS_RESTORE_DEPTH: usize = 8;

/// Saved focus target captured before opening a modal, palette, or drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocusFrame {
    pub region: PartRegion,
    pub drawer_tool: Option<ToolId>,
    pub focus_token: u32,
}

impl FocusFrame {
    /// Default fallback frame when the stack is empty or all entries are stale.
    pub const MAIN_STAGE_DEFAULT: Self = Self {
        region: PartRegion::MainStage,
        drawer_tool: None,
        focus_token: 0,
    };
}

/// Bounded focus-restore stack that drops oldest frames on overflow and skips stale entries on pop.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusRestoreStack {
    frames: Vec<FocusFrame>,
}

impl FocusRestoreStack {
    /// Creates an empty focus-restore stack.
    pub const fn new() -> Self {
        Self { frames: Vec::new() }
    }

    /// Returns the number of saved focus frames.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Returns `true` when no focus frames are saved.
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Clears all saved focus frames.
    pub fn clear(&mut self) {
        self.frames.clear();
    }

    /// Pushes `frame`, dropping the oldest entry when depth exceeds [`MAX_FOCUS_RESTORE_DEPTH`].
    pub fn push(&mut self, frame: FocusFrame) {
        if self.frames.len() >= MAX_FOCUS_RESTORE_DEPTH {
            let overflow = self.frames.len() - MAX_FOCUS_RESTORE_DEPTH + 1;
            self.frames.drain(0..overflow);
        }
        self.frames.push(frame);
    }

    /// Pops frames until `is_valid` accepts one, or returns [`FocusFrame::MAIN_STAGE_DEFAULT`].
    pub fn pop_valid<F>(&mut self, mut is_valid: F) -> FocusFrame
    where
        F: FnMut(&FocusFrame) -> bool,
    {
        while let Some(frame) = self.frames.pop() {
            if is_valid(&frame) {
                return frame;
            }
        }
        FocusFrame::MAIN_STAGE_DEFAULT
    }
}

/// Schema version for additive `workbench-layout.v2.json`.
pub const WORKBENCH_LAYOUT_V2_SCHEMA: u32 = 2;

/// Maximum persisted byte size for `workbench-layout.v2.json` (`16 KiB`).
pub const MAX_WORKBENCH_LAYOUT_V2_BYTES: usize = 16 * 1024;

/// Clamping bounds and defaults for `workbench-layout.v2.json`.
pub const MIN_RAIL_WIDTH_PX: u16 = 160;
pub const MAX_RAIL_WIDTH_PX: u16 = 480;
pub const DEFAULT_RAIL_WIDTH_PX: u16 = 240;

pub const MIN_DRAWER_WIDTH_PX: u16 = 240;
pub const MAX_DRAWER_WIDTH_PX: u16 = 720;
pub const DEFAULT_DRAWER_WIDTH_PX: u16 = 380;

pub const MIN_TERMINAL_HEIGHT_PX: u16 = 120;
pub const MAX_TERMINAL_HEIGHT_PX: u16 = 600;
pub const DEFAULT_TERMINAL_HEIGHT_PX: u16 = 240;

/// Canonical desktop dock budget constants (`design/reliability.md` Phase 2A).
pub const DESKTOP_MIN_RAIL_WIDTH_PX: u32 = 180;
pub const DESKTOP_MAX_RAIL_WIDTH_PX: u32 = 420;
pub const DESKTOP_DEFAULT_RAIL_WIDTH_PX: u32 = 248;

pub const DESKTOP_MIN_INSPECTOR_WIDTH_PX: u32 = 240;
pub const DESKTOP_MAX_INSPECTOR_WIDTH_PX: u32 = 520;
pub const DESKTOP_DEFAULT_INSPECTOR_WIDTH_PX: u32 = 328;

pub const MIN_CENTER_STAGE_WIDTH_PX: u32 = 320;

/// Read-only projection of legacy `workbench-layout.v1.json` fields used for `v1 -> v2` migration.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyWorkbenchV1Snapshot {
    pub rail_open: Option<bool>,
    pub rail_width_px: Option<u16>,
    pub drawer_width_px: Option<u16>,
    pub last_drawer_slug: Option<String>,
    pub terminal_height_px: Option<u16>,
    pub ide_full: Option<bool>,
}

/// Read-only projection of legacy `ui-state.v1.json` fields used for `v1 -> v2` migration.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LegacyUiV1Snapshot {
    pub rail_open: Option<bool>,
    pub last_inspector_slug: Option<String>,
    pub last_bottom_slug: Option<String>,
    pub ide_full: Option<bool>,
}

/// Additive `workbench-layout.v2.json` layout state (`ui-state.v1.json` and `workbench-layout.v1.json` remain immutable).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkbenchLayoutV2 {
    pub schema_ver: u32,
    pub rail_open: bool,
    pub rail_width_px: u16,
    pub drawer_open: bool,
    pub drawer_width_px: u16,
    pub last_drawer_tool: Option<ToolId>,
    pub terminal_open: bool,
    pub terminal_height_px: u16,
    pub ide_full: bool,
}

impl Default for WorkbenchLayoutV2 {
    fn default() -> Self {
        Self {
            schema_ver: WORKBENCH_LAYOUT_V2_SCHEMA,
            rail_open: true,
            rail_width_px: DEFAULT_RAIL_WIDTH_PX,
            drawer_open: false,
            drawer_width_px: DEFAULT_DRAWER_WIDTH_PX,
            last_drawer_tool: None,
            terminal_open: false,
            terminal_height_px: DEFAULT_TERMINAL_HEIGHT_PX,
            ide_full: false,
        }
    }
}

impl WorkbenchLayoutV2 {
    /// Clamps dimensions to valid bounds and forces closed drawers for cold start.
    pub fn normalized_for_cold_start(&self) -> Self {
        Self {
            schema_ver: WORKBENCH_LAYOUT_V2_SCHEMA,
            rail_open: self.rail_open,
            rail_width_px: self
                .rail_width_px
                .clamp(MIN_RAIL_WIDTH_PX, MAX_RAIL_WIDTH_PX),
            drawer_open: false,
            drawer_width_px: self
                .drawer_width_px
                .clamp(MIN_DRAWER_WIDTH_PX, MAX_DRAWER_WIDTH_PX),
            last_drawer_tool: self
                .last_drawer_tool
                .filter(|tool| matches!(tool.mount_region(), ToolMountRegion::RightToolDrawer)),
            terminal_open: false,
            terminal_height_px: self
                .terminal_height_px
                .clamp(MIN_TERMINAL_HEIGHT_PX, MAX_TERMINAL_HEIGHT_PX),
            ide_full: self.ide_full,
        }
    }

    /// Migrates read-only `v1` snapshots into `v2`; `workbench_v1` takes precedence over `ui_v1`.
    pub fn migrate_from_v1(
        workbench_v1: Option<&LegacyWorkbenchV1Snapshot>,
        ui_v1: Option<&LegacyUiV1Snapshot>,
    ) -> Self {
        let mut out = Self::default();
        if let Some(ui) = ui_v1 {
            if let Some(open) = ui.rail_open {
                out.rail_open = open;
            }
            if let Some(full) = ui.ide_full {
                out.ide_full = full;
            }
            if let Some(tool) = drawer_tool_from_slug(ui.last_inspector_slug.as_deref()) {
                out.last_drawer_tool = Some(tool);
            } else if let Some(tool) = drawer_tool_from_slug(ui.last_bottom_slug.as_deref()) {
                out.last_drawer_tool = Some(tool);
            }
        }
        if let Some(wb) = workbench_v1 {
            if let Some(open) = wb.rail_open {
                out.rail_open = open;
            }
            if let Some(w) = wb.rail_width_px {
                out.rail_width_px = w;
            }
            if let Some(w) = wb.drawer_width_px {
                out.drawer_width_px = w;
            }
            if let Some(h) = wb.terminal_height_px {
                out.terminal_height_px = h;
            }
            if let Some(full) = wb.ide_full {
                out.ide_full = full;
            }
            if let Some(tool) = drawer_tool_from_slug(wb.last_drawer_slug.as_deref()) {
                out.last_drawer_tool = Some(tool);
            }
        }
        out.normalized_for_cold_start()
    }
}

fn drawer_tool_from_slug(slug: Option<&str>) -> Option<ToolId> {
    slug.and_then(ToolId::from_legacy_slug)
        .filter(|tool| tool.mount_region() == ToolMountRegion::RightToolDrawer)
}

/// Capability grade for one `(surface, tool)` pair across Sharbh surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToolCapability {
    Native,
    OutOfProcess,
    SsrFragment,
    TextFallback,
    ReadOnlyTile,
    Unavailable,
}

/// Client surface taxonomy for the six-surface tool capability matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SurfaceToolKind {
    Desktop,
    Mobile,
    Tablet,
    Web,
    Tui,
    TvKiosk,
}

/// Resolves the canonical capability grade for `(surface, tool)`.
///
/// `TvKiosk` strictly denies all interactive tools (`INV-SURF-10`).
#[must_use]
pub const fn surface_tool_capability(surface: SurfaceToolKind, tool: ToolId) -> ToolCapability {
    match surface {
        SurfaceToolKind::Desktop => match tool {
            ToolId::Browser | ToolId::Media => ToolCapability::OutOfProcess,
            ToolId::Review
            | ToolId::Terminal
            | ToolId::OpenFile
            | ToolId::Plugins
            | ToolId::BackgroundTasks
            | ToolId::BlockStack => ToolCapability::Native,
        },
        SurfaceToolKind::Mobile | SurfaceToolKind::Tablet => match tool {
            ToolId::Browser => ToolCapability::TextFallback,
            ToolId::Review
            | ToolId::Terminal
            | ToolId::Media
            | ToolId::OpenFile
            | ToolId::Plugins
            | ToolId::BackgroundTasks
            | ToolId::BlockStack => ToolCapability::Native,
        },
        SurfaceToolKind::Web => match tool {
            ToolId::OpenFile => ToolCapability::Native,
            ToolId::Browser => ToolCapability::TextFallback,
            ToolId::Review
            | ToolId::Terminal
            | ToolId::Media
            | ToolId::Plugins
            | ToolId::BackgroundTasks
            | ToolId::BlockStack => ToolCapability::SsrFragment,
        },
        SurfaceToolKind::Tui => match tool {
            ToolId::Browser | ToolId::Media => ToolCapability::TextFallback,
            ToolId::Review
            | ToolId::Terminal
            | ToolId::OpenFile
            | ToolId::Plugins
            | ToolId::BackgroundTasks
            | ToolId::BlockStack => ToolCapability::Native,
        },
        SurfaceToolKind::TvKiosk => match tool {
            ToolId::Review | ToolId::Terminal | ToolId::Plugins | ToolId::BackgroundTasks => {
                ToolCapability::ReadOnlyTile
            }
            ToolId::Browser | ToolId::Media | ToolId::OpenFile | ToolId::BlockStack => {
                ToolCapability::Unavailable
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_region_constants_and_aliases_match_legacy_contract() {
        assert_eq!(PART_REGION_COUNT, 6);
        assert_eq!(PartRegion::TOOL_DRAWER, PartRegion::DiffDrawer);
        assert!(PartRegion::TOOL_DRAWER.is_tool_drawer());
        assert!(!PartRegion::TerminalDock.is_tool_drawer());
        assert_eq!(PartRegion::TopBar.pane_id(), PaneId(PART_PANE_ID_BASE));
        assert_eq!(PartRegion::StatusBar.slot_index(), 5);
    }

    #[test]
    fn tool_id_mount_regions_and_legacy_slugs() {
        assert_eq!(
            ToolId::OpenFile.mount_region(),
            ToolMountRegion::MainStageEditor
        );
        assert_eq!(
            ToolId::Terminal.mount_region(),
            ToolMountRegion::BottomTerminalDock
        );
        assert_eq!(
            ToolId::Review.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(
            ToolId::Browser.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(
            ToolId::Media.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(
            ToolId::Plugins.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(
            ToolId::BackgroundTasks.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(
            ToolId::BlockStack.mount_region(),
            ToolMountRegion::RightToolDrawer
        );
        assert_eq!(ToolId::BlockStack.slug(), "block_stack");

        assert_eq!(ToolId::from_legacy_slug("diff"), Some(ToolId::Review));
        assert_eq!(
            ToolId::from_legacy_slug("preview_browser"),
            Some(ToolId::Browser)
        );
        assert_eq!(
            ToolId::from_legacy_slug("subagents"),
            Some(ToolId::BackgroundTasks)
        );
        assert_eq!(
            ToolId::from_legacy_slug("runs"),
            Some(ToolId::BackgroundTasks)
        );
        assert_eq!(
            ToolId::from_legacy_slug("block_stack"),
            Some(ToolId::BlockStack)
        );
        assert_eq!(
            ToolId::from_legacy_slug("blockstack"),
            Some(ToolId::BlockStack)
        );
        assert_eq!(
            ToolId::from_legacy_slug("right_sidebar"),
            Some(ToolId::BlockStack)
        );
        assert_eq!(ToolId::from_legacy_slug("unknown_tab"), None);
    }

    #[test]
    fn focus_restore_stack_drops_oldest_and_skips_stale() {
        let mut stack = FocusRestoreStack::new();
        for i in 1..=10 {
            stack.push(FocusFrame {
                region: PartRegion::MainStage,
                drawer_tool: None,
                focus_token: i,
            });
        }
        assert_eq!(stack.len(), MAX_FOCUS_RESTORE_DEPTH);
        let popped = stack.pop_valid(|f| f.focus_token == 4);
        assert_eq!(popped.focus_token, 4);
        let fallback = stack.pop_valid(|_| false);
        assert_eq!(fallback, FocusFrame::MAIN_STAGE_DEFAULT);
    }

    #[test]
    fn workbench_layout_v2_clamps_prefers_wb_v1_and_denies_unknown_fields() {
        let ui_v1 = LegacyUiV1Snapshot {
            rail_open: Some(false),
            last_inspector_slug: Some(String::from("plugins")),
            last_bottom_slug: Some(String::from("tasks")),
            ide_full: Some(true),
        };
        let wb_v1 = LegacyWorkbenchV1Snapshot {
            rail_open: Some(true),
            rail_width_px: Some(9999),
            drawer_width_px: Some(10),
            last_drawer_slug: Some(String::from("diff")),
            terminal_height_px: Some(50),
            ide_full: Some(false),
        };
        let migrated = WorkbenchLayoutV2::migrate_from_v1(Some(&wb_v1), Some(&ui_v1));
        assert_eq!(migrated.schema_ver, WORKBENCH_LAYOUT_V2_SCHEMA);
        assert!(migrated.rail_open);
        assert_eq!(migrated.rail_width_px, MAX_RAIL_WIDTH_PX);
        assert_eq!(migrated.drawer_width_px, MIN_DRAWER_WIDTH_PX);
        assert_eq!(migrated.terminal_height_px, MIN_TERMINAL_HEIGHT_PX);
        assert_eq!(migrated.last_drawer_tool, Some(ToolId::Review));
        assert!(!migrated.drawer_open);
        assert!(!migrated.terminal_open);
        assert!(!migrated.ide_full);

        let raw_bad = r#"{"schema_ver":2,"rail_open":true,"rail_width_px":240,"drawer_open":false,"drawer_width_px":380,"last_drawer_tool":null,"terminal_open":false,"terminal_height_px":240,"ide_full":false,"extra":1}"#;
        assert!(serde_json::from_str::<WorkbenchLayoutV2>(raw_bad).is_err());

        let badges = ToolBadgeCounts {
            active_tasks: 2,
            failed_tasks: 1,
            unread_review_hunks: 3,
            failed_terminals: 1,
            pending_approvals: 2,
        };
        assert_eq!(badges.total_attention(), 7);
    }

    #[test]
    fn six_surface_capability_matrix_locks_tv_kiosk() {
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::TvKiosk, ToolId::Browser),
            ToolCapability::Unavailable
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::TvKiosk, ToolId::Media),
            ToolCapability::Unavailable
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::TvKiosk, ToolId::OpenFile),
            ToolCapability::Unavailable
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::TvKiosk, ToolId::Review),
            ToolCapability::ReadOnlyTile
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Desktop, ToolId::Browser),
            ToolCapability::OutOfProcess
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Mobile, ToolId::Browser),
            ToolCapability::TextFallback
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Web, ToolId::OpenFile),
            ToolCapability::Native
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Web, ToolId::Review),
            ToolCapability::SsrFragment
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Tui, ToolId::Media),
            ToolCapability::TextFallback
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Desktop, ToolId::BlockStack),
            ToolCapability::Native
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Mobile, ToolId::BlockStack),
            ToolCapability::Native
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Tablet, ToolId::BlockStack),
            ToolCapability::Native
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Tui, ToolId::BlockStack),
            ToolCapability::Native
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::Web, ToolId::BlockStack),
            ToolCapability::SsrFragment
        );
        assert_eq!(
            surface_tool_capability(SurfaceToolKind::TvKiosk, ToolId::BlockStack),
            ToolCapability::Unavailable
        );
    }
}
