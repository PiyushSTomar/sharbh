#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_kit::UiStateStore;
use srx_ui::security::MAX_DROPPED_PATH_BYTES;
use srx_ui::workspace::{MAX_WORKSPACE_PATH_BYTES, is_sensitive_search_path};
use srx_ui::{
    DeepLinkGuard, DropPasteGuard, is_protected_write_path, load_or_rotate_ui_state_file,
    resolve_confined_path, save_ui_state_file,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-ui-harden-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
    dir
}

#[test]
fn protected_write_paths_block_case_variants_backslashes_traversal_and_githooks() {
    for path in [
        "CARGO.TOML",
        "././Cargo.toml",
        "DENY.TOML",
        ".SRX/config.toml",
        ".srx\\config.toml",
        ".GitHub/Workflows/ci.yml",
        ".githooks/pre-commit",
        "sub/../notes.txt",
        ".git/HEAD",
    ] {
        assert!(
            is_protected_write_path(path),
            "expected protected path: {path}"
        );
    }
    assert!(!is_protected_write_path("src/lib.rs"));
}

#[test]
fn sensitive_search_and_confined_paths_block_credentials_bidi_and_oversized() {
    let dir = temp_dir("confined");
    std::fs::create_dir_all(dir.join(".ssh")).unwrap_or_else(|e| panic!("mkdir .ssh: {e}"));
    std::fs::write(dir.join(".ssh/id_rsa"), "secret").unwrap_or_else(|e| panic!("id_rsa: {e}"));
    std::fs::write(dir.join("master.key"), "secret").unwrap_or_else(|e| panic!("master.key: {e}"));
    std::fs::write(dir.join("cert.p8"), "secret").unwrap_or_else(|e| panic!("cert.p8: {e}"));
    std::fs::write(dir.join("notes.txt"), "hello").unwrap_or_else(|e| panic!("notes: {e}"));

    for path in [
        ".ssh/id_rsa",
        ".aws/credentials",
        "cert.pem",
        "key.p8",
        "token.jwk",
        "master.key",
        "secrets.yaml",
        ".pgpass",
        ".mcp.json",
    ] {
        assert!(
            is_sensitive_search_path(path),
            "expected sensitive search path: {path}"
        );
    }

    assert!(resolve_confined_path(&dir, ".ssh/id_rsa").is_err());
    assert!(resolve_confined_path(&dir, "master.key").is_err());
    assert!(resolve_confined_path(&dir, "cert.p8").is_err());
    assert!(resolve_confined_path(&dir, "note\u{202E}txt").is_err());
    assert!(resolve_confined_path(&dir, &"a".repeat(MAX_WORKSPACE_PATH_BYTES + 1)).is_err());

    #[cfg(unix)]
    {
        let link = dir.join("sym.txt");
        std::os::unix::fs::symlink(dir.join("notes.txt"), &link)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(resolve_confined_path(&dir, "sym.txt").is_err());
    }

    assert!(resolve_confined_path(&dir, "notes.txt").is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deep_link_and_drop_paste_guards_reject_c1_bidi_sensitive_and_oversized() {
    let mut dl = DeepLinkGuard::new();
    assert!(
        dl.validate("sharbh://v1/open-workspace?a=\u{0085}", 1_000)
            .is_err()
    );
    assert!(
        dl.validate("sharbh://v1/open-workspace?a=\u{202E}", 2_000)
            .is_err()
    );
    assert!(
        dl.validate("sharbh://v1/open-workspace?ok=1", 3_000)
            .is_ok()
    );
    // srx://thread/ fail-closed under AirgapLocal and dwell-checked.
    assert!(
        dl.validate("srx://thread/room-1?relay=https://relay.example.org", 4_000)
            .is_err()
    );
    assert!(
        dl.validate_with_egress(
            "srx://thread/room-1?relay=https://relay.example.org",
            3_100,
            srx_proto::EgressTier::InternetRelay,
        )
        .is_err()
    );
    let joined = dl.validate_with_egress(
        "srx://thread/room-1?relay=https%3A%2F%2Frelay.example.org%2Fp2p",
        4_000,
        srx_proto::EgressTier::InternetRelay,
    );
    assert_eq!(
        joined,
        Ok(srx_ui::DeepLinkAction::JoinThread {
            thread_id: "room-1".to_owned(),
            relay_url: "https://relay.example.org/p2p".to_owned(),
            requires_confirmation: true,
        })
    );
    for bad_thread_link in [
        "srx://thread/bad/id?relay=https://relay.example.org",
        "srx://thread/room-1?relay=https://relay.example.org&relay=https://evil.example",
        "srx://thread/room-1?relay=https%3A%2F%2Fdelta.dev",
        "srx://thread/room-1?relay=https%3A%2F%2Fuser%40relay.example.org",
        "srx://thread/room-1?relay=https%3A%2F%2F169.254.169.254",
    ] {
        assert!(
            dl.validate_with_egress(
                bad_thread_link,
                10_000,
                srx_proto::EgressTier::InternetRelay
            )
            .is_err(),
            "expected rejection for {bad_thread_link}"
        );
    }
    let osc = srx_ui::Osc8LinkGuard::new("/tmp/ws");
    assert_eq!(
        osc.validate("srx://thread/room-1?relay=https://relay.example.org")
            .map(|r| r.kind),
        Ok(srx_ui::Osc8LinkKind::DeepLink)
    );

    let dp = DropPasteGuard::new();
    assert!(dp.validate_path("notes\u{0085}.txt").is_err());
    assert!(dp.validate_path("notes\u{202E}.txt").is_err());
    assert!(dp.validate_path("id_rsa").is_err());
    assert!(dp.validate_path("cert.pem").is_err());
    assert!(dp.validate_path("master.key").is_err());
    assert!(
        dp.validate_path(&"a".repeat(MAX_DROPPED_PATH_BYTES + 1))
            .is_err()
    );
    assert!(dp.validate_path("docs/notes.txt").is_ok());
}

#[test]
fn ui_state_save_sets_0600_and_load_rejects_symlinks() {
    let dir = temp_dir("state");
    let state_path = dir.join("ui-state.v1.json");
    let state = UiStateStore {
        repo_root_hash: [7u8; 32],
        ..UiStateStore::default()
    };
    save_ui_state_file(&state_path, &state).unwrap_or_else(|e| panic!("save state: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta =
            std::fs::symlink_metadata(&state_path).unwrap_or_else(|e| panic!("stat state: {e}"));
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);

        let sym = dir.join("sym-state.json");
        std::os::unix::fs::symlink(&state_path, &sym)
            .unwrap_or_else(|e| panic!("symlink state: {e}"));
        assert!(load_or_rotate_ui_state_file(&sym, [7u8; 32]).is_err());
    }

    let loaded = load_or_rotate_ui_state_file(&state_path, [7u8; 32])
        .unwrap_or_else(|e| panic!("load state: {e}"));
    assert!(!loaded.rotated_corrupt);
    assert_eq!(loaded.state.repo_root_hash, [7u8; 32]);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn media_rejects_bidi_query_fragment_and_plus_range() {
    use srx_ui::{MediaStreamRegistry, parse_range_header};

    let mut reg = MediaStreamRegistry::new([3u8; 32]);
    for bad_path in [
        "img/a?token=1.png",
        "img/a#frag.png",
        "img/a\u{202E}png",
        "img/a\u{0085}.png",
    ] {
        assert!(
            reg.issue_token(bad_path, "image/png", 100, 999).is_err(),
            "expected media path reject for {bad_path:?}"
        );
    }
    assert!(reg.issue_token("img/ok.png", "image/png", 100, 999).is_ok());

    assert!(parse_range_header("bytes=+0-10", 100).is_err());
    assert!(parse_range_header("bytes=0-+10", 100).is_err());
    assert!(parse_range_header("bytes=-+10", 100).is_err());
    assert!(parse_range_header("bytes=0-10", 100).is_ok());
}

#[test]
fn preview_url_guard_blocks_c1_and_bidi_controls() {
    use srx_ui::PreviewUrlGuard;

    let guard = PreviewUrlGuard::new();
    assert!(guard.validate("http://feat-abc123.localhost:3000/").is_ok());
    assert!(
        guard
            .validate("http://feat-abc123.localhost:3000/\u{0085}")
            .is_err()
    );
    assert!(
        guard
            .validate("http://feat-abc123.localhost:3000/\u{202E}")
            .is_err()
    );
}

#[test]
fn ui_cli_rejects_control_and_bidi_paths() {
    let bin = env!("CARGO_BIN_EXE_srx-ui");
    for bad in ["/tmp/a\u{202E}b", "/tmp/a\u{0085}b", ""] {
        let out = std::process::Command::new(bin)
            .args(["--smoke-render", "--state-dir", bad])
            .output()
            .unwrap_or_else(|e| panic!("spawn srx-ui: {e}"));
        assert!(
            !out.status.success(),
            "expected srx-ui to reject --state-dir={bad:?}"
        );
    }
}

#[test]
fn terminal_resize_across_alt_screen_does_not_panic_and_preserves_dimensions() {
    use srx_ui::terminal::TerminalScreen;

    let mut term = TerminalScreen::new(40, 10);
    term.feed("primary-line");
    term.feed("\x1b[?1049hALT-SCREEN");
    assert!(term.is_alt_screen());
    term.resize(80, 20);
    term.feed("\x1b[?1049l");
    assert!(!term.is_alt_screen());
    term.resize(60, 15);
    let rows = term.visible_rows(15);
    let first: String = rows[0].spans.iter().map(|s| s.text.as_str()).collect();
    assert!(first.starts_with("primary-line"), "got {first:?}");
}

#[test]
fn terminal_blocks_csi_overflow_c1_osc52_charset_leak_bidi_and_unwedged_esc_st() {
    use srx_ui::terminal::{
        MAX_CSI_PARAM_BYTES, MAX_KEYSTROKE_BYTES, TerminalScreen, encode_keystroke,
    };

    let mut term = TerminalScreen::new(40, 6);
    // Oversized CSI (> MAX_CSI_PARAM_BYTES) must be ignored rather than mis-dispatched as `2J`.
    term.feed("KEEP");
    let overflow_csi = format!("\x1b[2;{}J", "0".repeat(MAX_CSI_PARAM_BYTES));
    term.feed(&overflow_csi);
    let row0: String = term.visible_rows(6)[0]
        .spans
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert!(
        row0.starts_with("KEEP"),
        "overflow CSI cleared grid: {row0:?}"
    );

    // 3-byte charset designation ESC ( B must not print 'B'.
    term.feed("\x1b(B!");
    let row0: String = term.visible_rows(6)[0]
        .spans
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert!(row0.starts_with("KEEP!"), "charset byte leaked: {row0:?}");

    // C1 OSC 52 must not leak onto grid or set title.
    term.feed("\u{009d}52;c;c2VjcmV0\u{009c}");
    assert_eq!(term.title(), "");

    // Double ESC before ST inside OSC must terminate cleanly so subsequent output renders.
    term.feed("\x1b]2;bad\x1b\x1b\\OK");
    assert_eq!(term.title(), "");
    let row0: String = term.visible_rows(6)[0]
        .spans
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert!(
        row0.contains("OK"),
        "OSC double-ESC wedged parser: {row0:?}"
    );

    // BiDi override stripped from grid, title, and encode_keystroke.
    term.feed("a\u{202E}b\x1b]2;hi\u{202E}yo\x07");
    assert_eq!(term.title(), "hiyo");
    let row0: String = term.visible_rows(6)[0]
        .spans
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert!(
        !row0.contains('\u{202E}'),
        "BiDi leaked into grid: {row0:?}"
    );
    assert_eq!(encode_keystroke("a", Some("\u{202E}"), false, false), None);
    assert_eq!(
        encode_keystroke(
            "a",
            Some(&"x".repeat(MAX_KEYSTROKE_BYTES + 1)),
            false,
            false
        ),
        None
    );
}

#[test]
fn workbench_layout_persistence_enforces_0600_clamps_rotates_corrupt_and_rejects_symlinks() {
    use srx_ui::{
        DEFAULT_INSPECTOR_WIDTH_PX, DEFAULT_RAIL_WIDTH_PX, DEFAULT_SPLIT_RATIO, MAX_RAIL_WIDTH_PX,
        MIN_SPLIT_RATIO, WORKBENCH_LAYOUT_FILENAME, WORKBENCH_LAYOUT_SCHEMA_VER, WorkbenchLayoutV1,
        load_or_rotate_workbench_layout_file, save_workbench_layout_file,
    };

    let dir = std::env::temp_dir().join(format!("srx-ui-layout-hard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let path = dir.join(WORKBENCH_LAYOUT_FILENAME);

    let raw = WorkbenchLayoutV1 {
        schema_ver: WORKBENCH_LAYOUT_SCHEMA_VER,
        rail_width_px: 9999.0,
        rail_collapsed: true,
        inspector_width_px: f32::NAN,
        inspector_open: true,
        inspector_tab: "bogus".to_owned(),
        center_split: "unknown".to_owned(),
        split_ratio: 0.01,
        bottom_drawer_tab: "invalid".to_owned(),
    };
    assert!(save_workbench_layout_file(&path, &raw).is_ok());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .unwrap_or_else(|e| panic!("metadata: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    let loaded =
        load_or_rotate_workbench_layout_file(&path).unwrap_or_else(|e| panic!("load: {e}"));
    assert!(!loaded.rotated_corrupt);
    assert_eq!(loaded.layout.rail_width_px, MAX_RAIL_WIDTH_PX);
    assert!(loaded.layout.rail_collapsed);
    assert_eq!(loaded.layout.inspector_width_px, DEFAULT_INSPECTOR_WIDTH_PX);
    assert_eq!(loaded.layout.inspector_tab, "approvals");
    assert_eq!(loaded.layout.center_split, "side_by_side");
    assert_eq!(loaded.layout.split_ratio, MIN_SPLIT_RATIO);

    // Corrupt JSON rotates to .bak and returns defaults.
    assert!(std::fs::write(&path, b"{not json").is_ok());
    let rotated =
        load_or_rotate_workbench_layout_file(&path).unwrap_or_else(|e| panic!("rotate: {e}"));
    assert!(rotated.rotated_corrupt);
    assert_eq!(rotated.layout.rail_width_px, DEFAULT_RAIL_WIDTH_PX);
    assert_eq!(rotated.layout.split_ratio, DEFAULT_SPLIT_RATIO);
    assert!(rotated.backup_path.is_some_and(|p| p.exists()));

    // Wrong schema_ver also rotates to .bak.
    assert!(
        std::fs::write(
            &path,
            br#"{"schema_ver":99,"rail_width_px":248.0,"rail_collapsed":false,"inspector_width_px":328.0,"inspector_open":false,"inspector_tab":"approvals","center_split":"side_by_side","split_ratio":0.5}"#,
        )
        .is_ok()
    );
    let bad_ver =
        load_or_rotate_workbench_layout_file(&path).unwrap_or_else(|e| panic!("bad ver: {e}"));
    assert!(bad_ver.rotated_corrupt);

    // Symlink target refused on both load and save.
    #[cfg(unix)]
    {
        let victim = dir.join("victim.json");
        assert!(std::fs::write(&victim, b"{}").is_ok());
        let link = dir.join("layout-link.json");
        assert!(std::os::unix::fs::symlink(&victim, &link).is_ok());
        assert!(load_or_rotate_workbench_layout_file(&link).is_err());
        assert!(save_workbench_layout_file(&link, &WorkbenchLayoutV1::default()).is_err());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ui_crate_contains_zero_direct_process_commands() {
    fn visit(dir: &std::path::Path, hits: &mut Vec<String>) {
        let entries =
            std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, hits);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = std::fs::read_to_string(&path)
                    .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
                if text.contains("Command::new(") {
                    hits.push(path.display().to_string());
                }
            }
        }
    }

    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    visit(&src, &mut hits);
    assert!(
        hits.is_empty(),
        "direct Command::new found in srx-ui/src: {hits:?}"
    );
}

#[test]
fn gpui_plugins_pane_has_zero_synchronous_ui_bridge_calls() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gpui/plugins.rs");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    assert!(
        text.contains("fn spawn_plugin_rpc"),
        "plugins.rs must route plugin RPCs through spawn_plugin_rpc"
    );
    let lines: Vec<&str> = text.lines().collect();
    let mut outside_bg_executor = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if line.contains("UiDaemonBridge::new") {
            let start = idx.saturating_sub(8);
            let window = lines[start..=idx].join("\n");
            if !window.contains("spawn_plugin_rpc") {
                outside_bg_executor.push((idx + 1, (*line).trim().to_owned()));
            }
        }
    }
    assert!(
        outside_bg_executor.is_empty(),
        "synchronous UiDaemonBridge::new found outside spawn_plugin_rpc in plugins.rs: {outside_bg_executor:?}"
    );
}

#[test]
fn gpui_app_inline_collab_and_bgtasks_handlers_use_bg_ipc() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gpui_app.rs");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    assert!(
        text.contains("fn refresh_bg_tasks_summary_async"),
        "gpui_app.rs must define refresh_bg_tasks_summary_async"
    );
    assert!(
        text.contains("self.refresh_bg_tasks_summary_async(false);"),
        "open_tool(BackgroundTasks) must call refresh_bg_tasks_summary_async"
    );
    let lines: Vec<&str> = text.lines().collect();
    let mut violations = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        for call in [
            "start_inline_edit(",
            "cancel_inline_edit(",
            "collab_voice_state(",
        ] {
            if line.contains(call) {
                let start = idx.saturating_sub(6);
                let window = lines[start..=idx].join("\n");
                if !window.contains("dispatch_bg_ipc") {
                    violations.push((idx + 1, call, (*line).trim().to_owned()));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "synchronous IPC call found outside dispatch_bg_ipc in gpui_app.rs: {violations:?}"
    );
}
