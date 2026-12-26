use proptest::prelude::*;
use srx_editor::KeymapMode;
use srx_kit::{
    A11yAdapter, A11ySemanticBlock, AdaptiveFramePacer, BreakpointClass, ContextAuditSnapshot,
    ContextKeyExpr, ContextSegment, ContextSegmentKind, DefaultMcpAppHost, DefaultRenderGuard,
    DiffReviewController, DiffScopeMode, DpadDir, HeadlessDiffReview, KeybindingResolver,
    LayoutTree, MAX_NAV_HISTORY_ENTRIES, MAX_PENDING_A11Y_BLOCKS, MAX_WIDGET_FRAME_BYTES,
    MAX_WIDGET_MSGS_PER_SEC, McpAppHost, McpAppManifest, McpAppUri, NavHistory, NormalizedTileGrid,
    OverlayDispatcher, OverlayKind, PacingTier, PaneId, PaneKind, PlanBoardModel, PlanEdge,
    PlanNode, RenderBudget, RenderGuard, ResourceMetricKind, ResourceSparkline, ReviewHunkEntry,
    SafeViewportRect, SrxCapRing, SurfaceChoice, SurfaceError, SurfaceSelector,
    TV_OVERSCAN_PERCENT, TabArbitrationPolicy, TabOwner, ThrottledA11yAdapter, TileSlot,
    TuiFallbackNode, TvSanitizedView, UiIntent, UiStateStore, UiTelemetryEvent, UiTelemetrySink,
    WEB_GPU_REINIT_BUDGET_MS, WebGpuFailoverState, WebGpuFallbackReason, WebRenderBackend,
    WorkspaceMode, overscan_safe_rect, resolve_tab, sanitize_mermaid_block,
};
use srx_proto::ChangeId;
use std::collections::BTreeSet;

#[test]
fn ver_surf_06_07_26_27_a11y_mcp_morph_and_overlay() {
    let mut a11y = ThrottledA11yAdapter::default();
    a11y.enqueue_semantic_block(A11ySemanticBlock {
        id: 1,
        role: "log".to_owned(),
        label: "Build".to_owned(),
        osc133_zone: Some('C'),
        osc7501_state: None,
        collapsed: false,
    });
    assert!(a11y.flush_if_due(100));
    a11y.enqueue_semantic_block(A11ySemanticBlock {
        id: 2,
        role: "log".to_owned(),
        label: "Build".to_owned(),
        osc133_zone: Some('C'),
        osc7501_state: None,
        collapsed: false,
    });
    assert!(!a11y.flush_if_due(120));
    assert!(a11y.flush_if_due(200));
    a11y.flush_focus_change(1);
    assert_eq!(a11y.immediate_focus_flushes, 1);

    let mut host = DefaultMcpAppHost::new();
    assert!(matches!(
        host.mount(McpAppManifest {
            uri: McpAppUri("https://evil.example".to_owned()),
            title: "Bad".to_owned(),
            mime_type: "text/html".to_owned(),
            max_payload_bytes: 1024,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        }),
        Err(SurfaceError::InvalidWidgetUri { .. })
    ));
    let id = host
        .mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "Panel".to_owned(),
            mime_type: "text/html;profile=mcp-app".to_owned(),
            max_payload_bytes: 1024,
            requested_caps: Vec::new(),
            tui_fallback: vec![TuiFallbackNode::Heading("Summary".to_owned())],
        })
        .unwrap_or_else(|e| panic!("mount: {e}"));
    assert!(matches!(
        host.handle_widget_message(id, &vec![b'a'; MAX_WIDGET_FRAME_BYTES + 1], 1),
        Err(SurfaceError::WidgetFrameTooLarge { .. })
    ));
    for _ in 0..MAX_WIDGET_MSGS_PER_SEC {
        assert!(host.handle_widget_message(id, b"{}", 2).is_ok());
    }
    assert!(matches!(
        host.handle_widget_message(id, b"{}", 2),
        Err(SurfaceError::WidgetRateLimited { .. })
    ));
    assert_eq!(host.active_count(), 0);

    // 50x ThreadFirst <-> IdeFull morph preserves cursor, PTY, and ChangeId.
    let mut tree = LayoutTree::new(1440);
    tree.panes[1].cursor_line = 77;
    tree.panes[1].active_change_id = Some(ChangeId([9u8; 16]));
    for _ in 0..50 {
        let _ = tree.morph();
    }
    assert_eq!(tree.mode, WorkspaceMode::ThreadFirst);
    assert_eq!(tree.panes[1].cursor_line, 77);
    assert_eq!(tree.panes[1].active_change_id, Some(ChangeId([9u8; 16])));
    assert_eq!(tree.panes[2].pty_session_id, Some(100));

    // Overlay LIFO stack protects ApprovalCard and UndoToast from Esc.
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::UndoToast);
    overlays.push(OverlayKind::ApprovalCard);
    overlays.push(OverlayKind::Palette);
    assert!(overlays.webview_occluded());
    assert_eq!(overlays.handle_escape(), Some(OverlayKind::Palette));
    assert_eq!(overlays.handle_escape(), None);
    assert_eq!(overlays.len(), 2);
}

#[test]
fn ver_surf_15_19_21_23_33_49_50_60_tv_diff_dag_and_srxcap() {
    let grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 2,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 3,
                row: 1,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(grid.verify_dpad_reachability());
    assert_eq!(grid.tile_at(1, 0), Some(1));
    let tv = TvSanitizedView::new("CI", "OK", 2, 75, None);
    assert_eq!(tv.overscan_margin_pct, 5);
    assert!(tv.stale);
    assert_eq!(tv.status_badge, "STALE");
    assert_eq!(tv.authorize_mutation(), Err(SurfaceError::TvKioskReadOnly));

    let mut diff = HeadlessDiffReview::default();
    diff.set_scope(DiffScopeMode::LastTurnOnly);
    diff.hunks.push(ReviewHunkEntry {
        path: "a.rs".to_owned(),
        text: "+human".to_owned(),
        is_human_edit: true,
        change_id: ChangeId([1u8; 16]),
    });
    diff.hunks.push(ReviewHunkEntry {
        path: "b.rs".to_owned(),
        text: "+agent".to_owned(),
        is_human_edit: false,
        change_id: ChangeId([2u8; 16]),
    });
    let toast = diff
        .reject_all()
        .unwrap_or_else(|e| panic!("reject_all: {e}"));
    assert_eq!(diff.hunks.len(), 1);
    assert!(diff.hunks[0].is_human_edit);
    diff.set_toast_paused(true);
    diff.tick_toast_ms(20_000);
    assert!(diff.active_toast.is_some());
    assert!(diff.restore_toast(toast.toast_id).is_ok());
    assert_eq!(diff.hunks.len(), 2);

    let mut spark = ResourceSparkline::new(ResourceMetricKind::RamBytes, 3);
    spark.push(10);
    spark.push(20);
    spark.push(30);
    spark.push(40);
    assert_eq!(spark.samples, vec![20, 30, 40]);

    let mut plan = PlanBoardModel::new();
    plan.nodes.push(PlanNode {
        id: "a".to_owned(),
        label: "A".to_owned(),
        epic: "e1".to_owned(),
        status: "done".to_owned(),
    });
    plan.nodes.push(PlanNode {
        id: "b".to_owned(),
        label: "B".to_owned(),
        epic: "e1".to_owned(),
        status: "todo".to_owned(),
    });
    plan.edges.push(PlanEdge {
        from: "a".to_owned(),
        to: "b".to_owned(),
        cycle_conflict: false,
    });
    plan.edges.push(PlanEdge {
        from: "b".to_owned(),
        to: "a".to_owned(),
        cycle_conflict: false,
    });
    let layout = plan.compute_layout(true, &[]);
    assert!(layout.cycle_edges >= 1);

    let cleaned = sanitize_mermaid_block(
        "flowchart LR\n%%{init: {}}%%\nclick A \"https://evil\"\nA[\"OK\"] --> B[\"Go\"]\n<div>x</div>",
    )
    .unwrap_or_else(|e| panic!("sanitize: {e}"));
    assert!(!cleaned.contains("click "));
    assert!(!cleaned.contains("init"));
    assert!(!cleaned.contains("<div>"));
    assert!(cleaned.contains("A[\"OK\"] --> B[\"Go\"]"));

    let mut cap = SrxCapRing::default();
    cap.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "boot".to_owned(),
        detail: "key=ghp_1234567890abcdef".to_owned(),
        pinned_startup: true,
    });
    let exported = cap.export_lines().unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(exported.len(), 1);
    assert!(exported[0].contains("[REDACTED:SRX]"));

    let resolver = KeybindingResolver::with_defaults();
    let flags = BTreeSet::new();
    assert_eq!(
        resolver.resolve("Cmd+Alt+M", KeymapMode::Cua, &flags),
        Some("workspace.morph")
    );
    assert_eq!(
        resolver.resolve("SPC w m", KeymapMode::Vim, &flags),
        Some("workspace.morph")
    );
    assert_eq!(
        SurfaceSelector::select(None, true, true, true, false),
        SurfaceChoice::Tui
    );
    assert_eq!(
        SurfaceSelector::select_with_term_dumb(None, true, false, true, false, true),
        SurfaceChoice::Tui
    );
    assert_eq!(
        BreakpointClass::from_width_px(500),
        BreakpointClass::Compact
    );
    assert_eq!(
        BreakpointClass::from_width_px(1440),
        BreakpointClass::Expanded
    );

    let mut nav = NavHistory::default();
    nav.push("a.rs");
    nav.push("b.rs");
    assert_eq!(nav.back(), Some("a.rs"));
    assert_eq!(nav.forward(), Some("b.rs"));

    let mut guard = DefaultRenderGuard::default();
    guard.record_paint(PaneId(1), PaneKind::Editor, 100);
    assert!(
        guard
            .assert_budget(PaneId(1), &RenderBudget::default())
            .is_ok()
    );
    guard.record_paint(PaneId(1), PaneKind::Editor, 100);
    assert!(matches!(
        guard.assert_budget(PaneId(1), &RenderBudget::default()),
        Err(SurfaceError::RenderBudgetExceeded { .. })
    ));

    let state = UiStateStore::default();
    let bytes = state
        .encode_bounded()
        .unwrap_or_else(|e| panic!("encode: {e}"));
    assert_eq!(UiStateStore::decode_bounded(&bytes), Ok(state));

    let _seg = ContextSegment {
        kind: ContextSegmentKind::SystemPrompt,
        label: "sys".to_owned(),
        bytes: 100,
        tokens: 25,
    };
}

#[test]
fn kit_hardening_mcp_srxcap_mermaid_overlay_tv_and_state() {
    let mut host = DefaultMcpAppHost::new();
    for bad_uri in [
        "ui://",
        "ui://../escape",
        "ui://a/./b",
        "ui://panel with space",
        "ui://panel?q=1",
        "ui://panel#frag",
        "ui://panel\\x",
    ] {
        assert!(
            matches!(
                host.mount(McpAppManifest {
                    uri: McpAppUri(bad_uri.to_owned()),
                    title: "Widget".to_owned(),
                    mime_type: "text/html".to_owned(),
                    max_payload_bytes: 128,
                    requested_caps: Vec::new(),
                    tui_fallback: Vec::new(),
                }),
                Err(SurfaceError::InvalidWidgetUri { .. })
            ),
            "expected InvalidWidgetUri for {bad_uri}"
        );
    }

    assert!(
        host.mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "image/svg+xml".to_owned(),
            max_payload_bytes: 128,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .is_err()
    );

    let id = host
        .mount(McpAppManifest {
            uri: McpAppUri("ui://panel/sub".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "application/json".to_owned(),
            max_payload_bytes: 16,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .unwrap_or_else(|e| panic!("mount: {e}"));

    // Per-manifest payload cap.
    assert!(matches!(
        host.handle_widget_message(id, b"{\"k\":\"0123456789abcdef\"}", 10),
        Err(SurfaceError::WidgetFrameTooLarge { cap: 16, .. })
    ));

    // Invalid JSON rejected.
    assert!(matches!(
        host.handle_widget_message(id, b"{bad", 10),
        Err(SurfaceError::Platform(_))
    ));

    // Oscillating window_sec cannot bypass rate limit.
    for i in 1..MAX_WIDGET_MSGS_PER_SEC {
        let seq_sec = if i % 2 == 0 { 9 } else { 10 };
        assert!(host.handle_widget_message(id, b"{}", seq_sec).is_ok());
    }
    assert!(matches!(
        host.handle_widget_message(id, b"{}", 1),
        Err(SurfaceError::WidgetRateLimited { .. })
    ));
    assert_eq!(host.active_count(), 0);

    // SrxCapRing: redact category, strip newlines, drop oversized event, enforce monotonic sec.
    let mut cap = SrxCapRing::new(64);
    cap.record(UiTelemetryEvent {
        timestamp_sec: 10,
        category: "cat".to_owned(),
        detail: "x".repeat(80),
        pinned_startup: false,
    });
    assert_eq!(cap.ring_bytes(), 0); // oversized relative to 64 B cap
    cap.record(UiTelemetryEvent {
        timestamp_sec: 10,
        category: "ui".to_owned(),
        detail: "ok\nnext".to_owned(),
        pinned_startup: false,
    });
    cap.record(UiTelemetryEvent {
        timestamp_sec: 5, // older timestamp rejected
        category: "ui".to_owned(),
        detail: "stale".to_owned(),
        pinned_startup: false,
    });
    let lines = cap.export_lines().unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].contains('\n') && !lines[0].contains('\r'));
    let mut cap_cat = SrxCapRing::new(512);
    cap_cat.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ghp_1234567890abcdef".to_owned(),
        detail: "x\ny".to_owned(),
        pinned_startup: false,
    });
    let cat_lines = cap_cat
        .export_lines()
        .unwrap_or_else(|e| panic!("export: {e}"));
    assert_eq!(cat_lines.len(), 1);
    assert!(cat_lines[0].contains("[REDACTED:SRX]"));
    assert!(!cat_lines[0].contains('\n'));

    // OverlayDispatcher: Esc must not dismiss Palette behind ApprovalCard.
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::Palette);
    overlays.push(OverlayKind::ApprovalCard);
    assert_eq!(overlays.handle_escape(), None);
    assert_eq!(overlays.len(), 2);

    // Deeply nested ContextKeyExpr fails closed without stack overflow.
    let mut expr = ContextKeyExpr::Flag("ok".to_owned());
    for _ in 0..80 {
        expr = ContextKeyExpr::Not(Box::new(expr));
    }
    let mut flags = BTreeSet::new();
    flags.insert("ok".to_owned());
    assert!(!expr.eval(&flags));

    // ThrottledA11yAdapter bounds pending buffer.
    let mut a11y = ThrottledA11yAdapter::default();
    for i in 0..(MAX_PENDING_A11Y_BLOCKS as u64 + 50) {
        a11y.enqueue_semantic_block(A11ySemanticBlock {
            id: i,
            role: "log".to_owned(),
            label: "item".to_owned(),
            osc133_zone: None,
            osc7501_state: None,
            collapsed: false,
        });
    }
    assert!(a11y.flush_if_due(1_000));

    // Mermaid sanitizer blocks multi-statement `; click`, `%%{`, `data:`, `vbscript:`, control chars.
    let dangerous = "\
flowchart LR
A[\"Safe\"] --> B[\"Node\"]
A --> B; click A \"https://evil\"
%%{ init: { 'theme': 'base' } }%%
C[\"data:text/html,x\"]
D[\"vbscript:msgbox(1)\"]
E[\"bad\x07ctrl\"]
";
    let cleaned = sanitize_mermaid_block(dangerous).unwrap_or_else(|e| panic!("mermaid: {e}"));
    assert!(cleaned.contains("A[\"Safe\"] --> B[\"Node\"]"));
    assert!(!cleaned.contains("click"));
    assert!(!cleaned.contains("%%{"));
    assert!(!cleaned.contains("data:"));
    assert!(!cleaned.contains("vbscript:"));
    assert!(!cleaned.contains("bad"));

    // PlanBoardModel ignores dangling edges when flagging cycles.
    let mut plan = PlanBoardModel::new();
    plan.nodes.push(PlanNode {
        id: "a".to_owned(),
        label: "A".to_owned(),
        epic: "e1".to_owned(),
        status: "todo".to_owned(),
    });
    plan.edges.push(PlanEdge {
        from: "a".to_owned(),
        to: "missing".to_owned(),
        cycle_conflict: true,
    });
    let layout = plan.compute_layout(true, &[]);
    assert_eq!(layout.cycle_edges, 0);
    assert!(!plan.edges[0].cycle_conflict);

    // TvSanitizedView scrubs secrets and control characters.
    let tv = TvSanitizedView::new(
        "CI ghp_1234567890abcdef\n\x1b",
        "OK ghp_1234567890abcdef\r",
        5,
        10,
        None,
    );
    assert!(tv.title.contains("[REDACTED:SRX]"));
    assert!(tv.status_badge.contains("[REDACTED:SRX]"));
    assert!(!tv.title.chars().any(char::is_control));
    assert!(!tv.status_badge.chars().any(char::is_control));

    // NormalizedTileGrid rejects duplicate IDs.
    let dup_grid = NormalizedTileGrid {
        cols: 2,
        rows: 1,
        tiles: vec![
            TileSlot {
                id: 7,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 7,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(!dup_grid.verify_dpad_reachability());

    // UiStateStore rejects invalid split_ratios.
    let mut bad_state = UiStateStore {
        split_ratios: vec![0.0, 0.5],
        ..Default::default()
    };
    assert!(bad_state.encode_bounded().is_err());
    bad_state.split_ratios = vec![f32::NAN];
    assert!(bad_state.encode_bounded().is_err());

    // NavHistory respects MAX_NAV_HISTORY_ENTRIES.
    let mut nav = NavHistory::default();
    for i in 0..(MAX_NAV_HISTORY_ENTRIES + 20) {
        nav.push(format!("file_{i}.rs"));
    }
    assert_eq!(nav.entries.len(), MAX_NAV_HISTORY_ENTRIES);
    assert_eq!(nav.cursor, MAX_NAV_HISTORY_ENTRIES - 1);

    // ContextAuditSnapshot saturates and clamps non-finite/negative throughput.
    let snap = ContextAuditSnapshot::from_segments(
        vec![
            ContextSegment {
                kind: ContextSegmentKind::Rules,
                label: "a".to_owned(),
                bytes: u64::MAX,
                tokens: u64::MAX,
            },
            ContextSegment {
                kind: ContextSegmentKind::Memory,
                label: "b".to_owned(),
                bytes: 10,
                tokens: 5,
            },
        ],
        f32::NAN,
    );
    assert_eq!(snap.total_bytes, u64::MAX);
    assert_eq!(snap.total_tokens, u64::MAX);
    assert_eq!(snap.tokens_per_sec, 0.0);

    // ResourceSparkline survives caller-mutated max_samples = 0.
    let mut spark = ResourceSparkline::new(ResourceMetricKind::CpuPct, 2);
    spark.max_samples = 0;
    spark.push(1);
    spark.push(2);
    assert_eq!(spark.samples, vec![2]);
}

#[test]
fn ver_surf_50_tv_navigation_overscan_focus_and_bounds() {
    // Spanning left tile (id 1) sits beside stacked tiles (id 2 top, id 3 bottom).
    let grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 2,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 3,
                row: 1,
                col: 1,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(grid.verify_dpad_reachability());
    // Tie-break picks lowest (row, col, id).
    assert_eq!(grid.navigate(1, DpadDir::Right), Some(2));
    assert_eq!(grid.navigate(2, DpadDir::Down), Some(3));
    assert_eq!(grid.navigate(3, DpadDir::Up), Some(2));
    assert_eq!(grid.navigate(2, DpadDir::Left), Some(1));
    assert_eq!(grid.navigate(3, DpadDir::Left), Some(1));
    assert_eq!(grid.navigate(1, DpadDir::Left), None);

    // Focus retention keeps live tile or falls back to lowest (row, col, id).
    assert_eq!(grid.retain_focus_after_update(3, &grid.tiles), Some(3));
    let updated = vec![grid.tiles[2].clone(), grid.tiles[1].clone()];
    assert_eq!(grid.retain_focus_after_update(1, &updated), Some(2));
    assert_eq!(grid.retain_focus_after_update(1, &[]), None);

    // 5% overscan safe viewport for 1080p.
    assert_eq!(TV_OVERSCAN_PERCENT, 5);
    assert_eq!(
        overscan_safe_rect(1920, 1080),
        SafeViewportRect {
            x: 96,
            y: 54,
            width: 1728,
            height: 972,
        }
    );

    // Zero dimensions rejected when tiles exist.
    let zero_dims = NormalizedTileGrid {
        cols: 0,
        rows: 1,
        tiles: vec![TileSlot {
            id: 1,
            row: 0,
            col: 0,
            row_span: 1,
            col_span: 1,
        }],
    };
    assert!(!zero_dims.verify_dpad_reachability());

    // Out-of-bounds tile rejected.
    let oob_grid = NormalizedTileGrid {
        cols: 2,
        rows: 2,
        tiles: vec![TileSlot {
            id: 1,
            row: 0,
            col: 1,
            row_span: 1,
            col_span: 2,
        }],
    };
    assert!(!oob_grid.verify_dpad_reachability());

    // Completely obscured tile rejected.
    let obscured_grid = NormalizedTileGrid {
        cols: 1,
        rows: 1,
        tiles: vec![
            TileSlot {
                id: 1,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
            TileSlot {
                id: 2,
                row: 0,
                col: 0,
                row_span: 1,
                col_span: 1,
            },
        ],
    };
    assert!(!obscured_grid.verify_dpad_reachability());
}

proptest! {
    #[test]
    fn dense_tv_grid_forms_single_tarjan_scc(cols in 1u8..=4, rows in 1u8..=4) {
        let mut tiles = Vec::new();
        let mut id = 1u64;
        for r in 0..rows {
            for c in 0..cols {
                tiles.push(TileSlot {
                    id,
                    row: r,
                    col: c,
                    row_span: 1,
                    col_span: 1,
                });
                id += 1;
            }
        }
        let grid = NormalizedTileGrid { cols, rows, tiles };
        prop_assert!(grid.verify_dpad_reachability());
    }
}

#[test]
fn u03_tab_arbitration_and_ctrl_space_reservation() {
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, false, false),
        TabOwner::EditorIndent
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, true, false),
        TabOwner::LspMenu
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, false, true),
        TabOwner::Zeta2Prediction
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::LspFirst, true, true),
        TabOwner::LspMenu
    );

    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, false, false),
        TabOwner::EditorIndent
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, true, false),
        TabOwner::LspMenu
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, false, true),
        TabOwner::Zeta2Prediction
    );
    assert_eq!(
        resolve_tab(TabArbitrationPolicy::Zeta2First, true, true),
        TabOwner::Zeta2Prediction
    );

    for lsp_open in [false, true] {
        for zeta2_active in [false, true] {
            assert_eq!(
                resolve_tab(TabArbitrationPolicy::ExplicitOnly, lsp_open, zeta2_active),
                TabOwner::EditorIndent
            );
        }
    }

    let resolver = KeybindingResolver::with_defaults();
    let flags = BTreeSet::new();
    for mode in [KeymapMode::Cua, KeymapMode::Vim, KeymapMode::Helix] {
        assert_eq!(
            resolver.resolve("Ctrl+Space", mode, &flags),
            Some("lsp.complete")
        );
    }
}

#[test]
fn cuj3_webgpu_failover_transitions_preserve_auth_and_manifest() {
    let no_gpu = WebGpuFailoverState::new(false);
    assert_eq!(no_gpu.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        no_gpu.fallback_reason,
        Some(WebGpuFallbackReason::NoNavigatorGpu)
    );
    assert!(no_gpu.session_auth_intact);
    assert!(no_gpu.manifest_intact);

    let mut init_fail = WebGpuFailoverState::default();
    assert_eq!(init_fail.backend, WebRenderBackend::WebGpu);
    init_fail.on_adapter_init_failed();
    assert_eq!(init_fail.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        init_fail.fallback_reason,
        Some(WebGpuFallbackReason::AdapterInitFailed)
    );
    assert!(!init_fail.on_device_lost(100));

    let mut lost_twice = WebGpuFailoverState::new(true);
    assert!(lost_twice.on_device_lost(WEB_GPU_REINIT_BUDGET_MS));
    assert_eq!(lost_twice.backend, WebRenderBackend::WebGpu);
    assert_eq!(lost_twice.loss_count, 1);
    assert!(!lost_twice.on_device_lost(500));
    assert_eq!(lost_twice.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        lost_twice.fallback_reason,
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );
    assert!(lost_twice.session_auth_intact);
    assert!(lost_twice.manifest_intact);

    let mut slow_reinit = WebGpuFailoverState::new(true);
    assert!(!slow_reinit.on_device_lost(WEB_GPU_REINIT_BUDGET_MS + 1));
    assert_eq!(slow_reinit.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        slow_reinit.fallback_reason,
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );

    let mut forced = WebGpuFailoverState::new(true);
    forced.force_canvas2d();
    assert_eq!(forced.backend, WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        forced.fallback_reason,
        Some(WebGpuFallbackReason::UserForced)
    );
    assert!(forced.session_auth_intact);
    assert!(forced.manifest_intact);
}

#[test]
fn ui_intent_mutating_classification_and_render_guard_paint_count() {
    assert!(UiIntent::MorphWorkspace.is_mutating());
    assert!(UiIntent::OpenOverlay(OverlayKind::Palette).is_mutating());
    assert!(UiIntent::SetDiffScope(DiffScopeMode::LastTurnOnly).is_mutating());
    assert!(UiIntent::SwitchKeymap(KeymapMode::Vim).is_mutating());
    assert!(UiIntent::ForceWebCanvas2d.is_mutating());

    assert!(!UiIntent::DismissTopOverlay.is_mutating());
    assert!(!UiIntent::TvNavigate(DpadDir::Right).is_mutating());
    assert!(!UiIntent::ReportGpuReset { now_sec: 10 }.is_mutating());

    let mut guard = DefaultRenderGuard::default();
    let editor = PaneId(1);
    let pty = PaneId(2);
    assert_eq!(guard.paint_count(editor), 0);
    assert_eq!(guard.paint_count(pty), 0);

    guard.record_paint(editor, PaneKind::Editor, 1024);
    assert_eq!(guard.paint_count(editor), 1);
    assert_eq!(guard.paint_count(pty), 0);

    guard.reset_counters();
    assert_eq!(guard.paint_count(editor), 0);
}

#[test]
fn adaptive_frame_pacer_enforces_four_tiers_and_zero_hz_dormant() {
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(true, true, true, true),
        PacingTier::Dormant0Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, true, true, true),
        PacingTier::TvWallboard2Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, true, true),
        PacingTier::InteractiveNative {
            refresh_mhz: 120_000
        }
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, false, true),
        PacingTier::BackgroundStream15Hz
    );
    assert_eq!(
        AdaptiveFramePacer::resolve_tier(false, false, false, false),
        PacingTier::Dormant0Hz
    );

    assert_eq!(
        PacingTier::InteractiveNative {
            refresh_mhz: 120_000
        }
        .target_hz(),
        120
    );
    assert_eq!(
        PacingTier::InteractiveNative {
            refresh_mhz: 540_000
        }
        .frame_interval_us(),
        Some(1_851)
    );
    assert_eq!(
        PacingTier::InteractiveNative { refresh_mhz: 0 }.frame_interval_us(),
        Some(16_666)
    );
    for (mhz, expected_hz) in [
        (60_000, 60),
        (144_000, 144),
        (240_000, 240),
        (360_000, 360),
        (480_000, 480),
        (540_000, 540),
    ] {
        assert_eq!(
            AdaptiveFramePacer::resolve_tier_native(false, false, true, true, mhz).target_hz(),
            expected_hz
        );
    }
    assert_eq!(PacingTier::BackgroundStream15Hz.target_hz(), 15);
    assert_eq!(PacingTier::TvWallboard2Hz.target_hz(), 2);
    assert_eq!(PacingTier::Dormant0Hz.target_hz(), 0);

    let mut pacer = AdaptiveFramePacer::new();
    assert!(!pacer.should_wake(0, PacingTier::Dormant0Hz));
    assert_eq!(pacer.wake_count, 0);

    let tier120 = PacingTier::InteractiveNative {
        refresh_mhz: 120_000,
    };
    assert!(pacer.should_wake(100, tier120));
    assert!(!pacer.should_wake(5_000, tier120));
    assert!(pacer.should_wake(8_500, tier120));
    assert_eq!(pacer.wake_count, 2);

    pacer.reset();
    assert_eq!(pacer.wake_count, 0);
    assert!(pacer.should_wake(0, PacingTier::TvWallboard2Hz));
    assert!(!pacer.should_wake(499_999, PacingTier::TvWallboard2Hz));
    assert!(pacer.should_wake(500_000, PacingTier::TvWallboard2Hz));
}

#[test]
fn swarm_slash_parse_and_proposal_review_declassification_gate() {
    use srx_kit::{PlanProposalReviewModel, SwarmSlashCommand, parse_swarm_slash_command};
    use srx_proto::{
        ActionRisk, ContentDigest, DeclassificationReceipt, PlanItemId, PlanKind, PlanOp,
        PlanProposalBatch, PlanProposalEntry,
    };

    let env = parse_swarm_slash_command(
        "/hyperplan --dry-run --json --epic e-swarm --budget 500000 --max-rounds 3 plan auth",
        Some(("hp".to_owned(), "/hyperplan --dry-run".to_owned())),
    )
    .unwrap_or_else(|e| panic!("parse ok: {e}"))
    .unwrap_or_else(|| panic!("expected envelope"));
    assert_eq!(env.command, SwarmSlashCommand::Hyperplan);
    assert_eq!(env.rpc_kind, srx_proto::rpc_kind::PLAN_PROPOSE);
    assert!(env.args.dry_run);
    assert!(env.args.json);
    assert_eq!(env.args.epic.as_deref(), Some("e-swarm"));
    assert_eq!(env.args.budget_micro_usd, Some(500_000));
    assert_eq!(env.args.max_rounds, Some(3));
    assert_eq!(env.args.topic, "plan auth");

    let map_env = parse_swarm_slash_command("/map srx-kernel", None)
        .unwrap_or_else(|e| panic!("map parse ok: {e}"))
        .unwrap_or_else(|| panic!("expected map envelope"));
    assert_eq!(map_env.command, SwarmSlashCommand::Map);
    assert_eq!(map_env.rpc_kind, srx_proto::rpc_kind::INDEX_RANGE_START);

    assert!(parse_swarm_slash_command("/hyperplan --sandbox=Tier3WorktreeOnly x", None).is_err());

    let batch = PlanProposalBatch {
        entries: vec![
            PlanProposalEntry {
                expected_blake3: None,
                op: PlanOp::CreateTask {
                    id: PlanItemId([1u8; 16]),
                    key: "t-a".to_owned(),
                    kind: PlanKind::Task,
                    title: "A".to_owned(),
                    priority: None,
                    epic: None,
                    depends_on: vec![],
                    labels: vec![],
                    body_cas: None,
                },
            },
            PlanProposalEntry {
                expected_blake3: None,
                op: PlanOp::CreateTask {
                    id: PlanItemId([2u8; 16]),
                    key: "t-b".to_owned(),
                    kind: PlanKind::Task,
                    title: "B".to_owned(),
                    priority: None,
                    epic: None,
                    depends_on: vec![],
                    labels: vec![],
                    body_cas: None,
                },
            },
        ],
        tainted_sources: vec![ContentDigest([0xAA; 32])],
        bundle_blake3: ContentDigest([0xBB; 32]),
    };

    let mut review = PlanProposalReviewModel::new(
        batch.clone(),
        Some(("hp".to_owned(), "/hyperplan --dry-run".to_owned())),
    );
    assert!(review.requires_declassification());
    assert!(review.build_apply_request(None).is_err());
    let summary = review.render_diff_summary();
    assert!(summary.contains("tainted_sources=1"));
    assert!(summary.contains("Expanded alias: /hp -> /hyperplan --dry-run"));

    review.confirm_declassification(DeclassificationReceipt {
        receipt_id: [1u8; 16],
        source_digest: ContentDigest([0xAA; 32]),
        destination_scope: "plan/".to_owned(),
        action_risk: ActionRisk::LocalStateWrite,
        approved_by: "sarvex".to_owned(),
        expires_ns: 9_999_999_999,
        signature: [0x33; 64],
    });
    assert!(!review.requires_declassification());
    assert!(review.build_apply_request(None).is_ok());

    // Deselecting an entry forces caller to supply a recomputed batch with fresh bundle_blake3.
    assert!(!review.toggle_entry(1));
    assert_eq!(review.selected_entries().len(), 1);
    assert!(review.build_apply_request(None).is_err());
    let refreshed = PlanProposalBatch {
        entries: review.selected_entries(),
        ..batch
    };
    assert!(review.build_apply_request(Some(refreshed)).is_ok());
}

#[test]
fn ff135_ff136_work_loop_goal_council_and_preset_slash_commands() {
    use srx_kit::{SwarmSlashCommand, parse_swarm_slash_command};

    let work = parse_swarm_slash_command(
        "/work --epic e-auth --preset deep-audit --budget 800000",
        None,
    )
    .unwrap_or_else(|e| panic!("work parse: {e}"))
    .unwrap_or_else(|| panic!("expected work envelope"));
    assert_eq!(work.command, SwarmSlashCommand::Work);
    assert_eq!(work.rpc_kind, srx_proto::rpc_kind::SWARM_WORK_DISPATCH);
    assert_eq!(work.args.epic.as_deref(), Some("e-auth"));
    assert_eq!(work.args.preset.as_deref(), Some("deep-audit"));
    assert_eq!(work.args.budget_micro_usd, Some(800_000));

    let lp = parse_swarm_slash_command("/loop --verify \"cargo test -p srx-kernel\" fix dag", None)
        .unwrap_or_else(|e| panic!("loop parse: {e}"))
        .unwrap_or_else(|| panic!("expected loop envelope"));
    assert_eq!(lp.command, SwarmSlashCommand::Loop);
    assert_eq!(lp.rpc_kind, srx_proto::rpc_kind::SWARM_LOOP_START);
    assert_eq!(
        lp.args.verify_cmd.as_deref(),
        Some("cargo test -p srx-kernel")
    );
    assert_eq!(lp.args.topic, "fix dag");

    // /goal unifies into /loop.
    let goal = parse_swarm_slash_command("/goal --verify=cargo test", None)
        .unwrap_or_else(|e| panic!("goal parse: {e}"))
        .unwrap_or_else(|| panic!("expected goal envelope"));
    assert_eq!(goal.command, SwarmSlashCommand::Loop);
    assert_eq!(goal.args.verify_cmd.as_deref(), Some("cargo"));
    assert_eq!(goal.args.topic, "test");

    // Missing --verify rejected fail-closed on non-dry-run /loop and /goal.
    assert!(parse_swarm_slash_command("/loop fix dag", None).is_err());
    assert!(parse_swarm_slash_command("/goal fix dag", None).is_err());
    assert!(parse_swarm_slash_command("/loop --dry-run fix dag", None).is_ok());

    // --council flag parsed on /hyperplan.
    let council = parse_swarm_slash_command("/hyperplan --council --preset balanced auth", None)
        .unwrap_or_else(|e| panic!("council parse: {e}"))
        .unwrap_or_else(|| panic!("expected council envelope"));
    assert_eq!(council.command, SwarmSlashCommand::Hyperplan);
    assert!(council.args.council);
    assert_eq!(council.args.preset.as_deref(), Some("balanced"));
    assert_eq!(council.args.topic, "auth");

    // Unterminated quote rejected cleanly.
    assert!(parse_swarm_slash_command("/loop --verify \"cargo test", None).is_err());
}

#[test]
fn ff058_part_host_disjoint_ids_latching_focus_ring_and_roving_tabindex() {
    use srx_kit::{FocusRegionRing, PART_PANE_ID_BASE, PartRegion, PartViewHost, RovingTabIndex};

    // Disjoint PaneIds from LayoutTree (1..=4).
    for region in PartRegion::ALL {
        assert!(region.pane_id().0 >= PART_PANE_ID_BASE);
    }

    // Initial host for 1440px ThreadFirst has clean dirty flags and hides TerminalDock.
    let mut layout = LayoutTree::new(1440);
    let mut host = PartViewHost::for_layout(&layout, false);
    assert!(!host.any_dirty());
    assert!(host.is_visible(PartRegion::TopBar));
    assert!(host.is_visible(PartRegion::WorkspaceRail));
    assert!(host.is_visible(PartRegion::MainStage));
    assert!(host.is_visible(PartRegion::DiffDrawer));
    assert!(!host.is_visible(PartRegion::TerminalDock));
    assert!(host.is_visible(PartRegion::StatusBar));

    // Marking a hidden part dirty latches its dirty bit across flushes.
    let mut guard = DefaultRenderGuard::default();
    let budget = RenderBudget::default();
    host.mark_dirty(PartRegion::TerminalDock);
    host.mark_dirty(PartRegion::MainStage);
    let report = host
        .flush_dirty(&mut guard, &budget)
        .unwrap_or_else(|e| panic!("flush: {e}"));
    assert_eq!(report.painted_count, 1);
    assert!(report.was_painted(PartRegion::MainStage));
    assert_eq!(report.skipped_hidden_count, 1);
    assert!(report.was_skipped_hidden(PartRegion::TerminalDock));
    assert!(host.is_dirty(PartRegion::TerminalDock));
    assert!(!host.is_dirty(PartRegion::MainStage));

    // Morphing to IdeFull makes TerminalDock visible and paints the latched dirty bit.
    let _ = layout.morph();
    host.sync_visibility(&layout, false);
    assert!(host.is_visible(PartRegion::TerminalDock));
    guard.reset_counters();
    let report2 = host
        .flush_dirty(&mut guard, &budget)
        .unwrap_or_else(|e| panic!("flush 2: {e}"));
    assert!(report2.was_painted(PartRegion::TerminalDock));
    assert!(!host.is_dirty(PartRegion::TerminalDock));

    // flush_dirty does not reset caller render guard counters and restores dirty/count on Err.
    let count_before_err = host.paint_count(PartRegion::TerminalDock);
    host.mark_dirty(PartRegion::TerminalDock);
    assert!(host.flush_dirty(&mut guard, &budget).is_err());
    assert!(host.is_dirty(PartRegion::TerminalDock));
    assert_eq!(host.paint_count(PartRegion::TerminalDock), count_before_err);

    // TV kiosk hides all parts except StatusBar.
    host.sync_visibility(&layout, true);
    assert_eq!(host.visible_regions(), vec![PartRegion::StatusBar]);

    // FocusRegionRing deduplicates, cycles forward/backward, preserves visible active, and handles empty.
    let mut ring = FocusRegionRing::new(vec![
        PartRegion::TopBar,
        PartRegion::TopBar,
        PartRegion::MainStage,
        PartRegion::StatusBar,
    ]);
    assert_eq!(ring.len(), 3);
    assert_eq!(ring.current(), Some(PartRegion::TopBar));
    assert_eq!(ring.cycle(false), Some(PartRegion::MainStage));
    assert_eq!(ring.cycle(true), Some(PartRegion::TopBar));
    assert_eq!(ring.cycle(true), Some(PartRegion::StatusBar));
    ring.sync_visible(vec![PartRegion::StatusBar]);
    assert_eq!(ring.current(), Some(PartRegion::StatusBar));
    assert_eq!(ring.cycle(false), Some(PartRegion::StatusBar));
    ring.sync_visible(Vec::new());
    assert_eq!(ring.current(), None);
    assert_eq!(ring.cycle(false), None);

    // RovingTabIndex covers 0, 1, wrap, shrink, and 0 -> N.
    let mut rti = RovingTabIndex::new(0);
    assert_eq!(rti.current(), None);
    assert_eq!(rti.move_next(), None);
    assert_eq!(rti.move_prev(), None);
    assert_eq!(rti.select(0), None);
    rti.set_len(1);
    assert_eq!(rti.current(), Some(0));
    assert_eq!(rti.move_next(), Some(0));
    assert_eq!(rti.move_prev(), Some(0));
    rti.set_len(4);
    assert_eq!(rti.move_end(), Some(3));
    assert_eq!(rti.move_next(), Some(0));
    assert_eq!(rti.move_prev(), Some(3));
    rti.set_len(2);
    assert_eq!(rti.current(), Some(1));
    rti.set_len(0);
    assert_eq!(rti.current(), None);
}

#[test]
fn ff068_live_region_sanitization_ansi_secret_bidi_caps_and_focus_trap() {
    use srx_kit::{
        LiveRegionPoliteness, MAX_LIVE_ANNOUNCEMENTS, MAX_LIVE_REGION_BYTES,
        MAX_LIVE_REGION_RAW_BYTES,
    };

    let mut a11y = ThrottledA11yAdapter::default();
    let seq1 = a11y
        .announce_live_region(
            LiveRegionPoliteness::Polite,
            "Build \x1b[32mghp_1234\x1b[0m567890abcdef\x1b]0;title\x07\0\u{202E}\n\t  done",
        )
        .unwrap_or_else(|| panic!("expected seq1"));
    assert_eq!(seq1, 1);
    assert_eq!(a11y.immediate_focus_flushes, 0);
    assert_eq!(a11y.immediate_live_flushes, 0);
    let msg1 = &a11y.live_announcements()[0].message;
    assert_eq!(msg1, "Build [REDACTED:SRX] done");
    assert!(!msg1.contains("ghp_"));
    assert!(!msg1.contains('\x1b'));
    assert!(!msg1.contains('\u{202E}'));

    // Duplicate messages are NOT suppressed and sequences increment monotonically.
    let seq2 = a11y
        .announce_live_region(LiveRegionPoliteness::Assertive, "Build [REDACTED:SRX] done")
        .unwrap_or_else(|| panic!("expected seq2"));
    assert_eq!(seq2, 2);
    assert_eq!(a11y.immediate_live_flushes, 1);
    assert_eq!(a11y.immediate_focus_flushes, 0);

    // Empty / control-only announcements are dropped.
    assert_eq!(
        a11y.announce_live_region(LiveRegionPoliteness::Polite, "\x1b[31m\0\u{2066}   \n\t"),
        None
    );

    // Embedded NUL, bidi, zero-width, and C1 sequences cannot evade secret redaction.
    let tricky = "Key \u{202E}gh\0p_12\u{200B}3456\u{009B}31m7890\u{0090}hidden\u{009C}abcdef";
    let seq_tricky = a11y
        .announce_live_region(LiveRegionPoliteness::Polite, tricky)
        .unwrap_or_else(|| panic!("expected seq_tricky"));
    assert_eq!(seq_tricky, 3);
    let msg_tricky = &a11y
        .live_announcements()
        .back()
        .unwrap_or_else(|| panic!("missing"))
        .message;
    assert_eq!(msg_tricky, "Key [REDACTED:SRX]");
    assert!(!msg_tricky.contains("ghp_"));
    assert!(!msg_tricky.contains("hidden"));

    // TvSanitizedView strips bidi/ANSI/controls before secret redaction too.
    let tv_view = TvSanitizedView::new(
        "Alert gh\u{202E}p_1234567890\0abcdef\u{009D}0;t\u{009C}!",
        "OK",
        5,
        0,
        None,
    );
    assert!(!tv_view.title.contains("ghp_"));
    assert!(tv_view.title.contains("[REDACTED:SRX]"));

    // Raw & output byte caps enforced on UTF-8 char boundaries.
    let huge = "é".repeat(MAX_LIVE_REGION_RAW_BYTES);
    let _ = a11y.announce_live_region(LiveRegionPoliteness::Polite, &huge);
    let last = a11y
        .live_announcements()
        .back()
        .unwrap_or_else(|| panic!("expected bounded entry"));
    assert!(last.message.len() <= MAX_LIVE_REGION_BYTES);

    // Ring buffer evicts oldest (lowest seq) entries past MAX_LIVE_ANNOUNCEMENTS.
    let before_burst = a11y.live_announcements().back().map_or(0, |a| a.seq);
    for i in 0..(MAX_LIVE_ANNOUNCEMENTS + 5) {
        let _ = a11y.announce_live_region(LiveRegionPoliteness::Polite, &format!("msg {i}"));
    }
    assert_eq!(a11y.live_announcements().len(), MAX_LIVE_ANNOUNCEMENTS);
    let first_kept = a11y
        .live_announcements()
        .front()
        .unwrap_or_else(|| panic!("expected front"));
    assert_eq!(first_kept.seq, before_burst + 6);
    assert_eq!(first_kept.message, "msg 5");
    let drained = a11y.drain_live_announcements();
    assert_eq!(drained.len(), MAX_LIVE_ANNOUNCEMENTS);
    assert!(a11y.live_announcements().is_empty());

    // Keybindings expose F6 and Shift+F6; CycleFocusLandmark is mutating (blocked on TV kiosk).
    let kb = KeybindingResolver::with_defaults();
    let flags = BTreeSet::new();
    assert_eq!(
        kb.resolve("F6", KeymapMode::Cua, &flags),
        Some("focus.next_landmark")
    );
    assert_eq!(
        kb.resolve("Shift+F6", KeymapMode::Vim, &flags),
        Some("focus.prev_landmark")
    );
    assert!(UiIntent::CycleFocusLandmark { reverse: false }.is_mutating());

    // Overlay focus trap distinguishes blocking overlays from UndoToast.
    let mut overlays = OverlayDispatcher::new();
    assert!(!overlays.has_focus_trap());
    overlays.push(OverlayKind::UndoToast);
    assert!(!overlays.has_focus_trap());
    overlays.push(OverlayKind::Modal);
    assert!(overlays.has_focus_trap());
}

#[test]
fn def005_a11y_latency_gate_enforces_cadence_and_interactive_flush() {
    use srx_kit::{
        A11Y_MAX_INTERACTIVE_FLUSH_US, A11Y_MAX_INTERVAL_MS, A11Y_MIN_INTERVAL_MS, A11yAdapter,
        A11yLatencyBudget, A11ySemanticBlock, ThrottledA11yAdapter,
    };

    let budget = A11yLatencyBudget::default();
    assert_eq!(budget.min_interval_ms, A11Y_MIN_INTERVAL_MS);
    assert_eq!(budget.max_interval_ms, A11Y_MAX_INTERVAL_MS);
    assert_eq!(
        budget.max_interactive_flush_us,
        A11Y_MAX_INTERACTIVE_FLUSH_US
    );

    // Passing case: 80 ms cadence (12.5 Hz) with immediate focus flush.
    let mut ok = ThrottledA11yAdapter::new(80);
    for tick in 0..5u64 {
        ok.enqueue_semantic_block(A11ySemanticBlock {
            id: tick,
            role: "log".to_owned(),
            label: "stream".to_owned(),
            osc133_zone: Some('C'),
            osc7501_state: None,
            collapsed: false,
        });
        assert!(ok.flush_if_due(tick * 80));
    }
    ok.flush_focus_change(42);
    ok.record_interactive_flush_us(120);
    let pass_report = ok.evaluate_latency_gate(&budget);
    assert!(pass_report.passed, "expected pass: {pass_report:?}");
    assert_eq!(pass_report.flushed_batches, 5);
    assert_eq!(pass_report.observed_min_interval_ms, Some(80));
    assert!((pass_report.observed_stream_hz - 12.5).abs() < 0.1);

    // Fail closed when interactive flush latency breaches 1,000 us.
    ok.record_interactive_flush_us(A11Y_MAX_INTERACTIVE_FLUSH_US + 1);
    let slow_focus = ok.evaluate_latency_gate(&budget);
    assert!(!slow_focus.passed);
    assert!(
        slow_focus
            .failure_reason
            .as_deref()
            .is_some_and(|r| r.contains("max_interactive_flush_us"))
    );

    // Fail closed when streaming cadence falls below 10 Hz.
    let mut slow_stream = ThrottledA11yAdapter::new(100);
    for tick in 0..3u64 {
        slow_stream.enqueue_semantic_block(A11ySemanticBlock {
            id: tick,
            role: "log".to_owned(),
            label: "stream".to_owned(),
            osc133_zone: Some('C'),
            osc7501_state: None,
            collapsed: false,
        });
        assert!(slow_stream.flush_if_due(tick * 250));
    }
    slow_stream.flush_focus_change(1);
    let slow_rate = slow_stream.evaluate_latency_gate(&budget);
    assert!(!slow_rate.passed);
    assert!(
        slow_rate
            .failure_reason
            .as_deref()
            .is_some_and(|r| r.contains("observed_stream_hz"))
    );

    // Fail closed when immediate focus flush is missing.
    let mut no_focus = ThrottledA11yAdapter::new(80);
    no_focus.enqueue_semantic_block(A11ySemanticBlock {
        id: 1,
        role: "log".to_owned(),
        label: "stream".to_owned(),
        osc133_zone: Some('A'),
        osc7501_state: None,
        collapsed: false,
    });
    assert!(no_focus.flush_if_due(0));
    let missing_focus = no_focus.evaluate_latency_gate(&budget);
    assert!(!missing_focus.passed);
    assert!(
        missing_focus
            .failure_reason
            .as_deref()
            .is_some_and(|r| r.contains("focus flush"))
    );

    // Queue overflow counts dropped stream blocks deterministically.
    let mut overflow = ThrottledA11yAdapter::new(80);
    for i in 0..1_030u64 {
        overflow.enqueue_semantic_block(A11ySemanticBlock {
            id: i,
            role: "log".to_owned(),
            label: "burst".to_owned(),
            osc133_zone: Some('C'),
            osc7501_state: None,
            collapsed: false,
        });
    }
    assert!(overflow.flush_if_due(0));
    overflow.flush_focus_change(9);
    let overflow_report = overflow.evaluate_latency_gate(&budget);
    assert!(overflow_report.passed);
    assert_eq!(overflow_report.dropped_stream_blocks, 6);
}

#[test]
fn plan_dag_manhattan_culling_kanban_and_term_importers() {
    use srx_kit::{
        PlanBoardModel, PlanEdge, PlanNode, PlanViewport, TerminalImportError,
        TerminalImportFormat, import_terminal_config,
    };
    use std::time::Instant;

    let mut board = PlanBoardModel::new();
    for i in 0..250usize {
        board.nodes.push(PlanNode {
            id: format!("t-{i}"),
            label: format!("Task {i}"),
            epic: if i % 2 == 0 {
                "e-alpha".to_owned()
            } else {
                "e-beta".to_owned()
            },
            status: match i % 4 {
                0 => "done",
                1 => "wip",
                2 => "blocked",
                _ => "todo",
            }
            .to_owned(),
        });
        if i > 0 {
            board.edges.push(PlanEdge {
                from: format!("t-{}", i - 1),
                to: format!("t-{i}"),
                cycle_conflict: false,
            });
        }
    }

    let kanban = board.kanban_view();
    assert_eq!(
        kanban.done.len() + kanban.in_progress.len() + kanban.blocked.len() + kanban.todo.len(),
        250
    );

    let start = Instant::now();
    let frame = board.cull_viewport(
        PlanViewport {
            pan_x: 0,
            pan_y: 0,
            zoom_bps: 10_000,
            width: 800,
            height: 600,
        },
        true,
        &[],
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 25,
        "frustum cull too slow: {elapsed:?}"
    );
    assert!(frame.culled_nodes > 200);
    assert!(!frame.visible_nodes.is_empty());
    for edge in &frame.visible_edges {
        for pair in edge.waypoints.windows(2) {
            assert!(pair[0].x == pair[1].x || pair[0].y == pair[1].y);
        }
    }

    // Collapsing an epic removes its nodes from the routed output.
    let collapsed = board.cull_viewport(PlanViewport::default(), true, &["e-alpha".to_owned()]);
    assert_eq!(collapsed.total_nodes, 125);

    // Passive terminal config importers strip unsafe keys across all 5 formats.
    let ghostty = import_terminal_config(
        TerminalImportFormat::Ghostty,
        "font-family = JetBrains Mono\nfont-size = 14\nbackground = #0b1016\ncommand = /bin/sh\n",
    )
    .unwrap_or_else(|e| panic!("ghostty import: {e}"));
    assert_eq!(ghostty.font_family.as_deref(), Some("JetBrains Mono"));
    assert_eq!(ghostty.font_size, Some(14));
    assert_eq!(ghostty.background_hex.as_deref(), Some("#0b1016"));
    assert_eq!(ghostty.ignored_unsafe_keys, vec!["command".to_owned()]);

    let kitty = import_terminal_config(
        TerminalImportFormat::Kitty,
        "font_family Fira Code\ninclude other.conf\n",
    )
    .unwrap_or_else(|e| panic!("kitty import: {e}"));
    assert_eq!(kitty.font_family.as_deref(), Some("Fira Code"));
    assert_eq!(kitty.ignored_unsafe_keys, vec!["include".to_owned()]);

    let warp = import_terminal_config(
        TerminalImportFormat::Warp,
        "name: Sharbh\naccent: \"#e8842a\"\nbackground: \"#0b1016\"\nstartup_script: $(evil)\n",
    )
    .unwrap_or_else(|e| panic!("warp import: {e}"));
    assert_eq!(warp.theme_name.as_deref(), Some("Sharbh"));
    assert_eq!(warp.ignored_unsafe_keys, vec!["startup_script".to_owned()]);

    let conductor = import_terminal_config(
        TerminalImportFormat::Conductor,
        "theme: dark\nhooks: run-me\n",
    )
    .unwrap_or_else(|e| panic!("conductor import: {e}"));
    assert_eq!(conductor.ignored_unsafe_keys, vec!["hooks".to_owned()]);

    let orca = import_terminal_config(
        TerminalImportFormat::OrcaYaml,
        "cursor_style: bar\nexec: \"$(id)\"\n",
    )
    .unwrap_or_else(|e| panic!("orca import: {e}"));
    assert_eq!(orca.cursor_style.as_deref(), Some("bar"));
    assert_eq!(orca.ignored_unsafe_keys, vec!["exec".to_owned()]);

    let huge = "a".repeat(srx_kit::MAX_TERMINAL_CONFIG_BYTES + 1);
    assert!(matches!(
        import_terminal_config(TerminalImportFormat::Ghostty, &huge),
        Err(TerminalImportError::TooLarge)
    ));
}

#[test]
fn kit_term_import_mcp_host_and_mermaid_hardening() -> Result<(), Box<dyn std::error::Error>> {
    use srx_kit::mcp_host::{MAX_WIDGET_FALLBACK_NODES, MAX_WIDGET_TITLE_BYTES};
    use srx_kit::term_import::MAX_IGNORED_UNSAFE_KEYS;
    use srx_kit::{TerminalImportFormat, import_terminal_config};

    // Terminal importer: shell subst, expanded unsafe keys, BiDi reject, quoted scrollback, cap.
    let imported = import_terminal_config(
        TerminalImportFormat::Ghostty,
        "font-family = \"Bad\u{202E}Font\"\ntheme = \"Bad\u{200F}Theme\"\nscrollback-limit = \"1200\"\ninitial-command = id\nallow_remote_control = yes\nenv = FOO=bar\nfont_family = \"${HOME}/evil\"\ncursor-style = \"bar | id\"\n",
    )?;
    assert_eq!(imported.font_family, None);
    assert_eq!(imported.theme_name, None);
    assert_eq!(imported.scrollback_lines, Some(1200));
    assert!(
        imported
            .ignored_unsafe_keys
            .contains(&"initial-command".to_owned())
    );
    assert!(
        imported
            .ignored_unsafe_keys
            .contains(&"allow_remote_control".to_owned())
    );
    assert!(imported.ignored_unsafe_keys.contains(&"env".to_owned()));
    assert!(
        imported
            .ignored_unsafe_keys
            .contains(&"font_family".to_owned())
    );
    assert!(
        imported
            .ignored_unsafe_keys
            .contains(&"cursor-style".to_owned())
    );

    let flood = (0..400).map(|_| "command = /bin/sh\n").collect::<String>();
    let capped = import_terminal_config(TerminalImportFormat::Ghostty, &flood)?;
    assert_eq!(capped.ignored_unsafe_keys.len(), MAX_IGNORED_UNSAFE_KEYS);

    // MCP Apps host: encoded traversal, BiDi, MIME allowlist, title/fallback caps.
    let mut host = DefaultMcpAppHost::new();
    for bad_uri in [
        "ui://panel/%2e%2e/secret",
        "ui://panel%2fsub",
        "ui://panel/\u{202E}txt",
    ] {
        assert!(matches!(
            host.mount(McpAppManifest {
                uri: McpAppUri(bad_uri.to_owned()),
                title: "Widget".to_owned(),
                mime_type: "text/html".to_owned(),
                max_payload_bytes: 128,
                requested_caps: Vec::new(),
                tui_fallback: Vec::new(),
            }),
            Err(SurfaceError::InvalidWidgetUri { .. })
        ));
    }
    assert!(
        host.mount(McpAppManifest {
            uri: McpAppUri("ui://panel/fallback".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "application/vnd.srx.fallback+json".to_owned(),
            max_payload_bytes: 128,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .is_ok()
    );
    for bad_mime in [
        "application/javascript",
        "application/x-sh",
        "text/html-evil",
        "text/html;x=<script>",
    ] {
        assert!(
            host.mount(McpAppManifest {
                uri: McpAppUri("ui://panel".to_owned()),
                title: "Widget".to_owned(),
                mime_type: bad_mime.to_owned(),
                max_payload_bytes: 128,
                requested_caps: Vec::new(),
                tui_fallback: Vec::new(),
            })
            .is_err()
        );
    }
    assert!(
        host.mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "t".repeat(MAX_WIDGET_TITLE_BYTES + 1),
            mime_type: "text/html".to_owned(),
            max_payload_bytes: 128,
            requested_caps: Vec::new(),
            tui_fallback: Vec::new(),
        })
        .is_err()
    );
    assert!(
        host.mount(McpAppManifest {
            uri: McpAppUri("ui://panel".to_owned()),
            title: "Widget".to_owned(),
            mime_type: "text/html".to_owned(),
            max_payload_bytes: 128,
            requested_caps: Vec::new(),
            tui_fallback: (0..=MAX_WIDGET_FALLBACK_NODES)
                .map(|_| TuiFallbackNode::Text("x".to_owned()))
                .collect(),
        })
        .is_err()
    );
    let ok_id = host.mount(McpAppManifest {
        uri: McpAppUri("ui://panel".to_owned()),
        title: "Panel".to_owned(),
        mime_type: "text/html;profile=mcp-app".to_owned(),
        max_payload_bytes: 128,
        requested_caps: Vec::new(),
        tui_fallback: Vec::new(),
    })?;
    assert!(ok_id > 0);

    // Mermaid sanitizer: whitespace-obfuscated schemes, inline directives, entities, C1/BiDi.
    let raw = [
        "flowchart TD",
        "A --> B",
        "C[javascript :alert(1)]",
        "D[data :text/html,hi]",
        "E --> F %%{init: {}}%%",
        "G[&lt;script&gt;]",
        "H[\u{0085}ctrl]",
        "I[\u{202E}bidi]",
    ]
    .join("\n");
    let sanitized = sanitize_mermaid_block(&raw)?;
    assert_eq!(sanitized, "flowchart TD\nA --> B");
    Ok(())
}

#[test]
fn morph_canonical_golden_vectors_match_checked_in_fixture() {
    let actual = srx_kit::morph::canonical_golden_vectors_yaml();
    let expected = include_str!("fixtures/morph_golden_vectors.yaml");
    assert_eq!(actual, expected);
    assert_eq!(actual.matches("  - name: ").count(), 20);
    for needle in [
        "name: manual_240hz_layered_opaque",
        "name: manual_240hz_explicit_vibrancy",
        "name: manual_360hz_layered_opaque",
        "name: manual_480hz_layered_opaque",
        "name: manual_540hz_layered_opaque",
        "name: manual_144hz_optical_workstation",
        "name: manual_480hz_optical_opaque",
        "name: zero_refresh_fallback_60hz",
        "name: org_mdm_tighten_only_flat",
        "name: thermal_critical_clamp",
        "name: os_reduced_motion_and_transparency",
        "blur_enabled: false",
        "pacing_us: 4170",
        "pacing_us: 16666",
    ] {
        assert!(actual.contains(needle), "missing vector fragment: {needle}");
    }
}

#[test]
fn morph_28_curated_vectors_match_prangri_fixture() {
    use srx_kit::morph::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityClampMask, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
        FidelityPowerSource, FidelityPressureEvent, FidelityProbeHealthMap, FidelityRemoteKind,
        FidelityThermalLevel, HostPolicyCeiling, RefreshRate, TierRange,
    };
    use srx_proto::FidelityProfile;

    let parse_tier = |raw: &str| match raw {
        "0" => FidelityProfile::Plain,
        "1" => FidelityProfile::Solid,
        "2" => FidelityProfile::Flat,
        "3" => FidelityProfile::Balanced,
        "4" => FidelityProfile::Layered,
        "5" => FidelityProfile::Optical,
        other => panic!("invalid tier '{other}'"),
    };
    let parse_bool = |raw: &str| match raw {
        "0" => false,
        "1" => true,
        other => panic!("invalid bool '{other}'"),
    };
    let parse_hex_u16 = |raw: &str| {
        let trimmed = raw
            .strip_prefix("0x")
            .unwrap_or_else(|| panic!("expected 0x prefix in '{raw}'"));
        u16::from_str_radix(trimmed, 16).unwrap_or_else(|e| panic!("bad hex '{raw}': {e}"))
    };

    let vectors = include_str!("fixtures/morph_vectors_v1.txt");
    let mut executed = 0usize;
    for raw_line in vectors.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        assert_eq!(cols.len(), 26, "vector line column count mismatch: {line}");
        let id = cols[0];
        let min_tier = parse_tier(cols[1]);
        let max_tier = parse_tier(cols[2]);
        let refresh_mhz: u32 = cols[3]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad refresh_mhz: {e}"));
        let adapter_kind = match cols[4] {
            "hw_d" => FidelityAdapterKind::HardwareDiscrete,
            "hw_i" => FidelityAdapterKind::HardwareIntegrated,
            "sw" => FidelityAdapterKind::Software,
            "headless" => FidelityAdapterKind::Headless,
            other => panic!("{id}: bad adapter '{other}'"),
        };
        let power_source = match cols[5] {
            "ac" => FidelityPowerSource::Ac,
            "bat" => FidelityPowerSource::Battery,
            "low" => FidelityPowerSource::LowPowerBattery,
            "unk" => FidelityPowerSource::Unknown,
            other => panic!("{id}: bad power '{other}'"),
        };
        let thermal_level = match cols[6] {
            "nom" => FidelityThermalLevel::Nominal,
            "fair" => FidelityThermalLevel::Fair,
            "ser" => FidelityThermalLevel::Serious,
            "crit" => FidelityThermalLevel::Critical,
            other => panic!("{id}: bad thermal '{other}'"),
        };
        let remote_kind = match cols[7] {
            "local" => FidelityRemoteKind::Local,
            "rdp" => FidelityRemoteKind::Rdp,
            "vnc" => FidelityRemoteKind::Vnc,
            "ssh" => FidelityRemoteKind::Ssh,
            "headless" => FidelityRemoteKind::Headless,
            other => panic!("{id}: bad remote '{other}'"),
        };
        let probe_health = if parse_bool(cols[8]) {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        };
        let backdrop_mode = match cols[9] {
            "auto" => FidelityBackdropMode::Auto,
            "opaque" => FidelityBackdropMode::Opaque,
            "scrim" => FidelityBackdropMode::ScrimOnly,
            "vib" => FidelityBackdropMode::Vibrancy,
            other => panic!("{id}: bad backdrop_mode '{other}'"),
        };
        let theme_index: u8 = cols[10]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad theme_idx: {e}"));
        let range = if (min_tier as u8) > (max_tier as u8) {
            TierRange::new(max_tier, max_tier)
        } else {
            TierRange::new(min_tier, max_tier)
        };
        let snap = FidelityHostSnapshot {
            surface_range: range,
            refresh_rate: RefreshRate::from_millihertz(refresh_mhz),
            adapter_kind,
            power_source,
            thermal_level,
            remote_kind,
            probe_health,
            backdrop_mode,
            theme_index,
            reduced_motion: parse_bool(cols[11]),
            reduced_transparency: parse_bool(cols[12]),
            high_contrast: parse_bool(cols[13]),
            true_black_oled: parse_bool(cols[14]),
            memory_pressure: parse_bool(cols[15]),
            software_fallback: parse_bool(cols[16]),
        };

        let mut kernel = FidelityPolicyKernel::new(snap, 0);
        let req_mode = match cols[17] {
            "auto" => FidelityMode::Auto,
            "p0" => FidelityMode::Pinned(FidelityProfile::Plain),
            "p1" => FidelityMode::Pinned(FidelityProfile::Solid),
            "p2" => FidelityMode::Pinned(FidelityProfile::Flat),
            "p3" => FidelityMode::Pinned(FidelityProfile::Balanced),
            "p4" => FidelityMode::Pinned(FidelityProfile::Layered),
            "p5" => FidelityMode::Pinned(FidelityProfile::Optical),
            other => panic!("{id}: bad req_mode '{other}'"),
        };
        let _ = kernel.set_mode(req_mode, 0);

        if cols[18] != "none" {
            let max_ceil = parse_tier(cols[18]);
            let _ = kernel.apply_external_pressure(
                FidelityPressureEvent {
                    host_ceiling: Some(HostPolicyCeiling {
                        max_tier: max_ceil,
                        domain_id: 1,
                        reason_code: 1,
                    }),
                    pressure_active: true,
                    ..FidelityPressureEvent::default()
                },
                10,
            );
        }

        if cols[19] != "none" {
            let mut now_ms = 0u64;
            for stage in cols[19].split(';') {
                let parts: Vec<&str> = stage.split(':').collect();
                assert_eq!(parts.len(), 3, "{id}: bad stage '{stage}'");
                let count: u32 = parts[0]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad count: {e}"));
                let frame_us: u64 = parts[1]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad frame_us: {e}"));
                let step_ms: u64 = parts[2]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad step_ms: {e}"));
                for _ in 0..count {
                    now_ms = now_ms.saturating_add(step_ms);
                    let _ = kernel.record_frame(frame_us, now_ms);
                }
            }
        }

        let exp_tier = parse_tier(cols[20]);
        let exp_mask = FidelityClampMask::from_bits(parse_hex_u16(cols[21]));
        let exp_opaque = parse_bool(cols[22]);
        let exp_osc: u8 = cols[23]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad exp_osc: {e}"));
        let exp_latched = parse_bool(cols[24]);
        let exp_ewma_min: u64 = cols[25]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad exp_ewma_min: {e}"));

        let st = kernel.state();
        assert_eq!(st.effective, exp_tier, "{id}: effective tier mismatch");
        assert_eq!(
            st.clamp_mask,
            exp_mask,
            "{id}: clamp_mask mismatch (got 0x{:04x}, exp 0x{:04x})",
            st.clamp_mask.bits(),
            exp_mask.bits()
        );
        let is_opaque = st.backdrop == EffectiveBackdropPresentation::OpaqueOccluded;
        assert_eq!(is_opaque, exp_opaque, "{id}: backdrop opacity mismatch");
        assert_eq!(st.oscillation_level, exp_osc, "{id}: oscillation mismatch");
        assert_eq!(
            st.session_latched, exp_latched,
            "{id}: session_latched mismatch"
        );
        assert!(
            st.ewma_p95_us >= exp_ewma_min,
            "{id}: ewma_p95_us {} < expected min {exp_ewma_min}",
            st.ewma_p95_us
        );
        executed += 1;
    }
    assert_eq!(executed, 30, "expected 30 curated vectors, got {executed}");
}

#[test]
#[allow(deprecated)]
fn density_profile_maps_workspace_modes_to_4px_grid() {
    use srx_kit::DensityProfile;

    let spacious = DensityProfile::for_mode(WorkspaceMode::ThreadFirst);
    let compact = DensityProfile::for_mode(WorkspaceMode::IdeFull);
    assert_eq!(spacious, DensityProfile::Spacious);
    assert_eq!(spacious.card_pad_px(), 12.0);
    assert_eq!(spacious.section_gap_px(), 12.0);
    assert_eq!(compact, DensityProfile::Compact);
    assert_eq!(compact.card_pad_px(), 8.0);
    assert_eq!(compact.section_gap_px(), 8.0);
}

#[test]
fn user_surface_config_parses_updates_comments_and_refuses_symlinks() {
    use srx_kit::{
        BackdropMode, FidelityProfile, SurfaceProfilePref, UserSurfaceConfig,
        read_user_global_surface_config_from_text, update_surface_config_toml,
        write_user_surface_config,
    };

    let sample = "\
[fonts]
font_profile = \"sharbh-nf\"
profile = \"full\"

[surface]
profile = \"flat\" # keep comment
level_pct = 40
backdrop_mode = \"vibrancy\"

[theme]
profile = \"full\"
";
    let parsed = read_user_global_surface_config_from_text(sample);
    assert_eq!(
        parsed.profile,
        Some(SurfaceProfilePref::Fixed(FidelityProfile::Flat))
    );
    assert_eq!(parsed.level_pct, Some(40));
    assert_eq!(parsed.backdrop_mode, Some(BackdropMode::Vibrancy));

    // Reject control characters and BiDi overrides.
    let hostile = "\
[surface]
profile = \"full\u{202E}\"
level_pct = 150
backdrop_mode = \"opaque\x07\"
";
    let hostile_parsed = read_user_global_surface_config_from_text(hostile);
    assert_eq!(hostile_parsed, UserSurfaceConfig::default());

    // Update preserves comments and other sections without duplicating [surface].
    let updated = update_surface_config_toml(
        sample,
        UserSurfaceConfig {
            profile: Some(SurfaceProfilePref::Fixed(FidelityProfile::Balanced)),
            level_pct: Some(60),
            backdrop_mode: Some(BackdropMode::Opaque),
            density: None,
        },
    );
    assert_eq!(updated.matches("[surface]").count(), 1);
    assert!(updated.contains("profile = \"balanced\" # keep comment"));
    assert!(updated.contains("level_pct = 60"));
    assert!(updated.contains("backdrop_mode = \"opaque\""));
    assert!(updated.contains("font_profile = \"sharbh-nf\""));
    assert!(updated.contains("[theme]\nprofile = \"full\""));

    // Append [surface] when absent without duplicating on repeated update.
    let base = "[fonts]\nfont_profile = \"system-native\"\n";
    let appended = update_surface_config_toml(
        base,
        UserSurfaceConfig {
            profile: Some(SurfaceProfilePref::Auto),
            level_pct: Some(100),
            backdrop_mode: None,
            density: None,
        },
    );
    assert_eq!(appended.matches("[surface]").count(), 1);
    assert!(appended.contains("[surface]\nprofile = \"auto\"\nlevel_pct = 100"));

    // Atomic round-trip write, 0o600 permissions, and symlink refusal.
    let dir = std::env::temp_dir().join(format!("srx-kit-surface-cfg-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let cfg_path = dir.join("config.toml");
    write_user_surface_config(
        &cfg_path,
        UserSurfaceConfig {
            profile: Some(SurfaceProfilePref::Fixed(FidelityProfile::Layered)),
            level_pct: Some(80),
            backdrop_mode: Some(BackdropMode::Opaque),
            density: None,
        },
    )
    .unwrap_or_else(|e| panic!("write cfg: {e}"));
    let text = std::fs::read_to_string(&cfg_path).unwrap_or_else(|e| panic!("read cfg: {e}"));
    let round_trip = read_user_global_surface_config_from_text(&text);
    assert_eq!(
        round_trip.profile,
        Some(SurfaceProfilePref::Fixed(FidelityProfile::Layered))
    );
    assert_eq!(round_trip.level_pct, Some(80));
    assert_eq!(round_trip.backdrop_mode, Some(BackdropMode::Opaque));

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let mode = std::fs::symlink_metadata(&cfg_path)
            .unwrap_or_else(|e| panic!("stat: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        let link = dir.join("link.toml");
        symlink(&cfg_path, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(
            write_user_surface_config(
                &link,
                UserSurfaceConfig {
                    profile: Some(SurfaceProfilePref::Auto),
                    level_pct: None,
                    backdrop_mode: None,
                    density: None,
                },
            )
            .is_err()
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn srx_cap_ring_exports_morph_and_density_and_fixes_ts_zero_drop() {
    use srx_kit::{
        DensityClampReason, DensitySource, DensityTransitionRecord, FidelityProfile,
        MAX_DENSITY_TRANSITION_RECORDS, MorphTransitionRecord, UiDensity,
    };

    let mut ring = SrxCapRing::new(4096);
    ring.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ui".to_owned(),
        detail: "boot".to_owned(),
        pinned_startup: true,
    });
    // timestamp_sec == 0 must not drop subsequent zero or positive timestamps.
    ring.record(UiTelemetryEvent {
        timestamp_sec: 0,
        category: "font".to_owned(),
        detail: "first-zero".to_owned(),
        pinned_startup: false,
    });
    ring.record(UiTelemetryEvent {
        timestamp_sec: 0,
        category: "font".to_owned(),
        detail: "second-zero".to_owned(),
        pinned_startup: false,
    });
    ring.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ui".to_owned(),
        detail: "ts-one".to_owned(),
        pinned_startup: false,
    });
    ring.record(UiTelemetryEvent {
        timestamp_sec: 1,
        category: "ui".to_owned(),
        detail: "ts-one-dup-dropped".to_owned(),
        pinned_startup: false,
    });

    ring.record_morph_startup(MorphTransitionRecord {
        from: FidelityProfile::Balanced,
        to: FidelityProfile::Flat,
        reason: None,
        cooldown_ms: 0,
        reported_display_hz: 60,
        active_pacing_hz: 60,
        p99_frame_us: 8_000,
        frames_missed_deadline: 0,
        timestamp_ms: 100,
    });
    ring.record_morph_transition(MorphTransitionRecord {
        from: FidelityProfile::Flat,
        to: FidelityProfile::Layered,
        reason: None,
        cooldown_ms: 500,
        reported_display_hz: 120,
        active_pacing_hz: 120,
        p99_frame_us: 6_500,
        frames_missed_deadline: 0,
        timestamp_ms: 200,
    });
    ring.record_density_startup(DensityTransitionRecord {
        from: UiDensity::Normal,
        to: UiDensity::Normal,
        source: DensitySource::Default,
        clamp_reason: None,
        timestamp_sec: 1,
        frame_repaint_count: 1,
    });
    for i in 0..(MAX_DENSITY_TRANSITION_RECORDS + 3) {
        let from = if i % 2 == 0 {
            UiDensity::Normal
        } else {
            UiDensity::Compact
        };
        let to = from.cycle();
        ring.record_density_transition(DensityTransitionRecord {
            from,
            to,
            source: DensitySource::Interactive,
            clamp_reason: if i == 0 {
                Some(DensityClampReason::TerminalTooNarrow)
            } else {
                None
            },
            timestamp_sec: 1, // rapid burst bypasses 1/s limiter
            frame_repaint_count: 1,
        });
    }
    assert_eq!(
        ring.density_transitions().len(),
        MAX_DENSITY_TRANSITION_RECORDS
    );
    assert!(ring.density_startup_verdict().is_some());

    let lines = ring
        .export_lines()
        .unwrap_or_else(|e| panic!("export: {e}"));
    assert!(lines.iter().any(|l| l.starts_with("[startup] ui boot")));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[morph_startup] from=balanced to=flat"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[morph_transition] from=flat to=layered"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[density_startup] from=normal to=normal source=default"))
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with("[density_transition]"))
            .count(),
        MAX_DENSITY_TRANSITION_RECORDS
    );
    assert!(lines.iter().any(|l| l.contains("first-zero")));
    assert!(lines.iter().any(|l| l.contains("second-zero")));
    assert!(lines.iter().any(|l| l.contains("ts-one")));
    assert!(!lines.iter().any(|l| l.contains("ts-one-dup-dropped")));
}

#[test]
fn srxcap_ring_records_boot_and_shell_perf_telemetry_with_redaction_and_bounds() {
    use srx_kit::{MAX_SHELL_PERF_RECORDS, ShellBootTelemetry, ShellPerfMetric, ShellPerfRecord};

    let mut ring = SrxCapRing::new(4096);
    ring.record_boot_telemetry(ShellBootTelemetry {
        ttfp_ms: 42,
        interactive_ms: 118,
        layout_migration_outcome: "v1_to_v2 ghp_1234567890abcdefghijklmnop".to_owned(),
    });
    // Second boot call must not overwrite pinned record.
    ring.record_boot_telemetry(ShellBootTelemetry {
        ttfp_ms: 999,
        interactive_ms: 999,
        layout_migration_outcome: "ignored".to_owned(),
    });
    let boot = ring
        .boot_telemetry()
        .unwrap_or_else(|| panic!("expected boot telemetry"));
    assert_eq!(boot.ttfp_ms, 42);
    assert_eq!(boot.interactive_ms, 118);
    assert!(!boot.layout_migration_outcome.contains("ghp_1234567890"));

    let metrics = [
        ShellPerfMetric::FrameP95Us,
        ShellPerfMetric::DrawerOpenUs,
        ShellPerfMetric::DrawerSwitchUs,
        ShellPerfMetric::MemoryPssKib,
    ];
    for i in 0..(MAX_SHELL_PERF_RECORDS + 4) {
        ring.record_shell_perf(ShellPerfRecord {
            metric: metrics[i % metrics.len()],
            value: 100 + i as u64,
            timestamp_ms: 500, // rapid burst bypasses 1/s limiter
        });
    }
    assert_eq!(ring.shell_perf_records().len(), MAX_SHELL_PERF_RECORDS);

    let lines = ring
        .export_lines()
        .unwrap_or_else(|e| panic!("export: {e}"));
    assert!(lines.iter().any(|l| {
        l.starts_with(
            "[shell_boot] boot.ttfp_ms=42 boot.interactive_ms=118 layout_migration_outcome=",
        ) && !l.contains("ghp_1234567890")
    }));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[shell_perf] frame_p95_us="))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[shell_perf] drawer.open_us="))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[shell_perf] drawer.switch_us="))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("[shell_perf] memory.pss_kib="))
    );
}
