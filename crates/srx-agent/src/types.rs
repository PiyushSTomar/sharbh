//! Core `srx-agent` traits, zero-dependency seams, and canonical identity types.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use srx_policy::PolicyVerdict;
use srx_proto::{
    ActionRisk, ApprovalReceipt, ChangeId, ContentDigest, IdempotencyKey, ReportDraft, SessionId,
    Sha256Digest, TrustRank,
};
use std::fmt;
use thiserror::Error;

pub use srx_proto::{
    AccountHandle, BlobDigest, CacheMissReason, CacheRetention, LlmUsage, ModelIntent, StreamChunk,
};

/// Output grammar constraint passed in agent-local [`LlmRequest`] payloads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrammarConstraint {
    None,
    JsonObject,
    JsonSchema(String),
    Ebnf(String),
}

/// Wire protocol dialect spoken by [`LoopbackProxyTransport`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WireProtocol {
    OpenAiChat,
    AnthropicMessages,
    SrxRaw,
}

impl WireProtocol {
    /// Parses a CLI protocol slug into a [`WireProtocol`].
    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "openai" | "openai-chat" | "openai_chat" => Some(Self::OpenAiChat),
            "anthropic" | "anthropic-messages" | "anthropic_messages" => {
                Some(Self::AnthropicMessages)
            }
            "srx" | "raw" | "srx-raw" => Some(Self::SrxRaw),
            _ => None,
        }
    }
}

/// Cooperative cancellation token for agent LLM calls.
#[derive(Clone, Default)]
pub struct CancelToken {
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    notify: std::sync::Arc<tokio::sync::Notify>,
}

impl fmt::Debug for CancelToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CancelToken")
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

impl CancelToken {
    /// Creates an active cancellation token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Signals cancellation and wakes all waiters.
    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    /// Returns `true` after cancellation.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Resolves when cancelled, with no lost wakeups.
    pub async fn cancelled(&self) {
        let notified = self.notify.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if self.is_cancelled() {
            return;
        }
        notified.await;
    }
}

/// Agent-local LLM request payload (decoupled from `srx-llm`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmRequest {
    pub session: SessionId,
    pub idempotency_key: IdempotencyKey,
    pub prefix_hash: BlobDigest,
    pub model_id: String,
    pub intent: ModelIntent,
    pub cache_retention: CacheRetention,
    pub grammar: GrammarConstraint,
    pub max_output_tokens: u32,
    pub messages_json: String,
    #[serde(default)]
    pub tools_json: Option<String>,
}

/// Agent-local LLM transport errors (decoupled from `srx-llm`).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LlmError {
    #[error("transport failed: {detail}")]
    TransportFailed { detail: String },
    #[error("stream cancelled before completion")]
    StreamCancelled,
    #[error("non-loopback endpoint rejected: {endpoint}")]
    NonLoopbackRejected { endpoint: String },
    #[error("rate limited with retry delay {retry_after_ms} ms")]
    RateLimited { retry_after_ms: u64 },
    #[error("billing cap reached")]
    BillingExhausted,
    #[error("permission denied with HTTP {status}")]
    PermissionDenied { status: u16 },
    #[error("grammar constraint rejected")]
    GrammarRejected,
}

/// Agent-local transport trait preserving `Vec<StreamChunk>` semantics for `AgentLoopRunner`.
#[async_trait]
pub trait LlmTransport: Send + Sync + 'static {
    async fn complete(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError>;

    async fn stream(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError>;

    async fn soft_unload(&self, timeout_ms: u64) -> Result<(), LlmError>;
}

/// Lightweight loopback-only HTTP/1.1 TCP client for `srx-agent` CLI and live tests (zero `hyper`).
#[derive(Clone, Debug)]
pub struct LoopbackProxyTransport {
    host: String,
    port: u16,
    protocol: WireProtocol,
}

fn hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn content_to_ephemeral_blocks(content: serde_json::Value) -> serde_json::Value {
    match content {
        serde_json::Value::String(s) => serde_json::json!([{
            "type": "text",
            "text": s,
            "cache_control": { "type": "ephemeral" },
        }]),
        serde_json::Value::Array(mut blocks) => {
            if let Some(last) = blocks.last_mut().and_then(serde_json::Value::as_object_mut) {
                last.insert(
                    "cache_control".to_owned(),
                    serde_json::json!({ "type": "ephemeral" }),
                );
            }
            serde_json::Value::Array(blocks)
        }
        other => other,
    }
}

const ANTHROPIC_API_VERSION: &str = "2023-06-01";
const LOOPBACK_HTTP_TIMEOUT_MS: u64 = 30_000;
const MAX_LOOPBACK_CHUNKS: usize = 65_536;
const MAX_LOOPBACK_TRAILER_BYTES: usize = 16 * 1024;
const MAX_LOOPBACK_TRAILER_LINES: usize = 64;
const MAX_LOOPBACK_ACCOUNT_BYTES: usize = 256;
const MAX_LOOPBACK_ERR_SNIPPET_BYTES: usize = 512;

fn is_http_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'#'
                | b'$'
                | b'%'
                | b'&'
                | b'\''
                | b'*'
                | b'+'
                | b'-'
                | b'.'
                | b'^'
                | b'_'
                | b'`'
                | b'|'
                | b'~'
        )
}

fn is_bidi_or_tag(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{061C}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_http_error_snippet(raw: &str, max_bytes: usize) -> String {
    let mut out = String::with_capacity(raw.len().min(max_bytes));
    for ch in raw.chars() {
        let mapped = if ch == '\r' || ch == '\n' || ch == '\t' {
            ' '
        } else if ch.is_control() || is_bidi_or_tag(ch) {
            continue;
        } else {
            ch
        };
        if out.len().saturating_add(mapped.len_utf8()) > max_bytes {
            break;
        }
        out.push(mapped);
    }
    out
}

fn decode_http_chunked(data: &[u8], max_bytes: usize) -> Result<Vec<u8>, LlmError> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut chunks = 0usize;
    while pos < data.len() {
        let Some(rel_end) = data[pos..].windows(2).position(|w| w == b"\r\n") else {
            return Err(LlmError::TransportFailed {
                detail: "malformed chunked response: missing CRLF".to_owned(),
            });
        };
        let line_end = pos + rel_end;
        let size_line =
            std::str::from_utf8(&data[pos..line_end]).map_err(|_| LlmError::TransportFailed {
                detail: "malformed chunked response: non-UTF-8 chunk size".to_owned(),
            })?;
        if size_line
            .bytes()
            .any(|b| b == b'\r' || b == b'\n' || (b.is_ascii_control() && b != b'\t'))
        {
            return Err(LlmError::TransportFailed {
                detail: "malformed chunked response: control character in chunk size line"
                    .to_owned(),
            });
        }
        let (size_part, has_ext) = match size_line.split_once(';') {
            Some((s, _)) => (s, true),
            None => (size_line, false),
        };
        let size_hex = if has_ext {
            size_part.trim_end_matches([' ', '\t'])
        } else {
            size_part
        };
        if size_hex.is_empty()
            || size_hex.len() > 16
            || !size_hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(LlmError::TransportFailed {
                detail: "malformed chunked response: invalid chunk size".to_owned(),
            });
        }
        let len = usize::from_str_radix(size_hex, 16).map_err(|_| LlmError::TransportFailed {
            detail: "malformed chunked response: chunk size overflow".to_owned(),
        })?;
        pos = line_end + 2;
        if len == 0 {
            let tail = &data[pos..];
            if tail == b"\r\n" {
                return Ok(out);
            }
            let Some(term) = tail.windows(4).position(|w| w == b"\r\n\r\n") else {
                return Err(LlmError::TransportFailed {
                    detail: "malformed chunked response: missing terminator".to_owned(),
                });
            };
            if term + 4 != tail.len() {
                return Err(LlmError::TransportFailed {
                    detail: "malformed chunked response: unexpected trailing bytes".to_owned(),
                });
            }
            if term > MAX_LOOPBACK_TRAILER_BYTES {
                return Err(LlmError::TransportFailed {
                    detail: "malformed chunked response: trailer exceeded size cap".to_owned(),
                });
            }
            let trailers =
                std::str::from_utf8(&tail[..term]).map_err(|_| LlmError::TransportFailed {
                    detail: "malformed chunked response: non-UTF-8 trailer".to_owned(),
                })?;
            let mut trailer_count = 0usize;
            for tline in trailers.split("\r\n") {
                trailer_count = trailer_count.saturating_add(1);
                if trailer_count > MAX_LOOPBACK_TRAILER_LINES {
                    return Err(LlmError::TransportFailed {
                        detail: "malformed chunked response: too many trailer lines".to_owned(),
                    });
                }
                if tline
                    .bytes()
                    .any(|b| b == b'\r' || b == b'\n' || (b.is_ascii_control() && b != b'\t'))
                {
                    return Err(LlmError::TransportFailed {
                        detail: "malformed chunked response: control character in trailer"
                            .to_owned(),
                    });
                }
                let Some((name, _val)) = tline.split_once(':') else {
                    return Err(LlmError::TransportFailed {
                        detail: "malformed chunked response: invalid trailer line".to_owned(),
                    });
                };
                if name.is_empty() || !name.bytes().all(is_http_token_byte) {
                    return Err(LlmError::TransportFailed {
                        detail: "malformed chunked response: invalid trailer name".to_owned(),
                    });
                }
            }
            return Ok(out);
        }
        chunks = chunks.saturating_add(1);
        if chunks > MAX_LOOPBACK_CHUNKS {
            return Err(LlmError::TransportFailed {
                detail: "chunked response exceeded maximum chunk count".to_owned(),
            });
        }
        let new_total = out
            .len()
            .checked_add(len)
            .ok_or_else(|| LlmError::TransportFailed {
                detail: "chunked response length overflow".to_owned(),
            })?;
        if new_total > max_bytes {
            return Err(LlmError::TransportFailed {
                detail: "chunked response exceeded maximum size".to_owned(),
            });
        }
        let end = pos
            .checked_add(len)
            .ok_or_else(|| LlmError::TransportFailed {
                detail: "chunked response offset overflow".to_owned(),
            })?;
        if end > data.len() {
            return Err(LlmError::TransportFailed {
                detail: "truncated chunked response payload".to_owned(),
            });
        }
        out.extend_from_slice(&data[pos..end]);
        pos = end;
        if data.get(pos..pos.saturating_add(2)) != Some(b"\r\n") {
            return Err(LlmError::TransportFailed {
                detail: "malformed chunked response: missing trailing CRLF".to_owned(),
            });
        }
        pos += 2;
    }
    Err(LlmError::TransportFailed {
        detail: "truncated chunked response: missing zero chunk".to_owned(),
    })
}

fn parse_validated_json_schema(raw: &str) -> Result<serde_json::Value, LlmError> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| LlmError::GrammarRejected)?;
    if !val.is_object() {
        return Err(LlmError::GrammarRejected);
    }
    Ok(val)
}

fn sanitize_stream_error_code(raw: Option<&str>) -> &str {
    raw.filter(|s| {
        !s.is_empty()
            && s.len() <= 64
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    })
    .unwrap_or("unknown")
}

fn build_loopback_request_body(
    protocol: WireProtocol,
    req: &LlmRequest,
    stream: bool,
) -> Result<String, LlmError> {
    let raw_messages: serde_json::Value = serde_json::from_str(&req.messages_json)
        .unwrap_or_else(|_| serde_json::json!([{ "role": "user", "content": req.messages_json }]));
    let use_cache = req.cache_retention != CacheRetention::None;
    match protocol {
        WireProtocol::AnthropicMessages => {
            let mut system_blocks = Vec::new();
            let mut messages = Vec::new();
            if let serde_json::Value::Array(items) = raw_messages {
                for item in items {
                    let is_system = item
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|r| r == "system");
                    if is_system {
                        if let Some(content) = item.get("content") {
                            match content {
                                serde_json::Value::String(s) => {
                                    system_blocks.push(serde_json::json!({
                                        "type": "text",
                                        "text": s,
                                    }));
                                }
                                serde_json::Value::Array(arr) => {
                                    system_blocks.extend(arr.iter().cloned());
                                }
                                _ => {}
                            }
                        }
                    } else {
                        messages.push(item);
                    }
                }
            }
            match &req.grammar {
                GrammarConstraint::None | GrammarConstraint::JsonObject => {}
                GrammarConstraint::JsonSchema(s) => {
                    let _ = parse_validated_json_schema(s)?;
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            let mut parsed_tools = parse_anthropic_tools_json(req.tools_json.as_deref());
            let mut breakpoints_used = 0usize;
            if use_cache
                && let Some(ref mut tools) = parsed_tools
                && let Some(last_tool) = tools.last_mut().and_then(serde_json::Value::as_object_mut)
            {
                last_tool.insert(
                    "cache_control".to_owned(),
                    serde_json::json!({ "type": "ephemeral" }),
                );
                breakpoints_used += 1;
            }
            if use_cache
                && breakpoints_used < 4
                && let Some(last) = system_blocks
                    .last_mut()
                    .and_then(serde_json::Value::as_object_mut)
            {
                last.insert(
                    "cache_control".to_owned(),
                    serde_json::json!({ "type": "ephemeral" }),
                );
                breakpoints_used += 1;
            }
            if use_cache && breakpoints_used < 4 && messages.len() >= 2 {
                let target_idx = messages.len() - 2;
                if let Some(obj) = messages[target_idx].as_object_mut()
                    && let Some(content) = obj.remove("content")
                {
                    obj.insert("content".to_owned(), content_to_ephemeral_blocks(content));
                }
            }
            let mut body = serde_json::Map::new();
            body.insert("model".to_owned(), serde_json::json!(req.model_id));
            if !system_blocks.is_empty() {
                body.insert("system".to_owned(), serde_json::Value::Array(system_blocks));
            }
            body.insert("messages".to_owned(), serde_json::Value::Array(messages));
            body.insert(
                "max_tokens".to_owned(),
                serde_json::json!(req.max_output_tokens),
            );
            body.insert("stream".to_owned(), serde_json::json!(stream));
            if let Some(tools) = parsed_tools {
                body.insert("tools".to_owned(), serde_json::Value::Array(tools));
            }
            Ok(serde_json::Value::Object(body).to_string())
        }
        WireProtocol::OpenAiChat | WireProtocol::SrxRaw => {
            let mut body = serde_json::Map::new();
            body.insert("model".to_owned(), serde_json::json!(req.model_id));
            body.insert("messages".to_owned(), raw_messages);
            body.insert(
                "max_tokens".to_owned(),
                serde_json::json!(req.max_output_tokens),
            );
            body.insert("stream".to_owned(), serde_json::json!(stream));
            if let Some(tools) = parse_openai_tools_json(req.tools_json.as_deref()) {
                body.insert("tools".to_owned(), serde_json::Value::Array(tools));
            }
            if stream {
                body.insert(
                    "stream_options".to_owned(),
                    serde_json::json!({ "include_usage": true }),
                );
            }
            if use_cache && req.prefix_hash.0.0 != [0u8; 32] {
                body.insert(
                    "prompt_cache_key".to_owned(),
                    serde_json::Value::String(hex_32(&req.prefix_hash.0.0)),
                );
            }
            if !use_cache {
                body.insert("cache_prompt".to_owned(), serde_json::json!(false));
            }
            match &req.grammar {
                GrammarConstraint::None => {}
                GrammarConstraint::JsonObject => {
                    body.insert(
                        "response_format".to_owned(),
                        serde_json::json!({ "type": "json_object" }),
                    );
                }
                GrammarConstraint::JsonSchema(s) => {
                    let schema = parse_validated_json_schema(s)?;
                    body.insert(
                        "response_format".to_owned(),
                        serde_json::json!({
                            "type": "json_schema",
                            "json_schema": {
                                "name": "srx_structured_output",
                                "strict": true,
                                "schema": schema,
                            },
                        }),
                    );
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            Ok(serde_json::Value::Object(body).to_string())
        }
    }
}

fn parse_openai_tools_json(raw: Option<&str>) -> Option<Vec<serde_json::Value>> {
    let text = raw?.trim();
    if text.is_empty() {
        return None;
    }
    match serde_json::from_str::<serde_json::Value>(text).ok()? {
        serde_json::Value::Array(items) if !items.is_empty() => Some(items),
        _ => None,
    }
}

fn parse_anthropic_tools_json(raw: Option<&str>) -> Option<Vec<serde_json::Value>> {
    let items = parse_openai_tools_json(raw)?;
    let converted = items
        .into_iter()
        .map(|item| {
            if item.get("type").and_then(serde_json::Value::as_str) == Some("function")
                && let Some(func) = item.get("function")
            {
                let mut map = serde_json::Map::new();
                if let Some(name) = func.get("name") {
                    map.insert("name".to_owned(), name.clone());
                }
                if let Some(desc) = func.get("description") {
                    map.insert("description".to_owned(), desc.clone());
                }
                if let Some(params) = func.get("parameters") {
                    map.insert("input_schema".to_owned(), params.clone());
                }
                serde_json::Value::Object(map)
            } else {
                item
            }
        })
        .collect();
    Some(converted)
}

#[cfg(test)]
mod tools_json_tests {
    use super::*;

    #[test]
    fn loopback_request_body_emits_tools_for_openai_and_anthropic() {
        let req = LlmRequest {
            session: SessionId([1u8; 16]),
            idempotency_key: IdempotencyKey([2u8; 16]),
            prefix_hash: BlobDigest(ContentDigest([0u8; 32])),
            model_id: "m".to_owned(),
            intent: ModelIntent::Standard,
            cache_retention: CacheRetention::Default,
            grammar: GrammarConstraint::None,
            max_output_tokens: 64,
            messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
            tools_json: Some(crate::prompt::zone0_tools_json()),
        };
        let oai: serde_json::Value = serde_json::from_str(
            &build_loopback_request_body(WireProtocol::OpenAiChat, &req, false)
                .unwrap_or_else(|e| panic!("oai body: {e}")),
        )
        .unwrap_or_else(|e| panic!("oai json: {e}"));
        assert_eq!(oai["tools"].as_array().map(Vec::len), Some(9));
        let anth: serde_json::Value = serde_json::from_str(
            &build_loopback_request_body(WireProtocol::AnthropicMessages, &req, false)
                .unwrap_or_else(|e| panic!("anth body: {e}")),
        )
        .unwrap_or_else(|e| panic!("anth json: {e}"));
        assert_eq!(anth["tools"].as_array().map(Vec::len), Some(9));
        assert!(anth["tools"][0].get("input_schema").is_some());
        assert!(anth["tools"][0].get("name").is_some());
        assert_eq!(anth["tools"][8]["cache_control"]["type"], "ephemeral");

        let mut eph_req = req.clone();
        eph_req.cache_retention = CacheRetention::None;
        let anth_none: serde_json::Value = serde_json::from_str(
            &build_loopback_request_body(WireProtocol::AnthropicMessages, &eph_req, false)
                .unwrap_or_else(|e| panic!("anth none body: {e}")),
        )
        .unwrap_or_else(|e| panic!("anth none json: {e}"));
        assert!(anth_none["tools"][8].get("cache_control").is_none());

        let mut g_req = req.clone();
        g_req.grammar = GrammarConstraint::JsonObject;
        let oai_obj: serde_json::Value = serde_json::from_str(
            &build_loopback_request_body(WireProtocol::OpenAiChat, &g_req, false)
                .unwrap_or_else(|e| panic!("oai json_object: {e}")),
        )
        .unwrap_or_else(|e| panic!("parse oai json_object: {e}"));
        assert_eq!(oai_obj["response_format"]["type"], "json_object");

        g_req.grammar = GrammarConstraint::JsonSchema(r#"{"type":"object"}"#.to_owned());
        let oai_sch: serde_json::Value = serde_json::from_str(
            &build_loopback_request_body(WireProtocol::OpenAiChat, &g_req, false)
                .unwrap_or_else(|e| panic!("oai json_schema: {e}")),
        )
        .unwrap_or_else(|e| panic!("parse oai json_schema: {e}"));
        assert_eq!(oai_sch["response_format"]["type"], "json_schema");
        assert_eq!(oai_sch["response_format"]["json_schema"]["strict"], true);

        for bad in [
            GrammarConstraint::Ebnf("root ::= \"a\"".to_owned()),
            GrammarConstraint::JsonSchema("{bad".to_owned()),
            GrammarConstraint::JsonSchema("123".to_owned()),
        ] {
            let mut bad_req = req.clone();
            bad_req.grammar = bad;
            assert!(matches!(
                build_loopback_request_body(WireProtocol::OpenAiChat, &bad_req, false),
                Err(LlmError::GrammarRejected)
            ));
            assert!(matches!(
                build_loopback_request_body(WireProtocol::AnthropicMessages, &bad_req, false),
                Err(LlmError::GrammarRejected)
            ));
        }
    }

    #[test]
    fn decode_http_chunked_handles_extensions_and_rejects_bad_frames() {
        let ok = decode_http_chunked(b"5;ext=1\r\nhello\r\n6\r\n world\r\n0\r\n\r\n", 64)
            .unwrap_or_else(|e| panic!("chunked ok: {e}"));
        assert_eq!(ok, b"hello world");

        let with_trailer = decode_http_chunked(b"2\r\nok\r\n0\r\nX-End: 1\r\n\r\n", 64)
            .unwrap_or_else(|e| panic!("chunked trailer: {e}"));
        assert_eq!(with_trailer, b"ok");

        assert!(decode_http_chunked(b"5\r\nhi\r\n0\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b"5\r\nhello\r\n", 64).is_err());
        assert!(decode_http_chunked(b"5\r\nhello\r\n0\r\n\r\n", 4).is_err());
        assert!(decode_http_chunked(b"zz\r\nhello\r\n0\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b"2\r\nok\r\n0\r\n\r\nEXTRA\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b"2\r\nok\r\n0\r\nX-A: 1\r\n\r\nSMUGGLE\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b" 2\r\nok\r\n0\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b"2;ext=\rbad\r\nok\r\n0\r\n\r\n", 64).is_err());
        assert!(decode_http_chunked(b"2\r\nok\r\n0\r\nBad Trailer\r\n\r\n", 64).is_err());
    }
}

fn json_u32(val: &serde_json::Value, key: &str) -> u32 {
    val.get(key)
        .and_then(serde_json::Value::as_u64)
        .map(|n| n.min(u32::MAX as u64) as u32)
        .unwrap_or(0)
}

fn merge_loopback_usage(acc: &mut LlmUsage, val: &serde_json::Value) {
    let timings = val.get("timings").filter(|v| !v.is_null());
    let usage_objs = [
        val.pointer("/message/usage").filter(|v| !v.is_null()),
        val.get("usage").filter(|v| !v.is_null()),
    ];
    for u in usage_objs.into_iter().flatten() {
        let cached = u
            .get("prompt_tokens_details")
            .map(|d| json_u32(d, "cached_tokens"))
            .filter(|&v| v > 0)
            .or_else(|| Some(json_u32(u, "prompt_cache_hit_tokens")).filter(|&v| v > 0))
            .or_else(|| Some(json_u32(u, "cache_read_input_tokens")).filter(|&v| v > 0))
            .or_else(|| timings.map(|t| json_u32(t, "cache_n")).filter(|&v| v > 0))
            .unwrap_or(0);
        let write = json_u32(u, "cache_creation_input_tokens");
        let input = {
            let p = json_u32(u, "prompt_tokens");
            let i = json_u32(u, "input_tokens");
            if p > 0 {
                p
            } else if i > 0 {
                i
            } else if let Some(t) = timings {
                let pn = json_u32(t, "prompt_n");
                if pn > 0 { cached.saturating_add(pn) } else { 0 }
            } else {
                0
            }
        };
        let output = {
            let c = json_u32(u, "completion_tokens");
            let o = json_u32(u, "output_tokens");
            if c > 0 {
                c
            } else if o > 0 {
                o
            } else {
                timings.map(|t| json_u32(t, "predicted_n")).unwrap_or(0)
            }
        };
        if input > 0 {
            acc.input_tokens = input;
        }
        if cached > 0 {
            acc.cached_input_tokens = cached;
        }
        if write > 0 {
            acc.cache_creation_input_tokens = write;
        }
        acc.output_tokens = acc.output_tokens.max(output);
    }
    if usage_objs.iter().all(Option::is_none)
        && let Some(t) = timings
    {
        let cached = json_u32(t, "cache_n");
        let prompt_n = json_u32(t, "prompt_n");
        let predicted_n = json_u32(t, "predicted_n");
        let input = cached.saturating_add(prompt_n);
        if input > 0 {
            acc.input_tokens = input;
        }
        if cached > 0 {
            acc.cached_input_tokens = cached;
        }
        acc.output_tokens = acc.output_tokens.max(predicted_n);
    }
}

impl LoopbackProxyTransport {
    /// Creates a strictly loopback HTTP/1.1 transport.
    pub fn new(host: &str, port: u16) -> Result<Self, LlmError> {
        let ip: std::net::IpAddr = host.parse().map_err(|_| LlmError::NonLoopbackRejected {
            endpoint: format!("{host}:{port}"),
        })?;
        if !ip.is_loopback() || port == 0 {
            return Err(LlmError::NonLoopbackRejected {
                endpoint: format!("{host}:{port}"),
            });
        }
        Ok(Self {
            host: host.to_owned(),
            port,
            protocol: WireProtocol::OpenAiChat,
        })
    }

    /// Selects the wire dialect for requests and responses.
    pub fn with_protocol(mut self, protocol: WireProtocol) -> Self {
        self.protocol = protocol;
        self
    }

    async fn send_http(
        &self,
        account: &AccountHandle,
        req: &LlmRequest,
        stream: bool,
    ) -> Result<(u16, String), LlmError> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        if account.0.trim().is_empty()
            || account.0.len() > MAX_LOOPBACK_ACCOUNT_BYTES
            || account
                .0
                .chars()
                .any(|c| c == '\0' || c.is_control() || is_bidi_or_tag(c))
        {
            return Err(LlmError::TransportFailed {
                detail: "invalid, control, or bidi/tag character in account handle".to_owned(),
            });
        }
        let addr = std::net::SocketAddr::new(
            self.host
                .parse()
                .map_err(|_| LlmError::NonLoopbackRejected {
                    endpoint: format!("{}:{}", self.host, self.port),
                })?,
            self.port,
        );
        let path = match self.protocol {
            WireProtocol::AnthropicMessages => "/v1/messages",
            WireProtocol::OpenAiChat | WireProtocol::SrxRaw => "/v1/chat/completions",
        };
        let body = build_loopback_request_body(self.protocol, req, stream)?;
        let host_hdr = if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        };
        let anth_hdr = if self.protocol == WireProtocol::AnthropicMessages {
            format!("anthropic-version: {ANTHROPIC_API_VERSION}\r\n")
        } else {
            String::new()
        };
        let http_req = format!(
            "POST {path} HTTP/1.1\r\nHost: {host_hdr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{anth_hdr}X-Srx-Account: {}\r\n\r\n{body}",
            body.len(),
            account.0
        );
        const MAX_BODY: usize = 4 * 1024 * 1024;
        let raw = tokio::time::timeout(
            std::time::Duration::from_millis(LOOPBACK_HTTP_TIMEOUT_MS),
            async {
                let mut sock = tokio::net::TcpStream::connect(addr).await.map_err(|e| {
                    LlmError::TransportFailed {
                        detail: format!("connect {addr}: {e}"),
                    }
                })?;
                sock.write_all(http_req.as_bytes()).await.map_err(|e| {
                    LlmError::TransportFailed {
                        detail: format!("write request: {e}"),
                    }
                })?;
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                loop {
                    let n = sock
                        .read(&mut buf)
                        .await
                        .map_err(|e| LlmError::TransportFailed {
                            detail: format!("read response: {e}"),
                        })?;
                    if n == 0 {
                        break;
                    }
                    if raw.len().saturating_add(n) > MAX_BODY {
                        return Err(LlmError::TransportFailed {
                            detail: "response exceeded 4 MiB cap".to_owned(),
                        });
                    }
                    raw.extend_from_slice(&buf[..n]);
                }
                Ok::<Vec<u8>, LlmError>(raw)
            },
        )
        .await
        .map_err(|_| LlmError::TransportFailed {
            detail: "loopback HTTP request timed out".to_owned(),
        })??;

        let Some(split) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
            return Err(LlmError::TransportFailed {
                detail: "malformed HTTP response".to_owned(),
            });
        };
        let head = std::str::from_utf8(&raw[..split]).map_err(|_| LlmError::TransportFailed {
            detail: "non-UTF-8 HTTP response headers".to_owned(),
        })?;
        let mut lines = head.split("\r\n");
        let status_line = lines.next().ok_or_else(|| LlmError::TransportFailed {
            detail: "missing HTTP status line".to_owned(),
        })?;
        if status_line.contains('\r') || status_line.contains('\n') {
            return Err(LlmError::TransportFailed {
                detail: "bare CR/LF in HTTP status line".to_owned(),
            });
        }
        let after_ver = status_line
            .strip_prefix("HTTP/1.1 ")
            .or_else(|| status_line.strip_prefix("HTTP/1.0 "))
            .ok_or_else(|| LlmError::TransportFailed {
                detail: "unsupported HTTP response version".to_owned(),
            })?;
        let code_str = after_ver
            .split_once(' ')
            .map_or(after_ver, |(code, _)| code);
        if code_str.len() != 3 || !code_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(LlmError::TransportFailed {
                detail: "malformed HTTP status code".to_owned(),
            });
        }
        let status: u16 = code_str.parse().map_err(|_| LlmError::TransportFailed {
            detail: "missing HTTP status".to_owned(),
        })?;
        if !(100..=599).contains(&status) {
            return Err(LlmError::TransportFailed {
                detail: "out-of-range HTTP status code".to_owned(),
            });
        }
        let mut is_chunked = false;
        let mut content_length: Option<usize> = None;
        for line in lines {
            if line.contains('\r') || line.contains('\n') {
                return Err(LlmError::TransportFailed {
                    detail: "bare CR/LF in HTTP response header".to_owned(),
                });
            }
            let Some((k, v)) = line.split_once(':') else {
                return Err(LlmError::TransportFailed {
                    detail: "malformed HTTP response header line".to_owned(),
                });
            };
            if k.is_empty() || !k.bytes().all(is_http_token_byte) {
                return Err(LlmError::TransportFailed {
                    detail: "invalid HTTP response header name".to_owned(),
                });
            }
            let val = v.trim_matches(|c| c == ' ' || c == '\t');
            if k.eq_ignore_ascii_case("transfer-encoding") {
                if is_chunked || !val.eq_ignore_ascii_case("chunked") {
                    return Err(LlmError::TransportFailed {
                        detail: "unsupported or duplicate transfer-encoding header".to_owned(),
                    });
                }
                is_chunked = true;
            } else if k.eq_ignore_ascii_case("content-length") {
                if content_length.is_some() {
                    return Err(LlmError::TransportFailed {
                        detail: "duplicate content-length header".to_owned(),
                    });
                }
                if val.is_empty() || !val.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(LlmError::TransportFailed {
                        detail: "invalid content-length header".to_owned(),
                    });
                }
                let cl: usize = val.parse().map_err(|_| LlmError::TransportFailed {
                    detail: "content-length overflow".to_owned(),
                })?;
                if cl > MAX_BODY {
                    return Err(LlmError::TransportFailed {
                        detail: "content-length exceeded 4 MiB cap".to_owned(),
                    });
                }
                content_length = Some(cl);
            }
        }
        if is_chunked && content_length.is_some() {
            return Err(LlmError::TransportFailed {
                detail: "conflicting transfer-encoding and content-length headers".to_owned(),
            });
        }
        let body_bytes = &raw[split + 4..];
        let decoded_body = if is_chunked {
            decode_http_chunked(body_bytes, MAX_BODY)?
        } else {
            if let Some(cl) = content_length
                && body_bytes.len() != cl
            {
                return Err(LlmError::TransportFailed {
                    detail: "HTTP body length mismatch with Content-Length".to_owned(),
                });
            }
            body_bytes.to_vec()
        };
        let resp_body = String::from_utf8_lossy(&decoded_body).into_owned();
        if status == 402 {
            return Err(LlmError::BillingExhausted);
        }
        if status == 401 || status == 403 {
            return Err(LlmError::PermissionDenied { status });
        }
        if status == 429 || status == 529 {
            return Err(LlmError::RateLimited {
                retry_after_ms: 1_000,
            });
        }
        if !(200..300).contains(&status) {
            let snippet = sanitize_http_error_snippet(&resp_body, MAX_LOOPBACK_ERR_SNIPPET_BYTES);
            return Err(LlmError::TransportFailed {
                detail: format!("unexpected HTTP status {status}: {snippet}"),
            });
        }
        Ok((status, resp_body))
    }
}

#[async_trait]
impl LlmTransport for LoopbackProxyTransport {
    async fn complete(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        let (_status, body) = self.send_http(account, &req, false).await?;
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) {
            let text = if self.protocol == WireProtocol::AnthropicMessages
                && let Some(blocks) = val.get("content").and_then(serde_json::Value::as_array)
            {
                let mut out = String::new();
                for block in blocks {
                    let kind = block.get("type").and_then(serde_json::Value::as_str);
                    if kind != Some("thinking")
                        && let Some(t) = block.get("text").and_then(serde_json::Value::as_str)
                    {
                        out.push_str(t);
                    }
                }
                if out.is_empty() { body.clone() } else { out }
            } else {
                val.pointer("/choices/0/message/content")
                    .or_else(|| val.pointer("/content/0/text"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(&body)
                    .to_owned()
            };
            let mut usage = LlmUsage {
                input_tokens: 0,
                cached_input_tokens: 0,
                cache_creation_input_tokens: 0,
                output_tokens: 0,
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            };
            merge_loopback_usage(&mut usage, &val);
            return Ok((text, usage));
        }
        Ok((
            body,
            LlmUsage {
                input_tokens: 0,
                cached_input_tokens: 0,
                cache_creation_input_tokens: 0,
                output_tokens: 0,
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            },
        ))
    }

    async fn stream(
        &self,
        account: &AccountHandle,
        req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        let (_status, body) = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
            res = self.send_http(account, &req, true) => res?,
        };
        let mut chunks = Vec::new();
        let mut seq = 1u64;
        let mut usage = LlmUsage {
            input_tokens: 0,
            cached_input_tokens: 0,
            cache_creation_input_tokens: 0,
            output_tokens: 0,
            cache_miss_reason: None,
            estimated_usd_micros: 0,
        };
        for line in body.lines() {
            let trimmed = line.trim();
            if let Some(payload) = trimmed.strip_prefix("data:") {
                let data = payload.trim();
                if data == "[DONE]" {
                    break;
                }
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(err_obj) = val.get("error").filter(|v| !v.is_null()) {
                        let code = sanitize_stream_error_code(
                            err_obj
                                .get("type")
                                .or_else(|| err_obj.get("code"))
                                .and_then(serde_json::Value::as_str),
                        );
                        return Err(LlmError::TransportFailed {
                            detail: format!("loopback stream error: {code}"),
                        });
                    }
                    merge_loopback_usage(&mut usage, &val);
                    let delta = val
                        .pointer("/choices/0/delta/content")
                        .or_else(|| val.pointer("/delta/text"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if !delta.is_empty() {
                        chunks.push(StreamChunk {
                            seq,
                            text_delta: delta.to_owned(),
                            done: false,
                            usage: None,
                        });
                        seq = seq.saturating_add(1);
                    }
                }
            }
        }
        chunks.push(StreamChunk {
            seq,
            text_delta: String::new(),
            done: true,
            usage: Some(usage.clone()),
        });
        Ok((chunks, usage))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}

/// Redacted log wrapper around `srx_proto::SessionId`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RedactedSessionId(pub SessionId);

impl fmt::Debug for RedactedSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionId([redacted-16b])")
    }
}

/// Turn admission mode for operator messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InboxMode {
    Steer,
    Queue,
}

/// Token budget for system prompt assembly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PromptBudget {
    Minimal,
    Full,
}

/// Execution tier for native and optional BYO CLI agents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ByoExecutionTier {
    NativeCedar,
    ByoProxyInjected,
    ByoOAuthEscrow,
}

/// Signal source that authorizes a [`FencedSessionPivot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PivotSource {
    Hook,
    Osc7501Fallback,
}

/// Fallback window (`120 s`) before `OSC 7501` idle detection authorizes a pivot.
pub const OSC7501_FALLBACK_WINDOW_MS: u64 = 120_000;

/// Fenced pivot record that moves between Chat-UI and interactive `srx-pty --resume`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FencedSessionPivot {
    pub provider_session_id: String,
    pub tier: ByoExecutionTier,
    pub source: PivotSource,
    pub idle_fence_confirmed: bool,
    pub elapsed_since_output_ms: u64,
}

impl FencedSessionPivot {
    /// Checks whether the session may pivot safely at a turn boundary.
    pub fn can_pivot(&self) -> bool {
        if !self.idle_fence_confirmed || self.provider_session_id.trim().is_empty() {
            return false;
        }
        match self.source {
            PivotSource::Hook => true,
            PivotSource::Osc7501Fallback => {
                self.elapsed_since_output_ms >= OSC7501_FALLBACK_WINDOW_MS
            }
        }
    }
}

/// Three-value tool response aligned with lossless CAS compaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    pub output_summary: String,
    pub cas_hash: Option<BlobDigest>,
    pub raw_byte_len: u64,
    pub trust_rank: TrustRank,
    pub metadata_json: String,
}

/// Delta-only disk-backed browser snapshot handle (`W-07`, `V-AGT-09`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserSnapshotRef {
    pub snapshot_id: ContentDigest,
    pub delta_from: Option<ContentDigest>,
    pub element_refs_digest: ContentDigest,
    pub inline_token_cap: u32,
}

impl BrowserSnapshotRef {
    pub const DEFAULT_INLINE_TOKEN_CAP: u32 = 1500;
}

/// Four-mode scope rule for `AGENTS.md` and `.srx/rules/*.md` (`U-02`, `V-AGT-10`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RuleApplyMode {
    AlwaysApply,
    GlobMatch { globs: Vec<String> },
    Relevance,
    Manual,
}

/// Canonical per-mode and per-session MCP server allowlist re-exported from `srx-proto` (`U-05`).
pub use srx_proto::McpScopePolicy;

/// Compact tool stub for lazy discovery (`50-100` tokens).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolStub {
    pub name: String,
    pub summary_stub: String,
    pub schema_digest: BlobDigest,
}

/// Deterministic invariant snapshot captured before compaction (`U-06`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreCompressSnapshot {
    pub session_id: SessionId,
    pub snapshot_digest: ContentDigest,
    pub invariants: Vec<String>,
    pub open_task_ids: Vec<String>,
    pub captured_ns: i64,
}

/// Outbound `ACP` event that separates stable `v1` calls from draft `v2` extensions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AcpEvent {
    V1TextDelta {
        seq: u64,
        text: String,
    },
    V1DiffPreview {
        seq: u64,
        change_id: ChangeId,
        unified_diff: String,
    },
    V2PlanUpdate {
        seq: u64,
        dag_json: String,
    },
    V2SubagentState {
        seq: u64,
        child_session: SessionId,
        state: String,
    },
}

/// Supported account providers that switch opaque handles (`FF-030`, `FF-031`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccountProvider {
    Claude,
    Codex,
    OpenCode,
    Agy,
    Devin,
    CursorApiKey,
    GrokApiKey,
    OpenAiApiKey,
    AnthropicApiKey,
    GeminiApiKey,
    DeepSeekApiKey,
    MistralApiKey,
    OpenRouterApiKey,
}

/// Complete list of all `13` supported account and quota providers (`FF-031`).
pub const ALL_ACCOUNT_PROVIDERS: [AccountProvider; 13] = [
    AccountProvider::Claude,
    AccountProvider::Codex,
    AccountProvider::OpenCode,
    AccountProvider::Agy,
    AccountProvider::Devin,
    AccountProvider::CursorApiKey,
    AccountProvider::GrokApiKey,
    AccountProvider::OpenAiApiKey,
    AccountProvider::AnthropicApiKey,
    AccountProvider::GeminiApiKey,
    AccountProvider::DeepSeekApiKey,
    AccountProvider::MistralApiKey,
    AccountProvider::OpenRouterApiKey,
];

impl AccountProvider {
    /// Returns the stable lowercase provider identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::OpenCode => "opencode",
            Self::Agy => "agy",
            Self::Devin => "devin",
            Self::CursorApiKey => "cursor-api-key",
            Self::GrokApiKey => "grok-api-key",
            Self::OpenAiApiKey => "openai-api-key",
            Self::AnthropicApiKey => "anthropic-api-key",
            Self::GeminiApiKey => "gemini-api-key",
            Self::DeepSeekApiKey => "deepseek-api-key",
            Self::MistralApiKey => "mistral-api-key",
            Self::OpenRouterApiKey => "openrouter-api-key",
        }
    }
}

/// Snapshot that tracks rate limits and quotas from response headers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuotaWindow {
    pub provider_id: String,
    pub remaining_requests: Option<u64>,
    pub remaining_tokens: Option<u64>,
    pub reset_credits: Option<u64>,
    pub reset_at_ns: i64,
}

/// Supported git forge ecosystems (`V-AGT-23`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ForgeKind {
    GitHub,
    GitLab,
    BitbucketCloud,
    AzureDevOps,
    Gitea,
}

/// Summary of one pull request returned by a [`ForgeProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestSummary {
    pub number: u64,
    pub title: String,
    pub head_ref: String,
    pub base_ref: String,
    pub state: String,
}

/// Summary of one open issue returned by a [`ForgeProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub url: String,
}

/// Result when a [`ForgeProvider`] creates one issue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedIssue {
    pub number: u64,
    pub url: String,
}

/// Typed errors emitted by `srx-agent`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AgentError {
    #[error("stale hash anchor at line {line}")]
    StaleAnchor { line: u32 },
    #[error("policy denied action: {reason}")]
    PolicyDenied { reason: String },
    #[error("cas blob not found")]
    CasNotFound,
    #[error("prompt budget exceeded: {tokens} tokens")]
    PromptBudgetExceeded { tokens: u32 },
    #[error("compaction spiral limit reached: {count}")]
    CompactionSpiral { count: u8 },
    #[error("goal loop halted: {reason}")]
    GoalHalted { reason: String },
    #[error("loop thrash detected: {reason}")]
    LoopThrash { reason: String },
    #[error("foreign origin redirect blocked: {target}")]
    OriginMismatch { target: String },
    #[error("digest mismatch for report confirmation")]
    DigestMismatch,
    #[error("secret detected in outbound payload")]
    SecretBlocked,
    #[error("checkpoint not found for turn {turn_id}")]
    CheckpointNotFound { turn_id: u64 },
    #[error("transport failed: {detail}")]
    TransportFailed { detail: String },
}

/// Zero-dependency seam for tool execution backends (`design/roadmap.md` Section 3.3).
#[async_trait]
pub trait ToolProvider: Send + Sync + 'static {
    async fn execute(&self, tool_name: &str, args_json: &str) -> Result<ToolResult, AgentError>;
}

/// Zero-dependency seam for repository inspection backends.
#[async_trait]
pub trait RepoInspector: Send + Sync + 'static {
    async fn read_head_file(&self, rel_path: &str) -> Result<Option<String>, AgentError>;
}

/// Zero-dependency seam for read-only issue trackers.
#[async_trait]
pub trait IssueTrackerProvider: Send + Sync + 'static {
    async fn search_issues(&self, query: &str, limit: u16)
    -> Result<Vec<IssueSummary>, AgentError>;
}

/// Zero-dependency seam that keeps `srx-onnx` and `ort` out of `srx-agent`.
#[async_trait]
pub trait OnnxProvider: Send + Sync + 'static {
    async fn embed(&self, text: &str) -> Result<Vec<f32>, AgentError>;
}

/// Lossless byte-span reader exposed to the agent loop.
#[async_trait]
pub trait CasStore: Send + Sync + 'static {
    async fn put(&self, bytes: &[u8]) -> Result<BlobDigest, AgentError>;
    async fn read_cas_span(
        &self,
        hash: BlobDigest,
        offset: u64,
        len: u32,
    ) -> Result<Vec<u8>, AgentError>;
}

/// Deterministic pre-compaction lifecycle hook (`U-06`).
#[async_trait]
pub trait PreCompressHook: Send + Sync + 'static {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError>;
}

#[async_trait]
impl PreCompressHook for std::sync::Arc<dyn PreCompressHook> {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError> {
        (**self)
            .snapshot_before_compress(session_id, invariants, open_task_ids)
            .await
    }
}

/// Default deterministic [`PreCompressHook`] that hashes JCS-encoded invariants and open tasks.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultPreCompressHook;

#[async_trait]
impl PreCompressHook for DefaultPreCompressHook {
    async fn snapshot_before_compress(
        &self,
        session_id: SessionId,
        invariants: Vec<String>,
        open_task_ids: Vec<String>,
    ) -> Result<PreCompressSnapshot, AgentError> {
        let jcs = srx_kernel::to_jcs(&serde_json::json!({
            "session_id": session_id,
            "invariants": invariants,
            "open_task_ids": open_task_ids,
        }))
        .map_err(|e| AgentError::PolicyDenied {
            reason: format!("pre-compress jcs failed: {e}"),
        })?;
        let snapshot_digest = crate::sha256_blob(jcs.as_bytes()).0;
        let captured_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
            .unwrap_or(0);
        Ok(PreCompressSnapshot {
            session_id,
            snapshot_digest,
            invariants,
            open_task_ids,
            captured_ns,
        })
    }
}

/// Sandboxed command execution boundary for built-in workspace tools.
pub trait CommandRunner: Send + Sync + 'static {
    /// Executes `program` with `args` inside `cwd` under the requested sandbox and egress tier.
    #[allow(clippy::too_many_arguments)]
    fn run(
        &self,
        program: &str,
        args: &[String],
        cwd: &std::path::Path,
        sandbox: srx_proto::SandboxTier,
        egress: srx_proto::EgressTier,
        max_output_bytes: usize,
        timeout: std::time::Duration,
    ) -> Result<String, String>;
}

/// Isolation trait that wraps `srx-mcp` behind `AgentPolicyGate` (`U-05`).
#[async_trait]
pub trait McpBridge: Send + Sync + 'static {
    async fn list_tool_stubs(&self, server_id: &str) -> Result<Vec<ToolStub>, AgentError>;
    async fn mcp_search(
        &self,
        scope: &McpScopePolicy,
        query: &str,
        limit: usize,
        policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError>;
    async fn list_prompts(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        policy_applied: bool,
    ) -> Result<Vec<ToolStub>, AgentError>;
    async fn read_resource(
        &self,
        scope: &McpScopePolicy,
        server_id: &str,
        uri: &str,
        policy_applied: bool,
    ) -> Result<ToolResult, AgentError>;
    async fn call_tool(
        &self,
        server_id: &str,
        tool_name: &str,
        args_json: &str,
        policy_applied: bool,
    ) -> Result<ToolResult, AgentError>;
}

/// Outbound contract that speaks `ACP v1` core and isolated `v2` extensions.
#[async_trait]
pub trait AcpClient: Send + Sync + 'static {
    async fn emit_update(&self, session: SessionId, event: AcpEvent) -> Result<(), AgentError>;
    async fn request_approval(
        &self,
        session: SessionId,
        risk: ActionRisk,
        summary: String,
    ) -> Result<PolicyVerdict, AgentError>;
}

/// Opaque account handle store (zero plaintext secret reads).
#[async_trait]
pub trait AccountProfileStore: Send + Sync + 'static {
    async fn list_handles(
        &self,
        provider: AccountProvider,
    ) -> Result<Vec<AccountHandle>, AgentError>;
    async fn activate_handle(
        &self,
        provider: AccountProvider,
        handle: &AccountHandle,
    ) -> Result<(), AgentError>;
}

/// Rate-limit header tracker.
pub trait QuotaTracker: Send + Sync {
    fn record_headers(&self, provider_id: &str, headers: &[(String, String)], now_ns: i64);
    fn snapshot(&self, provider_id: &str) -> Option<QuotaWindow>;
}

/// Unified five-forge interface invoked strictly through host `srx-proxy`.
#[async_trait]
pub trait ForgeProvider: Send + Sync + 'static {
    async fn negotiate_version(
        &self,
        policy: &crate::ForgeOriginPolicy,
    ) -> Result<String, AgentError>;
    async fn fetch_pull_request(
        &self,
        repo: &str,
        number: u64,
    ) -> Result<PullRequestSummary, AgentError>;
    async fn merge_stack_through(
        &self,
        stack_id: &str,
        receipt: &ApprovalReceipt,
    ) -> Result<(), AgentError>;
    async fn search_open_issues(
        &self,
        repo: &str,
        query: &str,
        limit: u16,
    ) -> Result<Vec<IssueSummary>, AgentError>;
    async fn create_issue(
        &self,
        repo: &str,
        draft: &ReportDraft,
        confirmed_sha256: &Sha256Digest,
    ) -> Result<CreatedIssue, AgentError>;
}

/// Journal entry state for crash-safe tool reconciliation (`V-AGT-20`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolExecState {
    Dispatched,
    Completed { digest: ContentDigest },
    Reconciled { note: String },
}

/// One row inside [`crate::ToolExecJournal`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolExecRecord {
    pub idempotency_key: IdempotencyKey,
    pub tool_name: String,
    pub state: ToolExecState,
}

/// Closed `6 + 2` role identifiers for functional swarms (`Observer` and `Council` default off).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwarmRoleId {
    Coordinator,
    Planner,
    Explorer,
    Builder,
    Verifier,
    Reviewer,
    Observer,
    Council,
}

/// Descriptor for one built-in or opt-in functional swarm role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwarmRoleDescriptor {
    pub id: SwarmRoleId,
    pub name: &'static str,
    pub summary: &'static str,
    pub opt_in: bool,
    pub read_only: bool,
    pub enabled: bool,
}

/// Registry that holds the 6 built-in functional roles and 2 disabled-by-default opt-ins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwarmRoleRegistry {
    roles: Vec<SwarmRoleDescriptor>,
}

impl Default for SwarmRoleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl SwarmRoleRegistry {
    /// Creates the default registry with 6 built-in roles enabled and opt-ins disabled.
    pub fn new() -> Self {
        Self::with_toggles(false, false)
    }

    /// Creates a registry that applies `UserGlobalSwarmConfig` opt-in toggles.
    pub fn with_toggles(observer: bool, council: bool) -> Self {
        let roles = vec![
            SwarmRoleDescriptor {
                id: SwarmRoleId::Coordinator,
                name: "Coordinator",
                summary: "Sequences tasks, budgets, and human approval gates.",
                opt_in: false,
                read_only: false,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Planner,
                name: "Planner",
                summary: "Produces read-only PlanProposalBatch DAGs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Explorer,
                name: "Explorer",
                summary: "Gathers bounded local or public scout briefs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Builder,
                name: "Builder",
                summary: "Applies isolated worktree edits within assigned globs.",
                opt_in: false,
                read_only: false,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Verifier,
                name: "Verifier",
                summary: "Runs deterministic build, test, and negative-detector checks.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Reviewer,
                name: "Reviewer",
                summary: "Performs blind cold audit against sanitized briefs and diffs.",
                opt_in: false,
                read_only: true,
                enabled: true,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Observer,
                name: "Observer",
                summary: "Optional read-only telemetry watcher (disabled by default).",
                opt_in: true,
                read_only: true,
                enabled: observer,
            },
            SwarmRoleDescriptor {
                id: SwarmRoleId::Council,
                name: "Council",
                summary: "Optional bounded multi-round critique (v0.2.0, disabled by default).",
                opt_in: true,
                read_only: true,
                enabled: council,
            },
        ];
        Self { roles }
    }

    /// Returns all currently enabled roles.
    pub fn active_roles(&self) -> Vec<&SwarmRoleDescriptor> {
        self.roles.iter().filter(|r| r.enabled).collect()
    }

    /// Returns extra Zone 0 token cost contributed by enabled opt-in roles (`0` when disabled).
    pub fn zone0_role_tokens(&self) -> u32 {
        self.roles
            .iter()
            .filter(|r| r.opt_in && r.enabled)
            .map(|r| crate::approx_tokens(r.name) + crate::approx_tokens(r.summary))
            .sum()
    }

    /// Looks up one role descriptor by identifier.
    pub fn get(&self, id: SwarmRoleId) -> Option<&SwarmRoleDescriptor> {
        self.roles.iter().find(|r| r.id == id)
    }
}

/// Mirror completeness state returned over IPC from `0F` `srx-index` (`0x0800..=0x08FF`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapCompleteness {
    Complete,
    Partial,
    Stale,
}

/// IPC request envelope sent to `srx-index` with no link to `srx-index` or `tree-sitter`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapQueryRequest {
    pub rpc_kind: u16,
    pub query: String,
    pub symbol: Option<String>,
    pub max_depth: u8,
}

impl MapQueryRequest {
    /// Constructs a canonical read-only `/map` query for `INDEX_RANGE_START` (`0x0800`).
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            rpc_kind: srx_proto::rpc_kind::INDEX_RANGE_START,
            query: query.into(),
            symbol: None,
            max_depth: 2,
        }
    }
}

/// Compact symbol node returned over the `MapProvider` IPC seam.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapNodeSummary {
    pub symbol_id: String,
    pub kind: String,
    pub file_id: String,
    pub line: u32,
}

/// IPC response returned by [`MapProvider`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapQueryResponse {
    pub completeness: MapCompleteness,
    pub nodes: Vec<MapNodeSummary>,
    pub edges: Vec<(String, String, String)>,
    pub cas_overflow: bool,
    pub offline_capable: bool,
}

/// Zero-dependency IPC seam to `0F` `srx-index` (`0x0800..=0x08FF`).
#[async_trait]
pub trait MapProvider: Send + Sync + 'static {
    async fn query_map(&self, req: &MapQueryRequest) -> Result<MapQueryResponse, AgentError>;
}
