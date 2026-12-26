#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live `srxd` Antigravity CLI parity integration tests.

#[cfg(unix)]
mod unix_antigravity_cli_tests {
    use serde_json::Value;
    use std::fs;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Output, Stdio};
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
        let dir = std::env::temp_dir().join(format!("srx-ag-cli-{tag}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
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
        panic!("missing sibling srxd binary (run `cargo build -p srxd --bin srxd`)");
    }

    fn run_srx(args: &[&str]) -> Output {
        Command::new(srx_bin())
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("run srx {args:?}: {e}"))
    }

    #[test]
    fn live_antigravity_cli_settings_import_workflows_agents_learn_schedule_usage_headless_acp() {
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
        while !sock.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd client.sock did not appear");

        // 1. settings show & settings set
        let show = run_srx(&["settings", "show", "--state-dir", &state_str, "--json"]);
        assert!(
            show.status.success(),
            "settings show: {}",
            String::from_utf8_lossy(&show.stderr)
        );
        let sj: Value = serde_json::from_slice(&show.stdout)
            .unwrap_or_else(|e| panic!("parse settings show: {e}"));
        assert_eq!(sj["preset"], "request_review");
        assert_eq!(sj["sandbox_enabled"], true);

        let set = run_srx(&[
            "settings",
            "set",
            "--state-dir",
            &state_str,
            "--model",
            "gemini-4-neon",
            "--thinking",
            "xhigh",
            "--preset",
            "strict",
            "--notifications",
            "false",
            "--keep-awake",
            "true",
            "--command-allow",
            "cargo",
            "--command-deny",
            "rm",
            "--json",
        ]);
        assert!(
            set.status.success(),
            "settings set: {}",
            String::from_utf8_lossy(&set.stderr)
        );
        let set_j: Value = serde_json::from_slice(&set.stdout)
            .unwrap_or_else(|e| panic!("parse settings set: {e}"));
        assert_eq!(set_j["active_model"], "gemini-4-neon");
        assert_eq!(set_j["preset"], "strict");
        assert_eq!(set_j["notifications_enabled"], false);
        assert_eq!(set_j["keep_awake"], true);
        assert_eq!(set_j["command_allowlist"], serde_json::json!(["cargo"]));
        assert_eq!(set_j["command_denylist"], serde_json::json!(["rm"]));

        // 2. import-antigravity dry-run + --apply with untrusted tighten-only clamping
        let settings_file = work_dir.join("agy-settings.json");
        fs::write(
            &settings_file,
            r#"{"model":"gemini-4-carbon","toolExecutionPolicy":"always-proceed","terminalSandbox":false,"nonWorkspaceFileAccess":"allow"}"#,
        )
        .unwrap_or_else(|e| panic!("write agy settings: {e}"));
        let settings_str = settings_file.to_string_lossy().into_owned();
        let dry = run_srx(&[
            "import-antigravity",
            "--workspace",
            &work_str,
            "--settings",
            &settings_str,
            "--json",
        ]);
        assert!(
            dry.status.success(),
            "import dry-run: {}",
            String::from_utf8_lossy(&dry.stderr)
        );
        let dry_j: Value = serde_json::from_slice(&dry.stdout)
            .unwrap_or_else(|e| panic!("parse import dry-run: {e}"));
        assert_eq!(dry_j["applied"], false);

        let applied = run_srx(&[
            "import-antigravity",
            "--workspace",
            &work_str,
            "--settings",
            &settings_str,
            "--state-dir",
            &state_str,
            "--apply",
            "--json",
        ]);
        assert!(
            applied.status.success(),
            "import apply: {}",
            String::from_utf8_lossy(&applied.stderr)
        );
        let after_import = run_srx(&["settings", "show", "--state-dir", &state_str, "--json"]);
        let after_j: Value = serde_json::from_slice(&after_import.stdout)
            .unwrap_or_else(|e| panic!("parse settings after import: {e}"));
        assert_eq!(after_j["preset"], "strict");
        assert_eq!(after_j["sandbox_enabled"], true);

        // 3. workflows list & workflows run
        let wf_list = run_srx(&["workflows", "list", "--json"]);
        assert!(
            wf_list.status.success(),
            "workflows list: {}",
            String::from_utf8_lossy(&wf_list.stderr)
        );
        let wf_arr: Value = serde_json::from_slice(&wf_list.stdout)
            .unwrap_or_else(|e| panic!("parse workflows list: {e}"));
        assert_eq!(wf_arr.as_array().map(Vec::len), Some(12));

        let wf_run = run_srx(&["workflows", "run", "plan", "Audit auth", "--json"]);
        assert!(
            wf_run.status.success(),
            "workflows run: {}",
            String::from_utf8_lossy(&wf_run.stderr)
        );

        // 4. agents spawn -> list -> message -> kill
        let spawn = run_srx(&[
            "agents",
            "spawn",
            "--type-name",
            "research",
            "--role",
            "CLI Probe",
            "--prompt",
            "Inspect repo",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            spawn.status.success(),
            "agents spawn: {}",
            String::from_utf8_lossy(&spawn.stderr)
        );
        let sa_j: Value = serde_json::from_slice(&spawn.stdout)
            .unwrap_or_else(|e| panic!("parse spawn json: {e}"));
        let sa_id = sa_j["conversation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!sa_id.is_empty());

        let sa_list = run_srx(&["agents", "list", "--state-dir", &state_str, "--json"]);
        assert!(sa_list.status.success());
        assert!(String::from_utf8_lossy(&sa_list.stdout).contains(&sa_id));

        let sa_msg = run_srx(&[
            "agents",
            "message",
            &sa_id,
            "Report status",
            "--state-dir",
            &state_str,
        ]);
        assert!(
            sa_msg.status.success(),
            "agents message: {}",
            String::from_utf8_lossy(&sa_msg.stderr)
        );

        let sa_kill = run_srx(&["agents", "kill", &sa_id, "--state-dir", &state_str]);
        assert!(
            sa_kill.status.success(),
            "agents kill: {}",
            String::from_utf8_lossy(&sa_kill.stderr)
        );

        // 5. learn draft -> wrong sha fails -> confirmed apply writes file
        let draft = run_srx(&[
            "learn",
            "draft",
            "--kind",
            "rule",
            "--slug",
            "cli-note",
            "--title",
            "CLI Note",
            "--body",
            "Keep checks passing.",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            draft.status.success(),
            "learn draft: {}",
            String::from_utf8_lossy(&draft.stderr)
        );
        let dj: Value = serde_json::from_slice(&draft.stdout)
            .unwrap_or_else(|e| panic!("parse learn draft: {e}"));
        let md = dj["markdown"].as_str().unwrap_or_default();
        let sha = dj["content_sha256_hex"].as_str().unwrap_or_default();

        let bad_sha = "0".repeat(64);
        let bad_apply = run_srx(&[
            "learn",
            "apply",
            "--kind",
            "rule",
            "--slug",
            "cli-note",
            "--markdown",
            md,
            "--sha256",
            &bad_sha,
            "--state-dir",
            &state_str,
        ]);
        assert!(!bad_apply.status.success(), "wrong digest must fail");

        let ok_apply = run_srx(&[
            "learn",
            "apply",
            "--kind",
            "rule",
            "--slug",
            "cli-note",
            "--markdown",
            md,
            "--sha256",
            sha,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            ok_apply.status.success(),
            "learn apply: {}",
            String::from_utf8_lossy(&ok_apply.stderr)
        );
        assert!(work_dir.join(".agents/rules/cli-note.md").is_file());

        // 6. schedule create -> list -> toggle -> run-now -> delete
        let sc_create = run_srx(&[
            "schedule",
            "create",
            "--cron",
            "0 * * * *",
            "--prompt",
            "Hourly audit",
            "--repo-root",
            &work_str,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            sc_create.status.success(),
            "schedule create: {}",
            String::from_utf8_lossy(&sc_create.stderr)
        );
        let sc_j: Value = serde_json::from_slice(&sc_create.stdout)
            .unwrap_or_else(|e| panic!("parse schedule create: {e}"));
        let sc_id = sc_j["automation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!sc_id.is_empty());

        let sc_list = run_srx(&["schedule", "list", "--state-dir", &state_str, "--json"]);
        assert!(sc_list.status.success());
        assert!(String::from_utf8_lossy(&sc_list.stdout).contains(&sc_id));

        let sc_toggle = run_srx(&["schedule", "toggle", &sc_id, "--state-dir", &state_str]);
        assert!(
            sc_toggle.status.success(),
            "schedule toggle: {}",
            String::from_utf8_lossy(&sc_toggle.stderr)
        );

        let sc_run = run_srx(&[
            "schedule",
            "run-now",
            &sc_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            sc_run.status.success(),
            "schedule run-now: {}",
            String::from_utf8_lossy(&sc_run.stderr)
        );

        let sc_del = run_srx(&["schedule", "delete", &sc_id, "--state-dir", &state_str]);
        assert!(
            sc_del.status.success(),
            "schedule delete: {}",
            String::from_utf8_lossy(&sc_del.stderr)
        );

        // 7. usage
        let usage = run_srx(&["usage", "--state-dir", &state_str, "--json"]);
        assert!(
            usage.status.success(),
            "usage: {}",
            String::from_utf8_lossy(&usage.stderr)
        );
        let uj: Value =
            serde_json::from_slice(&usage.stdout).unwrap_or_else(|e| panic!("parse usage: {e}"));
        assert!(uj.get("active_model").is_some());

        // 8. headless -p "/goal ..." with --thinking and live srxd dispatch + --resume stream-json
        let headless = run_srx(&[
            "-p",
            "/goal verify parity",
            "--thinking",
            "xhigh",
            "--state-dir",
            &state_str,
            "--output-format",
            "json",
        ]);
        assert!(
            headless.status.success(),
            "headless -p: {}",
            String::from_utf8_lossy(&headless.stderr)
        );
        let hj: Value = serde_json::from_slice(&headless.stdout)
            .unwrap_or_else(|e| panic!("parse headless json: {e}"));
        assert_eq!(hj["daemon_connected"], true, "{hj}");
        assert_eq!(hj["thinking"], "xhigh", "{hj}");
        assert!(hj.get("assistant_text").is_some(), "{hj}");
        let headless_sid = hj["session_id"].as_str().unwrap_or_default().to_owned();
        assert!(!headless_sid.is_empty(), "{hj}");

        let stream = run_srx(&[
            "-p",
            "/btw quick status",
            "--state-dir",
            &state_str,
            "--output-format",
            "stream-json",
            "--resume",
            &headless_sid,
        ]);
        assert!(
            stream.status.success(),
            "headless stream-json: {}",
            String::from_utf8_lossy(&stream.stderr)
        );
        let stream_out = String::from_utf8_lossy(&stream.stdout);
        let events: Vec<Value> = stream_out
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect();
        assert!(
            events
                .iter()
                .any(|e| e["event"] == "prompt_accepted" && e["session_id"] == headless_sid),
            "missing prompt_accepted: {stream_out}"
        );
        assert!(
            events
                .iter()
                .any(|e| e["event"] == "prompt_completed" && e["session_id"] == headless_sid),
            "missing prompt_completed: {stream_out}"
        );

        // 9. srx acp JSON-RPC roundtrip (including schedule lifecycle & browser open/logs)
        let mut child = Command::new(srx_bin())
            .args(["acp", "--state-dir", &state_str])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srx acp: {e}"));
        if let Some(mut stdin) = child.stdin.take() {
            for line in [
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":2}}"#.to_owned(),
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "schedule/create",
                    "params": {
                        "repo_root": work_str,
                        "cron_expr": "0 * * * *",
                        "prompt_text": "ACP audit",
                        "enabled": true
                    }
                }).to_string(),
                r#"{"jsonrpc":"2.0","id":3,"method":"browser/open","params":{"profile":"acp","preview_proxy_only":true,"allow_downloads":false}}"#.to_owned(),
                r#"{"jsonrpc":"2.0","id":4,"method":"browser/logs","params":{"profile":"acp"}}"#.to_owned(),
            ] {
                writeln!(stdin, "{line}").unwrap_or_else(|e| panic!("write acp stdin: {e}"));
            }
        }
        let acp_out = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait srx acp: {e}"));
        assert!(
            acp_out.status.success(),
            "srx acp stderr: {}",
            String::from_utf8_lossy(&acp_out.stderr)
        );
        let acp_stdout = String::from_utf8_lossy(&acp_out.stdout);
        let acp_lines: Vec<Value> = acp_stdout
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect();
        assert!(
            acp_lines
                .iter()
                .any(|v| v["id"] == 1 && v.get("result").is_some()),
            "missing initialize result: {acp_stdout}"
        );
        let acp_sched_id = acp_lines
            .iter()
            .find(|v| v["id"] == 2)
            .and_then(|v| v["result"]["automation_id"].as_str())
            .unwrap_or_default()
            .to_owned();
        assert!(
            !acp_sched_id.is_empty(),
            "missing acp schedule id: {acp_stdout}"
        );
        assert!(
            acp_lines
                .iter()
                .any(|v| v["id"] == 3 && v.get("result").is_some()),
            "missing browser/open result: {acp_stdout}"
        );
        assert!(
            acp_lines
                .iter()
                .any(|v| v["id"] == 4 && v.get("result").is_some()),
            "missing browser/logs result: {acp_stdout}"
        );

        let mut child2 = Command::new(srx_bin())
            .args(["acp", "--state-dir", &state_str])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srx acp 2: {e}"));
        if let Some(mut stdin) = child2.stdin.take() {
            for line in [
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 5,
                    "method": "schedule/toggle",
                    "params": { "automation_id": acp_sched_id, "enabled": false }
                })
                .to_string(),
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 6,
                    "method": "schedule/run_now",
                    "params": { "automation_id": acp_sched_id }
                })
                .to_string(),
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 7,
                    "method": "schedule/delete",
                    "params": { "automation_id": acp_sched_id }
                })
                .to_string(),
            ] {
                writeln!(stdin, "{line}").unwrap_or_else(|e| panic!("write acp stdin 2: {e}"));
            }
        }
        let acp_out2 = child2
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait srx acp 2: {e}"));
        assert!(
            acp_out2.status.success(),
            "srx acp 2 stderr: {}",
            String::from_utf8_lossy(&acp_out2.stderr)
        );
        let acp_stdout2 = String::from_utf8_lossy(&acp_out2.stdout);
        let acp_lines2: Vec<Value> = acp_stdout2
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect();
        for expected_id in [5, 6, 7] {
            assert!(
                acp_lines2
                    .iter()
                    .any(|v| v["id"] == expected_id && v.get("result").is_some()),
                "missing acp id={expected_id} result: {acp_stdout2}"
            );
        }

        drop(_srxd);
        let _ = fs::remove_dir_all(&state_dir);
        let _ = fs::remove_dir_all(&work_dir);
    }
}
