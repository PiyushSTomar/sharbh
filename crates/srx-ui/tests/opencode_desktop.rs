#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` OpenCode Desktop parity integration tests for `srx-ui`.

#[cfg(unix)]
mod unix_ui_opencode_tests {
    use srx_proto::{
        AuthProviderReq, ChatCompactReq, ChatInboxCancelReq, ChatPromptReq, ChatRevertReq,
        ChatSessionCreateReq, ChatSessionMoveReq, DiffCommentAddReq, InboxDeliveryMode,
        MachineManageReq, PinSyncAction, PinSyncReq, RevertPhaseDto, VoiceSessionReq,
    };
    use srx_ui::{DesktopDaemonClient, OpenCodeDeskState};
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
    fn live_srxd_desktop_opencode_client_and_desk_state() {
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("ui-oc-s");
        let work_dir = temp_dir("ui-oc-w");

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

        let client = DesktopDaemonClient::new(state_dir.clone());
        let created = client
            .create_chat_session(&ChatSessionCreateReq::default())
            .unwrap_or_else(|e| panic!("create_chat_session: {e}"));
        let sid = created.session_id.clone();

        let p = client
            .send_chat_prompt(&ChatPromptReq {
                session_id: sid.clone(),
                prompt: "hello desktop".to_owned(),
                delivery: InboxDeliveryMode::Steer,
                agent_mode: "Build".to_owned(),
                model_id: None,
                attachments: Vec::new(),
                btw: false,
            })
            .unwrap_or_else(|e| panic!("send_chat_prompt: {e}"));
        assert!(!p.btw);

        let detail_before_btw = client
            .get_chat_session(&sid)
            .unwrap_or_else(|e| panic!("get_chat_session: {e}"));
        let nodes_before = detail_before_btw.nodes.len();

        let btw = client
            .send_chat_prompt(&ChatPromptReq {
                session_id: sid.clone(),
                prompt: "read-only note".to_owned(),
                delivery: InboxDeliveryMode::Steer,
                agent_mode: "Build".to_owned(),
                model_id: None,
                attachments: Vec::new(),
                btw: true,
            })
            .unwrap_or_else(|e| panic!("send btw: {e}"));
        assert!(btw.btw);

        let detail_after_btw = client
            .get_chat_session(&sid)
            .unwrap_or_else(|e| panic!("get_chat_session after btw: {e}"));
        assert_eq!(detail_after_btw.nodes.len(), nodes_before);

        let compacted = client
            .compact_chat(&ChatCompactReq {
                session_id: sid.clone(),
                target_ratio_pct: None,
            })
            .unwrap_or_else(|e| panic!("compact_chat: {e}"));
        assert_eq!(compacted.session_id, sid);

        let undone = client
            .revert_chat(&ChatRevertReq {
                session_id: sid.clone(),
                phase: RevertPhaseDto::Undo,
                target_node_id: None,
                expected_worktree_digest: None,
            })
            .unwrap_or_else(|e| panic!("revert_chat undo: {e}"));
        assert_eq!(undone.phase, "undo");
        assert_eq!(undone.status, "undone");
        assert_eq!(undone.affected_turns, 1);

        let redone = client
            .revert_chat(&ChatRevertReq {
                session_id: sid.clone(),
                phase: RevertPhaseDto::Redo,
                target_node_id: None,
                expected_worktree_digest: None,
            })
            .unwrap_or_else(|e| panic!("revert_chat redo: {e}"));
        assert_eq!(redone.phase, "redo");
        assert_eq!(redone.status, "redone");
        assert_eq!(redone.affected_turns, 1);

        let pair = client
            .create_pair_ticket("ios", 120)
            .unwrap_or_else(|e| panic!("create_pair_ticket: {e}"));
        assert!(!pair.ticket_code.is_empty());
        assert!(!pair.revoked);

        let pins = client
            .sync_pins(&PinSyncReq {
                action: PinSyncAction::Replace,
                session_ids: vec![sid.clone()],
            })
            .unwrap_or_else(|e| panic!("sync_pins: {e}"));
        assert_eq!(pins.pinned_ids, vec![sid.clone()]);

        let comment = client
            .add_diff_comment(&DiffCommentAddReq {
                worktree_id: None,
                file_path: "src/lib.rs".to_owned(),
                content_hash: "a".repeat(64),
                line_start: 10,
                line_end: 12,
                author: "reviewer".to_owned(),
                body: "Check error bound.".to_owned(),
                session_id: None,
            })
            .unwrap_or_else(|e| panic!("add_diff_comment: {e}"));
        let comments = client
            .list_diff_comments(Some("src/lib.rs".to_owned()))
            .unwrap_or_else(|e| panic!("list_diff_comments: {e}"));
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].annotation_id, comment.annotation_id);
        assert!(!comments[0].resolved);
        let res_ok = client
            .resolve_diff_comment(&srx_proto::DiffCommentResolveReq {
                annotation_id: comment.annotation_id.clone(),
                resolved: true,
            })
            .unwrap_or_else(|e| panic!("resolve_diff_comment true: {e}"));
        assert!(res_ok.resolved && res_ok.updated);
        assert!(
            client
                .list_diff_comments(Some("src/lib.rs".to_owned()))
                .unwrap_or_default()[0]
                .resolved
        );
        let reopen_ok = client
            .resolve_diff_comment(&srx_proto::DiffCommentResolveReq {
                annotation_id: comment.annotation_id.clone(),
                resolved: false,
            })
            .unwrap_or_else(|e| panic!("resolve_diff_comment false: {e}"));
        assert!(!reopen_ok.resolved && reopen_ok.updated);
        assert!(
            !client
                .list_diff_comments(Some("src/lib.rs".to_owned()))
                .unwrap_or_default()[0]
                .resolved
        );

        // Voice safety gate blocks destructive voice confirmation.
        let voice = client
            .voice_session(&VoiceSessionReq {
                session_id: Some(sid.clone()),
                action: "confirm".to_owned(),
                transcript_utf8: Some("rm -rf / approve".to_owned()),
                audio_digest_hex: None,
                confidence_bps: 9900,
            })
            .unwrap_or_else(|e| panic!("voice_session: {e}"));
        assert!(voice.requires_confirmation);
        assert!(voice.blocked_reason.is_some());

        // Remote machine add/list/remove.
        let added = client
            .manage_machine(&MachineManageReq {
                action: "add".to_owned(),
                machine_id: None,
                label: "buildbox".to_owned(),
                transport: "ssh".to_owned(),
                host: "buildbox.internal".to_owned(),
                user: Some("dev".to_owned()),
            })
            .unwrap_or_else(|e| panic!("manage_machine add: {e}"));
        assert_eq!(added.len(), 1);
        assert_eq!(client.list_machines().unwrap_or_default().len(), 1);

        // Auth provider refuses raw API keys and accepts OS-keychain references.
        assert!(
            client
                .auth_provider(&AuthProviderReq {
                    action: "login".to_owned(),
                    provider_id: Some("openai".to_owned()),
                    account_label: Some("work".to_owned()),
                    keyring_ref: Some("sk-1234567890abcdefghijklmnop".to_owned()),
                })
                .is_err()
        );
        let stored = client
            .auth_provider(&AuthProviderReq {
                action: "login".to_owned(),
                provider_id: Some("openai".to_owned()),
                account_label: Some("work".to_owned()),
                keyring_ref: Some("keychain://openai/work".to_owned()),
            })
            .unwrap_or_else(|e| panic!("auth_provider keychain ref: {e}"));
        assert_eq!(stored.accounts.len(), 1);

        // Interrupt, export, and archive durable chat session.
        client
            .interrupt_chat(&sid)
            .unwrap_or_else(|e| panic!("interrupt_chat: {e}"));
        let exported = client
            .export_chat_session(&sid)
            .unwrap_or_else(|e| panic!("export_chat_session: {e}"));
        assert!(exported.sanitized);
        assert!(!exported.sha256_hex.is_empty());

        // Move, import (nodes tainted as UntrustedExternal), and cancel inbox entry.
        let moved = client
            .move_chat_session(&ChatSessionMoveReq {
                session_id: sid.clone(),
                target_repo_id: "repo-alt".to_owned(),
            })
            .unwrap_or_else(|e| panic!("move_chat_session: {e}"));
        assert!(moved);
        let imported = client
            .import_chat_session(&exported)
            .unwrap_or_else(|e| panic!("import_chat_session: {e}"));
        let imported_detail = client
            .get_chat_session(&imported.session_id)
            .unwrap_or_else(|e| panic!("get imported session: {e}"));
        assert_eq!(imported_detail.nodes.len(), exported.nodes.len());
        assert!(
            imported_detail.nodes.iter().all(|n| n.tainted),
            "imported nodes must stay tainted"
        );
        let queued = client
            .send_chat_prompt(&ChatPromptReq {
                session_id: sid.clone(),
                prompt: "queued desktop prompt".to_owned(),
                delivery: InboxDeliveryMode::Queue,
                agent_mode: "Build".to_owned(),
                model_id: None,
                attachments: Vec::new(),
                btw: false,
            })
            .unwrap_or_else(|e| panic!("send queued prompt: {e}"));
        let cancel_id = queued.inbox_id.unwrap_or(1);
        let _cancelled = client
            .cancel_chat_inbox(&ChatInboxCancelReq {
                session_id: sid.clone(),
                inbox_id: cancel_id,
            })
            .unwrap_or_else(|e| panic!("cancel_chat_inbox: {e}"));
        // Wave 12: auto-title, update_chat_session (rename/mode/archive/unarchive), and export->import.
        let sid_detail = client
            .get_chat_session(&sid)
            .unwrap_or_else(|e| panic!("get session for title: {e}"));
        assert!(
            !sid_detail.session.title.is_empty(),
            "expected auto-title after first prompt"
        );
        let renamed = client
            .update_chat_session(&srx_proto::ChatSessionUpdateReq {
                session_id: sid.clone(),
                title: Some("Wave12 Desktop Title".to_owned()),
                archived: None,
                agent_mode: Some("Plan".to_owned()),
            })
            .unwrap_or_else(|e| panic!("update_chat_session rename/mode: {e}"));
        assert_eq!(renamed.title, "Wave12 Desktop Title");
        assert_eq!(renamed.agent_mode, "Plan");
        client
            .delete_chat_session(&imported.session_id)
            .unwrap_or_else(|e| panic!("archive imported session: {e}"));
        let arch_rows = client
            .list_chat_sessions_with_archived(true)
            .unwrap_or_else(|e| panic!("list_chat_sessions_with_archived: {e}"));
        assert!(
            arch_rows
                .iter()
                .any(|s| s.session_id == imported.session_id && s.archived)
        );
        let restored_imp = client
            .update_chat_session(&srx_proto::ChatSessionUpdateReq {
                session_id: imported.session_id.clone(),
                title: None,
                archived: Some(false),
                agent_mode: None,
            })
            .unwrap_or_else(|e| panic!("unarchive imported session: {e}"));
        assert!(!restored_imp.archived);
        let exp_roundtrip = client
            .export_chat_session(&sid)
            .unwrap_or_else(|e| panic!("export for desktop import: {e}"));
        assert_eq!(exp_roundtrip.session.title, "Wave12 Desktop Title");
        let reimported = client
            .import_chat_session(&exp_roundtrip)
            .unwrap_or_else(|e| panic!("import desktop snapshot: {e}"));
        assert_eq!(reimported.title, "Wave12 Desktop Title");
        client
            .delete_chat_session(&reimported.session_id)
            .unwrap_or_else(|e| panic!("delete reimported session: {e}"));
        client
            .delete_chat_session(&imported.session_id)
            .unwrap_or_else(|e| panic!("delete imported session: {e}"));

        // True session fork clones parent transcript nodes and isolates follow-up turns.
        let parent_detail = client
            .get_chat_session(&sid)
            .unwrap_or_else(|e| panic!("get parent before fork: {e}"));
        let forked = client
            .create_chat_session(&ChatSessionCreateReq {
                parent_session_id: Some(sid.clone()),
                ..ChatSessionCreateReq::default()
            })
            .unwrap_or_else(|e| panic!("fork session: {e}"));
        assert_eq!(forked.parent_session_id.as_deref(), Some(sid.as_str()));
        let forked_before = client
            .get_chat_session(&forked.session_id)
            .unwrap_or_else(|e| panic!("get forked session: {e}"));
        assert_eq!(forked_before.nodes.len(), parent_detail.nodes.len());
        let _ = client
            .send_chat_prompt(&ChatPromptReq {
                session_id: forked.session_id.clone(),
                prompt: "fork-only prompt".to_owned(),
                delivery: InboxDeliveryMode::Steer,
                agent_mode: "Build".to_owned(),
                model_id: None,
                attachments: Vec::new(),
                btw: false,
            })
            .unwrap_or_else(|e| panic!("prompt forked session: {e}"));
        let parent_after_fork = client
            .get_chat_session(&sid)
            .unwrap_or_else(|e| panic!("get parent after fork prompt: {e}"));
        assert_eq!(parent_after_fork.nodes.len(), parent_detail.nodes.len());
        client
            .delete_chat_session(&forked.session_id)
            .unwrap_or_else(|e| panic!("delete forked session: {e}"));

        // Project into OpenCodeDeskState and verify full UX/settings parity helpers.
        let mut desk = OpenCodeDeskState::default();
        desk.sessions = client.list_chat_sessions().unwrap_or_default();
        desk.nodes = parent_detail.nodes;
        desk.pinned_ids = pins.pinned_ids;
        desk.diff_comments = comments;
        desk.machines = added;
        desk.auth_accounts = stored.accounts;
        assert_eq!(desk.auth_accounts.len(), 1);
        desk.update_viewport_width(640);
        assert_eq!(desk.sessions.len(), 1);
        assert!(!desk.filtered_nodes().is_empty());
        desk.timeline_find = "hello desktop".to_owned();
        assert_eq!(desk.filtered_nodes().len(), 1);
        desk.timeline_find = "no-such-timeline-wave10".to_owned();
        assert!(desk.filtered_nodes().is_empty());
        desk.timeline_find.clear();
        assert!(
            imported_detail.nodes.iter().all(|n| n.tainted),
            "imported nodes projected into desktop must remain tainted"
        );
        assert_eq!(forked.parent_session_id.as_deref(), Some(sid.as_str()));
        assert_eq!(desk.pinned_ids.len(), 1);
        assert_eq!(desk.diff_comments.len(), 1);
        assert_eq!(desk.machines.len(), 1);
        assert_eq!(srx_ui::CANONICAL_PROVIDERS.len(), 42);
        assert_eq!(srx_ui::OPEN_CODE_SLASH_COMMANDS.len(), 16);
        assert_eq!(srx_ui::OpenCodeSettingsPage::ALL.len(), 14);
        for page in srx_ui::OpenCodeSettingsPage::ALL {
            assert!(!desk.settings_detail_rows(page).is_empty());
        }
        assert!(desk.toggle_resolve_comment(&comment.annotation_id));
        assert!(!desk.toggle_resolve_comment(&comment.annotation_id));
        assert_eq!(desk.filtered_sessions().len(), 1);
        desk.session_query = sid.clone();
        assert_eq!(desk.filtered_sessions().len(), 1);
        desk.session_query = "no-such-session-wave8".to_owned();
        assert!(desk.filtered_sessions().is_empty());
        desk.session_query.clear();
        assert!(desk.toggle_archive_session(&sid));
        assert!(desk.filtered_sessions().is_empty());
        assert!(!desk.toggle_archive_session(&sid));
        assert_eq!(desk.filtered_sessions().len(), 1);

        // Wave 8: auth switch and logout round-trip against live srxd.
        let switched = client
            .auth_provider(&AuthProviderReq {
                action: "switch".to_owned(),
                provider_id: Some("openai".to_owned()),
                account_label: Some("work".to_owned()),
                keyring_ref: None,
            })
            .unwrap_or_else(|e| panic!("auth_provider switch: {e}"));
        assert_eq!(switched.accounts.len(), 1);
        let logged_out = client
            .auth_provider(&AuthProviderReq {
                action: "logout".to_owned(),
                provider_id: Some("openai".to_owned()),
                account_label: Some("work".to_owned()),
                keyring_ref: None,
            })
            .unwrap_or_else(|e| panic!("auth_provider logout: {e}"));
        assert!(logged_out.accounts.is_empty());

        // Wave 13: persisted OpenCode settings round-trip and untrusted tighten-only clamp.
        let updated_settings = client
            .update_settings(&srx_proto::AntigravitySettingsUpdateReq {
                default_agent_mode: Some("Plan".to_owned()),
                compaction_buffer_pct: Some(30),
                theme_slug: Some("nord-frost".to_owned()),
                diff_mode: Some("split".to_owned()),
                show_thinking: Some(true),
                keymap_mode: Some("vim".to_owned()),
                two_phase_revert: Some(true),
                voice_safety_gate: Some(true),
                ..srx_proto::AntigravitySettingsUpdateReq::default()
            })
            .unwrap_or_else(|e| panic!("update_settings wave13: {e}"));
        assert_eq!(updated_settings.default_agent_mode, "Plan");
        assert_eq!(updated_settings.compaction_buffer_pct, 30);
        assert_eq!(updated_settings.theme_slug, "nord-frost");
        assert_eq!(updated_settings.diff_mode, "split");
        assert!(updated_settings.show_thinking);
        assert_eq!(updated_settings.keymap_mode, "vim");
        assert!(updated_settings.two_phase_revert);
        assert!(updated_settings.voice_safety_gate);
        let fetched_settings = client
            .get_settings()
            .unwrap_or_else(|e| panic!("get_settings wave13: {e}"));
        assert_eq!(fetched_settings.default_agent_mode, "Plan");
        assert_eq!(fetched_settings.compaction_buffer_pct, 30);
        assert_eq!(fetched_settings.theme_slug, "nord-frost");
        assert_eq!(fetched_settings.diff_mode, "split");
        assert!(fetched_settings.show_thinking);
        assert_eq!(fetched_settings.keymap_mode, "vim");
        let clamped_settings = client
            .update_settings(&srx_proto::AntigravitySettingsUpdateReq {
                two_phase_revert: Some(false),
                voice_safety_gate: Some(false),
                project_scoped: true,
                trusted_workspace: false,
                ..srx_proto::AntigravitySettingsUpdateReq::default()
            })
            .unwrap_or_else(|e| panic!("update_settings untrusted clamp wave13: {e}"));
        assert!(
            clamped_settings.two_phase_revert,
            "untrusted project_scoped update must not disable two_phase_revert"
        );
        assert!(
            clamped_settings.voice_safety_gate,
            "untrusted project_scoped update must not disable voice_safety_gate"
        );
        let _ = client
            .update_settings(&srx_proto::AntigravitySettingsUpdateReq {
                default_agent_mode: Some("Build".to_owned()),
                ..srx_proto::AntigravitySettingsUpdateReq::default()
            })
            .unwrap_or_else(|e| panic!("restore default_agent_mode wave13: {e}"));

        client
            .delete_chat_session(&sid)
            .unwrap_or_else(|e| panic!("delete_chat_session: {e}"));
        assert!(client.list_chat_sessions().unwrap_or_default().is_empty());

        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}

#[test]
fn phase3_session_headers_lru_and_external_launcher_contracts() {
    use srx_sys::desktop::ExternalLauncher;
    use srx_ui::{
        CachedReviewSummary, OpenCodeDeskState, SESSION_DETAIL_LRU_CAPACITY,
        SESSION_HEADERS_FILENAME, SessionHeaderEntryV1, SessionHeadersV1,
        load_or_default_session_headers_file, save_session_headers_file,
    };
    use std::fs;
    use std::path::Path;

    // 1. Frame-0 session headers cache (0o600, scrubbed, deduplicated).
    let dir = std::env::temp_dir().join(format!("srx-ui-oc-p3-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let headers_path = dir.join(SESSION_HEADERS_FILENAME);
    let headers = SessionHeadersV1 {
        schema_ver: 1,
        headers: vec![SessionHeaderEntryV1 {
            session_id: "sess-a".to_owned(),
            title: "Rotate ghp_1234567890abcdefghijklmnopqrstuvwxyz".to_owned(),
            repo_id: Some("sharbh".to_owned()),
            agent_mode: "Build".to_owned(),
            archived: false,
            updated_ns: 42,
            worktree_id: Some("main".to_owned()),
        }],
    };
    save_session_headers_file(&headers_path, &headers).unwrap_or_else(|e| panic!("save: {e}"));
    let loaded =
        load_or_default_session_headers_file(&headers_path).unwrap_or_else(|e| panic!("load: {e}"));
    assert_eq!(loaded.headers.len(), 1);
    assert!(!loaded.headers[0].title.contains("ghp_1234567890"));

    // 2. 4-entry session LRU + mutation lock.
    let mut desk = OpenCodeDeskState::default();
    for idx in 1..=5 {
        let sid = format!("s{idx}");
        let _ = desk.begin_session_switch(&sid);
        assert!(!desk.can_mutate_active_session(None));
        assert!(desk.complete_session_refresh(
            &sid,
            format!("chg-{idx}"),
            Vec::new(),
            Some(CachedReviewSummary {
                worktree_id: format!("wt-{idx}"),
                file_count: 1,
                added_lines: 2,
                removed_lines: 1,
                hunk_count: 1,
            }),
        ));
    }
    assert_eq!(desk.cached_session_count(), SESSION_DETAIL_LRU_CAPACITY);
    assert!(desk.cached_review_summary("s1").is_none());
    assert!(desk.cached_review_summary("s5").is_some());

    // 3. ExternalLauncher `--` separation and sensitive-path denial.
    let root = Path::new("/tmp/ws");
    assert!(ExternalLauncher::editor_command("zed", root, ".env").is_err());
    let (prog, args) = ExternalLauncher::launcher_command(
        "open-viewer",
        &["open-viewer".to_owned()],
        root,
        "a.pdf",
    )
    .unwrap_or_else(|e| panic!("launcher: {e}"));
    assert_eq!(prog, "open-viewer");
    assert_eq!(args[0], "--");

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(any(feature = "gpui-headless", feature = "gpui-native"))]
#[test]
fn wave2_frame0_session_headers_hydration_and_external_browser_guards() {
    use srx_icons::theme::ThemeId;
    use srx_ui::gpui_app::SharbhDesktopView;
    use srx_ui::{
        SESSION_HEADERS_FILENAME, SessionHeaderEntryV1, SessionHeadersV1,
        load_or_default_session_headers_file, save_session_headers_file,
    };
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let state_dir = std::env::temp_dir().join(format!("srx-ui-w2-s-{nanos}"));
    let work_dir = std::env::temp_dir().join(format!("srx-ui-w2-w-{nanos}"));
    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&work_dir);
    fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    fs::create_dir_all(work_dir.join("src")).unwrap_or_else(|e| panic!("mkdir work: {e}"));
    fs::write(work_dir.join("src/main.rs"), "fn main() {}\n")
        .unwrap_or_else(|e| panic!("write main.rs: {e}"));

    let headers_path = state_dir.join(SESSION_HEADERS_FILENAME);
    save_session_headers_file(
        &headers_path,
        &SessionHeadersV1 {
            schema_ver: 1,
            headers: vec![SessionHeaderEntryV1 {
                session_id: "sess-frame0".to_owned(),
                title: "Leak ghp_1234567890abcdefghijklmnopqrstuvwxyz".to_owned(),
                repo_id: Some("sharbh".to_owned()),
                agent_mode: "Plan".to_owned(),
                archived: false,
                updated_ns: 99,
                worktree_id: Some("wt-main".to_owned()),
            }],
        },
    )
    .unwrap_or_else(|e| panic!("seed headers: {e}"));

    // 1. Deferred Frame-0 boot hydrates scrubbed session headers before daemon sync.
    let view = SharbhDesktopView::with_workspace_deferred(
        Some(state_dir.clone()),
        Some(work_dir.clone()),
        false,
        ThemeId::SharbhDark,
        false,
    );
    assert_eq!(view.oc.sessions.len(), 1);
    assert_eq!(view.oc.sessions[0].session_id, "sess-frame0");
    assert_eq!(view.oc.sessions[0].agent_mode, "Plan");
    assert!(!view.oc.sessions[0].title.contains("ghp_1234567890"));

    // 2. Round-trip persistence writes 0o600 scrubbed JSON.
    let out_path = state_dir.join("persisted-headers.json");
    view.persist_session_headers_to_path(&out_path)
        .unwrap_or_else(|e| panic!("persist headers: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&out_path)
            .unwrap_or_else(|e| panic!("stat: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    let reloaded =
        load_or_default_session_headers_file(&out_path).unwrap_or_else(|e| panic!("reload: {e}"));
    assert_eq!(reloaded.headers.len(), 1);
    assert_eq!(reloaded.headers[0].session_id, "sess-frame0");

    // 3. System browser handoff fails closed under AirgapLocal (None or AirgapLocal).
    assert!(
        view.build_system_browser_command("http://localhost:3000/app")
            .is_ok()
    );
    assert!(
        view.build_system_browser_command("https://example.com")
            .is_err()
    );
    assert!(
        view.build_system_browser_command("javascript:alert(1)")
            .is_err()
    );
    assert!(
        view.build_system_browser_command("file:///etc/passwd")
            .is_err()
    );

    // 4. External reveal confines paths and blocks sensitive files.
    assert!(view.build_reveal_external_command("src/main.rs").is_ok());
    for bad in [".env", ".ssh/id_ed25519", "keys/cert.pem", "../escape"] {
        assert!(
            view.build_reveal_external_command(bad).is_err(),
            "expected reveal denial for {bad}"
        );
    }

    // 5. TvKiosk denies both external launchers.
    let kiosk = SharbhDesktopView::with_workspace_deferred(
        None,
        Some(work_dir.clone()),
        true,
        ThemeId::SharbhDark,
        false,
    );
    assert!(
        kiosk
            .build_system_browser_command("http://localhost:3000")
            .is_err()
    );
    assert!(kiosk.build_reveal_external_command("src/main.rs").is_err());

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&work_dir);
}

#[cfg(any(feature = "gpui-headless", feature = "gpui-native"))]
#[test]
fn wave3_live_session_switch_lru_and_mutation_lock_guard() {
    use srx_icons::theme::ThemeId;
    use srx_ui::gpui_app::SharbhDesktopView;

    let mut view =
        SharbhDesktopView::with_workspace_deferred(None, None, false, ThemeId::SharbhDark, false);

    // Cold miss switches immediately and locks mutations until refresh completes.
    assert!(!view.oc_switch_session("sess-1".to_owned()));
    assert!(!view.oc.can_mutate_active_session(None));
    assert!(view.status_message.contains("Loading session sess-1"));

    // Completing refresh unlocks mutations and caches sess-1 in the 4-entry LRU.
    assert!(
        view.oc
            .complete_session_refresh("sess-1", "rev-1".to_owned(), Vec::new(), None)
    );
    assert!(view.oc.can_mutate_active_session(None));

    // Switching to sess-2 misses, then switching back to sess-1 hits cache and re-locks.
    assert!(!view.oc_switch_session("sess-2".to_owned()));
    assert!(
        view.oc
            .complete_session_refresh("sess-2", "rev-2".to_owned(), Vec::new(), None)
    );
    assert!(view.oc_switch_session("sess-1".to_owned()));
    assert!(view.status_message.contains("cached session sess-1"));
    assert!(!view.oc.can_mutate_active_session(None));
}
