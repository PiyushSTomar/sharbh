#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` Antigravity parity E2E test for `srx-tui`.

#[cfg(unix)]
mod unix_tui_antigravity_tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use srx_kernel::PathRedactionContext;
    use srx_proto::{
        AntigravitySettingsUpdateReq, BrowserLogsReq, BrowserOpenReq, LearnApplyReq, LearnDraftReq,
        ScheduleCreateReq, ScheduleIdReq, ScheduleToggleReq, SubagentKillReq, SubagentMessageReq,
        SubagentSpawnReq,
    };
    use srx_tui::{DaemonBridge, TuiApp, TuiOverlay, render_app};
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
        let dir = std::env::temp_dir().join(format!("srx-tui-ag-{tag}-{nanos}"));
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
        panic!("missing sibling srxd binary (run `cargo build -p srxd --bin srxd`)");
    }

    fn buffer_text(backend: &TestBackend) -> String {
        let buf = backend.buffer();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                if let Some(cell) = buf.cell((x, y)) {
                    out.push_str(cell.symbol());
                }
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn live_srxd_tui_antigravity_bridge_and_overlays() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");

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

        // 1. Settings roundtrip + untrusted tighten-only clamping
        let initial = bridge
            .settings_get()
            .unwrap_or_else(|e| panic!("settings_get: {e}"));
        assert_eq!(initial.preset, "request_review");
        assert!(initial.sandbox_enabled);

        let updated = bridge
            .settings_update(&AntigravitySettingsUpdateReq {
                active_model: Some("gemini-4-neon".to_owned()),
                preset: Some("auto".to_owned()),
                sandbox_enabled: Some(false),
                notifications_enabled: Some(false),
                keep_awake: Some(true),
                project_scoped: true,
                trusted_workspace: false,
                ..AntigravitySettingsUpdateReq::default()
            })
            .unwrap_or_else(|e| panic!("settings_update: {e}"));
        assert_eq!(updated.active_model, "gemini-4-neon");
        assert_eq!(updated.preset, "request_review");
        assert!(updated.sandbox_enabled);
        assert!(!updated.notifications_enabled);
        assert!(updated.keep_awake);

        // 2. Subagent spawn -> list -> message -> kill
        let spawned = bridge
            .subagent_spawn(&SubagentSpawnReq {
                type_name: "research".to_owned(),
                role: "TUI Probe".to_owned(),
                prompt: "Check overlays".to_owned(),
                workspace_mode: Some("inherit".to_owned()),
            })
            .unwrap_or_else(|e| panic!("subagent_spawn: {e}"));
        let listed = bridge
            .subagent_list()
            .unwrap_or_else(|e| panic!("subagent_list: {e}"));
        assert!(
            listed
                .iter()
                .any(|s| s.conversation_id == spawned.conversation_id)
        );
        let msg_resp = bridge
            .subagent_message(&SubagentMessageReq {
                conversation_id: spawned.conversation_id.clone(),
                message: "Status please".to_owned(),
            })
            .unwrap_or_else(|e| panic!("subagent_message: {e}"));
        assert_eq!(msg_resp.inbox_len, 2);
        let killed = bridge
            .subagent_kill(&SubagentKillReq {
                conversation_id: Some(spawned.conversation_id),
                kill_all: false,
            })
            .unwrap_or_else(|e| panic!("subagent_kill: {e}"));
        assert_eq!(killed.killed_count, 1);

        // 3. Schedule create -> list -> toggle -> run-now -> delete
        let sched = bridge
            .schedule_create(&ScheduleCreateReq {
                repo_root: work_dir.to_string_lossy().into_owned(),
                cron_expr: Some("0 * * * *".to_owned()),
                one_shot_delay_secs: None,
                prompt_text: "TUI audit".to_owned(),
                autonomy_mode: None,
                egress_tier: None,
                enabled: true,
            })
            .unwrap_or_else(|e| panic!("schedule_create: {e}"));
        let scheds = bridge
            .schedule_list()
            .unwrap_or_else(|e| panic!("schedule_list: {e}"));
        assert!(
            scheds
                .iter()
                .any(|s| s.automation_id == sched.automation_id)
        );
        let toggled = bridge
            .schedule_toggle(&ScheduleToggleReq {
                automation_id: sched.automation_id.clone(),
                enabled: false,
            })
            .unwrap_or_else(|e| panic!("schedule_toggle: {e}"));
        assert!(!toggled.enabled);
        let _ran = bridge
            .schedule_run_now(&ScheduleIdReq {
                automation_id: sched.automation_id.clone(),
            })
            .unwrap_or_else(|e| panic!("schedule_run_now: {e}"));
        let _del = bridge
            .schedule_delete(&ScheduleIdReq {
                automation_id: sched.automation_id,
            })
            .unwrap_or_else(|e| panic!("schedule_delete: {e}"));

        // 4. Customizations + /learn draft -> bad digest fails -> confirmed apply + browser open/logs + usage
        let _customs = bridge
            .customization_list()
            .unwrap_or_else(|e| panic!("customization_list: {e}"));
        let draft = bridge
            .learn_draft(&LearnDraftReq {
                kind: "rule".to_owned(),
                slug: "tui-note".to_owned(),
                title: "TUI Note".to_owned(),
                body: "Keep terminal overlays legible.".to_owned(),
            })
            .unwrap_or_else(|e| panic!("learn_draft: {e}"));
        assert!(!draft.content_sha256_hex.is_empty());
        assert!(
            bridge
                .learn_apply(&LearnApplyReq {
                    kind: "rule".to_owned(),
                    slug: "tui-note".to_owned(),
                    markdown: draft.markdown.clone(),
                    confirmed_sha256_hex: "0".repeat(64),
                })
                .is_err()
        );
        let applied = bridge
            .learn_apply(&LearnApplyReq {
                kind: "rule".to_owned(),
                slug: "tui-note".to_owned(),
                markdown: draft.markdown,
                confirmed_sha256_hex: draft.content_sha256_hex,
            })
            .unwrap_or_else(|e| panic!("learn_apply: {e}"));
        assert!(applied.bytes_written > 0);
        assert!(work_dir.join(".agents/rules/tui-note.md").is_file());

        let _bo = bridge
            .browser_open(&BrowserOpenReq {
                profile: "default".to_owned(),
                user_agent_override: None,
                preview_proxy_only: true,
                allow_downloads: false,
            })
            .unwrap_or_else(|e| panic!("browser_open: {e}"));
        let _bl = bridge
            .browser_logs(&BrowserLogsReq {
                profile: "default".to_owned(),
            })
            .unwrap_or_else(|e| panic!("browser_logs: {e}"));

        let usage = bridge
            .usage_summary()
            .unwrap_or_else(|e| panic!("usage_summary: {e}"));
        assert!(!usage.active_model.is_empty());

        // 5. Render AuxPane & AskQuestion overlays cleanly via TestBackend
        let mut app = TuiApp::new();
        let ctx = PathRedactionContext::default();
        let _ = app.handle_slash_command("/aux", ctx);
        assert_eq!(app.overlay, TuiOverlay::AuxPane);
        let mut term = Terminal::new(TestBackend::new(100, 32))
            .unwrap_or_else(|e| panic!("terminal init: {e}"));
        term.draw(|f| render_app(f, &app))
            .unwrap_or_else(|e| panic!("draw aux pane: {e}"));
        let aux_text = buffer_text(term.backend());
        assert!(
            aux_text.contains("Background")
                || aux_text.contains("Subagents")
                || aux_text.contains("Aux"),
            "unexpected AuxPane render: {aux_text}"
        );

        app.open_question(
            "Select verification preset",
            vec!["strict".to_owned(), "request_review".to_owned()],
        );
        assert_eq!(app.overlay, TuiOverlay::AskQuestion);
        term.draw(|f| render_app(f, &app))
            .unwrap_or_else(|e| panic!("draw ask question: {e}"));
        let q_text = buffer_text(term.backend());
        assert!(
            q_text.contains("Select verification preset") && q_text.contains("strict"),
            "unexpected AskQuestion render: {q_text}"
        );

        drop(_srxd);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}
