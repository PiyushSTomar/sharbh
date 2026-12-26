//! Live end-to-end desktop IPC test verifying full Antigravity ADE parity against real `srxd`.

#[cfg(unix)]
mod unix_antigravity_desktop_e2e {
    use srx_proto::{
        AntigravitySettingsUpdateReq, BrowserLogsReq, BrowserNavigateReq, BrowserOpenReq,
        LearnApplyReq, LearnDraftReq, ScheduleCreateReq, ScheduleIdReq, ScheduleToggleReq,
        SubagentKillReq, SubagentMessageReq, SubagentSpawnReq,
    };
    use srx_ui::{DesktopDaemonClient, DesktopLiveAction, DesktopLiveResult};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::thread;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn unique_tmp(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-ui-ag-{label}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {label}: {e}"));
        dir
    }

    fn find_srxd_bin() -> PathBuf {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        let mut cursor: Option<&Path> = exe.parent();
        while let Some(dir) = cursor {
            let cand = dir.join("srxd");
            if cand.is_file() {
                return cand;
            }
            if dir
                .file_name()
                .is_some_and(|n| n == "debug" || n == "release")
            {
                break;
            }
            cursor = dir.parent();
        }
        panic!("missing srxd binary near test exe; run `cargo build -p srxd --bin srxd`");
    }

    fn wait_for_sock(state_dir: &Path) {
        let sock = state_dir.join("client.sock");
        for _ in 0..80 {
            if sock.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        panic!("srxd did not create {}", sock.display());
    }

    #[test]
    fn desktop_client_live_antigravity_full_lifecycle() {
        let root = unique_tmp("e2e");
        let state_dir = root.join("state");
        let work_dir = root.join("ws");
        fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
        fs::create_dir_all(work_dir.join(".agents/rules"))
            .unwrap_or_else(|e| panic!("mkdir rules: {e}"));
        fs::write(
            work_dir.join(".agents/rules/always.md"),
            "---\ntrigger: always_on\n---\n# Always\nKeep checks green.\n",
        )
        .unwrap_or_else(|e| panic!("write rule: {e}"));
        fs::write(
            work_dir.join(".agents/hooks.json"),
            r#"{"hooks":{"PreToolUse":[{"command":"true"}]}}"#,
        )
        .unwrap_or_else(|e| panic!("write hooks: {e}"));

        let srxd = find_srxd_bin();
        let child = Command::new(srxd)
            .arg("--state-dir")
            .arg(&state_dir)
            .arg("--workspace")
            .arg(&work_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let _guard = ChildGuard(child);
        wait_for_sock(&state_dir);

        let client = DesktopDaemonClient::new(state_dir.clone());

        // 1. Settings roundtrip + untrusted tighten-only clamping.
        let _ = client
            .execute(DesktopLiveAction::SettingsGet)
            .unwrap_or_else(|e| panic!("SettingsGet: {e}"));
        let saved = client
            .execute(DesktopLiveAction::SettingsUpdate(
                AntigravitySettingsUpdateReq {
                    active_model: Some("gemini-4-neon".to_owned()),
                    thinking_level: Some("xhigh".to_owned()),
                    preset: Some("request_review".to_owned()),
                    sandbox_enabled: Some(true),
                    non_workspace_file_access: Some("ask".to_owned()),
                    internet_access: Some("ask".to_owned()),
                    ..AntigravitySettingsUpdateReq::default()
                },
            ))
            .unwrap_or_else(|e| panic!("SettingsUpdate: {e}"));
        assert!(matches!(
            saved,
            DesktopLiveResult::Settings(ref dto) if dto.active_model == "gemini-4-neon"
        ));
        let clamped = client
            .execute(DesktopLiveAction::SettingsUpdate(
                AntigravitySettingsUpdateReq {
                    preset: Some("auto".to_owned()),
                    sandbox_enabled: Some(false),
                    non_workspace_file_access: Some("allow".to_owned()),
                    project_scoped: true,
                    trusted_workspace: false,
                    ..AntigravitySettingsUpdateReq::default()
                },
            ))
            .unwrap_or_else(|e| panic!("SettingsUpdate clamp: {e}"));
        assert!(matches!(
            clamped,
            DesktopLiveResult::Settings(ref dto)
                if dto.preset == "request_review" && dto.sandbox_enabled
        ));

        // 2. Subagent lifecycle.
        let spawned = client
            .execute(DesktopLiveAction::SubagentSpawn(SubagentSpawnReq {
                type_name: "research".to_owned(),
                role: "Scout".to_owned(),
                prompt: "Inspect repo".to_owned(),
                workspace_mode: Some("inherit".to_owned()),
            }))
            .unwrap_or_else(|e| panic!("SubagentSpawn: {e}"));
        let sa_id = match spawned {
            DesktopLiveResult::Subagent(sa) => sa.conversation_id,
            other => panic!("unexpected spawn result: {other:?}"),
        };
        let listed = client
            .execute(DesktopLiveAction::SubagentList)
            .unwrap_or_else(|e| panic!("SubagentList: {e}"));
        assert!(matches!(
            listed,
            DesktopLiveResult::Subagents(ref rows) if rows.iter().any(|s| s.conversation_id == sa_id)
        ));
        let _ = client
            .execute(DesktopLiveAction::SubagentMessage(SubagentMessageReq {
                conversation_id: sa_id.clone(),
                message: "Status?".to_owned(),
            }))
            .unwrap_or_else(|e| panic!("SubagentMessage: {e}"));
        let killed = client
            .execute(DesktopLiveAction::SubagentKill(SubagentKillReq {
                conversation_id: Some(sa_id),
                kill_all: false,
            }))
            .unwrap_or_else(|e| panic!("SubagentKill: {e}"));
        assert!(matches!(
            killed,
            DesktopLiveResult::SubagentKilled(ref r) if r.killed_count == 1
        ));

        // 3. Schedule lifecycle.
        let created = client
            .execute(DesktopLiveAction::ScheduleCreate(ScheduleCreateReq {
                repo_root: work_dir.to_string_lossy().into_owned(),
                cron_expr: Some("0 * * * *".to_owned()),
                one_shot_delay_secs: None,
                prompt_text: "Check status".to_owned(),
                autonomy_mode: None,
                egress_tier: None,
                enabled: true,
            }))
            .unwrap_or_else(|e| panic!("ScheduleCreate: {e}"));
        let aid = match created {
            DesktopLiveResult::Schedule(s) => s.automation_id,
            other => panic!("unexpected schedule result: {other:?}"),
        };
        let _ = client
            .execute(DesktopLiveAction::ScheduleList)
            .unwrap_or_else(|e| panic!("ScheduleList: {e}"));
        let toggled = client
            .execute(DesktopLiveAction::ScheduleToggle(ScheduleToggleReq {
                automation_id: aid.clone(),
                enabled: false,
            }))
            .unwrap_or_else(|e| panic!("ScheduleToggle: {e}"));
        assert!(matches!(
            toggled,
            DesktopLiveResult::Schedule(ref s) if !s.enabled
        ));
        let _ = client
            .execute(DesktopLiveAction::ScheduleRunNow(ScheduleIdReq {
                automation_id: aid.clone(),
            }))
            .unwrap_or_else(|e| panic!("ScheduleRunNow: {e}"));
        let _ = client
            .execute(DesktopLiveAction::ScheduleDelete(ScheduleIdReq {
                automation_id: aid,
            }))
            .unwrap_or_else(|e| panic!("ScheduleDelete: {e}"));

        // 4. Customizations discovery (rules + hooks).
        let custom = client
            .execute(DesktopLiveAction::CustomizationList)
            .unwrap_or_else(|e| panic!("CustomizationList: {e}"));
        assert!(matches!(
            custom,
            DesktopLiveResult::Customizations(ref c)
                if c.rules.iter().any(|r| r.name == "always" && r.trigger.as_deref() == Some("always_on"))
                    && c.hooks.iter().any(|h| h.trigger.as_deref() == Some("PreToolUse"))
        ));

        // 5. Digest-confirmed /learn draft + apply.
        let drafted = client
            .execute(DesktopLiveAction::LearnDraft(LearnDraftReq {
                kind: "rule".to_owned(),
                slug: "desktop-note".to_owned(),
                title: "Desktop Note".to_owned(),
                body: "Keep pure Rust.".to_owned(),
            }))
            .unwrap_or_else(|e| panic!("LearnDraft: {e}"));
        let draft = match drafted {
            DesktopLiveResult::LearnDrafted(d) => d,
            other => panic!("unexpected draft result: {other:?}"),
        };
        let bad_apply = client.execute(DesktopLiveAction::LearnApply(LearnApplyReq {
            kind: draft.kind.clone(),
            slug: draft.slug.clone(),
            markdown: draft.markdown.clone(),
            confirmed_sha256_hex: "0".repeat(64),
        }));
        assert!(bad_apply.is_err());
        let ok_apply = client
            .execute(DesktopLiveAction::LearnApply(LearnApplyReq {
                kind: draft.kind,
                slug: draft.slug,
                markdown: draft.markdown,
                confirmed_sha256_hex: draft.content_sha256_hex,
            }))
            .unwrap_or_else(|e| panic!("LearnApply: {e}"));
        assert!(matches!(ok_apply, DesktopLiveResult::LearnApplied(_)));
        assert!(work_dir.join(".agents/rules/desktop-note.md").is_file());

        // 6. Browser vault block + usage summary.
        let _ = client
            .execute(DesktopLiveAction::BrowserOpen(BrowserOpenReq {
                profile: "default".to_owned(),
                user_agent_override: None,
                preview_proxy_only: true,
                allow_downloads: false,
            }))
            .unwrap_or_else(|e| panic!("BrowserOpen: {e}"));
        let vault = client.execute(DesktopLiveAction::BrowserNavigate(BrowserNavigateReq {
            profile: "default".to_owned(),
            url: "https://vault.bitwarden.com".to_owned(),
            elements: Vec::new(),
        }));
        assert!(vault.is_err());

        let logs = client
            .execute(DesktopLiveAction::BrowserLogs(BrowserLogsReq {
                profile: "default".to_owned(),
            }))
            .unwrap_or_else(|e| panic!("BrowserLogs: {e}"));
        assert!(matches!(logs, DesktopLiveResult::BrowserLogs(_)));

        let usage = client
            .execute(DesktopLiveAction::UsageSummary)
            .unwrap_or_else(|e| panic!("UsageSummary: {e}"));
        assert!(matches!(usage, DesktopLiveResult::UsageSummary(_)));

        drop(_guard);
        let _ = fs::remove_dir_all(&root);
    }
}
