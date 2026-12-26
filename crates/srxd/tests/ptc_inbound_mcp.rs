#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for opt-in inbound BYO MCP (`ptc.inbound_mcp_enabled`, `v0.2.0`).

use srx_kernel::{BreakerConfig, EgressTier, PtcConfig, SecurityAxes};
use srx_mcp::{JsonRpcRequest, McpMethod};
use srx_policy::CedarPolicyEngine;
use srx_proto::ptc::{PtcRunRep, PtcScriptOutcome};
use srx_proto::{AgentMode, SessionId, SurfaceKind, TrustRank};
use srx_store::{AuditStore, KernelStore};
use srxd::ptc::{PtcRunCtx, PtcSupervisor};
use srxd::ptc_mcp::{InboundMcpCaller, JSONRPC_ERR_INBOUND_MCP_DISABLED, PtcInboundMcpAdapter};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use uuid::Uuid;

fn no_mcp(_: &str, _: &str, _: &serde_json::Value) -> Result<serde_json::Value, String> {
    Err("unexpected mcp call".to_owned())
}

fn locate_srx_wasm_for_test() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    for ancestor in exe.ancestors() {
        let candidate = ancestor.join(if cfg!(windows) {
            "srx-wasm.exe"
        } else {
            "srx-wasm"
        });
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[tokio::test]
async fn inbound_mcp_default_disabled_fails_closed() -> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srxd-ptc-mcp-off-{}", Uuid::now_v7()));
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;

    let sup = PtcSupervisor::new(PtcConfig::default());
    let adapter = PtcInboundMcpAdapter::new(&sup);
    let list_rep = adapter.handle_tools_list(1);
    assert_eq!(
        list_rep.error.as_ref().map(|e| e.code),
        Some(JSONRPC_ERR_INBOUND_MCP_DISABLED)
    );

    let policy = RwLock::new(CedarPolicyEngine::new([0x22u8; 32])?);
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let caller = InboundMcpCaller {
        caller_id: "ext-cli-test".to_owned(),
        session_id: SessionId([0x44; 16]),
        allow_session_writes: false,
    };
    let req = JsonRpcRequest::new(
        2,
        McpMethod::ToolsCall,
        serde_json::json!({ "name": "search_tools", "arguments": {} }),
    );
    let ctx = PtcRunCtx {
        workspace_root: &ws,
        state_dir: &state,
        policy_engine: &policy,
        axes: SecurityAxes::default(),
        agent_mode: AgentMode::Build,
        surface_kind: SurfaceKind::Cli,
        mcp_scope: None,
        kernel_db: None,
        audit_db: &audit,
        mcp_caller: no_mcp,
    };
    let call_rep = adapter
        .handle_tools_call(&req, &caller, &[("read_file", "read a file")], ctx)
        .await;
    assert_eq!(
        call_rep.error.as_ref().map(|e| e.code),
        Some(JSONRPC_ERR_INBOUND_MCP_DISABLED)
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[tokio::test]
async fn inbound_mcp_stamps_untrusted_external_blocks_writes_and_audits()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(wasm_bin) = locate_srx_wasm_for_test() else {
        eprintln!("SKIP: srx-wasm binary not found next to test binary");
        return Ok(());
    };
    let base = std::env::temp_dir().join(format!("srxd-ptc-mcp-on-{}", Uuid::now_v7()));
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;
    std::fs::write(ws.join("note.txt"), "hello")?;

    let cfg = PtcConfig {
        inbound_mcp_enabled: true,
        allow_mutations: true,
        ..PtcConfig::default()
    };
    let sup = PtcSupervisor::new(cfg);
    sup.set_wasm_bin_override(Some(wasm_bin));
    let adapter = PtcInboundMcpAdapter::new(&sup);

    let list_rep = adapter.handle_tools_list(1);
    let tools = list_rep
        .result
        .as_ref()
        .and_then(|v| v.get("tools"))
        .and_then(serde_json::Value::as_array)
        .ok_or("expected tools array")?;
    assert_eq!(tools.len(), 2);

    let policy = RwLock::new(CedarPolicyEngine::new([0x33u8; 32])?);
    let kdb = Arc::new(Mutex::new(KernelStore::open(&state.join("srx-kernel.db"))?));
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let caller = InboundMcpCaller {
        caller_id: "external-cli-7".to_owned(),
        session_id: SessionId([0x55; 16]),
        allow_session_writes: false,
    };

    let make_ctx = || PtcRunCtx {
        workspace_root: &ws,
        state_dir: &state,
        policy_engine: &policy,
        axes: SecurityAxes {
            egress: EgressTier::InternetRelay,
            ..SecurityAxes::default()
        },
        agent_mode: AgentMode::Build,
        surface_kind: SurfaceKind::Cli,
        mcp_scope: None,
        kernel_db: Some(&kdb),
        audit_db: &audit,
        mcp_caller: no_mcp,
    };

    // Unknown tool is rejected.
    let bad_req = JsonRpcRequest::new(
        2,
        McpMethod::ToolsCall,
        serde_json::json!({ "name": "shell_exec", "arguments": {} }),
    );
    let bad_rep = adapter
        .handle_tools_call(&bad_req, &caller, &[("read_file", "read")], make_ctx())
        .await;
    assert_eq!(bad_rep.error.as_ref().map(|e| e.code), Some(-32601));

    // Read-only script runs with UntrustedExternal taint stamped in and out.
    let ro_req = JsonRpcRequest::new(
        3,
        McpMethod::ToolsCall,
        serde_json::json!({
            "name": "execute_code",
            "arguments": {
                "exec_id": 501,
                "script": "const r = await tools.call(\"read_file\", { path: \"note.txt\" }); return { ok: r.ok };"
            }
        }),
    );
    let ro_rep = adapter
        .handle_tools_call(&ro_req, &caller, &[("read_file", "read")], make_ctx())
        .await;
    let ro_val = ro_rep.result.ok_or("expected execute_code result")?;
    let ptc_rep: PtcRunRep = serde_json::from_value(ro_val)?;
    assert_eq!(ptc_rep.trace.taint_rank_in, TrustRank::UntrustedExternal);
    assert_eq!(ptc_rep.trace.taint_rank_out, TrustRank::UntrustedExternal);

    // Mutating script is blocked when allow_session_writes is false even if daemon allows mutations.
    let wr_req = JsonRpcRequest::new(
        4,
        McpMethod::ToolsCall,
        serde_json::json!({
            "name": "execute_code",
            "arguments": {
                "exec_id": 502,
                "script": "return await tools.call(\"write_file\", { path: \"bad.txt\", content: \"nope\" });"
            }
        }),
    );
    let wr_rep = adapter
        .handle_tools_call(&wr_req, &caller, &[("write_file", "write")], make_ctx())
        .await;
    let wr_val = wr_rep.result.ok_or("expected blocked write result")?;
    let wr_ptc: PtcRunRep = serde_json::from_value(wr_val)?;
    assert!(
        matches!(wr_ptc.outcome, PtcScriptOutcome::PolicyBlocked { .. }),
        "expected PolicyBlocked, got {:?}",
        wr_ptc.outcome
    );
    assert!(!ws.join("bad.txt").exists());

    // Audit DB recorded caller identity and UntrustedExternal posture.
    let events = {
        let guard = audit.lock().map_err(|_| "audit lock poisoned")?;
        guard.recent_events(20, None)?
    };
    assert!(events.iter().any(|ev| {
        ev.payload_jcs.contains("external-cli-7") && ev.payload_jcs.contains("UntrustedExternal")
    }));

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[tokio::test]
async fn inbound_mcp_scrubs_search_tools_and_rejects_bad_caller_ids()
-> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srxd-ptc-mcp-adv-{}", Uuid::now_v7()));
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;

    let cfg = PtcConfig {
        inbound_mcp_enabled: true,
        ..PtcConfig::default()
    };
    let sup = PtcSupervisor::new(cfg);
    let adapter = PtcInboundMcpAdapter::new(&sup);
    let policy = RwLock::new(CedarPolicyEngine::new([0x55u8; 32])?);
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));

    let make_ctx = || PtcRunCtx {
        workspace_root: &ws,
        state_dir: &state,
        policy_engine: &policy,
        axes: SecurityAxes::default(),
        agent_mode: AgentMode::Build,
        surface_kind: SurfaceKind::Cli,
        mcp_scope: None,
        kernel_db: None,
        audit_db: &audit,
        mcp_caller: no_mcp,
    };

    let good_caller = InboundMcpCaller {
        caller_id: "ext-scrub-ok".to_owned(),
        session_id: SessionId([0x66; 16]),
        allow_session_writes: false,
    };
    let search_req = JsonRpcRequest::new(
        1,
        McpMethod::ToolsCall,
        serde_json::json!({ "name": "search_tools", "arguments": { "query": "read" } }),
    );
    let tools = [(
        "read\u{202E}_file\x1b",
        "Reads file token sk-ant-api03-secret1234567890abcd and ghp_abcdefghijklmnopqrstuvwxyz1234567890 \u{202E}\x1b!",
    )];
    let search_rep = adapter
        .handle_tools_call(&search_req, &good_caller, &tools, make_ctx())
        .await;
    let arr = search_rep
        .result
        .as_ref()
        .and_then(|v| v.get("tools"))
        .and_then(serde_json::Value::as_array)
        .ok_or("expected tools array")?;
    assert_eq!(arr.len(), 1);
    let tool_name = arr[0]["name"].as_str().ok_or("name must be JSON string")?;
    let tool_desc = arr[0]["description"]
        .as_str()
        .ok_or("description must be JSON string")?;
    assert!(!tool_name.contains('\u{202E}'));
    assert!(!tool_name.contains('\x1b'));
    assert!(!tool_desc.contains("sk-ant-api03-secret1234567890abcd"));
    assert!(!tool_desc.contains("ghp_abcdefghijklmnopqrstuvwxyz1234567890"));
    assert!(!tool_desc.contains('\u{202E}'));
    assert!(!tool_desc.contains('\x1b'));

    let long_id = "c".repeat(129);
    for bad_id in ["", long_id.as_str(), "bad\nid", "bad\u{202E}id"] {
        let bad_caller = InboundMcpCaller {
            caller_id: bad_id.to_owned(),
            session_id: SessionId([0x77; 16]),
            allow_session_writes: false,
        };
        let rep = adapter
            .handle_tools_call(&search_req, &bad_caller, &tools, make_ctx())
            .await;
        assert_eq!(
            rep.error.as_ref().map(|e| e.code),
            Some(-32602),
            "expected -32602 for bad caller_id {bad_id:?}"
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[tokio::test]
async fn batch_aw_inbound_mcp_rejects_bad_caller_ids_and_schema_violations()
-> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srxd-ptc-mcp-schema-{}", Uuid::now_v7()));
    let ws = base.join("ws");
    let state = base.join("state");
    std::fs::create_dir_all(&ws)?;
    std::fs::create_dir_all(&state)?;

    for bad_id in [
        "\r\nadmin",
        " lead",
        "trail ",
        "ext\u{E0041}1",
        "ext\u{3164}1",
    ] {
        let c = InboundMcpCaller {
            caller_id: bad_id.to_owned(),
            session_id: SessionId([0x11; 16]),
            allow_session_writes: false,
        };
        assert!(c.validate().is_err(), "expected rejection for {bad_id:?}");
    }

    let cfg = PtcConfig {
        inbound_mcp_enabled: true,
        ..PtcConfig::default()
    };
    let sup = PtcSupervisor::new(cfg);
    let adapter = PtcInboundMcpAdapter::new(&sup);
    let policy = RwLock::new(CedarPolicyEngine::new([0x44u8; 32])?);
    let audit = Arc::new(Mutex::new(AuditStore::open_in_memory(
        BreakerConfig::default(),
    )?));
    let caller = InboundMcpCaller {
        caller_id: "ext-schema-1".to_owned(),
        session_id: SessionId([0x66; 16]),
        allow_session_writes: false,
    };
    let make_ctx = || PtcRunCtx {
        workspace_root: &ws,
        state_dir: &state,
        policy_engine: &policy,
        axes: SecurityAxes::default(),
        agent_mode: AgentMode::Build,
        surface_kind: SurfaceKind::Cli,
        mcp_scope: None,
        kernel_db: None,
        audit_db: &audit,
        mcp_caller: no_mcp,
    };

    let too_many_caps: Vec<String> = (0..=srx_proto::ptc::MAX_PTC_DECLARED_CAPABILITIES)
        .map(|i| format!("cap_{i}"))
        .collect();
    let bad_params = vec![
        serde_json::json!({ "name": "search_tools", "arguments": "not-an-object" }),
        serde_json::json!({ "name": "search_tools", "arguments": { "extra": 1 } }),
        serde_json::json!({ "name": "search_tools", "arguments": { "query": 42 } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "extra": true } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "exec_id": 0 } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "exec_id": "7" } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "declared_capabilities": "bad" } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "declared_capabilities": too_many_caps } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "declared_capabilities": ["ok\u{E0041}bad"] } }),
        serde_json::json!({ "name": "execute_code", "arguments": { "script": "return 1;", "declared_capabilities": [123] } }),
    ];
    for (idx, params) in bad_params.into_iter().enumerate() {
        let req = JsonRpcRequest::new((idx as u64) + 10, McpMethod::ToolsCall, params.clone());
        let rep = adapter
            .handle_tools_call(&req, &caller, &[("read_file", "read")], make_ctx())
            .await;
        assert_eq!(
            rep.error.as_ref().map(|e| e.code),
            Some(-32602),
            "expected -32602 for params={params}"
        );
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
