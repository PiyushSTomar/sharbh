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
    assert_eq!(app.zed_delta.settings.layout_style, ZedLayoutStyle::AgenticDelta);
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
    assert!(app.zed_delta.run_delta_command("switch vwt-main", false).is_ok());
    assert!(app.zed_delta.run_delta_command("rewind 1", false).is_ok());
    assert_eq!(app.zed_delta.ops.len(), 1);
    let blame = app
        .zed_delta
        .run_delta_command("blame src/main.rs:4", false)
        .unwrap_or_default();
    assert!(blame.contains("local"));
    assert!(app.zed_delta.run_delta_command("comment src/main.rs:5 LGTM", false).is_ok());
    assert!(app.zed_delta.run_delta_command("resolve 1", false).is_ok());
    assert!(app.zed_delta.comments[0].resolved);
    assert!(app.zed_delta.run_delta_command("share t1 https://delta.dev/r", false).is_err());
    assert!(app.zed_delta.run_delta_command("share t1 https://zed.dev/r", false).is_err());
    assert!(app.zed_delta.run_delta_command("share t1 https://zed.industries/r", false).is_err());
    let share = app
        .zed_delta
        .run_delta_command("share t1 https://relay.example.org", false)
        .unwrap_or_default();
    assert!(share.contains("srx://thread/t1?relay=https://relay.example.org"));

    // Kiosk read-only blocks mutations.
    for cmd in ["import .", "layout", "keymap", "theme-mode", "relnum", "trust", "task", "debug"] {
        assert!(app.zed_delta.run_zed_command(cmd, true).is_err(), "kiosk must block /zed {cmd}");
    }
    for cmd in ["fork k", "switch vwt-main", "rewind 0", "comment a.rs:1 x", "resolve 1", "share t1 https://relay.example.org"] {
        assert!(app.zed_delta.run_delta_command(cmd, true).is_err(), "kiosk must block /delta {cmd}");
    }

    let _ = fs::remove_dir_all(&root);
}
