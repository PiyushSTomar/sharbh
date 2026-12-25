//! Integration tests for live `srx-index`, `srx-verify`, and `srx-relay` worker diagnostics in `srx-tui`.

#[cfg(unix)]
mod unix_tui_worker_diag_tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use srx_proto::{
        ActionRisk, CMD_APPROVAL_LIST, CMD_INDEX_STATUS, CMD_MCP_CALL, CMD_MCP_GRANT,
        CMD_MCP_GRANTS_LIST, CMD_MCP_PROBE, CMD_MCP_REVOKE, CMD_MCP_STATUS, CMD_RELAY_PROBE,
        CMD_RELAY_STATUS, CMD_RUN_LIST, CMD_SESSION_LIST, CMD_VERIFY_SELF_TEST, CMD_VERIFY_STATUS,
        CMD_WORKTREE_LIST, EgressTier, FrameFlags, IndexStatusResp, KIND_CLIENT_HELLO,
        KIND_SERVER_HELLO, McpCallResp, McpGrantDto, McpGrantsListResp, McpProbeResp,
        McpRevokeResp, McpServerStatusDto, McpStatusResp, McpToolStubDto, ProtoVersion,
        RelayProbeResp, RelayStatusResp, RpcEnvelope, SocketPlane, StreamSeqTracker, TrustRank,
        VerifySelfTestResp, VerifyStatusResp, read_wire_frame, write_wire_frame,
    };
    use srx_tui::{DaemonBridge, TuiApp, render_app};
    use std::fs;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    const FAKE_SECRET: &str = "sk-1234567890abcdefghijklmnop";

    fn spawn_mock_srxd(state_dir: PathBuf, minimal: bool) {
        let sock_path = state_dir.join("client.sock");
        let _ = fs::remove_file(&sock_path);
        let listener =
            UnixListener::bind(&sock_path).unwrap_or_else(|e| panic!("bind uds failed: {e}"));
        thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                thread::spawn(move || {
                    let mut stream = conn;
                    let mut rx = StreamSeqTracker::new();
                    let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                        return;
                    };
                    if hello.kind != KIND_CLIENT_HELLO {
                        return;
                    }
                    // Canonical postcard bytes for ServerHello without adding postcard dep to srx-tui.
                    let mut sh_bytes = Vec::with_capacity(36);
                    sh_bytes.extend_from_slice(&[1u8, 0u8]);
                    sh_bytes.extend_from_slice(&[9u8; 32]);
                    sh_bytes.extend_from_slice(&[0u8, 0u8]);
                    let sh = RpcEnvelope {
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
                            CMD_WORKTREE_LIST | CMD_SESSION_LIST | CMD_RUN_LIST
                            | CMD_APPROVAL_LIST => b"[]".to_vec(),
                            CMD_INDEX_STATUS if !minimal => serde_json::to_vec(&IndexStatusResp {
                                worker_found: true,
                                db_present: true,
                                chunks: 9,
                                vecs: 9,
                                status_line: format!("ok token={FAKE_SECRET}"),
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_STATUS if !minimal => {
                                serde_json::to_vec(&VerifyStatusResp {
                                    worker_found: true,
                                    worker_version: Some(format!("srx-verify 0.0.1 {FAKE_SECRET}")),
                                    cache_db_present: true,
                                    advisory_db_present: false,
                                })
                                .unwrap_or_default()
                            }
                            CMD_RELAY_STATUS if !minimal => serde_json::to_vec(&RelayStatusResp {
                                worker_found: true,
                                worker_version: Some(format!("srx-relay 0.0.1 {FAKE_SECRET}")),
                                egress_tier: EgressTier::AirgapLocal,
                                relay_allowed: false,
                                paired_devices: 1,
                            })
                            .unwrap_or_default(),
                            CMD_VERIFY_SELF_TEST if !minimal => {
                                serde_json::to_vec(&VerifySelfTestResp {
                                    ok: true,
                                    worker_found: true,
                                    summary: format!("self-test pass token={FAKE_SECRET}"),
                                    elapsed_ms: 14,
                                })
                                .unwrap_or_default()
                            }
                            CMD_RELAY_PROBE if !minimal => serde_json::to_vec(&RelayProbeResp {
                                ok: true,
                                worker_found: true,
                                egress_tier: EgressTier::InternetRelay,
                                summary: format!("probe pass token={FAKE_SECRET}"),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_STATUS if !minimal => serde_json::to_vec(&McpStatusResp {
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
                                    last_elapsed_ms: Some(7),
                                    last_error: None,
                                    stderr_tail: Some(format!("boot token={FAKE_SECRET}")),
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: format!("Echo token={FAKE_SECRET}"),
                                }],
                                last_diagnostic: Some(format!("probed ok token={FAKE_SECRET}")),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_PROBE if !minimal => serde_json::to_vec(&McpProbeResp {
                                ok: true,
                                protocol_version: "2025-03-26".to_owned(),
                                probed_count: 1,
                                healthy_count: 1,
                                total_tools: 1,
                                elapsed_ms: 9,
                                summary: format!("mcp probe ok token={FAKE_SECRET}"),
                                servers: vec![McpServerStatusDto {
                                    server_id: "demo-mcp".to_owned(),
                                    pinned: true,
                                    binary_present: true,
                                    lifecycle: "ok".to_owned(),
                                    tool_count: 1,
                                    last_probe_ok: Some(true),
                                    last_elapsed_ms: Some(9),
                                    last_error: None,
                                    stderr_tail: None,
                                }],
                                tools: vec![McpToolStubDto {
                                    server_id: "demo-mcp".to_owned(),
                                    name: "echo_tool".to_owned(),
                                    description: "Echo".to_owned(),
                                }],
                            })
                            .unwrap_or_default(),
                            CMD_MCP_GRANT if !minimal => serde_json::to_vec(&McpGrantDto {
                                session_id: "sess-tui".to_owned(),
                                server_id: "demo-mcp".to_owned(),
                                tool_name: "echo_tool".to_owned(),
                                schema_digest_hex: "a".repeat(64),
                                tool_fingerprint_hex: "b".repeat(64),
                                max_risk: ActionRisk::ReadOnly,
                                granted_ns: 100,
                                expires_ns: 200,
                            })
                            .unwrap_or_default(),
                            CMD_MCP_GRANTS_LIST if !minimal => {
                                serde_json::to_vec(&McpGrantsListResp {
                                    grants: vec![McpGrantDto {
                                        session_id: "sess-tui".to_owned(),
                                        server_id: "demo-mcp".to_owned(),
                                        tool_name: "echo_tool".to_owned(),
                                        schema_digest_hex: "a".repeat(64),
                                        tool_fingerprint_hex: "b".repeat(64),
                                        max_risk: ActionRisk::ReadOnly,
                                        granted_ns: 100,
                                        expires_ns: 200,
                                    }],
                                })
                                .unwrap_or_default()
                            }
                            CMD_MCP_CALL if !minimal => serde_json::to_vec(&McpCallResp {
                                ok: true,
                                server_id: "demo-mcp".to_owned(),
                                tool_name: "echo_tool".to_owned(),
                                session_id: "sess-tui".to_owned(),
                                schema_digest_hex: "a".repeat(64),
                                tool_fingerprint_hex: "b".repeat(64),
                                trust_rank: TrustRank::ToolOutput,
                                policy_verdict: "Permit".to_owned(),
                                result_json: format!(r#"{{"msg":"ok token={FAKE_SECRET}"}}"#),
                                truncated: false,
                                redacted_secrets: 1,
                                elapsed_ms: 4,
                                error: None,
                                stderr_tail: Some(format!("stderr token={FAKE_SECRET}")),
                            })
                            .unwrap_or_default(),
                            CMD_MCP_REVOKE if !minimal => serde_json::to_vec(&McpRevokeResp {
                                revoked_count: 1,
                                remaining_grants: 0,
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
    }

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        let buf = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn tui_worker_diag_sync_render_slash_and_secret_scrubbing() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sx-tui-w-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
        spawn_mock_srxd(dir.clone(), false);

        let mut bridge = DaemonBridge::new(dir.clone());
        let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
        assert!(bridge.sync_into(&mut app));

        let idx = app
            .worker_diag
            .index_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing index_status"));
        assert!(idx.worker_found && idx.db_present && idx.chunks == 9);
        assert!(!idx.status_line.contains(FAKE_SECRET));

        let vst = app
            .worker_diag
            .verify_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing verify_status"));
        assert!(vst.worker_found && vst.cache_db_present);
        assert!(
            !vst.worker_version
                .as_deref()
                .unwrap_or("")
                .contains(FAKE_SECRET)
        );

        let rst = app
            .worker_diag
            .relay_status
            .as_ref()
            .unwrap_or_else(|| panic!("missing relay_status"));
        assert!(rst.worker_found && rst.egress_tier == EgressTier::AirgapLocal);
        assert!(
            !rst.worker_version
                .as_deref()
                .unwrap_or("")
                .contains(FAKE_SECRET)
        );

        let backend = TestBackend::new(140, 30);
        let mut terminal = Terminal::new(backend).unwrap_or_else(|e| panic!("terminal: {e}"));
        terminal
            .draw(|f| render_app(f, &app))
            .unwrap_or_else(|e| panic!("draw: {e}"));
        let rendered = buffer_text(&terminal);
        assert!(rendered.contains("idx:9c"), "rendered:\n{rendered}");
        assert!(rendered.contains("vfy:ok"), "rendered:\n{rendered}");
        assert!(
            rendered.contains("rly:AirgapLocal"),
            "rendered:\n{rendered}"
        );
        assert!(rendered.contains("mcp:1/1"), "rendered:\n{rendered}");
        assert!(!rendered.contains(FAKE_SECRET));

        let workers_out = bridge
            .dispatch_worker_slash(&mut app, "/workers")
            .unwrap_or_else(|e| panic!("/workers failed: {e}"));
        assert!(workers_out.contains("index(found=true"));
        assert!(workers_out.contains("mcp(proto=2025-03-26"));
        assert!(!workers_out.contains(FAKE_SECRET));

        let mcp_out = bridge
            .dispatch_worker_slash(&mut app, "/mcp-status")
            .unwrap_or_else(|e| panic!("/mcp-status failed: {e}"));
        assert!(mcp_out.contains("healthy=1/1 tools=1"));
        assert!(!mcp_out.contains(FAKE_SECRET));

        let mcp_probe_out = bridge
            .dispatch_worker_slash(&mut app, "/mcp-probe demo-mcp")
            .unwrap_or_else(|e| panic!("/mcp-probe failed: {e}"));
        assert!(mcp_probe_out.contains("mcp probe ok"));
        assert!(!mcp_probe_out.contains(FAKE_SECRET));

        let mcp_grant_out = bridge
            .dispatch_worker_slash(
                &mut app,
                "/mcp-grant sess-tui demo-mcp echo_tool read-only 60",
            )
            .unwrap_or_else(|e| panic!("/mcp-grant failed: {e}"));
        assert!(mcp_grant_out.contains("session=sess-tui"));
        assert!(mcp_grant_out.contains("demo-mcp/echo_tool"));
        assert_eq!(app.worker_diag.mcp_grants.len(), 1);

        let mcp_grants_out = bridge
            .dispatch_worker_slash(&mut app, "/mcp-grants sess-tui demo-mcp")
            .unwrap_or_else(|e| panic!("/mcp-grants failed: {e}"));
        assert!(mcp_grants_out.contains("mcp grants: 1"));

        let mcp_call_out = bridge
            .dispatch_worker_slash(
                &mut app,
                r#"/mcp-call sess-tui demo-mcp echo_tool {"msg":"hi"}"#,
            )
            .unwrap_or_else(|e| panic!("/mcp-call failed: {e}"));
        assert!(mcp_call_out.contains("ok=true"));
        assert!(mcp_call_out.contains("verdict=Permit"));
        assert!(!mcp_call_out.contains(FAKE_SECRET));

        let mcp_revoke_out = bridge
            .dispatch_worker_slash(&mut app, "/mcp-revoke sess-tui demo-mcp echo_tool")
            .unwrap_or_else(|e| panic!("/mcp-revoke failed: {e}"));
        assert!(mcp_revoke_out.contains("revoked=1"));

        let vself_out = bridge
            .dispatch_worker_slash(&mut app, "/verify-self-test")
            .unwrap_or_else(|e| panic!("/verify-self-test failed: {e}"));
        assert!(vself_out.contains("self-test pass"));
        assert!(!vself_out.contains(FAKE_SECRET));
        assert_eq!(
            app.worker_diag.last_diagnostic.as_deref(),
            Some(vself_out.as_str())
        );

        let rprobe_out = bridge
            .dispatch_worker_slash(&mut app, "/relay-probe")
            .unwrap_or_else(|e| panic!("/relay-probe failed: {e}"));
        assert!(rprobe_out.contains("probe pass"));
        assert!(rprobe_out.contains("InternetRelay"));
        assert!(!rprobe_out.contains(FAKE_SECRET));
        assert_eq!(
            app.worker_diag.last_diagnostic.as_deref(),
            Some(rprobe_out.as_str())
        );
        assert!(app.chat_lines.iter().all(|l| !l.contains(FAKE_SECRET)));

        let err = bridge
            .dispatch_worker_slash(&mut app, "/unknown")
            .err()
            .unwrap_or_else(|| panic!("expected usage error"));
        assert!(err.contains("usage:"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tui_worker_diag_degrades_cleanly_on_minimal_daemon() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sx-tui-m-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));
        spawn_mock_srxd(dir.clone(), true);

        let mut bridge = DaemonBridge::new(dir.clone());
        let mut app = TuiApp::new().with_layout_mode(srx_tui::LayoutMode::Full);
        assert!(bridge.sync_into(&mut app));
        assert!(app.worker_diag.index_status.is_none());
        assert!(app.worker_diag.verify_status.is_none());
        assert!(app.worker_diag.relay_status.is_none());
        assert!(app.worker_diag.summary_badge().is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
