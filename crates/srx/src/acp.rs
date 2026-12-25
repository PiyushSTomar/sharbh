//! Agent Client Protocol (`srx acp`) JSON-RPC 2.0 server over NDJSON `stdin`/`stdout`.
//!
//! Enables external ACP hosts (Zed, JetBrains, Android Studio, VS Code) to drive Sharbh
//! directly with plan mode, session forking, slash commands, MCP, browser, and sandbox support.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Component, Path, PathBuf};

/// Maximum byte size accepted for one JSON-RPC line (`1 MiB`).
pub const MAX_ACP_LINE_BYTES: usize = 1_048_576;
/// Maximum concurrent live sessions tracked by [`AcpServer`].
pub const MAX_ACP_SESSIONS: usize = 256;
/// Maximum additional directories allowed per session (`config.add_dirs + request addDirs`).
pub const MAX_ACP_ADD_DIRS: usize = 32;
/// Maximum UTF-8 byte length allowed for `cwd` or `addDirs` entries.
pub const MAX_ACP_PATH_BYTES: usize = 4_096;
/// Maximum UTF-8 byte length allowed for a prompt string.
pub const MAX_ACP_PROMPT_BYTES: usize = 512 * 1024;
/// Maximum UTF-8 byte length allowed for a browser navigation URL.
pub const MAX_ACP_URL_BYTES: usize = 4_096;

fn is_unsafe_acp_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{061C}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}

fn is_unsafe_prompt_char(c: char) -> bool {
    c == '\0'
        || matches!(
            c,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

fn validate_acp_path(field: &str, raw: &str) -> Result<String, String> {
    if raw.trim().is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    if raw.len() > MAX_ACP_PATH_BYTES {
        return Err(format!("{field} exceeds {MAX_ACP_PATH_BYTES} bytes"));
    }
    if raw.chars().any(is_unsafe_acp_char) {
        return Err(format!(
            "{field} contains forbidden control or BiDi characters"
        ));
    }
    if Path::new(raw)
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!("{field} must not contain '..' traversal"));
    }
    Ok(raw.to_owned())
}

fn validate_acp_slug(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err("slug must be 1..=64 bytes".to_owned());
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    {
        return Err(
            "slug must contain only lowercase ASCII letters, digits, '-', or '_'".to_owned(),
        );
    }
    Ok(trimmed.to_owned())
}

fn validate_acp_profile(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err("profile must be 1..=64 bytes".to_owned());
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("profile must contain only ASCII letters, digits, '-', or '_'".to_owned());
    }
    Ok(trimmed.to_owned())
}

fn validate_acp_thinking_level(raw: &str) -> Result<String, String> {
    let norm = raw.trim().to_ascii_lowercase();
    if matches!(
        norm.as_str(),
        "off" | "minimal" | "low" | "medium" | "high" | "xhigh"
    ) {
        Ok(norm)
    } else {
        Err(format!("Unsupported thinkingLevel '{raw}'"))
    }
}

fn validate_acp_http_url(raw: &str) -> Result<(), String> {
    if raw.trim().is_empty() {
        return Err("url must not be empty".to_owned());
    }
    if raw.len() > MAX_ACP_URL_BYTES {
        return Err(format!("url exceeds {MAX_ACP_URL_BYTES} bytes"));
    }
    if raw.chars().any(is_unsafe_acp_char) {
        return Err("url contains forbidden control or BiDi characters".to_owned());
    }
    let lower = raw.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return Err("url must use http:// or https:// scheme".to_owned());
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return Err("url must include a non-empty host".to_owned());
    }
    Ok(())
}

/// Reads at most `max_bytes` into `buf` until `\n` or EOF.
/// Returns `Ok(None)` on clean EOF, `Ok(Some(false))` for normal lines,
/// and `Ok(Some(true))` after discarding the remainder of an oversized line.
fn read_bounded_line<R: BufRead>(
    br: &mut R,
    buf: &mut Vec<u8>,
    max_bytes: usize,
) -> io::Result<Option<bool>> {
    buf.clear();
    let mut oversized = false;
    let mut saw_any = false;
    loop {
        let available = br.fill_buf()?;
        if available.is_empty() {
            return if saw_any {
                Ok(Some(oversized))
            } else {
                Ok(None)
            };
        }
        saw_any = true;
        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            let chunk = &available[..=pos];
            if !oversized {
                if buf.len().saturating_add(chunk.len()) <= max_bytes.saturating_add(1) {
                    buf.extend_from_slice(chunk);
                } else {
                    oversized = true;
                    buf.clear();
                }
            }
            let consumed = pos + 1;
            br.consume(consumed);
            return Ok(Some(oversized));
        }
        let chunk_len = available.len();
        if !oversized {
            if buf.len().saturating_add(chunk_len) <= max_bytes.saturating_add(1) {
                buf.extend_from_slice(available);
            } else {
                oversized = true;
                buf.clear();
            }
        }
        br.consume(chunk_len);
    }
}

/// JSON-RPC error code: parse error.
pub const JSONRPC_PARSE_ERROR: i32 = -32700;
/// JSON-RPC error code: invalid request.
pub const JSONRPC_INVALID_REQUEST: i32 = -32600;
/// JSON-RPC error code: method not found.
pub const JSONRPC_METHOD_NOT_FOUND: i32 = -32601;
/// JSON-RPC error code: invalid params.
pub const JSONRPC_INVALID_PARAMS: i32 = -32602;

/// Configuration passed when launching `srx acp`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AcpServerConfig {
    pub state_dir: Option<PathBuf>,
    pub sandbox: bool,
    pub add_dirs: Vec<PathBuf>,
}

/// Live session tracked by [`AcpServer`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcpSessionState {
    pub session_id: String,
    pub cwd: String,
    pub mode: String,
    pub model: String,
    pub thinking_level: String,
    pub sandbox: bool,
    pub add_dirs: Vec<String>,
    pub cancelled: bool,
    pub turn_count: u32,
}

#[derive(Debug, Deserialize)]
struct JsonRpcIncoming {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

/// Stateful NDJSON ACP v2 server handler.
#[derive(Debug)]
pub struct AcpServer {
    config: AcpServerConfig,
    sessions: BTreeMap<String, AcpSessionState>,
    next_session_seq: u64,
}

impl AcpServer {
    /// Creates a new [`AcpServer`] with the supplied configuration.
    pub fn new(config: AcpServerConfig) -> Self {
        Self {
            config,
            sessions: BTreeMap::new(),
            next_session_seq: 1,
        }
    }

    fn alloc_session_id(&mut self) -> String {
        let id = format!("acp-{}", self.next_session_seq);
        self.next_session_seq = self.next_session_seq.saturating_add(1);
        id
    }

    fn ok_response(id: Option<Value>, result: Value) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": id.unwrap_or(Value::Null),
            "result": result,
        })
    }

    fn err_response(id: Option<Value>, code: i32, message: impl Into<String>) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": id.unwrap_or(Value::Null),
            "error": {
                "code": code,
                "message": message.into(),
            }
        })
    }

    /// Processes one NDJSON request line and returns zero or more NDJSON output lines
    /// (notifications followed by the JSON-RPC response).
    pub fn handle_line(&mut self, raw_line: &str) -> Vec<Value> {
        if raw_line.len() > MAX_ACP_LINE_BYTES {
            return vec![Self::err_response(
                None,
                JSONRPC_INVALID_REQUEST,
                format!("ACP frame exceeds {MAX_ACP_LINE_BYTES} bytes"),
            )];
        }
        let req: JsonRpcIncoming = match serde_json::from_str(raw_line) {
            Ok(r) => r,
            Err(e) => {
                return vec![Self::err_response(
                    None,
                    JSONRPC_PARSE_ERROR,
                    format!("Parse error: {e}"),
                )];
            }
        };
        let id = req.id.clone();
        if req.jsonrpc.as_deref().is_some_and(|v| v != "2.0") {
            return vec![Self::err_response(
                id,
                JSONRPC_INVALID_REQUEST,
                "jsonrpc version must be '2.0'",
            )];
        }
        match req.method.as_str() {
            "initialize" => vec![Self::ok_response(
                id,
                json!({
                    "protocolVersion": "2.0",
                    "serverInfo": {
                        "name": "srx",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                    "capabilities": {
                        "planMode": true,
                        "sessionFork": true,
                        "slashCommands": true,
                        "mcp": true,
                        "browser": true,
                        "sandbox": true,
                        "settings": true,
                        "subagents": true,
                        "learn": true,
                        "schedules": true,
                        "modes": ["Build", "Plan", "General", "Explore"],
                    }
                }),
            )],
            "session/new" => {
                if self.sessions.len() >= MAX_ACP_SESSIONS {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_REQUEST,
                        format!("Maximum ACP session limit ({MAX_ACP_SESSIONS}) reached"),
                    )];
                }
                let raw_cwd = req.params.get("cwd").and_then(Value::as_str).unwrap_or(".");
                let cwd = match validate_acp_path("cwd", raw_cwd) {
                    Ok(c) => c,
                    Err(msg) => {
                        return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                    }
                };
                let mut add_dirs: Vec<String> = self
                    .config
                    .add_dirs
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                if let Some(arr) = req.params.get("addDirs").and_then(Value::as_array) {
                    if add_dirs.len().saturating_add(arr.len()) > MAX_ACP_ADD_DIRS {
                        return vec![Self::err_response(
                            id,
                            JSONRPC_INVALID_PARAMS,
                            format!("addDirs exceeds limit of {MAX_ACP_ADD_DIRS}"),
                        )];
                    }
                    for v in arr {
                        let Some(s) = v.as_str() else {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                "addDirs entries must be strings",
                            )];
                        };
                        match validate_acp_path("addDirs", s) {
                            Ok(clean) => add_dirs.push(clean),
                            Err(msg) => {
                                return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                            }
                        }
                    }
                }
                let requested_sandbox = req.params.get("sandbox").and_then(Value::as_bool);
                if self.config.sandbox && requested_sandbox == Some(false) {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Cannot disable server-enforced sandbox",
                    )];
                }
                let sandbox = self.config.sandbox || requested_sandbox.unwrap_or(false);
                let sid = self.alloc_session_id();
                self.sessions.insert(
                    sid.clone(),
                    AcpSessionState {
                        session_id: sid.clone(),
                        cwd,
                        mode: "Build".to_owned(),
                        model: "local-default".to_owned(),
                        thinking_level: "high".to_owned(),
                        sandbox,
                        add_dirs,
                        cancelled: false,
                        turn_count: 0,
                    },
                );
                vec![Self::ok_response(
                    id,
                    json!({
                        "sessionId": sid,
                        "mode": "Build",
                        "sandbox": sandbox,
                    }),
                )]
            }
            "session/prompt" => {
                let Some(sid) = req.params.get("sessionId").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing sessionId",
                    )];
                };
                let prompt = req
                    .params
                    .get("prompt")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if prompt.len() > MAX_ACP_PROMPT_BYTES {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("prompt exceeds {MAX_ACP_PROMPT_BYTES} bytes"),
                    )];
                }
                if prompt.chars().any(is_unsafe_prompt_char) {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "prompt contains forbidden NUL or BiDi characters",
                    )];
                }
                let Some(sess) = self.sessions.get_mut(sid) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("Unknown sessionId '{sid}'"),
                    )];
                };
                sess.cancelled = false;
                sess.turn_count = sess.turn_count.saturating_add(1);
                let trimmed = prompt.trim();
                let mut frames = Vec::new();
                if trimmed.starts_with("/plan") {
                    sess.mode = "Plan".to_owned();
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "mode_change",
                            "mode": "Plan",
                        }
                    }));
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "plan_update",
                            "text": format!("Planning mode active for: {trimmed}"),
                        }
                    }));
                } else if trimmed.starts_with("/fast") {
                    sess.mode = "Build".to_owned();
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "mode_change",
                            "mode": "Build",
                        }
                    }));
                } else if trimmed.starts_with("/btw") {
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "side_question",
                            "readOnly": true,
                            "text": trimmed.strip_prefix("/btw").unwrap_or("").trim(),
                        }
                    }));
                } else if trimmed.starts_with("/compact") {
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "compaction_requested",
                        }
                    }));
                } else if trimmed.starts_with("/learn") {
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "learn_proposal_ready",
                            "text": trimmed.strip_prefix("/learn").unwrap_or("").trim(),
                        }
                    }));
                } else {
                    frames.push(json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "agent_message_chunk",
                            "text": format!("[{} mode] Received prompt ({} chars)", sess.mode, trimmed.len()),
                        }
                    }));
                }
                frames.push(Self::ok_response(
                    id,
                    json!({
                        "sessionId": sid,
                        "stopReason": "end_turn",
                        "mode": sess.mode,
                        "turn": sess.turn_count,
                    }),
                ));
                frames
            }
            "session/set_mode" => {
                let Some(sid) = req.params.get("sessionId").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing sessionId",
                    )];
                };
                let Some(mode) = req.params.get("mode").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing mode",
                    )];
                };
                if !matches!(mode, "Build" | "Plan" | "General" | "Explore") {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("Unsupported mode '{mode}'"),
                    )];
                }
                let Some(sess) = self.sessions.get_mut(sid) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("Unknown sessionId '{sid}'"),
                    )];
                };
                sess.mode = mode.to_owned();
                vec![
                    json!({
                        "jsonrpc": "2.0",
                        "method": "session/update",
                        "params": {
                            "sessionId": sid,
                            "update": "mode_change",
                            "mode": mode,
                        }
                    }),
                    Self::ok_response(id, json!({ "sessionId": sid, "mode": mode })),
                ]
            }
            "session/set_model" => {
                let Some(sid) = req.params.get("sessionId").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing sessionId",
                    )];
                };
                let Some(model) = req.params.get("model").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing model",
                    )];
                };
                let thinking = req
                    .params
                    .get("thinkingLevel")
                    .and_then(Value::as_str)
                    .unwrap_or("high");
                let thinking_level = match validate_acp_thinking_level(thinking) {
                    Ok(t) => t,
                    Err(msg) => {
                        return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                    }
                };
                if model.trim().is_empty()
                    || model.len() > 96
                    || model.chars().any(is_unsafe_acp_char)
                {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Invalid model identifier",
                    )];
                }
                let Some(sess) = self.sessions.get_mut(sid) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("Unknown sessionId '{sid}'"),
                    )];
                };
                sess.model = model.trim().to_owned();
                sess.thinking_level = thinking_level;
                vec![Self::ok_response(
                    id,
                    json!({
                        "sessionId": sid,
                        "model": sess.model,
                        "thinkingLevel": sess.thinking_level,
                    }),
                )]
            }
            "settings/get" => {
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call_empty::<srx_proto::AntigravitySettingsDto>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SETTINGS_GET,
                    )
                    .ok()
                    .and_then(|s| serde_json::to_value(s).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    serde_json::to_value(srx_proto::AntigravitySettingsDto::default())
                        .unwrap_or_else(
                            |_| json!({ "preset": "request_review", "sandbox_enabled": true }),
                        )
                });
                vec![Self::ok_response(id, val)]
            }
            "settings/update" => {
                let update_req: srx_proto::AntigravitySettingsUpdateReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid settings update params: {e}"),
                            )];
                        }
                    };
                if self.config.sandbox && update_req.sandbox_enabled == Some(false) {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Cannot disable server-enforced sandbox",
                    )];
                }
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::AntigravitySettingsDto>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SETTINGS_UPDATE,
                        &update_req,
                    )
                    .ok()
                    .and_then(|s| serde_json::to_value(s).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    let mut dto = srx_proto::AntigravitySettingsDto::default();
                    if let Some(m) = update_req.active_model {
                        dto.active_model = m;
                    }
                    if let Some(t) = update_req.thinking_level {
                        dto.thinking_level = t;
                    }
                    if let Some(p) = update_req.preset {
                        dto.preset = p;
                    }
                    if let Some(sb) = update_req.sandbox_enabled {
                        dto.sandbox_enabled = sb;
                    }
                    serde_json::to_value(dto).unwrap_or_else(|_| json!({}))
                });
                vec![Self::ok_response(id, val)]
            }
            "subagent/message" => {
                let msg_req: srx_proto::SubagentMessageReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid subagent/message params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::SubagentMessageResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SUBAGENT_MESSAGE,
                        &msg_req,
                    )
                    .ok()
                    .and_then(|r| serde_json::to_value(r).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    json!({
                        "conversation_id": msg_req.conversation_id,
                        "inbox_len": 1,
                    })
                });
                vec![Self::ok_response(id, val)]
            }
            "learn/apply" => {
                let apply_req: srx_proto::LearnApplyReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid learn/apply params: {e}"),
                            )];
                        }
                    };
                let slug = match validate_acp_slug(&apply_req.slug) {
                    Ok(s) => s,
                    Err(msg) => {
                        return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                    }
                };
                if !matches!(apply_req.kind.as_str(), "rule" | "skill") {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "kind must be 'rule' or 'skill'",
                    )];
                }
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::LearnApplyResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_LEARN_APPLY,
                        &apply_req,
                    ) {
                        Ok(r) => serde_json::to_value(r).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "target_rel_path": format!(".agents/rules/{slug}.md"),
                        "bytes_written": 0,
                        "content_sha256_hex": apply_req.confirmed_sha256_hex,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "schedule/create" => {
                let sched_req: srx_proto::ScheduleCreateReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid schedule/create params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::ScheduleRecord>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SCHEDULE_CREATE,
                        &sched_req,
                    ) {
                        Ok(r) => serde_json::to_value(r).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "automation_id": "offline",
                        "cron_expr": sched_req.cron_expr.unwrap_or_default(),
                        "prompt_text": sched_req.prompt_text,
                        "enabled": sched_req.enabled,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "schedule/toggle" => {
                let toggle_req: srx_proto::ScheduleToggleReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid schedule/toggle params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::ScheduleRecord>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SCHEDULE_TOGGLE,
                        &toggle_req,
                    ) {
                        Ok(r) => serde_json::to_value(r).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "automation_id": toggle_req.automation_id,
                        "enabled": toggle_req.enabled,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "schedule/run_now" => {
                let run_req: srx_proto::ScheduleIdReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid schedule/run_now params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::ScheduleRecord>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SCHEDULE_RUN_NOW,
                        &run_req,
                    ) {
                        Ok(r) => serde_json::to_value(r).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "automation_id": run_req.automation_id,
                        "triggered": true,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "schedule/delete" => {
                let del_req: srx_proto::ScheduleIdReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid schedule/delete params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, Value>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SCHEDULE_DELETE,
                        &del_req,
                    ) {
                        Ok(v) => v,
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "automation_id": del_req.automation_id,
                        "deleted": true,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "browser/open" => {
                let open_req: srx_proto::BrowserOpenReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid browser/open params: {e}"),
                            )];
                        }
                    };
                if let Err(msg) = validate_acp_profile(&open_req.profile) {
                    return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                }
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, Value>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_OPEN,
                        &open_req,
                    ) {
                        Ok(v) => v,
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "profile": open_req.profile,
                        "opened": true,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "browser/add_to_chat" => {
                let add_req: srx_proto::BrowserAddToChatReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid browser/add_to_chat params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::BrowserSelectionPayload>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_ADD_TO_CHAT,
                        &add_req,
                    ) {
                        Ok(v) => serde_json::to_value(v).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "handle": add_req.handle,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "browser/logs" => {
                let logs_req: srx_proto::BrowserLogsReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid browser/logs params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, srx_proto::BrowserLogsPayload>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_LOGS,
                        &logs_req,
                    ) {
                        Ok(v) => serde_json::to_value(v).unwrap_or_else(|_| json!({})),
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "console_lines": [],
                        "network_lines": [],
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "browser/navigate" => {
                let nav_req: srx_proto::BrowserNavigateReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid browser/navigate params: {e}"),
                            )];
                        }
                    };
                if let Err(msg) = validate_acp_http_url(&nav_req.url) {
                    return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                }
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, Value>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_NAVIGATE,
                        &nav_req,
                    ) {
                        Ok(v) => v,
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({
                        "frame_epoch": 1,
                        "url": nav_req.url,
                        "offline": true,
                    })
                };
                vec![Self::ok_response(id, val)]
            }
            "browser/act" => {
                let act_req: srx_proto::BrowserActReq =
                    match serde_json::from_value(req.params.clone()) {
                        Ok(r) => r,
                        Err(e) => {
                            return vec![Self::err_response(
                                id,
                                JSONRPC_INVALID_PARAMS,
                                format!("Invalid browser/act params: {e}"),
                            )];
                        }
                    };
                let val = if let Some(ref dir) = self.config.state_dir {
                    match crate::client::rpc_call::<_, Value>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_ACT,
                        &act_req,
                    ) {
                        Ok(v) => v,
                        Err(e) => {
                            return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, e)];
                        }
                    }
                } else {
                    json!({ "ok": true, "offline": true })
                };
                vec![Self::ok_response(id, val)]
            }
            "session/list" => {
                let list: Vec<&AcpSessionState> = self.sessions.values().collect();
                vec![Self::ok_response(id, json!({ "sessions": list }))]
            }
            "usage/get" => {
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call_empty::<srx_proto::UsageSummaryResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_USAGE_SUMMARY,
                    )
                    .ok()
                    .and_then(|u| serde_json::to_value(u).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    json!({
                        "active_model": "offline",
                        "prompt_tokens": 0,
                        "completion_tokens": 0,
                        "active_sessions": self.sessions.len(),
                        "active_schedules": 0,
                        "circuit_breaker_state": "offline",
                    })
                });
                vec![Self::ok_response(id, val)]
            }
            "schedule/list" => {
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call_empty::<Vec<srx_proto::ScheduleRecord>>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SCHEDULE_LIST,
                    )
                    .ok()
                    .and_then(|rows| serde_json::to_value(rows).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| json!([]));
                vec![Self::ok_response(id, json!({ "schedules": val }))]
            }
            "browser/snapshot" => {
                let raw_profile = req
                    .params
                    .get("profile")
                    .and_then(Value::as_str)
                    .unwrap_or("default");
                let profile = match validate_acp_profile(raw_profile) {
                    Ok(p) => p,
                    Err(msg) => {
                        return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                    }
                };
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::BrowserSnapshotPayload>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_BROWSER_SNAPSHOT,
                        &srx_proto::BrowserSnapshotReq {
                            profile: profile.clone(),
                            max_tokens: 1500,
                        },
                    )
                    .ok()
                    .and_then(|s| serde_json::to_value(s).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| json!({ "profile": profile, "frame_epoch": 1, "elements": [] }));
                vec![Self::ok_response(id, val)]
            }
            "subagent/list" => {
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call_empty::<Vec<srx_proto::SubagentDto>>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SUBAGENT_LIST,
                    )
                    .ok()
                    .and_then(|rows| serde_json::to_value(rows).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| json!([]));
                vec![Self::ok_response(id, json!({ "subagents": val }))]
            }
            "subagent/spawn" => {
                let type_name = req
                    .params
                    .get("type_name")
                    .and_then(Value::as_str)
                    .unwrap_or("research")
                    .to_owned();
                let role = req
                    .params
                    .get("role")
                    .and_then(Value::as_str)
                    .unwrap_or("Helper")
                    .to_owned();
                let prompt = req
                    .params
                    .get("prompt")
                    .and_then(Value::as_str)
                    .unwrap_or("Assist task")
                    .to_owned();
                if type_name.trim().is_empty()
                    || type_name.len() > 128
                    || type_name.chars().any(is_unsafe_acp_char)
                {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Invalid subagent type_name",
                    )];
                }
                if role.trim().is_empty()
                    || role.len() > 128
                    || role.chars().any(is_unsafe_acp_char)
                {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Invalid subagent role",
                    )];
                }
                if prompt.len() > MAX_ACP_PROMPT_BYTES || prompt.chars().any(is_unsafe_prompt_char)
                {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Invalid subagent prompt",
                    )];
                }
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::SubagentDto>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SUBAGENT_SPAWN,
                        &srx_proto::SubagentSpawnReq {
                            type_name: type_name.clone(),
                            role: role.clone(),
                            prompt,
                            workspace_mode: None,
                        },
                    )
                    .ok()
                    .and_then(|s| serde_json::to_value(s).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    json!({
                        "conversation_id": "sa-offline",
                        "type_name": type_name,
                        "role": role,
                        "state": "offline",
                        "workspace_mode": "inherit",
                        "inbox_len": 1,
                        "created_ns": 0,
                    })
                });
                vec![Self::ok_response(id, val)]
            }
            "subagent/kill" => {
                let conversation_id = req
                    .params
                    .get("conversation_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let kill_all = req
                    .params
                    .get("kill_all")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::SubagentKillResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_SUBAGENT_KILL,
                        &srx_proto::SubagentKillReq {
                            conversation_id,
                            kill_all,
                        },
                    )
                    .ok()
                    .and_then(|r| serde_json::to_value(r).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| json!({ "killed_count": 0 }));
                vec![Self::ok_response(id, val)]
            }
            "customization/list" => {
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call_empty::<srx_proto::CustomizationListResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_CUSTOMIZATION_LIST,
                    )
                    .ok()
                    .and_then(|c| serde_json::to_value(c).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    json!({
                        "rules": [],
                        "skills": [],
                        "plugins": [],
                        "mcp_servers": [],
                        "hooks": [],
                        "sidecars": [],
                    })
                });
                vec![Self::ok_response(id, val)]
            }
            "learn/draft" => {
                let kind = req
                    .params
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("rule")
                    .to_owned();
                if !matches!(kind.as_str(), "rule" | "skill") {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "kind must be 'rule' or 'skill'",
                    )];
                }
                let raw_slug = req
                    .params
                    .get("slug")
                    .and_then(Value::as_str)
                    .unwrap_or("draft");
                let slug = match validate_acp_slug(raw_slug) {
                    Ok(s) => s,
                    Err(msg) => {
                        return vec![Self::err_response(id, JSONRPC_INVALID_PARAMS, msg)];
                    }
                };
                let title = req
                    .params
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Draft Rule")
                    .to_owned();
                let body = req
                    .params
                    .get("body")
                    .and_then(Value::as_str)
                    .unwrap_or("Review before apply.")
                    .to_owned();
                let val = if let Some(ref dir) = self.config.state_dir {
                    crate::client::rpc_call::<_, srx_proto::LearnDraftResp>(
                        dir,
                        srx_proto::SocketPlane::Client,
                        srx_proto::CMD_LEARN_DRAFT,
                        &srx_proto::LearnDraftReq {
                            kind: kind.clone(),
                            slug: slug.clone(),
                            title: title.clone(),
                            body: body.clone(),
                        },
                    )
                    .ok()
                    .and_then(|d| serde_json::to_value(d).ok())
                } else {
                    None
                }
                .unwrap_or_else(|| {
                    let target = if kind == "skill" {
                        format!(".agents/skills/{slug}/SKILL.md")
                    } else {
                        format!(".agents/rules/{slug}.md")
                    };
                    json!({
                        "kind": kind,
                        "slug": slug,
                        "target_rel_path": target,
                        "markdown": format!("# {title}\n\n{body}\n"),
                        "content_sha256_hex": "0".repeat(64),
                        "redaction_count": 0,
                    })
                });
                vec![Self::ok_response(id, val)]
            }
            "session/fork" => {
                if self.sessions.len() >= MAX_ACP_SESSIONS {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_REQUEST,
                        format!("Maximum ACP session limit ({MAX_ACP_SESSIONS}) reached"),
                    )];
                }
                let Some(sid) = req.params.get("sessionId").and_then(Value::as_str) else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        "Missing sessionId",
                    )];
                };
                let Some(parent) = self.sessions.get(sid).cloned() else {
                    return vec![Self::err_response(
                        id,
                        JSONRPC_INVALID_PARAMS,
                        format!("Unknown sessionId '{sid}'"),
                    )];
                };
                let turn_index = req
                    .params
                    .get("turnIndex")
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok());
                let new_id = self.alloc_session_id();
                self.sessions.insert(
                    new_id.clone(),
                    AcpSessionState {
                        session_id: new_id.clone(),
                        turn_count: turn_index.unwrap_or(parent.turn_count),
                        ..parent
                    },
                );
                vec![Self::ok_response(
                    id,
                    json!({
                        "sessionId": new_id,
                        "parentSessionId": sid,
                        "turnIndex": turn_index,
                    }),
                )]
            }
            "session/cancel" => {
                if let Some(sid) = req.params.get("sessionId").and_then(Value::as_str)
                    && let Some(sess) = self.sessions.get_mut(sid)
                {
                    sess.cancelled = true;
                    return vec![Self::ok_response(id, json!({ "cancelled": true }))];
                }
                vec![Self::err_response(
                    id,
                    JSONRPC_INVALID_PARAMS,
                    "Unknown or missing sessionId",
                )]
            }
            other => vec![Self::err_response(
                id,
                JSONRPC_METHOD_NOT_FOUND,
                format!("Method not found: {other}"),
            )],
        }
    }

    /// Runs the ACP server loop over arbitrary buffered reader/writer streams.
    pub fn serve_streams<R: BufRead, W: Write>(
        &mut self,
        reader: R,
        mut writer: W,
    ) -> io::Result<()> {
        let mut buf = Vec::new();
        let mut br = reader;
        while let Some(oversized) = read_bounded_line(&mut br, &mut buf, MAX_ACP_LINE_BYTES)? {
            if oversized {
                let err = Self::err_response(
                    None,
                    JSONRPC_INVALID_REQUEST,
                    format!("ACP frame exceeds {MAX_ACP_LINE_BYTES} bytes"),
                );
                let encoded = serde_json::to_string(&err)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                writeln!(writer, "{encoded}")?;
                writer.flush()?;
                continue;
            }
            let Ok(text) = std::str::from_utf8(&buf) else {
                let err =
                    Self::err_response(None, JSONRPC_PARSE_ERROR, "ACP frame must be valid UTF-8");
                let encoded = serde_json::to_string(&err)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                writeln!(writer, "{encoded}")?;
                writer.flush()?;
                continue;
            };
            let trimmed = text.trim();
            if trimmed.is_empty() {
                continue;
            }
            for frame in self.handle_line(trimmed) {
                let encoded = serde_json::to_string(&frame)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                writeln!(writer, "{encoded}")?;
            }
            writer.flush()?;
        }
        Ok(())
    }
}

/// Runs `srx acp` over standard input and output.
pub fn run_acp_stdio(config: AcpServerConfig) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut server = AcpServer::new(config);
    server.serve_streams(BufReader::new(stdin.lock()), stdout.lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn acp_lifecycle_and_errors() -> Result<(), Box<dyn std::error::Error>> {
        let input = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"session/new","params":{"cwd":"/repo"}}"#,
            r#"{"jsonrpc":"2.0","id":3,"method":"session/set_mode","params":{"sessionId":"acp-1","mode":"Explore"}}"#,
            r#"{"jsonrpc":"2.0","id":4,"method":"session/prompt","params":{"sessionId":"acp-1","prompt":"/plan refactor module"}}"#,
            r#"{"jsonrpc":"2.0","id":5,"method":"session/fork","params":{"sessionId":"acp-1","turnIndex":1}}"#,
            r#"{"jsonrpc":"2.0","id":6,"method":"unknown/op","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":7,"method":"session/list","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":8,"method":"usage/get","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":9,"method":"schedule/list","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":10,"method":"browser/snapshot","params":{"profile":"default"}}"#,
            r#"{"jsonrpc":"2.0","id":11,"method":"session/prompt","params":{"sessionId":"acp-1","prompt":"/btw check lock"}}"#,
            r#"{"jsonrpc":"2.0","id":12,"method":"subagent/list","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":13,"method":"customization/list","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":14,"method":"learn/draft","params":{"kind":"rule","slug":"demo","title":"Demo","body":"Keep tests fast."}}"#,
            r#"{"jsonrpc":"2.0","id":15,"method":"session/set_model","params":{"sessionId":"acp-1","model":"gemini-4-neon","thinkingLevel":"xhigh"}}"#,
            r#"{"jsonrpc":"2.0","id":16,"method":"settings/get","params":{}}"#,
            r#"{"jsonrpc":"2.0","id":17,"method":"settings/update","params":{"preset":"strict","sandbox_enabled":true}}"#,
            r#"{"jsonrpc":"2.0","id":18,"method":"subagent/message","params":{"conversation_id":"sa-1","message":"status check"}}"#,
            r##"{"jsonrpc":"2.0","id":19,"method":"learn/apply","params":{"kind":"rule","slug":"demo","markdown":"# Demo\n","confirmed_sha256_hex":"0000000000000000000000000000000000000000000000000000000000000000"}}"##,
            r#"{"jsonrpc":"2.0","id":20,"method":"schedule/create","params":{"repo_root":"/repo","cron_expr":"0 * * * *","prompt_text":"check","enabled":true}}"#,
            r#"{"jsonrpc":"2.0","id":21,"method":"browser/navigate","params":{"profile":"default","url":"https://example.com"}}"#,
            r#"not-json"#,
        ]
        .join("\n")
            + "\n";

        let mut server = AcpServer::new(AcpServerConfig {
            state_dir: None,
            sandbox: true,
            add_dirs: Vec::new(),
        });
        let mut out = Vec::new();
        server.serve_streams(Cursor::new(input.as_bytes()), &mut out)?;
        let text = String::from_utf8(out)?;
        let lines: Vec<Value> = text
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<Vec<_>, _>>()?;

        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 1 && v["result"]["capabilities"]["planMode"] == true)
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 2 && v["result"]["sessionId"] == "acp-1")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 3 && v["result"]["mode"] == "Explore")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["method"] == "session/update" && v["params"]["update"] == "plan_update")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 5 && v["result"]["sessionId"] == "acp-2")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 6 && v["error"]["code"] == JSONRPC_METHOD_NOT_FOUND)
        );
        assert!(lines.iter().any(|v| {
            v["id"] == 7
                && v["result"]["sessions"]
                    .as_array()
                    .is_some_and(|a| a.len() == 2)
        }));
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 8 && v["result"]["circuit_breaker_state"] == "offline")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 9 && v["result"]["schedules"].is_array())
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 10 && v["result"]["profile"] == "default")
        );
        assert!(lines.iter().any(|v| {
            v["method"] == "session/update" && v["params"]["update"] == "side_question"
        }));
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 12 && v["result"]["subagents"].is_array())
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 13 && v["result"]["skills"].is_array())
        );
        assert!(lines.iter().any(|v| {
            v["id"] == 14 && v["result"]["target_rel_path"] == ".agents/rules/demo.md"
        }));
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 15 && v["result"]["model"] == "gemini-4-neon")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 16 && v["result"]["sandbox_enabled"] == true)
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 17 && v["result"]["preset"] == "strict")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 18 && v["result"]["conversation_id"] == "sa-1")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 19 && v["result"]["target_rel_path"] == ".agents/rules/demo.md")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 20 && v["result"]["prompt_text"] == "check")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["id"] == 21 && v["result"]["url"] == "https://example.com")
        );
        assert!(
            lines
                .iter()
                .any(|v| v["error"]["code"] == JSONRPC_PARSE_ERROR)
        );
        Ok(())
    }

    #[test]
    fn acp_hardening_bounds_sandbox_and_input_validation() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut server = AcpServer::new(AcpServerConfig {
            state_dir: None,
            sandbox: true,
            add_dirs: Vec::new(),
        });

        // Oversized line returns INVALID_REQUEST and subsequent valid line still succeeds.
        let mut stream_in = "x".repeat(MAX_ACP_LINE_BYTES + 128);
        stream_in.push('\n');
        stream_in.push_str(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
        stream_in.push('\n');
        let mut out = Vec::new();
        server.serve_streams(Cursor::new(stream_in.as_bytes()), &mut out)?;
        let out_lines: Vec<Value> = String::from_utf8(out)?
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(out_lines.len(), 2);
        assert_eq!(out_lines[0]["error"]["code"], JSONRPC_INVALID_REQUEST);
        assert_eq!(out_lines[1]["id"], 1);

        // Invalid jsonrpc version rejected.
        let bad_ver = server.handle_line(r#"{"jsonrpc":"1.0","id":2,"method":"initialize"}"#);
        assert_eq!(bad_ver[0]["error"]["code"], JSONRPC_INVALID_REQUEST);

        // Sandbox downgrade rejected in session/new and settings/update.
        let sd1 = server.handle_line(
            r#"{"jsonrpc":"2.0","id":3,"method":"session/new","params":{"cwd":"/repo","sandbox":false}}"#,
        );
        assert_eq!(sd1[0]["error"]["code"], JSONRPC_INVALID_PARAMS);
        let sd2 = server.handle_line(
            r#"{"jsonrpc":"2.0","id":4,"method":"settings/update","params":{"sandbox_enabled":false}}"#,
        );
        assert_eq!(sd2[0]["error"]["code"], JSONRPC_INVALID_PARAMS);

        // cwd / addDirs traversal and BiDi rejected; MAX_ACP_ADD_DIRS enforced.
        let bad_cwd = server.handle_line(
            r#"{"jsonrpc":"2.0","id":5,"method":"session/new","params":{"cwd":"/repo/../etc"}}"#,
        );
        assert_eq!(bad_cwd[0]["error"]["code"], JSONRPC_INVALID_PARAMS);
        let bidi_cwd = server.handle_line(
            "{\"jsonrpc\":\"2.0\",\"id\":6,\"method\":\"session/new\",\"params\":{\"cwd\":\"/repo/a\u{202E}b\"}}",
        );
        assert_eq!(bidi_cwd[0]["error"]["code"], JSONRPC_INVALID_PARAMS);
        let many_dirs: Vec<String> = (0..=MAX_ACP_ADD_DIRS).map(|i| format!("/d/{i}")).collect();
        let many_req = json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "session/new",
            "params": { "cwd": "/repo", "addDirs": many_dirs }
        });
        assert_eq!(
            server.handle_line(&many_req.to_string())[0]["error"]["code"],
            JSONRPC_INVALID_PARAMS
        );

        // Valid session created for set_model check.
        let ok_new = server.handle_line(
            r#"{"jsonrpc":"2.0","id":8,"method":"session/new","params":{"cwd":"/repo"}}"#,
        );
        let sid = ok_new[0]["result"]["sessionId"]
            .as_str()
            .ok_or("missing sessionId")?
            .to_owned();
        let bad_think = json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "session/set_model",
            "params": { "sessionId": sid, "model": "local", "thinkingLevel": "turbo" }
        });
        assert_eq!(
            server.handle_line(&bad_think.to_string())[0]["error"]["code"],
            JSONRPC_INVALID_PARAMS
        );
        let bad_model = json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "session/set_model",
            "params": { "sessionId": sid, "model": "bad\u{202E}m", "thinkingLevel": "high" }
        });
        assert_eq!(
            server.handle_line(&bad_model.to_string())[0]["error"]["code"],
            JSONRPC_INVALID_PARAMS
        );

        // Slug traversal, bad browser URL scheme, and bad profile rejected.
        let bad_draft = server.handle_line(
            r#"{"jsonrpc":"2.0","id":11,"method":"learn/draft","params":{"kind":"rule","slug":"../evil"}}"#,
        );
        assert_eq!(bad_draft[0]["error"]["code"], JSONRPC_INVALID_PARAMS);
        let bad_apply = server.handle_line(
            r#"{"jsonrpc":"2.0","id":12,"method":"learn/apply","params":{"kind":"rule","slug":"../evil","markdown":"x","confirmed_sha256_hex":"0000000000000000000000000000000000000000000000000000000000000000"}}"#,
        );
        assert_eq!(bad_apply[0]["error"]["code"], JSONRPC_INVALID_PARAMS);
        for bad_url in ["javascript:alert(1)", "file:///etc/passwd", "https://"] {
            let nav = json!({
                "jsonrpc": "2.0",
                "id": 13,
                "method": "browser/navigate",
                "params": { "profile": "default", "url": bad_url }
            });
            assert_eq!(
                server.handle_line(&nav.to_string())[0]["error"]["code"],
                JSONRPC_INVALID_PARAMS
            );
        }
        let bad_prof = server.handle_line(
            r#"{"jsonrpc":"2.0","id":14,"method":"browser/snapshot","params":{"profile":"../p"}}"#,
        );
        assert_eq!(bad_prof[0]["error"]["code"], JSONRPC_INVALID_PARAMS);

        // Session cap enforced on session/new and session/fork.
        for _ in 1..MAX_ACP_SESSIONS {
            let r = server.handle_line(
                r#"{"jsonrpc":"2.0","id":15,"method":"session/new","params":{"cwd":"/repo"}}"#,
            );
            assert!(r[0]["result"].is_object());
        }
        let over_new = server.handle_line(
            r#"{"jsonrpc":"2.0","id":16,"method":"session/new","params":{"cwd":"/repo"}}"#,
        );
        assert_eq!(over_new[0]["error"]["code"], JSONRPC_INVALID_REQUEST);
        let over_fork = json!({
            "jsonrpc": "2.0",
            "id": 17,
            "method": "session/fork",
            "params": { "sessionId": sid }
        });
        assert_eq!(
            server.handle_line(&over_fork.to_string())[0]["error"]["code"],
            JSONRPC_INVALID_REQUEST
        );
        Ok(())
    }
}
