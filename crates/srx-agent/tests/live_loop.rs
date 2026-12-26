use srx_agent::{
    AgentLoopConfig, AgentLoopRunner, BuiltinWorkspaceTools, CancelToken, LoopbackProxyTransport,
    WireProtocol, compute_line_anchor,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-agent-live-{tag}-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

fn sse_response(text: &str) -> String {
    let payload = serde_json::json!({
        "choices": [{ "delta": { "content": text }, "finish_reason": "stop" }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5 }
    });
    let body = format!("data: {payload}\n\ndata: [DONE]\n\n");
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

#[tokio::test]
async fn live_three_turn_read_edit_and_finish_loop() {
    let ws = temp_dir("three-turn");
    std::fs::write(ws.join("hello.txt"), "old line\n").unwrap_or_else(|e| panic!("write: {e}"));
    let (_h, tag) = compute_line_anchor("old line");
    let tag_str = std::str::from_utf8(&tag).unwrap_or("000").to_owned();

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();
    let turn_counter = Arc::new(AtomicUsize::new(0));
    let counter_bg = Arc::clone(&turn_counter);

    tokio::spawn(async move {
        for _ in 0..3 {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 8192];
                let _ = sock.read(&mut buf).await;
                let step = counter_bg.fetch_add(1, Ordering::SeqCst);
                let content = match step {
                    0 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c1",
                            "name": "read_file",
                            "arguments": { "path": "hello.txt" }
                        }]
                    })
                    .to_string(),
                    1 => serde_json::json!({
                        "tool_calls": [{
                            "id": "c2",
                            "name": "edit_file",
                            "arguments": {
                                "path": "hello.txt",
                                "line": 1,
                                "anchor": tag_str,
                                "replacement": "new line"
                            }
                        }]
                    })
                    .to_string(),
                    _ => "Updated hello.txt".to_owned(),
                };
                let _ = sock.write_all(sse_response(&content).as_bytes()).await;
            }
        }
    });

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let mut runner = AgentLoopRunner::new(
        transport,
        AgentLoopConfig::for_workspace(ws.clone(), "gpt-test"),
    )
    .unwrap_or_else(|e| panic!("runner: {e}"));
    let outcome = runner
        .run_prompt("Update hello.txt", CancelToken::new(), |_| {})
        .await
        .unwrap_or_else(|e| panic!("run_prompt: {e}"));

    assert!(!outcome.halted);
    assert_eq!(outcome.turns, 3);
    assert_eq!(outcome.tool_calls_executed, 2);
    assert_eq!(outcome.checkpoint_count, 1);
    assert_eq!(outcome.final_text, "Updated hello.txt");
    let updated = std::fs::read_to_string(ws.join("hello.txt")).unwrap_or_default();
    assert_eq!(updated, "new line\n");
    let _ = std::fs::remove_dir_all(&ws);
}

#[test]
fn workspace_tools_reject_path_traversal() {
    let ws = temp_dir("traversal");
    let mut tools = BuiltinWorkspaceTools::new(&ws).unwrap_or_else(|e| panic!("tools: {e}"));
    let (ok, msg) = tools.execute(
        1,
        "read_file",
        &serde_json::json!({ "path": "../../etc/passwd" }),
    );
    assert!(!ok);
    assert!(msg.contains("escapes workspace root"));
    let _ = std::fs::remove_dir_all(&ws);
}

#[tokio::test]
async fn loop_thrash_guard_halts_after_three_identical_errors() {
    let ws = temp_dir("thrash");
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        for _ in 0..3 {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 8192];
                let _ = sock.read(&mut buf).await;
                let content = serde_json::json!({
                    "tool_calls": [{
                        "id": "bad",
                        "name": "read_file",
                        "arguments": { "path": "missing.txt" }
                    }]
                })
                .to_string();
                let _ = sock.write_all(sse_response(&content).as_bytes()).await;
            }
        }
    });

    let transport = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("transport: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let mut runner = AgentLoopRunner::new(
        transport,
        AgentLoopConfig::for_workspace(ws.clone(), "gpt-test"),
    )
    .unwrap_or_else(|e| panic!("runner: {e}"));
    let outcome = runner
        .run_prompt("Read missing.txt", CancelToken::new(), |_| {})
        .await
        .unwrap_or_else(|e| panic!("run_prompt: {e}"));

    assert!(outcome.halted);
    assert_eq!(outcome.turns, 3);
    assert_eq!(outcome.tool_calls_executed, 3);
    let _ = std::fs::remove_dir_all(&ws);
}

async fn read_full_http_req(sock: &mut tokio::net::TcpStream) -> String {
    let mut raw = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut header_end = None;
    let mut content_len = 0usize;
    while let Ok(n) = sock.read(&mut tmp).await {
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&tmp[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
        {
            let end = pos + 4;
            header_end = Some(end);
            let hdr = String::from_utf8_lossy(&raw[..end]);
            for line in hdr.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end) = header_end
            && raw.len() >= end + content_len
        {
            break;
        }
    }
    String::from_utf8_lossy(&raw).into_owned()
}

#[tokio::test]
async fn loopback_transport_hoists_anthropic_cache_control_and_parses_cache_usage() {
    use srx_agent::{
        AccountHandle, BlobDigest, CacheRetention, GrammarConstraint, LlmRequest, LlmTransport,
        ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};

    let make_req = |retention: CacheRetention| LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([0xabu8; 32])),
        model_id: "claude-sonnet-4".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: retention,
        grammar: GrammarConstraint::None,
        max_output_tokens: 64,
        messages_json: serde_json::json!([
            { "role": "system", "content": "You are Sharbh." },
            { "role": "user", "content": "turn 1" },
            { "role": "assistant", "content": "reply 1" },
            { "role": "user", "content": "turn 2" },
        ])
        .to_string(),
        tools_json: None,
    };

    // 1. Anthropic SSE: system hoisted with cache_control, message_start + message_delta merged.
    let listener1 = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind1: {e}"));
    let port1 = listener1
        .local_addr()
        .unwrap_or_else(|e| panic!("addr1: {e}"))
        .port();
    let srv1 = tokio::spawn(async move {
        let mut req_str = String::new();
        if let Ok((mut sock, _)) = listener1.accept().await {
            req_str = read_full_http_req(&mut sock).await;
            let body = concat!(
                "event: message_start\n",
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":100,\"cache_read_input_tokens\":800,\"cache_creation_input_tokens\":200,\"output_tokens\":1}}}\n\n",
                "event: content_block_delta\n",
                "data: {\"type\":\"content_block_delta\",\"delta\":{\"text\":\"ok\"}}\n\n",
                "event: message_delta\n",
                "data: {\"type\":\"message_delta\",\"usage\":{\"output_tokens\":45}}\n\n",
                "event: message_stop\n",
                "data: {\"type\":\"message_stop\"}\n\n"
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
        req_str
    });

    let anth = LoopbackProxyTransport::new("127.0.0.1", port1)
        .unwrap_or_else(|e| panic!("anth: {e}"))
        .with_protocol(WireProtocol::AnthropicMessages);
    let (_, u1) = anth
        .stream(
            &AccountHandle("acct-anth".to_owned()),
            make_req(CacheRetention::Default),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("anth stream: {e}"));
    let req1_raw = srv1.await.unwrap_or_else(|e| panic!("srv1: {e}"));
    assert!(
        req1_raw
            .to_ascii_lowercase()
            .contains("anthropic-version: 2023-06-01"),
        "missing anthropic-version header: {req1_raw}"
    );
    let (_, req1_body) = req1_raw
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing body in req1"));
    let v1: serde_json::Value =
        serde_json::from_str(req1_body).unwrap_or_else(|e| panic!("parse req1: {e}"));
    assert_eq!(v1["system"][0]["cache_control"]["type"], "ephemeral");
    let msgs1 = v1["messages"]
        .as_array()
        .unwrap_or_else(|| panic!("messages array"));
    assert!(msgs1.iter().all(|m| m["role"] != "system"));
    assert_eq!(msgs1[1]["content"][0]["cache_control"]["type"], "ephemeral");
    assert_eq!(u1.input_tokens, 100);
    assert_eq!(u1.cached_input_tokens, 800);
    assert_eq!(u1.cache_creation_input_tokens, 200);
    assert_eq!(u1.output_tokens, 45);

    // 2. OpenAI SSE: prompt_cache_key + prompt_cache_hit_tokens + timings merge + cache_prompt:false.
    let listener2 = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind2: {e}"));
    let port2 = listener2
        .local_addr()
        .unwrap_or_else(|e| panic!("addr2: {e}"))
        .port();
    let srv2 = tokio::spawn(async move {
        let mut captured = Vec::new();
        for _ in 0..2 {
            if let Ok((mut sock, _)) = listener2.accept().await {
                captured.push(read_full_http_req(&mut sock).await);
                let body = concat!(
                    "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}],\"usage\":{\"prompt_tokens\":120,\"completion_tokens\":5,\"prompt_cache_hit_tokens\":96}}\n\n",
                    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"timings\":{\"cache_n\":96,\"prompt_n\":24,\"predicted_n\":12}}\n\n",
                    "data: [DONE]\n\n"
                );
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            }
        }
        captured
    });

    let oai = LoopbackProxyTransport::new("127.0.0.1", port2)
        .unwrap_or_else(|e| panic!("oai: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let (_, u2) = oai
        .stream(
            &AccountHandle("acct-oai".to_owned()),
            make_req(CacheRetention::Default),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("oai stream default: {e}"));
    let (_, _u3) = oai
        .stream(
            &AccountHandle("acct-oai".to_owned()),
            make_req(CacheRetention::None),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("oai stream none: {e}"));
    let reqs = srv2.await.unwrap_or_else(|e| panic!("srv2: {e}"));
    assert_eq!(reqs.len(), 2);
    let (_, b_def) = reqs[0]
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing b_def"));
    let (_, b_none) = reqs[1]
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing b_none"));
    let v_def: serde_json::Value =
        serde_json::from_str(b_def).unwrap_or_else(|e| panic!("parse b_def: {e}"));
    let v_none: serde_json::Value =
        serde_json::from_str(b_none).unwrap_or_else(|e| panic!("parse b_none: {e}"));
    assert_eq!(v_def["prompt_cache_key"], "ab".repeat(32));
    assert_eq!(v_def["stream_options"]["include_usage"], true);
    assert!(v_def.get("cache_prompt").is_none());
    assert_eq!(v_none["cache_prompt"], false);
    assert!(v_none.get("prompt_cache_key").is_none());
    assert_eq!(u2.input_tokens, 120);
    assert_eq!(u2.cached_input_tokens, 96);
    assert_eq!(u2.output_tokens, 12);
}

#[tokio::test]
async fn wave5b_loopback_transport_tools_cache_grammar_thinking_and_stream_errors() {
    use srx_agent::{
        AccountHandle, BlobDigest, CacheRetention, GrammarConstraint, LlmError, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let srv = tokio::spawn(async move {
        let mut captured = Vec::new();
        // 1. Anthropic complete with leading thinking block.
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s1: {e}"));
        captured.push(read_full_http_req(&mut s1).await);
        let body1 = r#"{"content":[{"type":"thinking","thinking":"plan"},{"type":"text","text":"final answer"}],"usage":{"input_tokens":10,"output_tokens":4}}"#;
        let resp1 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body1}",
            body1.len()
        );
        let _ = s1.write_all(resp1.as_bytes()).await;
        drop(s1);

        // 2. Anthropic stream returning mid-stream error.
        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s2: {e}"));
        captured.push(read_full_http_req(&mut s2).await);
        let body2 = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\"}}\n\n";
        let resp2 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body2}",
            body2.len()
        );
        let _ = s2.write_all(resp2.as_bytes()).await;
        drop(s2);

        // 3. OpenAI stream returning mid-stream error.
        let (mut s3, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s3: {e}"));
        captured.push(read_full_http_req(&mut s3).await);
        let body3 = "data: {\"error\":{\"type\":\"server_error\"}}\n\n";
        let resp3 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\n\r\n{body3}",
            body3.len()
        );
        let _ = s3.write_all(resp3.as_bytes()).await;
        drop(s3);

        captured
    });

    let base_req = |grammar: GrammarConstraint| LlmRequest {
        session: SessionId([2u8; 16]),
        idempotency_key: IdempotencyKey([3u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([0xcdu8; 32])),
        model_id: "claude-sonnet-4".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar,
        max_output_tokens: 64,
        messages_json: r#"[{"role":"user","content":"hello"}]"#.to_owned(),
        tools_json: Some(srx_agent::prompt::zone0_tools_json()),
    };

    let anth = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("anth: {e}"))
        .with_protocol(WireProtocol::AnthropicMessages);

    // BiDi override account handle and invalid grammar fail closed before connecting.
    let bidi_err = anth
        .complete(
            &AccountHandle("acct\u{202E}bad".to_owned()),
            base_req(GrammarConstraint::None),
        )
        .await;
    assert!(matches!(bidi_err, Err(LlmError::TransportFailed { .. })));
    let ebnf_err = anth
        .complete(
            &AccountHandle("acct-ok".to_owned()),
            base_req(GrammarConstraint::Ebnf("root ::= \"a\"".to_owned())),
        )
        .await;
    assert!(matches!(ebnf_err, Err(LlmError::GrammarRejected)));

    // 1. Anthropic complete: version header, tools[] cache_control, thinking skipped.
    let (txt, _) = anth
        .complete(
            &AccountHandle("acct-ok".to_owned()),
            base_req(GrammarConstraint::None),
        )
        .await
        .unwrap_or_else(|e| panic!("anth complete: {e}"));
    assert_eq!(txt, "final answer");

    // 2. Anthropic stream: mid-stream error propagated.
    let a_err = anth
        .stream(
            &AccountHandle("acct-ok".to_owned()),
            base_req(GrammarConstraint::None),
            CancelToken::new(),
        )
        .await;
    assert!(matches!(
        a_err,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("overloaded_error")
    ));

    // 3. OpenAI stream: response_format emitted and mid-stream error propagated.
    let oai = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("oai: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}}}"#;
    let o_err = oai
        .stream(
            &AccountHandle("acct-ok".to_owned()),
            base_req(GrammarConstraint::JsonSchema(schema.to_owned())),
            CancelToken::new(),
        )
        .await;
    assert!(matches!(
        o_err,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("server_error")
    ));

    let captured = srv.await.unwrap_or_else(|e| panic!("srv join: {e}"));
    assert!(
        captured[0]
            .to_ascii_lowercase()
            .contains("anthropic-version: 2023-06-01")
    );
    let (_, b0) = captured[0]
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing b0"));
    let v0: serde_json::Value =
        serde_json::from_str(b0).unwrap_or_else(|e| panic!("parse b0: {e}"));
    assert_eq!(v0["tools"][8]["cache_control"]["type"], "ephemeral");

    let (_, b2) = captured[2]
        .split_once("\r\n\r\n")
        .unwrap_or_else(|| panic!("missing b2"));
    let v2: serde_json::Value =
        serde_json::from_str(b2).unwrap_or_else(|e| panic!("parse b2: {e}"));
    assert_eq!(v2["response_format"]["type"], "json_schema");
    assert_eq!(v2["response_format"]["json_schema"]["strict"], true);
}

#[tokio::test]
async fn wave5c_loopback_transport_decodes_chunked_json_split_sse_and_rejects_smuggling() {
    use srx_agent::{
        AccountHandle, BlobDigest, CacheRetention, GrammarConstraint, LlmError, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};

    fn chunk(s: &str) -> String {
        format!("{:x}\r\n{s}\r\n", s.len())
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let srv = tokio::spawn(async move {
        // 1. Chunked JSON complete() split across 2 chunks.
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s1: {e}"));
        let _ = read_full_http_req(&mut s1).await;
        let full_json = r#"{"choices":[{"message":{"content":"chunked-ok"}}],"usage":{"prompt_tokens":12,"completion_tokens":3}}"#;
        let (p1, p2) = full_json.split_at(full_json.len() / 2);
        let resp1 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n{}{}0\r\n\r\n",
            chunk(p1),
            chunk(p2)
        );
        let _ = s1.write_all(resp1.as_bytes()).await;
        drop(s1);

        // 2. Chunked SSE stream() split mid-JSON across 2 HTTP chunks.
        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s2: {e}"));
        let _ = read_full_http_req(&mut s2).await;
        let ev = "data: {\"choices\":[{\"delta\":{\"content\":\"split-ok\"}}]}\n\ndata: [DONE]\n\n";
        let (e1, e2) = ev.split_at(24);
        let resp2 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n{}{}0\r\n\r\n",
            chunk(e1),
            chunk(e2)
        );
        let _ = s2.write_all(resp2.as_bytes()).await;
        drop(s2);

        // 3. Smuggling attempt with both Transfer-Encoding: chunked and Content-Length.
        let (mut s3, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s3: {e}"));
        let _ = read_full_http_req(&mut s3).await;
        let resp3 = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 5\r\n\r\n5\r\nhello\r\n0\r\n\r\n";
        let _ = s3.write_all(resp3.as_bytes()).await;
        drop(s3);
    });

    let req = LlmRequest {
        session: SessionId([5u8; 16]),
        idempotency_key: IdempotencyKey([6u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([0xefu8; 32])),
        model_id: "gpt-5".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 32,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        tools_json: None,
    };

    let client = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("client: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);

    let (txt, usage) = client
        .complete(&AccountHandle("acct-c1".to_owned()), req.clone())
        .await
        .unwrap_or_else(|e| panic!("chunked complete: {e}"));
    assert_eq!(txt, "chunked-ok");
    assert_eq!(usage.input_tokens, 12);
    assert_eq!(usage.output_tokens, 3);

    let (chunks, _) = client
        .stream(
            &AccountHandle("acct-c2".to_owned()),
            req.clone(),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("chunked stream: {e}"));
    let combined: String = chunks.iter().map(|c| c.text_delta.as_str()).collect();
    assert_eq!(combined, "split-ok");

    let smuggle = client
        .complete(&AccountHandle("acct-c3".to_owned()), req)
        .await;
    assert!(matches!(
        smuggle,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("conflicting")
    ));

    srv.await.unwrap_or_else(|e| panic!("srv join: {e}"));
}

#[tokio::test]
async fn batch_av_loopback_transport_rejects_tag_chars_smuggled_headers_and_bad_content_length() {
    use srx_agent::{
        AccountHandle, BlobDigest, CacheRetention, GrammarConstraint, LlmError, LlmRequest,
        LlmTransport, ModelIntent,
    };
    use srx_proto::{ContentDigest, IdempotencyKey, SessionId};

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let srv = tokio::spawn(async move {
        let responses = [
            "HTTP/1.1 200 OK\r\nX-Foo: 1\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Length: 2\r\n\r\nok",
            "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nshort",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding : chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
        ];
        for resp in responses {
            let (mut s, _) = listener
                .accept()
                .await
                .unwrap_or_else(|e| panic!("accept: {e}"));
            let _ = read_full_http_req(&mut s).await;
            let _ = s.write_all(resp.as_bytes()).await;
            drop(s);
        }
    });

    let req = LlmRequest {
        session: SessionId([9u8; 16]),
        idempotency_key: IdempotencyKey([8u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([0xabu8; 32])),
        model_id: "gpt-5".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 32,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        tools_json: None,
    };

    let client = LoopbackProxyTransport::new("127.0.0.1", port)
        .unwrap_or_else(|e| panic!("client: {e}"))
        .with_protocol(WireProtocol::OpenAiChat);

    // Unicode Tag character in AccountHandle is rejected before connecting.
    let bad_tag = client
        .complete(&AccountHandle("acct\u{E0041}bad".to_owned()), req.clone())
        .await;
    assert!(matches!(bad_tag, Err(LlmError::TransportFailed { .. })));

    let bare_lf = client
        .complete(&AccountHandle("acct-lf".to_owned()), req.clone())
        .await;
    assert!(matches!(bare_lf, Err(LlmError::TransportFailed { .. })));

    let dup_cl = client
        .complete(&AccountHandle("acct-dup".to_owned()), req.clone())
        .await;
    assert!(matches!(
        dup_cl,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("duplicate content-length")
    ));

    let mismatch_cl = client
        .complete(&AccountHandle("acct-mis".to_owned()), req.clone())
        .await;
    assert!(matches!(
        mismatch_cl,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("mismatch")
    ));

    let ws_hdr = client
        .complete(&AccountHandle("acct-ws".to_owned()), req)
        .await;
    assert!(matches!(
        ws_hdr,
        Err(LlmError::TransportFailed { ref detail }) if detail.contains("invalid HTTP response header name")
    ));

    srv.await.unwrap_or_else(|e| panic!("srv join: {e}"));
}
