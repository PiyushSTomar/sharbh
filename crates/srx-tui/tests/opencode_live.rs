#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` OpenCode parity integration tests for `srx-tui`.

#[cfg(unix)]
mod unix_tui_opencode_tests {
    use srx_kernel::PathRedactionContext;
    use srx_proto::{InboxDeliveryMode, PinSyncAction, PinSyncReq, RevertPhaseDto};
    use srx_tui::{DaemonBridge, TuiApp, dispatch_submitted_line};
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Child, Command};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-{tag}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn find_srxd() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            for ancestor in exe.ancestors() {
                let candidate = ancestor.join("srxd");
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
        panic!("missing sibling srxd binary (run `cargo build -p srxd --no-default-features`)");
    }

    #[test]
    fn live_srxd_tui_opencode_chat_sessions_pins_revert_compact_and_machines() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("tui-oc-s");
        let work_dir = temp_dir("tui-oc-w");

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args(["--state-dir"])
                .arg(&state_dir)
                .args(["--workspace"])
                .arg(&work_dir)
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !sock.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        let bridge = DaemonBridge::new(state_dir.clone());
        let p1 = bridge
            .send_chat_prompt("first live prompt", InboxDeliveryMode::Steer, false)
            .unwrap_or_else(|e| panic!("send_chat_prompt: {e}"));
        assert!(!p1.btw);

        let btw = bridge
            .send_chat_prompt("quick side note", InboxDeliveryMode::Steer, true)
            .unwrap_or_else(|e| panic!("send btw: {e}"));
        assert!(btw.btw);

        let sessions = bridge
            .list_chat_sessions()
            .unwrap_or_else(|e| panic!("list_chat_sessions: {e}"));
        assert_eq!(sessions.len(), 1);
        let sid = &sessions[0].session_id;

        let compact = bridge
            .compact_chat(sid)
            .unwrap_or_else(|e| panic!("compact_chat: {e}"));
        assert_eq!(compact.session_id, *sid);

        let undo = bridge
            .revert_chat(sid, RevertPhaseDto::Undo)
            .unwrap_or_else(|e| panic!("undo: {e}"));
        assert_eq!(undo.phase, "undo");

        let redo = bridge
            .revert_chat(sid, RevertPhaseDto::Redo)
            .unwrap_or_else(|e| panic!("redo: {e}"));
        assert_eq!(redo.phase, "redo");

        let pins = bridge
            .sync_pins(&PinSyncReq {
                action: PinSyncAction::Replace,
                session_ids: vec![sid.clone()],
            })
            .unwrap_or_else(|e| panic!("sync_pins: {e}"));
        assert_eq!(pins.pinned_ids, vec![sid.clone()]);

        let machines = bridge
            .list_machines()
            .unwrap_or_else(|e| panic!("list_machines: {e}"));
        assert!(machines.is_empty());

        let mut app = TuiApp::default();
        let ctx = PathRedactionContext::default();
        let _ =
            dispatch_submitted_line(&mut app, "/sessions", &ctx, Some(&work_dir), Some(&bridge));
        let _ =
            dispatch_submitted_line(&mut app, "/settings", &ctx, Some(&work_dir), Some(&bridge));
        let _ =
            dispatch_submitted_line(&mut app, "/keybinds", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(
            &mut app,
            "/delivery queue",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/effort high",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(&mut app, "/pins", &ctx, Some(&work_dir), Some(&bridge));
        let _ =
            dispatch_submitted_line(&mut app, "/machines", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(
            &mut app,
            "/stage-revert",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/clear-revert",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(&mut app, "/undo", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(&mut app, "/redo", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(&mut app, "/compact", &ctx, Some(&work_dir), Some(&bridge));
        let log = app.chat_lines.join("\n");
        assert!(log.contains("[sessions] 1 durable session(s):"), "{log}");
        assert!(log.contains("[settings] 14 categories"), "{log}");
        assert!(log.contains("[keybinds]"), "{log}");
        assert!(
            log.contains("[delivery] Inbox delivery mode persisted as queue."),
            "{log}"
        );
        assert!(
            log.contains("[effort] Reasoning effort persisted as high (thinking=high)."),
            "{log}"
        );
        assert!(log.contains("[pins] rev="), "{log}");
        assert!(
            log.contains("[machines] No remote machines configured."),
            "{log}"
        );
        assert!(log.contains("[stage-revert]"), "{log}");
        assert!(log.contains("[clear-revert]"), "{log}");
        assert!(log.contains("[undo]"), "{log}");
        assert!(
            log.contains("[redo] redone") && log.contains("turns=1"),
            "expected live redo to restore 1 turn: {log}"
        );
        assert!(log.contains("[compact]"), "{log}");

        // Wave 5 live slash commands: /review, /voice, /export, /pair, /auth, /interrupt.
        let _ = dispatch_submitted_line(
            &mut app,
            "/review src/lib.rs check bounds",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(&mut app, "/review", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(
            &mut app,
            "/voice status check",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(&mut app, "/export", &ctx, Some(&work_dir), Some(&bridge));
        let _ =
            dispatch_submitted_line(&mut app, "/pair ios", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(&mut app, "/auth", &ctx, Some(&work_dir), Some(&bridge));
        let _ =
            dispatch_submitted_line(&mut app, "/interrupt", &ctx, Some(&work_dir), Some(&bridge));
        let w5_log = app.chat_lines.join("\n");
        assert!(w5_log.contains("[review] added"), "{w5_log}");
        assert!(w5_log.contains("check bounds"), "{w5_log}");
        assert!(w5_log.contains("[voice]"), "{w5_log}");
        assert!(w5_log.contains("[export] sanitized=true"), "{w5_log}");
        assert!(w5_log.contains("[pair] sharbh://pair?"), "{w5_log}");
        assert!(w5_log.contains("[auth] status="), "{w5_log}");
        assert!(w5_log.contains("[interrupt] requested for"), "{w5_log}");

        // Wave 6 live slash commands: /diff-comments, /new, /agent, /move, /import, /cancel-inbox, /delete.
        let _ = dispatch_submitted_line(
            &mut app,
            "/diff-comments",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ =
            dispatch_submitted_line(&mut app, "/new Plan", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(
            &mut app,
            "/agent Explore",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/move repo-alt {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let exp = bridge
            .export_chat(sid)
            .unwrap_or_else(|e| panic!("export_chat for import: {e}"));
        let snap_path = work_dir.join("snap.json");
        let snap_bytes = serde_json::to_vec(&exp).unwrap_or_else(|e| panic!("encode snap: {e}"));
        fs::write(&snap_path, &snap_bytes).unwrap_or_else(|e| panic!("write snap: {e}"));
        let symlink_path = work_dir.join("snap-link.json");
        std::os::unix::fs::symlink(&snap_path, &symlink_path)
            .unwrap_or_else(|e| panic!("symlink snap: {e}"));
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/import {}", symlink_path.display()),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/import {}", snap_path.display()),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let queued = bridge
            .send_chat_prompt("queued turn", InboxDeliveryMode::Queue, false)
            .unwrap_or_else(|e| panic!("send queued prompt: {e}"));
        let cancel_id = queued.inbox_id.unwrap_or(1);
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/cancel-inbox {cancel_id} {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/fork {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(&mut app, "/stats", &ctx, Some(&work_dir), Some(&bridge));
        let all_after_fork = bridge
            .list_chat_sessions()
            .unwrap_or_else(|e| panic!("list_chat_sessions after fork: {e}"));
        assert!(
            all_after_fork
                .iter()
                .any(|s| s.parent_session_id.as_deref() == Some(sid.as_str())),
            "expected forked session linked to {sid}"
        );
        // Wave 8 live slash commands: /auth login/switch/logout, /machines add/remove,
        // /pins toggle/up/down, and /sessions <query>.
        let _ = dispatch_submitted_line(
            &mut app,
            "/auth login openai bad sk-1234567890abcdefghijklmnop",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/auth login openai work keychain://openai/work",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/auth switch openai work",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/auth logout openai work",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/machines add devbox ssh devbox.local",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/machines remove devbox ssh devbox.local",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/pins toggle {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/pins up {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/pins down {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/sessions {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ =
            dispatch_submitted_line(&mut app, "/sessions", &ctx, Some(&work_dir), Some(&bridge));
        let _ = dispatch_submitted_line(
            &mut app,
            "/find first",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        // Wave 11: /resume selects active session by prefix; /diff-comments resolve/reopen persists.
        let forked_id = all_after_fork
            .iter()
            .find(|s| s.parent_session_id.as_deref() == Some(sid.as_str()))
            .map(|s| s.session_id.clone())
            .unwrap_or_default();
        assert!(!forked_id.is_empty());
        let fork_prefix = &forked_id[..forked_id.len().min(8)];
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/resume {fork_prefix}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        assert_eq!(
            app.active_chat_session_id.as_deref(),
            Some(forked_id.as_str())
        );
        let dc_list = bridge
            .list_diff_comments(None)
            .unwrap_or_else(|e| panic!("list_diff_comments: {e}"));
        let cid = dc_list[0].annotation_id.clone();
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/diff-comments resolve {cid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/diff-comments",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/diff-comments reopen {cid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let w8_log = app.chat_lines.join("\n");
        assert!(
            w8_log.contains(&format!("[resume] active session set to {forked_id}")),
            "expected /resume confirmation: {w8_log}"
        );
        assert!(
            w8_log.contains(&format!("[diff-comments] resolved {cid} (updated=true)")),
            "expected resolve confirmation: {w8_log}"
        );
        assert!(
            w8_log.contains("[resolved]"),
            "expected [resolved] tag in /diff-comments list: {w8_log}"
        );
        assert!(
            w8_log.contains(&format!("[diff-comments] reopened {cid} (updated=true)")),
            "expected reopen confirmation: {w8_log}"
        );
        assert!(
            w8_log.contains("[auth] Refused: credentials must use keychain:// references only."),
            "{w8_log}"
        );
        assert!(
            w8_log.contains("[auth] status=stored_ref refs=1"),
            "{w8_log}"
        );
        assert!(w8_log.contains("[auth] status=switched refs=1"), "{w8_log}");
        assert!(w8_log.contains("[auth] status=removed refs=0"), "{w8_log}");
        assert!(
            w8_log.contains("[machines] add 'devbox' ok (1 configured)."),
            "{w8_log}"
        );
        assert!(
            w8_log.contains("[machines] remove 'devbox' ok (0 configured)."),
            "{w8_log}"
        );
        assert!(
            w8_log.contains(&format!("[sessions] 2 matching session(s) for '{sid}':")),
            "{w8_log}"
        );
        let sid_prefix = &sid[..sid.len().min(8)];
        assert!(
            w8_log.contains(&format!("forked_from={sid_prefix}")),
            "expected forked_from={sid_prefix} in /sessions output: {w8_log}"
        );
        assert!(
            w8_log.contains("[find] ") && w8_log.contains("matching node(s) in "),
            "expected /find header in output: {w8_log}"
        );

        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/delete {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        // Wave 12: archived list, /unarchive restore, /rename, and /resume by title substring.
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/sessions --archived {sid_prefix}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/unarchive {sid_prefix}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/rename Wave12 TUI Title",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        app.active_chat_session_id = None;
        let _ = dispatch_submitted_line(
            &mut app,
            "/resume wave12 tui",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        assert_eq!(app.active_chat_session_id.as_deref(), Some(sid.as_str()));
        let w12_log = app.chat_lines.join("\n");
        assert!(
            w12_log.contains("[archived]"),
            "expected [archived] tag in /sessions --archived: {w12_log}"
        );
        assert!(
            w12_log.contains(&format!("[unarchive] restored {sid}")),
            "expected /unarchive confirmation: {w12_log}"
        );
        assert!(
            w12_log.contains(&format!("[rename] {sid} -> Wave12 TUI Title")),
            "expected /rename confirmation: {w12_log}"
        );
        assert!(
            w12_log.contains("\"Wave12 TUI Title\""),
            "expected title in /resume confirmation: {w12_log}"
        );
        let _ = dispatch_submitted_line(
            &mut app,
            &format!("/delete {sid}"),
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        // Wave 13: /delivery, /effort, and /settings set persist to srxd.
        let _ = dispatch_submitted_line(
            &mut app,
            "/delivery queue",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/effort high",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let _ = dispatch_submitted_line(
            &mut app,
            "/settings set diff_mode split",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        let persisted = bridge
            .settings_get()
            .unwrap_or_else(|e| panic!("settings_get after TUI commands: {e}"));
        assert_eq!(persisted.default_prompt_delivery, "queue");
        assert_eq!(persisted.thinking_level, "high");
        assert_eq!(persisted.diff_mode, "split");
        let w6_log = app.chat_lines.join("\n");
        assert!(
            w6_log.contains(&format!("[fork] forked {sid} -> ")),
            "{w6_log}"
        );
        assert!(w6_log.contains("[stats] sessions="), "{w6_log}");
        assert!(
            w6_log.contains("[diff-comments] 1 diff comment(s):"),
            "{w6_log}"
        );
        assert!(w6_log.contains("[new] created "), "{w6_log}");
        assert!(w6_log.contains("[agent] mode=Explore session="), "{w6_log}");
        assert!(w6_log.contains("-> repo-alt (moved=true)"), "{w6_log}");
        assert!(
            w6_log.contains("[import] Refused: path must be a regular non-symlink file."),
            "{w6_log}"
        );
        assert!(w6_log.contains("[import] imported "), "{w6_log}");
        assert!(w6_log.contains("tainted="), "{w6_log}");
        assert!(
            w6_log.contains(&format!(
                "[cancel-inbox] session={sid} inbox_id={cancel_id} cancelled="
            )),
            "{w6_log}"
        );
        assert!(
            w6_log.contains(&format!("[delete] archived {sid}")),
            "{w6_log}"
        );

        // Offline fallback check when bridge is None.
        let mut offline_app = TuiApp::default();
        for cmd in [
            "/review",
            "/voice",
            "/export",
            "/pair",
            "/auth",
            "/interrupt",
            "/diff-comments",
            "/new",
            "/agent",
            "/move",
            "/delete",
            "/import",
            "/cancel-inbox",
            "/fork",
            "/stats",
        ] {
            let _ = dispatch_submitted_line(&mut offline_app, cmd, &ctx, Some(&work_dir), None);
        }
        let offline_log = offline_app.chat_lines.join("\n");
        assert!(offline_log.contains("[review] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[voice] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[export] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[pair] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[auth] Offline:"), "{offline_log}");
        assert!(
            offline_log.contains("[interrupt] Offline:"),
            "{offline_log}"
        );
        assert!(
            offline_log.contains("[diff-comments] Offline:"),
            "{offline_log}"
        );
        assert!(offline_log.contains("[new] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[agent] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[move] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[delete] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[import] Offline:"), "{offline_log}");
        assert!(
            offline_log.contains("[cancel-inbox] Offline:"),
            "{offline_log}"
        );
        assert!(offline_log.contains("[fork] Offline:"), "{offline_log}");
        assert!(offline_log.contains("[stats] Offline:"), "{offline_log}");

        // `/btw` slash command stays strictly in the read-only drawer without mutating chat_lines.
        let before_btw = app.chat_lines.len();
        let _ = dispatch_submitted_line(
            &mut app,
            "/btw check scope",
            &ctx,
            Some(&work_dir),
            Some(&bridge),
        );
        assert_eq!(app.chat_lines.len(), before_btw);
        assert!(!app.btw_lines.is_empty());

        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}
