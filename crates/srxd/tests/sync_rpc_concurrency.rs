#[cfg(unix)]
mod unix_tests {
    use sha2::{Digest, Sha256};
    use srx_proto::rpc_kind::CMD_LLM_RESET_QUARANTINE;
    use srx_proto::{
        CMD_MCP_PROBE, CMD_PING, CMD_SHUTDOWN, CMD_WORKTREE_CREATE, LocalRpcClient, McpProbeReq,
        ScheduleCreateReq, SocketPlane, WorktreeCreateReq,
    };
    use srxd::server::{SHUTDOWN_DRAIN_BUDGET, run_schedule_tick, serve_daemon};
    use srxd::{DaemonConfig, DaemonRuntime, DaemonStatus};
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc;
    use std::sync::{Arc, Barrier};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::sync::Notify;

    /// The short-hang MCP server exits after this long, so the probe returns on EOF.
    const SHORT_HANG_SECS: u64 = 3;
    /// The long-hang MCP server outlives every test bound.
    const LONG_HANG_SECS: u64 = 100_000;
    /// A concurrent ping must answer well before the short-hang probe returns.
    const PING_BOUND: Duration = Duration::from_millis(1_500);
    /// Upper bound for daemon start-up and for the MCP child to write its pid file.
    const READY_BOUND: Duration = Duration::from_secs(10);
    /// Extra time over the runtime shutdown budget before the exit check fails.
    const EXIT_MARGIN: Duration = Duration::from_secs(5);
    const SERVER_ID: &str = "hang";

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        // Keep the path short: macOS caps Unix socket paths near 104 bytes.
        let dir = std::env::temp_dir().join(format!("srxd-sr-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    /// Pins an MCP server that writes its pid to `<script>.pid`, then never answers.
    fn pin_hanging_mcp_server(state_dir: &Path, hang_secs: u64) -> PathBuf {
        let bin = state_dir.join("hang-mcp-server");
        let script = format!("#!/bin/sh\necho $$ > \"$0.pid\"\nexec sleep {hang_secs}\n");
        std::fs::write(&bin, script.as_bytes()).unwrap_or_else(|e| panic!("write script: {e}"));
        let mut perms = std::fs::metadata(&bin)
            .unwrap_or_else(|e| panic!("stat script: {e}"))
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&bin, perms).unwrap_or_else(|e| panic!("chmod script: {e}"));
        let sha_hex: String = Sha256::digest(script.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let cfg = serde_json::json!([{
            "server_id": SERVER_ID,
            "binary_path": bin.to_string_lossy(),
            "args": [],
            "env_allowlist": [],
            "expected_sha256_hex": sha_hex
        }]);
        std::fs::write(
            state_dir.join("mcp-servers.json"),
            serde_json::to_vec(&cfg).unwrap_or_default(),
        )
        .unwrap_or_else(|e| panic!("write mcp config: {e}"));
        state_dir.join("hang-mcp-server.pid")
    }

    /// Waits until the MCP child has started, so the probe handler has reached its MCP session.
    fn wait_for_pid(pid_file: &Path) -> u32 {
        let deadline = Instant::now() + READY_BOUND;
        while Instant::now() < deadline {
            if let Some(pid) = std::fs::read_to_string(pid_file)
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
            {
                return pid;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("MCP child never wrote {}", pid_file.display());
    }

    fn spawn_probe(client_sock: PathBuf) -> (std::thread::JoinHandle<()>, mpsc::Receiver<()>) {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let mut prober = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect prober: {e}"));
            let body = serde_json::to_vec(&McpProbeReq {
                server_id: Some(SERVER_ID.to_owned()),
            })
            .unwrap_or_default();
            let _ = prober.call_raw(CMD_MCP_PROBE, body);
            let _ = tx.send(());
        });
        (handle, rx)
    }

    fn admin_shutdown(admin_sock: &Path) {
        let mut admin = LocalRpcClient::connect(admin_sock, SocketPlane::Admin)
            .unwrap_or_else(|e| panic!("connect admin: {e}"));
        let _ = admin
            .call_raw(CMD_SHUTDOWN, Vec::new())
            .unwrap_or_else(|e| panic!("shutdown: {e}"));
    }

    async fn start_in_process(state_dir: &Path, work_dir: &Path) -> Arc<DaemonRuntime> {
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.to_path_buf(),
                work_dir.to_path_buf(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::new(Notify::new())));
        for _ in 0..200 {
            if rt.client_sock.exists() && rt.admin_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        rt
    }

    #[tokio::test]
    async fn slow_sync_rpc_does_not_block_concurrent_ping() {
        // Given: a daemon with a probe blocked on an MCP server that never answers.
        let state_dir = temp_dir("state");
        let work_dir = temp_dir("work");
        let pid_file = pin_hanging_mcp_server(&state_dir, SHORT_HANG_SECS);
        let rt = start_in_process(&state_dir, &work_dir).await;
        let client_sock = rt.client_sock.clone();
        let admin_sock = rt.admin_sock.clone();

        let (outcome, probe_pending) = tokio::task::spawn_blocking(move || {
            let mut pinger = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .unwrap_or_else(|e| panic!("connect pinger: {e}"));
            let (probe_thread, probe_done) = spawn_probe(client_sock.clone());
            let _ = wait_for_pid(&pid_file);

            // When: a second client sends a cheap ping during the hung probe.
            let (tx, rx) = mpsc::channel();
            let ping_thread = std::thread::spawn(move || {
                let bytes = pinger
                    .call_raw(CMD_PING, Vec::new())
                    .unwrap_or_else(|e| panic!("ping: {e}"));
                let status: DaemonStatus =
                    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("ping json: {e}"));
                let _ = tx.send(status.proto_major);
            });
            let outcome = rx.recv_timeout(PING_BOUND);
            let probe_pending = probe_done.try_recv().is_err();

            ping_thread
                .join()
                .unwrap_or_else(|_| panic!("ping thread panicked"));
            probe_thread
                .join()
                .unwrap_or_else(|_| panic!("probe thread panicked"));
            admin_shutdown(&admin_sock);
            (outcome, probe_pending)
        })
        .await
        .unwrap_or_else(|e| panic!("blocking join: {e}"));
        drop(rt);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);

        // Then: the ping answers inside the bound while the probe is still pending.
        let proto_major = outcome.unwrap_or_else(|_| {
            panic!("CMD_PING stalled behind a blocked CMD_MCP_PROBE for over {PING_BOUND:?}")
        });
        assert_eq!(proto_major, 1);
        assert!(probe_pending, "probe finished before the ping answered");
    }

    #[tokio::test]
    async fn slow_schedule_tick_does_not_block_new_connections() {
        // Given: a due one-shot schedule and another connection that holds the kernel DB write lock.
        let state_dir = temp_dir("tk");
        let work_dir = temp_dir("tw");
        let rt = start_in_process(&state_dir, &work_dir).await;
        let created = rt
            .handle_schedule_create(&ScheduleCreateReq {
                repo_root: String::new(),
                cron_expr: None,
                one_shot_delay_secs: Some(1),
                prompt_text: "tick".to_owned(),
                autonomy_mode: None,
                egress_tier: None,
                enabled: true,
            })
            .unwrap_or_else(|e| panic!("schedule create: {e}"));
        let due_ns = created.created_ns.saturating_add(2_000_000_000);
        let lock_conn = rusqlite::Connection::open(state_dir.join("srx-kernel.db"))
            .unwrap_or_else(|e| panic!("open kernel db: {e}"));
        lock_conn
            .execute_batch("BEGIN IMMEDIATE;")
            .unwrap_or_else(|e| panic!("take write lock: {e}"));
        let tick = tokio::spawn({
            let rt = Arc::clone(&rt);
            async move { run_schedule_tick(&rt, due_ns).await }
        });

        // When: a new client connects and sends a request that the runtime thread answers.
        let client_sock = rt.client_sock.clone();
        let probe = tokio::task::spawn_blocking(move || {
            let (tx, rx) = mpsc::channel();
            let probe_thread = std::thread::spawn(move || {
                let answered = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                    .map(|mut c| c.call_raw(CMD_LLM_RESET_QUARANTINE, Vec::new()))
                    .is_ok();
                let _ = tx.send(answered);
            });
            let outcome = rx.recv_timeout(PING_BOUND);
            (probe_thread, outcome)
        })
        .await
        .unwrap_or_else(|e| panic!("blocking join: {e}"));
        let tick_pending = !tick.is_finished();
        lock_conn
            .execute_batch("COMMIT;")
            .unwrap_or_else(|e| panic!("release write lock: {e}"));
        drop(lock_conn);
        let fired = tick.await.unwrap_or_else(|e| panic!("tick join: {e}"));
        let (probe_thread, outcome) = probe;
        let admin_sock = rt.admin_sock.clone();
        tokio::task::spawn_blocking(move || {
            let _ = probe_thread.join();
            admin_shutdown(&admin_sock);
        })
        .await
        .unwrap_or_else(|e| panic!("shutdown join: {e}"));
        drop(rt);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);

        // Then: the client is answered while the tick waits, and the tick fires after the lock goes.
        assert_eq!(
            outcome,
            Ok(true),
            "new connection stalled behind a slow schedule tick for over {PING_BOUND:?}"
        );
        assert!(tick_pending, "tick finished before the client was answered");
        assert_eq!(fired.unwrap_or_else(|e| panic!("tick: {e}")), 1);
    }

    /// Kills the daemon and its hung child process even when an assertion fails.
    struct ProcessCleanup {
        daemon: Child,
        hung_pid: Option<u32>,
    }

    impl Drop for ProcessCleanup {
        fn drop(&mut self) {
            let _ = self.daemon.kill();
            let _ = self.daemon.wait();
            if let Some(pid) = self.hung_pid {
                let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            }
        }
    }

    fn srxd_cmd(state_dir: &Path, work_dir: &Path) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_srxd"));
        cmd.arg("--state-dir")
            .arg(state_dir)
            .arg("--workspace")
            .arg(work_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd
    }

    #[test]
    fn shutdown_does_not_wait_for_hung_handler() {
        // Given: a daemon process with a probe blocked on an MCP server that never exits.
        let state_dir = temp_dir("sd");
        let work_dir = temp_dir("wd");
        let pid_file = pin_hanging_mcp_server(&state_dir, LONG_HANG_SECS);
        let daemon = srxd_cmd(&state_dir, &work_dir)
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let mut cleanup = ProcessCleanup {
            daemon,
            hung_pid: None,
        };
        let client_sock = state_dir.join("client.sock");
        let admin_sock = state_dir.join("admin.sock");
        wait_for_sockets(&client_sock, &admin_sock);
        let (probe_thread, _probe_done) = spawn_probe(client_sock);
        cleanup.hung_pid = Some(wait_for_pid(&pid_file));

        // When: an admin client requests shutdown.
        admin_shutdown(&admin_sock);
        let exited = wait_for_exit(&mut cleanup.daemon);
        let restart_ok = exited
            && srxd_cmd(&state_dir, &work_dir)
                .arg("--once-ready-print")
                .status()
                .is_ok_and(|s| s.success());
        drop(cleanup);
        let _ = probe_thread.join();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);

        // Then: the process exits inside the budget and a new daemon takes the lock.
        assert!(
            exited,
            "srxd still alive {:?} after CMD_SHUTDOWN",
            SHUTDOWN_DRAIN_BUDGET + EXIT_MARGIN
        );
        assert!(restart_ok, "new srxd failed to open the same state dir");
    }

    /// Polls the daemon until it exits or the shutdown budget plus margin runs out.
    fn wait_for_exit(daemon: &mut Child) -> bool {
        let exit_deadline = Instant::now() + SHUTDOWN_DRAIN_BUDGET + EXIT_MARGIN;
        while Instant::now() < exit_deadline {
            if matches!(daemon.try_wait(), Ok(Some(_))) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn wait_for_sockets(client_sock: &Path, admin_sock: &Path) {
        let ready_deadline = Instant::now() + READY_BOUND;
        while !(client_sock.exists() && admin_sock.exists()) && Instant::now() < ready_deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Puts a fake `git` first on PATH that writes its pid, then never exits.
    fn hanging_git_path(dir: &Path) -> (String, PathBuf) {
        let bin_dir = dir.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap_or_else(|e| panic!("mkdir bin: {e}"));
        let pid_file = dir.join("git.pid");
        let script = format!(
            "#!/bin/sh\necho $$ > '{}'\nexec sleep {LONG_HANG_SECS}\n",
            pid_file.display()
        );
        let git = bin_dir.join("git");
        std::fs::write(&git, script.as_bytes()).unwrap_or_else(|e| panic!("write git: {e}"));
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod git: {e}"));
        let inherited = std::env::var("PATH").unwrap_or_default();
        (format!("{}:{inherited}", bin_dir.display()), pid_file)
    }

    /// Sends one request on its own thread and reports on `rx` when the call returns.
    fn spawn_call(
        sock: PathBuf,
        plane: SocketPlane,
        kind: u16,
        body: Vec<u8>,
    ) -> (std::thread::JoinHandle<()>, mpsc::Receiver<bool>) {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let ok = LocalRpcClient::connect(&sock, plane)
                .and_then(|mut c| c.call_raw(kind, body))
                .is_ok();
            let _ = tx.send(ok);
        });
        (handle, rx)
    }

    #[test]
    fn ping_and_shutdown_do_not_wait_for_hung_serial_handler() {
        // Given: a daemon whose serial lane runs CMD_WORKTREE_CREATE inside a `git` that never exits.
        let state_dir = temp_dir("ss");
        let work_dir = temp_dir("sw");
        std::fs::create_dir_all(work_dir.join(".git"))
            .unwrap_or_else(|e| panic!("mkdir .git: {e}"));
        let (path_env, pid_file) = hanging_git_path(&state_dir);
        let daemon = srxd_cmd(&state_dir, &work_dir)
            .env("PATH", path_env)
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srxd: {e}"));
        let mut cleanup = ProcessCleanup {
            daemon,
            hung_pid: None,
        };
        let client_sock = state_dir.join("client.sock");
        let admin_sock = state_dir.join("admin.sock");
        wait_for_sockets(&client_sock, &admin_sock);
        let body = serde_json::to_vec(&WorktreeCreateReq {
            slug: "hang".to_owned(),
            branch: None,
            base_ref: None,
            cow_seed: false,
        })
        .unwrap_or_default();
        let (create_thread, _create_done) = spawn_call(
            client_sock.clone(),
            SocketPlane::Client,
            CMD_WORKTREE_CREATE,
            body,
        );
        cleanup.hung_pid = Some(wait_for_pid(&pid_file));

        // When: a client pings, then an admin client requests shutdown.
        let (ping_thread, ping_done) =
            spawn_call(client_sock, SocketPlane::Client, CMD_PING, Vec::new());
        let ping_ok = ping_done.recv_timeout(PING_BOUND).unwrap_or(false);
        let (shutdown_thread, shutdown_done) =
            spawn_call(admin_sock, SocketPlane::Admin, CMD_SHUTDOWN, Vec::new());
        let shutdown_ok = shutdown_done.recv_timeout(PING_BOUND).unwrap_or(false);
        let exited = wait_for_exit(&mut cleanup.daemon);
        drop(cleanup);
        for t in [create_thread, ping_thread, shutdown_thread] {
            let _ = t.join();
        }
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);

        // Then: both answer inside the bound and the daemon exits inside the shutdown budget.
        assert!(ping_ok, "CMD_PING stalled behind a hung serial handler");
        assert!(
            shutdown_ok,
            "CMD_SHUTDOWN stalled behind a hung serial handler"
        );
        assert!(exited, "srxd still alive after CMD_SHUTDOWN");
    }

    #[tokio::test]
    async fn concurrent_same_slug_worktree_creates_keep_winner_directory() {
        // Given: a non-Git workspace and pairs of clients that race on one slug each.
        const PAIRS: usize = 16;
        let state_dir = temp_dir("wts");
        let work_dir = temp_dir("wtw");
        let rt = start_in_process(&state_dir, &work_dir).await;
        let client_sock = rt.client_sock.clone();
        let admin_sock = rt.admin_sock.clone();

        // When: both clients of each pair send CMD_WORKTREE_CREATE at the same moment.
        let wins = tokio::task::spawn_blocking(move || {
            let barrier = Arc::new(Barrier::new(PAIRS * 2));
            let threads: Vec<_> = (0..PAIRS * 2)
                .map(|i| {
                    let sock = client_sock.clone();
                    let barrier = Arc::clone(&barrier);
                    std::thread::spawn(move || {
                        let mut client = LocalRpcClient::connect(&sock, SocketPlane::Client)
                            .unwrap_or_else(|e| panic!("connect: {e}"));
                        let body = serde_json::to_vec(&WorktreeCreateReq {
                            slug: format!("race-{}", i / 2),
                            branch: None,
                            base_ref: None,
                            cow_seed: false,
                        })
                        .unwrap_or_default();
                        barrier.wait();
                        client.call_raw(CMD_WORKTREE_CREATE, body).is_ok()
                    })
                })
                .collect();
            let wins: Vec<bool> = threads
                .into_iter()
                .map(|t| {
                    t.join()
                        .unwrap_or_else(|_| panic!("create thread panicked"))
                })
                .collect();
            admin_shutdown(&admin_sock);
            wins
        })
        .await
        .unwrap_or_else(|e| panic!("blocking join: {e}"));

        // Then: each slug has one winner and its directory still exists.
        let missing: Vec<usize> = (0..PAIRS)
            .filter(|p| {
                !state_dir
                    .join("worktrees")
                    .join(format!("race-{p}"))
                    .is_dir()
            })
            .collect();
        let win_counts: Vec<usize> = wins
            .chunks(2)
            .map(|c| c.iter().filter(|w| **w).count())
            .collect();
        drop(rt);
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        assert!(win_counts.iter().all(|n| *n == 1), "wins: {win_counts:?}");
        assert!(
            missing.is_empty(),
            "winner directory removed for pairs {missing:?}"
        );
    }
}
