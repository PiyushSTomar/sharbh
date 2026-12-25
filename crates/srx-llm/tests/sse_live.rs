use srx_llm::{
    AccountHandle, BlobDigest, CacheRetention, CancelToken, EngineKind, GrammarConstraint,
    HyperLocalClient, LlmError, LlmRequest, LlmTransport, ModelIntent,
};
use srx_proto::{ContentDigest, IdempotencyKey, SessionId};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn sample_req(model: &str) -> LlmRequest {
    LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([2u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([3u8; 32])),
        model_id: model.to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 128,
        messages_json: r#"[{"role":"user","content":"say hello"}]"#.to_owned(),
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    }
}

fn chunk(data: &str) -> String {
    format!("{:x}\r\n{data}\r\n", data.len())
}

#[tokio::test]
async fn openai_chunked_sse_streams_incrementally_with_usage() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            tokio::time::sleep(Duration::from_millis(15)).await;
            let e2 = "data: {\"choices\":[{\"delta\":{\"content\":\"Sharbh\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":4,\"prompt_tokens_details\":{\"cached_tokens\":8}}}\n\n";
            let _ = sock.write_all(chunk(e2).as_bytes()).await;
            let e3 = "data: [DONE]\n\n";
            let _ = sock.write_all(chunk(e3).as_bytes()).await;
            let _ = sock.write_all(b"0\r\n\r\n").await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let mut rx = transport
        .stream(
            &AccountHandle("acct-oai".to_owned()),
            sample_req("local-gguf"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut seen = Vec::new();
    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        if !c.text_delta.is_empty() {
            seen.push(c.text_delta);
        }
        if c.usage.is_some() {
            usage = c.usage;
        }
    }
    let usage = usage.unwrap_or_else(|| panic!("expected usage on final chunk"));
    assert_eq!(seen, vec!["Hello ".to_owned(), "Sharbh".to_owned()]);
    assert_eq!(usage.input_tokens, 12);
    assert_eq!(usage.output_tokens, 4);
    assert_eq!(usage.cached_input_tokens, 8);
}

#[tokio::test]
async fn ollama_ndjson_streams_with_token_counts() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let body = concat!(
                "{\"message\":{\"content\":\"Pure \"},\"done\":false}\n",
                "{\"message\":{\"content\":\"Rust\"},\"done\":false}\n",
                "{\"message\":{\"content\":\"\"},\"done\":true,\"prompt_eval_count\":20,\"eval_count\":6}\n",
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes()).await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Ollama,
        None,
        Some("qwen2.5-coder:3b".to_owned()),
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let mut rx = transport
        .stream(
            &AccountHandle("acct-ollama".to_owned()),
            sample_req("qwen2.5-coder:3b"),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut full = String::new();
    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        full.push_str(&c.text_delta);
        if c.usage.is_some() {
            usage = c.usage;
        }
    }
    let usage = usage.unwrap_or_else(|| panic!("expected usage"));
    assert_eq!(full, "Pure Rust");
    assert_eq!(usage.input_tokens, 20);
    assert_eq!(usage.output_tokens, 6);
}

#[tokio::test]
async fn cancel_token_aborts_stalled_sse_stream_promptly() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    tokio::spawn(async move {
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req_buf = [0u8; 4096];
            let _ = sock.read(&mut req_buf).await;
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"First\"}}]}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));
    let cancel = CancelToken::new();
    let cancel_trigger = cancel.clone();
    let start = Instant::now();
    let mut rx = transport
        .stream(
            &AccountHandle("acct-cancel".to_owned()),
            sample_req("local-gguf"),
            cancel,
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut saw_cancel = false;
    while let Some(item) = rx.recv().await {
        match item {
            Ok(c) if c.text_delta == "First" => cancel_trigger.cancel(),
            Ok(_) => {}
            Err(LlmError::StreamCancelled) => {
                saw_cancel = true;
                break;
            }
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
    assert!(saw_cancel);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn non_loopback_endpoint_is_rejected() {
    assert!(matches!(
        HyperLocalClient::new(
            "http://8.8.8.8:443".to_owned(),
            EngineKind::LlamaServer,
            None,
            None,
            None,
            0,
        ),
        Err(LlmError::NonLoopbackRejected { .. })
    ));
}

#[tokio::test]
async fn llama_server_cache_prompt_false_and_timings_stream_merge() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        let mut raw_req = Vec::new();
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut tmp = [0u8; 4096];
            let mut header_end = None;
            let mut content_len = 0usize;
            while let Ok(n) = sock.read(&mut tmp).await {
                if n == 0 {
                    break;
                }
                raw_req.extend_from_slice(&tmp[..n]);
                if header_end.is_none()
                    && let Some(pos) = raw_req.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let end = pos + 4;
                    header_end = Some(end);
                    let hdr_str = String::from_utf8_lossy(&raw_req[..end]);
                    for line in hdr_str.lines() {
                        if let Some((k, v)) = line.split_once(':')
                            && k.trim().eq_ignore_ascii_case("content-length")
                        {
                            content_len = v.trim().parse::<usize>().unwrap_or(0);
                        }
                    }
                }
                if let Some(end) = header_end
                    && raw_req.len() >= end + content_len
                {
                    break;
                }
            }
            let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
            let _ = sock.write_all(header.as_bytes()).await;
            let e1 = "data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":5}}\n\n";
            let _ = sock.write_all(chunk(e1).as_bytes()).await;
            let e2 = "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"timings\":{\"cache_n\":80,\"prompt_n\":20,\"predicted_n\":5}}\n\n";
            let _ = sock.write_all(chunk(e2).as_bytes()).await;
            let e3 = "data: [DONE]\n\n";
            let _ = sock.write_all(chunk(e3).as_bytes()).await;
            let _ = sock.write_all(b"0\r\n\r\n").await;
        }
        String::from_utf8_lossy(&raw_req).into_owned()
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));

    let default_body = transport
        .build_chat_body_bytes(&sample_req("local-gguf"), true)
        .unwrap_or_else(|e| panic!("default body: {e}"));
    let default_str = String::from_utf8_lossy(&default_body);
    assert!(!default_str.contains("cache_prompt"));

    let mut eph_req = sample_req("local-gguf");
    eph_req.cache_retention = CacheRetention::None;
    let mut rx = transport
        .stream(
            &AccountHandle("acct-llama".to_owned()),
            eph_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream: {e}"));

    let mut usage = None;
    while let Some(item) = rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk: {e}"));
        if c.done {
            usage = c.usage;
        }
    }
    let captured_req = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    assert!(
        captured_req.contains("\"cache_prompt\":false"),
        "expected cache_prompt:false in request: {captured_req}"
    );
    let usage = usage.unwrap_or_else(|| panic!("expected merged usage on final chunk"));
    assert_eq!(usage.input_tokens, 100);
    assert_eq!(usage.cached_input_tokens, 80);
    assert_eq!(usage.output_tokens, 5);
}

#[tokio::test]
async fn hyper_local_client_streams_gemini_and_bedrock_with_cache_usage() {
    use srx_llm::sse::WireProtocol;

    async fn read_one_http_request(sock: &mut tokio::net::TcpStream) -> String {
        let mut raw = Vec::new();
        let mut tmp = [0u8; 4096];
        let mut hdr_end = None;
        let mut content_len = 0usize;
        while let Ok(n) = sock.read(&mut tmp).await {
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&tmp[..n]);
            if hdr_end.is_none()
                && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
            {
                let end = pos + 4;
                hdr_end = Some(end);
                for line in String::from_utf8_lossy(&raw[..end]).lines() {
                    if let Some((k, v)) = line.split_once(':')
                        && k.trim().eq_ignore_ascii_case("content-length")
                    {
                        content_len = v.trim().parse::<usize>().unwrap_or(0);
                    }
                }
            }
            if let Some(end) = hdr_end
                && raw.len() >= end + content_len
            {
                break;
            }
        }
        String::from_utf8_lossy(&raw).into_owned()
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        // 1) Gemini SSE stream
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept gemini: {e}"));
        let r1 = read_one_http_request(&mut s1).await;
        let hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        let _ = s1.write_all(hdr.as_bytes()).await;
        let g1 = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Gem \"}]}}]}\n\n";
        let _ = s1.write_all(chunk(g1).as_bytes()).await;
        let g2 = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"OK\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":90,\"cachedContentTokenCount\":60,\"candidatesTokenCount\":4}}\n\n";
        let _ = s1.write_all(chunk(g2).as_bytes()).await;
        let _ = s1.write_all(b"0\r\n\r\n").await;

        // 2) Bedrock SSE stream
        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept bedrock stream: {e}"));
        let r2 = read_one_http_request(&mut s2).await;
        let _ = s2.write_all(hdr.as_bytes()).await;
        let b1 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"Bedrock \"}}}\n\n";
        let _ = s2.write_all(chunk(b1).as_bytes()).await;
        let b2 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"Stream\"}}}\n\n";
        let _ = s2.write_all(chunk(b2).as_bytes()).await;
        let b3 = "data: {\"metadata\":{\"usage\":{\"inputTokens\":100,\"cacheReadInputTokens\":400,\"cacheWriteInputTokens\":50,\"outputTokens\":8}}}\n\n";
        let _ = s2.write_all(chunk(b3).as_bytes()).await;
        let b4 = "data: {\"messageStop\":{\"stopReason\":\"end_turn\"}}\n\n";
        let _ = s2.write_all(chunk(b4).as_bytes()).await;
        let _ = s2.write_all(b"0\r\n\r\n").await;

        // 3) Bedrock non-stream complete
        let (mut s3, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept bedrock complete: {e}"));
        let r3 = read_one_http_request(&mut s3).await;
        let body = r#"{"output":{"message":{"content":[{"text":"Complete"}]}},"usage":{"inputTokens":20,"cacheReadInputTokens":120,"cacheWriteInputTokens":10,"outputTokens":3}}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let _ = s3.write_all(resp.as_bytes()).await;
        (r1, r2, r3)
    });

    let transport = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("transport: {e}"));

    let msgs = r#"[{"role":"system","content":"Stay concise."},{"role":"user","content":"Hi"},{"role":"assistant","content":"Hello"},{"role":"user","content":"Ping"}]"#;

    let mut g_req = sample_req("gemini-2.5-pro");
    g_req.messages_json = msgs.to_owned();
    g_req.wire_protocol = Some(WireProtocol::GoogleGemini);
    let mut g_rx = transport
        .stream(
            &AccountHandle("acct-gem".to_owned()),
            g_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("gemini stream: {e}"));
    let mut g_text = String::new();
    let mut g_usage = None;
    while let Some(item) = g_rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("gemini chunk: {e}"));
        g_text.push_str(&c.text_delta);
        if c.done {
            g_usage = c.usage;
        }
    }
    assert_eq!(g_text, "Gem OK");
    let gu = g_usage.unwrap_or_else(|| panic!("expected gemini stream usage"));
    assert_eq!(gu.input_tokens, 90);
    assert_eq!(gu.cached_input_tokens, 60);
    assert_eq!(gu.output_tokens, 4);

    let mut b_req = sample_req("anthropic.claude-sonnet-4");
    b_req.messages_json = msgs.to_owned();
    b_req.wire_protocol = Some(WireProtocol::AwsBedrockConverse);
    let mut b_rx = transport
        .stream(
            &AccountHandle("acct-br".to_owned()),
            b_req.clone(),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("bedrock stream: {e}"));
    let mut b_text = String::new();
    let mut b_usage = None;
    while let Some(item) = b_rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("bedrock chunk: {e}"));
        b_text.push_str(&c.text_delta);
        if c.done {
            b_usage = c.usage;
        }
    }
    assert_eq!(b_text, "Bedrock Stream");
    let bu = b_usage.unwrap_or_else(|| panic!("expected bedrock stream usage"));
    assert_eq!(bu.input_tokens, 100);
    assert_eq!(bu.cached_input_tokens, 400);
    assert_eq!(bu.cache_creation_input_tokens, 50);
    assert_eq!(bu.output_tokens, 8);

    let (c_text, cu) = transport
        .complete(&AccountHandle("acct-br".to_owned()), b_req)
        .await
        .unwrap_or_else(|e| panic!("bedrock complete: {e}"));
    assert_eq!(c_text, "Complete");
    assert_eq!(cu.input_tokens, 20);
    assert_eq!(cu.cached_input_tokens, 120);
    assert_eq!(cu.cache_creation_input_tokens, 10);
    assert_eq!(cu.output_tokens, 3);

    let (r1, r2, r3) = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    assert!(r1.contains("systemInstruction"));
    assert!(r2.contains("\"system\"") && r2.contains("cachePoint"));
    assert!(r3.contains("\"system\"") && r3.contains("cachePoint"));
}

async fn read_one_http_request(sock: &mut tokio::net::TcpStream) -> String {
    let mut raw = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut hdr_end = None;
    let mut content_len = 0usize;
    while let Ok(n) = sock.read(&mut tmp).await {
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&tmp[..n]);
        if hdr_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
        {
            let end = pos + 4;
            hdr_end = Some(end);
            for line in String::from_utf8_lossy(&raw[..end]).lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end) = hdr_end
            && raw.len() >= end + content_len
        {
            break;
        }
    }
    String::from_utf8_lossy(&raw).into_owned()
}

#[tokio::test]
async fn hyper_local_client_auto_detects_gemini_bedrock_proxy_and_pins_llama_slot() {
    use srx_llm::sse::WireProtocol;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let proxy = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("proxy client: {e}"));

    let mut req = sample_req("gemini-2.5-pro");
    req.wire_protocol = None;
    req.upstream_path = None;
    req.upstream_host = Some("generativelanguage.googleapis.com".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::GoogleGemini
    );

    req.upstream_host = Some("bedrock-runtime.us-east-1.amazonaws.com".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::AwsBedrockConverse
    );

    req.upstream_host = Some("proxy.example.com".to_owned());
    req.upstream_path = Some("/v1beta/models/gemini-2.5-pro:streamGenerateContent".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::GoogleGemini
    );

    req.upstream_path = Some("/model/anthropic.claude-sonnet-4/converse-stream".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::AwsBedrockConverse
    );

    req.upstream_path = None;
    req.upstream_host = Some("api.anthropic.com".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::AnthropicMessages
    );

    req.upstream_path = Some("/v1/responses".to_owned());
    req.upstream_host = Some("api.openai.com".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::OpenAiResponses
    );

    req.upstream_path = None;
    req.upstream_host = Some("api.openai.com".to_owned());
    assert_eq!(
        proxy.effective_wire_protocol(&req),
        WireProtocol::OpenAiChat
    );

    let llama = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        1,
    )
    .unwrap_or_else(|e| panic!("llama client: {e}"));
    let default_body = String::from_utf8_lossy(
        &llama
            .build_chat_body_bytes(&sample_req("local-gguf"), true)
            .unwrap_or_else(|e| panic!("default llama body: {e}")),
    )
    .into_owned();
    assert!(
        default_body.contains("\"id_slot\":1"),
        "expected id_slot:1 in default llama request: {default_body}"
    );
    assert!(!default_body.contains("cache_prompt"));

    let mut eph_llama_req = sample_req("local-gguf");
    eph_llama_req.cache_retention = CacheRetention::None;
    let eph_body = String::from_utf8_lossy(
        &llama
            .build_chat_body_bytes(&eph_llama_req, true)
            .unwrap_or_else(|e| panic!("ephemeral llama body: {e}")),
    )
    .into_owned();
    assert!(
        eph_body.contains("\"cache_prompt\":false"),
        "expected cache_prompt:false in ephemeral llama request: {eph_body}"
    );
    assert!(
        !eph_body.contains("id_slot"),
        "expected id_slot omitted in ephemeral llama request: {eph_body}"
    );

    let server = tokio::spawn(async move {
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept gemini proxy: {e}"));
        let r1 = read_one_http_request(&mut s1).await;
        let g_hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        let _ = s1.write_all(g_hdr.as_bytes()).await;
        let g_ev = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"AutoGem\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":70,\"cachedContentTokenCount\":50,\"candidatesTokenCount\":3}}\n\n";
        let _ = s1.write_all(chunk(g_ev).as_bytes()).await;
        let _ = s1.write_all(b"0\r\n\r\n").await;

        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept bedrock proxy: {e}"));
        let r2 = read_one_http_request(&mut s2).await;
        let b_hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        let _ = s2.write_all(b_hdr.as_bytes()).await;
        let b_ev1 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"AutoBr\"}}}\n\n";
        let b_ev2 = "data: {\"metadata\":{\"usage\":{\"inputTokens\":80,\"outputTokens\":6,\"cacheReadInputTokens\":200,\"cacheWriteInputTokens\":25}}}\n\n";
        let b_ev3 = "data: {\"messageStop\":{\"stopReason\":\"end_turn\"}}\n\n";
        let _ = s2.write_all(chunk(b_ev1).as_bytes()).await;
        let _ = s2.write_all(chunk(b_ev2).as_bytes()).await;
        let _ = s2.write_all(chunk(b_ev3).as_bytes()).await;
        let _ = s2.write_all(b"0\r\n\r\n").await;

        (r1, r2)
    });

    let msgs = r#"[{"role":"system","content":"Stay concise."},{"role":"user","content":"Hi"},{"role":"assistant","content":"Hello"},{"role":"user","content":"Ping"}]"#;

    let mut g_req = sample_req("gemini-2.5-pro");
    g_req.messages_json = msgs.to_owned();
    g_req.wire_protocol = None;
    g_req.upstream_path = None;
    g_req.upstream_host = Some("generativelanguage.googleapis.com".to_owned());
    g_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let mut g_rx = proxy
        .stream(
            &AccountHandle("acct-gem-proxy".to_owned()),
            g_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("gemini proxy stream: {e}"));
    let mut g_text = String::new();
    let mut g_usage = None;
    while let Some(item) = g_rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("gemini proxy chunk: {e}"));
        g_text.push_str(&c.text_delta);
        if c.done {
            g_usage = c.usage;
        }
    }
    assert_eq!(g_text, "AutoGem");
    let gu = g_usage.unwrap_or_else(|| panic!("expected gemini proxy usage"));
    assert_eq!(gu.input_tokens, 70);
    assert_eq!(gu.cached_input_tokens, 50);
    assert_eq!(gu.output_tokens, 3);

    let mut b_req = sample_req("anthropic.claude-sonnet-4");
    b_req.messages_json = msgs.to_owned();
    b_req.wire_protocol = None;
    b_req.upstream_path = None;
    b_req.upstream_host = Some("bedrock-runtime.us-east-1.amazonaws.com".to_owned());
    b_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let mut b_rx = proxy
        .stream(
            &AccountHandle("acct-br-proxy".to_owned()),
            b_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("bedrock proxy stream: {e}"));
    let mut b_text = String::new();
    let mut b_usage = None;
    while let Some(item) = b_rx.recv().await {
        let c = item.unwrap_or_else(|e| panic!("bedrock proxy chunk: {e}"));
        b_text.push_str(&c.text_delta);
        if c.done {
            b_usage = c.usage;
        }
    }
    assert_eq!(b_text, "AutoBr");
    let bu = b_usage.unwrap_or_else(|| panic!("expected bedrock proxy usage"));
    assert_eq!(bu.input_tokens, 80);
    assert_eq!(bu.cached_input_tokens, 200);
    assert_eq!(bu.cache_creation_input_tokens, 25);
    assert_eq!(bu.output_tokens, 6);

    let (r1, r2) = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    assert!(
        r1.starts_with("POST /v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse HTTP/1.1"),
        "unexpected gemini request line: {r1}"
    );
    assert!(
        r2.starts_with("POST /model/anthropic.claude-sonnet-4/converse-stream HTTP/1.1"),
        "unexpected bedrock request line: {r2}"
    );
    assert!(r1.contains("systemInstruction"));
    assert!(r2.contains("\"system\"") && r2.contains("cachePoint"));

    let mut path_req = sample_req("gemini-2.5-pro");
    path_req.wire_protocol = None;
    path_req.upstream_path = None;
    path_req.upstream_host = Some("generativelanguage.googleapis.com".to_owned());
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, false)
            .unwrap_or_else(|e| panic!("gemini path: {e}")),
        "/v1beta/models/gemini-2.5-pro:generateContent"
    );
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, true)
            .unwrap_or_else(|e| panic!("gemini stream path: {e}")),
        "/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse"
    );
    path_req.model_id = "models/gemini-2.5-pro".to_owned();
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, false)
            .unwrap_or_else(|e| panic!("gemini prefixed model path: {e}")),
        "/v1beta/models/gemini-2.5-pro:generateContent"
    );

    path_req.upstream_host = Some("bedrock-runtime.us-east-1.amazonaws.com".to_owned());
    path_req.model_id = "anthropic.claude-sonnet-4-20250514-v1:0".to_owned();
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, false)
            .unwrap_or_else(|e| panic!("bedrock path: {e}")),
        "/model/anthropic.claude-sonnet-4-20250514-v1:0/converse"
    );
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, true)
            .unwrap_or_else(|e| panic!("bedrock stream path: {e}")),
        "/model/anthropic.claude-sonnet-4-20250514-v1:0/converse-stream"
    );

    path_req.upstream_path = Some("/custom/override".to_owned());
    assert_eq!(
        proxy
            .resolved_request_path(&path_req, true)
            .unwrap_or_else(|e| panic!("override path: {e}")),
        "/custom/override"
    );

    path_req.upstream_path = None;
    path_req.upstream_host = Some("generativelanguage.googleapis.com".to_owned());
    for bad in ["../admin", "gemini?key=leak", "bad/model", "bad\nmodel"] {
        path_req.model_id = bad.to_owned();
        assert!(
            proxy.resolved_request_path(&path_req, false).is_err(),
            "expected rejection for invalid model_id {bad:?}"
        );
    }
}

#[tokio::test]
async fn bedrock_stream_captures_trailing_metadata_after_message_stop() {
    use srx_llm::sse::WireProtocol;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        let hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";

        // Stream 1: real AWS Bedrock ConverseStream order (`messageStop` before `metadata`).
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s1: {e}"));
        let mut buf = [0u8; 4096];
        let _ = s1.read(&mut buf).await;
        let _ = s1.write_all(hdr.as_bytes()).await;
        let ev1 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"Hello \"}}}\n\n";
        let ev2 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"Bedrock\"}}}\n\n";
        let ev3 = "data: {\"messageStop\":{\"stopReason\":\"end_turn\"}}\n\n";
        let ev4 = "data: {\"metadata\":{\"usage\":{\"inputTokens\":120,\"outputTokens\":9,\"cacheReadInputTokens\":500,\"cacheWriteInputTokens\":40}}}\n\n";
        let _ = s1.write_all(chunk(ev1).as_bytes()).await;
        let _ = s1.write_all(chunk(ev2).as_bytes()).await;
        let _ = s1.write_all(chunk(ev3).as_bytes()).await;
        let _ = s1.write_all(chunk(ev4).as_bytes()).await;
        let _ = s1.write_all(b"0\r\n\r\n").await;

        // Stream 2: EOF after `messageStop` with no trailing `metadata` frame.
        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s2: {e}"));
        let _ = s2.read(&mut buf).await;
        let _ = s2.write_all(hdr.as_bytes()).await;
        let ev5 = "data: {\"contentBlockDelta\":{\"delta\":{\"text\":\"NoMeta\"}}}\n\n";
        let _ = s2.write_all(chunk(ev5).as_bytes()).await;
        let _ = s2.write_all(chunk(ev3).as_bytes()).await;
        let _ = s2.write_all(b"0\r\n\r\n").await;
    });

    let proxy = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("proxy: {e}"));

    let mut req = sample_req("anthropic.claude-sonnet-4");
    req.wire_protocol = Some(WireProtocol::AwsBedrockConverse);
    req.upstream_host = Some("bedrock-runtime.us-east-1.amazonaws.com".to_owned());
    req.declassification_receipt_b64 = Some("receipt-ok".to_owned());

    let mut rx1 = proxy
        .stream(
            &AccountHandle("acct-br1".to_owned()),
            req.clone(),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream 1: {e}"));
    let mut text1 = String::new();
    let mut done1 = false;
    let mut usage1 = None;
    while let Some(item) = rx1.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk 1: {e}"));
        text1.push_str(&c.text_delta);
        if c.done {
            done1 = true;
            usage1 = c.usage;
        }
    }
    assert!(done1);
    assert_eq!(text1, "Hello Bedrock");
    let u1 = usage1.unwrap_or_else(|| panic!("expected trailing bedrock metadata usage"));
    assert_eq!(u1.input_tokens, 120);
    assert_eq!(u1.output_tokens, 9);
    assert_eq!(u1.cached_input_tokens, 500);
    assert_eq!(u1.cache_creation_input_tokens, 40);

    let mut rx2 = proxy
        .stream(
            &AccountHandle("acct-br2".to_owned()),
            req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream 2: {e}"));
    let mut text2 = String::new();
    let mut done2 = false;
    let mut usage2 = None;
    while let Some(item) = rx2.recv().await {
        let c = item.unwrap_or_else(|e| panic!("chunk 2: {e}"));
        text2.push_str(&c.text_delta);
        if c.done {
            done2 = true;
            usage2 = c.usage;
        }
    }
    assert!(done2);
    assert_eq!(text2, "NoMeta");
    assert!(usage2.is_none());

    server.await.unwrap_or_else(|e| panic!("server join: {e}"));
}

#[tokio::test]
async fn wave4z_anthropic_version_stream_errors_and_two_slot_soft_unload() {
    use srx_llm::sse::WireProtocol;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        let mut captured = Vec::new();
        // 1. Anthropic complete()
        let (mut s1, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s1: {e}"));
        captured.push(read_one_http_request(&mut s1).await);
        let c_body = r#"{"content":[{"type":"text","text":"ok"}],"usage":{"input_tokens":5,"output_tokens":1}}"#;
        let c_resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{c_body}",
            c_body.len()
        );
        let _ = s1.write_all(c_resp.as_bytes()).await;

        // 2. Anthropic stream() with mid-stream error event
        let (mut s2, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s2: {e}"));
        captured.push(read_one_http_request(&mut s2).await);
        let sse_hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        let _ = s2.write_all(sse_hdr.as_bytes()).await;
        let a_ev = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"busy\"}}\n\n";
        let _ = s2.write_all(chunk(a_ev).as_bytes()).await;
        let _ = s2.write_all(b"0\r\n\r\n").await;

        // 3. OpenAI Responses stream() with data-only response.failed (no event: line)
        let (mut s3, _) = listener
            .accept()
            .await
            .unwrap_or_else(|e| panic!("accept s3: {e}"));
        captured.push(read_one_http_request(&mut s3).await);
        let _ = s3.write_all(sse_hdr.as_bytes()).await;
        let o_ev = "data: {\"type\":\"response.failed\"}\n\n";
        let _ = s3.write_all(chunk(o_ev).as_bytes()).await;
        let _ = s3.write_all(b"0\r\n\r\n").await;

        // 4. Two-slot erase (200, 200)
        for status in [
            "200 OK",
            "200 OK",
            "200 OK",
            "404 Not Found",
            "500 Internal Server Error",
        ] {
            let (mut s, _) = listener
                .accept()
                .await
                .unwrap_or_else(|e| panic!("accept slot {status}: {e}"));
            captured.push(read_one_http_request(&mut s).await);
            let resp = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n");
            let _ = s.write_all(resp.as_bytes()).await;
        }
        captured
    });

    let proxy = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("proxy: {e}"));

    let mut a_req = sample_req("claude-sonnet-4");
    a_req.wire_protocol = Some(WireProtocol::AnthropicMessages);
    a_req.upstream_host = Some("api.anthropic.com".to_owned());
    a_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let (txt, _) = proxy
        .complete(&AccountHandle("acct-a1".to_owned()), a_req.clone())
        .await
        .unwrap_or_else(|e| panic!("anthropic complete: {e}"));
    assert_eq!(txt, "ok");

    let mut a_rx = proxy
        .stream(
            &AccountHandle("acct-a2".to_owned()),
            a_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("anthropic stream: {e}"));
    let a_err = a_rx.recv().await;
    assert!(
        matches!(
            a_err,
            Some(Err(LlmError::TransportFailed { ref detail }))
                if detail.contains("overloaded_error")
        ),
        "expected Anthropic overloaded_error propagation, got {a_err:?}"
    );

    let mut o_req = sample_req("gpt-5");
    o_req.wire_protocol = Some(WireProtocol::OpenAiResponses);
    o_req.upstream_host = Some("api.openai.com".to_owned());
    o_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let mut o_rx = proxy
        .stream(
            &AccountHandle("acct-o1".to_owned()),
            o_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("responses stream: {e}"));
    let o_err = o_rx.recv().await;
    assert!(
        matches!(
            o_err,
            Some(Err(LlmError::TransportFailed { ref detail }))
                if detail.contains("OpenAI Responses stream failed")
        ),
        "expected data-only response.failed propagation, got {o_err:?}"
    );

    let llama = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::LlamaServer,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("llama: {e}"));
    llama
        .soft_unload_slots(&[0, 1], 2_000)
        .await
        .unwrap_or_else(|e| panic!("two-slot erase: {e}"));
    llama
        .soft_unload_slots(&[0, 1], 2_000)
        .await
        .unwrap_or_else(|e| panic!("single-slot 404 tolerated: {e}"));
    assert!(llama.soft_unload_slots(&[0, 1], 2_000).await.is_err());

    let captured = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    assert!(
        captured[0]
            .to_ascii_lowercase()
            .contains("anthropic-version: 2023-06-01"),
        "missing anthropic-version on complete: {}",
        captured[0]
    );
    assert!(
        captured[1]
            .to_ascii_lowercase()
            .contains("anthropic-version: 2023-06-01"),
        "missing anthropic-version on stream: {}",
        captured[1]
    );
    assert!(captured[3].starts_with("POST /slots/0?action=erase HTTP/1.1"));
    assert!(captured[4].starts_with("POST /slots/1?action=erase HTTP/1.1"));
    assert!(captured[5].starts_with("POST /slots/0?action=erase HTTP/1.1"));
    assert!(captured[6].starts_with("POST /slots/1?action=erase HTTP/1.1"));
    assert!(captured[7].starts_with("POST /slots/0?action=erase HTTP/1.1"));
}

#[tokio::test]
async fn wave5a_live_proxy_grammar_and_midstream_errors() {
    use srx_llm::GrammarConstraint;
    use srx_llm::sse::WireProtocol;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("bind: {e}"));
    let port = listener
        .local_addr()
        .unwrap_or_else(|e| panic!("addr: {e}"))
        .port();

    let server = tokio::spawn(async move {
        let sse_hdr = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
        let mut captured = Vec::new();
        for ev in [
            "data: {\"type\":\"response.completed\",\"response\":{\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}}\n\n",
            "data: {\"error\":{\"status\":\"RESOURCE_EXHAUSTED\"}}\n\n",
            "data: {\"error\":{\"type\":\"server_error\"}}\n\n",
            "data: {\"throttlingException\":{\"message\":\"slow down\"}}\n\n",
        ] {
            let (mut s, _) = listener
                .accept()
                .await
                .unwrap_or_else(|e| panic!("accept: {e}"));
            captured.push(read_one_http_request(&mut s).await);
            let _ = s.write_all(sse_hdr.as_bytes()).await;
            let _ = s.write_all(chunk(ev).as_bytes()).await;
            let _ = s.write_all(b"0\r\n\r\n").await;
        }
        captured
    });

    let proxy = HyperLocalClient::new(
        format!("http://127.0.0.1:{port}"),
        EngineKind::Proxy,
        None,
        None,
        None,
        0,
    )
    .unwrap_or_else(|e| panic!("proxy: {e}"));
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}}}"#;

    // 1. OpenAI Responses carries text.format for JsonSchema.
    let mut r_req = sample_req("gpt-5");
    r_req.wire_protocol = Some(WireProtocol::OpenAiResponses);
    r_req.upstream_host = Some("api.openai.com".to_owned());
    r_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    r_req.grammar = GrammarConstraint::JsonSchema(schema.to_owned());
    let mut r_rx = proxy
        .stream(
            &AccountHandle("acct-r".to_owned()),
            r_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("responses stream: {e}"));
    let r_chunk = r_rx
        .recv()
        .await
        .unwrap_or_else(|| panic!("expected chunk"))
        .unwrap_or_else(|e| panic!("responses chunk err: {e}"));
    assert!(r_chunk.done);

    // 2. Gemini carries generationConfig.responseSchema and propagates mid-stream error.
    let mut g_req = sample_req("gemini-2.5-pro");
    g_req.wire_protocol = Some(WireProtocol::GoogleGemini);
    g_req.upstream_host = Some("generativelanguage.googleapis.com".to_owned());
    g_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    g_req.grammar = GrammarConstraint::JsonSchema(schema.to_owned());
    let mut g_rx = proxy
        .stream(
            &AccountHandle("acct-g".to_owned()),
            g_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("gemini stream: {e}"));
    let g_err = g_rx.recv().await;
    assert!(matches!(
        g_err,
        Some(Err(LlmError::TransportFailed { ref detail })) if detail.contains("RESOURCE_EXHAUSTED")
    ));

    // 3. OpenAI Chat propagates mid-stream error.
    let mut o_req = sample_req("gpt-5");
    o_req.wire_protocol = Some(WireProtocol::OpenAiChat);
    o_req.upstream_host = Some("api.openai.com".to_owned());
    o_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let mut o_rx = proxy
        .stream(
            &AccountHandle("acct-o".to_owned()),
            o_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("openai chat stream: {e}"));
    let o_err = o_rx.recv().await;
    assert!(matches!(
        o_err,
        Some(Err(LlmError::TransportFailed { ref detail })) if detail.contains("server_error")
    ));

    // 4. Bedrock propagates mid-stream throttlingException.
    let mut b_req = sample_req("anthropic.claude-sonnet-4");
    b_req.wire_protocol = Some(WireProtocol::AwsBedrockConverse);
    b_req.upstream_host = Some("bedrock-runtime.us-east-1.amazonaws.com".to_owned());
    b_req.declassification_receipt_b64 = Some("receipt-ok".to_owned());
    let mut b_rx = proxy
        .stream(
            &AccountHandle("acct-b".to_owned()),
            b_req,
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("bedrock stream: {e}"));
    let b_err = b_rx.recv().await;
    assert!(matches!(
        b_err,
        Some(Err(LlmError::TransportFailed { ref detail })) if detail.contains("throttlingException")
    ));

    let captured = server.await.unwrap_or_else(|e| panic!("server join: {e}"));
    let r_body = captured[0]
        .split_once("\r\n\r\n")
        .map_or(captured[0].as_str(), |(_, b)| b);
    let r_json: serde_json::Value =
        serde_json::from_str(r_body).unwrap_or_else(|e| panic!("parse responses body: {e}"));
    assert_eq!(r_json["text"]["format"]["type"], "json_schema");
    assert_eq!(r_json["text"]["format"]["name"], "srx_structured_output");
    assert_eq!(r_json["text"]["format"]["strict"], true);
    assert_eq!(r_json["text"]["format"]["schema"]["type"], "object");
    assert!(captured[1].contains("\"responseSchema\""));
}
