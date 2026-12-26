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
/// Maximum UTF-8 byte length accepted for inbound `search_tools` query strings.
pub const MAX_INBOUND_SEARCH_QUERY_BYTES: usize = 512;
/// Maximum number of tool entries returned by inbound `search_tools`.
pub const MAX_INBOUND_SEARCH_RESULTS: usize = 64;
/// Maximum UTF-8 byte length for scrubbed error strings returned over inbound MCP.
const MAX_INBOUND_ERROR_BYTES: usize = 512;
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
    /// Rejects empty, untrimmed, oversized, control-bearing, invisible, or bidi caller IDs.
    pub fn validate(&self) -> Result<(), String> {
        let raw = self.caller_id.as_str();
        if raw.is_empty() || raw.len() > MAX_INBOUND_MCP_CALLER_ID_BYTES {
            return Err(format!(
                "caller_id length must be in 1..={MAX_INBOUND_MCP_CALLER_ID_BYTES}"
            ));
        }
        if raw.trim() != raw {
            return Err("caller_id must not have leading or trailing whitespace".to_owned());
        }
        if raw.chars().any(is_control_or_bidi) {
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
        let Some(params_obj) = req.params.as_object() else {
            return JsonRpcResponse::err(req.id, -32602, "params must be a JSON object");
        };
        let Some(tool_name) = params_obj.get("name").and_then(serde_json::Value::as_str) else {
            return JsonRpcResponse::err(req.id, -32602, "missing string params.name");
        };
        if tool_name.is_empty()
            || tool_name.len() > 64
            || !tool_name.is_ascii()
            || tool_name.chars().any(is_control_or_bidi)
        {
            return JsonRpcResponse::err(req.id, -32602, "invalid params.name");
        }
        let empty_args = serde_json::Map::new();
        let args_map = match params_obj.get("arguments") {
            None | Some(serde_json::Value::Null) => &empty_args,
            Some(serde_json::Value::Object(map)) => map,
            Some(_) => {
                return JsonRpcResponse::err(
                    req.id,
                    -32602,
                    "params.arguments must be a JSON object",
                );
            }
        };

        record_inbound_mcp_audit(ctx.audit_db, caller, tool_name);

        match tool_name {
            "search_tools" => {
                if let Some(bad_key) = args_map.keys().find(|k| k.as_str() != "query") {
                    return JsonRpcResponse::err(
                        req.id,
                        -32602,
                        format!(
                            "unexpected search_tools argument: {}",
                            scrub_and_cap_err(bad_key)
                        ),
                    );
                }
                let query = match args_map.get("query") {
                    None => "",
                    Some(serde_json::Value::String(s)) => {
                        if s.len() > MAX_INBOUND_SEARCH_QUERY_BYTES
                            || s.chars().any(is_control_or_bidi)
                        {
                            return JsonRpcResponse::err(
                                req.id,
                                -32602,
                                "search_tools query exceeds cap or contains control/bidi chars",
                            );
                        }
                        s.as_str()
                    }
                    Some(_) => {
                        return JsonRpcResponse::err(
                            req.id,
                            -32602,
                            "search_tools arguments.query must be a string",
                        );
                    }
                };
                handle_search_tools(req.id, query, available_tools)
            }
            "execute_code" => {
                if let Some(bad_key) = args_map
                    .keys()
                    .find(|k| !matches!(k.as_str(), "script" | "exec_id" | "declared_capabilities"))
                {
                    return JsonRpcResponse::err(
                        req.id,
                        -32602,
                        format!(
                            "unexpected execute_code argument: {}",
                            scrub_and_cap_err(bad_key)
                        ),
                    );
                }
                let Some(script) = args_map.get("script").and_then(serde_json::Value::as_str)
                else {
                    return JsonRpcResponse::err(
                        req.id,
                        -32602,
                        "execute_code requires string arguments.script",
                    );
                };
                if script.trim().is_empty()
                    || script.len() > srx_proto::ptc::PTC_MAX_SCRIPT_BYTES
                    || script.contains('\0')
                {
                    return JsonRpcResponse::err(
                        req.id,
                        -32602,
                        "execute_code script must be non-empty, <= 64 KiB, and NUL-free",
                    );
                }
                let exec_id = match args_map.get("exec_id") {
                    None => {
                        let b = *Uuid::now_v7().as_bytes();
                        let mut id_bytes = [0u8; 8];
                        id_bytes.copy_from_slice(&b[8..16]);
                        u64::from_le_bytes(id_bytes).max(1)
                    }
                    Some(v) => match v.as_u64() {
                        Some(id) if id >= 1 => id,
                        _ => {
                            return JsonRpcResponse::err(
                                req.id,
                                -32602,
                                "execute_code arguments.exec_id must be a positive integer",
                            );
                        }
                    },
                };
                let declared_capabilities = match args_map.get("declared_capabilities") {
                    None => Vec::new(),
                    Some(serde_json::Value::Array(arr)) => {
                        if arr.len() > MAX_PTC_DECLARED_CAPABILITIES {
                            return JsonRpcResponse::err(
                                req.id,
                                -32602,
                                format!(
                                    "declared_capabilities count exceeds {MAX_PTC_DECLARED_CAPABILITIES}"
                                ),
                            );
                        }
                        let mut caps = Vec::with_capacity(arr.len());
                        for item in arr {
                            let Some(cap) = item.as_str() else {
                                return JsonRpcResponse::err(
                                    req.id,
                                    -32602,
                                    "declared_capabilities entries must be strings",
                                );
                            };
                            if cap.is_empty()
                                || cap.len() > srx_proto::ptc::MAX_PTC_CAPABILITY_NAME_BYTES
                                || cap.trim() != cap
                                || cap.chars().any(is_control_or_bidi)
                            {
                                return JsonRpcResponse::err(
                                    req.id,
                                    -32602,
                                    "invalid declared_capabilities entry",
                                );
                            }
                            caps.push(cap.to_owned());
                        }
                        caps
                    }
                    Some(_) => {
                        return JsonRpcResponse::err(
                            req.id,
                            -32602,
                            "execute_code arguments.declared_capabilities must be an array",
                        );
                    }
                };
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
                        Err(e) => {
                            JsonRpcResponse::err(req.id, -32603, scrub_and_cap_err(&e.to_string()))
                        }
                    },
                    Err(e) => {
                        JsonRpcResponse::err(req.id, -32002, scrub_and_cap_err(&e.to_string()))
                    }
                }
            }
            _ => JsonRpcResponse::err(req.id, -32601, "unknown inbound PTC MCP tool"),
        }
    }
}

fn handle_search_tools(
    req_id: u64,
    query_raw: &str,
    available_tools: &[(&str, &str)],
) -> JsonRpcResponse {
    let query = query_raw.to_ascii_lowercase();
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

fn scrub_and_cap_err(raw: &str) -> String {
    let scrubbed = sanitize_inbound_mcp_text(raw);
    if scrubbed.len() <= MAX_INBOUND_ERROR_BYTES {
        return scrubbed;
    }
    let mut end = MAX_INBOUND_ERROR_BYTES;
    while end > 0 && !scrubbed.is_char_boundary(end) {
        end -= 1;
    }
    scrubbed[..end].to_owned()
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
                | '\u{3164}'
                | '\u{FFA0}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E007F}'
        )
}
