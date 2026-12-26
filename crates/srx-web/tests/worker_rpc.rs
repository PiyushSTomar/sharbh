//! Integration tests for live `srx-index`, `srx-verify`, and `srx-relay` worker RPCs on `srx-web`.

#[cfg(unix)]
mod unix_worker_rpc_tests {
    use serde_json::Value;
    use srx_proto::{
        ActionRisk, CMD_APPROVAL_LIST, CMD_INDEX_STATUS, CMD_MCP_CALL, CMD_MCP_GRANT,
        CMD_MCP_GRANTS_LIST, CMD_MCP_PROBE, CMD_MCP_REVOKE, CMD_MCP_STATUS, CMD_PING,
        CMD_RELAY_PROBE, CMD_RELAY_STATUS, CMD_RUN_LIST, CMD_SESSION_LIST, CMD_VERIFY_SELF_TEST,
        CMD_VERIFY_STATUS, CMD_WORKTREE_LIST, EgressTier, FrameFlags, IndexStatusResp,
        KIND_SERVER_HELLO, LoopStartResponse, McpCallResp, McpGrantDto, McpGrantsListResp,
        McpProbeResp, McpRevokeResp, McpServerStatusDto, McpStatusResp, McpToolStubDto,
        PlanGetResponse, PlanListItem, ProtoVersion, RelayProbeResp, RelayStatusResp, RpcEnvelope,
        SocketPlane, StreamSeqTracker, SwarmPushEvent, TrustRank, VerifySelfTestResp,
        VerifyStatusResp, WorkDispatchResponse, WorkTaskExecutionDto, read_wire_frame, rpc_kind,
        write_wire_frame,
    };
    use srx_web::{WebSecurityConfig, WebServer, query_daemon_snapshot};
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

    struct RawResp {
        status: u16,
        head: String,
        body: String,
    }

    fn send_http(
        addr: SocketAddr,
        method: &str,
        path: &str,
        extra_headers: &[(&str, &str)],
        body: &str,
    ) -> RawResp {
        let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
        let mut req = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n",
            body.len()
        );
        for (k, v) in extra_headers {
            req.push_str(k);
            req.push_str(": ");
            req.push_str(v);
            req.push_str("\r\n");
        }
        req.push_str("\r\n");
        req.push_str(body);
        stream
            .write_all(req.as_bytes())
            .unwrap_or_else(|e| panic!("write failed: {e}"));
        let mut raw = String::new();
        stream
            .read_to_string(&mut raw)
            .unwrap_or_else(|e| panic!("read failed: {e}"));
        let (head, body_part) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        RawResp {
            status,
            head: head.to_owned(),
            body: body_part.to_owned(),
        }
    }

    fn spawn_one_shot(server: Arc<WebServer>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let _ = server.serve_once();
        })
    }

    fn url_encode(raw: &str) -> String {
        let mut out = String::new();
        for b in raw.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(b as char);
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    }

    fn extract_form_token(html: &str) -> String {
        let marker = "name=\"session_token\" value=\"";
        let start = html
            .find(marker)
            .map(|i| i + marker.len())
            .unwrap_or_else(|| panic!("missing session token in html"));
        let end = html[start..].find('"').map(|i| start + i).unwrap_or(start);
        html[start..end].to_owned()
    }

    fn spawn_mock_srxd(state_dir: PathBuf) {
        let sock_path = state_dir.join("client.sock");
        let _ = fs::remove_file(&sock_path);
        let listener =
            UnixListener::bind(&sock_path).unwrap_or_else(|e| panic!("bind uds failed: {e}"));
        thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                thread::spawn(move || {
                    let mut stream = conn;
                    let mut rx = StreamSeqTracker::new();
                    if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                        return;
                    }
                    let mut hello_bytes = Vec::with_capacity(36);
                    hello_bytes.extend_from_slice(&[1, 0]);
                    hello_bytes.extend_from_slice(&[7u8; 32]);
                    hello_bytes.extend_from_slice(&[0, 0]);
                    let sh = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: KIND_SERVER_HELLO,
                        body_bytes: hello_bytes,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        0,
                        &sh,
                        true,
                    )
                    .is_err()
                    {
                        return;
                    }
                    if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                        return;
                    }
                    let mut tx_seq = 1u64;
                    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut rx) {
                        let body_bytes = match env.kind {
                            CMD_PING => b"{\"ok\":true}".to_vec(),
                            CMD_WORKTREE_LIST | CMD_RUN_LIST | CMD_APPROVAL_LIST
                            | CMD_SESSION_LIST => b"[]".to_vec(),
                            CMD_INDEX_STATUS => serde_json::to_vec(&IndexStatusResp {
                                worker_found: true,
                                db_present: true,
                                chunks: 7,
                                vecs: 7,
                                status_line: format!("ok token={FAKE_SECRET}"),
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_STATUS => serde_json::to_vec(&VerifyStatusResp {
                                worker_found: true,
                                worker_version: Some(format!("srx-verify 0.0.1 {FAKE_SECRET}")),
                                cache_db_present: true,
                                advisory_db_present: true,
                            })
                            .unwrap_or_default(),
                            CMD_RELAY_STATUS => serde_json::to_vec(&RelayStatusResp {
                                worker_found: true,
                                worker_version: Some(format!("srx-relay 0.0.1 {FAKE_SECRET}")),
                                egress_tier: EgressTier::AirgapLocal,
                                relay_allowed: false,
                                paired_devices: 2,
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_SELF_TEST => serde_json::to_vec(&VerifySelfTestResp {
                                ok: true,
                                worker_found: true,
                                summary: format!("self-test ok token={FAKE_SECRET}"),
                                elapsed_ms: 19,
                            })
                            .unwrap_or_default(),
                            CMD_RELAY_PROBE => serde_json::to_vec(&RelayProbeResp {
                                ok: true,
                                worker_found: true,
                                egress_tier: EgressTier::InternetRelay,
                                summary: format!("probe ok token={FAKE_SECRET}"),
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
                                    stderr_tail: Some(format!("stderr token={FAKE_SECRET}")),
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: format!("Echo token={FAKE_SECRET}"),
                                }],
                                last_diagnostic: Some(format!("mcp diag token={FAKE_SECRET}")),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_PROBE => serde_json::to_vec(&McpProbeResp {
                                ok: true,
                                protocol_version: "2025-03-26".to_owned(),
                                probed_count: 1,
                                healthy_count: 1,
                                total_tools: 1,
                                elapsed_ms: 8,
                                summary: format!("mcp probe ok token={FAKE_SECRET}"),
                                servers: vec![McpServerStatusDto {
                                    server_id: "demo-mcp".to_owned(),
                                    pinned: true,
                                    binary_present: true,
                                    lifecycle: "ok".to_owned(),
                                    tool_count: 1,
                                    last_probe_ok: Some(true),
                                    last_elapsed_ms: Some(8),
                                    last_error: None,
                                    stderr_tail: Some(format!("stderr token={FAKE_SECRET}")),
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: format!("Echo token={FAKE_SECRET}"),
                                }],
                            })
                            .unwrap_or_default(),
                            CMD_MCP_GRANT => serde_json::to_vec(&McpGrantDto {
                                session_id: "web-session".to_owned(),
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
                                    session_id: "web-session".to_owned(),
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
                                session_id: "web-session".to_owned(),
                                schema_digest_hex: "a".repeat(64),
                                tool_fingerprint_hex: "b".repeat(64),
                                trust_rank: TrustRank::ToolOutput,
                                policy_verdict: "Permit".to_owned(),
                                result_json: format!(r#"{{"msg":"ok token={FAKE_SECRET}"}}"#),
                                truncated: false,
                                redacted_secrets: 1,
                                elapsed_ms: 5,
                                error: None,
                                stderr_tail: Some(format!("stderr token={FAKE_SECRET}")),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_REVOKE => serde_json::to_vec(&McpRevokeResp {
                                revoked_count: 1,
                                remaining_grants: 0,
                            })
                            .unwrap_or_default(),
                            rpc_kind::PLAN_GET => serde_json::to_vec(&PlanGetResponse {
                                item: PlanListItem {
                                    key: "t-web".to_owned(),
                                    kind: "task".to_owned(),
                                    title: format!("Web task token={FAKE_SECRET}"),
                                    status: "todo".to_owned(),
                                    priority: "p1".to_owned(),
                                    epic: None,
                                    depends_on: Vec::new(),
                                    labels: Vec::new(),
                                    content_blake3_hex: "0".repeat(64),
                                },
                                body_markdown: format!("# Body\nSecret {FAKE_SECRET}"),
                                truncated: false,
                            })
                            .unwrap_or_default(),
                            rpc_kind::SWARM_WORK_DISPATCH => {
                                serde_json::to_vec(&WorkDispatchResponse {
                                    run_id: [1u8; 16],
                                    valid: true,
                                    dry_run: false,
                                    concurrency_cap: 1,
                                    low_memory_warning: false,
                                    waves: vec![vec!["t-web".to_owned()]],
                                    task_results: vec![WorkTaskExecutionDto {
                                        task_key: "t-web".to_owned(),
                                        wave_index: 0,
                                        passed: true,
                                        exit_code: 0,
                                        duration_ms: 4,
                                        summary: format!("work ok token={FAKE_SECRET}"),
                                    }],
                                    error: None,
                                })
                                .unwrap_or_default()
                            }
                            rpc_kind::SWARM_LOOP_START => serde_json::to_vec(&LoopStartResponse {
                                run_id: [2u8; 16],
                                session_id: [3u8; 16],
                                task_key: "t-loop".to_owned(),
                                generation: 1,
                                max_generations: 5,
                                max_attempts_per_generation: 3,
                                dry_run: false,
                                accepted: true,
                                converged: true,
                                ticks_executed: 1,
                                final_exit_code: Some(0),
                                status: "converged".to_owned(),
                                error: Some(format!("loop note token={FAKE_SECRET}")),
                            })
                            .unwrap_or_default(),
                            rpc_kind::SWARM_EVENT_SUBSCRIBE => {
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
                                    tx_seq,
                                    &ack,
                                    false,
                                )
                                .is_err()
                                {
                                    break;
                                }
                                tx_seq = tx_seq.saturating_add(1);
                                let push = RpcEnvelope {
                                    proto_version: ProtoVersion::CURRENT,
                                    kind: rpc_kind::SWARM_EVENT_PUSH,
                                    body_bytes: serde_json::to_vec(&SwarmPushEvent {
                                        seq: 1,
                                        run_id: [1u8; 16],
                                        kind: "work_task_done".to_owned(),
                                        task_key: "t-web".to_owned(),
                                        wave_index: 0,
                                        generation: 1,
                                        attempt: 0,
                                        status: "passed".to_owned(),
                                        exit_code: Some(0),
                                        summary: format!("push ok token={FAKE_SECRET}"),
                                        timestamp_ns: 1,
                                    })
                                    .unwrap_or_default(),
                                    ext_bytes: Vec::new(),
                                };
                                let _ = write_wire_frame(
                                    &mut stream,
                                    SocketPlane::Client,
                                    FrameFlags::empty(),
                                    tx_seq,
                                    &push,
                                    false,
                                );
                                tx_seq = tx_seq.saturating_add(1);
                                continue;
                            }
                            _ => b"{}".to_vec(),
                        };
                        let resp = RpcEnvelope {
                            proto_version: ProtoVersion::CURRENT,
                            kind: env.kind,
                            body_bytes,
                            ext_bytes: Vec::new(),
                        };
                        if write_wire_frame(
                            &mut stream,
                            SocketPlane::Client,
                            FrameFlags::RESPONSE,
                            tx_seq,
                            &resp,
                            false,
                        )
                        .is_err()
                        {
                            break;
                        }
                        tx_seq = tx_seq.saturating_add(1);
                    }
                });
            }
        });
    }

    #[test]
    fn web_worker_rpc_snapshot_redaction_and_operator_rbac() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let state_dir = std::env::temp_dir().join(format!("sx-wb-w-{nanos}"));
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
        spawn_mock_srxd(state_dir.clone());

        // Direct snapshot query populates all three worker statuses and redacts secrets.
        let snap = query_daemon_snapshot(Some(&state_dir));
        assert!(snap.connected);
        let idx = snap
            .index_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing index_status"));
        assert!(idx.worker_found && idx.db_present);
        assert_eq!(idx.chunks, 7);
        assert!(!idx.status_line.contains(FAKE_SECRET));

        let vst = snap
            .verify_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing verify_status"));
        assert!(vst.worker_found && vst.cache_db_present && vst.advisory_db_present);
        assert!(
            !vst.worker_version
                .as_deref()
                .unwrap_or("")
                .contains(FAKE_SECRET)
        );

        let rst = snap
            .relay_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing relay_status"));
        assert!(rst.worker_found);
        assert_eq!(rst.paired_devices, 2);
        assert!(
            !rst.worker_version
                .as_deref()
                .unwrap_or("")
                .contains(FAKE_SECRET)
        );

        // Bind WebServer backed by the mock srxd state directory.
        let server = Arc::new(
            WebServer::bind(WebSecurityConfig {
                bind: "127.0.0.1:0".to_owned(),
                state_dir: Some(state_dir.clone()),
                ..WebSecurityConfig::default()
            })
            .unwrap_or_else(|e| panic!("bind failed: {e}")),
        );
        let addr = server.local_addr();

        // Unauthenticated diagnostic POSTs fail with 401.
        for path in [
            "/api/v1/daemon/verify/self-test",
            "/api/v1/daemon/relay/probe",
            "/api/v1/daemon/mcp/probe",
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let resp = send_http(addr, "POST", path, &[], "");
            let _ = h.join();
            assert_eq!(resp.status, 401, "{path}: {}", resp.body);
        }

        // Pair an Operator session via /pair/local.
        let h = spawn_one_shot(Arc::clone(&server));
        let paired = send_http(addr, "POST", "/pair/local", &[], "");
        let _ = h.join();
        assert_eq!(paired.status, 200);
        assert!(paired.body.contains("Workers"));
        assert!(paired.body.contains("Run Verify Self-Test"));
        assert!(paired.body.contains("Probe Relay"));
        assert!(paired.body.contains("Probe MCP"));
        assert!(paired.body.contains("demo-mcp"));
        assert!(!paired.body.to_ascii_lowercase().contains("<script"));
        assert!(!paired.body.to_ascii_lowercase().contains("style=\""));
        assert!(!paired.body.contains(FAKE_SECRET));
        let op_tok = extract_form_token(&paired.body);
        let op_bearer = format!("Bearer {op_tok}");

        // GET /api/v1/daemon/snapshot returns redacted worker statuses.
        let h = spawn_one_shot(Arc::clone(&server));
        let snap_api = send_http(
            addr,
            "GET",
            "/api/v1/daemon/snapshot",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(snap_api.status, 200);
        assert!(!snap_api.body.contains(FAKE_SECRET));
        let snap_json: Value =
            serde_json::from_str(&snap_api.body).unwrap_or_else(|e| panic!("json: {e}"));
        assert_eq!(snap_json["index_status"]["chunks"], 7);
        assert_eq!(snap_json["verify_status"]["cache_db_present"], true);
        assert_eq!(snap_json["relay_status"]["paired_devices"], 2);

        // Operator REST POSTs run diagnostics and redact secrets.
        let h = spawn_one_shot(Arc::clone(&server));
        let vself = send_http(
            addr,
            "POST",
            "/api/v1/daemon/verify/self-test",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(vself.status, 200);
        assert!(!vself.body.contains(FAKE_SECRET));
        assert!(vself.body.contains("self-test ok"));

        let h = spawn_one_shot(Arc::clone(&server));
        let rprobe = send_http(
            addr,
            "POST",
            "/api/v1/daemon/relay/probe",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(rprobe.status, 200);
        assert!(!rprobe.body.contains(FAKE_SECRET));
        assert!(rprobe.body.contains("probe ok"));

        // Operator HTML form POSTs render alert-ok notices without leaking secrets.
        let form = format!("session_token={}&dir=", url_encode(&op_tok));
        let h = spawn_one_shot(Arc::clone(&server));
        let vself_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/verify/self-test",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &form,
        );
        let _ = h.join();
        assert_eq!(vself_html.status, 200);
        assert!(vself_html.body.contains("Workers"));
        assert!(vself_html.body.contains("alert-ok"));
        assert!(vself_html.body.contains("self-test ok"));
        assert!(!vself_html.body.contains(FAKE_SECRET));

        let h = spawn_one_shot(Arc::clone(&server));
        let rprobe_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/relay/probe",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &form,
        );
        let _ = h.join();
        assert_eq!(rprobe_html.status, 200);
        assert!(rprobe_html.body.contains("Workers"));
        assert!(rprobe_html.body.contains("alert-ok"));
        assert!(rprobe_html.body.contains("probe ok"));
        assert!(!rprobe_html.body.contains(FAKE_SECRET));

        // Invite and claim an Observer session; diagnostic POSTs must return 403.
        let h = spawn_one_shot(Arc::clone(&server));
        let inv = send_http(
            addr,
            "POST",
            "/api/v1/workspace/invite",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            r#"{"role":"Observer","ttl_secs":60}"#,
        );
        let _ = h.join();
        assert_eq!(inv.status, 200);
        let iv: Value = serde_json::from_str(&inv.body).unwrap_or_else(|e| panic!("inv json: {e}"));
        let handoff = iv["handoff_path"].as_str().unwrap_or("").to_owned();
        let h = spawn_one_shot(Arc::clone(&server));
        let obs_page = send_http(addr, "POST", &handoff, &[], "");
        let _ = h.join();
        assert_eq!(obs_page.status, 200);
        let obs_tok = extract_form_token(&obs_page.body);
        let obs_bearer = format!("Bearer {obs_tok}");

        for path in [
            "/api/v1/daemon/verify/self-test",
            "/api/v1/daemon/relay/probe",
            "/api/v1/daemon/mcp/probe",
            "/api/v1/daemon/swarm/work",
            "/api/v1/daemon/swarm/loop",
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let denied = send_http(addr, "POST", path, &[("Authorization", &obs_bearer)], "");
            let _ = h.join();
            assert_eq!(denied.status, 403, "{path}: {}", denied.body);
        }

        // Read-only MCP status and plan item preview work for Observer and Operator with redaction.
        for auth_hdr in [&obs_bearer, &op_bearer] {
            let h = spawn_one_shot(Arc::clone(&server));
            let mcp_st = send_http(
                addr,
                "GET",
                "/api/v1/daemon/mcp/status",
                &[("Authorization", auth_hdr)],
                "",
            );
            let _ = h.join();
            assert_eq!(mcp_st.status, 200, "{}", mcp_st.body);
            assert!(mcp_st.body.contains("2025-03-26"));
            assert!(!mcp_st.body.contains(FAKE_SECRET));

            let h = spawn_one_shot(Arc::clone(&server));
            let item = send_http(
                addr,
                "GET",
                "/api/v1/daemon/plan/item?key=t-web",
                &[("Authorization", auth_hdr)],
                "",
            );
            let _ = h.join();
            assert_eq!(item.status, 200, "{}", item.body);
            assert!(item.body.contains("# Body"));
            assert!(!item.body.contains(FAKE_SECRET));
        }

        // Operator MCP probe succeeds (REST and HTML form); Observer HTML form denied (403).
        let h = spawn_one_shot(Arc::clone(&server));
        let mcp_probe_api = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/probe",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(mcp_probe_api.status, 200, "{}", mcp_probe_api.body);
        assert!(mcp_probe_api.body.contains("mcp probe ok"));
        assert!(!mcp_probe_api.body.contains(FAKE_SECRET));

        let mcp_form_obs = format!("session_token={}&dir=", url_encode(&obs_tok));
        let h = spawn_one_shot(Arc::clone(&server));
        let mcp_obs_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/mcp/probe",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &mcp_form_obs,
        );
        let _ = h.join();
        assert_eq!(mcp_obs_html.status, 403);

        let mcp_form_op = format!("session_token={}&dir=", url_encode(&op_tok));
        let h = spawn_one_shot(Arc::clone(&server));
        let mcp_op_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/mcp/probe",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &mcp_form_op,
        );
        let _ = h.join();
        assert_eq!(mcp_op_html.status, 200);
        assert!(mcp_op_html.body.contains("alert-ok"));
        assert!(mcp_op_html.body.contains("MCP probe:"));
        assert!(!mcp_op_html.body.contains(FAKE_SECRET));
        assert!(!mcp_op_html.body.contains("<script"));
        assert!(!mcp_op_html.body.contains("style="));

        // MCP grants/grant/call/revoke REST API + HTML form routes + Observer 403 guards.
        let obs_bearer = format!("Bearer {obs_tok}");
        let h = spawn_one_shot(Arc::clone(&server));
        let grants_api = send_http(
            addr,
            "GET",
            "/api/v1/daemon/mcp/grants",
            &[("Authorization", &obs_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(grants_api.status, 200, "{}", grants_api.body);
        assert!(grants_api.body.contains("echo_tool"));

        for path in [
            "/api/v1/daemon/mcp/grant",
            "/api/v1/daemon/mcp/call",
            "/api/v1/daemon/mcp/revoke",
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let deny = send_http(addr, "POST", path, &[("Authorization", &obs_bearer)], "{}");
            let _ = h.join();
            assert_eq!(deny.status, 403, "expected 403 on {path}");
        }

        let grant_json =
            r#"{"session_id":"web-session","server_id":"demo-mcp","tool_name":"echo_tool"}"#;
        let h = spawn_one_shot(Arc::clone(&server));
        let grant_api = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/grant",
            &[("Authorization", &op_bearer)],
            grant_json,
        );
        let _ = h.join();
        assert_eq!(grant_api.status, 200, "{}", grant_api.body);
        assert!(grant_api.body.contains("web-session"));

        let h = spawn_one_shot(Arc::clone(&server));
        let call_api = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/call",
            &[("Authorization", &op_bearer)],
            grant_json,
        );
        let _ = h.join();
        assert_eq!(call_api.status, 200, "{}", call_api.body);
        assert!(call_api.body.contains("Permit"));
        assert!(!call_api.body.contains(FAKE_SECRET));

        let h = spawn_one_shot(Arc::clone(&server));
        let revoke_api = send_http(
            addr,
            "POST",
            "/api/v1/daemon/mcp/revoke",
            &[("Authorization", &op_bearer)],
            grant_json,
        );
        let _ = h.join();
        assert_eq!(revoke_api.status, 200, "{}", revoke_api.body);
        assert!(revoke_api.body.contains("\"revoked_count\":1"));

        let grant_form = format!(
            "session_token={}&dir=&session_id=web-session&server_id=demo-mcp&tool_name=echo_tool",
            url_encode(&op_tok)
        );
        for (path, expected_text) in [
            ("/workspace/daemon/mcp/grant", "Granted demo-mcp/echo_tool"),
            ("/workspace/daemon/mcp/call", "MCP call demo-mcp/echo_tool"),
            ("/workspace/daemon/mcp/revoke", "Revoked 1 grant(s)"),
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let res = send_http(
                addr,
                "POST",
                path,
                &[("Content-Type", "application/x-www-form-urlencoded")],
                &grant_form,
            );
            let _ = h.join();
            assert_eq!(res.status, 200, "{path}: {}", res.body);
            assert!(res.body.contains(expected_text), "{path}: {}", res.body);
            assert!(!res.body.contains(FAKE_SECRET));
            assert!(!res.body.contains("<script"));
            assert!(!res.body.contains("style="));
        }

        // POST /api/v1/daemon/plan/mutate rejects invalid fields, self-dep, bad hex, and secrets (400).
        for payload in [
            r#"{"op":"create_task","key":"t-sec","title":"tok ghp_SecretTokenValue1234567890","depends_on":[],"labels":[]}"#,
            r#"{"op":"create_task","key":"t-kind","title":"Valid","kind":"weird","depends_on":[],"labels":[]}"#,
            r#"{"op":"add_dep","key":"t-same","blocker_key":"t-same"}"#,
            r#"{"op":"set_status","key":"t-hex","status":"done","expected_blake3_hex":"bad"}"#,
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let bad = send_http(
                addr,
                "POST",
                "/api/v1/daemon/plan/mutate",
                &[
                    ("Content-Type", "application/json"),
                    ("Authorization", &op_bearer),
                ],
                payload,
            );
            let _ = h.join();
            assert_eq!(bad.status, 400, "payload={payload} body={}", bad.body);
        }

        // Observer can read Swarm Feed and REST events, with dispatch forms hidden.
        assert!(obs_page.body.contains("Swarm Feed"));
        assert!(!obs_page.body.contains("Dispatch Work"));
        assert!(!obs_page.body.contains("Start Loop"));
        assert!(!obs_page.body.contains(FAKE_SECRET));

        let h = spawn_one_shot(Arc::clone(&server));
        let ev_obs = send_http(
            addr,
            "GET",
            "/api/v1/daemon/swarm/events?max_events=4",
            &[("Authorization", &obs_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(ev_obs.status, 200, "{}", ev_obs.body);
        assert!(!ev_obs.body.contains(FAKE_SECRET));
        assert!(ev_obs.body.contains("work_task_done"));

        // Malformed run_id returns 400.
        let h = spawn_one_shot(Arc::clone(&server));
        let ev_bad = send_http(
            addr,
            "GET",
            "/api/v1/daemon/swarm/events?run_id=not-hex",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(ev_bad.status, 400);

        // Operator REST /work and /loop succeed and redact secrets.
        let h = spawn_one_shot(Arc::clone(&server));
        let work_ok = send_http(
            addr,
            "POST",
            "/api/v1/daemon/swarm/work",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            r#"{"manifest":{"epic_key":"e-web","tasks":[{"key":"t-web","depends_on":[],"owned_globs":["crates/srx-web/**"],"verify_cmd":"true"}],"max_concurrency":1,"budget_micro_usd":500000},"dry_run":false}"#,
        );
        let _ = h.join();
        assert_eq!(work_ok.status, 200, "{}", work_ok.body);
        assert!(!work_ok.body.contains(FAKE_SECRET));
        assert!(work_ok.body.contains("work ok"));

        let h = spawn_one_shot(Arc::clone(&server));
        let work_bad = send_http(
            addr,
            "POST",
            "/api/v1/daemon/swarm/work",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            r#"{"manifest":{"epic_key":"e-web","tasks":[{"key":"t-web","depends_on":[],"owned_globs":["plan/tasks/t-1.md"],"verify_cmd":"true"}],"max_concurrency":1,"budget_micro_usd":500000},"dry_run":false}"#,
        );
        let _ = h.join();
        assert_eq!(work_bad.status, 400);

        let h = spawn_one_shot(Arc::clone(&server));
        let loop_ok = send_http(
            addr,
            "POST",
            "/api/v1/daemon/swarm/loop",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            r#"{"task_key":"t-loop","config":{"verify_cmd":"true","max_generations":5,"max_attempts_per_generation":3,"max_stalls":3,"task_usd_cap_micros":500000},"dry_run":false}"#,
        );
        let _ = h.join();
        assert_eq!(loop_ok.status, 200, "{}", loop_ok.body);
        assert!(!loop_ok.body.contains(FAKE_SECRET));
        assert!(loop_ok.body.contains("converged"));

        let h = spawn_one_shot(Arc::clone(&server));
        let loop_bad = send_http(
            addr,
            "POST",
            "/api/v1/daemon/swarm/loop",
            &[
                ("Content-Type", "application/json"),
                ("Authorization", &op_bearer),
            ],
            r#"{"task_key":"t-loop","config":{"verify_cmd":"   ","max_generations":5,"max_attempts_per_generation":3,"max_stalls":3,"task_usd_cap_micros":500000},"dry_run":false}"#,
        );
        let _ = h.join();
        assert_eq!(loop_bad.status, 400);

        // Operator HTML forms render and submit cleanly with zero secret leakage.
        assert!(paired.body.contains("Swarm Feed"));
        assert!(paired.body.contains("Dispatch Work"));
        assert!(paired.body.contains("Start Loop"));

        let work_form = format!(
            "session_token={}&dir=&epic_key=e-web&task_key=t-web&verify_cmd=true",
            url_encode(&op_tok)
        );
        let h = spawn_one_shot(Arc::clone(&server));
        let work_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/swarm/work",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &work_form,
        );
        let _ = h.join();
        assert_eq!(work_html.status, 200);
        assert!(work_html.body.contains("alert-ok"));
        assert!(work_html.body.contains("Work valid=true"));
        assert!(!work_html.body.contains(FAKE_SECRET));

        let loop_form = format!(
            "session_token={}&dir=&task_key=t-loop&verify_cmd=true&max_generations=5",
            url_encode(&op_tok)
        );
        let h = spawn_one_shot(Arc::clone(&server));
        let loop_html = send_http(
            addr,
            "POST",
            "/workspace/daemon/swarm/loop",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            &loop_form,
        );
        let _ = h.join();
        assert_eq!(loop_html.status, 200);
        assert!(loop_html.body.contains("alert-ok"));
        assert!(loop_html.body.contains("converged=true"));
        assert!(!loop_html.body.contains(FAKE_SECRET));

        // Verify snapshot API includes redacted swarm_events.
        assert!(snap_json["swarm_events"].is_array());
        assert_eq!(snap_json["swarm_events"][0]["kind"], "work_task_done");

        let _ = fs::remove_dir_all(&state_dir);
    }

    #[test]
    fn web_sse_streams_snapshot_swarm_and_plan_updates_and_tv_refresh() {
        use srx_proto::PlanListResponse;

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            % 1_000_000_000;
        let state_dir = std::env::temp_dir().join(format!("srx-wsse-{nanos}"));
        let _ = fs::remove_dir_all(&state_dir);
        fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir: {e}"));

        // Local mock srxd sending a plan_status_changed event containing FAKE_SECRET.
        let sock_path = state_dir.join("client.sock");
        let listener = UnixListener::bind(&sock_path).unwrap_or_else(|e| panic!("bind uds: {e}"));
        thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                thread::spawn(move || {
                    let mut stream = conn;
                    let mut rx = StreamSeqTracker::new();
                    if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                        return;
                    }
                    let mut hello_bytes = Vec::with_capacity(36);
                    hello_bytes.extend_from_slice(&[1, 0]);
                    hello_bytes.extend_from_slice(&[7u8; 32]);
                    hello_bytes.extend_from_slice(&[0, 0]);
                    let sh = RpcEnvelope {
                        proto_version: ProtoVersion::CURRENT,
                        kind: KIND_SERVER_HELLO,
                        body_bytes: hello_bytes,
                        ext_bytes: Vec::new(),
                    };
                    if write_wire_frame(
                        &mut stream,
                        SocketPlane::Client,
                        FrameFlags::empty(),
                        0,
                        &sh,
                        true,
                    )
                    .is_err()
                    {
                        return;
                    }
                    if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                        return;
                    }
                    let mut tx_seq = 1u64;
                    while let Ok((_hdr, env)) = read_wire_frame(&mut stream, false, &mut rx) {
                        if env.kind == rpc_kind::SWARM_EVENT_SUBSCRIBE {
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
                                tx_seq,
                                &ack,
                                false,
                            )
                            .is_err()
                            {
                                break;
                            }
                            tx_seq = tx_seq.saturating_add(1);
                            let push = RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: rpc_kind::SWARM_EVENT_PUSH,
                                body_bytes: serde_json::to_vec(&SwarmPushEvent {
                                    seq: 7,
                                    run_id: [0u8; 16],
                                    kind: "plan_status_changed".to_owned(),
                                    task_key: "t-sse".to_owned(),
                                    wave_index: 0,
                                    generation: 0,
                                    attempt: 0,
                                    status: "done".to_owned(),
                                    exit_code: None,
                                    summary: format!("done token={FAKE_SECRET}"),
                                    timestamp_ns: 7,
                                })
                                .unwrap_or_default(),
                                ext_bytes: Vec::new(),
                            };
                            let _ = write_wire_frame(
                                &mut stream,
                                SocketPlane::Client,
                                FrameFlags::empty(),
                                tx_seq,
                                &push,
                                false,
                            );
                            tx_seq = tx_seq.saturating_add(1);
                            continue;
                        }
                        let body_bytes = match env.kind {
                            CMD_PING => b"{\"ok\":true}".to_vec(),
                            CMD_WORKTREE_LIST | CMD_RUN_LIST | CMD_APPROVAL_LIST
                            | CMD_SESSION_LIST => b"[]".to_vec(),
                            rpc_kind::PLAN_LIST => serde_json::to_vec(&PlanListResponse {
                                items: vec![srx_proto::PlanListItem {
                                    key: "t-sse".to_owned(),
                                    kind: "task".to_owned(),
                                    title: "SSE task".to_owned(),
                                    status: "done".to_owned(),
                                    priority: "p1".to_owned(),
                                    epic: None,
                                    depends_on: Vec::new(),
                                    labels: Vec::new(),
                                    content_blake3_hex: "1".repeat(64),
                                }],
                                diagnostics: Vec::new(),
                            })
                            .unwrap_or_default(),
                            _ => b"{}".to_vec(),
                        };
                        let resp = RpcEnvelope {
                            proto_version: ProtoVersion::CURRENT,
                            kind: env.kind,
                            body_bytes,
                            ext_bytes: Vec::new(),
                        };
                        if write_wire_frame(
                            &mut stream,
                            SocketPlane::Client,
                            FrameFlags::RESPONSE,
                            tx_seq,
                            &resp,
                            false,
                        )
                        .is_err()
                        {
                            break;
                        }
                        tx_seq = tx_seq.saturating_add(1);
                    }
                });
            }
        });

        let workspace_dir = state_dir.join("ws");
        let plan_tasks_dir = workspace_dir.join("plan").join("tasks");
        fs::create_dir_all(&plan_tasks_dir).unwrap_or_else(|e| panic!("mkdir plan: {e}"));
        fs::write(
            plan_tasks_dir.join("t-leak.md"),
            format!(
                "---\nkey: t-leak\nkind: task\ntitle: Leak {FAKE_SECRET}\nstatus: todo\npriority: p1\n---\n"
            ),
        )
        .unwrap_or_else(|e| panic!("write plan: {e}"));

        let server = Arc::new(
            WebServer::bind(WebSecurityConfig {
                bind: "127.0.0.1:0".to_owned(),
                root_dir: None,
                workspace_dir: Some(workspace_dir),
                state_dir: Some(state_dir.clone()),
                relay_urls: Vec::new(),
                egress: EgressTier::AirgapLocal,
                allow_remote: false,
                surface_config_path: None,
            })
            .unwrap_or_else(|e| panic!("bind web: {e}")),
        );
        let addr = server.local_addr();

        // 1. Unauthenticated SSE fails closed with 401.
        let h = spawn_one_shot(Arc::clone(&server));
        let unauth = send_http(addr, "GET", "/api/v1/daemon/events/sse", &[], "");
        let _ = h.join();
        assert_eq!(unauth.status, 401);

        // 2. Pair local Operator session.
        let h = spawn_one_shot(Arc::clone(&server));
        let paired = send_http(
            addr,
            "POST",
            "/pair/local",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "",
        );
        let _ = h.join();
        assert_eq!(paired.status, 200);
        assert!(paired.body.contains("Refresh Live State"));
        assert!(paired.body.contains("SSE: /api/v1/daemon/events/sse"));
        let op_tok = extract_form_token(&paired.body);
        let op_bearer = format!("Bearer {op_tok}");

        // 3. Invalid max_events rejected with 400.
        let h = spawn_one_shot(Arc::clone(&server));
        let bad_max = send_http(
            addr,
            "GET",
            "/api/v1/daemon/events/sse?max_events=999",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(bad_max.status, 400);

        // 3b. Invalid run_id (wrong length and non-hex) rejected with 400.
        for bad_run_id in ["abcd", "z".repeat(32).as_str()] {
            let h = spawn_one_shot(Arc::clone(&server));
            let bad_rid = send_http(
                addr,
                "GET",
                &format!("/api/v1/daemon/events/sse?run_id={bad_run_id}"),
                &[("Authorization", &op_bearer)],
                "",
            );
            let _ = h.join();
            assert_eq!(bad_rid.status, 400, "run_id={bad_run_id}");
        }

        // 4. Live SSE returns security headers and snapshot -> redacted plan_status_changed swarm -> second snapshot.
        let h = spawn_one_shot(Arc::clone(&server));
        let sse_raw = send_http(
            addr,
            "GET",
            "/api/v1/daemon/events/sse?max_events=1",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(sse_raw.status, 200);
        let head_lower = sse_raw.head.to_ascii_lowercase();
        assert!(head_lower.contains("x-accel-buffering: no"));
        assert!(head_lower.contains("referrer-policy: no-referrer"));
        assert!(head_lower.contains("content-security-policy: default-src 'none'"));
        assert_eq!(sse_raw.body.matches("event: snapshot").count(), 2);
        assert!(sse_raw.body.contains("event: swarm"));
        assert!(sse_raw.body.contains("plan_status_changed"));
        assert!(sse_raw.body.contains("t-sse"));
        assert!(!sse_raw.body.contains(FAKE_SECRET));

        // 5. Audit log records daemon_sse.
        let h = spawn_one_shot(Arc::clone(&server));
        let audit = send_http(
            addr,
            "GET",
            "/api/v1/workspace/audit",
            &[("Authorization", &op_bearer)],
            "",
        );
        let _ = h.join();
        assert_eq!(audit.status, 200);
        assert!(audit.body.contains("daemon_sse"));

        // 6. TV wallboard supports ?refresh=10, clamps 1->5 and 999->300, renders events, zero JS.
        for (query, expected) in [
            ("/tv?refresh=10", "content=\"10\""),
            ("/tv?refresh=1", "content=\"5\""),
            ("/tv?refresh=999", "content=\"300\""),
        ] {
            let h = spawn_one_shot(Arc::clone(&server));
            let tv = send_http(addr, "GET", query, &[], "");
            let _ = h.join();
            assert_eq!(tv.status, 200);
            assert!(
                tv.body
                    .contains(&format!("<meta http-equiv=\"refresh\" {expected}>")),
                "missing refresh meta in {query}: {}",
                tv.body
            );
            assert!(tv.body.contains("Live Plan &amp; Swarm Events"));
            assert!(tv.body.contains("plan_status_changed"));
            assert!(!tv.body.contains(FAKE_SECRET));
            assert!(!tv.body.to_ascii_lowercase().contains("<script"));
            assert!(!tv.body.to_ascii_lowercase().contains("style=\""));
            assert!(!tv.body.to_ascii_lowercase().contains("<form"));
        }

        // 7. Missing --state-dir returns 400 on SSE.
        let standalone = Arc::new(
            WebServer::bind(WebSecurityConfig {
                bind: "127.0.0.1:0".to_owned(),
                root_dir: None,
                workspace_dir: None,
                state_dir: None,
                relay_urls: Vec::new(),
                egress: EgressTier::AirgapLocal,
                allow_remote: false,
                surface_config_path: None,
            })
            .unwrap_or_else(|e| panic!("bind standalone: {e}")),
        );
        let saddr = standalone.local_addr();
        let h = spawn_one_shot(Arc::clone(&standalone));
        let sp = send_http(
            saddr,
            "POST",
            "/pair/local",
            &[("Content-Type", "application/x-www-form-urlencoded")],
            "",
        );
        let _ = h.join();
        let stok = format!("Bearer {}", extract_form_token(&sp.body));
        let h = spawn_one_shot(Arc::clone(&standalone));
        let no_sd = send_http(
            saddr,
            "GET",
            "/api/v1/daemon/events/sse",
            &[("Authorization", &stok)],
            "",
        );
        let _ = h.join();
        assert_eq!(no_sd.status, 400);

        let _ = fs::remove_dir_all(&state_dir);
    }
}
