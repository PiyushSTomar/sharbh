#[cfg(unix)]
mod unix_desktop_tests {
    use srx_icons::theme::ThemeId;
    use srx_kit::SurfaceError;
    use srx_proto::{
        ActionRisk, ApprovalDecideReq, CMD_APPROVAL_DECIDE, CMD_APPROVAL_LIST, CMD_INDEX_STATUS,
        CMD_MCP_CALL, CMD_MCP_GRANT, CMD_MCP_GRANTS_LIST, CMD_MCP_PROBE, CMD_MCP_REVOKE,
        CMD_MCP_STATUS, CMD_PAIR_CREATE, CMD_PAIR_LIST, CMD_PING, CMD_PLAN_GRAPH, CMD_RELAY_PROBE,
        CMD_RELAY_STATUS, CMD_RUN_CREATE, CMD_RUN_LIST, CMD_RUN_UPDATE, CMD_SESSION_KILL,
        CMD_SESSION_LIST, CMD_SESSION_READ, CMD_SESSION_RESIZE, CMD_SESSION_SPAWN,
        CMD_SESSION_WRITE, CMD_VERIFY_SELF_TEST, CMD_VERIFY_STATUS, CMD_WORKTREE_APPLY_PATCH,
        CMD_WORKTREE_CREATE, CMD_WORKTREE_DIFF, CMD_WORKTREE_LIST, CMD_WORKTREE_REMOVE,
        CMD_WORKTREE_UPDATE_CARD, ContentDigest, EgressTier, FrameFlags, IndexStatusResp,
        KIND_CLIENT_HELLO, KIND_SERVER_HELLO, LiveSessionInfo, MapRpcNode, MapRpcRequest,
        MapRpcResponse, McpCallResp, McpGrantDto, McpGrantsListResp, McpProbeResp, McpRevokeResp,
        McpServerStatusDto, McpStatusResp, McpToolStubDto, PairCreateReq, PairedDeviceRecord,
        PendingApprovalRecord, PlanItemId, PlanKind, PlanListItem, PlanListResponse,
        PlanMutationOp, PlanMutationResponse, PlanOp, PlanProposalApplyResponse, PlanProposalBatch,
        PlanProposalEntry, PlanProposeRequest, PlanProposeResponse, ProtoVersion, RelayProbeResp,
        RelayStatusResp, RpcEnvelope, RunCreateReq, RunRecord, RunUpdateReq, ServerHello,
        SessionKillReq, SessionReadReq, SessionReadResp, SessionResizeReq, SessionSpawnReq,
        SessionWriteReq, SocketPlane, StreamSeqTracker, TrustRank, VerifySelfTestResp,
        VerifyStatusResp, WorktreeApplyPatchReq, WorktreeApplyPatchResp, WorktreeCardState,
        WorktreeCardUpdateReq, WorktreeCreateReq, WorktreeDiffReq, WorktreeDiffResp,
        WorktreeRecord, WorktreeRemoveReq, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use srx_ui::{DesktopLiveAction, DesktopLiveResult, DesktopShell, HeadlessDesktopBackend};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let dir = std::env::temp_dir().join(format!("srx-{tag}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    #[derive(Default)]
    struct MockSessionState {
        alive: bool,
        spawned: bool,
        cols: u16,
        rows: u16,
        chunks: Vec<(u64, String)>,
        next_seq: u64,
    }

    struct MockOrchState {
        worktrees: Vec<WorktreeRecord>,
        runs: Vec<RunRecord>,
        plan_items: Vec<PlanListItem>,
        swarm_events: Vec<srx_proto::SwarmPushEvent>,
        next_wt: u32,
        next_run: u32,
    }

    impl MockOrchState {
        fn new(initial_wt_path: &str) -> Self {
            Self {
                worktrees: vec![WorktreeRecord {
                    id: "wt-1".to_owned(),
                    slug: "alpha".to_owned(),
                    branch: "task/alpha".to_owned(),
                    path: initial_wt_path.to_owned(),
                    base_ref: "HEAD".to_owned(),
                    card_state: WorktreeCardState::InProgress,
                    created_ns: 1,
                    updated_ns: 1,
                }],
                runs: Vec::new(),
                plan_items: vec![
                    PlanListItem {
                        key: "t-alpha".to_owned(),
                        kind: "task".to_owned(),
                        title: "Alpha foundation".to_owned(),
                        status: "done".to_owned(),
                        priority: "p0".to_owned(),
                        epic: None,
                        depends_on: Vec::new(),
                        labels: Vec::new(),
                        content_blake3_hex: "1".repeat(64),
                    },
                    PlanListItem {
                        key: "t-beta".to_owned(),
                        kind: "task".to_owned(),
                        title: "Beta wiring".to_owned(),
                        status: "in_progress".to_owned(),
                        priority: "p1".to_owned(),
                        epic: None,
                        depends_on: vec!["t-alpha".to_owned()],
                        labels: Vec::new(),
                        content_blake3_hex: "2".repeat(64),
                    },
                    PlanListItem {
                        key: "t-gamma".to_owned(),
                        kind: "task".to_owned(),
                        title: "Gamma verify".to_owned(),
                        status: "todo".to_owned(),
                        priority: "p2".to_owned(),
                        epic: None,
                        depends_on: vec!["t-beta".to_owned()],
                        labels: Vec::new(),
                        content_blake3_hex: "3".repeat(64),
                    },
                ],
                swarm_events: vec![srx_proto::SwarmPushEvent {
                    seq: 1,
                    run_id: [3u8; 16],
                    kind: "work_task_done".to_owned(),
                    task_key: "t-ui".to_owned(),
                    wave_index: 0,
                    generation: 1,
                    attempt: 0,
                    status: "passed".to_owned(),
                    exit_code: Some(0),
                    summary: "ok".to_owned(),
                    timestamp_ns: 1,
                }],
                next_wt: 2,
                next_run: 1,
            }
        }
    }

    fn spawn_mock_daemon(state_dir: PathBuf) {
        spawn_mock_daemon_with_worktree(state_dir, "/tmp/alpha".to_owned());
    }

    fn spawn_mock_daemon_with_worktree(state_dir: PathBuf, initial_wt_path: String) {
        let sock_path = state_dir.join("client.sock");
        let _ = std::fs::remove_file(&sock_path);
        let listener = std::os::unix::net::UnixListener::bind(&sock_path)
            .unwrap_or_else(|e| panic!("bind: {e}"));
        let session_state = Arc::new(Mutex::new(MockSessionState::default()));
        let orch_state = Arc::new(Mutex::new(MockOrchState::new(&initial_wt_path)));
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let session_state = Arc::clone(&session_state);
                let orch_state = Arc::clone(&orch_state);
                std::thread::spawn(move || {
                    let mut stream = conn;
                    let mut recv_seq = StreamSeqTracker::new();
                    let Ok((_h, hello_env)) = read_wire_frame(&mut stream, true, &mut recv_seq)
                    else {
                        return;
                    };
                    if hello_env.kind != KIND_CLIENT_HELLO {
                        return;
                    }
                    let sh = ServerHello {
                        negotiated: ProtoVersion::CURRENT,
                        daemon_nonce: [3u8; 32],
                        requires_reconnect_mac: false,
                        session_caps: 0,
                    };
                    let Ok(sh_bytes) = postcard::to_allocvec(&sh) else {
                        return;
                    };
                    let sh_env = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: KIND_SERVER_HELLO,
                        body_bytes: sh_bytes,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        0,
                        &sh_env,
                        true,
                    )
                    .is_err()
                    {
                        return;
                    }
                    if read_wire_frame(&mut stream, true, &mut recv_seq).is_err() {
                        return;
                    }
                    let mut send_seq = 1u64;
                    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut recv_seq) {
                        let body = match env.kind {
                            CMD_PING => serde_json::json!({ "ok": true }).to_string().into_bytes(),
                            CMD_PLAN_GRAPH => {
                                let guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let mut lines =
                                    vec!["```mermaid".to_owned(), "flowchart TD".to_owned()];
                                for it in &guard.plan_items {
                                    let nid = it.key.replace('-', "_");
                                    lines.push(format!(
                                        "    {nid}[\"[{}] {}\"]",
                                        it.status.to_ascii_uppercase(),
                                        it.title
                                    ));
                                }
                                for it in &guard.plan_items {
                                    let to_id = it.key.replace('-', "_");
                                    for dep in &it.depends_on {
                                        let from_id = dep.replace('-', "_");
                                        lines.push(format!("    {from_id} --> {to_id}"));
                                    }
                                }
                                lines.push("```".to_owned());
                                lines.join("\n").into_bytes()
                            }
                            rpc_kind::PLAN_LIST => {
                                let guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                serde_json::to_vec(&PlanListResponse {
                                    items: guard.plan_items.clone(),
                                    diagnostics: Vec::new(),
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::PLAN_MUTATE => {
                                let op: PlanMutationOp = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(PlanMutationOp::SetStatus {
                                        key: "t-alpha".to_owned(),
                                        status: "done".to_owned(),
                                        expected_blake3_hex: None,
                                    });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let mut deleted = false;
                                let (item, ev_kind, ev_summary) = match op {
                                    PlanMutationOp::CreateTask { key, title, .. } => {
                                        let rec = PlanListItem {
                                            key: key.clone(),
                                            kind: "task".to_owned(),
                                            title: title.clone(),
                                            status: "todo".to_owned(),
                                            priority: "p2".to_owned(),
                                            epic: None,
                                            depends_on: Vec::new(),
                                            labels: Vec::new(),
                                            content_blake3_hex: "9".repeat(64),
                                        };
                                        guard.plan_items.push(rec.clone());
                                        (
                                            rec,
                                            "plan_task_created",
                                            format!("Created task {key} ({title})"),
                                        )
                                    }
                                    PlanMutationOp::SetStatus { key, status, .. } => {
                                        let rec = if let Some(it) =
                                            guard.plan_items.iter_mut().find(|i| i.key == key)
                                        {
                                            it.status = status.clone();
                                            it.clone()
                                        } else {
                                            guard.plan_items[0].clone()
                                        };
                                        (
                                            rec,
                                            "plan_status_changed",
                                            format!("Set {key} status to {status}"),
                                        )
                                    }
                                    PlanMutationOp::AddDep {
                                        key, blocker_key, ..
                                    } => {
                                        let rec = if let Some(it) =
                                            guard.plan_items.iter_mut().find(|i| i.key == key)
                                        {
                                            if !it.depends_on.contains(&blocker_key) {
                                                it.depends_on.push(blocker_key.clone());
                                            }
                                            it.clone()
                                        } else {
                                            guard.plan_items[0].clone()
                                        };
                                        (
                                            rec,
                                            "plan_dep_added",
                                            format!("Added dep {blocker_key} -> {key}"),
                                        )
                                    }
                                    PlanMutationOp::RemoveDep {
                                        key, blocker_key, ..
                                    } => {
                                        let rec = if let Some(it) =
                                            guard.plan_items.iter_mut().find(|i| i.key == key)
                                        {
                                            it.depends_on.retain(|d| d != &blocker_key);
                                            it.clone()
                                        } else {
                                            guard.plan_items[0].clone()
                                        };
                                        (
                                            rec,
                                            "plan_dep_removed",
                                            format!("Removed dep {blocker_key} -> {key}"),
                                        )
                                    }
                                    PlanMutationOp::UpdateTask {
                                        key,
                                        title,
                                        priority,
                                        ..
                                    } => {
                                        let rec = if let Some(it) =
                                            guard.plan_items.iter_mut().find(|i| i.key == key)
                                        {
                                            if let Some(t) = title {
                                                it.title = t;
                                            }
                                            if let Some(p) = priority {
                                                it.priority = p;
                                            }
                                            it.clone()
                                        } else {
                                            guard.plan_items[0].clone()
                                        };
                                        (rec, "plan_task_updated", format!("Updated task {key}"))
                                    }
                                    PlanMutationOp::DeleteTask { key, .. } => {
                                        let rec = if let Some(pos) =
                                            guard.plan_items.iter().position(|i| i.key == key)
                                        {
                                            deleted = true;
                                            guard.plan_items.remove(pos)
                                        } else {
                                            guard.plan_items[0].clone()
                                        };
                                        (rec, "plan_task_deleted", format!("Deleted task {key}"))
                                    }
                                };
                                let next_seq = guard
                                    .swarm_events
                                    .last()
                                    .map_or(1, |e| e.seq.saturating_add(1));
                                guard.swarm_events.push(srx_proto::SwarmPushEvent {
                                    seq: next_seq,
                                    run_id: [0u8; 16],
                                    kind: ev_kind.to_owned(),
                                    task_key: item.key.clone(),
                                    wave_index: 0,
                                    generation: 0,
                                    attempt: 0,
                                    status: item.status.clone(),
                                    exit_code: None,
                                    summary: ev_summary,
                                    timestamp_ns: next_seq as i64,
                                });
                                serde_json::to_vec(&PlanMutationResponse {
                                    item,
                                    diagnostics: Vec::new(),
                                    readme_synced: true,
                                    deleted,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::PLAN_GET => {
                                let req: srx_proto::PlanGetRequest = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(srx_proto::PlanGetRequest {
                                    key: "t-alpha".to_owned(),
                                });
                                let guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let item = guard
                                    .plan_items
                                    .iter()
                                    .find(|i| i.key == req.key)
                                    .cloned()
                                    .unwrap_or_else(|| guard.plan_items[0].clone());
                                serde_json::to_vec(&srx_proto::PlanGetResponse {
                                    item,
                                    body_markdown: format!("# {}\nMock Markdown body.", req.key),
                                    truncated: false,
                                })
                                .unwrap_or_default()
                            }
                            CMD_WORKTREE_LIST => {
                                let guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                serde_json::to_vec(&guard.worktrees).unwrap_or_default()
                            }
                            CMD_WORKTREE_CREATE => {
                                let req: WorktreeCreateReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(WorktreeCreateReq {
                                    slug: "fallback".to_owned(),
                                    branch: None,
                                    base_ref: None,
                                    cow_seed: false,
                                });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let id_num = guard.next_wt;
                                guard.next_wt = guard.next_wt.saturating_add(1);
                                let wt = WorktreeRecord {
                                    id: format!("wt-{id_num}"),
                                    slug: req.slug.clone(),
                                    branch: req
                                        .branch
                                        .unwrap_or_else(|| format!("task/{}", req.slug)),
                                    path: format!("/tmp/{}", req.slug),
                                    base_ref: "HEAD".to_owned(),
                                    card_state: WorktreeCardState::Todo,
                                    created_ns: i64::from(id_num),
                                    updated_ns: i64::from(id_num),
                                };
                                guard.worktrees.push(wt.clone());
                                serde_json::to_vec(&wt).unwrap_or_default()
                            }
                            CMD_WORKTREE_UPDATE_CARD => {
                                let req: WorktreeCardUpdateReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(WorktreeCardUpdateReq {
                                    id: "wt-1".to_owned(),
                                    card_state: WorktreeCardState::InProgress,
                                });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                if let Some(wt) =
                                    guard.worktrees.iter_mut().find(|w| w.id == req.id)
                                {
                                    wt.card_state = req.card_state;
                                    wt.updated_ns = wt.updated_ns.saturating_add(1);
                                    serde_json::to_vec(wt).unwrap_or_default()
                                } else {
                                    b"{}".to_vec()
                                }
                            }
                            CMD_WORKTREE_REMOVE => {
                                let req: WorktreeRemoveReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(WorktreeRemoveReq {
                                    id: String::new(),
                                    force: false,
                                });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                guard.worktrees.retain(|w| w.id != req.id);
                                b"{\"removed\":true}".to_vec()
                            }
                            CMD_RUN_CREATE => {
                                let req: RunCreateReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(RunCreateReq {
                                        name: "run-fallback".to_owned(),
                                        worktree_id: None,
                                        max_depth: None,
                                    });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let id_num = guard.next_run;
                                guard.next_run = guard.next_run.saturating_add(1);
                                let run = RunRecord {
                                    id: format!("run-{id_num}"),
                                    name: req.name,
                                    worktree_id: req.worktree_id,
                                    max_depth: req.max_depth.unwrap_or(4),
                                    status: "active".to_owned(),
                                    created_ns: i64::from(id_num),
                                };
                                guard.runs.push(run.clone());
                                serde_json::to_vec(&run).unwrap_or_default()
                            }
                            CMD_RUN_UPDATE => {
                                let req: RunUpdateReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(RunUpdateReq {
                                        run_id: String::new(),
                                        status: "stopped".to_owned(),
                                    });
                                let mut guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                if let Some(run) =
                                    guard.runs.iter_mut().find(|r| r.id == req.run_id)
                                {
                                    run.status = req.status;
                                    serde_json::to_vec(run).unwrap_or_default()
                                } else {
                                    b"{}".to_vec()
                                }
                            }
                            CMD_RUN_LIST => {
                                let guard = orch_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                serde_json::to_vec(&guard.runs).unwrap_or_default()
                            }
                            CMD_PAIR_LIST => b"[]".to_vec(),
                            CMD_SESSION_LIST => {
                                let guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                if guard.spawned {
                                    let info = LiveSessionInfo {
                                        session_id: "sess-1".to_owned(),
                                        worktree_id: Some("wt-1".to_owned()),
                                        cwd: "/tmp".to_owned(),
                                        program: "/bin/sh".to_owned(),
                                        pid: 4242,
                                        cols: if guard.cols == 0 { 120 } else { guard.cols },
                                        rows: if guard.rows == 0 { 36 } else { guard.rows },
                                        last_seq: guard.next_seq,
                                        alive: guard.alive,
                                        exit_code: if guard.alive { None } else { Some(0) },
                                        created_ns: 1,
                                    };
                                    serde_json::to_vec(&vec![info]).unwrap_or_default()
                                } else {
                                    b"[]".to_vec()
                                }
                            }
                            CMD_SESSION_SPAWN => {
                                let mut guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                guard.spawned = true;
                                guard.alive = true;
                                let info = LiveSessionInfo {
                                    session_id: "sess-1".to_owned(),
                                    worktree_id: Some("wt-1".to_owned()),
                                    cwd: "/tmp".to_owned(),
                                    program: "/bin/sh".to_owned(),
                                    pid: 4242,
                                    cols: if guard.cols == 0 { 120 } else { guard.cols },
                                    rows: if guard.rows == 0 { 36 } else { guard.rows },
                                    last_seq: guard.next_seq,
                                    alive: true,
                                    exit_code: None,
                                    created_ns: 1,
                                };
                                serde_json::to_vec(&info).unwrap_or_default()
                            }
                            CMD_SESSION_WRITE => {
                                let req: SessionWriteReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(SessionWriteReq {
                                        session_id: "sess-1".to_owned(),
                                        data_utf8: String::new(),
                                    });
                                let mut guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                guard.next_seq = guard.next_seq.saturating_add(1);
                                let seq = guard.next_seq;
                                let echoed = if req.data_utf8.contains("SHARBH_STREAM_OK") {
                                    "SHARBH_STREAM_OK\n".to_owned()
                                } else {
                                    req.data_utf8
                                };
                                guard.chunks.push((seq, echoed));
                                b"{}".to_vec()
                            }
                            CMD_SESSION_READ => {
                                let req: SessionReadReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(SessionReadReq {
                                        session_id: "sess-1".to_owned(),
                                        after_seq: 0,
                                        max_bytes: None,
                                    });
                                let guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                let mut out = String::new();
                                for (seq, text) in &guard.chunks {
                                    if *seq > req.after_seq {
                                        out.push_str(text);
                                    }
                                }
                                let resp = SessionReadResp {
                                    session_id: req.session_id,
                                    next_seq: guard.next_seq,
                                    data_utf8: out,
                                    alive: guard.alive,
                                    exit_code: if guard.alive { None } else { Some(0) },
                                };
                                serde_json::to_vec(&resp).unwrap_or_default()
                            }
                            CMD_SESSION_RESIZE => {
                                let req: SessionResizeReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(SessionResizeReq {
                                        session_id: "sess-1".to_owned(),
                                        cols: 120,
                                        rows: 36,
                                    });
                                let mut guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                guard.cols = req.cols;
                                guard.rows = req.rows;
                                serde_json::to_vec(&serde_json::json!({
                                    "ok": true,
                                    "cols": req.cols,
                                    "rows": req.rows,
                                }))
                                .unwrap_or_default()
                            }
                            CMD_SESSION_KILL => {
                                let _req: SessionKillReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(SessionKillReq {
                                        session_id: "sess-1".to_owned(),
                                    });
                                let mut guard = session_state
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                guard.alive = false;
                                b"{}".to_vec()
                            }
                            CMD_WORKTREE_DIFF => {
                                let req: WorktreeDiffReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(WorktreeDiffReq {
                                        id: "wt-1".to_owned(),
                                        cached: false,
                                    });
                                let maybe_path = {
                                    let guard = orch_state
                                        .lock()
                                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                                    guard
                                        .worktrees
                                        .iter()
                                        .find(|w| w.id == req.id)
                                        .map(|w| w.path.clone())
                                };
                                let diff_utf8 = if let Some(ref wt_path) = maybe_path
                                    && Path::new(wt_path).join(".git").exists()
                                {
                                    let mut cmd = std::process::Command::new("git");
                                    cmd.arg("-C").arg(wt_path).args([
                                        "diff",
                                        "--no-color",
                                        "--unified=3",
                                    ]);
                                    if req.cached {
                                        cmd.arg("--cached");
                                    }
                                    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
                                        .output()
                                        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                                        .unwrap_or_default()
                                } else if req.cached {
                                    "diff --git a/src/staged_diff.rs b/src/staged_diff.rs\n--- a/src/staged_diff.rs\n+++ b/src/staged_diff.rs\n@@ -1,2 +1,2 @@\n-old_staged\n+new_staged_line\n ctx\n".to_owned()
                                } else {
                                    "diff --git a/src/daemon_diff.rs b/src/daemon_diff.rs\n--- a/src/daemon_diff.rs\n+++ b/src/daemon_diff.rs\n@@ -1,2 +1,2 @@\n-old_line\n+new_daemon_line\n ctx\n".to_owned()
                                };
                                serde_json::to_vec(&WorktreeDiffResp {
                                    worktree_id: req.id,
                                    diff_utf8,
                                    truncated: false,
                                })
                                .unwrap_or_default()
                            }
                            CMD_WORKTREE_APPLY_PATCH => {
                                use std::io::Write as _;
                                let req: WorktreeApplyPatchReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(WorktreeApplyPatchReq {
                                    id: "wt-1".to_owned(),
                                    patch_utf8: String::new(),
                                    cached: false,
                                    reverse: false,
                                });
                                let maybe_path = {
                                    let guard = orch_state
                                        .lock()
                                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                                    guard
                                        .worktrees
                                        .iter()
                                        .find(|w| w.id == req.id)
                                        .map(|w| w.path.clone())
                                };
                                if let Some(ref wt_path) = maybe_path
                                    && Path::new(wt_path).join(".git").exists()
                                {
                                    let mut cmd = std::process::Command::new("git");
                                    cmd.arg("-C").arg(wt_path).args(["apply", "--unidiff-zero"]);
                                    if req.cached {
                                        cmd.arg("--cached");
                                    }
                                    if req.reverse {
                                        cmd.arg("--reverse");
                                    }
                                    let mut child = cmd
                                        .arg("-")
                                        .stdin(std::process::Stdio::piped())
                                        .stdout(std::process::Stdio::piped())
                                        .stderr(std::process::Stdio::piped())
                                        .env("GIT_CONFIG_NOSYSTEM", "1")
                                        .spawn()
                                        .unwrap_or_else(|e| panic!("mock git apply spawn: {e}"));
                                    if let Some(mut stdin) = child.stdin.take() {
                                        let _ = stdin.write_all(req.patch_utf8.as_bytes());
                                    }
                                    let out = child
                                        .wait_with_output()
                                        .unwrap_or_else(|e| panic!("mock git apply wait: {e}"));
                                    assert!(
                                        out.status.success(),
                                        "mock git apply failed: {}",
                                        String::from_utf8_lossy(&out.stderr)
                                    );
                                }
                                serde_json::to_vec(&WorktreeApplyPatchResp {
                                    worktree_id: req.id,
                                    applied: true,
                                })
                                .unwrap_or_default()
                            }
                            CMD_APPROVAL_LIST => {
                                let ap = PendingApprovalRecord {
                                    id: "ap-1".to_owned(),
                                    session_id: Some("s-1".to_owned()),
                                    title: "Run cargo test".to_owned(),
                                    scope: "exec".to_owned(),
                                    status: "pending".to_owned(),
                                    created_ns: 1,
                                    decided_ns: None,
                                    thread_id: None,
                                    action_digest: None,
                                    action_risk: None,
                                    payload_blake3: None,
                                };
                                serde_json::to_vec(&vec![ap]).unwrap_or_default()
                            }
                            CMD_APPROVAL_DECIDE => {
                                let req: ApprovalDecideReq = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(ApprovalDecideReq {
                                    approval_id: "ap-1".to_owned(),
                                    allow: true,
                                    actor: "desktop".to_owned(),
                                    note: None,
                                    payload_blake3: None,
                                });
                                let ap = PendingApprovalRecord {
                                    id: req.approval_id,
                                    session_id: Some("s-1".to_owned()),
                                    title: "Run cargo test".to_owned(),
                                    scope: "exec".to_owned(),
                                    status: if req.allow { "allowed" } else { "denied" }.to_owned(),
                                    created_ns: 1,
                                    decided_ns: Some(2),
                                    thread_id: None,
                                    action_digest: None,
                                    action_risk: None,
                                    payload_blake3: req.payload_blake3,
                                };
                                serde_json::to_vec(&ap).unwrap_or_default()
                            }
                            CMD_INDEX_STATUS => serde_json::to_vec(&IndexStatusResp {
                                worker_found: true,
                                db_present: true,
                                chunks: 128,
                                vecs: 64,
                                status_line: "index ready".to_owned(),
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_STATUS => serde_json::to_vec(&VerifyStatusResp {
                                worker_found: true,
                                worker_version: Some("0.0.1".to_owned()),
                                cache_db_present: true,
                                advisory_db_present: true,
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_SELF_TEST => serde_json::to_vec(&VerifySelfTestResp {
                                ok: true,
                                worker_found: true,
                                summary: "verify self-test ok".to_owned(),
                                elapsed_ms: 12,
                            })
                            .unwrap_or_default(),
                            CMD_RELAY_STATUS => serde_json::to_vec(&RelayStatusResp {
                                worker_found: true,
                                worker_version: Some("0.0.1".to_owned()),
                                egress_tier: EgressTier::AirgapLocal,
                                relay_allowed: false,
                                paired_devices: 1,
                            })
                            .unwrap_or_default(),
                            CMD_RELAY_PROBE => serde_json::to_vec(&RelayProbeResp {
                                ok: true,
                                worker_found: true,
                                egress_tier: EgressTier::AirgapLocal,
                                summary: "airgap local only".to_owned(),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_STATUS => serde_json::to_vec(&McpStatusResp {
                                protocol_version: "2025-03-26".to_owned(),
                                server_count: 1,
                                healthy_count: 1,
                                total_tools: 1,
                                servers: vec![McpServerStatusDto {
                                    server_id: "demo-mcp".to_owned(),
                                    pinned: true,
                                    binary_present: true,
                                    lifecycle: "ok".to_owned(),
                                    tool_count: 1,
                                    last_probe_ok: Some(true),
                                    last_elapsed_ms: Some(5),
                                    last_error: None,
                                    stderr_tail: Some("boot ok".to_owned()),
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: "Echo helper".to_owned(),
                                }],
                                last_diagnostic: Some("probed 1/1 healthy".to_owned()),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_PROBE => serde_json::to_vec(&McpProbeResp {
                                ok: true,
                                protocol_version: "2025-03-26".to_owned(),
                                probed_count: 1,
                                healthy_count: 1,
                                total_tools: 1,
                                elapsed_ms: 6,
                                summary: "probed 1/1 healthy (1 tools, 6 ms)".to_owned(),
                                servers: vec![McpServerStatusDto {
                                    server_id: "demo-mcp".to_owned(),
                                    pinned: true,
                                    binary_present: true,
                                    lifecycle: "ok".to_owned(),
                                    tool_count: 1,
                                    last_probe_ok: Some(true),
                                    last_elapsed_ms: Some(6),
                                    last_error: None,
                                    stderr_tail: Some("boot ok".to_owned()),
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: "Echo helper".to_owned(),
                                }],
                            })
                            .unwrap_or_default(),
                            CMD_MCP_GRANT => serde_json::to_vec(&McpGrantDto {
                                session_id: "desktop-session".to_owned(),
                                server_id: "demo-mcp".to_owned(),
                                tool_name: "echo_tool".to_owned(),
                                schema_digest_hex: "a".repeat(64),
                                tool_fingerprint_hex: "b".repeat(64),
                                max_risk: ActionRisk::ReadOnly,
                                granted_ns: 100,
                                expires_ns: 200,
                            })
                            .unwrap_or_default(),
                            CMD_MCP_GRANTS_LIST => serde_json::to_vec(&McpGrantsListResp {
                                grants: vec![McpGrantDto {
                                    session_id: "desktop-session".to_owned(),
                                    server_id: "demo-mcp".to_owned(),
                                    tool_name: "echo_tool".to_owned(),
                                    schema_digest_hex: "a".repeat(64),
                                    tool_fingerprint_hex: "b".repeat(64),
                                    max_risk: ActionRisk::ReadOnly,
                                    granted_ns: 100,
                                    expires_ns: 200,
                                }],
                            })
                            .unwrap_or_default(),
                            CMD_MCP_CALL => serde_json::to_vec(&McpCallResp {
                                ok: true,
                                server_id: "demo-mcp".to_owned(),
                                tool_name: "echo_tool".to_owned(),
                                session_id: "desktop-session".to_owned(),
                                schema_digest_hex: "a".repeat(64),
                                tool_fingerprint_hex: "b".repeat(64),
                                trust_rank: TrustRank::ToolOutput,
                                policy_verdict: "Permit".to_owned(),
                                result_json: r#"{"msg":"ok token=sk-1234567890abcdefghijklmnop"}"#
                                    .to_owned(),
                                truncated: false,
                                redacted_secrets: 1,
                                elapsed_ms: 5,
                                error: None,
                                stderr_tail: None,
                            })
                            .unwrap_or_default(),
                            CMD_MCP_REVOKE => serde_json::to_vec(&McpRevokeResp {
                                revoked_count: 1,
                                remaining_grants: 0,
                            })
                            .unwrap_or_default(),
                            CMD_PAIR_CREATE => {
                                let req: PairCreateReq = serde_json::from_slice(&env.body_bytes)
                                    .unwrap_or(PairCreateReq {
                                        surface: "mobile".to_owned(),
                                        ttl_secs: Some(60),
                                    });
                                let pair = PairedDeviceRecord {
                                    id: "dev-1".to_owned(),
                                    surface: req.surface,
                                    ticket_code: "SRX-DESK-1".to_owned(),
                                    revoked: false,
                                    approved: false,
                                    created_ns: 1,
                                    expires_ns: 100,
                                };
                                serde_json::to_vec(&pair).unwrap_or_default()
                            }
                            rpc_kind::SWARM_WORK_DISPATCH => {
                                let req: Option<srx_proto::WorkDispatchRequest> =
                                    serde_json::from_slice(&env.body_bytes).ok();
                                let (dry_run, waves) = match req {
                                    Some(r) => {
                                        let keys: Vec<String> =
                                            r.manifest.tasks.into_iter().map(|t| t.key).collect();
                                        let waves = if keys.is_empty() {
                                            vec![vec!["t-ui".to_owned()]]
                                        } else {
                                            vec![keys]
                                        };
                                        (r.dry_run, waves)
                                    }
                                    None => (false, vec![vec!["t-ui".to_owned()]]),
                                };
                                serde_json::to_vec(&srx_proto::WorkDispatchResponse {
                                    run_id: [3u8; 16],
                                    valid: true,
                                    dry_run,
                                    concurrency_cap: 2,
                                    low_memory_warning: false,
                                    waves,
                                    task_results: vec![srx_proto::WorkTaskExecutionDto {
                                        task_key: "t-ui".to_owned(),
                                        wave_index: 0,
                                        passed: true,
                                        exit_code: 0,
                                        duration_ms: 3,
                                        summary: "ok".to_owned(),
                                    }],
                                    error: None,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::SWARM_LOOP_START => {
                                let req: Option<srx_proto::LoopStartRequest> =
                                    serde_json::from_slice(&env.body_bytes).ok();
                                let (
                                    task_key,
                                    max_generations,
                                    max_attempts_per_generation,
                                    dry_run,
                                ) = match req {
                                    Some(r) => (
                                        r.task_key,
                                        r.config.max_generations,
                                        r.config.max_attempts_per_generation,
                                        r.dry_run,
                                    ),
                                    None => ("t-ui".to_owned(), 10, 3, false),
                                };
                                serde_json::to_vec(&srx_proto::LoopStartResponse {
                                    run_id: [4u8; 16],
                                    session_id: [5u8; 16],
                                    task_key,
                                    generation: 1,
                                    max_generations,
                                    max_attempts_per_generation,
                                    dry_run,
                                    accepted: true,
                                    converged: true,
                                    ticks_executed: 1,
                                    final_exit_code: Some(0),
                                    status: "converged".to_owned(),
                                    error: None,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::SWARM_EVENT_SUBSCRIBE => {
                                let req: srx_proto::SwarmEventSubscribeRequest =
                                    serde_json::from_slice(&env.body_bytes).unwrap_or_default();
                                let ack = RpcEnvelope {
                                    proto_version: ProtoVersion::CURRENT,
                                    kind: env.kind,
                                    body_bytes: br#"{"subscribed":true}"#.to_vec(),
                                    ext_bytes: Vec::new(),
                                };
                                if write_wire_frame(
                                    &mut stream,
                                    SocketPlane::Client,
                                    FrameFlags::RESPONSE,
                                    send_seq,
                                    &ack,
                                    false,
                                )
                                .is_err()
                                {
                                    break;
                                }
                                send_seq = send_seq.saturating_add(1);
                                let events: Vec<srx_proto::SwarmPushEvent> = {
                                    let guard = orch_state
                                        .lock()
                                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                                    let limit = if req.max_events == 0 {
                                        guard.swarm_events.len()
                                    } else {
                                        req.max_events as usize
                                    };
                                    guard.swarm_events.iter().take(limit).cloned().collect()
                                };
                                for ev in events {
                                    let push = RpcEnvelope {
                                        proto_version: ProtoVersion::CURRENT,
                                        kind: rpc_kind::SWARM_EVENT_PUSH,
                                        body_bytes: serde_json::to_vec(&ev).unwrap_or_default(),
                                        ext_bytes: Vec::new(),
                                    };
                                    let _ = write_wire_frame(
                                        &mut stream,
                                        SocketPlane::Client,
                                        FrameFlags::empty(),
                                        send_seq,
                                        &push,
                                        false,
                                    );
                                    send_seq = send_seq.saturating_add(1);
                                }
                                continue;
                            }
                            rpc_kind::CMD_UI_PRESSURE_SUBSCRIBE => {
                                let ack = RpcEnvelope {
                                    proto_version: ProtoVersion::CURRENT,
                                    kind: env.kind,
                                    body_bytes: br#"{"subscribed":true}"#.to_vec(),
                                    ext_bytes: Vec::new(),
                                };
                                if write_wire_frame(
                                    &mut stream,
                                    SocketPlane::Client,
                                    FrameFlags::RESPONSE,
                                    send_seq,
                                    &ack,
                                    false,
                                )
                                .is_err()
                                {
                                    break;
                                }
                                send_seq = send_seq.saturating_add(1);
                                let push_ev = srx_proto::UiPressurePush {
                                    seq: 1,
                                    pressure: srx_proto::PressureLevel::Critical,
                                    psi_some_avg10_bps: 3_000,
                                    available_bytes: 512 * 1024 * 1024,
                                    llm_active: true,
                                };
                                let push = RpcEnvelope {
                                    proto_version: ProtoVersion::CURRENT,
                                    kind: rpc_kind::CMD_UI_PRESSURE_PUSH,
                                    body_bytes: serde_json::to_vec(&push_ev).unwrap_or_default(),
                                    ext_bytes: Vec::new(),
                                };
                                let _ = write_wire_frame(
                                    &mut stream,
                                    SocketPlane::Client,
                                    FrameFlags::empty(),
                                    send_seq,
                                    &push,
                                    false,
                                );
                                send_seq = send_seq.saturating_add(1);
                                continue;
                            }
                            rpc_kind::CMD_UI_EFFECTS_YIELD => {
                                let ack_body =
                                    serde_json::from_slice::<srx_proto::UiEffectsYieldAck>(
                                        &env.body_bytes,
                                    )
                                    .and_then(|ack| serde_json::to_vec(&ack))
                                    .unwrap_or_default();
                                let resp = RpcEnvelope {
                                    proto_version: ProtoVersion::CURRENT,
                                    kind: env.kind,
                                    body_bytes: ack_body,
                                    ext_bytes: Vec::new(),
                                };
                                if write_wire_frame(
                                    &mut stream,
                                    SocketPlane::Client,
                                    FrameFlags::RESPONSE,
                                    send_seq,
                                    &resp,
                                    false,
                                )
                                .is_err()
                                {
                                    break;
                                }
                                send_seq = send_seq.saturating_add(1);
                                continue;
                            }
                            rpc_kind::PLAN_PROPOSE => {
                                let req: PlanProposeRequest = serde_json::from_slice(
                                    &env.body_bytes,
                                )
                                .unwrap_or(PlanProposeRequest {
                                    topic: "fallback".to_owned(),
                                    epic: None,
                                    budget_micro_usd: None,
                                    max_rounds: None,
                                    dry_run: false,
                                    council: false,
                                    batch: None,
                                });
                                let batch = PlanProposalBatch {
                                    entries: vec![PlanProposalEntry {
                                        expected_blake3: None,
                                        op: PlanOp::CreateTask {
                                            id: PlanItemId([2u8; 16]),
                                            key: "t-ui".to_owned(),
                                            kind: PlanKind::Task,
                                            title: req.topic,
                                            priority: None,
                                            epic: req.epic,
                                            depends_on: vec![],
                                            labels: vec![],
                                            body_cas: None,
                                        },
                                    }],
                                    tainted_sources: vec![],
                                    bundle_blake3: ContentDigest([0x77; 32]),
                                };
                                serde_json::to_vec(&PlanProposeResponse {
                                    run_id: [2u8; 16],
                                    dry_run: req.dry_run,
                                    availability_hold: true,
                                    valid: true,
                                    conflicts: vec![],
                                    batch,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::PLAN_PROPOSE_APPLY => {
                                serde_json::to_vec(&PlanProposalApplyResponse::Applied {
                                    applied_count: 1,
                                    bundle_blake3: ContentDigest([0x77; 32]),
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::INDEX_RANGE_START => serde_json::to_vec(&MapRpcResponse {
                                completeness: "Partial".to_owned(),
                                offline_capable: true,
                                total_scanned: 5,
                                nodes: vec![MapRpcNode {
                                    file_path: "src/auth.rs".to_owned(),
                                    kind: "file".to_owned(),
                                    line: 1,
                                }],
                            })
                            .unwrap_or_default(),
                            _ => b"{}".to_vec(),
                        };
                        let resp = RpcEnvelope {
                            proto_version: ProtoVersion::CURRENT,
                            kind: env.kind,
                            body_bytes: body,
                            ext_bytes: Vec::new(),
                        };
                        if write_wire_frame(
                            &mut stream,
                            SocketPlane::Client,
                            FrameFlags::RESPONSE,
                            send_seq,
                            &resp,
                            false,
                        )
                        .is_err()
                        {
                            break;
                        }
                        send_seq = send_seq.saturating_add(1);
                    }
                });
            }
        });
    }

    #[test]
    fn desktop_shell_syncs_and_dispatches_live_actions_with_kiosk_guard() {
        let dir = temp_dir("desktop");
        spawn_mock_daemon(dir.clone());

        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());

        let state = shell
            .sync_daemon()
            .unwrap_or_else(|e| panic!("sync failed: {e}"));
        assert!(state.connected);
        assert_eq!(state.worktrees.len(), 1);
        assert_eq!(state.pending_approval_count, 1);

        let created = shell
            .dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: "beta".to_owned(),
                branch: None,
                base_ref: None,
                cow_seed: false,
            }))
            .unwrap_or_else(|e| panic!("create worktree: {e}"));
        assert!(matches!(created, DesktopLiveResult::Worktree(w) if w.slug == "beta"));

        let paired = shell
            .dispatch_live_action(DesktopLiveAction::CreatePair(PairCreateReq {
                surface: "mobile".to_owned(),
                ttl_secs: Some(60),
            }))
            .unwrap_or_else(|e| panic!("create pair: {e}"));
        assert!(matches!(paired, DesktopLiveResult::Pair(p) if p.ticket_code == "SRX-DESK-1"));

        let decided = shell
            .dispatch_live_action(DesktopLiveAction::DecideApproval(ApprovalDecideReq {
                approval_id: "ap-1".to_owned(),
                allow: true,
                actor: "desktop".to_owned(),
                note: None,
                payload_blake3: None,
            }))
            .unwrap_or_else(|e| panic!("decide approval: {e}"));
        assert!(matches!(decided, DesktopLiveResult::Approval(a) if a.status == "allowed"));

        // TV kiosk mode allows Refresh, rejects every mutating live action.
        let mut kiosk = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            true,
            ThemeId::ShunyaDark,
        );
        kiosk.attach_daemon(dir.clone());
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::Refresh)
                .is_ok()
        );
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: "blocked".to_owned(),
                branch: None,
                base_ref: None,
                cow_seed: false,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::DecideApproval(ApprovalDecideReq {
                approval_id: "ap-1".to_owned(),
                allow: true,
                actor: "tv".to_owned(),
                note: None,
                payload_blake3: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::SpawnSession(SessionSpawnReq {
                worktree_id: None,
                cwd: None,
                program: None,
                args: vec![],
                cols: None,
                rows: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::CreatePair(PairCreateReq {
                surface: "tv".to_owned(),
                ttl_secs: Some(60),
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn desktop_shell_live_swarm_propose_apply_map_and_kiosk_guard() {
        let dir = temp_dir("sw");
        spawn_mock_daemon(dir.clone());

        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());

        let prop = shell
            .dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                topic: "Plan auth".to_owned(),
                epic: Some("e-ui".to_owned()),
                budget_micro_usd: Some(500_000),
                max_rounds: Some(3),
                dry_run: false,
                council: false,
                batch: None,
            }))
            .unwrap_or_else(|e| panic!("propose failed: {e}"));
        assert!(matches!(prop, DesktopLiveResult::PlanProposal(r) if r.valid));
        assert!(shell.proposal_review.is_some());

        // Tainted proposal fails closed before IPC.
        if let Some(rev) = shell.proposal_review.as_mut() {
            rev.batch.tainted_sources.push(ContentDigest([0xCC; 32]));
        }
        assert!(shell.apply_active_proposal(None).is_err());

        // Clean proposal applies and clears proposal_review.
        if let Some(rev) = shell.proposal_review.as_mut() {
            rev.batch.tainted_sources.clear();
        }
        let applied = shell
            .apply_active_proposal(None)
            .unwrap_or_else(|e| panic!("apply failed: {e}"));
        assert_eq!(
            applied,
            PlanProposalApplyResponse::Applied {
                applied_count: 1,
                bundle_blake3: ContentDigest([0x77; 32]),
            }
        );
        assert!(shell.proposal_review.is_none());

        let map = shell
            .dispatch_live_action(DesktopLiveAction::QueryMap(MapRpcRequest {
                query: "auth".to_owned(),
                max_depth: 4,
            }))
            .unwrap_or_else(|e| panic!("map failed: {e}"));
        assert!(matches!(
            map,
            DesktopLiveResult::Map(r) if r.completeness == "Partial" && r.offline_capable
        ));

        // TV kiosk allows read-only QueryMap and dry-run ProposePlan, denies mutations.
        let mut kiosk = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            true,
            ThemeId::ShunyaDark,
        );
        kiosk.attach_daemon(dir.clone());
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::QueryMap(MapRpcRequest {
                    query: "auth".to_owned(),
                    max_depth: 2,
                }))
                .is_ok()
        );
        assert!(
            kiosk
                .dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                    topic: "Read only".to_owned(),
                    epic: None,
                    budget_micro_usd: None,
                    max_rounds: None,
                    dry_run: true,
                    council: false,
                    batch: None,
                }))
                .is_ok()
        );
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::ProposePlan(PlanProposeRequest {
                topic: "Mutating".to_owned(),
                epic: None,
                budget_micro_usd: None,
                max_rounds: None,
                dry_run: false,
                council: false,
                batch: None,
            })),
            Err(SurfaceError::TvKioskReadOnly)
        ));
        assert!(matches!(
            kiosk.apply_active_proposal(None),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        // Live DispatchWork and StartLoop plus TV kiosk read-only enforcement.
        let wd_req = srx_proto::WorkDispatchRequest {
            manifest: srx_proto::WorkDispatchManifest {
                epic_key: "e-ui".to_owned(),
                tasks: vec![srx_proto::WorkTaskSpec {
                    key: "t-ui".to_owned(),
                    depends_on: vec![],
                    owned_globs: vec!["crates/srx-ui/**".to_owned()],
                    verify_cmd: "cargo test -p srx-ui".to_owned(),
                }],
                max_concurrency: 2,
                budget_micro_usd: 500_000,
            },
            dry_run: false,
            preset: Some("balanced".to_owned()),
        };
        let wd_res = shell
            .dispatch_live_action(DesktopLiveAction::DispatchWork(wd_req.clone()))
            .unwrap_or_else(|e| panic!("dispatch work failed: {e}"));
        assert!(matches!(
            wd_res,
            DesktopLiveResult::WorkDispatched(r) if r.valid && r.waves.len() == 1
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::DispatchWork(wd_req)),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        // Read-only WorktreeDiff succeeds on both desktop and TV kiosk shells.
        let diff_req = WorktreeDiffReq {
            id: "wt-1".to_owned(),
            cached: false,
        };
        assert!(matches!(
            shell.dispatch_live_action(DesktopLiveAction::WorktreeDiff(diff_req.clone())),
            Ok(DesktopLiveResult::WorktreeDiff(r)) if r.diff_utf8.contains("+new_daemon_line") && !r.truncated
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::WorktreeDiff(diff_req)),
            Ok(DesktopLiveResult::WorktreeDiff(r)) if r.diff_utf8.contains("+new_daemon_line")
        ));

        // Read-only TV kiosk can subscribe to live swarm push events.
        let sub_res = kiosk
            .dispatch_live_action(DesktopLiveAction::SubscribeSwarmEvents(
                srx_proto::SwarmEventSubscribeRequest {
                    run_id: None,
                    max_events: 1,
                },
            ))
            .unwrap_or_else(|e| panic!("kiosk subscribe failed: {e}"));
        match sub_res {
            DesktopLiveResult::SwarmEvents(events) => {
                assert_eq!(events.len(), 1);
                for ev in events {
                    kiosk.apply_swarm_push(ev);
                }
            }
            other => panic!("expected SwarmEvents, got {other:?}"),
        }
        assert_eq!(kiosk.swarm_events.len(), 1);
        assert_eq!(kiosk.swarm_events[0].kind, "work_task_done");

        let lp_req = srx_proto::LoopStartRequest {
            task_key: "t-ui".to_owned(),
            config: srx_proto::LoopConfigDto {
                verify_cmd: "cargo test -p srx-ui".to_owned(),
                max_generations: 10,
                max_attempts_per_generation: 3,
                max_stalls: 3,
                task_usd_cap_micros: 500_000,
            },
            dry_run: false,
            preset: Some("local-airgap".to_owned()),
        };
        let lp_res = shell
            .dispatch_live_action(DesktopLiveAction::StartLoop(lp_req.clone()))
            .unwrap_or_else(|e| panic!("start loop failed: {e}"));
        assert!(matches!(
            lp_res,
            DesktopLiveResult::LoopStarted(r) if r.accepted && r.generation == 1
        ));
        assert!(matches!(
            kiosk.dispatch_live_action(DesktopLiveAction::StartLoop(lp_req)),
            Err(SurfaceError::TvKioskReadOnly)
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_streams_incremental_pty_output_and_clears_without_replay() {
        use srx_ui::gpui_app::SharbhDesktopView;

        let dir = temp_dir("gs");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.terminal_drawer_open = true;
        assert!(view.spawn_shell_session().is_ok());
        assert_eq!(view.selected_session.as_deref(), Some("sess-1"));
        assert_eq!(view.stream_interval_ms(), Some(50));

        assert!(
            view.send_session_input("echo SHARBH_STREAM_OK\n".to_owned())
                .is_ok()
        );
        assert!(view.active_session_text().contains("SHARBH_STREAM_OK"));
        let cursor_after_first = *view.session_cursors.get("sess-1").unwrap_or(&0);
        assert!(cursor_after_first >= 1);

        // No new output past cursor -> poll returns Ok(false).
        assert_eq!(view.poll_selected_session_incremental(), Ok(false));

        // Clear scrollback without rewinding cursor -> cleared lines must not replay.
        view.clear_selected_session_output();
        assert!(view.active_session_text().is_empty());
        assert_eq!(view.poll_selected_session_incremental(), Ok(false));
        assert!(view.active_session_text().is_empty());

        // Subsequent write advances cursor strictly and appends only new output.
        assert!(view.send_session_input("SECOND_LINE\n".to_owned()).is_ok());
        let cursor_after_second = *view.session_cursors.get("sess-1").unwrap_or(&0);
        assert!(cursor_after_second > cursor_after_first);
        assert!(!view.active_session_text().contains("SHARBH_STREAM_OK"));
        assert!(view.active_session_text().contains("SECOND_LINE"));

        // Pause streaming drops interval to None.
        assert!(!view.toggle_streaming());
        assert_eq!(view.stream_interval_ms(), None);

        assert!(view.kill_selected_session().is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_proposes_applies_and_queries_map_over_live_ipc() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gp");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Proposals);

        assert!(view.query_workspace_map("src".to_owned()).is_ok());
        let map = view
            .last_map
            .as_ref()
            .unwrap_or_else(|| panic!("expected /map snapshot"));
        assert!(map.total_scanned > 0);
        assert!(!map.nodes.is_empty());

        assert!(
            view.propose_plan_dry_run("gpui-ipc-test".to_owned())
                .is_ok()
        );
        assert!(view.shell.proposal_review.is_some());

        assert!(view.apply_active_proposal().is_ok());
        assert!(view.shell.proposal_review.is_none());

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert!(kiosk.query_workspace_map("src".to_owned()).is_ok());
        assert!(kiosk.propose_plan_dry_run("kiosk-dry".to_owned()).is_ok());
        assert!(kiosk.shell.proposal_review.is_some());
        assert_eq!(
            kiosk.apply_active_proposal(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert!(kiosk.shell.proposal_review.is_some());
        kiosk.discard_active_proposal();
        assert!(kiosk.shell.proposal_review.is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_worktree_runs_and_live_git_diff_hunks() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};
        use std::process::Command;

        let dir = temp_dir("gl");
        let repo = temp_dir("gr");
        let run_git = |args: &[&str]| {
            let status = Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .status()
                .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
            assert!(status.success(), "git {args:?} failed");
        };
        run_git(&["init"]);
        run_git(&["config", "user.name", "Sharbh Test"]);
        run_git(&["config", "user.email", "test@sharbh.dev"]);

        let base_lines: Vec<String> = (1..=20).map(|i| format!("line-{i:02}")).collect();
        let base_content = format!("{}\n", base_lines.join("\n"));
        let sample_path = repo.join("sample.txt");
        std::fs::write(&sample_path, &base_content).unwrap_or_else(|e| panic!("write: {e}"));
        run_git(&["add", "sample.txt"]);
        run_git(&["commit", "-m", "init"]);

        spawn_mock_daemon_with_worktree(dir.clone(), repo.to_string_lossy().into_owned());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        assert_eq!(view.selected_worktree.as_deref(), Some("wt-1"));

        // Worktree lifecycle: create -> select -> transition Kanban states -> remove.
        assert!(view.create_quick_worktree().is_ok());
        assert_eq!(view.selected_worktree.as_deref(), Some("wt-2"));
        assert!(
            view.update_worktree_card_state("wt-2".to_owned(), WorktreeCardState::InProgress)
                .is_ok()
        );
        assert!(
            view.update_worktree_card_state("wt-2".to_owned(), WorktreeCardState::InReview)
                .is_ok()
        );
        assert!(
            view.update_worktree_card_state("wt-2".to_owned(), WorktreeCardState::Completed)
                .is_ok()
        );
        assert!(
            view.shell
                .live_state()
                .worktrees
                .iter()
                .any(|w| w.id == "wt-2" && w.card_state == WorktreeCardState::Completed)
        );
        assert!(view.remove_selected_worktree(false).is_ok());
        assert!(
            !view
                .shell
                .live_state()
                .worktrees
                .iter()
                .any(|w| w.id == "wt-2")
        );

        // Run lifecycle: start -> active -> stop -> stopped.
        let run = view
            .start_run(Some("wave-ui".to_owned()))
            .unwrap_or_else(|e| panic!("start_run: {e}"));
        assert_eq!(run.status, "active");
        let stopped = view
            .stop_selected_run()
            .unwrap_or_else(|e| panic!("stop_selected_run: {e}"))
            .unwrap_or_else(|| panic!("expected stopped run"));
        assert_eq!(stopped.status, "stopped");
        assert!(
            view.shell
                .live_state()
                .runs
                .iter()
                .any(|r| r.id == run.id && r.status == "stopped")
        );

        // TV kiosk read-only blocks all mutating worktree/run/hunk calls.
        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(
            kiosk.create_quick_worktree(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.update_worktree_card_state("wt-1".to_owned(), WorktreeCardState::Completed),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.remove_selected_worktree(false),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(kiosk.start_run(None), Err(SurfaceError::TvKioskReadOnly));
        assert_eq!(
            kiosk.stop_run(run.id.clone()),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.reject_selected_hunk(),
            Err(SurfaceError::TvKioskReadOnly)
        );

        // Switch back to real Git worktree and test live stage + single hunk reject.
        let _ = view.open_tool(srx_kit::ToolId::Review);
        view.select_worktree("wt-1".to_owned());
        let mut lines = base_lines.clone();
        lines[1] = "line-02-staged".to_owned();
        lines[18] = "line-19-rejected".to_owned();
        std::fs::write(&sample_path, format!("{}\n", lines.join("\n")))
            .unwrap_or_else(|e| panic!("write: {e}"));
        let count = view
            .load_selected_worktree_diff()
            .unwrap_or_else(|e| panic!("load diff: {e}"));
        assert_eq!(count, 2);

        assert!(view.accept_selected_hunk().is_ok());
        assert_eq!(view.shell.diff_review.hunks.len(), 1);
        let cached = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["diff", "--cached"])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap_or_else(|e| panic!("git diff --cached: {e}"));
        let cached_str = String::from_utf8_lossy(&cached.stdout);
        assert!(cached_str.contains("+line-02-staged"));

        assert!(view.reject_selected_hunk().is_ok());
        let after_reject = std::fs::read_to_string(&sample_path)
            .unwrap_or_else(|e| panic!("read sample.txt: {e}"));
        assert!(after_reject.contains("line-19\n"));
        assert!(!after_reject.contains("line-19-rejected"));

        // Reset index and test reject_all_agent_hunks (preserving human edit) + undo_reject_all.
        run_git(&["reset", "--hard", "HEAD"]);
        let mut lines2 = base_lines;
        lines2[4] = "line-05-agent".to_owned();
        lines2[14] = "line-15-human".to_owned();
        std::fs::write(&sample_path, format!("{}\n", lines2.join("\n")))
            .unwrap_or_else(|e| panic!("write: {e}"));
        let count2 = view
            .load_selected_worktree_diff()
            .unwrap_or_else(|e| panic!("load diff 2: {e}"));
        assert_eq!(count2, 2);
        view.shell.diff_review.hunks[1].is_human_edit = true;

        // Direct single-hunk reject on human edit is refused (INV-SURF-17).
        view.select_next_hunk();
        assert!(view.reject_selected_hunk().is_err());

        assert!(view.reject_all_agent_hunks().is_ok());
        assert_eq!(view.shell.diff_review.hunks.len(), 1);
        assert!(view.shell.diff_review.hunks[0].is_human_edit);
        let after_reject_all = std::fs::read_to_string(&sample_path)
            .unwrap_or_else(|e| panic!("read sample.txt: {e}"));
        assert!(after_reject_all.contains("line-05\n"));
        assert!(!after_reject_all.contains("line-05-agent"));
        assert!(after_reject_all.contains("line-15-human"));

        assert!(view.undo_reject_all().is_ok());
        assert_eq!(view.shell.diff_review.hunks.len(), 2);
        let after_undo = std::fs::read_to_string(&sample_path)
            .unwrap_or_else(|e| panic!("read sample.txt: {e}"));
        assert!(after_undo.contains("line-05-agent"));
        assert!(after_undo.contains("line-15-human"));

        let _ = std::fs::remove_dir_all(&repo);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_dispatches_swarm_work_loop_council_and_blocks_kiosk_mutations() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gsw");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Proposals);

        let plan_summary = view
            .dispatch_swarm_slash("/hyperplan --dry-run --council desktop-council")
            .unwrap_or_else(|e| panic!("hyperplan --council: {e}"));
        assert!(plan_summary.contains("council=true"));
        assert!(view.shell.proposal_review.is_some());

        let review_summary = view
            .dispatch_swarm_slash("/plan-review")
            .unwrap_or_else(|e| panic!("plan-review: {e}"));
        assert!(!review_summary.trim().is_empty());

        assert!(view.dispatch_swarm_slash("/map auth").is_ok());
        assert!(view.last_map.is_some());

        assert!(
            view.dispatch_swarm_slash(
                "/work --epic e-ui --verify cargo_test --preset balanced t-ui"
            )
            .is_ok()
        );
        let work = view
            .last_work_dispatch
            .as_ref()
            .unwrap_or_else(|| panic!("expected work dispatch response"));
        assert!(work.valid);
        assert!(!work.dry_run);
        assert_eq!(work.waves, vec![vec!["t-ui".to_owned()]]);

        assert!(
            view.dispatch_swarm_slash(
                "/loop --verify cargo_test --max-rounds 4 --preset local-airgap t-ui"
            )
            .is_ok()
        );
        let lp = view
            .last_loop_start
            .as_ref()
            .unwrap_or_else(|| panic!("expected loop start response"));
        assert!(lp.accepted);
        assert!(!lp.dry_run);
        assert_eq!(lp.generation, 1);
        assert_eq!(lp.max_generations, 4);
        assert_eq!(lp.task_key, "t-ui");

        assert!(view.dispatch_swarm_slash("/goal --dry-run t-goal").is_ok());
        let goal = view
            .last_loop_start
            .as_ref()
            .unwrap_or_else(|| panic!("expected goal loop response"));
        assert!(goal.dry_run);
        assert_eq!(goal.task_key, "t-goal");

        assert!(
            view.dispatch_swarm_slash("/work --autonomy full t-bad")
                .is_err()
        );

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(
            kiosk.dispatch_swarm_slash("/work --epic e-ui t-ui"),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.dispatch_swarm_slash("/loop --verify cargo_test t-ui"),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert!(
            kiosk
                .dispatch_swarm_slash("/work --dry-run --epic e-ui t-ui")
                .is_ok()
        );
        assert!(kiosk.dispatch_swarm_slash("/goal --dry-run t-goal").is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_loads_worktree_diff_and_staged_diff_over_live_ipc() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gwtd");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        let _ = view.open_tool(srx_kit::ToolId::Review);

        let unstaged = view
            .load_selected_worktree_diff_via_daemon(false)
            .unwrap_or_else(|e| panic!("daemon diff: {e}"));
        assert_eq!(unstaged, 1);
        assert_eq!(view.shell.diff_review.hunks[0].path, "src/daemon_diff.rs");
        assert!(
            view.shell.diff_review.hunks[0]
                .text
                .contains("+new_daemon_line")
        );

        let staged = view
            .load_selected_worktree_diff_via_daemon(true)
            .unwrap_or_else(|e| panic!("staged diff: {e}"));
        assert_eq!(staged, 1);
        assert_eq!(view.shell.diff_review.hunks[0].path, "src/staged_diff.rs");
        assert!(
            view.shell.diff_review.hunks[0]
                .text
                .contains("+new_staged_line")
        );

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.load_selected_worktree_diff_via_daemon(false), Ok(1));
        assert_eq!(kiosk.load_selected_worktree_diff_via_daemon(true), Ok(1));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_loads_and_lays_out_mermaid_plan_roadmap() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("grmap");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Roadmap);
        assert_eq!(view.active_stage_overlay, Some(MainStageOverlay::Roadmap));

        let count = view
            .load_plan_graph()
            .unwrap_or_else(|e| panic!("load plan graph: {e}"));
        assert_eq!(count, 3);
        assert_eq!(view.shell.plan_board.edges.len(), 2);
        let layout = view
            .plan_layout
            .as_ref()
            .unwrap_or_else(|| panic!("expected plan layout"));
        assert_eq!(layout.cycle_edges, 0);
        assert_eq!(layout.nodes[0].layer, 0);
        assert_eq!(layout.nodes[1].layer, 1);
        assert_eq!(layout.nodes[2].layer, 2);
        assert!(view.toggle_plan_direction());
        assert!(!view.toggle_plan_direction());

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.load_plan_graph(), Ok(3));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_polls_worker_diagnostics_and_probes_over_live_ipc() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gwd");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Report);

        assert!(view.refresh_worker_diagnostics().is_ok());
        assert_eq!(view.last_index_status.as_ref().map(|r| r.chunks), Some(128));
        assert_eq!(
            view.last_verify_status
                .as_ref()
                .map(|r| r.advisory_db_present),
            Some(true)
        );
        assert_eq!(
            view.last_relay_status.as_ref().map(|r| r.paired_devices),
            Some(1)
        );

        let st = view
            .run_verify_self_test()
            .unwrap_or_else(|e| panic!("verify self-test: {e}"));
        assert!(st.ok);
        let probe = view
            .run_relay_probe()
            .unwrap_or_else(|e| panic!("relay probe: {e}"));
        assert!(probe.ok);
        assert_eq!(probe.egress_tier, EgressTier::AirgapLocal);
        assert_eq!(
            view.last_mcp_status.as_ref().map(|m| m.healthy_count),
            Some(1)
        );
        assert_eq!(
            view.last_mcp_status.as_ref().map(|m| m.total_tools),
            Some(1)
        );
        let mcp_probe = view
            .run_mcp_probe(None)
            .unwrap_or_else(|e| panic!("mcp probe: {e}"));
        assert!(mcp_probe.ok);
        assert_eq!(mcp_probe.tools.len(), 1);

        let granted = view
            .grant_mcp_tool(srx_proto::McpGrantReq {
                session_id: "desktop-session".to_owned(),
                server_id: "demo-mcp".to_owned(),
                tool_name: "echo_tool".to_owned(),
                max_risk: Some(ActionRisk::ReadOnly),
                ttl_secs: Some(60),
            })
            .unwrap_or_else(|e| panic!("mcp grant: {e}"));
        assert_eq!(granted.tool_name, "echo_tool");
        assert_eq!(view.last_mcp_grants.len(), 1);

        let called = view
            .call_mcp_tool(srx_proto::McpCallReq {
                session_id: "desktop-session".to_owned(),
                server_id: "demo-mcp".to_owned(),
                tool_name: "echo_tool".to_owned(),
                arguments_json: Some("{}".to_owned()),
                agent_mode: Some("build".to_owned()),
                action_risk: None,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                human_approved: false,
                expected_schema_digest_hex: None,
            })
            .unwrap_or_else(|e| panic!("mcp call: {e}"));
        assert!(called.ok);
        assert!(!called.result_json.contains("sk-1234567890abcdefghijklmnop"));
        assert!(view.last_mcp_call.is_some());

        let revoked = view
            .revoke_mcp_tool(srx_proto::McpRevokeReq {
                session_id: "desktop-session".to_owned(),
                server_id: Some("demo-mcp".to_owned()),
                tool_name: Some("echo_tool".to_owned()),
            })
            .unwrap_or_else(|e| panic!("mcp revoke: {e}"));
        assert_eq!(revoked.revoked_count, 1);

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert!(kiosk.refresh_worker_diagnostics().is_ok());
        assert!(kiosk.refresh_mcp_grants(None, None).is_ok());
        assert!(kiosk.run_verify_self_test().is_ok());
        assert!(kiosk.run_relay_probe().is_ok());
        assert!(kiosk.run_mcp_probe(None).is_err());
        assert!(
            kiosk
                .grant_mcp_tool(srx_proto::McpGrantReq {
                    session_id: "desktop-session".to_owned(),
                    server_id: "demo-mcp".to_owned(),
                    tool_name: "echo_tool".to_owned(),
                    max_risk: None,
                    ttl_secs: None,
                })
                .is_err()
        );
        assert!(
            kiosk
                .call_mcp_tool(srx_proto::McpCallReq {
                    session_id: "desktop-session".to_owned(),
                    server_id: "demo-mcp".to_owned(),
                    tool_name: "echo_tool".to_owned(),
                    arguments_json: Some("{}".to_owned()),
                    agent_mode: None,
                    action_risk: None,
                    tainted_by_untrusted_read: false,
                    action_consumes_tainted_input: false,
                    human_approved: false,
                    expected_schema_digest_hex: None,
                })
                .is_err()
        );
        assert!(
            kiosk
                .revoke_mcp_tool(srx_proto::McpRevokeReq {
                    session_id: "desktop-session".to_owned(),
                    server_id: None,
                    tool_name: None,
                })
                .is_err()
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_polls_live_swarm_push_events_and_allows_kiosk_read() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gse");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Proposals);

        assert_eq!(view.poll_swarm_events(8), Ok(1));
        assert_eq!(view.shell.swarm_events.len(), 1);
        let ev = &view.shell.swarm_events[0];
        assert_eq!(ev.kind, "work_task_done");
        assert_eq!(ev.task_key, "t-ui");
        assert_eq!(ev.status, "passed");

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.poll_swarm_events(8), Ok(1));
        assert_eq!(kiosk.shell.swarm_events.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_creates_transitions_and_edits_plan_dependencies_with_kiosk_guard() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gpmut");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Roadmap);
        assert_eq!(view.load_plan_graph(), Ok(3));
        assert_eq!(view.plan_items.len(), 3);

        let created = view
            .create_plan_task("t-delta".to_owned(), "Delta task".to_owned())
            .unwrap_or_else(|e| panic!("create task: {e}"));
        assert_eq!(created.key, "t-delta");
        assert_eq!(view.selected_plan_key.as_deref(), Some("t-delta"));

        let updated = view
            .set_plan_task_status("t-delta".to_owned(), "in_progress")
            .unwrap_or_else(|e| panic!("set status: {e}"));
        assert_eq!(updated.status, "in_progress");

        let with_dep = view
            .add_plan_dependency("t-delta".to_owned(), "t-alpha".to_owned())
            .unwrap_or_else(|e| panic!("add dep: {e}"));
        assert_eq!(with_dep.depends_on, vec!["t-alpha".to_owned()]);

        let no_dep = view
            .remove_plan_dependency("t-delta".to_owned(), "t-alpha".to_owned())
            .unwrap_or_else(|e| panic!("remove dep: {e}"));
        assert!(no_dep.depends_on.is_empty());

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.load_plan_graph(), Ok(4));
        assert_eq!(
            kiosk.create_quick_plan_task(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.set_plan_task_status("t-alpha".to_owned(), "todo"),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.add_plan_dependency("t-delta".to_owned(), "t-alpha".to_owned()),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.remove_plan_dependency("t-beta".to_owned(), "t-alpha".to_owned()),
            Err(SurfaceError::TvKioskReadOnly)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_auto_refreshes_roadmap_on_live_plan_push_events_and_deduplicates() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gpau");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Roadmap);

        // First poll receives seeded seq=1; immediate second poll deduplicates to 0.
        assert_eq!(view.poll_swarm_events(8), Ok(1));
        assert_eq!(view.poll_swarm_events(8), Ok(0));
        assert_eq!(view.shell.swarm_events.len(), 1);
        assert!(view.plan_mermaid.is_none());

        // Mutate from a separate operator view, then poll from a TV kiosk view.
        let mut operator =
            SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        let created = operator
            .create_plan_task("t-live-sync".to_owned(), "Live sync task".to_owned())
            .unwrap_or_else(|e| panic!("operator create: {e}"));
        assert_eq!(created.key, "t-live-sync");

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.poll_swarm_events(8), Ok(2));
        assert_eq!(kiosk.shell.swarm_events.len(), 2);
        assert!(
            kiosk
                .plan_items
                .iter()
                .any(|item| item.key == "t-live-sync"),
            "expected kiosk roadmap to auto-refresh on plan_task_created"
        );
        assert!(
            kiosk
                .plan_mermaid
                .as_deref()
                .is_some_and(|m| m.contains("t_live_sync")),
            "expected kiosk mermaid DAG to include new task"
        );
        // Re-polling deduplicates cleanly.
        assert_eq!(kiosk.poll_swarm_events(8), Ok(0));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_previews_edits_and_deletes_plan_tasks_with_kiosk_guard() {
        use srx_ui::gpui_app::{MainStageOverlay, SharbhDesktopView};

        let dir = temp_dir("gped");
        spawn_mock_daemon(dir.clone());

        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        view.open_stage_overlay(MainStageOverlay::Roadmap);
        assert_eq!(view.load_plan_graph(), Ok(3));

        view.select_plan_item("t-gamma".to_owned());
        assert!(
            view.selected_plan_detail
                .as_ref()
                .is_some_and(|d| d.body_markdown.contains("Mock Markdown body."))
        );

        let edited = view
            .update_plan_task(
                "t-gamma".to_owned(),
                Some("Gamma Renamed".to_owned()),
                Some("p0".to_owned()),
                Some("# Edited\nNew body.".to_owned()),
            )
            .unwrap_or_else(|e| panic!("edit task: {e}"));
        assert_eq!(edited.title, "Gamma Renamed");
        assert_eq!(edited.priority, "p0");

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(kiosk.load_plan_graph(), Ok(3));
        kiosk.select_plan_item("t-gamma".to_owned());
        assert!(kiosk.selected_plan_detail.is_some());
        assert_eq!(
            kiosk.update_plan_task("t-gamma".to_owned(), Some("No".to_owned()), None, None),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            kiosk.delete_plan_task("t-gamma".to_owned()),
            Err(SurfaceError::TvKioskReadOnly)
        );

        let deleted = view
            .delete_plan_task("t-gamma".to_owned())
            .unwrap_or_else(|e| panic!("delete task: {e}"));
        assert_eq!(deleted.key, "t-gamma");
        assert!(!view.plan_items.iter().any(|i| i.key == "t-gamma"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "gpui-native")]
    #[test]
    fn gpui_view_resizes_pty_session_over_live_ipc_and_blocks_kiosk() {
        use srx_ui::gpui_app::SharbhDesktopView;
        use srx_ui::{MIN_TERM_COLS, MIN_TERM_ROWS};

        let dir = temp_dir("ui-live-resize");
        spawn_mock_daemon(dir.clone());
        let mut view = SharbhDesktopView::new(Some(dir.clone()), false, ThemeId::SharbhDark, false);
        assert!(view.shell.sync_daemon().is_ok());
        assert!(view.spawn_shell_session().is_ok());

        assert!(view.resize_selected_session(140, 42).is_ok());
        let emu = view
            .terminal_emulators
            .get("sess-1")
            .unwrap_or_else(|| panic!("expected sess-1 emulator"));
        assert_eq!(emu.cols(), 140);
        assert_eq!(emu.rows(), 42);
        assert!(view.shell.sync_daemon().is_ok());
        let info = view
            .shell
            .live_state()
            .sessions
            .iter()
            .find(|s| s.session_id == "sess-1")
            .unwrap_or_else(|| panic!("expected sess-1 in live_state"));
        assert_eq!(info.cols, 140);
        assert_eq!(info.rows, 42);

        // Below-minimum sizes clamp cleanly to MIN_TERM_COLS / MIN_TERM_ROWS.
        assert!(view.resize_selected_session(5, 2).is_ok());
        let emu = view
            .terminal_emulators
            .get("sess-1")
            .unwrap_or_else(|| panic!("expected sess-1 emulator"));
        assert_eq!(emu.cols(), MIN_TERM_COLS);
        assert_eq!(emu.rows(), MIN_TERM_ROWS);

        let mut kiosk = SharbhDesktopView::new(Some(dir.clone()), true, ThemeId::SharbhDark, false);
        assert_eq!(
            kiosk.resize_selected_session(100, 30),
            Err(SurfaceError::TvKioskReadOnly)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn desktop_shell_polls_live_ui_pressure_push_over_uds() {
        let dir = temp_dir("ui-live-pressure");
        spawn_mock_daemon(dir.clone());
        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());
        let applied = shell
            .poll_ui_pressure(std::time::Duration::from_millis(200), 1_000)
            .unwrap_or_else(|e| panic!("poll_ui_pressure failed: {e}"));
        assert_eq!(applied, 1);
        assert_eq!(shell.last_ui_pressure.as_ref().map(|p| p.seq), Some(1));
        assert_eq!(
            shell.morph_engine.active_profile(),
            srx_proto::FidelityProfile::Flat
        );
        // Re-polling the identical seq=1 push is deduplicated.
        let dup = shell
            .poll_ui_pressure(std::time::Duration::from_millis(200), 1_100)
            .unwrap_or_else(|e| panic!("second poll failed: {e}"));
        assert_eq!(dup, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn desktop_shell_reports_live_ui_effects_yield_ack_over_uds() {
        let dir = temp_dir("ui-live-effects-yield");
        spawn_mock_daemon(dir.clone());
        let mut shell = DesktopShell::new(
            Box::new(HeadlessDesktopBackend::default()),
            false,
            ThemeId::SharbhDark,
        );
        shell.attach_daemon(dir.clone());
        shell.offscreen_targets.allocate(8 * 1024 * 1024);

        let req = srx_proto::UiEffectsYieldRequest {
            seq: 5,
            reclaim_offscreen_targets: true,
            reason: "llm_vram_pressure".to_owned(),
        };
        let ack = shell
            .report_ui_effects_yield(&req, 2_000)
            .unwrap_or_else(|e| panic!("report_ui_effects_yield failed: {e}"));
        assert_eq!(ack.seq, 5);
        assert_eq!(ack.reclaimed_bytes, 8 * 1024 * 1024);
        assert_eq!(ack.active_profile, srx_proto::FidelityProfile::Flat);
        assert!(ack.effects_paused);
        assert_eq!(shell.offscreen_targets.allocated_bytes(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
