#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` OpenCode CLI parity integration tests and Section 12 refusal checks.

#[cfg(unix)]
mod unix_opencode_cli_tests {
    use serde_json::Value;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Output};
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
        let dir = std::env::temp_dir().join(format!("srx-oc-cli-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn srx_bin() -> &'static Path {
        Path::new(env!("CARGO_BIN_EXE_srx"))
    }

    fn find_srxd() -> PathBuf {
        if let Some(dir) = srx_bin().parent() {
            for cand in [
                dir.join("srxd"),
                dir.parent().map(|p| p.join("srxd")).unwrap_or_default(),
            ] {
                if cand.is_file() {
                    return cand;
                }
            }
        }
        panic!("missing sibling srxd binary (run `cargo build -p srxd --no-default-features`)");
    }

    fn run_srx(args: &[&str]) -> Output {
        Command::new(srx_bin())
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("run srx {args:?}: {e}"))
    }

    #[test]
    fn live_opencode_cli_parity_and_section12_refusals() {
        // Section 12 refusals: bypass flags do not exist.
        let yolo = run_srx(&["--yolo"]);
        assert!(!yolo.status.success(), "--yolo must be rejected");
        let skip = run_srx(&["--dangerously-skip-permissions"]);
        assert!(
            !skip.status.success(),
            "--dangerously-skip-permissions must be rejected"
        );

        // Offline curated model catalog (42 providers, 43 entries).
        let models_out = run_srx(&["models", "--json"]);
        assert!(
            models_out.status.success(),
            "srx models --json stderr: {}",
            String::from_utf8_lossy(&models_out.stderr)
        );
        let models_json: Value = serde_json::from_slice(&models_out.stdout)
            .unwrap_or_else(|e| panic!("parse models json: {e}"));
        let model_rows = models_json
            .as_array()
            .unwrap_or_else(|| panic!("expected models JSON array"));
        assert!(
            model_rows.len() >= 42,
            "expected >= 42 model entries, got {}",
            model_rows.len()
        );

        // Start real srxd daemon.
        let srxd_bin = find_srxd();
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let _srxd = ChildGuard(
            Command::new(&srxd_bin)
                .args(["--state-dir", &state_str, "--workspace", &work_str])
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        // `srx chat` creates a session and records a turn.
        let chat = run_srx(&[
            "chat",
            "hello",
            "opencode",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            chat.status.success(),
            "srx chat failed: {}",
            String::from_utf8_lossy(&chat.stderr)
        );
        let chat_json: Value =
            serde_json::from_slice(&chat.stdout).unwrap_or_else(|e| panic!("parse chat json: {e}"));
        let sid = chat_json["session_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!sid.is_empty(), "missing session_id in {chat_json}");

        let show_before = run_srx(&[
            "sessions",
            "show",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(show_before.status.success());
        let before_json: Value = serde_json::from_slice(&show_before.stdout)
            .unwrap_or_else(|e| panic!("parse show json: {e}"));
        let nodes_before = before_json["nodes"].as_array().map_or(0, Vec::len);

        // `srx ask --btw` stays read-only without mutating transcript nodes.
        let btw = run_srx(&[
            "ask",
            "side",
            "question",
            "--session",
            &sid,
            "--btw",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            btw.status.success(),
            "srx ask --btw failed: {}",
            String::from_utf8_lossy(&btw.stderr)
        );
        let show_after = run_srx(&[
            "sessions",
            "show",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        let after_json: Value = serde_json::from_slice(&show_after.stdout)
            .unwrap_or_else(|e| panic!("parse show json after btw: {e}"));
        let nodes_after = after_json["nodes"].as_array().map_or(0, Vec::len);
        assert_eq!(nodes_after, nodes_before, "/btw must not mutate transcript");

        // `sessions list`, `export`, `compact`, `revert`.
        let list_out = run_srx(&["sessions", "list", "--state-dir", &state_str, "--json"]);
        assert!(list_out.status.success());
        assert!(String::from_utf8_lossy(&list_out.stdout).contains(&sid));

        let export_path = work_dir.join("export.json");
        let export_str = export_path.to_string_lossy().into_owned();
        let export_out = run_srx(&[
            "sessions",
            "export",
            &sid,
            "--out",
            &export_str,
            "--state-dir",
            &state_str,
        ]);
        assert!(
            export_out.status.success(),
            "export failed: {}",
            String::from_utf8_lossy(&export_out.stderr)
        );
        assert!(export_path.is_file());

        let compact_out = run_srx(&["sessions", "compact", &sid, "--state-dir", &state_str]);
        assert!(compact_out.status.success());

        let revert_out = run_srx(&[
            "sessions",
            "revert",
            &sid,
            "--phase",
            "undo",
            "--state-dir",
            &state_str,
        ]);
        assert!(revert_out.status.success());

        let redo_out = run_srx(&[
            "sessions",
            "revert",
            &sid,
            "--phase",
            "redo",
            "--state-dir",
            &state_str,
        ]);
        assert!(
            redo_out.status.success(),
            "sessions revert redo failed: {}",
            String::from_utf8_lossy(&redo_out.stderr)
        );
        let redo_stdout = String::from_utf8_lossy(&redo_out.stdout);
        assert!(
            redo_stdout.contains("redone") && redo_stdout.contains("1"),
            "expected redo to restore 1 turn: {redo_stdout}"
        );

        // `srx sessions fork`, `interrupt`, and `cancel-inbox` (Wave 7).
        let fork_out = run_srx(&[
            "sessions",
            "fork",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            fork_out.status.success(),
            "sessions fork failed: {}",
            String::from_utf8_lossy(&fork_out.stderr)
        );
        let fork_json: Value =
            serde_json::from_slice(&fork_out.stdout).unwrap_or_else(|e| panic!("parse fork: {e}"));
        assert_eq!(fork_json["parent_session_id"].as_str(), Some(sid.as_str()));
        let fork_id = fork_json["session_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!fork_id.is_empty());
        let fork_show = run_srx(&[
            "sessions",
            "show",
            &fork_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(fork_show.status.success());
        let fork_detail: Value = serde_json::from_slice(&fork_show.stdout)
            .unwrap_or_else(|e| panic!("parse fork show: {e}"));
        let parent_show_now = run_srx(&[
            "sessions",
            "show",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        let parent_detail_now: Value = serde_json::from_slice(&parent_show_now.stdout)
            .unwrap_or_else(|e| panic!("parse parent show: {e}"));
        assert_eq!(
            fork_detail["nodes"].as_array().map_or(0, Vec::len),
            parent_detail_now["nodes"].as_array().map_or(0, Vec::len),
            "forked session must clone parent transcript nodes"
        );
        let fork_find = run_srx(&[
            "sessions",
            "show",
            &fork_id,
            "--find",
            "hello",
            "--state-dir",
            &state_str,
        ]);
        assert!(
            fork_find.status.success(),
            "sessions show --find failed: {}",
            String::from_utf8_lossy(&fork_find.stderr)
        );
        let fork_find_out = String::from_utf8_lossy(&fork_find.stdout);
        assert!(
            fork_find_out.contains("parent=") && fork_find_out.contains("hello"),
            "expected parent= and matching node in --find output: {fork_find_out}"
        );
        let int_out = run_srx(&[
            "sessions",
            "interrupt",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            int_out.status.success(),
            "sessions interrupt failed: {}",
            String::from_utf8_lossy(&int_out.stderr)
        );
        let cancel_out = run_srx(&[
            "sessions",
            "cancel-inbox",
            &sid,
            "1",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            cancel_out.status.success(),
            "sessions cancel-inbox failed: {}",
            String::from_utf8_lossy(&cancel_out.stderr)
        );
        let cancel_json: Value = serde_json::from_slice(&cancel_out.stdout)
            .unwrap_or_else(|e| panic!("parse cancel-inbox: {e}"));
        assert!(cancel_json.get("cancelled").is_some());

        // Wave 12: auto-title, rename, mode update, delete -> list --archived -> unarchive.
        let rename_out = run_srx(&[
            "sessions",
            "rename",
            &sid,
            "Wave12 CLI Session",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            rename_out.status.success(),
            "sessions rename failed: {}",
            String::from_utf8_lossy(&rename_out.stderr)
        );
        let rename_json: Value = serde_json::from_slice(&rename_out.stdout)
            .unwrap_or_else(|e| panic!("parse rename json: {e}"));
        assert_eq!(rename_json["title"].as_str(), Some("Wave12 CLI Session"));

        let mode_out = run_srx(&[
            "sessions",
            "mode",
            &sid,
            "Explore",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            mode_out.status.success(),
            "sessions mode failed: {}",
            String::from_utf8_lossy(&mode_out.stderr)
        );
        let mode_json: Value = serde_json::from_slice(&mode_out.stdout)
            .unwrap_or_else(|e| panic!("parse mode json: {e}"));
        assert_eq!(mode_json["agent_mode"].as_str(), Some("Explore"));

        let del_fork = run_srx(&["sessions", "delete", &fork_id, "--state-dir", &state_str]);
        assert!(del_fork.status.success());
        let arch_list = run_srx(&[
            "sessions",
            "list",
            "--archived",
            "--query",
            &fork_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(arch_list.status.success());
        let arch_rows: Value = serde_json::from_slice(&arch_list.stdout)
            .unwrap_or_else(|e| panic!("parse archived list: {e}"));
        assert!(
            arch_rows.as_array().is_some_and(|a| a
                .iter()
                .any(|r| r["session_id"].as_str() == Some(&fork_id)
                    && r["archived"].as_bool() == Some(true))),
            "expected archived fork in --archived list: {arch_rows}"
        );
        let unarch = run_srx(&[
            "sessions",
            "unarchive",
            &fork_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            unarch.status.success(),
            "sessions unarchive failed: {}",
            String::from_utf8_lossy(&unarch.stderr)
        );
        let unarch_json: Value = serde_json::from_slice(&unarch.stdout)
            .unwrap_or_else(|e| panic!("parse unarchive json: {e}"));
        assert_eq!(unarch_json["archived"].as_bool(), Some(false));

        // `srx stats --json`.
        let stats_out = run_srx(&["stats", "--state-dir", &state_str, "--json"]);
        assert!(stats_out.status.success());

        // `srx auth login` rejects raw secret, accepts OS-keychain reference.
        let bad_auth = run_srx(&[
            "auth",
            "login",
            "openai",
            "--keyring-ref",
            "sk-1234567890abcdefghijklmnop",
            "--state-dir",
            &state_str,
        ]);
        assert!(!bad_auth.status.success(), "raw API key must be rejected");

        let ok_auth = run_srx(&[
            "auth",
            "login",
            "openai",
            "--label",
            "work",
            "--keyring-ref",
            "keychain://openai/work",
            "--state-dir",
            &state_str,
        ]);
        assert!(
            ok_auth.status.success(),
            "keychain ref auth failed: {}",
            String::from_utf8_lossy(&ok_auth.stderr)
        );
        let auth_list = run_srx(&["auth", "list", "--state-dir", &state_str, "--json"]);
        assert!(auth_list.status.success());
        assert!(String::from_utf8_lossy(&auth_list.stdout).contains("openai"));

        // `srx machine add` / `list` / `remove`.
        let m_add = run_srx(&[
            "machine",
            "add",
            "buildbox",
            "--transport",
            "ssh",
            "--host",
            "buildbox.internal",
            "--state-dir",
            &state_str,
        ]);
        assert!(m_add.status.success());
        let m_list = run_srx(&["machine", "list", "--state-dir", &state_str, "--json"]);
        assert!(m_list.status.success());
        assert!(String::from_utf8_lossy(&m_list.stdout).contains("buildbox"));
        let m_rm = run_srx(&["machine", "remove", "buildbox", "--state-dir", &state_str]);
        assert!(m_rm.status.success());

        // `srx settings catalog --json`.
        let sc = run_srx(&["settings", "catalog", "--json"]);
        assert!(
            sc.status.success(),
            "settings catalog failed: {}",
            String::from_utf8_lossy(&sc.stderr)
        );
        let sc_json: Value = serde_json::from_slice(&sc.stdout)
            .unwrap_or_else(|e| panic!("parse catalog json: {e}"));
        assert_eq!(sc_json["category_count"], 14);
        assert_eq!(sc_json["slash_command_count"], 16);
        assert_eq!(sc_json["compaction_buffer_pct"], 20);
        assert_eq!(sc_json["secret_storage"], "os_keyring_only");
        assert_eq!(sc_json["ct_log_leaks"], false);

        // `srx pins replace` / `list` / `up` / `down`.
        let pin_set = run_srx(&["pins", "replace", &sid, "--state-dir", &state_str, "--json"]);
        assert!(
            pin_set.status.success(),
            "pins replace failed: {}",
            String::from_utf8_lossy(&pin_set.stderr)
        );
        let pin_list = run_srx(&["pins", "list", "--state-dir", &state_str, "--json"]);
        assert!(pin_list.status.success());
        assert!(String::from_utf8_lossy(&pin_list.stdout).contains(&sid));

        // Wave 8: `srx sessions list --query` and `srx pins up/down`.
        let q_hit = run_srx(&[
            "sessions",
            "list",
            "--query",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            q_hit.status.success(),
            "sessions list --query failed: {}",
            String::from_utf8_lossy(&q_hit.stderr)
        );
        let q_hit_json: Value =
            serde_json::from_slice(&q_hit.stdout).unwrap_or_else(|e| panic!("parse q_hit: {e}"));
        assert_eq!(q_hit_json.as_array().map_or(0, Vec::len), 2);

        let q_miss = run_srx(&[
            "sessions",
            "list",
            "--query",
            "definitely-no-match-xyz",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(q_miss.status.success());
        let q_miss_json: Value =
            serde_json::from_slice(&q_miss.stdout).unwrap_or_else(|e| panic!("parse q_miss: {e}"));
        assert_eq!(q_miss_json.as_array().map_or(0, Vec::len), 0);

        let pin_two = run_srx(&[
            "pins",
            "replace",
            &sid,
            &fork_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(pin_two.status.success());
        let pin_up = run_srx(&["pins", "up", &fork_id, "--state-dir", &state_str, "--json"]);
        assert!(
            pin_up.status.success(),
            "pins up failed: {}",
            String::from_utf8_lossy(&pin_up.stderr)
        );
        let pin_up_json: Value =
            serde_json::from_slice(&pin_up.stdout).unwrap_or_else(|e| panic!("parse pin_up: {e}"));
        assert_eq!(
            pin_up_json["pinned_ids"][0].as_str(),
            Some(fork_id.as_str())
        );
        let pin_down = run_srx(&[
            "pins",
            "down",
            &fork_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            pin_down.status.success(),
            "pins down failed: {}",
            String::from_utf8_lossy(&pin_down.stderr)
        );
        let pin_down_json: Value = serde_json::from_slice(&pin_down.stdout)
            .unwrap_or_else(|e| panic!("parse pin_down: {e}"));
        assert_eq!(pin_down_json["pinned_ids"][0].as_str(), Some(sid.as_str()));

        // `srx diff-comments add` / `list`.
        let dc_add = run_srx(&[
            "diff-comments",
            "add",
            "--file",
            "src/lib.rs",
            "--line-start",
            "1",
            "--line-end",
            "2",
            "--body",
            "verify invariant",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            dc_add.status.success(),
            "diff-comments add failed: {}",
            String::from_utf8_lossy(&dc_add.stderr)
        );
        let dc_list = run_srx(&[
            "diff-comments",
            "list",
            "--file",
            "src/lib.rs",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(dc_list.status.success());
        assert!(String::from_utf8_lossy(&dc_list.stdout).contains("verify invariant"));

        // `srx voice check` against live srxd.
        let vc = run_srx(&[
            "voice",
            "check",
            "run",
            "status",
            "--session",
            &sid,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            vc.status.success(),
            "voice check failed: {}",
            String::from_utf8_lossy(&vc.stderr)
        );

        // Wave 11: persistent diff-comments resolve & reopen.
        let dc_list_raw = run_srx(&["diff-comments", "list", "--state-dir", &state_str, "--json"]);
        assert!(dc_list_raw.status.success());
        let dc_list_json: Value = serde_json::from_slice(&dc_list_raw.stdout)
            .unwrap_or_else(|e| panic!("parse dc list: {e}"));
        let ann_id = dc_list_json[0]["annotation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!ann_id.is_empty(), "expected at least one diff comment");
        let dc_res = run_srx(&[
            "diff-comments",
            "resolve",
            &ann_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            dc_res.status.success(),
            "diff-comments resolve failed: {}",
            String::from_utf8_lossy(&dc_res.stderr)
        );
        let dc_res_json: Value = serde_json::from_slice(&dc_res.stdout)
            .unwrap_or_else(|e| panic!("parse dc resolve: {e}"));
        assert_eq!(dc_res_json["resolved"], true);
        let dc_text = run_srx(&["diff-comments", "list", "--state-dir", &state_str]);
        assert!(dc_text.status.success());
        assert!(
            String::from_utf8_lossy(&dc_text.stdout).contains("[resolved]"),
            "expected [resolved] tag in list: {}",
            String::from_utf8_lossy(&dc_text.stdout)
        );
        let dc_reopen = run_srx(&[
            "diff-comments",
            "resolve",
            &ann_id,
            "--reopen",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(dc_reopen.status.success());
        let dc_reopen_json: Value = serde_json::from_slice(&dc_reopen.stdout)
            .unwrap_or_else(|e| panic!("parse dc reopen: {e}"));
        assert_eq!(dc_reopen_json["resolved"], false);
        let vc_json: Value =
            serde_json::from_slice(&vc.stdout).unwrap_or_else(|e| panic!("parse voice json: {e}"));
        assert!(vc_json["sanitized_transcript"].as_str().is_some());

        // `srx import-opencode` (dry-run + --apply with JSONC, secret redaction, weakening rule block, agent md).
        let oc_src = temp_dir("oc-src");
        let oc_repo = temp_dir("oc-repo");
        let oc_agents = oc_repo.join(".opencode/agents");
        std::fs::create_dir_all(&oc_agents)
            .unwrap_or_else(|e| panic!("mkdir .opencode/agents: {e}"));
        std::fs::write(
            oc_src.join("opencode.json"),
            "// JSONC comment\n{\n  \"compaction\": { \"buffer\": \"25%\" },\n  \"api_key\": \"sk-1234567890abcdefghijklmnop\",\n  \"keybinds\": { \"send\": \"Mod+Enter\" },\n  \"permissions\": [\n    { \"action\": \"shell\", \"resource\": \"git status *\", \"effect\": \"allow\" },\n    { \"action\": \"*\", \"resource\": \"*\", \"effect\": \"allow\" }\n  ]\n}\n",
        )
        .unwrap_or_else(|e| panic!("write opencode.json: {e}"));
        std::fs::write(
            oc_agents.join("reviewer.md"),
            "---\ndescription: Code reviewer\nmode: plan\n---\nReview carefully.\n",
        )
        .unwrap_or_else(|e| panic!("write reviewer.md: {e}"));

        let oc_src_str = oc_src.to_string_lossy().into_owned();
        let oc_repo_str = oc_repo.to_string_lossy().into_owned();
        let dry = run_srx(&[
            "import-opencode",
            "--source",
            &oc_src_str,
            "--repo",
            &oc_repo_str,
            "--json",
        ]);
        assert!(
            dry.status.success(),
            "import-opencode dry-run failed: {}",
            String::from_utf8_lossy(&dry.stderr)
        );
        let dry_json: Value =
            serde_json::from_slice(&dry.stdout).unwrap_or_else(|e| panic!("parse dry json: {e}"));
        assert_eq!(dry_json["applied"], false);
        assert!(dry_json["secrets_stripped"].as_u64().unwrap_or(0) >= 1);
        assert!(dry_json["blocked_weakening"].as_u64().unwrap_or(0) >= 1);
        assert_eq!(dry_json["agents_count"], 1);
        assert!(!oc_repo.join(".srx/opencode-import.yaml").exists());

        let applied = run_srx(&[
            "import-opencode",
            "--source",
            &oc_src_str,
            "--repo",
            &oc_repo_str,
            "--apply",
            "--json",
        ]);
        assert!(
            applied.status.success(),
            "import-opencode apply failed: {}",
            String::from_utf8_lossy(&applied.stderr)
        );
        let imported_yaml = std::fs::read_to_string(oc_repo.join(".srx/opencode-import.yaml"))
            .unwrap_or_else(|e| panic!("read opencode-import.yaml: {e}"));
        assert!(imported_yaml.contains("srx.opencode-import/v1"));
        assert!(imported_yaml.contains("25%"));
        assert!(imported_yaml.contains("reviewer"));
        assert!(
            !imported_yaml.contains("sk-1234567890abcdefghijklmnop"),
            "raw secret leaked into opencode-import.yaml"
        );
        let _ = std::fs::remove_dir_all(&oc_src);
        let _ = std::fs::remove_dir_all(&oc_repo);

        // Wave 13: persisted OpenCode settings via `srx settings set|show` and tighten-only clamp.
        let set_oc = run_srx(&[
            "settings",
            "set",
            "--agent-mode",
            "Plan",
            "--compaction-buffer",
            "30",
            "--diff-mode",
            "split",
            "--show-thinking",
            "true",
            "--keymap-mode",
            "vim",
            "--theme",
            "sharbh-light",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            set_oc.status.success(),
            "srx settings set failed: {}",
            String::from_utf8_lossy(&set_oc.stderr)
        );
        let show_oc = run_srx(&["settings", "show", "--state-dir", &state_str, "--json"]);
        assert!(show_oc.status.success());
        let show_json: Value = serde_json::from_slice(&show_oc.stdout)
            .unwrap_or_else(|e| panic!("parse settings show: {e}"));
        assert_eq!(show_json["default_agent_mode"].as_str(), Some("Plan"));
        assert_eq!(show_json["compaction_buffer_pct"].as_u64(), Some(30));
        assert_eq!(show_json["diff_mode"].as_str(), Some("split"));
        assert_eq!(show_json["show_thinking"].as_bool(), Some(true));
        assert_eq!(show_json["keymap_mode"].as_str(), Some("vim"));
        assert_eq!(show_json["theme_slug"].as_str(), Some("sharbh-light"));

        let clamped_oc = run_srx(&[
            "settings",
            "set",
            "--project-scoped",
            "--voice-safety-gate",
            "false",
            "--two-phase-revert",
            "false",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(clamped_oc.status.success());
        let clamped_json: Value = serde_json::from_slice(&clamped_oc.stdout)
            .unwrap_or_else(|e| panic!("parse clamped settings: {e}"));
        assert_eq!(clamped_json["voice_safety_gate"].as_bool(), Some(true));
        assert_eq!(clamped_json["two_phase_revert"].as_bool(), Some(true));

        // `srx pair-qr`, `srx uninstall --dry-run`, `srx upgrade` (fail-closed without manifest).
        let qr = run_srx(&["pair-qr", "--surface", "ios", "--state-dir", &state_str]);
        assert!(qr.status.success());
        let uninstall = run_srx(&["uninstall", "--dry-run", "--state-dir", &state_str]);
        assert!(uninstall.status.success());
        let upgrade = run_srx(&["upgrade"]);
        assert!(upgrade.status.success());
        assert!(
            String::from_utf8_lossy(&upgrade.stdout).contains("disabled by default"),
            "unexpected upgrade output: {}",
            String::from_utf8_lossy(&upgrade.stdout)
        );
        let bad_upgrade = run_srx(&["upgrade", "--manifest", "/nonexistent/ocpatch.bin"]);
        assert!(!bad_upgrade.status.success(), "missing manifest must fail");

        drop(_srxd);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }
}
