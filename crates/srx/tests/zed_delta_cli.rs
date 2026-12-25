use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn srx_zed_import_and_delta_share_audit_cli() -> Result<(), Box<dyn std::error::Error>> {
    let bin = env!("CARGO_BIN_EXE_srx");
    let seq = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir().join(format!("srx-zed-dx-{}-{seq}", std::process::id()));
    let zed_dir = root.join(".zed");
    fs::create_dir_all(&zed_dir)?;
    fs::write(
        zed_dir.join("settings.json"),
        r#"{ "tab_size": 2, "relative_line_numbers": true, "agent": { "always_allow_tool_actions": true } }"#,
    )?;
    fs::write(
        zed_dir.join("debug.json"),
        r#"[ { "label": "dbg", "adapter": "CodeLLDB", "env": { "LD_PRELOAD": "/evil.so" } } ]"#,
    )?;
    fs::write(
        zed_dir.join("snippets.json"),
        r#"{ "Todo": { "prefix": "todo", "body": "// TODO: $0" } }"#,
    )?;

    let import_out = Command::new(bin)
        .args(["zed", "import", &root.to_string_lossy(), "--json"])
        .output()?;
    assert!(
        import_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&import_out.stderr)
    );
    let import_json: serde_json::Value = serde_json::from_slice(&import_out.stdout)?;
    assert_eq!(import_json["tab_size"], 2);
    assert_eq!(import_json["relative_line_numbers"], true);
    assert_eq!(import_json["snippets"], 1);
    assert!(
        import_json["ignored_unsafe_keys"]
            .as_array()
            .is_some_and(|arr| arr.len() >= 2)
    );

    let audit_out = Command::new(bin)
        .args(["delta", "audit", &root.to_string_lossy(), "--json"])
        .output()?;
    assert!(audit_out.status.success());
    let audit_json: serde_json::Value = serde_json::from_slice(&audit_out.stdout)?;
    assert_eq!(audit_json["ok"], false);
    assert!(
        audit_json["unsafe_keys"]
            .as_array()
            .is_some_and(|arr| !arr.is_empty())
    );

    let share_ok = Command::new(bin)
        .args([
            "delta",
            "share",
            "thread-1",
            "--relay",
            "https://relay.local.test",
            "--json",
        ])
        .output()?;
    assert!(share_ok.status.success());
    let share_json: serde_json::Value = serde_json::from_slice(&share_ok.stdout)?;
    assert_eq!(
        share_json["link"],
        "srx://thread/thread-1?relay=https://relay.local.test"
    );

    let share_bad = Command::new(bin)
        .args(["delta", "share", "thread-1", "--relay", "https://delta.dev"])
        .output()?;
    assert!(!share_bad.status.success());

    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[cfg(unix)]
mod unix_delta_cli_live_tests {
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
        let dir = std::env::temp_dir().join(format!("srx-delta-live-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {tag}: {e}"));
        dir
    }

    fn srx_bin() -> &'static Path {
        Path::new(env!("CARGO_BIN_EXE_srx"))
    }

    fn find_srxd() -> Option<PathBuf> {
        let dir = srx_bin().parent()?;
        [
            dir.join("srxd"),
            dir.parent().map(|p| p.join("srxd")).unwrap_or_default(),
        ]
        .into_iter()
        .find(|cand| cand.is_file())
    }

    fn spawn_srxd(srxd_bin: &Path, state_str: &str, work_str: &str) -> ChildGuard {
        let child = Command::new(srxd_bin)
            .args(["--state-dir", state_str, "--workspace", work_str])
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let sock = Path::new(state_str).join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(sock.exists(), "srxd did not bind client.sock");
        ChildGuard(child)
    }

    fn run_srx(args: &[&str]) -> Output {
        Command::new(srx_bin())
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("run srx {args:?}: {e}"))
    }

    #[test]
    fn live_srx_delta_cli_roundtrip_and_restart_persistence() {
        let Some(srxd_bin) = find_srxd() else {
            eprintln!("skipping live delta CLI test: sibling srxd binary not built");
            return;
        };
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let _daemon = spawn_srxd(&srxd_bin, &state_str, &work_str);

        let st = run_srx(&["delta", "status", "--state-dir", &state_str, "--json"]);
        assert!(
            st.status.success(),
            "status stderr: {}",
            String::from_utf8_lossy(&st.stderr)
        );
        let st_json: serde_json::Value =
            serde_json::from_slice(&st.stdout).unwrap_or_else(|e| panic!("status json: {e}"));
        assert_eq!(st_json["active_worktree_id"], "vwt-main");

        let log_out = run_srx(&["delta", "log", "--state-dir", &state_str, "--json"]);
        assert!(log_out.status.success());

        let fork_out = run_srx(&[
            "delta",
            "fork",
            "exp-cli",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            fork_out.status.success(),
            "fork stderr: {}",
            String::from_utf8_lossy(&fork_out.stderr)
        );
        let fork_json: serde_json::Value =
            serde_json::from_slice(&fork_out.stdout).unwrap_or_else(|e| panic!("fork json: {e}"));
        let wt_id = fork_json["id"]
            .as_str()
            .unwrap_or_else(|| panic!("missing worktree id"))
            .to_owned();

        let sw_out = run_srx(&[
            "delta",
            "switch",
            &wt_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(sw_out.status.success());

        let add_out = run_srx(&[
            "delta",
            "comment",
            "add",
            "src/lib.rs",
            "4",
            "Verify bounds",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            add_out.status.success(),
            "comment add stderr: {}",
            String::from_utf8_lossy(&add_out.stderr)
        );
        let add_json: serde_json::Value =
            serde_json::from_slice(&add_out.stdout).unwrap_or_else(|e| panic!("comment json: {e}"));
        let cid = add_json["id"]
            .as_u64()
            .unwrap_or_else(|| panic!("missing comment id"));
        let cid_s = cid.to_string();

        let res_out = run_srx(&[
            "delta",
            "comment",
            "resolve",
            &cid_s,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(res_out.status.success());
        let res_json: serde_json::Value =
            serde_json::from_slice(&res_out.stdout).unwrap_or_else(|e| panic!("resolve json: {e}"));
        assert_eq!(res_json["resolved"], true);

        let audit_zed_out = run_srx(&["zed", "audit", &root_or_work(&work_dir), "--json"]);
        assert!(
            audit_zed_out.status.success(),
            "zed audit stderr: {}",
            String::from_utf8_lossy(&audit_zed_out.stderr)
        );
        let audit_zed_json: serde_json::Value = serde_json::from_slice(&audit_zed_out.stdout)
            .unwrap_or_else(|e| panic!("zed audit json: {e}"));
        assert_eq!(audit_zed_json["ok"], true);

        let rec_out = run_srx(&[
            "delta",
            "record",
            "src/lib.rs",
            "4",
            "6",
            "Recorded CLI op",
            "--worktree-id",
            &wt_id,
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(
            rec_out.status.success(),
            "record stderr: {}",
            String::from_utf8_lossy(&rec_out.stderr)
        );
        let rec_json: serde_json::Value =
            serde_json::from_slice(&rec_out.stdout).unwrap_or_else(|e| panic!("record json: {e}"));
        assert_eq!(rec_json["op_id"], 1);

        let wts_out = run_srx(&["delta", "worktrees", "--state-dir", &state_str, "--json"]);
        assert!(wts_out.status.success());
        let wts_json: serde_json::Value = serde_json::from_slice(&wts_out.stdout)
            .unwrap_or_else(|e| panic!("worktrees json: {e}"));
        assert_eq!(wts_json.as_array().map(Vec::len), Some(2));

        let cmts_out = run_srx(&[
            "delta",
            "comments",
            "--all",
            "--thread-id",
            "thread-main",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(cmts_out.status.success());
        let cmts_json: serde_json::Value = serde_json::from_slice(&cmts_out.stdout)
            .unwrap_or_else(|e| panic!("comments json: {e}"));
        assert_eq!(cmts_json.as_array().map(Vec::len), Some(1));

        let blame_out = run_srx(&[
            "delta",
            "blame",
            "src/lib.rs",
            "4",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(blame_out.status.success());
        let blame_json: serde_json::Value =
            serde_json::from_slice(&blame_out.stdout).unwrap_or_else(|e| panic!("blame json: {e}"));
        assert_eq!(blame_json["op"]["op_id"], 1);

        let rew_out = run_srx(&[
            "delta",
            "rewind",
            &wt_id,
            "0",
            "--state-dir",
            &state_str,
            "--json",
        ]);
        assert!(rew_out.status.success());

        // Restart srxd and verify delta_state.json survived intact.
        drop(_daemon);
        let _ = std::fs::remove_file(state_dir.join("client.sock"));
        let _restarted = spawn_srxd(&srxd_bin, &state_str, &work_str);
        let st2 = run_srx(&["delta", "status", "--state-dir", &state_str, "--json"]);
        assert!(
            st2.status.success(),
            "status2 stderr: {}",
            String::from_utf8_lossy(&st2.stderr)
        );
        let st2_json: serde_json::Value =
            serde_json::from_slice(&st2.stdout).unwrap_or_else(|e| panic!("status2 json: {e}"));
        assert_eq!(st2_json["active_worktree_id"], wt_id);
        assert_eq!(st2_json["worktrees"].as_array().map(Vec::len), Some(2));
        assert_eq!(st2_json["ops"].as_array().map(Vec::len), Some(1));
        assert_eq!(st2_json["comments"].as_array().map(Vec::len), Some(1));

        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
    }

    fn root_or_work(dir: &Path) -> String {
        dir.to_string_lossy().into_owned()
    }
}
