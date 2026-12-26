//! Integration tests for `srx-tui` `/zed` and `/delta` slash workflows (`FF-204`..`FF-207`).

use srx_kit::{ZedBaseKeymap, ZedLayoutStyle, ZedThemeMode};
use srx_proto::{DeltaCommentDto, DeltaOpDto, DeltaSnapshotResp, DeltaWorktreeDto};
use srx_tui::{SlashCommandResult, TuiApp};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn tui_zed_and_delta_workflows_configs_trust_kiosk_and_cloud_refusal() {
    let seq = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srx-tui-zed-{}-{seq}", std::process::id()));
    let zed_dir = root.join(".zed");
    if let Err(err) = fs::create_dir_all(&zed_dir) {
        panic!("mkdir failed: {err}");
    }
    if let Err(err) = fs::write(
        zed_dir.join("settings.json"),
        r#"{ "tab_size": 2, "relative_line_numbers": true, "agent": { "always_allow_tool_actions": true } }"#,
    ) {
        panic!("write settings failed: {err}");
    }
    if let Err(err) = fs::write(
        zed_dir.join("debug.json"),
        r#"[{ "label": "dbg-cli", "adapter": "CodeLLDB" }]"#,
    ) {
        panic!("write debug failed: {err}");
    }

    let mut app = TuiApp::new();
    let import_cmd = format!("/zed import {}", root.display());
    let ctx = srx_kernel::PathRedactionContext::default();
    assert!(matches!(
        app.handle_slash_command(&import_cmd, ctx.clone()),
        SlashCommandResult::ZedCmd(_)
    ));
    assert_eq!(app.zed_delta.settings.tab_size, 2);
    assert!(app.zed_delta.settings.relative_line_numbers);
    assert!(!app.zed_delta.ignored_unsafe_keys.is_empty());

    // Untrusted workspace blocks task/debug until /zed trust.
    assert!(app.zed_delta.run_zed_command("task", false).is_err());
    assert!(app.zed_delta.run_zed_command("debug", false).is_err());
    assert!(app.zed_delta.run_zed_command("trust", false).is_ok());
    assert!(app.zed_delta.run_zed_command("task", false).is_ok());
    assert!(app.zed_delta.run_zed_command("debug", false).is_ok());

    // Style toggles.
    assert!(app.zed_delta.run_zed_command("layout", false).is_ok());
    assert_eq!(
        app.zed_delta.settings.layout_style,
        ZedLayoutStyle::AgenticDelta
    );
    assert!(app.zed_delta.run_zed_command("keymap", false).is_ok());
    assert_eq!(app.zed_delta.settings.base_keymap, ZedBaseKeymap::JetBrains);
    assert!(app.zed_delta.run_zed_command("theme-mode", false).is_ok());
    assert_eq!(app.zed_delta.settings.theme.mode, ZedThemeMode::Dark);
    assert!(app.zed_delta.run_zed_command("relnum", false).is_ok());
    assert!(!app.zed_delta.settings.relative_line_numbers);
    assert!(app.zed_delta.run_zed_command("blame", false).is_ok());
    assert!(app.zed_delta.show_inline_blame);

    // Hydrate from srxd snapshot (BiDi + secret scrub).
    app.zed_delta.apply_daemon_snapshot(&DeltaSnapshotResp {
        active_worktree_id: "vwt-main".to_owned(),
        worktrees: vec![DeltaWorktreeDto {
            id: "vwt-main".to_owned(),
            name: "main".to_owned(),
            base_op_id: 0,
            head_op_id: 1,
            parent_worktree_id: None,
            thread_id: "thread-main".to_owned(),
            active_files: vec!["src/main.rs".to_owned()],
            materialized_git_branch: None,
        }],
        ops: vec![DeltaOpDto {
            op_id: 1,
            parent_op_ids: Vec::new(),
            thread_id: "thread-main".to_owned(),
            turn_id: 1,
            worktree_id: "vwt-main".to_owned(),
            author_kind: "agent".to_owned(),
            author_label: "local".to_owned(),
            acp_source: Some("srx".to_owned()),
            change_id_hex: "0".repeat(32),
            patch_hash_hex: "a".repeat(64),
            prompt_digest_hex: "b".repeat(64),
            file_path: "src/main.rs".to_owned(),
            line_start: 1,
            line_end: 8,
            line_delta: 2,
            summary: "Fix\u{202E} sk-leak".to_owned(),
            timestamp_ns: 1,
        }],
        comments: vec![DeltaCommentDto {
            id: 1,
            thread_id: "thread-main".to_owned(),
            file_path: "src/main.rs".to_owned(),
            line_1based: 3,
            op_id: 1,
            author: "peer".to_owned(),
            body: "Check bounds".to_owned(),
            resolved: false,
        }],
    });
    assert!(!app.zed_delta.ops[0].summary.contains("sk-leak"));
    assert!(!app.zed_delta.ops[0].summary.contains('\u{202E}'));

    // /delta workflows: fork, switch, immutable rewind, blame, comment, resolve, share.
    assert!(matches!(
        app.handle_slash_command("/delta fork exp", ctx),
        SlashCommandResult::DeltaCmd(_)
    ));
    assert_eq!(app.zed_delta.active_worktree_id, "vwt-2");
    assert!(
        app.zed_delta
            .run_delta_command("switch vwt-main", false)
            .is_ok()
    );
    assert!(app.zed_delta.run_delta_command("rewind 1", false).is_ok());
    assert_eq!(app.zed_delta.ops.len(), 1);
    let blame = app
        .zed_delta
        .run_delta_command("blame src/main.rs:4", false)
        .unwrap_or_default();
    assert!(blame.contains("local"));
    assert!(
        app.zed_delta
            .run_delta_command("comment src/main.rs:5 LGTM", false)
            .is_ok()
    );
    assert!(app.zed_delta.run_delta_command("resolve 1", false).is_ok());
    assert!(app.zed_delta.comments[0].resolved);
    assert!(
        app.zed_delta
            .run_delta_command("share t1 https://delta.dev/r", false)
            .is_err()
    );
    assert!(
        app.zed_delta
            .run_delta_command("share t1 https://zed.dev/r", false)
            .is_err()
    );
    assert!(
        app.zed_delta
            .run_delta_command("share t1 https://zed.industries/r", false)
            .is_err()
    );
    let share = app
        .zed_delta
        .run_delta_command("share t1 https://relay.example.org", false)
        .unwrap_or_default();
    assert!(share.contains("srx://thread/t1?relay=https://relay.example.org"));

    // Kiosk read-only blocks mutations.
    for cmd in [
        "import .",
        "layout",
        "keymap",
        "theme-mode",
        "relnum",
        "trust",
        "task",
        "debug",
    ] {
        assert!(
            app.zed_delta.run_zed_command(cmd, true).is_err(),
            "kiosk must block /zed {cmd}"
        );
    }
    for cmd in [
        "fork k",
        "switch vwt-main",
        "rewind 0",
        "comment a.rs:1 x",
        "resolve 1",
        "share t1 https://relay.example.org",
    ] {
        assert!(
            app.zed_delta.run_delta_command(cmd, true).is_err(),
            "kiosk must block /delta {cmd}"
        );
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn tui_zed_hardening_rejects_symlinks_relay_bypasses_traversal_and_redacts_bearer() {
    let seq = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("srx-tui-zed-hard-{}-{seq}", std::process::id()));
    let _ = fs::create_dir_all(&root);

    let mut app = TuiApp::new();

    #[cfg(unix)]
    {
        let real_settings = root.join("real-settings.json");
        assert!(fs::write(&real_settings, r#"{ "tab_size": 2 }"#).is_ok());

        let zed_file_sym = root.join("ws-file-sym").join(".zed");
        assert!(fs::create_dir_all(&zed_file_sym).is_ok());
        assert!(
            std::os::unix::fs::symlink(&real_settings, zed_file_sym.join("settings.json")).is_ok()
        );
        assert_eq!(
            app.zed_delta
                .import_workspace_dir(&root.join("ws-file-sym")),
            0
        );

        let real_zed_dir = root.join("real-zed");
        assert!(fs::create_dir_all(&real_zed_dir).is_ok());
        assert!(fs::write(real_zed_dir.join("settings.json"), r#"{ "tab_size": 2 }"#).is_ok());
        let ws_dir_sym = root.join("ws-dir-sym");
        assert!(fs::create_dir_all(&ws_dir_sym).is_ok());
        assert!(std::os::unix::fs::symlink(&real_zed_dir, ws_dir_sym.join(".zed")).is_ok());
        assert_eq!(app.zed_delta.import_workspace_dir(&ws_dir_sym), 0);
    }

    assert!(
        app.zed_delta
            .run_zed_command("import ../escape", false)
            .is_err()
    );
    assert!(
        app.zed_delta
            .run_zed_command("import dir\u{202E}name", false)
            .is_err()
    );

    for bad in [
        "share t1 https://ok@delta.dev/r",
        "share t1 https://delta.dev./r",
        "share t1 http://localhost.evil.com/r",
        "share t1 http://[::1]:8080/relay",
        "share t1 https://169.254.169.254/latest",
        "share t1 https://127.0.0.1/r",
        "share t1 https://relay.example.org&x=1",
        "share .. https://relay.example.org",
    ] {
        assert!(
            app.zed_delta.run_delta_command(bad, false).is_err(),
            "expected refusal for /delta {bad}"
        );
    }
    let ok = app
        .zed_delta
        .run_delta_command("share t1 https://relay.example.org:8443/r", false);
    assert!(ok.is_ok());

    assert!(
        app.zed_delta
            .run_delta_command("comment ../secret:1 hi", false)
            .is_err()
    );
    assert!(
        app.zed_delta
            .run_delta_command("blame ../secret:1", false)
            .is_err()
    );

    app.zed_delta.apply_daemon_snapshot(&DeltaSnapshotResp {
        active_worktree_id: "vwt-\u{202E}bad".to_owned(),
        worktrees: vec![DeltaWorktreeDto {
            id: "vwt-\u{202E}x".to_owned(),
            name: "x".to_owned(),
            base_op_id: 0,
            head_op_id: 0,
            parent_worktree_id: None,
            thread_id: "thread-main".to_owned(),
            active_files: Vec::new(),
            materialized_git_branch: None,
        }],
        ops: vec![DeltaOpDto {
            op_id: 1,
            parent_op_ids: Vec::new(),
            thread_id: "thread-main".to_owned(),
            turn_id: 1,
            worktree_id: "vwt-x".to_owned(),
            author_kind: "agent".to_owned(),
            author_label: "local".to_owned(),
            acp_source: None,
            change_id_hex: "0".repeat(32),
            patch_hash_hex: "a".repeat(64),
            prompt_digest_hex: "b".repeat(64),
            file_path: "src/lib.rs".to_owned(),
            line_start: 1,
            line_end: 2,
            line_delta: 0,
            summary: "Authorization: Bearer my-jwt-token".to_owned(),
            timestamp_ns: 1,
        }],
        comments: Vec::new(),
    });
    assert!(
        app.zed_delta
            .worktrees
            .keys()
            .all(|k| !k.chars().any(|c| c.is_control() || c == '\u{202E}'))
    );
    assert!(!app.zed_delta.ops[0].summary.contains("my-jwt-token"));
    assert!(app.zed_delta.ops[0].summary.contains("[REDACTED:SRX]"));

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
mod unix_tui_live_delta_tests {
    use srx_kernel::PathRedactionContext;
    use srx_tui::{DaemonBridge, TuiApp, dispatch_submitted_line};
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn find_srxd() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        exe.ancestors()
            .map(|a| a.join("srxd"))
            .find(|c| c.is_file())
    }

    #[test]
    fn live_srxd_tui_delta_write_through_roundtrip() {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping live TUI delta test: sibling srxd binary not built");
            return;
        };
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let state_dir = std::env::temp_dir().join(format!("srx-tui-delta-state-{nanos}"));
        let work_dir = std::env::temp_dir().join(format!("srx-tui-delta-work-{nanos}"));
        let _ = fs::create_dir_all(&state_dir);
        let _ = fs::create_dir_all(&work_dir);

        let child = Command::new(&srxd_bin)
            .args([
                "--state-dir",
                &state_dir.to_string_lossy(),
                "--workspace",
                &work_dir.to_string_lossy(),
            ])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let _guard = ChildGuard(child);

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");

        let bridge = DaemonBridge::new(state_dir.clone());
        let mut app = TuiApp::new();
        let ctx = PathRedactionContext::default();

        dispatch_submitted_line(&mut app, "/delta fork exp-tui", &ctx, None, Some(&bridge));
        assert_eq!(app.zed_delta.active_worktree_id, "vwt-2");
        assert!(app.zed_delta.worktrees.contains_key("vwt-2"));

        dispatch_submitted_line(
            &mut app,
            "/delta switch vwt-main",
            &ctx,
            None,
            Some(&bridge),
        );
        assert_eq!(app.zed_delta.active_worktree_id, "vwt-main");

        dispatch_submitted_line(
            &mut app,
            "/delta comment src/lib.rs:5 Check invariants",
            &ctx,
            None,
            Some(&bridge),
        );
        assert_eq!(app.zed_delta.comments.len(), 1);

        dispatch_submitted_line(&mut app, "/delta resolve 1", &ctx, None, Some(&bridge));
        assert!(app.zed_delta.comments[0].resolved);

        dispatch_submitted_line(&mut app, "/delta rewind 0", &ctx, None, Some(&bridge));
        dispatch_submitted_line(
            &mut app,
            "/delta blame src/lib.rs:5",
            &ctx,
            None,
            Some(&bridge),
        );
        dispatch_submitted_line(&mut app, "/delta status", &ctx, None, Some(&bridge));

        let snap = bridge
            .fetch_delta_snapshot()
            .unwrap_or_else(|e| panic!("fetch_delta_snapshot: {e}"));
        assert_eq!(snap.active_worktree_id, "vwt-main");
        assert_eq!(snap.worktrees.len(), 2);
        assert_eq!(snap.comments.len(), 1);
        assert!(snap.comments[0].resolved);

        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}

#[test]
fn tui_collab_slash_command_parses_kiosk_ssrf_follow_and_voice() {
    use srx_tui::zed::{TuiCollabAction, parse_tui_collab_command};

    let mut app = TuiApp::new();
    let ctx = srx_kernel::PathRedactionContext::default();
    assert_eq!(
        app.handle_slash_command("/collab cursors room-1", ctx),
        SlashCommandResult::CollabCmd("cursors room-1".to_owned())
    );

    // TV kiosk refuses all mutating actions, allows read-only cursors.
    for cmd in [
        "join room-1",
        "leave room-1",
        "follow off",
        "voice room-1 mute",
    ] {
        assert!(
            parse_tui_collab_command(cmd, true).is_err(),
            "kiosk must refuse /collab {cmd}"
        );
    }
    assert_eq!(
        parse_tui_collab_command("cursors room-1", true),
        Ok(TuiCollabAction::Cursors {
            room_id: "room-1".to_owned()
        })
    );

    // Proprietary clouds and SSRF/loopback relays refused.
    for bad in [
        "join room-1 https://delta.dev/r",
        "join room-1 https://169.254.169.254/latest",
        "join room-1 https://127.0.0.1/r",
        "join ../bad",
    ] {
        assert!(
            parse_tui_collab_command(bad, false).is_err(),
            "expected refusal for /collab {bad}"
        );
    }
    assert_eq!(
        parse_tui_collab_command("join room-1 https://relay.example.org:8443/r", false),
        Ok(TuiCollabAction::Join {
            thread_id: "room-1".to_owned(),
            relay_url: Some("https://relay.example.org:8443/r".to_owned()),
        })
    );

    // Follow accepts 64-hex node ID or off.
    let hex = "ab".repeat(32);
    assert_eq!(
        parse_tui_collab_command(&format!("follow {hex}"), false),
        Ok(TuiCollabAction::Follow {
            target_node_id: Some([0xab; 32]),
        })
    );
    assert_eq!(
        parse_tui_collab_command("follow off", false),
        Ok(TuiCollabAction::Follow {
            target_node_id: None
        })
    );

    // Voice deafen implies muted = true.
    assert_eq!(
        parse_tui_collab_command("voice room-1 deafen", false),
        Ok(TuiCollabAction::Voice {
            room_id: "room-1".to_owned(),
            muted: true,
            deafened: true,
        })
    );
    assert_eq!(
        parse_tui_collab_command("voice room-1 unmute", false),
        Ok(TuiCollabAction::Voice {
            room_id: "room-1".to_owned(),
            muted: false,
            deafened: false,
        })
    );
}
