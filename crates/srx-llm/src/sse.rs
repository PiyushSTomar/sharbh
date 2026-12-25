//! Bounded HTTP/1.1 chunked decoder and incremental OpenAI/Anthropic SSE parser.

use crate::{GrammarConstraint, LlmError, LlmRequest, LlmUsage};
use serde::{Deserialize, Serialize};

/// Maximum buffered bytes allowed for one Server-Sent Event (`1 MiB`).
pub const MAX_SSE_EVENT_BYTES: usize = 1024 * 1024;
/// Maximum `data:` lines allowed in one Server-Sent Event.
pub const MAX_SSE_DATA_LINES: usize = 16_384;
/// Maximum hex digits accepted in one chunk-size header line.
const MAX_CHUNK_SIZE_LINE_BYTES: usize = 64;

/// Wire protocol spoken by [`crate::LoopbackProxyTransport`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WireProtocol {
    /// Legacy Sharbh loopback JSON protocol (`/v1/complete`).
    #[default]
    SrxLoopback,
    /// OpenAI Chat Completions JSON and SSE protocol (`/v1/chat/completions`).
    OpenAiChat,
    /// OpenAI Responses API JSON and SSE protocol (`/v1/responses`).
    OpenAiResponses,
    /// Anthropic Messages JSON and SSE protocol (`/v1/messages`).
    AnthropicMessages,
    /// Google Gemini `streamGenerateContent` protocol.
    GoogleGemini,
    /// AWS Bedrock Converse protocol.
    AwsBedrockConverse,
}

impl WireProtocol {
    /// Returns the default HTTP request path for this protocol.
    pub const fn default_path(self) -> &'static str {
        match self {
            Self::SrxLoopback => "/v1/complete",
            Self::OpenAiChat => "/v1/chat/completions",
            Self::OpenAiResponses => "/v1/responses",
            Self::AnthropicMessages => "/v1/messages",
            Self::GoogleGemini => "/v1beta/models/generateContent",
            Self::AwsBedrockConverse => "/converse",
        }
    }

    /// Parses a CLI protocol name.
    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "srx" | "loopback" | "srx-loopback" => Some(Self::SrxLoopback),
            "openai" | "openai-chat" | "chat" => Some(Self::OpenAiChat),
            "openai-responses" | "responses" | "opencode-zen-responses" => {
                Some(Self::OpenAiResponses)
            }
            "anthropic" | "anthropic-messages" | "messages" => Some(Self::AnthropicMessages),
            "google" | "gemini" | "google-gemini" => Some(Self::GoogleGemini),
            "bedrock" | "aws-bedrock" | "converse" => Some(Self::AwsBedrockConverse),
            _ => None,
        }
    }
}

/// One decoded Server-Sent Event frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

/// Incremental delta extracted from one SSE event payload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedSseDelta {
    pub text_delta: String,
    pub reasoning_delta: String,
    pub tool_call_delta: Option<String>,
    pub usage: Option<LlmUsage>,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChunkState {
    SizeLine,
    Data(usize),
    DataCr,
    DataLf,
    Done,
}

/// Bounded incremental HTTP/1.1 `Transfer-Encoding: chunked` decoder.
#[derive(Debug)]
pub struct ChunkedDecoder {
    state: ChunkState,
    line_buf: Vec<u8>,
    max_total_bytes: u64,
    total_decoded: u64,
}

impl ChunkedDecoder {
    /// Creates a decoder capped at `max_total_bytes`.
    pub fn new(max_total_bytes: u64) -> Self {
        Self {
            state: ChunkState::SizeLine,
            line_buf: Vec::new(),
            max_total_bytes,
            total_decoded: 0,
        }
    }

    /// Returns `true` when the terminating zero-length chunk arrived.
    pub fn is_done(&self) -> bool {
        self.state == ChunkState::Done
    }

    /// Decodes `input` bytes and appends payload bytes to `out`.
    pub fn feed(&mut self, input: &[u8], out: &mut Vec<u8>) -> Result<(), LlmError> {
        let mut idx = 0usize;
        while idx < input.len() {
            match self.state {
                ChunkState::Done => return Ok(()),
                ChunkState::SizeLine => {
                    let b = input[idx];
                    idx += 1;
                    if b == b'\n' {
                        let line = if self.line_buf.last() == Some(&b'\r') {
                            &self.line_buf[..self.line_buf.len() - 1]
                        } else {
                            &self.line_buf[..]
                        };
                        let text =
                            std::str::from_utf8(line).map_err(|_| LlmError::TransportFailed {
                                detail: "invalid UTF-8 in chunk size line".to_owned(),
                            })?;
                        let size_hex = text.split(';').next().unwrap_or_default().trim();
                        if size_hex.is_empty() || !size_hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                            return Err(LlmError::TransportFailed {
                                detail: "invalid hex chunk size".to_owned(),
                            });
                        }
                        let size = usize::from_str_radix(size_hex, 16).map_err(|_| {
                            LlmError::TransportFailed {
                                detail: "chunk size overflow".to_owned(),
                            }
                        })?;
                        self.line_buf.clear();
                        if size == 0 {
                            self.state = ChunkState::Done;
                        } else if (size as u64) > self.max_total_bytes
                            || self.total_decoded.saturating_add(size as u64) > self.max_total_bytes
                        {
                            return Err(LlmError::TransportFailed {
                                detail: "chunked response exceeded maximum size".to_owned(),
                            });
                        } else {
                            self.state = ChunkState::Data(size);
                        }
                    } else {
                        if self.line_buf.len() >= MAX_CHUNK_SIZE_LINE_BYTES {
                            return Err(LlmError::TransportFailed {
                                detail: "chunk size line exceeded limit".to_owned(),
                            });
                        }
                        self.line_buf.push(b);
                    }
                }
                ChunkState::Data(remaining) => {
                    let take = remaining.min(input.len() - idx);
                    let next_total = self.total_decoded.saturating_add(take as u64);
                    if next_total > self.max_total_bytes {
                        return Err(LlmError::TransportFailed {
                            detail: "chunked response exceeded maximum size".to_owned(),
                        });
                    }
                    out.extend_from_slice(&input[idx..idx + take]);
                    self.total_decoded = next_total;
                    idx += take;
                    if take == remaining {
                        self.state = ChunkState::DataCr;
                    } else {
                        self.state = ChunkState::Data(remaining - take);
                    }
                }
                ChunkState::DataCr => {
                    let b = input[idx];
                    idx += 1;
                    if b == b'\r' {
                        self.state = ChunkState::DataLf;
                    } else if b == b'\n' {
                        self.state = ChunkState::SizeLine;
                    } else {
                        return Err(LlmError::TransportFailed {
                            detail: "expected CRLF after chunk payload".to_owned(),
                        });
                    }
                }
                ChunkState::DataLf => {
                    let b = input[idx];
                    idx += 1;
                    if b != b'\n' {
                        return Err(LlmError::TransportFailed {
                            detail: "expected LF after chunk CR".to_owned(),
                        });
                    }
                    self.state = ChunkState::SizeLine;
                }
            }
        }
        Ok(())
    }
}

/// Bounded incremental Server-Sent Events parser.
#[derive(Debug, Default)]
pub struct SseParser {
    line_buf: Vec<u8>,
    current_event: Option<String>,
    data_lines: Vec<String>,
    buffered_bytes: usize,
}

impl SseParser {
    /// Creates an empty SSE parser.
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds raw UTF-8 stream bytes and returns complete SSE events.
    pub fn feed(&mut self, input: &[u8]) -> Result<Vec<SseEvent>, LlmError> {
        let mut events = Vec::new();
        for &b in input {
            if b == b'\n' {
                let raw_buf = std::mem::take(&mut self.line_buf);
                let raw_line = if raw_buf.last() == Some(&b'\r') {
                    &raw_buf[..raw_buf.len() - 1]
                } else {
                    &raw_buf[..]
                };
                let line =
                    std::str::from_utf8(raw_line).map_err(|_| LlmError::TransportFailed {
                        detail: "SSE line is not valid UTF-8".to_owned(),
                    })?;
                if line.is_empty() {
                    if let Some(ev) = self.flush_event() {
                        events.push(ev);
                    }
                } else if !line.starts_with(':') {
                    self.process_field_line(line)?;
                }
            } else {
                if self.line_buf.len() >= MAX_SSE_EVENT_BYTES {
                    return Err(LlmError::TransportFailed {
                        detail: "SSE line exceeded maximum size".to_owned(),
                    });
                }
                self.line_buf.push(b);
            }
        }
        Ok(events)
    }

    /// Flushes any trailing buffered event at end-of-stream.
    pub fn finish(&mut self) -> Result<Option<SseEvent>, LlmError> {
        if !self.line_buf.is_empty() {
            let raw_buf = std::mem::take(&mut self.line_buf);
            let raw_line = if raw_buf.last() == Some(&b'\r') {
                &raw_buf[..raw_buf.len() - 1]
            } else {
                &raw_buf[..]
            };
            let line = std::str::from_utf8(raw_line).map_err(|_| LlmError::TransportFailed {
                detail: "trailing SSE line is not valid UTF-8".to_owned(),
            })?;
            if !line.is_empty() && !line.starts_with(':') {
                self.process_field_line(line)?;
            }
        }
        Ok(self.flush_event())
    }

    fn process_field_line(&mut self, line: &str) -> Result<(), LlmError> {
        let (field, raw_val) = match line.split_once(':') {
            Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        let next_bytes = self
            .buffered_bytes
            .saturating_add(raw_val.len().saturating_add(1));
        if next_bytes > MAX_SSE_EVENT_BYTES {
            return Err(LlmError::TransportFailed {
                detail: "SSE event exceeded maximum size".to_owned(),
            });
        }
        match field {
            "event" => {
                self.buffered_bytes = next_bytes;
                self.current_event = Some(raw_val.to_owned());
            }
            "data" => {
                if self.data_lines.len() >= MAX_SSE_DATA_LINES {
                    return Err(LlmError::TransportFailed {
                        detail: "SSE event exceeded maximum data lines".to_owned(),
                    });
                }
                self.buffered_bytes = next_bytes;
                self.data_lines.push(raw_val.to_owned());
            }
            _ => {}
        }
        Ok(())
    }

    fn flush_event(&mut self) -> Option<SseEvent> {
        if self.data_lines.is_empty() && self.current_event.is_none() {
            return None;
        }
        let data = self.data_lines.join("\n");
        let event = self.current_event.take();
        self.data_lines.clear();
        self.buffered_bytes = 0;
        Some(SseEvent { event, data })
    }
}

/// Merges a streaming [`LlmUsage`] delta into an accumulator without clobbering prior counts.
///
/// Anthropic emits `input_tokens` and cache counts in `message_start` and only `output_tokens`
/// in `message_delta`. Preserving non-zero counts avoids zeroing cache telemetry on streams.
pub fn merge_stream_usage(acc: &mut LlmUsage, delta: &LlmUsage) {
    if delta.input_tokens > 0 {
        acc.input_tokens = delta.input_tokens;
    }
    if delta.cached_input_tokens > 0 {
        acc.cached_input_tokens = delta.cached_input_tokens;
    }
    if delta.cache_creation_input_tokens > 0 {
        acc.cache_creation_input_tokens = delta.cache_creation_input_tokens;
    }
    acc.output_tokens = acc.output_tokens.max(delta.output_tokens);
    if delta.cache_miss_reason.is_some() {
        acc.cache_miss_reason = delta.cache_miss_reason;
    }
    if delta.estimated_usd_micros > 0 {
        acc.estimated_usd_micros = delta.estimated_usd_micros;
    }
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

/// Builds the JSON HTTP request body for the selected [`WireProtocol`].
pub fn build_provider_request_body(
    protocol: WireProtocol,
    req: &LlmRequest,
    stream: bool,
) -> Result<String, LlmError> {
    build_provider_request_body_ext(protocol, req, &crate::LlmRequestExtras::default(), stream)
}

/// Builds the JSON HTTP request body with optional native tools, reasoning, and vision attachments.
pub fn build_provider_request_body_ext(
    protocol: WireProtocol,
    req: &LlmRequest,
    extras: &crate::LlmRequestExtras,
    stream: bool,
) -> Result<String, LlmError> {
    for att in &extras.attachments {
        att.validate()?;
    }
    let parsed_tools: Option<serde_json::Value> = extras
        .tools_json
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| {
            serde_json::from_str::<serde_json::Value>(s).map_err(|e| LlmError::TransportFailed {
                detail: format!("invalid tools_json: {e}"),
            })
        })
        .transpose()?;
    let use_cache = req.cache_retention != crate::CacheRetention::None;
    match protocol {
        WireProtocol::SrxLoopback => {
            serde_json::to_string(req).map_err(|e| LlmError::TransportFailed {
                detail: e.to_string(),
            })
        }
        WireProtocol::OpenAiChat => {
            validate_provider_model_id(&req.model_id)?;
            let mut messages = parse_messages_value(&req.messages_json);
            if !extras.attachments.is_empty()
                && let Some(arr) = messages.as_array_mut()
                && let Some(last_obj) = find_last_user_obj_mut(arr)
            {
                let mut parts = content_to_parts_vec(last_obj.get("content"), "text");
                for att in &extras.attachments {
                    parts.push(serde_json::json!({
                        "type": "image_url",
                        "image_url": {
                            "url": format!("data:{};base64,{}", att.media_type, att.base64_data)
                        }
                    }));
                }
                last_obj.insert("content".to_owned(), serde_json::Value::Array(parts));
            }
            let mut body = serde_json::json!({
                "model": req.model_id,
                "messages": messages,
                "max_tokens": req.max_output_tokens,
                "stream": stream,
            });
            if let Some(obj) = body.as_object_mut() {
                if stream {
                    obj.insert(
                        "stream_options".to_owned(),
                        serde_json::json!({ "include_usage": true }),
                    );
                }
                if use_cache && req.prefix_hash.0.0 != [0u8; 32] {
                    obj.insert(
                        "prompt_cache_key".to_owned(),
                        serde_json::Value::String(hex_32(&req.prefix_hash.0.0)),
                    );
                }
                if let Some(tools) = parsed_tools {
                    obj.insert("tools".to_owned(), tools);
                }
                if let Some(tc) = &extras.tool_choice {
                    obj.insert("tool_choice".to_owned(), serde_json::json!(tc));
                }
                if let Some(effort) = &extras.reasoning_effort {
                    obj.insert("reasoning_effort".to_owned(), serde_json::json!(effort));
                }
                match &req.grammar {
                    GrammarConstraint::None => {}
                    GrammarConstraint::JsonObject => {
                        obj.insert(
                            "response_format".to_owned(),
                            serde_json::json!({ "type": "json_object" }),
                        );
                    }
                    GrammarConstraint::JsonSchema(s) => {
                        let schema = parse_validated_json_schema(s)?;
                        obj.insert(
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
            }
            serde_json::to_string(&body).map_err(|e| LlmError::TransportFailed {
                detail: e.to_string(),
            })
        }
        WireProtocol::OpenAiResponses => {
            validate_provider_model_id(&req.model_id)?;
            let raw_messages = parse_messages_value(&req.messages_json);
            let mut instructions: Vec<String> = Vec::new();
            let mut input: Vec<serde_json::Value> = Vec::new();
            if let serde_json::Value::Array(items) = raw_messages {
                for item in items {
                    let is_system = item
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .is_some_and(|r| r == "system");
                    if is_system {
                        let text = extract_message_text(&item);
                        if !text.is_empty() {
                            instructions.push(text);
                        }
                    } else {
                        input.push(item);
                    }
                }
            }
            if !extras.attachments.is_empty()
                && let Some(last_obj) = find_last_user_obj_mut(&mut input)
            {
                let mut parts = content_to_parts_vec(last_obj.get("content"), "input_text");
                for att in &extras.attachments {
                    parts.push(serde_json::json!({
                        "type": "input_image",
                        "image_url": format!("data:{};base64,{}", att.media_type, att.base64_data),
                    }));
                }
                last_obj.insert("content".to_owned(), serde_json::Value::Array(parts));
            }
            let mut body = serde_json::Map::new();
            body.insert("model".to_owned(), serde_json::json!(req.model_id));
            if !instructions.is_empty() {
                body.insert(
                    "instructions".to_owned(),
                    serde_json::Value::String(instructions.join("\n\n")),
                );
            }
            body.insert("input".to_owned(), serde_json::Value::Array(input));
            body.insert(
                "max_output_tokens".to_owned(),
                serde_json::json!(req.max_output_tokens),
            );
            body.insert("stream".to_owned(), serde_json::json!(stream));
            if use_cache && req.prefix_hash.0.0 != [0u8; 32] {
                body.insert(
                    "prompt_cache_key".to_owned(),
                    serde_json::Value::String(hex_32(&req.prefix_hash.0.0)),
                );
            }
            if let Some(tools) = parsed_tools {
                body.insert("tools".to_owned(), tools);
            }
            if let Some(effort) = &extras.reasoning_effort {
                body.insert(
                    "reasoning".to_owned(),
                    serde_json::json!({ "effort": effort }),
                );
            }
            match &req.grammar {
                GrammarConstraint::None => {}
                GrammarConstraint::JsonObject => {
                    body.insert(
                        "text".to_owned(),
                        serde_json::json!({ "format": { "type": "json_object" } }),
                    );
                }
                GrammarConstraint::JsonSchema(s) => {
                    let schema = parse_validated_json_schema(s)?;
                    body.insert(
                        "text".to_owned(),
                        serde_json::json!({
                            "format": {
                                "type": "json_schema",
                                "name": "srx_structured_output",
                                "strict": true,
                                "schema": schema,
                            }
                        }),
                    );
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            serde_json::to_string(&serde_json::Value::Object(body)).map_err(|e| {
                LlmError::TransportFailed {
                    detail: e.to_string(),
                }
            })
        }
        WireProtocol::AnthropicMessages => {
            validate_provider_model_id(&req.model_id)?;
            let raw_messages = parse_messages_value(&req.messages_json);
            let mut system_blocks: Vec<serde_json::Value> = Vec::new();
            let mut messages: Vec<serde_json::Value> = Vec::new();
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
            if !extras.attachments.is_empty()
                && let Some(last_obj) = find_last_user_obj_mut(&mut messages)
            {
                let mut blocks = content_to_parts_vec(last_obj.get("content"), "text");
                for att in &extras.attachments {
                    blocks.push(serde_json::json!({
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": att.media_type,
                            "data": att.base64_data,
                        }
                    }));
                }
                last_obj.insert("content".to_owned(), serde_json::Value::Array(blocks));
            }
            let mut parsed_tools = parsed_tools;
            let mut breakpoints_used = 0usize;
            if use_cache
                && let Some(serde_json::Value::Array(ref mut tools_arr)) = parsed_tools
                && let Some(last_tool) = tools_arr
                    .last_mut()
                    .and_then(serde_json::Value::as_object_mut)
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
                body.insert("tools".to_owned(), tools);
            }
            if let Some(effort) = &extras.reasoning_effort {
                let budget = match effort.as_str() {
                    "high" => 8192u32,
                    "medium" => 4096,
                    _ => 1024,
                };
                body.insert(
                    "thinking".to_owned(),
                    serde_json::json!({ "type": "enabled", "budget_tokens": budget }),
                );
            }
            match &req.grammar {
                GrammarConstraint::None | GrammarConstraint::JsonObject => {}
                GrammarConstraint::JsonSchema(s) => {
                    let _ = parse_validated_json_schema(s)?;
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            serde_json::to_string(&serde_json::Value::Object(body)).map_err(|e| {
                LlmError::TransportFailed {
                    detail: e.to_string(),
                }
            })
        }
        WireProtocol::GoogleGemini => {
            validate_provider_model_id(&req.model_id)?;
            let mut system_parts = Vec::new();
            let mut contents = Vec::new();
            if let serde_json::Value::Array(items) = parse_messages_value(&req.messages_json) {
                for item in items {
                    let raw_role = item
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("user");
                    let text = extract_message_text(&item);
                    if raw_role == "system" {
                        system_parts.push(serde_json::json!({ "text": text }));
                        continue;
                    }
                    let role = if raw_role == "assistant" {
                        "model"
                    } else {
                        "user"
                    };
                    let parts = vec![serde_json::json!({ "text": text })];
                    contents.push(serde_json::json!({ "role": role, "parts": parts }));
                }
            }
            if !extras.attachments.is_empty()
                && let Some(parts) = contents
                    .iter_mut()
                    .rev()
                    .find(|c| c.get("role").and_then(serde_json::Value::as_str) == Some("user"))
                    .and_then(|c| c.get_mut("parts"))
                    .and_then(serde_json::Value::as_array_mut)
            {
                for att in &extras.attachments {
                    parts.push(serde_json::json!({
                        "inlineData": {
                            "mimeType": att.media_type,
                            "data": att.base64_data,
                        }
                    }));
                }
            }
            let mut body = serde_json::Map::new();
            if !system_parts.is_empty() {
                body.insert(
                    "systemInstruction".to_owned(),
                    serde_json::json!({ "parts": system_parts }),
                );
            }
            body.insert("contents".to_owned(), serde_json::Value::Array(contents));
            let mut gen_cfg = serde_json::Map::new();
            gen_cfg.insert(
                "maxOutputTokens".to_owned(),
                serde_json::json!(req.max_output_tokens),
            );
            match &req.grammar {
                GrammarConstraint::None => {}
                GrammarConstraint::JsonObject => {
                    gen_cfg.insert(
                        "responseMimeType".to_owned(),
                        serde_json::json!("application/json"),
                    );
                }
                GrammarConstraint::JsonSchema(s) => {
                    let schema = parse_validated_json_schema(s)?;
                    gen_cfg.insert(
                        "responseMimeType".to_owned(),
                        serde_json::json!("application/json"),
                    );
                    gen_cfg.insert("responseSchema".to_owned(), schema);
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            body.insert(
                "generationConfig".to_owned(),
                serde_json::Value::Object(gen_cfg),
            );
            if let Some(tools) = parsed_tools {
                body.insert(
                    "tools".to_owned(),
                    serde_json::json!([{ "functionDeclarations": tools }]),
                );
            }
            serde_json::to_string(&serde_json::Value::Object(body)).map_err(|e| {
                LlmError::TransportFailed {
                    detail: e.to_string(),
                }
            })
        }
        WireProtocol::AwsBedrockConverse => {
            validate_provider_model_id(&req.model_id)?;
            let mut system_blocks = Vec::new();
            let mut messages = Vec::new();
            if let serde_json::Value::Array(items) = parse_messages_value(&req.messages_json) {
                for item in items {
                    let raw_role = item
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("user");
                    let text = extract_message_text(&item);
                    if raw_role == "system" {
                        system_blocks.push(serde_json::json!({ "text": text }));
                        continue;
                    }
                    let role = if raw_role == "assistant" {
                        "assistant"
                    } else {
                        "user"
                    };
                    messages.push(serde_json::json!({
                        "role": role,
                        "content": [{ "text": text }],
                    }));
                }
            }
            if use_cache && messages.len() >= 2 {
                let prev_idx = messages.len() - 2;
                if let Some(content) = messages
                    .get_mut(prev_idx)
                    .and_then(serde_json::Value::as_object_mut)
                    .and_then(|obj| obj.get_mut("content"))
                    .and_then(serde_json::Value::as_array_mut)
                {
                    content.push(serde_json::json!({ "cachePoint": { "type": "default" } }));
                }
            }
            if !extras.attachments.is_empty()
                && let Some(last_obj) = find_last_user_obj_mut(&mut messages)
                && let Some(content) = last_obj
                    .get_mut("content")
                    .and_then(serde_json::Value::as_array_mut)
            {
                for att in &extras.attachments {
                    let block = match att.media_type.to_ascii_lowercase().as_str() {
                        "image/png" => serde_json::json!({
                            "image": { "format": "png", "source": { "bytes": att.base64_data } }
                        }),
                        "image/jpeg" | "image/jpg" => serde_json::json!({
                            "image": { "format": "jpeg", "source": { "bytes": att.base64_data } }
                        }),
                        "image/gif" => serde_json::json!({
                            "image": { "format": "gif", "source": { "bytes": att.base64_data } }
                        }),
                        "image/webp" => serde_json::json!({
                            "image": { "format": "webp", "source": { "bytes": att.base64_data } }
                        }),
                        "application/pdf" => serde_json::json!({
                            "document": {
                                "format": "pdf",
                                "name": "attachment",
                                "source": { "bytes": att.base64_data },
                            }
                        }),
                        other => {
                            return Err(LlmError::TransportFailed {
                                detail: format!(
                                    "unsupported Bedrock attachment media_type: {other}"
                                ),
                            });
                        }
                    };
                    content.push(block);
                }
            }
            let mut body = serde_json::Map::new();
            if !system_blocks.is_empty() {
                if use_cache {
                    system_blocks.push(serde_json::json!({ "cachePoint": { "type": "default" } }));
                }
                body.insert("system".to_owned(), serde_json::Value::Array(system_blocks));
            }
            body.insert("messages".to_owned(), serde_json::Value::Array(messages));
            body.insert(
                "inferenceConfig".to_owned(),
                serde_json::json!({ "maxTokens": req.max_output_tokens }),
            );
            if let Some(mut tools) = parsed_tools {
                if use_cache
                    && let Some(arr) = tools.as_array_mut()
                    && !arr.is_empty()
                {
                    arr.push(serde_json::json!({ "cachePoint": { "type": "default" } }));
                }
                body.insert(
                    "toolConfig".to_owned(),
                    serde_json::json!({ "tools": tools }),
                );
            }
            match &req.grammar {
                GrammarConstraint::None | GrammarConstraint::JsonObject => {}
                GrammarConstraint::JsonSchema(s) => {
                    let _ = parse_validated_json_schema(s)?;
                }
                GrammarConstraint::Ebnf(_) => return Err(LlmError::GrammarRejected),
            }
            serde_json::to_string(&serde_json::Value::Object(body)).map_err(|e| {
                LlmError::TransportFailed {
                    detail: e.to_string(),
                }
            })
        }
    }
}

fn find_last_user_obj_mut(
    items: &mut [serde_json::Value],
) -> Option<&mut serde_json::Map<String, serde_json::Value>> {
    let idx = items
        .iter()
        .rposition(|item| item.get("role").and_then(serde_json::Value::as_str) == Some("user"))
        .or_else(|| (!items.is_empty()).then_some(items.len() - 1))?;
    items[idx].as_object_mut()
}

fn content_to_parts_vec(
    content: Option<&serde_json::Value>,
    text_block_type: &str,
) -> Vec<serde_json::Value> {
    match content {
        Some(serde_json::Value::Array(arr)) => arr.clone(),
        Some(serde_json::Value::String(s)) => {
            vec![serde_json::json!({ "type": text_block_type, "text": s })]
        }
        _ => Vec::new(),
    }
}

fn extract_message_text(item: &serde_json::Value) -> String {
    match item.get("content") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|b| b.get("text").and_then(serde_json::Value::as_str))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn parse_messages_value(messages_json: &str) -> serde_json::Value {
    match serde_json::from_str::<serde_json::Value>(messages_json) {
        Ok(serde_json::Value::Array(arr)) => serde_json::Value::Array(arr),
        _ => serde_json::json!([{ "role": "user", "content": messages_json }]),
    }
}

fn validate_provider_model_id(model_id: &str) -> Result<(), LlmError> {
    if model_id.trim().is_empty()
        || model_id.len() > 256
        || model_id
            .chars()
            .any(|c| c.is_control() || crate::http::is_bidi_override(c))
    {
        return Err(LlmError::TransportFailed {
            detail: "invalid provider model_id".to_owned(),
        });
    }
    Ok(())
}

/// Parses one decoded SSE event into text delta, usage, and completion state.
pub fn parse_sse_event(
    protocol: WireProtocol,
    event_name: Option<&str>,
    data: &str,
) -> Result<ParsedSseDelta, LlmError> {
    if data.len() > MAX_SSE_EVENT_BYTES || event_name.is_some_and(|e| e.len() > MAX_SSE_EVENT_BYTES)
    {
        return Err(LlmError::TransportFailed {
            detail: "SSE event exceeded maximum size".to_owned(),
        });
    }
    let trimmed = data.trim();
    if trimmed.is_empty() {
        return Ok(ParsedSseDelta::default());
    }
    if trimmed == "[DONE]" {
        return Ok(ParsedSseDelta {
            done: true,
            ..ParsedSseDelta::default()
        });
    }
    let val: serde_json::Value =
        serde_json::from_str(trimmed).map_err(|e| LlmError::TransportFailed {
            detail: format!("invalid SSE JSON payload: {e}"),
        })?;

    match protocol {
        WireProtocol::SrxLoopback => {
            let text_delta = val
                .get("text_delta")
                .or_else(|| val.get("text"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let done = val
                .get("done")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            Ok(ParsedSseDelta {
                text_delta,
                reasoning_delta: String::new(),
                tool_call_delta: None,
                usage: None,
                done,
            })
        }
        WireProtocol::OpenAiChat => {
            if let Some(err_obj) = val.get("error").filter(|v| !v.is_null()) {
                let code = sanitize_stream_error_code(
                    err_obj
                        .get("type")
                        .or_else(|| err_obj.get("code"))
                        .and_then(serde_json::Value::as_str),
                );
                return Err(LlmError::TransportFailed {
                    detail: format!("OpenAI stream error: {code}"),
                });
            }
            let mut delta = ParsedSseDelta::default();
            if let Some(choice) = val
                .get("choices")
                .and_then(serde_json::Value::as_array)
                .and_then(|arr| arr.first())
            {
                if let Some(d) = choice.get("delta") {
                    if let Some(content) = d.get("content").and_then(serde_json::Value::as_str) {
                        delta.text_delta.push_str(content);
                    }
                    if let Some(reasoning) = d
                        .get("reasoning_content")
                        .and_then(serde_json::Value::as_str)
                    {
                        delta.reasoning_delta.push_str(reasoning);
                    }
                    if let Some(tc) = d.get("tool_calls")
                        && !tc.is_null()
                        && let Ok(serialized) = serde_json::to_string(tc)
                    {
                        delta.tool_call_delta = Some(serialized.clone());
                        if !delta.text_delta.is_empty() {
                            delta.text_delta.push('\n');
                        }
                        delta.text_delta.push_str(&serialized);
                    }
                }
                if choice.get("finish_reason").is_some_and(|v| !v.is_null()) {
                    delta.done = true;
                }
            }
            if let Some(u) = val.get("usage").filter(|v| !v.is_null()) {
                let cached_input_tokens = extract_openai_cached_tokens(u, &val);
                let input_tokens = json_u32(u, "prompt_tokens");
                let output_tokens = json_u32(u, "completion_tokens");
                delta.usage = Some(LlmUsage {
                    input_tokens,
                    cached_input_tokens,
                    cache_creation_input_tokens: 0,
                    output_tokens,
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            } else if let Some(t) = val.get("timings").filter(|v| !v.is_null()) {
                let cache_n = json_u32(t, "cache_n");
                let prompt_n = json_u32(t, "prompt_n");
                let predicted_n = json_u32(t, "predicted_n");
                delta.usage = Some(LlmUsage {
                    input_tokens: cache_n.saturating_add(prompt_n),
                    cached_input_tokens: cache_n,
                    cache_creation_input_tokens: 0,
                    output_tokens: predicted_n,
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            }
            Ok(delta)
        }
        WireProtocol::OpenAiResponses => {
            let mut delta = ParsedSseDelta::default();
            let ev_type = event_name
                .or_else(|| val.get("type").and_then(serde_json::Value::as_str))
                .unwrap_or_default();
            match ev_type {
                "response.output_text.delta" => {
                    if let Some(t) = val.get("delta").and_then(serde_json::Value::as_str) {
                        delta.text_delta.push_str(t);
                    }
                }
                "response.reasoning_summary_text.delta" => {
                    if let Some(t) = val.get("delta").and_then(serde_json::Value::as_str) {
                        delta.reasoning_delta.push_str(t);
                    }
                }
                "response.function_call_arguments.delta" => {
                    if let Some(t) = val.get("delta").and_then(serde_json::Value::as_str) {
                        delta.tool_call_delta = Some(t.to_owned());
                    }
                }
                "response.completed" | "response.incomplete" => {
                    delta.done = true;
                    if let Some(u) = val
                        .get("response")
                        .and_then(|r| r.get("usage"))
                        .filter(|v| !v.is_null())
                    {
                        delta.usage = Some(parse_responses_usage(u));
                    }
                }
                "response.failed" => {
                    return Err(LlmError::TransportFailed {
                        detail: "OpenAI Responses stream failed".to_owned(),
                    });
                }
                _ => {}
            }
            Ok(delta)
        }
        WireProtocol::AnthropicMessages => {
            let mut delta = ParsedSseDelta::default();
            let ev_type = event_name
                .or_else(|| val.get("type").and_then(serde_json::Value::as_str))
                .unwrap_or_default();
            match ev_type {
                "content_block_start" => {
                    if let Some(cb) = val.get("content_block")
                        && cb.get("type").and_then(serde_json::Value::as_str) == Some("tool_use")
                        && let Ok(serialized) = serde_json::to_string(cb)
                    {
                        delta.tool_call_delta = Some(serialized);
                    }
                }
                "content_block_delta" => {
                    if let Some(d) = val.get("delta") {
                        if let Some(text) = d.get("text").and_then(serde_json::Value::as_str) {
                            delta.text_delta.push_str(text);
                        }
                        if let Some(thinking) =
                            d.get("thinking").and_then(serde_json::Value::as_str)
                        {
                            delta.reasoning_delta.push_str(thinking);
                        }
                        if let Some(partial) =
                            d.get("partial_json").and_then(serde_json::Value::as_str)
                        {
                            delta.tool_call_delta = Some(partial.to_owned());
                        }
                    }
                }
                "message_start" => {
                    if let Some(u) = val.get("message").and_then(|m| m.get("usage")) {
                        delta.usage = Some(LlmUsage {
                            input_tokens: json_u32(u, "input_tokens"),
                            cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                            cache_creation_input_tokens: json_u32(u, "cache_creation_input_tokens"),
                            output_tokens: json_u32(u, "output_tokens"),
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        });
                    }
                }
                "message_delta" => {
                    if let Some(u) = val.get("usage") {
                        delta.usage = Some(LlmUsage {
                            input_tokens: json_u32(u, "input_tokens"),
                            cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                            cache_creation_input_tokens: json_u32(u, "cache_creation_input_tokens"),
                            output_tokens: json_u32(u, "output_tokens"),
                            cache_miss_reason: None,
                            estimated_usd_micros: 0,
                        });
                    }
                }
                "message_stop" => {
                    delta.done = true;
                }
                "error" => {
                    let err_type = sanitize_stream_error_code(
                        val.get("error")
                            .and_then(|e| e.get("type"))
                            .and_then(serde_json::Value::as_str),
                    );
                    return Err(LlmError::TransportFailed {
                        detail: format!("Anthropic stream error: {err_type}"),
                    });
                }
                _ => {}
            }
            Ok(delta)
        }
        WireProtocol::GoogleGemini => {
            if let Some(err_obj) = val.get("error").filter(|v| !v.is_null()) {
                let code = sanitize_stream_error_code(
                    err_obj.get("status").and_then(serde_json::Value::as_str),
                );
                return Err(LlmError::TransportFailed {
                    detail: format!("Gemini stream error: {code}"),
                });
            }
            let mut delta = ParsedSseDelta::default();
            if let Some(parts) = val
                .get("candidates")
                .and_then(serde_json::Value::as_array)
                .and_then(|a| a.first())
                .and_then(|c| c.get("content"))
                .and_then(|c| c.get("parts"))
                .and_then(serde_json::Value::as_array)
            {
                for part in parts {
                    let is_thought = part
                        .get("thought")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false);
                    if let Some(t) = part.get("text").and_then(serde_json::Value::as_str) {
                        if is_thought {
                            delta.reasoning_delta.push_str(t);
                        } else {
                            delta.text_delta.push_str(t);
                        }
                    }
                    if let Some(fc) = part.get("functionCall")
                        && let Ok(s) = serde_json::to_string(fc)
                    {
                        delta.tool_call_delta = Some(s);
                    }
                }
            }
            if let Some(u) = val.get("usageMetadata") {
                delta.usage = Some(LlmUsage {
                    input_tokens: json_u32(u, "promptTokenCount"),
                    cached_input_tokens: json_u32(u, "cachedContentTokenCount"),
                    cache_creation_input_tokens: 0,
                    output_tokens: json_u32(u, "candidatesTokenCount"),
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            }
            if val
                .pointer("/candidates/0/finishReason")
                .is_some_and(|v| !v.is_null())
            {
                delta.done = true;
            }
            Ok(delta)
        }
        WireProtocol::AwsBedrockConverse => {
            for exc_key in [
                "internalServerException",
                "modelStreamErrorException",
                "throttlingException",
                "validationException",
                "serviceUnavailableException",
            ] {
                if val.get(exc_key).is_some_and(|v| !v.is_null()) {
                    return Err(LlmError::TransportFailed {
                        detail: format!("Bedrock stream error: {exc_key}"),
                    });
                }
            }
            let mut delta = ParsedSseDelta::default();
            if let Some(d) = val.get("contentBlockDelta").and_then(|b| b.get("delta")) {
                if let Some(t) = d.get("text").and_then(serde_json::Value::as_str) {
                    delta.text_delta.push_str(t);
                }
                if let Some(tu) = d.get("toolUse")
                    && let Ok(s) = serde_json::to_string(tu)
                {
                    delta.tool_call_delta = Some(s);
                }
            }
            if let Some(u) = val
                .get("metadata")
                .and_then(|m| m.get("usage"))
                .or_else(|| val.get("usage"))
                .filter(|v| !v.is_null())
            {
                delta.usage = Some(LlmUsage {
                    input_tokens: json_u32(u, "inputTokens"),
                    cached_input_tokens: json_u32(u, "cacheReadInputTokens"),
                    cache_creation_input_tokens: json_u32(u, "cacheWriteInputTokens"),
                    output_tokens: json_u32(u, "outputTokens"),
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            }
            if val.get("messageStop").is_some() {
                delta.done = true;
            }
            Ok(delta)
        }
    }
}

fn parse_responses_usage(u: &serde_json::Value) -> LlmUsage {
    LlmUsage {
        input_tokens: json_u32(u, "input_tokens"),
        cached_input_tokens: u
            .get("input_tokens_details")
            .map(|d| json_u32(d, "cached_tokens"))
            .unwrap_or(0),
        cache_creation_input_tokens: 0,
        output_tokens: json_u32(u, "output_tokens"),
        cache_miss_reason: None,
        estimated_usd_micros: 0,
    }
}

/// Parses a non-streaming JSON HTTP response for the given [`WireProtocol`].
pub fn parse_non_stream_response(
    protocol: WireProtocol,
    raw: &str,
) -> Result<(String, Option<LlmUsage>), LlmError> {
    if (raw.len() as u64) > crate::MAX_HTTP_RESPONSE_BYTES {
        return Err(LlmError::TransportFailed {
            detail: "provider JSON response exceeded 16 MiB cap".to_owned(),
        });
    }
    if protocol == WireProtocol::SrxLoopback {
        return Ok((raw.to_owned(), None));
    }
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| LlmError::TransportFailed {
            detail: format!("invalid provider JSON response: {e}"),
        })?;
    match protocol {
        WireProtocol::SrxLoopback => Ok((raw.to_owned(), None)),
        WireProtocol::OpenAiChat => {
            let msg = val
                .get("choices")
                .and_then(serde_json::Value::as_array)
                .and_then(|a| a.first())
                .and_then(|c| c.get("message"));
            let mut text = msg
                .and_then(|m| m.get("content"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if text.is_empty()
                && let Some(tc) = msg
                    .and_then(|m| m.get("tool_calls"))
                    .filter(|v| !v.is_null())
            {
                text = serde_json::to_string(&serde_json::json!({ "tool_calls": tc }))
                    .unwrap_or_default();
            }
            let usage = if let Some(u) = val.get("usage").filter(|v| !v.is_null()) {
                Some(LlmUsage {
                    input_tokens: json_u32(u, "prompt_tokens"),
                    cached_input_tokens: extract_openai_cached_tokens(u, &val),
                    output_tokens: json_u32(u, "completion_tokens"),
                    cache_creation_input_tokens: 0,
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                })
            } else {
                val.get("timings").filter(|v| !v.is_null()).map(|t| {
                    let cache_n = json_u32(t, "cache_n");
                    let prompt_n = json_u32(t, "prompt_n");
                    let predicted_n = json_u32(t, "predicted_n");
                    LlmUsage {
                        input_tokens: cache_n.saturating_add(prompt_n),
                        cached_input_tokens: cache_n,
                        cache_creation_input_tokens: 0,
                        output_tokens: predicted_n,
                        cache_miss_reason: None,
                        estimated_usd_micros: 0,
                    }
                })
            };
            Ok((text, usage))
        }
        WireProtocol::AnthropicMessages => {
            let mut text = String::new();
            if let Some(blocks) = val.get("content").and_then(serde_json::Value::as_array) {
                for block in blocks {
                    if let Some(t) = block.get("text").and_then(serde_json::Value::as_str) {
                        text.push_str(t);
                    } else if block.get("type").and_then(serde_json::Value::as_str)
                        == Some("tool_use")
                        && let Ok(s) = serde_json::to_string(block)
                    {
                        text.push_str(&s);
                    }
                }
            }
            let usage = val.get("usage").filter(|v| !v.is_null()).map(|u| LlmUsage {
                input_tokens: json_u32(u, "input_tokens"),
                cached_input_tokens: json_u32(u, "cache_read_input_tokens"),
                cache_creation_input_tokens: json_u32(u, "cache_creation_input_tokens"),
                output_tokens: json_u32(u, "output_tokens"),
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            });
            Ok((text, usage))
        }
        WireProtocol::OpenAiResponses => {
            let mut text = val
                .get("output_text")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if text.is_empty()
                && let Some(items) = val.get("output").and_then(serde_json::Value::as_array)
            {
                for item in items {
                    if let Some(contents) =
                        item.get("content").and_then(serde_json::Value::as_array)
                    {
                        for part in contents {
                            let kind = part
                                .get("type")
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or_default();
                            if (kind == "output_text" || kind == "text")
                                && let Some(t) =
                                    part.get("text").and_then(serde_json::Value::as_str)
                            {
                                text.push_str(t);
                            }
                        }
                    }
                }
            }
            let usage = val
                .get("usage")
                .filter(|v| !v.is_null())
                .map(parse_responses_usage);
            Ok((text, usage))
        }
        WireProtocol::GoogleGemini => {
            let mut text = String::new();
            if let Some(parts) = val
                .get("candidates")
                .and_then(serde_json::Value::as_array)
                .and_then(|a| a.first())
                .and_then(|c| c.get("content"))
                .and_then(|c| c.get("parts"))
                .and_then(serde_json::Value::as_array)
            {
                for part in parts {
                    if !part
                        .get("thought")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false)
                        && let Some(t) = part.get("text").and_then(serde_json::Value::as_str)
                    {
                        text.push_str(t);
                    }
                    if let Some(fc) = part.get("functionCall")
                        && let Ok(s) = serde_json::to_string(fc)
                    {
                        text.push_str(&s);
                    }
                }
            }
            let usage = val.get("usageMetadata").map(|u| LlmUsage {
                input_tokens: json_u32(u, "promptTokenCount"),
                cached_input_tokens: json_u32(u, "cachedContentTokenCount"),
                cache_creation_input_tokens: 0,
                output_tokens: json_u32(u, "candidatesTokenCount"),
                cache_miss_reason: None,
                estimated_usd_micros: 0,
            });
            Ok((text, usage))
        }
        WireProtocol::AwsBedrockConverse => {
            let mut text = String::new();
            if let Some(blocks) = val
                .get("output")
                .and_then(|o| o.get("message"))
                .and_then(|m| m.get("content"))
                .and_then(serde_json::Value::as_array)
            {
                for block in blocks {
                    if let Some(t) = block.get("text").and_then(serde_json::Value::as_str) {
                        text.push_str(t);
                    } else if let Some(tu) = block.get("toolUse")
                        && let Ok(s) = serde_json::to_string(tu)
                    {
                        text.push_str(&s);
                    }
                }
            }
            let usage = val
                .get("usage")
                .or_else(|| val.get("metadata").and_then(|m| m.get("usage")))
                .filter(|v| !v.is_null())
                .map(|u| LlmUsage {
                    input_tokens: json_u32(u, "inputTokens"),
                    cached_input_tokens: json_u32(u, "cacheReadInputTokens"),
                    cache_creation_input_tokens: json_u32(u, "cacheWriteInputTokens"),
                    output_tokens: json_u32(u, "outputTokens"),
                    cache_miss_reason: None,
                    estimated_usd_micros: 0,
                });
            Ok((text, usage))
        }
    }
}

fn extract_openai_cached_tokens(u: &serde_json::Value, root: &serde_json::Value) -> u32 {
    u.get("prompt_tokens_details")
        .map(|d| json_u32(d, "cached_tokens"))
        .filter(|&v| v > 0)
        .or_else(|| Some(json_u32(u, "prompt_cache_hit_tokens")).filter(|&v| v > 0))
        .or_else(|| {
            root.get("timings")
                .map(|t| json_u32(t, "cache_n"))
                .filter(|&v| v > 0)
        })
        .unwrap_or(0)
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

fn json_u32(val: &serde_json::Value, key: &str) -> u32 {
    val.get(key)
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}
