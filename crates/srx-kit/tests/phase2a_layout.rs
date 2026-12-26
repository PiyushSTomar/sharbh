//! Phase 2A `srx-kit` regression tests and golden-vector parity checks (`design/reliability.md`).

use srx_kit::{
    ClampReason, DockPanelKind, DockSide, DockState, FidelityProfile, GpuAdapterKind,
    HostCapabilitySnapshot, LayoutTree, MAX_TABS_PER_PANE, MAX_TREE_INDENT_DEPTH, MAX_TREE_NODES,
    ModalLayoutModel, MorphPolicyEngine, MorphSliderState, OverflowBarItem, PaneGroup, PowerSource,
    ProbeHealth, ProbeHealthMap, RemoteKind, TextInputModel, ThermalLevel, TierRange, UiDensity,
    VirtualTreeModel, VirtualTreeNode, clamp_dock_widths, display_cell_width,
    effective_tui_density, expand_tabs, pack_overflow_bar, truncate_to_display_width,
    utf16_to_byte_offset,
};

fn parse_u32(raw: &str, label: &str) -> u32 {
    raw.trim()
        .parse::<u32>()
        .unwrap_or_else(|e| panic!("bad u32 for {label} ({raw:?}): {e}"))
}

fn unescape_yaml_str(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let mut out = String::new();
    let mut chars = trimmed.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.next() == Some('u') {
            let hex: String = chars.by_ref().take(4).collect();
            let code = u32::from_str_radix(&hex, 16)
                .unwrap_or_else(|e| panic!("bad \\u escape {hex:?}: {e}"));
            let decoded = char::from_u32(code).unwrap_or_else(|| panic!("invalid scalar {code}"));
            out.push(decoded);
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn golden_vectors_yaml_matches_srx_kit_helpers() {
    let yaml = include_str!("fixtures/layout_golden_vectors.yaml");
    let mut section = "";
    let mut cur_name = String::new();
    let mut cur_input = String::new();
    let mut checked = 0usize;

    for raw in yaml.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if matches!(
            line,
            "dock_clamping:" | "display_cell_width:" | "overflow_bar:"
        ) {
            section = line.trim_end_matches(':');
            continue;
        }
        if let Some(v) = line.strip_prefix("- name:") {
            cur_name = v.trim().to_owned();
        } else if let Some(v) = line.strip_prefix("input:") {
            cur_input = unescape_yaml_str(v);
        } else if let Some(v) = line.strip_prefix("expect:") {
            let expect = v.trim().trim_matches('"');
            match section {
                "dock_clamping" => {
                    let inp: Vec<&str> = cur_input.split('|').collect();
                    assert_eq!(inp.len(), 7, "{cur_name} input arity");
                    let exp: Vec<&str> = expect.split('|').collect();
                    assert_eq!(exp.len(), 4, "{cur_name} expect arity");
                    let got = clamp_dock_widths(
                        parse_u32(inp[0], "vw"),
                        inp[1] == "1",
                        parse_u32(inp[2], "rail"),
                        inp[3] == "1",
                        parse_u32(inp[4], "insp"),
                        parse_u32(inp[5], "sash"),
                        parse_u32(inp[6], "min_c"),
                    );
                    assert_eq!(
                        (
                            got.rail_px,
                            got.inspector_px,
                            u32::from(got.rail_collapsed),
                            u32::from(got.inspector_collapsed),
                        ),
                        (
                            parse_u32(exp[0], "e_rail"),
                            parse_u32(exp[1], "e_insp"),
                            parse_u32(exp[2], "e_rcol"),
                            parse_u32(exp[3], "e_icol"),
                        ),
                        "dock vector {cur_name}"
                    );
                }
                "display_cell_width" => {
                    let exp_w = expect
                        .parse::<usize>()
                        .unwrap_or_else(|e| panic!("bad expect width in {cur_name}: {e}"));
                    assert_eq!(display_cell_width(&cur_input), exp_w, "width {cur_name}");
                }
                "overflow_bar" => {
                    let inp: Vec<&str> = cur_input.split('|').collect();
                    assert_eq!(inp.len(), 3, "{cur_name} overflow arity");
                    let exp: Vec<&str> = expect.split('|').collect();
                    assert_eq!(exp.len(), 3, "{cur_name} overflow expect arity");
                    let items: Vec<OverflowBarItem> = inp[2]
                        .split(',')
                        .map(|spec| {
                            let parts: Vec<&str> = spec.split(':').collect();
                            OverflowBarItem {
                                id: "item",
                                min_width_px: parse_u32(parts[1], "min_w"),
                                priority: parse_u32(parts[2], "prio") as u8,
                            }
                        })
                        .collect();
                    let got = pack_overflow_bar(
                        parse_u32(inp[0], "budget"),
                        parse_u32(inp[1], "gap"),
                        &items,
                    );
                    let parse_list = |s: &str| -> Vec<usize> {
                        if s.is_empty() {
                            Vec::new()
                        } else {
                            s.split(',').map(|x| parse_u32(x, "idx") as usize).collect()
                        }
                    };
                    assert_eq!(got.visible_indices, parse_list(exp[0]), "{cur_name} vis");
                    assert_eq!(got.overflow_indices, parse_list(exp[1]), "{cur_name} ovf");
                    assert_eq!(
                        got.used_width_px,
                        parse_u32(exp[2], "used"),
                        "{cur_name} used"
                    );
                }
                other => panic!("unknown section {other}"),
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 13, "expected all 13 golden vectors verified");
}

#[test]
fn dock_state_clamps_and_pane_group_respects_max_tabs_when_all_pinned() {
    assert_eq!(DockState::new(true, DockPanelKind::Project, 0).size_px, 120);
    assert_eq!(
        DockState::new(true, DockPanelKind::Project, 9_999).size_px,
        720
    );
    assert_eq!(
        DockState::new_for_side(DockSide::Left, true, DockPanelKind::Project, 50).size_px,
        160
    );
    assert_eq!(
        DockState::new_for_side(DockSide::Right, true, DockPanelKind::Agent, 999).size_px,
        720
    );
    assert_eq!(
        DockState::new_for_side(DockSide::Bottom, true, DockPanelKind::Terminal, 999).size_px,
        600
    );

    let mut group = PaneGroup::new(1);
    let mut next_id = 1u64;
    for idx in 0..MAX_TABS_PER_PANE {
        let id = group.open_tab(&mut next_id, &format!("f{idx}.rs"), "f", false, false);
        assert!(group.toggle_pin(id));
    }
    assert_eq!(group.tabs.len(), MAX_TABS_PER_PANE);
    let overflow = group.try_open_tab(&mut next_id, "extra.rs", "extra", false, false);
    assert!(overflow.is_none());
    let fallback_id = group.open_tab(&mut next_id, "extra.rs", "extra", false, false);
    assert_eq!(group.tabs.len(), MAX_TABS_PER_PANE);
    assert_eq!(fallback_id, group.active().map_or(0, |t| t.id));
}

#[test]
fn layout_tree_morph_reassigns_hidden_focused_pane() {
    let mut tree = LayoutTree::new(1360);
    assert_eq!(tree.focused_pane, Some(srx_kit::PaneId(1)));
    tree.morph();
    let focused = tree
        .focused_pane
        .unwrap_or_else(|| panic!("expected focus"));
    assert!(
        tree.panes.iter().any(|p| p.id == focused && p.visible),
        "focused pane {focused:?} must be visible after morph"
    );
}

#[test]
fn text_and_widget_models_handle_unicode_tabs_and_bounds() {
    assert_eq!(truncate_to_display_width("a日b", 2), "a");
    assert_eq!(truncate_to_display_width("a日b", 3), "a日");
    assert_eq!(expand_tabs("a\tb\n\tc", 4), "a   b\n    c");
    assert_eq!(utf16_to_byte_offset("a🔥b", 2), 1);

    let mut input = TextInputModel::new(false);
    input.insert_str("a\nb🔥");
    assert_eq!(input.text, "ab🔥");
    input.move_left();
    input.backspace();
    assert_eq!(input.text, "a🔥");

    let mut tree = VirtualTreeModel::new();
    assert_eq!(VirtualTreeModel::clamped_depth(99), MAX_TREE_INDENT_DEPTH);
    assert!(tree.push_node(VirtualTreeNode {
        id: "root".to_owned(),
        depth: 12,
        expandable: true,
        expanded: true,
    }));
    assert_eq!(tree.nodes[0].depth, MAX_TREE_INDENT_DEPTH);
    assert_eq!(tree.visible_slice(0, 10).len(), 1);
    assert_eq!(MAX_TREE_NODES, 50_000);

    let rect = ModalLayoutModel {
        desired_w: 900,
        desired_h: 700,
        margin_px: 20,
        dismissible_by_scrim: false,
    }
    .clamp_to_viewport(880, 560);
    assert_eq!(rect.width, 840);
    assert_eq!(rect.height, 520);
    assert!(rect.scrollable);
}

#[test]
fn density_aligns_98x36_and_morph_seeds_ewma_and_same_tier_critical_cap() {
    let at_98x36 = effective_tui_density(UiDensity::Normal, 98, 36, false);
    assert_eq!(at_98x36.effective, UiDensity::Compact);
    assert_eq!(at_98x36.pane_gap_cells, 0);

    let at_100x30 = effective_tui_density(UiDensity::Normal, 100, 30, false);
    assert_eq!(at_100x30.effective, UiDensity::Compact);
    assert_eq!(at_100x30.pane_gap_cells, 0);

    let mut engine = MorphPolicyEngine::new(TierRange::new(
        FidelityProfile::Flat,
        FidelityProfile::Optical,
    ));
    engine.record_frame_time_us(30_000, 100);
    assert!(
        engine.ewma_p95_us() >= 25_000,
        "first-frame EWMA must seed at p95, got {}",
        engine.ewma_p95_us()
    );

    let mut snap = HostCapabilitySnapshot {
        display_refresh_mhz: 60_000,
        gpu_kind: GpuAdapterKind::Virtual,
        power_source: PowerSource::Ac,
        thermal_state: ThermalLevel::Nominal,
        remote_session: RemoteKind::Local,
        health: ProbeHealthMap {
            gpu: ProbeHealth::Live,
            memory: ProbeHealth::Live,
            display: ProbeHealth::Live,
            ..ProbeHealthMap::default()
        },
        ..HostCapabilitySnapshot::default()
    };
    let slider = MorphSliderState {
        auto: false,
        level_pct: 100,
        preferred_profile: Some(FidelityProfile::Optical),
        active_profile: FidelityProfile::Optical,
        clamped_ceiling: None,
        clamp_reason: None,
    };
    let first = engine.evaluate(&snap, &slider, &[], 1_000);
    assert_eq!(first.profile, FidelityProfile::Flat);

    snap.thermal_state = ThermalLevel::Critical;
    let second = engine.evaluate(&snap, &slider, &[], 1_100);
    assert_eq!(second.profile, FidelityProfile::Flat);
    assert_eq!(
        engine.last_clamp_reason(),
        Some(ClampReason::ThermalSerious),
        "critical thermal cap must supersede non-immediate same-tier ceiling"
    );
}
