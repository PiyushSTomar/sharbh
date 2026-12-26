#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Opt-in inbound BYO MCP adapter for `srx-ptc` (`Code Mode`, `v0.2.0`, `NG-4`).
//!
//! Disabled by default (`ptc.inbound_mcp_enabled = false`). Exposes strictly `search_tools`
//! and `execute_code`, stamps every caller `TrustRank::UntrustedExternal`, forces read-only
//! execution unless explicit per-session write opt-in is granted, and audits caller identity.

use crate::ptc::{PtcRunCtx, PtcSupervisor};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq, to_jcs};
use srx_mcp::{JsonRpcRequest, JsonRpcResponse, McpMethod, scrub_mcp_text};
use srx_proto::ptc::{MAX_PTC_DECLARED_CAPABILITIES, PtcRunReq};
use srx_proto::{SessionId, TrustRank};
use srx_store::AuditStore;
use srx_sys::{OsClock, SystemClock};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Maximum byte length of an inbound MCP caller identifier.
pub const MAX_INBOUND_MCP_CALLER_ID_BYTES: usize = 128;
/// Maximum number of tool entries returned by inbound `search_tools`.
pub const MAX_INBOUND_SEARCH_RESULTS: usize = 64;
/// JSON-RPC error code returned when `ptc.inbound_mcp_enabled` is false.
pub const JSONRPC_ERR_INBOUND_MCP_DISABLED: i32 = -32001;

/// Authenticated external caller metadata bound to one inbound MCP request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboundMcpCaller {
    pub caller_id: String,
    pub session_id: SessionId,
    pub allow_session_writes: bool,
}

impl InboundMcpCaller {
    /// Rejects empty, oversized, control-bearing, or bidi-bearing caller IDs.
    pub fn validate(&self) -> Result<(), String> {
        let id = self.caller_id.trim();
        if id.is_empty() || id.len() > MAX_INBOUND_MCP_CALLER_ID_BYTES {
            return Err(format!(
                "caller_id length must be in 1..={MAX_INBOUND_MCP_CALLER_ID_BYTES}"
            ));
        }
        if id.chars().any(is_control_or_bidi) {
            return Err("caller_id contains forbidden control or bidi characters".to_owned());
        }
        Ok(())
    }
}

/// Static tool specification exposed over opt-in inbound BYO MCP.
#[derive(Clone, Debug, PartialEq)]
pub struct InboundMcpToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: serde_json::Value,
}

/// Adapter serving `search_tools` and `execute_code` to opt-in external MCP clients.
pub struct PtcInboundMcpAdapter<'a> {
    supervisor: &'a PtcSupervisor,
}

impl<'a> PtcInboundMcpAdapter<'a> {
    /// Wraps a resident [`PtcSupervisor`] without changing its fail-closed config.
    #[must_use]
    pub const fn new(supervisor: &'a PtcSupervisor) -> Self {
        Self { supervisor }
    }

    /// Returns static specs for the two exposed inbound tools.
    #[must_use]
    pub fn tool_specs() -> [InboundMcpToolSpec; 2] {
        [
            InboundMcpToolSpec {
                name: "search_tools",
                description: "Search available Sharbh tool definitions (read-only).",
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" }
                    },
                    "additionalProperties": false
                }),
            },
            InboundMcpToolSpec {
                name: "execute_code",
                description: "Run a confined ptc-js/v1 script as TrustRank::UntrustedExternal.",
                input_schema: serde_json::json!({
                    "type": "object",
                    "required": ["script"],
                    "properties": {
                        "script": { "type": "string" },
                        "exec_id": { "type": "integer", "minimum": 1 },
                        "declared_capabilities": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    },
                    "additionalProperties": false
                }),
            },
        ]
    }

    /// Handles `tools/list`, failing closed unless `ptc.inbound_mcp_enabled` is true.
    #[must_use]
    pub fn handle_tools_list(&self, req_id: u64) -> JsonRpcResponse {
        if !self.supervisor.current_config().inbound_mcp_enabled {
            return JsonRpcResponse::err(
                req_id,
                JSONRPC_ERR_INBOUND_MCP_DISABLED,
                "ptc.inbound_mcp_enabled is false",
            );
        }
        let tools: Vec<serde_json::Value> = Self::tool_specs()
            .into_iter()
            .map(|spec| {
                serde_json::json!({
                    "name": spec.name,
                    "description": spec.description,
                    "inputSchema": spec.input_schema,
                })
            })
            .collect();
        JsonRpcResponse::ok(req_id, serde_json::json!({ "tools": tools }))
    }

    /// Handles `tools/call` for `search_tools` and `execute_code` as `UntrustedExternal`.
    pub async fn handle_tools_call<F>(
        &self,
        req: &JsonRpcRequest,
        caller: &InboundMcpCaller,
        available_tools: &[(&str, &str)],
        ctx: PtcRunCtx<'_, F>,
    ) -> JsonRpcResponse
    where
        F: Fn(&str, &str, &serde_json::Value) -> Result<serde_json::Value, String> + Send + Sync,
    {
        if !req.validate() || req.method != McpMethod::ToolsCall {
            return JsonRpcResponse::err(req.id, -32600, "invalid tools/call JSON-RPC request");
        }
        if let Err(msg) = caller.validate() {
            return JsonRpcResponse::err(req.id, -32602, msg);
        }
        let cfg = self.supervisor.current_config();
        if !cfg.inbound_mcp_enabled {
            return JsonRpcResponse::err(
                req.id,
                JSONRPC_ERR_INBOUND_MCP_DISABLED,
                "ptc.inbound_mcp_enabled is false",
            );
        }
        let Some(tool_name) = req.params.get("name").and_then(serde_json::Value::as_str) else {
            return JsonRpcResponse::err(req.id, -32602, "missing string params.name");
        };
        let args = req
            .params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));

        record_inbound_mcp_audit(ctx.audit_db, caller, tool_name);

        match tool_name {
            "search_tools" => handle_search_tools(req.id, &args, available_tools),
            "execute_code" => {
                let Some(script) = args.get("script").and_then(serde_json::Value::as_str) else {
                    return JsonRpcResponse::err(
                        req.id,
                        -32602,
                        "execute_code requires string arguments.script",
                    );
                };
                let exec_id = args
                    .get("exec_id")
                    .and_then(serde_json::Value::as_u64)
                    .filter(|&id| id != 0)
                    .unwrap_or_else(|| {
                        let b = *Uuid::now_v7().as_bytes();
                        let mut id_bytes = [0u8; 8];
                        id_bytes.copy_from_slice(&b[8..16]);
                        u64::from_le_bytes(id_bytes).max(1)
                    });
                let declared_capabilities = args
                    .get("declared_capabilities")
                    .and_then(serde_json::Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .take(MAX_PTC_DECLARED_CAPABILITIES)
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let ptc_req = PtcRunReq {
                    exec_id,
                    session_id: caller.session_id,
                    script_utf8: script.as_bytes().to_vec(),
                    is_codemode_plan_json: false,
                    limits: cfg.limits,
                    declared_capabilities,
                };
                match self
                    .supervisor
                    .run_ptc_with_posture(
                        ptc_req,
                        ctx,
                        TrustRank::UntrustedExternal,
                        !caller.allow_session_writes,
                    )
                    .await
                {
                    Ok(rep) => match serde_json::to_value(&rep) {
                        Ok(val) => JsonRpcResponse::ok(req.id, val),
                        Err(e) => JsonRpcResponse::err(req.id, -32603, e.to_string()),
                    },
                    Err(e) => JsonRpcResponse::err(req.id, -32002, e.to_string()),
                }
            }
            _ => JsonRpcResponse::err(req.id, -32601, "unknown inbound PTC MCP tool"),
        }
    }
}

fn handle_search_tools(
    req_id: u64,
    args: &serde_json::Value,
    available_tools: &[(&str, &str)],
) -> JsonRpcResponse {
    let query = args
        .get("query")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let matches: Vec<serde_json::Value> = available_tools
        .iter()
        .filter(|(name, desc)| {
            query.is_empty()
                || name.to_ascii_lowercase().contains(&query)
                || desc.to_ascii_lowercase().contains(&query)
        })
        .take(MAX_INBOUND_SEARCH_RESULTS)
        .map(|(name, desc)| {
            serde_json::json!({
                "name": sanitize_inbound_mcp_text(name),
                "description": sanitize_inbound_mcp_text(desc),
                "trust_rank": "UntrustedExternal",
            })
        })
        .collect();
    JsonRpcResponse::ok(req_id, serde_json::json!({ "tools": matches }))
}

fn record_inbound_mcp_audit(
    audit_db: &Arc<Mutex<AuditStore>>,
    caller: &InboundMcpCaller,
    tool_name: &str,
) {
    let Ok(audit) = audit_db.lock() else {
        return;
    };
    let payload_jcs = to_jcs(&serde_json::json!({
        "event": "ptc_inbound_mcp_call",
        "caller_id": sanitize_inbound_mcp_text(caller.caller_id.trim()),
        "tool_name": sanitize_inbound_mcp_text(tool_name),
        "trust_rank": "UntrustedExternal",
        "allow_session_writes": caller.allow_session_writes,
    }))
    .unwrap_or_else(|_| "{}".to_owned());
    let entry = AuditOutboxEntry {
        outbox_seq: OutboxSeq(0),
        event_id: Uuid::now_v7(),
        category: AuditCategory::WorkerHealth,
        actor: "srxd:ptc_mcp".to_owned(),
        payload_jcs,
        created_ns: SystemClock.now_ns(),
    };
    let _ = audit.append_event_with_ext(&entry, "{}");
}

fn sanitize_inbound_mcp_text(raw: &str) -> String {
    let cleaned: String = raw.chars().filter(|&c| !is_control_or_bidi(c)).collect();
    scrub_mcp_text(&cleaned).0
}

fn is_control_or_bidi(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FEFF}'
        )
}
