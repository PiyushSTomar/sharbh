use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;
use ratatui::widgets::BorderType;
use srx_icons::theme::OutputCapability;
use srx_kernel::PathRedactionContext;
use srx_kit::{DensityClampReason, UiDensity};
use srx_proto::{ContentDigest, EgressTier, FidelityProfile, SessionId, Sha256Digest};
use srx_tui::render::tui_border_type_for_morph;
use srx_tui::{
    ApprovalModal, ComposerCycleMode, LayoutMode, PickerKind, PickerModal, SlashCommandResult,
    TuiApp, TuiPane, composer_newline_hint, density_clamp_notice, effective_density_for_tui_layout,
    handle_key_event, handle_paste_event, render_app, write_user_surface_density,
};

fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn render_to_term(app: &TuiApp, cols: u16, rows: u16) -> Terminal<TestBackend> {
    let backend = TestBackend::new(cols, rows);
    let mut term = Terminal::new(backend).unwrap_or_else(|e| panic!("terminal: {e}"));
    term.draw(|f| render_app(f, app))
        .unwrap_or_else(|e| panic!("draw: {e}"));
    term
}

fn sample_approval() -> srx_proto::ApprovalCard {
    srx_proto::ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "wt-main".to_owned(),
        agent_label: "srx-agent".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["baseline".to_owned()],
        scope_summary: "Run shell command".to_owned(),
        command_preview: "rm -rf build".to_owned(),
        diff_hunks: Vec::new(),
        impacted_file_count: 1,
        impacted_symbol_count: 0,
        top_impacted_paths: vec!["build".to_owned()],
        action_risk: 3,
        reversible: false,
        tainted: false,
        session_scope_eligible: false,
        prompt_options: Vec::new(),
        arming_deadzone_ms: 0,
        expires_ns: 1_000,
    }
}

#[test]
fn minimal_chat_boot_is_centered_non_monochrome_and_opts_into_full() {
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    assert_eq!(app.layout_mode, LayoutMode::Minimal);

    let term = render_to_term(&app, 120, 40);
    let screen = buffer_text(&term);
    assert!(screen.contains("Chat/PTY"));
    assert!(!screen.contains("Sessions"));
    assert!(!screen.contains("DAG Plan"));
    assert!(!screen.contains("Diff Review"));
    assert!(!screen.contains("MCP App"));
    assert!(screen.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));

    // Verify centered column leaves blank margin on wide 120x40 viewport.
    let buf = term.backend().buffer();
    assert_eq!(buf[(0, 5)].symbol(), " ");
    assert_eq!(buf[(119, 5)].symbol(), " ");

    // Verify non-monochrome themed foreground color is applied.
    let has_rgb = buf
        .content()
        .iter()
        .any(|cell| matches!(cell.fg, Color::Rgb(_, _, _)));
    assert!(has_rgb, "expected non-monochrome TrueColor cells");

    // Opt-in to 5-pane Full split via /ide and back via /ide minimal.
    let ctx = PathRedactionContext::default();
    assert_eq!(
        app.handle_slash_command("/ide", ctx.clone()),
        SlashCommandResult::OpenedIdeWorkbench(srx_tui::IdeOverlayTab::Tasks)
    );
    assert_eq!(app.layout_mode, LayoutMode::Full);
    // Close the IdeWorkbench overlay to inspect the underlying 5-pane split.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    let full_screen = buffer_text(&render_to_term(&app, 120, 40));
    assert!(full_screen.contains("Sessions"));
    assert!(full_screen.contains("DAG Plan"));
    assert!(full_screen.contains("Diff Review"));
    assert!(full_screen.contains("MCP App"));

    assert_eq!(
        app.handle_slash_command("/ide minimal", ctx.clone()),
        SlashCommandResult::None
    );
    assert_eq!(app.layout_mode, LayoutMode::Minimal);

    // /ide toggle flips Minimal <-> Full.
    let _ = app.handle_slash_command("/ide toggle", ctx.clone());
    assert_eq!(app.layout_mode, LayoutMode::Full);
    let _ = app.handle_slash_command("/ide toggle", ctx);
    assert_eq!(app.layout_mode, LayoutMode::Minimal);

    // Explicit LayoutMode::Mini still renders Sharbh Mini.
    let mini = TuiApp::new().with_layout_mode(LayoutMode::Mini);
    let mini_screen = buffer_text(&render_to_term(&mini, 80, 24));
    assert!(mini_screen.contains("Sharbh Mini"));
}

#[test]
fn density_slash_command_leader_cycle_compact_separation_and_toml_persistence() {
    let mut app = TuiApp::new();
    let ctx = PathRedactionContext::default();

    // /compact stays strictly for LLM context compaction.
    assert_eq!(
        app.handle_slash_command("/compact", ctx.clone()),
        SlashCommandResult::TriggeredCompaction
    );
    assert_eq!(app.requested_density, UiDensity::Normal);

    // /density switches orthogonal 3-mode UiDensity without touching LayoutMode.
    assert_eq!(
        app.handle_slash_command("/density compact", ctx.clone()),
        SlashCommandResult::DensityChanged(UiDensity::Compact)
    );
    assert_eq!(app.requested_density, UiDensity::Compact);
    assert_eq!(app.layout_mode, LayoutMode::Minimal);

    assert_eq!(
        app.handle_slash_command("/density comfortable", ctx.clone()),
        SlashCommandResult::DensityChanged(UiDensity::Comfortable)
    );
    assert_eq!(app.requested_density, UiDensity::Comfortable);

    // Invalid /density prints usage and preserves state.
    assert_eq!(
        app.handle_slash_command("/density huge", ctx.clone()),
        SlashCommandResult::None
    );
    assert_eq!(app.requested_density, UiDensity::Comfortable);

    // <leader> u d cycles Comfortable -> Compact -> Normal -> Comfortable.
    for expected in [
        UiDensity::Compact,
        UiDensity::Normal,
        UiDensity::Comfortable,
    ] {
        app.open_leader();
        assert_eq!(
            app.handle_leader_key('u', ctx.clone()),
            SlashCommandResult::None
        );
        assert_eq!(
            app.handle_leader_key('d', ctx.clone()),
            SlashCommandResult::DensityChanged(expected)
        );
        assert_eq!(app.requested_density, expected);
    }

    // write_user_surface_density preserves sibling keys and comments.
    let dir = std::env::temp_dir().join(format!("srx-tui-density-cfg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let cfg = dir.join("config.toml");
    let seed = "# header\n[surface]\nprofile = \"balanced\" # keep profile\nlevel_pct = 62\nbackdrop_mode = \"mica\"\n";
    std::fs::write(&cfg, seed).unwrap_or_else(|e| panic!("seed: {e}"));

    write_user_surface_density(&cfg, UiDensity::Compact)
        .unwrap_or_else(|e| panic!("write density: {e}"));
    let updated = std::fs::read_to_string(&cfg).unwrap_or_else(|e| panic!("read cfg: {e}"));
    assert!(updated.contains("# header"));
    assert!(updated.contains("profile = \"balanced\" # keep profile"));
    assert!(updated.contains("level_pct = 62"));
    assert!(updated.contains("backdrop_mode = \"mica\""));
    assert!(updated.contains("density = \"compact\""));
    assert_eq!(updated.matches("[surface]").count(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn density_clamp_80x24_minimal_vs_full_and_inline_notice() {
    // Minimal single-column at 80x24 allows Normal without force-clamping to Compact.
    let minimal_normal =
        effective_density_for_tui_layout(UiDensity::Normal, 80, 24, LayoutMode::Minimal);
    assert_eq!(minimal_normal.effective, UiDensity::Normal);
    assert_eq!(minimal_normal.clamp_reason, None);
    assert_eq!(
        density_clamp_notice(UiDensity::Normal, minimal_normal, 80, 24),
        None
    );

    // Multi-pane Full at 80x24 clamps Comfortable -> Compact and emits inline notice.
    let full_comfort =
        effective_density_for_tui_layout(UiDensity::Comfortable, 80, 24, LayoutMode::Full);
    assert_eq!(full_comfort.effective, UiDensity::Compact);
    assert_eq!(
        full_comfort.clamp_reason,
        Some(DensityClampReason::TerminalTooNarrow)
    );
    assert_eq!(
        density_clamp_notice(UiDensity::Comfortable, full_comfort, 80, 24).as_deref(),
        Some("Density: Comfortable -> Compact (80x24)")
    );

    // Rendered screen displays the inline clamp notice.
    let mut app = TuiApp::new().with_layout_mode(LayoutMode::Full);
    app.set_density(UiDensity::Comfortable);
    let screen = buffer_text(&render_to_term(&app, 80, 24));
    assert!(
        screen.contains("Density: Comfortable -> Compact (80x24)"),
        "missing clamp notice in:\n{screen}"
    );
}

#[test]
fn border_types_are_plain_or_rounded_only_never_double() {
    for profile in [
        FidelityProfile::Plain,
        FidelityProfile::Solid,
        FidelityProfile::Flat,
    ] {
        assert_eq!(
            tui_border_type_for_morph(profile, true, false),
            BorderType::Plain
        );
        assert_eq!(
            tui_border_type_for_morph(profile, false, false),
            BorderType::Plain
        );
    }
    for profile in [
        FidelityProfile::Balanced,
        FidelityProfile::Layered,
        FidelityProfile::Optical,
    ] {
        assert_eq!(
            tui_border_type_for_morph(profile, true, false),
            BorderType::Rounded
        );
        assert_eq!(
            tui_border_type_for_morph(profile, false, false),
            BorderType::Rounded
        );
    }

    let mut app = TuiApp::new();
    app.morph_slider.active_profile = FidelityProfile::Optical;
    let screen = buffer_text(&render_to_term(&app, 100, 30));
    assert!(screen.contains('╭'));
    assert!(!screen.contains('╔'));
}

#[test]
fn header_zone0_truncation_priority_at_80x24() {
    let mut app = TuiApp::new();
    app.active_mode = "Plan".to_owned();
    app.cli_sandbox_override = true;
    app.set_airgap_posture(
        EgressTier::AirgapLocal,
        srx_proto::HostRadioAdvisory::Partial,
    );
    let mut modal = ApprovalModal::new(sample_approval());
    let _ = modal.toggle_minimize();
    app.approval_modal = Some(modal);

    let screen = buffer_text(&render_to_term(&app, 80, 24));
    let header_line = screen.lines().next().unwrap_or("");
    let pos_approval = header_line.find("[APPROVAL PENDING (Alt+A)]");
    let pos_unsandboxed = header_line.find("[UNSANDBOXED]");
    let pos_airgap = header_line.find("[AIRGAP:LOCAL]");
    let pos_mode = header_line
        .find("Mode: Plan")
        .or_else(|| header_line.find("[Plan]"));

    assert!(
        pos_approval.is_some(),
        "header missing approval: {header_line}"
    );
    assert!(
        pos_unsandboxed.is_some(),
        "header missing unsandboxed warning: {header_line}"
    );
    assert!(
        pos_airgap.is_some(),
        "header missing airgap warning: {header_line}"
    );
    assert!(
        pos_mode.is_some(),
        "header missing active mode: {header_line}"
    );

    // Strict left-to-right truncation priority ordering.
    assert!(pos_approval < pos_unsandboxed);
    assert!(pos_unsandboxed < pos_airgap);
    assert!(pos_airgap < pos_mode);
    // Decorative long title drops at 80 cols when safety capsules occupy header.
    assert!(!header_line.contains("/ide for 5-pane"));
}

#[test]
fn slash_popup_column_zero_paste_and_vim_normal_guards() {
    let mut app = TuiApp::new();
    let ctx = PathRedactionContext::default();

    // Typing `/` at column 0 of an empty composer opens popup.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(app.composer.slash_popup_open);
    assert!(buffer_text(&render_to_term(&app, 100, 30)).contains("Tab to complete"));

    // Backspace closes popup.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(!app.composer.slash_popup_open);

    // Pasting `/compact` into empty composer NEVER opens popup.
    handle_paste_event(&mut app, "/compact");
    assert_eq!(app.composer.buffer, "/compact");
    assert!(!app.composer.slash_popup_open);
    assert!(!buffer_text(&render_to_term(&app, 100, 30)).contains("Tab to complete"));

    // Typing `/` at column > 0 NEVER opens popup.
    app.composer.buffer.clear();
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(!app.composer.slash_popup_open);

    // Vim Normal mode suppresses `/` popup even at column 0.
    app.composer.buffer.clear();
    app.composer.vim_normal_mode = true;
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(!app.composer.slash_popup_open);
    assert!(!buffer_text(&render_to_term(&app, 100, 30)).contains("Tab to complete"));
}

#[test]
fn ctrl_j_newline_fallback_and_kkp_footer_hint() {
    let mut app = TuiApp::new();
    let ctx = PathRedactionContext::default();
    app.kkp_enabled = false;
    assert_eq!(composer_newline_hint(false), "Ctrl+J: Newline");
    assert!(buffer_text(&render_to_term(&app, 100, 30)).contains("Ctrl+J: Newline"));

    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL),
        &ctx,
        None,
        None,
    );
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert_eq!(app.composer.buffer, "a\nb");

    app.kkp_enabled = true;
    assert_eq!(composer_newline_hint(true), "Shift+Enter/Ctrl+J: Newline");
    assert!(buffer_text(&render_to_term(&app, 100, 30)).contains("Shift+Enter/Ctrl+J: Newline"));
}

#[test]
fn tab_context_local_shift_tab_safe_mode_palette_help_and_theme_picker_swatches() {
    let mut app = TuiApp::new();
    let ctx = PathRedactionContext::default();

    // Shift+Tab cycles composer safe mode without entering DarkFactory.
    assert_eq!(app.composer.mode, ComposerCycleMode::PairXp);
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT),
        &ctx,
        None,
        None,
    );
    assert_eq!(app.composer.mode, ComposerCycleMode::PlanOnly);

    // Tab switches active pane when no popup is open.
    assert_eq!(app.active_pane, TuiPane::ChatPty);
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert_eq!(app.active_pane, TuiPane::DagPlan);

    // `?` on empty composer triggers help.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(app.chat_lines.iter().any(|l| l.starts_with("Commands:")));

    // Ctrl+P opens Command Palette picker.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
        &ctx,
        None,
        None,
    );
    assert!(app.picker.is_some());
    assert!(buffer_text(&render_to_term(&app, 100, 30)).contains("Command Palette"));

    // ThemePicker renders [■■■] swatches, Dark/Light polarity, and unified 62-theme catalog.
    app.picker = Some(PickerModal::open(PickerKind::ThemePicker, &[]));
    let theme_screen = buffer_text(&render_to_term(&app, 120, 40));
    assert!(theme_screen.contains("[■■■] sharbh-dark"));
    assert!(theme_screen.contains("Dark"));
    assert!(theme_screen.contains("Light"));
    assert!(theme_screen.contains("22 Trinity + 40 OSS"));
    assert!(theme_screen.contains("Trinity"));

    // Legacy TUI alias and community OSS theme resolve directly via ThemeRef.
    assert_eq!(
        app.handle_slash_command("/theme oled-night", ctx.clone()),
        SlashCommandResult::ThemeChanged("shunya-dark".to_owned())
    );
    assert_eq!(
        app.handle_slash_command("/theme catppuccin-mocha", ctx),
        SlashCommandResult::ThemeChanged("catppuccin-mocha".to_owned())
    );
    assert_eq!(app.theme_ref.slug(), "catppuccin-mocha");
}

#[test]
fn community_theme_renders_distinct_rgb_cells_and_header_slug() {
    use ratatui::style::Color;
    use srx_icons::community::{CommunityThemeId, ThemeRef, palette_for};
    use srx_icons::theme::OutputCapability;

    let ctx = PathRedactionContext::default();
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    app.diff_review
        .hunks
        .push("@@ -1 +1 @@\n-old\n+added".to_owned());

    let _ = app.handle_slash_command("/theme sharbh-dark", ctx.clone());
    let sharbh_term = render_to_term(&app, 100, 30);
    let _ = app.handle_slash_command("/theme catppuccin-mocha", ctx.clone());
    let cat_term = render_to_term(&app, 100, 30);
    let cat_screen = buffer_text(&cat_term);
    assert!(
        cat_screen.contains("catppuccin-mocha"),
        "header missing catppuccin-mocha: {cat_screen}"
    );

    let cat_pal = palette_for(
        ThemeRef::Community(CommunityThemeId::CatppuccinMocha),
        false,
    );
    let cat_accent = Color::Rgb(
        cat_pal.chrome().accent_primary.r,
        cat_pal.chrome().accent_primary.g,
        cat_pal.chrome().accent_primary.b,
    );
    let sharbh_pal = palette_for(
        ThemeRef::Builtin(srx_icons::theme::ThemeId::SharbhDark),
        false,
    );
    let sharbh_accent = Color::Rgb(
        sharbh_pal.chrome().accent_primary.r,
        sharbh_pal.chrome().accent_primary.g,
        sharbh_pal.chrome().accent_primary.b,
    );
    assert_ne!(cat_accent, sharbh_accent);
    assert!(
        cat_term
            .backend()
            .buffer()
            .content()
            .iter()
            .any(|c| c.fg == cat_accent),
        "expected catppuccin-mocha accent RGB in rendered cells"
    );
    assert!(
        sharbh_term
            .backend()
            .buffer()
            .content()
            .iter()
            .any(|c| c.fg == sharbh_accent)
    );

    let _ = app.handle_slash_command("/theme nord", ctx);
    let nord_term = render_to_term(&app, 100, 30);
    assert!(buffer_text(&nord_term).contains("nord"));
}

#[test]
fn diff_pane_windows_and_scrolls_past_row_20_with_clamping() {
    let ctx = PathRedactionContext::default();
    let mut app = TuiApp::new();
    app.active_pane = TuiPane::DiffReview;
    app.diff_truncated = true;
    app.diff_review.hunks.push("@@ -1,50 +1,50 @@".to_owned());
    for i in 1..=50 {
        app.diff_review.hunks.push(format!("+diff_line_{i:02}"));
    }

    let top = buffer_text(&render_to_term(&app, 80, 24));
    assert!(top.contains("[TRUNCATED]"));
    assert!(top.contains("+diff_line_01"));
    assert!(top.contains("j/k"));
    assert!(top.contains("1-"));
    assert!(!top.contains("+diff_line_49"));

    for _ in 0..4 {
        handle_key_event(
            &mut app,
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
            &ctx,
            None,
            None,
        );
    }
    let scrolled = buffer_text(&render_to_term(&app, 80, 24));
    assert!(scrolled.contains("+diff_line_50"));

    // Clamp cleanly on End + Home.
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('G'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    let eof = buffer_text(&render_to_term(&app, 80, 24));
    assert!(eof.contains("+diff_line_50"));
    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert_eq!(app.diff_scroll_offset, 0);
}
