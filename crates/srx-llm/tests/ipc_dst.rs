//! Phase 2 pipe IPC DST tests (`T-INF-12` and `T-INF-13`).

#![cfg(feature = "local-infer")]

use srx_llm::ipc::{WorkerPipeClient, WorkerRequest, decode_worker_request, encode_worker_request};
use srx_llm::{
    CacheRetention, GrammarConstraint, LeaseRevoke, LlmError, ModelIntent, WorkerInferReq,
};
use srx_proto::{MAX_GRAMMAR_BYTES, MAX_WORKER_PROMPT_BYTES, StreamSeqTracker};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn spawn_local_worker() -> (std::process::Child, WorkerPipeClient) {
    spawn_local_worker_with_args(&[])
}

fn spawn_local_worker_with_args(extra_args: &[&str]) -> (std::process::Child, WorkerPipeClient) {
    let bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let mut child = Command::new(bin)
        .args(extra_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm-local: {e}"));

    let mut child_stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("missing stdin"));
    let mut child_stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));

    let (to_worker_async, mut to_worker_pump) = tokio::io::duplex(512 * 1024);
    let (mut from_worker_pump, from_worker_async) = tokio::io::duplex(512 * 1024);

    tokio::spawn(async move {
        use tokio::io::AsyncReadExt;
        let mut buf = vec![0u8; 64 * 1024];
        while let Ok(n) = to_worker_pump.read(&mut buf).await {
            if n == 0 {
                break;
            }
            if child_stdin.write_all(&buf[..n]).is_err() || child_stdin.flush().is_err() {
                break;
            }
        }
    });

    let (out_tx, mut out_rx) = tokio::sync::mpsc::channel::<Vec<u8>>(64);
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match child_stdout.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if out_tx.blocking_send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    tokio::spawn(async move {
        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = out_rx.recv().await {
            if from_worker_pump.write_all(&chunk).await.is_err() {
                break;
            }
        }
    });

    (
        child,
        WorkerPipeClient::new(from_worker_async, to_worker_async),
    )
}

// T-INF-12: Max-size 4 MiB prompt + mid-stream Cancel completes <= 50 ms without duplicate terminal frames.
#[tokio::test]
async fn pipe_cancel_under_max_prompt() {
    let (mut child, client) = spawn_local_worker();
    assert!(
        client
            .load("nonexistent-stub.gguf".to_owned())
            .await
            .unwrap_or_else(|e| panic!("load: {e}"))
    );
    assert!(client.last_headroom().is_some());

    let prompt = "a".repeat(MAX_WORKER_PROMPT_BYTES);
    let (req_id, mut rx) = client
        .infer_stream(WorkerInferReq {
            req_id: 1,
            model_label: "local".to_owned(),
            prompt,
            max_tokens: 32,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer_stream: {e}"));

    let first = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for first chunk"))
        .unwrap_or_else(|| panic!("stream closed before first chunk"))
        .unwrap_or_else(|e| panic!("first chunk error: {e}"));
    assert!(!first.done);

    let cancel_t0 = Instant::now();
    let ok = tokio::time::timeout(Duration::from_secs(2), client.cancel(req_id))
        .await
        .unwrap_or_else(|_| panic!("cancel RPC timed out"))
        .unwrap_or_else(|e| panic!("cancel RPC failed: {e}"));
    assert!(ok);

    let mut saw_cancel = false;
    let mut terminal_count = 0usize;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(2), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for stream termination"))
    {
        match item {
            Ok(ch) if ch.done => {
                terminal_count += 1;
            }
            Ok(_) => {}
            Err(LlmError::StreamCancelled) => {
                saw_cancel = true;
                terminal_count += 1;
            }
            Err(e) => panic!("unexpected stream error: {e}"),
        }
    }
    let cancel_elapsed = cancel_t0.elapsed();
    assert!(saw_cancel, "expected StreamCancelled after cancel()");
    assert_eq!(terminal_count, 1, "expected exactly one terminal frame");
    assert!(
        cancel_elapsed <= Duration::from_millis(50),
        "cancel took {:?} (> 50 ms)",
        cancel_elapsed
    );

    let ack = client
        .lease_revoke(LeaseRevoke {
            grant_id: [7u8; 16],
            grace_ms: 2_000,
        })
        .await
        .unwrap_or_else(|e| panic!("lease_revoke: {e}"));
    assert!(ack.released);

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
}

// T-INF-13: Prompts above 4 MiB and grammars above 4 KiB fail with PromptTooLarge pre-encode and post-decode.
#[tokio::test]
async fn prompt_too_large_above_cap() {
    let (_tx_read, rx_read) = tokio::io::duplex(1024);
    let (tx_write, _rx_write) = tokio::io::duplex(1024);
    let client = WorkerPipeClient::new(rx_read, tx_write);

    let over_prompt = WorkerInferReq {
        req_id: 2,
        model_label: "local".to_owned(),
        prompt: "p".repeat(MAX_WORKER_PROMPT_BYTES + 1),
        max_tokens: 8,
        grammar: GrammarConstraint::None,
        intent: ModelIntent::Quick,
        cache_retention: CacheRetention::Default,
        trace_ctx: None,
    };
    assert!(matches!(
        client.infer_stream(over_prompt.clone()).await,
        Err(LlmError::PromptTooLarge { .. })
    ));
    assert!(matches!(
        encode_worker_request(
            2,
            0,
            &WorkerRequest::Infer {
                req: over_prompt.clone()
            }
        ),
        Err(LlmError::PromptTooLarge { .. })
    ));

    let over_grammar = WorkerInferReq {
        req_id: 3,
        model_label: "local".to_owned(),
        prompt: "hi".to_owned(),
        max_tokens: 8,
        grammar: GrammarConstraint::JsonSchema("g".repeat(MAX_GRAMMAR_BYTES + 1)),
        intent: ModelIntent::Quick,
        cache_retention: CacheRetention::Default,
        trace_ctx: None,
    };
    assert!(matches!(
        client.infer_stream(over_grammar).await,
        Err(LlmError::PromptTooLarge { .. })
    ));

    // Verify receiver-side cap enforcement after decoding a raw frame bypassing encode_worker_request.
    let raw_body = serde_json::to_vec(&over_prompt).unwrap_or_else(|e| panic!("json: {e}"));
    let env = srx_proto::RpcEnvelope {
        proto_version: srx_proto::ProtoVersion::CURRENT,
        kind: srx_proto::rpc_kind::CMD_WORKER_INFER,
        body_bytes: raw_body,
        ext_bytes: Vec::new(),
    };
    let raw_frame = srx_proto::encode_worker_frame(srx_proto::FrameFlags::empty(), 0, &env)
        .unwrap_or_else(|e| panic!("encode raw frame: {e}"));
    let mut seq = StreamSeqTracker::new();
    assert!(matches!(
        decode_worker_request(&raw_frame, &mut seq),
        Err(LlmError::PromptTooLarge { .. })
    ));
}

#[cfg(unix)]
struct ChildGuard(Option<std::process::Child>);

#[cfg(unix)]
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut c) = self.0.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[cfg(unix)]
fn temp_test_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_nanos() % 1_000_000_000) as u64)
        .unwrap_or(0);
    let pid = std::process::id();
    let dir = std::path::PathBuf::from(format!("/tmp/srx-{tag}-{pid}-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[cfg(unix)]
#[test]
fn e2e_bench_pipe_real_srx_llm_local_binary() {
    use std::io::{BufRead, BufReader};

    let srx_llm_bin = env!("CARGO_BIN_EXE_srx-llm");
    let local_bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let mut child = Command::new(srx_llm_bin)
        .args([
            "bench-pipe",
            "--model",
            "nonexistent-stub.gguf",
            "--worker-bin",
            local_bin,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm bench-pipe: {e}"));

    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("missing stdin"));
    let stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));
    let mut reader = BufReader::new(stdout);
    let mut _guard = ChildGuard(Some(child));

    let ops = [
        serde_json::json!({ "op": "load" }),
        serde_json::json!({
            "op": "infer",
            "id": 1,
            "prompt": "ping",
            "max_tokens": 4,
            "intent": "quick",
            "model_label": "local",
            "grammar_json": null,
            "cancel_after_ms": null,
        }),
        serde_json::json!({ "op": "soft_unload" }),
        serde_json::json!({ "op": "quit" }),
    ];

    let mut replies = Vec::new();
    for op in &ops {
        writeln!(stdin, "{op}").unwrap_or_else(|e| panic!("write op: {e}"));
        stdin.flush().unwrap_or_else(|e| panic!("flush op: {e}"));
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .unwrap_or_else(|e| panic!("read reply: {e}"));
        assert!(n > 0, "unexpected EOF waiting for reply to {op}");
        let val: serde_json::Value =
            serde_json::from_str(line.trim()).unwrap_or_else(|e| panic!("parse reply JSON: {e}"));
        replies.push(val);
    }

    assert_eq!(replies[0]["ok"], true, "load failed: {}", replies[0]);
    assert_eq!(replies[1]["ok"], true, "infer failed: {}", replies[1]);
    assert!(replies[1]["ttft_ms"].as_f64().is_some_and(|v| v >= 0.0));
    assert!(
        replies[1]["decode_tok_per_s"]
            .as_f64()
            .is_some_and(|v| v > 0.0)
    );
    let text = replies[1]["text"].as_str().unwrap_or("");
    assert!(text.contains("local("), "unexpected infer text: {text}");
    assert!(
        text.contains("<<<SRX_TOOL_JSON>>>{\"ok\":true}"),
        "missing split envelope in infer text: {text}"
    );
    assert_eq!(replies[2]["ok"], true, "soft_unload failed: {}", replies[2]);
    assert!(
        replies[2]["soft_unload_ms"]
            .as_f64()
            .is_some_and(|v| v >= 0.0)
    );
    assert_eq!(replies[3]["ok"], true, "quit failed: {}", replies[3]);

    drop(stdin);
    let status = _guard
        .0
        .take()
        .unwrap_or_else(|| panic!("child missing"))
        .wait()
        .unwrap_or_else(|e| panic!("wait bench-pipe: {e}"));
    assert!(status.success(), "bench-pipe exited {status}");
}

#[cfg(unix)]
#[tokio::test]
async fn e2e_serve_local_infer_stream_reuse_and_cancel() {
    use srx_proto::rpc_kind::{
        CMD_LEASE_RELEASE, CMD_LEASE_REQUEST, CMD_LLM_CANCEL, CMD_LLM_INFER, CMD_LLM_MODEL_IMPORT,
        CMD_LLM_REGISTER, CMD_LLM_STATUS, CMD_SUP_SPAWN_LOCAL, CMD_SUP_STOP_WORKER,
        CMD_WORKER_CANCEL, CMD_WORKER_HEADROOM, CMD_WORKER_INFER, CMD_WORKER_LEASE_REVOKE,
        CMD_WORKER_LOAD,
    };
    use srx_proto::{
        CacheRetention, ClientHello, EgressTier, ErrorPayload, FRAME_HEADER_LEN, FrameFlags,
        LeaseState, LlmInferChunk, LlmInferRequest, LlmStatusResponse, MAX_FRAME_BYTES,
        MAX_HANDSHAKE_FRAME_BYTES, ModelImportRequest, ModelImportResponse, ProtoVersion,
        ResourceGrantDto, RpcEnvelope, ServerHandshakeReply, ServerHello, SocketPlane,
        WORKER_ID_LLM_LOCAL_BYTES, decode_handshake_msg, decode_worker_frame,
        decode_worker_frame_header, encode_handshake_msg, encode_worker_frame,
    };
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;
    use tokio::sync::{Mutex, mpsc};

    async fn read_hs<T: serde::de::DeserializeOwned>(
        stream: &mut tokio::net::unix::OwnedReadHalf,
    ) -> T {
        let mut len_buf = [0u8; 4];
        stream
            .read_exact(&mut len_buf)
            .await
            .unwrap_or_else(|e| panic!("read hs len: {e}"));
        let body_len = u32::from_le_bytes(len_buf) as usize;
        assert!(body_len <= MAX_HANDSHAKE_FRAME_BYTES);
        let mut buf = vec![0u8; 4 + body_len];
        buf[..4].copy_from_slice(&len_buf);
        stream
            .read_exact(&mut buf[4..])
            .await
            .unwrap_or_else(|e| panic!("read hs body: {e}"));
        decode_handshake_msg(&buf).unwrap_or_else(|e| panic!("decode hs: {e}"))
    }

    async fn write_hs<T: serde::Serialize>(stream: &mut tokio::net::unix::OwnedWriteHalf, msg: &T) {
        let bytes = encode_handshake_msg(msg).unwrap_or_else(|e| panic!("encode hs: {e}"));
        stream
            .write_all(&bytes)
            .await
            .unwrap_or_else(|e| panic!("write hs: {e}"));
        stream
            .flush()
            .await
            .unwrap_or_else(|e| panic!("flush hs: {e}"));
    }

    async fn read_frame(
        reader: &mut tokio::net::unix::OwnedReadHalf,
        seq: &mut StreamSeqTracker,
    ) -> Option<(FrameFlags, RpcEnvelope)> {
        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        if reader.read_exact(&mut hdr_buf).await.is_err() {
            return None;
        }
        let hdr = decode_worker_frame_header(&hdr_buf).ok()?;
        let total = FRAME_HEADER_LEN.checked_add(hdr.payload_len as usize)?;
        if total > MAX_FRAME_BYTES {
            return None;
        }
        let mut frame = vec![0u8; total];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        if reader
            .read_exact(&mut frame[FRAME_HEADER_LEN..])
            .await
            .is_err()
        {
            return None;
        }
        let (fhdr, env) = decode_worker_frame(&frame, seq).ok()?;
        Some((fhdr.flags, env))
    }

    let dir = temp_test_dir("sl");
    let worker_sock = dir.join("worker.sock");
    let xdg_data = dir.join("data");
    let xdg_state = dir.join("state");
    let home = dir.join("home");
    std::fs::create_dir_all(&xdg_data).unwrap_or_else(|e| panic!("mkdir data: {e}"));
    std::fs::create_dir_all(&xdg_state).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    std::fs::create_dir_all(&home).unwrap_or_else(|e| panic!("mkdir home: {e}"));

    let model_file = dir.join("tiny.gguf");
    std::fs::write(&model_file, b"GGUF\x03\x00\x00\x00stubweights-phase2b")
        .unwrap_or_else(|e| panic!("write gguf: {e}"));

    let listener = UnixListener::bind(&worker_sock)
        .unwrap_or_else(|e| panic!("bind {}: {e}", worker_sock.display()));

    type LocalStdinSlot = Arc<Mutex<Option<mpsc::Sender<(FrameFlags, RpcEnvelope)>>>>;
    let spawn_count = Arc::new(AtomicUsize::new(0));
    let worker_cancel_count = Arc::new(AtomicUsize::new(0));
    let local_child_slot: Arc<Mutex<Option<std::process::Child>>> = Arc::new(Mutex::new(None));
    let local_stdin_slot: LocalStdinSlot = Arc::new(Mutex::new(None));

    let srx_llm_bin = env!("CARGO_BIN_EXE_srx-llm");
    let local_bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let serve_child = Command::new(srx_llm_bin)
        .args([
            "serve",
            "--worker-sock",
            worker_sock.to_string_lossy().as_ref(),
            "--engine",
            "local-infer",
            "--egress-tier",
            "airgap-local",
        ])
        .env("HOME", &home)
        .env("XDG_DATA_HOME", &xdg_data)
        .env("XDG_STATE_HOME", &xdg_state)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm serve: {e}"));
    let mut serve_guard = ChildGuard(Some(serve_child));

    let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for srx-llm serve connect"))
        .unwrap_or_else(|e| panic!("accept: {e}"));
    let (mut rd, mut wr) = stream.into_split();

    let hello: ClientHello = read_hs(&mut rd).await;
    assert_eq!(hello.plane, SocketPlane::Worker);
    write_hs(
        &mut wr,
        &ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [0x22; 32],
            requires_reconnect_mac: false,
            session_caps: 0,
        }),
    )
    .await;
    let _ready: srx_proto::Ready = read_hs(&mut rd).await;

    let (to_serve_tx, mut to_serve_rx) = mpsc::channel::<(FrameFlags, RpcEnvelope)>(128);
    let writer_task = tokio::spawn(async move {
        let mut send_seq = 0u64;
        while let Some((flags, env)) = to_serve_rx.recv().await {
            let Ok(frame) = encode_worker_frame(flags, send_seq, &env) else {
                break;
            };
            if wr.write_all(&frame).await.is_err() || wr.flush().await.is_err() {
                break;
            }
            send_seq = send_seq.saturating_add(1);
        }
    });

    let (from_serve_tx, mut from_serve_rx) = mpsc::channel::<(FrameFlags, RpcEnvelope)>(128);
    let to_serve_bridge = to_serve_tx.clone();
    let spawn_count_bg = Arc::clone(&spawn_count);
    let cancel_count_bg = Arc::clone(&worker_cancel_count);
    let local_child_bg = Arc::clone(&local_child_slot);
    let local_stdin_bg = Arc::clone(&local_stdin_slot);

    let router_task = tokio::spawn(async move {
        let mut recv_seq = StreamSeqTracker::new();
        while let Some((flags, env)) = read_frame(&mut rd, &mut recv_seq).await {
            if flags.contains(FrameFlags::RESPONSE) {
                if from_serve_tx.send((flags, env)).await.is_err() {
                    break;
                }
                continue;
            }
            match env.kind {
                CMD_LLM_REGISTER => {
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_LLM_REGISTER,
                                body_bytes: br#"{"ok":true}"#.to_vec(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
                CMD_LEASE_REQUEST => {
                    let now_ns = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
                        .unwrap_or(0);
                    let grant = ResourceGrantDto {
                        grant_id: [0x11; 16],
                        holder_id: WORKER_ID_LLM_LOCAL_BYTES,
                        effective_priority: 2,
                        cpu_rss_bytes: 0,
                        gpu_vram_bytes: 64 * 1024 * 1024,
                        codec_slots: 0,
                        parent_grant_id: None,
                        expires_ns: now_ns.saturating_add(300_000_000_000),
                        soft_unload_sent_ns: None,
                        granted_ns: now_ns,
                        pid: None,
                        state: LeaseState::Active,
                    };
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_LEASE_REQUEST,
                                body_bytes: serde_json::to_vec(&Some(grant)).unwrap_or_default(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
                CMD_LEASE_RELEASE => {
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_LEASE_RELEASE,
                                body_bytes: br#"{"released":true}"#.to_vec(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
                CMD_SUP_SPAWN_LOCAL => {
                    spawn_count_bg.fetch_add(1, Ordering::AcqRel);
                    let mut child = Command::new(local_bin)
                        .stdin(Stdio::piped())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::inherit())
                        .spawn()
                        .unwrap_or_else(|e| panic!("spawn srx-llm-local: {e}"));
                    let mut child_in = child
                        .stdin
                        .take()
                        .unwrap_or_else(|| panic!("missing local stdin"));
                    let mut child_out = child
                        .stdout
                        .take()
                        .unwrap_or_else(|| panic!("missing local stdout"));
                    *local_child_bg.lock().await = Some(child);

                    let (in_tx, mut in_rx) = mpsc::channel::<(FrameFlags, RpcEnvelope)>(64);
                    *local_stdin_bg.lock().await = Some(in_tx);
                    tokio::spawn(async move {
                        let mut seq = 0u64;
                        while let Some((f, e)) = in_rx.recv().await {
                            let Ok(bytes) = srx_proto::encode_worker_frame(f, seq, &e) else {
                                break;
                            };
                            if child_in.write_all(&bytes).is_err() || child_in.flush().is_err() {
                                break;
                            }
                            seq = seq.saturating_add(1);
                        }
                    });

                    let serve_back = to_serve_bridge.clone();
                    std::thread::spawn(move || {
                        let mut lseq = StreamSeqTracker::new();
                        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
                        loop {
                            if child_out.read_exact(&mut hdr_buf).is_err() {
                                break;
                            }
                            let Ok(hdr) = decode_worker_frame_header(&hdr_buf) else {
                                break;
                            };
                            let Some(total) =
                                FRAME_HEADER_LEN.checked_add(hdr.payload_len as usize)
                            else {
                                break;
                            };
                            if total > MAX_FRAME_BYTES {
                                break;
                            }
                            let mut buf = vec![0u8; total];
                            buf[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
                            if child_out.read_exact(&mut buf[FRAME_HEADER_LEN..]).is_err() {
                                break;
                            }
                            let Ok((fhdr, env)) = decode_worker_frame(&buf, &mut lseq) else {
                                break;
                            };
                            if serve_back.blocking_send((fhdr.flags, env)).is_err() {
                                break;
                            }
                        }
                    });

                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_SUP_SPAWN_LOCAL,
                                body_bytes: br#"{"ok":true}"#.to_vec(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
                CMD_SUP_STOP_WORKER => {
                    *local_stdin_bg.lock().await = None;
                    if let Some(mut c) = local_child_bg.lock().await.take() {
                        let _ = c.kill();
                        let _ = c.wait();
                    }
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_SUP_STOP_WORKER,
                                body_bytes: br#"{"stopped":true}"#.to_vec(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
                CMD_WORKER_LOAD
                | CMD_WORKER_INFER
                | CMD_WORKER_CANCEL
                | CMD_WORKER_LEASE_REVOKE => {
                    if env.kind == CMD_WORKER_CANCEL {
                        cancel_count_bg.fetch_add(1, Ordering::AcqRel);
                    }
                    let tx_opt = local_stdin_bg.lock().await.clone();
                    if let Some(tx) = tx_opt {
                        let _ = tx.send((flags, env)).await;
                    }
                }
                CMD_WORKER_HEADROOM => {}
                _ => {
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: br#"{"ok":true}"#.to_vec(),
                                ext_bytes: env.ext_bytes,
                            },
                        ))
                        .await;
                }
            }
        }
    });

    // 1. Import the GGUF stub into WeightCasStore.
    let import_req = ModelImportRequest {
        source_path: model_file.to_string_lossy().into_owned(),
        move_from_staging: None,
    };
    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_MODEL_IMPORT,
                body_bytes: serde_json::to_vec(&import_req).unwrap_or_default(),
                ext_bytes: srx_llm::encode_req_id(10),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send import: {e}"));
    let (imp_flags, imp_env) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
        .await
        .unwrap_or_else(|_| panic!("import timeout"))
        .unwrap_or_else(|| panic!("import channel closed"));
    assert!(
        !imp_flags.contains(FrameFlags::ERROR),
        "import error: {}",
        String::from_utf8_lossy(&imp_env.body_bytes)
    );
    let imp_resp: ModelImportResponse =
        serde_json::from_slice(&imp_env.body_bytes).unwrap_or_else(|e| panic!("imp json: {e}"));
    let sha256 = imp_resp.sha256;

    // 2. First CMD_LLM_INFER streams from resident srx-llm-local.
    let mk_infer = |rid: u64, max_tokens: u32| LlmInferRequest {
        req_id: rid,
        session: [0x55; 16],
        intent: ModelIntent::Quick,
        model_id: sha256.clone(),
        prompt: "hello".to_owned(),
        max_tokens,
        grammar_json: None,
        cache_retention: CacheRetention::Default,
        egress_tier: EgressTier::AirgapLocal,
        upstream_host: None,
        upstream_scheme: None,
        declassification_receipt_b64: None,
        prefix_hash: None,
    };
    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_INFER,
                body_bytes: serde_json::to_vec(&mk_infer(1, 4)).unwrap_or_default(),
                ext_bytes: srx_llm::encode_req_id(1),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send infer 1: {e}"));
    let mut text1 = String::new();
    loop {
        let (fl, ev) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
            .await
            .unwrap_or_else(|_| panic!("infer 1 timeout"))
            .unwrap_or_else(|| panic!("infer 1 channel closed"));
        assert!(
            !fl.contains(FrameFlags::ERROR),
            "infer 1 error: {}",
            String::from_utf8_lossy(&ev.body_bytes)
        );
        let msg: LlmInferChunk =
            serde_json::from_slice(&ev.body_bytes).unwrap_or_else(|e| panic!("chunk1 json: {e}"));
        assert_eq!(msg.req_id, 1);
        text1.push_str(&msg.chunk.text_delta);
        if msg.chunk.done {
            break;
        }
    }
    assert!(text1.contains("local("), "infer 1 text: {text1}");
    assert!(
        text1.contains("<<<SRX_TOOL_JSON>>>{\"ok\":true}"),
        "infer 1 missing envelope: {text1}"
    );
    assert_eq!(spawn_count.load(Ordering::Acquire), 1);

    // 3. CMD_LLM_STATUS reports resident srx-llm-local.
    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_STATUS,
                body_bytes: br#"{}"#.to_vec(),
                ext_bytes: srx_llm::encode_req_id(20),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send status: {e}"));
    let (st_flags, st_env) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
        .await
        .unwrap_or_else(|_| panic!("status timeout"))
        .unwrap_or_else(|| panic!("status channel closed"));
    assert!(!st_flags.contains(FrameFlags::ERROR));
    let st: LlmStatusResponse =
        serde_json::from_slice(&st_env.body_bytes).unwrap_or_else(|e| panic!("status json: {e}"));
    assert_eq!(st.mode, "local_infer");
    assert!(st.local_infer);
    assert_eq!(st.active_engine.as_deref(), Some("srx-llm-local"));
    assert_eq!(st.resident_model_sha256.as_deref(), Some(sha256.as_str()));
    assert_eq!(st.active_grants, 1);

    // 4. Second CMD_LLM_INFER reuses resident srx-llm-local without respawning.
    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_INFER,
                body_bytes: serde_json::to_vec(&mk_infer(2, 4)).unwrap_or_default(),
                ext_bytes: srx_llm::encode_req_id(2),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send infer 2: {e}"));
    loop {
        let (fl, ev) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
            .await
            .unwrap_or_else(|_| panic!("infer 2 timeout"))
            .unwrap_or_else(|| panic!("infer 2 channel closed"));
        assert!(!fl.contains(FrameFlags::ERROR));
        let msg: LlmInferChunk =
            serde_json::from_slice(&ev.body_bytes).unwrap_or_else(|e| panic!("chunk2 json: {e}"));
        assert_eq!(msg.req_id, 2);
        if msg.chunk.done {
            break;
        }
    }
    assert_eq!(
        spawn_count.load(Ordering::Acquire),
        1,
        "expected resident srx-llm-local reuse without respawn"
    );

    // 5. Third CMD_LLM_INFER: wait for first chunk, then send CMD_LLM_CANCEL and verify forwarding.
    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_INFER,
                body_bytes: serde_json::to_vec(&mk_infer(3, 32)).unwrap_or_default(),
                ext_bytes: srx_llm::encode_req_id(3),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send infer 3: {e}"));
    let (first_fl, first_ev) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
        .await
        .unwrap_or_else(|_| panic!("infer 3 first chunk timeout"))
        .unwrap_or_else(|| panic!("infer 3 first chunk channel closed"));
    assert!(
        !first_fl.contains(FrameFlags::ERROR),
        "infer 3 first chunk error: {}",
        String::from_utf8_lossy(&first_ev.body_bytes)
    );
    let first_msg: LlmInferChunk =
        serde_json::from_slice(&first_ev.body_bytes).unwrap_or_else(|e| panic!("first chunk: {e}"));
    assert_eq!(first_msg.req_id, 3);
    assert!(!first_msg.chunk.done, "expected non-terminal first chunk");

    to_serve_tx
        .send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: CMD_LLM_CANCEL,
                body_bytes: br#"{"req_id":3}"#.to_vec(),
                ext_bytes: srx_llm::encode_req_id(30),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send cancel 3: {e}"));

    let mut saw_cancel_ack = false;
    let mut saw_stream_cancelled = false;
    while !(saw_cancel_ack && saw_stream_cancelled) {
        let (fl, ev) = tokio::time::timeout(Duration::from_secs(5), from_serve_rx.recv())
            .await
            .unwrap_or_else(|_| panic!("cancel flow timeout"))
            .unwrap_or_else(|| panic!("cancel flow channel closed"));
        if ev.kind == CMD_LLM_CANCEL {
            assert!(!fl.contains(FrameFlags::ERROR));
            let val: serde_json::Value = serde_json::from_slice(&ev.body_bytes).unwrap_or_default();
            assert_eq!(val["cancelled"], true, "expected cancelled=true, got {val}");
            saw_cancel_ack = true;
        } else if ev.kind == CMD_LLM_INFER && fl.contains(FrameFlags::ERROR) {
            let err: ErrorPayload =
                serde_json::from_slice(&ev.body_bytes).unwrap_or_else(|e| panic!("err json: {e}"));
            assert_eq!(err.code, "stream_cancelled");
            saw_stream_cancelled = true;
        }
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        worker_cancel_count.load(Ordering::Acquire) >= 1,
        "expected CMD_WORKER_CANCEL forwarded to srx-llm-local"
    );
    assert!(
        local_child_slot.lock().await.as_mut().is_some_and(|c| c
            .try_wait()
            .ok()
            .flatten()
            .is_none()),
        "srx-llm-local should remain alive after stream cancel"
    );

    // Clean teardown.
    *local_stdin_slot.lock().await = None;
    if let Some(mut c) = local_child_slot.lock().await.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    drop(to_serve_tx);
    router_task.abort();
    writer_task.abort();
    if let Some(mut c) = serve_guard.0.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
fn write_tiny_real_llama_gguf(path: &std::path::Path) {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};

    const VOCAB: usize = 64;
    const HIDDEN: usize = 32;
    const INTER: usize = 64;
    const HEADS: usize = 1;
    const KV_HEADS: usize = 1;
    const ROPE_DIM: usize = HIDDEN / HEADS;

    // Include BOS, EOS, and ASCII chars covering compact JSON booleans/objects plus letters.
    let mut vocab: Vec<String> = vec!["<|bos|>".to_owned(), "<|eos|>".to_owned()];
    for ch in [
        '{', '}', '"', ':', ',', 'o', 'k', 't', 'r', 'u', 'e', 'f', 'a', 'l', 's', 'h', 'i', 'j',
        'n', 'p', 'g', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'K', '-',
        '_', '.', 'b', 'c', 'd', 'm', 'q', 'v', 'w', '[', ']', '(', ')', '/', '=', '+', 'A', 'B',
        'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    ] {
        if vocab.len() < VOCAB {
            vocab.push(ch.to_string());
        }
    }
    while vocab.len() < VOCAB {
        vocab.push(format!("x{}", vocab.len()));
    }
    let vocab_vals: Vec<gguf_file::Value> =
        vocab.into_iter().map(gguf_file::Value::String).collect();
    let token_types: Vec<gguf_file::Value> = (0..VOCAB)
        .map(|i| gguf_file::Value::I32(if i < 2 { 3 } else { 1 }))
        .collect();

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("llama".to_owned()),
        ),
        (
            "llama.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "llama.attention.head_count_kv",
            gguf_file::Value::U32(KV_HEADS as u32),
        ),
        ("llama.block_count", gguf_file::Value::U32(1)),
        (
            "llama.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        (
            "llama.rope.dimension_count",
            gguf_file::Value::U32(ROPE_DIM as u32),
        ),
        (
            "llama.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("llama.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "tokenizer.ggml.model",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        (
            "tokenizer.ggml.pre",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        ("tokenizer.ggml.tokens", gguf_file::Value::Array(vocab_vals)),
        ("tokenizer.ggml.merges", gguf_file::Value::Array(Vec::new())),
        (
            "tokenizer.ggml.token_type",
            gguf_file::Value::Array(token_types),
        ),
        ("tokenizer.ggml.bos_token_id", gguf_file::Value::U32(0)),
        ("tokenizer.ggml.eos_token_id", gguf_file::Value::U32(1)),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let det_tensor = |rows: usize, cols: usize, seed: f32| -> QTensor {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)
            .unwrap_or_else(|e| panic!("tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::Q8_0).unwrap_or_else(|e| panic!("quantize Q8_0: {e}"))
    };
    let norm_tensor = |len: usize| -> QTensor {
        let t = Tensor::ones(len, DType::F32, &Device::Cpu)
            .unwrap_or_else(|e| panic!("norm tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
    };

    let named_tensors: Vec<(&str, QTensor)> = vec![
        ("token_embd.weight", det_tensor(VOCAB, HIDDEN, 0.1)),
        ("output_norm.weight", norm_tensor(HIDDEN)),
        ("output.weight", det_tensor(VOCAB, HIDDEN, 0.2)),
        ("blk.0.attn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.ffn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.attn_q.weight", det_tensor(HIDDEN, HIDDEN, 0.3)),
        ("blk.0.attn_k.weight", det_tensor(HIDDEN, HIDDEN, 0.4)),
        ("blk.0.attn_v.weight", det_tensor(HIDDEN, HIDDEN, 0.5)),
        ("blk.0.attn_output.weight", det_tensor(HIDDEN, HIDDEN, 0.6)),
        ("blk.0.ffn_gate.weight", det_tensor(INTER, HIDDEN, 0.7)),
        ("blk.0.ffn_up.weight", det_tensor(INTER, HIDDEN, 0.8)),
        ("blk.0.ffn_down.weight", det_tensor(HIDDEN, INTER, 0.9)),
    ];
    let tensor_refs: Vec<(&str, &QTensor)> = named_tensors.iter().map(|(k, v)| (*k, v)).collect();

    let mut file =
        std::fs::File::create(path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
    gguf_file::write(&mut file, &metadata_refs, &tensor_refs)
        .unwrap_or_else(|e| panic!("write gguf {}: {e}", path.display()));
}

#[cfg(unix)]
fn tiny_vocab_values(
    vocab_size: usize,
) -> (
    Vec<candle_core::quantized::gguf_file::Value>,
    Vec<candle_core::quantized::gguf_file::Value>,
) {
    use candle_core::quantized::gguf_file;
    let mut vocab: Vec<String> = vec!["<|bos|>".to_owned(), "<|eos|>".to_owned()];
    for ch in [
        '{', '}', '"', ':', ',', 'o', 'k', 't', 'r', 'u', 'e', 'f', 'a', 'l', 's', 'h', 'i', 'j',
        'n', 'p', 'g', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'K', '-',
        '_', '.', 'b', 'c', 'd', 'm', 'q', 'v', 'w', '[', ']', '(', ')', '/', '=', '+', 'A', 'B',
        'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
    ] {
        if vocab.len() < vocab_size {
            vocab.push(ch.to_string());
        }
    }
    while vocab.len() < vocab_size {
        vocab.push(format!("x{}", vocab.len()));
    }
    let vocab_vals = vocab.into_iter().map(gguf_file::Value::String).collect();
    let token_types = (0..vocab_size)
        .map(|i| gguf_file::Value::I32(if i < 2 { 3 } else { 1 }))
        .collect();
    (vocab_vals, token_types)
}

#[cfg(unix)]
fn write_tiny_real_qwen2_gguf(path: &std::path::Path) {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};

    const VOCAB: usize = 64;
    const HIDDEN: usize = 32;
    const INTER: usize = 64;
    const HEADS: usize = 1;
    const KV_HEADS: usize = 1;
    let (vocab_vals, token_types) = tiny_vocab_values(VOCAB);

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen2".to_owned()),
        ),
        (
            "qwen2.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen2.attention.head_count_kv",
            gguf_file::Value::U32(KV_HEADS as u32),
        ),
        ("qwen2.block_count", gguf_file::Value::U32(1)),
        (
            "qwen2.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        ("qwen2.context_length", gguf_file::Value::U32(256)),
        (
            "qwen2.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen2.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "tokenizer.ggml.model",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        (
            "tokenizer.ggml.pre",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        ("tokenizer.ggml.tokens", gguf_file::Value::Array(vocab_vals)),
        ("tokenizer.ggml.merges", gguf_file::Value::Array(Vec::new())),
        (
            "tokenizer.ggml.token_type",
            gguf_file::Value::Array(token_types),
        ),
        ("tokenizer.ggml.bos_token_id", gguf_file::Value::U32(0)),
        ("tokenizer.ggml.eos_token_id", gguf_file::Value::U32(1)),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let det_tensor = |rows: usize, cols: usize, seed: f32| -> QTensor {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)
            .unwrap_or_else(|e| panic!("tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::Q8_0).unwrap_or_else(|e| panic!("quantize Q8_0: {e}"))
    };
    let norm_tensor = |len: usize| -> QTensor {
        let t = Tensor::ones(len, DType::F32, &Device::Cpu)
            .unwrap_or_else(|e| panic!("norm tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
    };
    let bias_tensor = |len: usize| -> QTensor {
        let t = Tensor::zeros(len, DType::F32, &Device::Cpu)
            .unwrap_or_else(|e| panic!("bias tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
    };

    let named_tensors: Vec<(&str, QTensor)> = vec![
        ("token_embd.weight", det_tensor(VOCAB, HIDDEN, 0.1)),
        ("output_norm.weight", norm_tensor(HIDDEN)),
        ("output.weight", det_tensor(VOCAB, HIDDEN, 0.2)),
        ("blk.0.attn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.ffn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.attn_q.weight", det_tensor(HIDDEN, HIDDEN, 0.3)),
        ("blk.0.attn_k.weight", det_tensor(HIDDEN, HIDDEN, 0.4)),
        ("blk.0.attn_v.weight", det_tensor(HIDDEN, HIDDEN, 0.5)),
        ("blk.0.attn_q.bias", bias_tensor(HIDDEN)),
        ("blk.0.attn_k.bias", bias_tensor(HIDDEN)),
        ("blk.0.attn_v.bias", bias_tensor(HIDDEN)),
        ("blk.0.attn_output.weight", det_tensor(HIDDEN, HIDDEN, 0.6)),
        ("blk.0.ffn_gate.weight", det_tensor(INTER, HIDDEN, 0.7)),
        ("blk.0.ffn_up.weight", det_tensor(INTER, HIDDEN, 0.8)),
        ("blk.0.ffn_down.weight", det_tensor(HIDDEN, INTER, 0.9)),
    ];
    let tensor_refs: Vec<(&str, &QTensor)> = named_tensors.iter().map(|(k, v)| (*k, v)).collect();
    let mut file =
        std::fs::File::create(path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
    gguf_file::write(&mut file, &metadata_refs, &tensor_refs)
        .unwrap_or_else(|e| panic!("write qwen2 gguf {}: {e}", path.display()));
}

#[cfg(unix)]
fn write_tiny_real_qwen3_gguf(path: &std::path::Path) {
    use candle_core::quantized::{GgmlDType, QTensor, gguf_file};
    use candle_core::{DType, Device, Tensor};

    const VOCAB: usize = 64;
    const HIDDEN: usize = 32;
    const INTER: usize = 64;
    const HEADS: usize = 1;
    const KV_HEADS: usize = 1;
    const ROPE_DIM: usize = 32;
    let (vocab_vals, token_types) = tiny_vocab_values(VOCAB);

    let metadata: Vec<(&str, gguf_file::Value)> = vec![
        (
            "general.architecture",
            gguf_file::Value::String("qwen3".to_owned()),
        ),
        ("general.dtype", gguf_file::Value::U32(0)),
        (
            "qwen3.attention.head_count",
            gguf_file::Value::U32(HEADS as u32),
        ),
        (
            "qwen3.attention.head_count_kv",
            gguf_file::Value::U32(KV_HEADS as u32),
        ),
        (
            "qwen3.attention.key_length",
            gguf_file::Value::U32(ROPE_DIM as u32),
        ),
        ("qwen3.block_count", gguf_file::Value::U32(1)),
        (
            "qwen3.embedding_length",
            gguf_file::Value::U32(HIDDEN as u32),
        ),
        ("qwen3.context_length", gguf_file::Value::U32(256)),
        (
            "qwen3.attention.layer_norm_rms_epsilon",
            gguf_file::Value::F32(1e-5),
        ),
        ("qwen3.rope.freq_base", gguf_file::Value::F32(10_000.0)),
        (
            "tokenizer.ggml.model",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        (
            "tokenizer.ggml.pre",
            gguf_file::Value::String("gpt2".to_owned()),
        ),
        ("tokenizer.ggml.tokens", gguf_file::Value::Array(vocab_vals)),
        ("tokenizer.ggml.merges", gguf_file::Value::Array(Vec::new())),
        (
            "tokenizer.ggml.token_type",
            gguf_file::Value::Array(token_types),
        ),
        ("tokenizer.ggml.bos_token_id", gguf_file::Value::U32(0)),
        ("tokenizer.ggml.eos_token_id", gguf_file::Value::U32(1)),
    ];
    let metadata_refs: Vec<(&str, &gguf_file::Value)> =
        metadata.iter().map(|(k, v)| (*k, v)).collect();

    let det_tensor = |rows: usize, cols: usize, seed: f32| -> QTensor {
        let len = rows * cols;
        let data: Vec<f32> = (0..len)
            .map(|i| (((i as f32) * 0.17 + seed).sin()) * 0.05)
            .collect();
        let t = Tensor::from_vec(data, (rows, cols), &Device::Cpu)
            .unwrap_or_else(|e| panic!("tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::Q8_0).unwrap_or_else(|e| panic!("quantize Q8_0: {e}"))
    };
    let norm_tensor = |len: usize| -> QTensor {
        let t = Tensor::ones(len, DType::F32, &Device::Cpu)
            .unwrap_or_else(|e| panic!("norm tensor: {e}"));
        QTensor::quantize(&t, GgmlDType::F32).unwrap_or_else(|e| panic!("quantize F32: {e}"))
    };

    let named_tensors: Vec<(&str, QTensor)> = vec![
        ("token_embd.weight", det_tensor(VOCAB, HIDDEN, 0.1)),
        ("output_norm.weight", norm_tensor(HIDDEN)),
        ("output.weight", det_tensor(VOCAB, HIDDEN, 0.2)),
        ("blk.0.attn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.ffn_norm.weight", norm_tensor(HIDDEN)),
        ("blk.0.attn_q.weight", det_tensor(HIDDEN, HIDDEN, 0.3)),
        ("blk.0.attn_k.weight", det_tensor(HIDDEN, HIDDEN, 0.4)),
        ("blk.0.attn_v.weight", det_tensor(HIDDEN, HIDDEN, 0.5)),
        ("blk.0.attn_q_norm.weight", norm_tensor(ROPE_DIM)),
        ("blk.0.attn_k_norm.weight", norm_tensor(ROPE_DIM)),
        ("blk.0.attn_output.weight", det_tensor(HIDDEN, HIDDEN, 0.6)),
        ("blk.0.ffn_gate.weight", det_tensor(INTER, HIDDEN, 0.7)),
        ("blk.0.ffn_up.weight", det_tensor(INTER, HIDDEN, 0.8)),
        ("blk.0.ffn_down.weight", det_tensor(HIDDEN, INTER, 0.9)),
    ];
    let tensor_refs: Vec<(&str, &QTensor)> = named_tensors.iter().map(|(k, v)| (*k, v)).collect();
    let mut file =
        std::fs::File::create(path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
    gguf_file::write(&mut file, &metadata_refs, &tensor_refs)
        .unwrap_or_else(|e| panic!("write qwen3 gguf {}: {e}", path.display()));
}

#[cfg(unix)]
#[tokio::test]
async fn e2e_candle_qwen2_and_qwen3_gguf_and_fit_header() {
    let dir = temp_test_dir("qwen");
    let qwen2_path = dir.join("tiny-qwen2-q8.gguf");
    let qwen3_path = dir.join("tiny-qwen3-q8.gguf");
    write_tiny_real_qwen2_gguf(&qwen2_path);
    write_tiny_real_qwen3_gguf(&qwen3_path);

    let load_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(90)
    } else {
        Duration::from_secs(30)
    };
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false}"#;
    let (mut child, client) = spawn_local_worker();

    // Qwen2 check.
    let h2 = srx_llm::fit::parse_gguf_header(&qwen2_path)
        .unwrap_or_else(|e| panic!("parse qwen2 header: {e}"));
    assert_eq!(h2.architecture, "qwen2");
    assert!(
        tokio::time::timeout(
            load_timeout,
            client.load(qwen2_path.to_string_lossy().into_owned())
        )
        .await
        .unwrap_or_else(|_| panic!("load qwen2 timed out"))
        .unwrap_or_else(|e| panic!("load qwen2: {e}"))
    );
    let (_rid2, mut rx2) = client
        .infer_stream(WorkerInferReq {
            req_id: 21,
            model_label: "tiny-qwen2-q8".to_owned(),
            prompt: "json".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::JsonSchema(schema.to_owned()),
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer qwen2: {e}"));
    let mut out2 = String::new();
    while let Some(item) = tokio::time::timeout(Duration::from_secs(10), rx2.recv())
        .await
        .unwrap_or_else(|_| panic!("qwen2 timeout"))
    {
        let ch = item.unwrap_or_else(|e| panic!("qwen2 chunk err: {e}"));
        out2.push_str(&ch.text_delta);
        if ch.done {
            break;
        }
    }
    let v2: serde_json::Value =
        serde_json::from_str(&out2).unwrap_or_else(|e| panic!("bad qwen2 JSON ({out2:?}): {e}"));
    assert!(v2.is_object() && v2["ok"].is_boolean(), "got {v2}");

    // Qwen3 check.
    let h3 = srx_llm::fit::parse_gguf_header(&qwen3_path)
        .unwrap_or_else(|e| panic!("parse qwen3 header: {e}"));
    assert_eq!(h3.architecture, "qwen3");
    assert_eq!(h3.key_length, Some(32));
    assert!(
        tokio::time::timeout(
            load_timeout,
            client.load(qwen3_path.to_string_lossy().into_owned())
        )
        .await
        .unwrap_or_else(|_| panic!("load qwen3 timed out"))
        .unwrap_or_else(|e| panic!("load qwen3: {e}"))
    );
    let (_rid3, mut rx3) = client
        .infer_stream(WorkerInferReq {
            req_id: 22,
            model_label: "tiny-qwen3-q8".to_owned(),
            prompt: "json".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::JsonSchema(schema.to_owned()),
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer qwen3: {e}"));
    let mut out3 = String::new();
    while let Some(item) = tokio::time::timeout(Duration::from_secs(10), rx3.recv())
        .await
        .unwrap_or_else(|_| panic!("qwen3 timeout"))
    {
        let ch = item.unwrap_or_else(|e| panic!("qwen3 chunk err: {e}"));
        out3.push_str(&ch.text_delta);
        if ch.done {
            break;
        }
    }
    let v3: serde_json::Value =
        serde_json::from_str(&out3).unwrap_or_else(|e| panic!("bad qwen3 JSON ({out3:?}): {e}"));
    assert!(v3.is_object() && v3["ok"].is_boolean(), "got {v3}");

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn e2e_candle_real_gguf_quantized_infer_and_llguidance_mask() {
    let dir = temp_test_dir("gguf");
    let gguf_path = dir.join("tiny-llama-q8.gguf");
    write_tiny_real_llama_gguf(&gguf_path);
    assert!(
        std::fs::metadata(&gguf_path)
            .map(|m| m.len() >= 64)
            .unwrap_or(false)
    );

    let load_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(90)
    } else {
        Duration::from_secs(30)
    };
    let (mut child, client) = spawn_local_worker();
    assert!(
        tokio::time::timeout(
            load_timeout,
            client.load(gguf_path.to_string_lossy().into_owned())
        )
        .await
        .unwrap_or_else(|_| panic!("load real gguf timed out after {load_timeout:?}"))
        .unwrap_or_else(|e| panic!("load real gguf: {e}"))
    );
    assert!(
        client.last_headroom().is_some_and(|h| h.1 >= 1),
        "expected headroom report >= 1 MiB for real GGUF"
    );
    let expected_dev = if cfg!(feature = "local-infer-metal") {
        "metal"
    } else {
        "cpu"
    };
    assert_eq!(client.last_device().as_deref(), Some(expected_dev));
    let (kv_backend, kv_quant, kv_bytes) = client.last_kv_telemetry();
    assert_eq!(kv_backend.as_deref(), Some("native"));
    assert!(
        matches!(kv_quant.as_deref(), Some("F16" | "F32")),
        "unexpected kv_quant: {kv_quant:?}"
    );
    assert!(
        kv_bytes.is_some(),
        "expected kv_cache_bytes reported on real GGUF load"
    );

    let hdr = srx_llm::fit::parse_gguf_header(&gguf_path)
        .unwrap_or_else(|e| panic!("parse_gguf_header: {e}"));
    assert_eq!(hdr.architecture, "llama");
    assert_eq!(hdr.block_count, Some(1));
    assert_eq!(hdr.embedding_length, Some(32));
    assert_eq!(hdr.head_count, Some(1));
    assert_eq!(hdr.head_count_kv, Some(1));

    // Subtest A: unconstrained real quantized GGUF forward pass.
    let (_rid_a, mut rx_a) = client
        .infer_stream(WorkerInferReq {
            req_id: 1,
            model_label: "tiny-llama-q8".to_owned(),
            prompt: "hi".to_owned(),
            max_tokens: 4,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer A: {e}"));
    let mut chunks_a = 0usize;
    let mut usage_a = None;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(10), rx_a.recv())
        .await
        .unwrap_or_else(|_| panic!("infer A timeout"))
    {
        let ch = item.unwrap_or_else(|e| panic!("infer A chunk err: {e}"));
        chunks_a += 1;
        if ch.done {
            usage_a = ch.usage;
            break;
        }
    }
    assert!(chunks_a >= 1);
    let u = usage_a.unwrap_or_else(|| panic!("expected terminal usage"));
    assert!(u.input_tokens > 0);
    assert!(u.output_tokens > 0);

    // Subtest B: real llguidance JSON-Schema token masking over live Candle logits.
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false}"#;
    let (_rid_b, mut rx_b) = client
        .infer_stream(WorkerInferReq {
            req_id: 2,
            model_label: "tiny-llama-q8".to_owned(),
            prompt: "json".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::JsonSchema(schema.to_owned()),
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer B: {e}"));
    let mut json_out = String::new();
    let mut saw_done_b = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(10), rx_b.recv())
        .await
        .unwrap_or_else(|_| panic!("infer B timeout"))
    {
        let ch = item.unwrap_or_else(|e| panic!("infer B chunk err: {e}"));
        json_out.push_str(&ch.text_delta);
        if ch.done {
            saw_done_b = true;
            break;
        }
    }
    assert!(saw_done_b, "expected terminal chunk for constrained decode");
    let parsed: serde_json::Value = serde_json::from_str(&json_out)
        .unwrap_or_else(|e| panic!("llguidance output was not valid JSON ({json_out:?}): {e}"));
    assert!(parsed.is_object(), "expected JSON object, got {parsed}");
    assert!(
        parsed["ok"].is_boolean(),
        "expected boolean field 'ok', got {parsed}"
    );

    // Subtest B2: advisory LeaseRevoke (grace_ms == 0) clears idle KV cache while keeping weights loaded.
    let adv_ack = client
        .lease_revoke(LeaseRevoke {
            grant_id: [0u8; 16],
            grace_ms: 0,
        })
        .await
        .unwrap_or_else(|e| panic!("advisory lease_revoke: {e}"));
    assert!(adv_ack.released, "expected advisory lease_revoke released");
    let (_rid_b2, mut rx_b2) = client
        .infer_stream(WorkerInferReq {
            req_id: 3,
            model_label: "tiny-llama-q8".to_owned(),
            prompt: "json".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::JsonSchema(schema.to_owned()),
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer B2 after advisory revoke: {e}"));
    let mut json_out_b2 = String::new();
    let mut saw_done_b2 = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(10), rx_b2.recv())
        .await
        .unwrap_or_else(|_| panic!("infer B2 timeout"))
    {
        let ch = item.unwrap_or_else(|e| panic!("infer B2 chunk err: {e}"));
        json_out_b2.push_str(&ch.text_delta);
        if ch.done {
            saw_done_b2 = true;
            break;
        }
    }
    assert!(saw_done_b2, "expected terminal chunk after advisory revoke");
    let parsed_b2: serde_json::Value = serde_json::from_str(&json_out_b2)
        .unwrap_or_else(|e| panic!("bad JSON after advisory revoke ({json_out_b2:?}): {e}"));
    assert!(parsed_b2.is_object() && parsed_b2["ok"].is_boolean());

    // Subtest C: corrupt real-sized GGUF fails closed.
    let corrupt_path = dir.join("corrupt.gguf");
    let mut bad = b"GGUF\x03\x00\x00\x00".to_vec();
    bad.resize(128, 0xFF);
    std::fs::write(&corrupt_path, &bad).unwrap_or_else(|e| panic!("write corrupt gguf: {e}"));
    assert!(
        client
            .load(corrupt_path.to_string_lossy().into_owned())
            .await
            .is_err(),
        "expected corrupt >= 64 byte GGUF to fail closed"
    );

    // Subtest D: LeaseRevoke unloads weights cleanly and reports used_mib == 0.
    let ack = client
        .lease_revoke(LeaseRevoke {
            grant_id: [9u8; 16],
            grace_ms: 2_000,
        })
        .await
        .unwrap_or_else(|e| panic!("lease_revoke: {e}"));
    assert!(ack.released);
    assert_eq!(client.last_headroom().map(|h| h.1), Some(0));
    assert_eq!(client.last_device(), None);

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
fn find_real_srxd() -> Option<std::path::PathBuf> {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for rel in ["../../target/debug/srxd", "../../target/release/srxd"] {
        let candidate = manifest.join(rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join("srxd");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(unix)]
#[tokio::test]
async fn e2e_fullstack_real_srxd_serve_local_gguf_status_and_rollback() {
    use srx_proto::rpc_kind::{
        CMD_LLM_INFER, CMD_LLM_MODEL_IMPORT, CMD_LLM_ROLLBACK, CMD_LLM_STATUS,
    };
    use srx_proto::{
        CMD_SHUTDOWN, CacheRetention, ClientHello, EgressTier, FRAME_HEADER_LEN, FrameFlags,
        HandshakeAuth, LlmEngineMode, LlmInferChunk, LlmInferRequest, LlmStatusResponse,
        LocalRpcClient, MAX_FRAME_BYTES, MAX_HANDSHAKE_FRAME_BYTES, ModelImportRequest,
        ModelImportResponse, ProtoVersion, Ready, RollbackRequest, RpcEnvelope,
        ServerHandshakeReply, SocketPlane, decode_handshake_msg, decode_worker_frame,
        decode_worker_frame_header, encode_handshake_msg, encode_worker_frame,
    };
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixStream;

    struct UdsConn {
        rd: tokio::net::unix::OwnedReadHalf,
        wr: tokio::net::unix::OwnedWriteHalf,
        send_seq: u64,
        recv_seq: StreamSeqTracker,
    }

    impl UdsConn {
        async fn connect(sock: &std::path::Path, plane: SocketPlane) -> Self {
            let stream = UnixStream::connect(sock)
                .await
                .unwrap_or_else(|e| panic!("connect {}: {e}", sock.display()));
            let (mut rd, mut wr) = stream.into_split();

            let hello = ClientHello {
                min_ver: ProtoVersion::CURRENT,
                max_ver: ProtoVersion::CURRENT,
                plane,
                client_nonce: [0x44; 32],
                client_caps: 0,
                auth: HandshakeAuth::OsPeerCredOnly,
            };
            let hbytes = encode_handshake_msg(&hello).unwrap_or_else(|e| panic!("enc hello: {e}"));
            wr.write_all(&hbytes)
                .await
                .unwrap_or_else(|e| panic!("wr hello: {e}"));
            wr.flush().await.unwrap_or_else(|e| panic!("fl hello: {e}"));

            let mut len_buf = [0u8; 4];
            rd.read_exact(&mut len_buf)
                .await
                .unwrap_or_else(|e| panic!("rd sh len: {e}"));
            let body_len = u32::from_le_bytes(len_buf) as usize;
            assert!(body_len <= MAX_HANDSHAKE_FRAME_BYTES);
            let mut buf = vec![0u8; 4 + body_len];
            buf[..4].copy_from_slice(&len_buf);
            rd.read_exact(&mut buf[4..])
                .await
                .unwrap_or_else(|e| panic!("rd sh body: {e}"));
            let reply: ServerHandshakeReply =
                decode_handshake_msg(&buf).unwrap_or_else(|e| panic!("dec sh: {e}"));
            let negotiated = match reply {
                ServerHandshakeReply::Ok(sh) => sh.negotiated,
                ServerHandshakeReply::Reject(rej) => {
                    panic!("handshake rejected ({}): {}", rej.code, rej.detail)
                }
            };
            let ready = Ready {
                negotiated,
                reconnect_mac: None,
            };
            let rbytes = encode_handshake_msg(&ready).unwrap_or_else(|e| panic!("enc ready: {e}"));
            wr.write_all(&rbytes)
                .await
                .unwrap_or_else(|e| panic!("wr ready: {e}"));
            wr.flush().await.unwrap_or_else(|e| panic!("fl ready: {e}"));

            Self {
                rd,
                wr,
                send_seq: 0,
                recv_seq: StreamSeqTracker::new(),
            }
        }

        async fn send_req(&mut self, flags: FrameFlags, kind: u16, req_id: u64, body: Vec<u8>) {
            let env = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind,
                body_bytes: body,
                ext_bytes: srx_llm::encode_req_id(req_id),
            };
            let frame = encode_worker_frame(flags, self.send_seq, &env)
                .unwrap_or_else(|e| panic!("enc frame: {e}"));
            self.send_seq = self.send_seq.saturating_add(1);
            self.wr
                .write_all(&frame)
                .await
                .unwrap_or_else(|e| panic!("wr frame: {e}"));
            self.wr
                .flush()
                .await
                .unwrap_or_else(|e| panic!("fl frame: {e}"));
        }

        async fn recv_reply(&mut self) -> (FrameFlags, RpcEnvelope) {
            let timeout_dur = if cfg!(feature = "local-infer-metal") {
                Duration::from_secs(60)
            } else {
                Duration::from_secs(15)
            };
            let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
            tokio::time::timeout(timeout_dur, self.rd.read_exact(&mut hdr_buf))
                .await
                .unwrap_or_else(|_| panic!("timeout reading frame header"))
                .unwrap_or_else(|e| panic!("rd hdr: {e}"));
            let hdr =
                decode_worker_frame_header(&hdr_buf).unwrap_or_else(|e| panic!("dec hdr: {e}"));
            let total = FRAME_HEADER_LEN + hdr.payload_len as usize;
            assert!(total <= MAX_FRAME_BYTES);
            let mut frame = vec![0u8; total];
            frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
            tokio::time::timeout(
                timeout_dur,
                self.rd.read_exact(&mut frame[FRAME_HEADER_LEN..]),
            )
            .await
            .unwrap_or_else(|_| panic!("timeout reading frame body"))
            .unwrap_or_else(|e| panic!("rd body: {e}"));
            let (fhdr, env) = decode_worker_frame(&frame, &mut self.recv_seq)
                .unwrap_or_else(|e| panic!("dec frame: {e}"));
            (fhdr.flags, env)
        }
    }

    let Some(srxd_bin) = find_real_srxd() else {
        eprintln!("skipping full-stack srxd E2E: target/debug/srxd not built");
        return;
    };

    let dir = temp_test_dir("fs");
    let state_dir = dir.join("state");
    let ws_dir = dir.join("ws");
    let cfg_dir = dir.join("cfg");
    let srx_cfg_dir = cfg_dir.join("srx");
    let data_dir = dir.join("data");
    let home_dir = dir.join("home");
    for d in [&state_dir, &ws_dir, &srx_cfg_dir, &data_dir, &home_dir] {
        std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("mkdir {}: {e}", d.display()));
    }

    let cfg_path = srx_cfg_dir.join("config.toml");
    std::fs::write(&cfg_path, "[llm]\nengine = \"local_infer\"\n")
        .unwrap_or_else(|e| panic!("write config.toml: {e}"));

    let gguf_path = dir.join("tiny-llama-q8.gguf");
    write_tiny_real_llama_gguf(&gguf_path);

    let local_bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let bin_dir = std::path::Path::new(local_bin)
        .parent()
        .unwrap_or_else(|| panic!("missing parent dir for srx-llm-local"));
    let orig_path = std::env::var_os("PATH").unwrap_or_default();
    let new_path = format!("{}:{}", bin_dir.display(), orig_path.to_string_lossy());

    let srxd_child = Command::new(&srxd_bin)
        .args([
            "--state-dir",
            state_dir.to_string_lossy().as_ref(),
            "--workspace",
            ws_dir.to_string_lossy().as_ref(),
        ])
        .env("PATH", new_path)
        .env("HOME", &home_dir)
        .env("XDG_CONFIG_HOME", &cfg_dir)
        .env("XDG_DATA_HOME", &data_dir)
        .env("XDG_STATE_HOME", &state_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srxd {}: {e}", srxd_bin.display()));
    let mut srxd_guard = ChildGuard(Some(srxd_child));

    let admin_sock = state_dir.join("admin.sock");
    let client_sock = state_dir.join("client.sock");
    let worker_sock = state_dir.join("worker.sock");
    for _ in 0..100 {
        if admin_sock.exists() && client_sock.exists() && worker_sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(admin_sock.exists(), "srxd did not bind admin.sock");
    assert!(client_sock.exists(), "srxd did not bind client.sock");
    assert!(worker_sock.exists(), "srxd did not bind worker.sock");

    // Step A: import real Q8_0 GGUF over admin.sock (triggers lazy srx-llm serve --engine local-infer).
    let rpc_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(60)
    } else {
        Duration::from_secs(15)
    };
    let mut admin = LocalRpcClient::connect(&admin_sock, SocketPlane::Admin)
        .unwrap_or_else(|e| panic!("connect admin.sock: {e}"));
    admin
        .set_read_timeout(Some(rpc_timeout))
        .unwrap_or_else(|e| panic!("admin timeout: {e}"));
    let import_body = serde_json::to_vec(&ModelImportRequest {
        source_path: gguf_path.to_string_lossy().into_owned(),
        move_from_staging: None,
    })
    .unwrap_or_default();
    let imp_bytes = admin
        .call_raw(CMD_LLM_MODEL_IMPORT, import_body)
        .unwrap_or_else(|e| panic!("CMD_LLM_MODEL_IMPORT failed: {e}"));
    let imp_resp: ModelImportResponse =
        serde_json::from_slice(&imp_bytes).unwrap_or_else(|e| panic!("imp json: {e}"));
    assert_eq!(imp_resp.sha256.len(), 64);

    // Step B: run real JSON-Schema constrained inference over worker.sock -> srxd -> srx-llm serve -> srx-llm-local.
    let mut worker = UdsConn::connect(&worker_sock, SocketPlane::Worker).await;
    let schema = r#"{"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false}"#;
    let infer_req = LlmInferRequest {
        req_id: 77,
        session: [0x66; 16],
        intent: ModelIntent::Quick,
        model_id: imp_resp.sha256.clone(),
        prompt: "json".to_owned(),
        max_tokens: 32,
        grammar_json: Some(schema.to_owned()),
        cache_retention: CacheRetention::Default,
        egress_tier: EgressTier::AirgapLocal,
        upstream_host: None,
        upstream_scheme: None,
        declassification_receipt_b64: None,
        prefix_hash: None,
    };
    worker
        .send_req(
            FrameFlags::WORKER_LARGE_INLINE,
            CMD_LLM_INFER,
            77,
            serde_json::to_vec(&infer_req).unwrap_or_default(),
        )
        .await;
    let mut json_out = String::new();
    loop {
        let (fl, ev) = worker.recv_reply().await;
        assert!(
            !fl.contains(FrameFlags::ERROR),
            "full-stack CMD_LLM_INFER error: {}",
            String::from_utf8_lossy(&ev.body_bytes)
        );
        let msg: LlmInferChunk =
            serde_json::from_slice(&ev.body_bytes).unwrap_or_else(|e| panic!("chunk json: {e}"));
        assert_eq!(
            msg.req_id, 77,
            "srxd must rewrite relayed req_id back to 77"
        );
        json_out.push_str(&msg.chunk.text_delta);
        if msg.chunk.done {
            break;
        }
    }
    let parsed: serde_json::Value = serde_json::from_str(&json_out)
        .unwrap_or_else(|e| panic!("invalid JSON from full-stack infer ({json_out:?}): {e}"));
    assert!(parsed.is_object());
    assert!(parsed["ok"].is_boolean());

    // Step C: query CMD_LLM_STATUS on client.sock -> must report live resident srx-llm-local.
    let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
        .unwrap_or_else(|e| panic!("connect client.sock: {e}"));
    client
        .set_read_timeout(Some(rpc_timeout))
        .unwrap_or_else(|e| panic!("client timeout: {e}"));
    let st_bytes = client
        .call_raw(CMD_LLM_STATUS, br#"{}"#.to_vec())
        .unwrap_or_else(|e| panic!("CMD_LLM_STATUS failed: {e}"));
    let st: LlmStatusResponse =
        serde_json::from_slice(&st_bytes).unwrap_or_else(|e| panic!("status json: {e}"));
    assert_eq!(st.mode, "local_infer");
    assert!(st.local_infer);
    assert_eq!(st.active_engine.as_deref(), Some("srx-llm-local"));
    assert_eq!(
        st.resident_model_sha256.as_deref(),
        Some(imp_resp.sha256.as_str())
    );
    assert!(st.active_grants >= 1);
    eprintln!(
        "fullstack status active_engine={:?} active_device={:?}",
        st.active_engine, st.active_device
    );
    let expected_fs_dev = if cfg!(all(target_os = "macos", feature = "local-infer-metal")) {
        "metal"
    } else {
        "cpu"
    };
    assert_eq!(
        st.active_device.as_deref(),
        Some(expected_fs_dev),
        "expected active_device={expected_fs_dev} in CMD_LLM_STATUS"
    );

    // Step D: execute CMD_LLM_ROLLBACK to Interop on admin.sock.
    let rb_body = serde_json::to_vec(&RollbackRequest {
        target: LlmEngineMode::Interop,
    })
    .unwrap_or_default();
    let rb_bytes = admin
        .call_raw(CMD_LLM_ROLLBACK, rb_body)
        .unwrap_or_else(|e| panic!("CMD_LLM_ROLLBACK failed: {e}"));
    let rb_val: serde_json::Value = serde_json::from_slice(&rb_bytes).unwrap_or_default();
    assert_eq!(rb_val["active_engine"], "interop");

    // Step E: verify post-rollback status & persisted config.toml.
    let st2_bytes = client
        .call_raw(CMD_LLM_STATUS, br#"{}"#.to_vec())
        .unwrap_or_else(|e| panic!("CMD_LLM_STATUS post-rollback failed: {e}"));
    let st2: LlmStatusResponse =
        serde_json::from_slice(&st2_bytes).unwrap_or_else(|e| panic!("status2 json: {e}"));
    assert_eq!(st2.mode, "interop");
    assert_eq!(st2.active_engine, None);
    assert_eq!(st2.active_grants, 0);
    assert_eq!(st2.active_device, None);
    let persisted = std::fs::read_to_string(&cfg_path).unwrap_or_default();
    assert!(
        persisted.contains("engine = \"interop\""),
        "expected rollback persisted in config.toml, got:\n{persisted}"
    );

    // Step F: clean shutdown.
    let _ = admin.call_raw(CMD_SHUTDOWN, br#"{}"#.to_vec());
    if let Some(mut c) = srxd_guard.0.take() {
        let _ = c.wait();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn local_worker_rejects_bad_model_paths_symlinks_and_duplicate_stream_ids() {
    use srx_llm::ipc::{WorkerEvent, decode_worker_event};
    use srx_proto::FRAME_HEADER_LEN;

    let dir = temp_test_dir("local-harden");
    let real_gguf = dir.join("real.gguf");
    std::fs::write(&real_gguf, b"GGUF\x03\x00\x00\x00stub")
        .unwrap_or_else(|e| panic!("write real gguf: {e}"));
    let sym_gguf = dir.join("sym.gguf");
    std::os::unix::fs::symlink(&real_gguf, &sym_gguf)
        .unwrap_or_else(|e| panic!("symlink gguf: {e}"));

    // Subtest A: empty, parent traversal, and symlink paths rejected.
    let (mut child_a, client_a) = spawn_local_worker();
    assert!(client_a.load(String::new()).await.is_err());
    assert!(client_a.load("../escape.gguf".to_owned()).await.is_err());
    assert!(
        client_a
            .load(sym_gguf.to_string_lossy().into_owned())
            .await
            .is_err()
    );
    drop(client_a);
    let _ = child_a.kill();
    let _ = child_a.wait();

    // Subtest B: raw duplicate active stream_id rejected while original stream remains cancellable.
    let bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm-local: {e}"));
    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("missing stdin"));
    let mut stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));
    let mut _guard = ChildGuard(Some(child));

    let send_req =
        |stdin: &mut std::process::ChildStdin, req_id: u64, seq: u64, req: &WorkerRequest| {
            let frame = encode_worker_request(req_id, seq, req)
                .unwrap_or_else(|e| panic!("encode worker req: {e}"));
            stdin
                .write_all(&frame)
                .unwrap_or_else(|e| panic!("write worker req: {e}"));
            stdin.flush().unwrap_or_else(|e| panic!("flush: {e}"));
        };
    let read_evt = |stdout: &mut std::process::ChildStdout,
                    seq: &mut StreamSeqTracker|
     -> (u16, Option<u64>, WorkerEvent) {
        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        stdout
            .read_exact(&mut hdr_buf)
            .unwrap_or_else(|e| panic!("read hdr: {e}"));
        let hdr = srx_proto::decode_worker_frame_header(&hdr_buf)
            .unwrap_or_else(|e| panic!("decode hdr: {e}"));
        let total = FRAME_HEADER_LEN + hdr.payload_len as usize;
        let mut frame = vec![0u8; total];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        stdout
            .read_exact(&mut frame[FRAME_HEADER_LEN..])
            .unwrap_or_else(|e| panic!("read body: {e}"));
        decode_worker_event(&frame, seq).unwrap_or_else(|e| panic!("decode evt: {e}"))
    };

    let mut out_seq = 0u64;
    let mut in_seq = StreamSeqTracker::new();
    send_req(
        &mut stdin,
        1,
        out_seq,
        &WorkerRequest::Load {
            model_path: "nonexistent-stub.gguf".to_owned(),
        },
    );
    out_seq += 1;
    let mut loaded = false;
    while !loaded {
        let (_kind, rid, evt) = read_evt(&mut stdout, &mut in_seq);
        if rid == Some(1) && matches!(evt, WorkerEvent::LoadAck { ok: true }) {
            loaded = true;
        }
    }

    let infer_req = WorkerRequest::Infer {
        req: WorkerInferReq {
            req_id: 42,
            model_label: "local".to_owned(),
            prompt: "hi".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        },
    };
    send_req(&mut stdin, 42, out_seq, &infer_req);
    out_seq += 1;
    // Wait for first chunk of stream 42.
    let (_k, rid, evt) = read_evt(&mut stdout, &mut in_seq);
    assert_eq!(rid, Some(42));
    assert!(matches!(evt, WorkerEvent::Chunk { .. }));

    // Send duplicate stream_id 42 while stream 42 is still active.
    send_req(&mut stdin, 42, out_seq, &infer_req);
    out_seq += 1;
    let mut saw_dup_err = false;
    while !saw_dup_err {
        let (_k, r, e) = read_evt(&mut stdout, &mut in_seq);
        if r == Some(42)
            && matches!(
                &e,
                WorkerEvent::Error { code, .. } if code == "invalid_request"
            )
        {
            saw_dup_err = true;
        }
    }
    assert!(
        saw_dup_err,
        "expected invalid_request on duplicate stream_id"
    );

    // Original stream 42 must still cancel cleanly.
    send_req(
        &mut stdin,
        99,
        out_seq,
        &WorkerRequest::Cancel { req_id: 42 },
    );
    let mut saw_cancel_ack = false;
    while !saw_cancel_ack {
        let (_k, r, e) = read_evt(&mut stdout, &mut in_seq);
        if r == Some(99) && matches!(e, WorkerEvent::CancelAck { ok: true }) {
            saw_cancel_ack = true;
        }
    }

    drop(stdin);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn wave1_exact_append_prefix_kv_reuse_and_chunked_prefill() {
    use srx_llm::CancelToken;
    use srx_llm::gguf_engine::LoadedGgufModel;

    let dir = temp_test_dir("kv-reuse");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let gguf_path = dir.join("tiny-llama-q8.gguf");
    write_tiny_real_llama_gguf(&gguf_path);

    let mut model =
        LoadedGgufModel::load(&gguf_path).unwrap_or_else(|e| panic!("load tiny llama: {e}"));

    let mk = |req_id: u64, prompt: String| WorkerInferReq {
        req_id,
        model_label: "local".to_owned(),
        prompt,
        max_tokens: 2,
        grammar: GrammarConstraint::None,
        intent: ModelIntent::EditPredict,
        cache_retention: CacheRetention::Default,
        trace_ctx: None,
    };

    // Turn 1: cold prompt with max_tokens=1 leaves only prompt tokens in the KV cache.
    let mut u1 = None;
    let mut req1 = mk(1, "hello".to_owned());
    req1.max_tokens = 1;
    model
        .generate_stream(&req1, &CancelToken::new(), |ch| {
            if let Some(u) = ch.usage {
                u1 = Some(u);
            }
        })
        .unwrap_or_else(|e| panic!("turn 1: {e}"));
    let usage1 = u1.unwrap_or_else(|| panic!("missing turn 1 usage"));
    assert_eq!(usage1.cached_input_tokens, 0);

    // Turn 2: exact append over single-char vocab reuses 100% of Turn 1 KV prefix.
    let mut u2 = None;
    model
        .generate_stream(&mk(2, "hellohi".to_owned()), &CancelToken::new(), |ch| {
            if let Some(u) = ch.usage {
                u2 = Some(u);
            }
        })
        .unwrap_or_else(|e| panic!("turn 2: {e}"));
    let usage2 = u2.unwrap_or_else(|| panic!("missing turn 2 usage"));
    assert_eq!(
        usage2.cached_input_tokens, usage1.input_tokens,
        "expected full prefix reuse on exact append, got {usage2:?} vs {usage1:?}"
    );
    assert!(usage2.cached_input_tokens < usage2.input_tokens);

    // Turn 3: > 256 tokens exercises chunked prefill (index_pos > 0 with seq_len > 1).
    let long_prompt = "h".repeat(300);
    let mut u3 = None;
    model
        .generate_stream(&mk(3, long_prompt), &CancelToken::new(), |ch| {
            if let Some(u) = ch.usage {
                u3 = Some(u);
            }
        })
        .unwrap_or_else(|e| panic!("turn 3 chunked prefill: {e}"));
    let usage3 = u3.unwrap_or_else(|| panic!("missing turn 3 usage"));
    assert!(usage3.input_tokens > 256, "got {usage3:?}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn worker_infer_req_cache_retention_wire_compat() {
    let legacy_json = r#"{"req_id":7,"model_label":"local","prompt":"hi","max_tokens":16,"grammar":"None","intent":0}"#;
    let decoded: WorkerInferReq = serde_json::from_str(legacy_json)
        .unwrap_or_else(|e| panic!("legacy WorkerInferReq failed: {e}"));
    assert_eq!(decoded.cache_retention, CacheRetention::Default);

    let reencoded =
        serde_json::to_string(&decoded).unwrap_or_else(|e| panic!("serialize default: {e}"));
    assert!(
        !reencoded.contains("cache_retention"),
        "expected default cache_retention omitted, got {reencoded}"
    );

    let mut eph = decoded;
    eph.cache_retention = CacheRetention::None;
    let eph_json = serde_json::to_string(&eph).unwrap_or_else(|e| panic!("serialize none: {e}"));
    assert!(
        eph_json.contains("\"cache_retention\":1"),
        "expected cache_retention:1, got {eph_json}"
    );
    let roundtrip: WorkerInferReq =
        serde_json::from_str(&eph_json).unwrap_or_else(|e| panic!("roundtrip none: {e}"));
    assert_eq!(roundtrip.cache_retention, CacheRetention::None);
}

#[test]
fn headroom_and_status_kv_telemetry_wire_compat() {
    let legacy_hr = r#"{"metal_recommended_mib":12000,"used_mib":2048}"#;
    let hr: srx_proto::HeadroomReport =
        serde_json::from_str(legacy_hr).unwrap_or_else(|e| panic!("legacy headroom: {e}"));
    assert_eq!(hr.kv_backend, None);
    assert_eq!(hr.kv_quant, None);
    assert_eq!(hr.kv_cache_bytes, None);
    let hr_out = serde_json::to_string(&hr).unwrap_or_else(|e| panic!("ser headroom: {e}"));
    assert!(!hr_out.contains("kv_backend"));
    assert!(!hr_out.contains("kv_quant"));
    assert!(!hr_out.contains("kv_cache_bytes"));

    let legacy_st = r#"{"mode":"local_infer","local_infer":true,"active_engine":"srx-llm-local","resident_model_sha256":null,"pressure_level":null,"active_grants":1}"#;
    let st: srx_proto::LlmStatusResponse =
        serde_json::from_str(legacy_st).unwrap_or_else(|e| panic!("legacy status: {e}"));
    assert_eq!(st.kv_backend, None);
    assert_eq!(st.kv_quant, None);
    assert_eq!(st.kv_cache_bytes, None);
    let st_out = serde_json::to_string(&st).unwrap_or_else(|e| panic!("ser status: {e}"));
    assert!(!st_out.contains("kv_backend"));
}

#[cfg(unix)]
#[tokio::test]
async fn pipe_cli_kv_quant_q8_0_overrides_default_and_reports_telemetry() {
    let dir = temp_test_dir("gguf-q8");
    let gguf_path = dir.join("tiny-llama-q8.gguf");
    write_tiny_real_llama_gguf(&gguf_path);

    let load_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(90)
    } else {
        Duration::from_secs(30)
    };
    let (mut child, client) = spawn_local_worker_with_args(&["--kv-quant", "q8_0"]);
    assert!(
        tokio::time::timeout(
            load_timeout,
            client.load(gguf_path.to_string_lossy().into_owned())
        )
        .await
        .unwrap_or_else(|_| panic!("load real gguf (q8_0) timed out after {load_timeout:?}"))
        .unwrap_or_else(|e| panic!("load real gguf (q8_0): {e}"))
    );
    let (kv_backend, kv_quant, kv_bytes) = client.last_kv_telemetry();
    assert_eq!(kv_backend.as_deref(), Some("native"));
    assert_eq!(kv_quant.as_deref(), Some("Q8_0"));
    assert!(
        kv_bytes.is_some(),
        "expected kv_cache_bytes reported on real GGUF q8_0 load"
    );

    let (_req_id, mut rx) = client
        .infer_stream(WorkerInferReq {
            req_id: 42,
            model_label: "local".to_owned(),
            prompt: "hello".to_owned(),
            max_tokens: 4,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer_stream (q8_0): {e}"));

    let mut out = String::new();
    let mut saw_done = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(30), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("q8_0 infer_stream timed out"))
    {
        let chunk = item.unwrap_or_else(|e| panic!("q8_0 chunk error: {e}"));
        out.push_str(&chunk.text_delta);
        if chunk.done {
            saw_done = true;
            break;
        }
    }
    assert!(saw_done, "expected terminal chunk on q8_0 stream");
    assert!(!out.is_empty(), "expected non-empty output on q8_0 stream");
    let (post_backend, post_quant, post_bytes) = client.last_kv_telemetry();
    assert_eq!(post_backend.as_deref(), Some("native"));
    assert_eq!(post_quant.as_deref(), Some("Q8_0"));
    assert!(
        post_bytes.is_some_and(|b| b > 0),
        "expected post-infer kv_cache_bytes > 0 on q8_0, got {post_bytes:?}"
    );

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn pipe_cli_kv_quant_q4_0_overrides_default_and_reports_telemetry() {
    let dir = temp_test_dir("gguf-q4");
    let gguf_path = dir.join("tiny-llama-q4.gguf");
    write_tiny_real_llama_gguf(&gguf_path);

    let load_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(90)
    } else {
        Duration::from_secs(30)
    };
    let (mut child, client) = spawn_local_worker_with_args(&["--kv-quant", "q4_0"]);
    assert!(
        tokio::time::timeout(
            load_timeout,
            client.load(gguf_path.to_string_lossy().into_owned())
        )
        .await
        .unwrap_or_else(|_| panic!("load real gguf (q4_0) timed out after {load_timeout:?}"))
        .unwrap_or_else(|e| panic!("load real gguf (q4_0): {e}"))
    );
    let (kv_backend, kv_quant, kv_bytes) = client.last_kv_telemetry();
    assert_eq!(kv_backend.as_deref(), Some("native"));
    assert_eq!(kv_quant.as_deref(), Some("Q4_0"));
    assert!(
        kv_bytes.is_some(),
        "expected kv_cache_bytes reported on real GGUF q4_0 load"
    );

    let (_req_id, mut rx) = client
        .infer_stream(WorkerInferReq {
            req_id: 43,
            model_label: "local".to_owned(),
            prompt: "hello".to_owned(),
            max_tokens: 4,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer_stream (q4_0): {e}"));

    let mut out = String::new();
    let mut saw_done = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(30), rx.recv())
        .await
        .unwrap_or_else(|_| panic!("q4_0 infer_stream timed out"))
    {
        let chunk = item.unwrap_or_else(|e| panic!("q4_0 chunk error: {e}"));
        out.push_str(&chunk.text_delta);
        if chunk.done {
            saw_done = true;
            break;
        }
    }
    assert!(saw_done, "expected terminal chunk on q4_0 stream");
    assert!(!out.is_empty(), "expected non-empty output on q4_0 stream");
    let (post_backend, post_quant, post_bytes) = client.last_kv_telemetry();
    assert_eq!(post_backend.as_deref(), Some("native"));
    assert_eq!(post_quant.as_deref(), Some("Q4_0"));
    assert!(
        post_bytes.is_some_and(|b| b > 0),
        "expected post-infer kv_cache_bytes > 0 on q4_0, got {post_bytes:?}"
    );

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn local_worker_returns_unsupported_model_arch_without_crashing() {
    let dir = temp_test_dir("unsupported-arch");
    let gguf_path = dir.join("gemma2.gguf");
    let mut buf = Vec::new();
    buf.extend_from_slice(b"GGUF");
    buf.extend_from_slice(&3u32.to_le_bytes()); // version 3
    buf.extend_from_slice(&0u64.to_le_bytes()); // tensor_count = 0
    buf.extend_from_slice(&1u64.to_le_bytes()); // kv_count = 1
    let key = b"general.architecture";
    buf.extend_from_slice(&(key.len() as u64).to_le_bytes());
    buf.extend_from_slice(key);
    buf.extend_from_slice(&8u32.to_le_bytes()); // GGUF_TYPE_STRING
    let arch = b"gemma2";
    buf.extend_from_slice(&(arch.len() as u64).to_le_bytes());
    buf.extend_from_slice(arch);
    if buf.len() < 128 {
        buf.resize(128, 0);
    }
    std::fs::write(&gguf_path, buf).unwrap_or_else(|e| panic!("write minimal gguf: {e}"));

    let (mut child, client) = spawn_local_worker();
    let load_res = tokio::time::timeout(
        Duration::from_secs(15),
        client.load(gguf_path.to_string_lossy().into_owned()),
    )
    .await
    .unwrap_or_else(|_| panic!("unsupported arch load timed out"));
    assert!(
        matches!(load_res, Err(LlmError::UnsupportedModelArch { ref arch }) if arch == "gemma2"),
        "expected UnsupportedModelArch(gemma2), got {load_res:?}"
    );

    // Worker stays alive and serves subsequent requests without crash or quarantine.
    let stub_ok = client
        .load("nonexistent-stub.gguf".to_owned())
        .await
        .unwrap_or_else(|e| panic!("stub load after unsupported arch failed: {e}"));
    assert!(stub_ok);

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn pipe_infer_updates_kv_cache_bytes_q4_lt_q8() {
    let dir = temp_test_dir("gguf-kv-bytes-cmp");
    let gguf_path = dir.join("tiny-llama-cmp.gguf");
    write_tiny_real_llama_gguf(&gguf_path);
    let load_timeout = if cfg!(feature = "local-infer-metal") {
        Duration::from_secs(90)
    } else {
        Duration::from_secs(30)
    };

    let mut observed = Vec::new();
    for (flag_val, expected_label) in [("q8_0", "Q8_0"), ("q4_0", "Q4_0")] {
        let (mut child, client) = spawn_local_worker_with_args(&["--kv-quant", flag_val]);
        assert!(
            tokio::time::timeout(
                load_timeout,
                client.load(gguf_path.to_string_lossy().into_owned())
            )
            .await
            .unwrap_or_else(|_| panic!("load {flag_val} timed out"))
            .unwrap_or_else(|e| panic!("load {flag_val}: {e}"))
        );
        let (_req_id, mut rx) = client
            .infer_stream(WorkerInferReq {
                req_id: 99,
                model_label: "local".to_owned(),
                prompt: "hello".to_owned(),
                max_tokens: 4,
                grammar: GrammarConstraint::None,
                intent: ModelIntent::Quick,
                cache_retention: CacheRetention::Default,
                trace_ctx: None,
            })
            .await
            .unwrap_or_else(|e| panic!("infer_stream {flag_val}: {e}"));
        let mut saw_done = false;
        while let Some(item) = tokio::time::timeout(Duration::from_secs(30), rx.recv())
            .await
            .unwrap_or_else(|_| panic!("{flag_val} infer_stream timed out"))
        {
            if item
                .unwrap_or_else(|e| panic!("{flag_val} chunk: {e}"))
                .done
            {
                saw_done = true;
                break;
            }
        }
        assert!(saw_done, "{flag_val} missing done chunk");
        let (backend, quant, bytes) = client.last_kv_telemetry();
        assert_eq!(backend.as_deref(), Some("native"));
        assert_eq!(quant.as_deref(), Some(expected_label));
        let b = bytes.unwrap_or_else(|| panic!("{flag_val} missing kv_cache_bytes"));
        assert!(b > 0, "{flag_val} expected kv_cache_bytes > 0");
        observed.push(b);
        drop(client);
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        observed[1] < observed[0],
        "expected Q4_0 kv_cache_bytes ({}) < Q8_0 ({})",
        observed[1],
        observed[0]
    );
}

#[cfg(unix)]
#[test]
fn e2e_bench_pipe_reports_peak_kv_cache_mib_and_kv_quant_after_soft_unload() {
    use std::io::{BufRead, BufReader};

    let dir = temp_test_dir("bench-pipe-kv-mib");
    let gguf_path = dir.join("tiny-llama-pipe.gguf");
    write_tiny_real_llama_gguf(&gguf_path);

    let srx_llm_bin = env!("CARGO_BIN_EXE_srx-llm");
    let local_bin = env!("CARGO_BIN_EXE_srx-llm-local");
    let mut child = Command::new(srx_llm_bin)
        .args([
            "bench-pipe",
            "--model",
            gguf_path.to_string_lossy().as_ref(),
            "--worker-bin",
            local_bin,
            "--kv-quant",
            "q4_0",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm bench-pipe: {e}"));

    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("missing stdin"));
    let stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));
    let mut reader = BufReader::new(stdout);
    let mut _guard = ChildGuard(Some(child));

    let ops = [
        serde_json::json!({ "op": "load" }),
        serde_json::json!({
            "op": "infer",
            "id": 1,
            "prompt": "hello",
            "max_tokens": 4,
            "intent": "quick",
            "model_label": "local",
            "grammar_json": null,
            "cancel_after_ms": null,
        }),
        serde_json::json!({ "op": "soft_unload" }),
        serde_json::json!({ "op": "quit" }),
    ];

    let mut replies = Vec::new();
    for op in &ops {
        writeln!(stdin, "{op}").unwrap_or_else(|e| panic!("write op: {e}"));
        stdin.flush().unwrap_or_else(|e| panic!("flush op: {e}"));
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .unwrap_or_else(|e| panic!("read reply: {e}"));
        assert!(n > 0, "unexpected EOF waiting for reply to {op}");
        let val: serde_json::Value =
            serde_json::from_str(line.trim()).unwrap_or_else(|e| panic!("parse reply JSON: {e}"));
        replies.push(val);
    }

    assert_eq!(replies[0]["ok"], true, "load failed: {}", replies[0]);
    assert_eq!(replies[1]["ok"], true, "infer failed: {}", replies[1]);
    assert!(
        replies[1]["kv_cache_bytes"].as_u64().is_some_and(|b| b > 0),
        "expected infer kv_cache_bytes > 0, got {}",
        replies[1]
    );
    assert_eq!(replies[2]["ok"], true, "soft_unload failed: {}", replies[2]);
    assert_eq!(replies[3]["ok"], true, "quit failed: {}", replies[3]);
    assert_eq!(
        replies[3]["kv_quant"].as_str(),
        Some("Q4_0"),
        "expected quit kv_quant Q4_0 across soft_unload, got {}",
        replies[3]
    );
    assert!(
        replies[3]["kv_cache_mib"].as_f64().is_some_and(|v| v > 0.0),
        "expected quit kv_cache_mib > 0.0 across soft_unload, got {}",
        replies[3]
    );

    drop(stdin);
    let status = _guard
        .0
        .take()
        .unwrap_or_else(|| panic!("child missing"))
        .wait()
        .unwrap_or_else(|e| panic!("wait bench-pipe: {e}"));
    assert!(status.success(), "bench-pipe exited {status}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[tokio::test]
async fn e2e_serve_local_crash_breaker_rolls_back_to_interop_and_route_explain_reflects_mode() {
    use srx_proto::rpc_kind::{
        CMD_LEASE_RELEASE, CMD_LEASE_REQUEST, CMD_LLM_INFER, CMD_LLM_MODEL_IMPORT,
        CMD_LLM_REGISTER, CMD_LLM_RESET_QUARANTINE, CMD_LLM_ROLLBACK, CMD_LLM_ROUTE_EXPLAIN,
        CMD_LLM_STATUS, CMD_SUP_SPAWN_LOCAL, CMD_SUP_STOP_WORKER, CMD_WORKER_HEADROOM,
        CMD_WORKER_INFER, CMD_WORKER_LOAD,
    };
    use srx_proto::{
        ClientHello, EgressTier, ErrorPayload, FRAME_HEADER_LEN, FrameFlags, HeadroomReport,
        LeaseState, LlmEngineMode, LlmInferRequest, LlmStatusResponse, MAX_FRAME_BYTES,
        MAX_HANDSHAKE_FRAME_BYTES, ModelImportRequest, ModelImportResponse, ProtoVersion,
        ResetQuarantineRequest, ResourceGrantDto, RollbackRequest, RouteExplainRequest,
        RouteExplainResponse, RpcEnvelope, ServerHandshakeReply, ServerHello, SocketPlane,
        WORKER_ID_LLM_LOCAL_BYTES, decode_handshake_msg, decode_worker_frame,
        decode_worker_frame_header, encode_handshake_msg, encode_worker_frame,
    };
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;
    use tokio::sync::mpsc;

    async fn read_hs<T: serde::de::DeserializeOwned>(
        stream: &mut tokio::net::unix::OwnedReadHalf,
    ) -> T {
        let mut len_buf = [0u8; 4];
        tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut len_buf))
            .await
            .unwrap_or_else(|_| panic!("hs len timeout"))
            .unwrap_or_else(|e| panic!("read hs len: {e}"));
        let body_len = u32::from_le_bytes(len_buf) as usize;
        assert!(body_len <= MAX_HANDSHAKE_FRAME_BYTES);
        let mut buf = vec![0u8; 4 + body_len];
        buf[..4].copy_from_slice(&len_buf);
        tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut buf[4..]))
            .await
            .unwrap_or_else(|_| panic!("hs body timeout"))
            .unwrap_or_else(|e| panic!("read hs body: {e}"));
        decode_handshake_msg(&buf).unwrap_or_else(|e| panic!("decode hs: {e}"))
    }

    async fn write_hs<T: serde::Serialize>(stream: &mut tokio::net::unix::OwnedWriteHalf, msg: &T) {
        let bytes = encode_handshake_msg(msg).unwrap_or_else(|e| panic!("encode hs: {e}"));
        stream
            .write_all(&bytes)
            .await
            .unwrap_or_else(|e| panic!("write hs: {e}"));
        stream
            .flush()
            .await
            .unwrap_or_else(|e| panic!("flush hs: {e}"));
    }

    async fn read_frame(
        reader: &mut tokio::net::unix::OwnedReadHalf,
        seq: &mut StreamSeqTracker,
    ) -> Option<(FrameFlags, RpcEnvelope)> {
        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        if reader.read_exact(&mut hdr_buf).await.is_err() {
            return None;
        }
        let hdr = decode_worker_frame_header(&hdr_buf).ok()?;
        let total = FRAME_HEADER_LEN.checked_add(hdr.payload_len as usize)?;
        if total > MAX_FRAME_BYTES {
            return None;
        }
        let mut frame = vec![0u8; total];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        if reader
            .read_exact(&mut frame[FRAME_HEADER_LEN..])
            .await
            .is_err()
        {
            return None;
        }
        let (fhdr, env) = decode_worker_frame(&frame, seq).ok()?;
        Some((fhdr.flags, env))
    }

    let dir = temp_test_dir("crash-breaker");
    let worker_sock = dir.join("worker.sock");
    let xdg_data = dir.join("data");
    let xdg_state = dir.join("state");
    let home = dir.join("home");
    std::fs::create_dir_all(&xdg_data).unwrap_or_else(|e| panic!("mkdir data: {e}"));
    std::fs::create_dir_all(&xdg_state).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    std::fs::create_dir_all(&home).unwrap_or_else(|e| panic!("mkdir home: {e}"));

    let model_file = dir.join("tiny-cb.gguf");
    std::fs::write(&model_file, b"GGUF\x03\x00\x00\x00stubweights-wave4j")
        .unwrap_or_else(|e| panic!("write gguf: {e}"));

    let listener = UnixListener::bind(&worker_sock)
        .unwrap_or_else(|e| panic!("bind {}: {e}", worker_sock.display()));

    let serve_child = Command::new(env!("CARGO_BIN_EXE_srx-llm"))
        .args([
            "serve",
            "--worker-sock",
            worker_sock.to_string_lossy().as_ref(),
            "--engine",
            "local-infer",
            "--egress-tier",
            "airgap-local",
        ])
        .env("XDG_DATA_HOME", &xdg_data)
        .env("XDG_STATE_HOME", &xdg_state)
        .env("HOME", &home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-llm serve: {e}"));
    let mut serve_guard = ChildGuard(Some(serve_child));

    let (stream, _) = tokio::time::timeout(Duration::from_secs(5), listener.accept())
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for srx-llm serve connect"))
        .unwrap_or_else(|e| panic!("accept: {e}"));
    let (mut rd, mut wr) = stream.into_split();

    let hello: ClientHello = read_hs(&mut rd).await;
    assert_eq!(hello.plane, SocketPlane::Worker);
    write_hs(
        &mut wr,
        &ServerHandshakeReply::Ok(ServerHello {
            negotiated: ProtoVersion::CURRENT,
            daemon_nonce: [0x44; 32],
            requires_reconnect_mac: false,
            session_caps: 0,
        }),
    )
    .await;
    let _ready: srx_proto::Ready = read_hs(&mut rd).await;

    let (to_serve_tx, mut to_serve_rx) = mpsc::channel::<(FrameFlags, RpcEnvelope)>(128);
    let writer_task = tokio::spawn(async move {
        let mut send_seq = 0u64;
        while let Some((flags, env)) = to_serve_rx.recv().await {
            let Ok(frame) = encode_worker_frame(flags, send_seq, &env) else {
                break;
            };
            if wr.write_all(&frame).await.is_err() || wr.flush().await.is_err() {
                break;
            }
            send_seq = send_seq.saturating_add(1);
        }
    });

    let (from_serve_tx, mut from_serve_rx) = mpsc::channel::<(FrameFlags, RpcEnvelope)>(128);
    let to_serve_bridge = to_serve_tx.clone();
    let router_task = tokio::spawn(async move {
        let mut recv_seq = StreamSeqTracker::new();
        while let Some((flags, env)) = read_frame(&mut rd, &mut recv_seq).await {
            if flags.contains(FrameFlags::RESPONSE) {
                if from_serve_tx.send((flags, env)).await.is_err() {
                    break;
                }
                continue;
            }
            let reply_ext = env.ext_bytes.clone();
            match env.kind {
                CMD_LLM_REGISTER | CMD_LEASE_RELEASE | CMD_SUP_STOP_WORKER
                | CMD_SUP_SPAWN_LOCAL => {
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: b"{\"ok\":true}".to_vec(),
                                ext_bytes: reply_ext,
                            },
                        ))
                        .await;
                }
                srx_proto::rpc_kind::CMD_LLM_POOL_HYDRATE => {
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: b"{\"accounts\":[],\"quotas\":[]}".to_vec(),
                                ext_bytes: reply_ext,
                            },
                        ))
                        .await;
                }
                CMD_LEASE_REQUEST => {
                    let now_ns = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
                        .unwrap_or(0);
                    let grant = ResourceGrantDto {
                        grant_id: [0x11; 16],
                        holder_id: WORKER_ID_LLM_LOCAL_BYTES,
                        effective_priority: 2,
                        cpu_rss_bytes: 0,
                        gpu_vram_bytes: 128 * 1024 * 1024,
                        codec_slots: 0,
                        parent_grant_id: None,
                        expires_ns: now_ns.saturating_add(300_000_000_000),
                        soft_unload_sent_ns: None,
                        granted_ns: now_ns,
                        pid: None,
                        state: LeaseState::Active,
                    };
                    let body = serde_json::to_vec(&Some(grant)).unwrap_or_default();
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: body,
                                ext_bytes: reply_ext,
                            },
                        ))
                        .await;
                }
                CMD_WORKER_LOAD => {
                    let headroom = HeadroomReport {
                        metal_recommended_mib: 8192,
                        used_mib: 512,
                        active_device: Some("cpu".to_owned()),
                        kv_backend: Some("native".to_owned()),
                        kv_quant: Some("Q4_0".to_owned()),
                        kv_cache_bytes: Some(2048),
                    };
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::empty(),
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: CMD_WORKER_HEADROOM,
                                body_bytes: serde_json::to_vec(&headroom).unwrap_or_default(),
                                ext_bytes: Vec::new(),
                            },
                        ))
                        .await;
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: b"{\"ok\":true}".to_vec(),
                                ext_bytes: reply_ext,
                            },
                        ))
                        .await;
                }
                CMD_WORKER_INFER => {
                    let err = ErrorPayload {
                        code: "worker_crashed".to_owned(),
                        message: "simulated crash".to_owned(),
                    };
                    let _ = to_serve_bridge
                        .send((
                            FrameFlags::RESPONSE | FrameFlags::ERROR,
                            RpcEnvelope {
                                proto_version: ProtoVersion::CURRENT,
                                kind: env.kind,
                                body_bytes: serde_json::to_vec(&err).unwrap_or_default(),
                                ext_bytes: reply_ext,
                            },
                        ))
                        .await;
                }
                _ => {}
            }
        }
    });

    async fn call(
        kind: u16,
        req_id: u64,
        body: Vec<u8>,
        tx: mpsc::Sender<(FrameFlags, RpcEnvelope)>,
        rx: &mut mpsc::Receiver<(FrameFlags, RpcEnvelope)>,
    ) -> (FrameFlags, RpcEnvelope) {
        tx.send((
            FrameFlags::empty(),
            RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind,
                body_bytes: body,
                ext_bytes: srx_llm::encode_req_id(req_id),
            },
        ))
        .await
        .unwrap_or_else(|e| panic!("send {kind:#x}: {e}"));
        tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap_or_else(|_| panic!("timeout waiting for {kind:#x}"))
            .unwrap_or_else(|| panic!("channel closed waiting for {kind:#x}"))
    }

    // 1. Import tiny stub model.
    let (imp_flags, imp_env) = call(
        CMD_LLM_MODEL_IMPORT,
        1,
        serde_json::to_vec(&ModelImportRequest {
            source_path: model_file.to_string_lossy().into_owned(),
            move_from_staging: None,
        })
        .unwrap_or_default(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!imp_flags.contains(FrameFlags::ERROR));
    let imp_resp: ModelImportResponse =
        serde_json::from_slice(&imp_env.body_bytes).unwrap_or_else(|e| panic!("import resp: {e}"));

    // 2. Route explain before any worker spawn reflects local-infer mode.
    let explain_body = serde_json::to_vec(&RouteExplainRequest {
        intent: ModelIntent::Quick,
        egress_tier: EgressTier::AirgapLocal,
    })
    .unwrap_or_default();
    let (exp1_flags, exp1_env) = call(
        CMD_LLM_ROUTE_EXPLAIN,
        2,
        explain_body.clone(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!exp1_flags.contains(FrameFlags::ERROR));
    let exp1: RouteExplainResponse =
        serde_json::from_slice(&exp1_env.body_bytes).unwrap_or_else(|e| panic!("exp1: {e}"));
    assert_eq!(exp1.decision, "local:srx-llm-local");

    let make_infer_body = |rid: u64| {
        serde_json::to_vec(&LlmInferRequest {
            req_id: rid,
            session: [0x01; 16],
            model_id: imp_resp.sha256.clone(),
            intent: ModelIntent::Quick,
            egress_tier: EgressTier::AirgapLocal,
            prompt: "hi".to_owned(),
            grammar_json: None,
            max_tokens: 4,
            prefix_hash: None,
            cache_retention: CacheRetention::Default,
            declassification_receipt_b64: None,
            upstream_host: None,
            upstream_scheme: None,
        })
        .unwrap_or_default()
    };

    // 3. First crash keeps local_infer mode and clears worker telemetry.
    let (inf1_flags, inf1_env) = call(
        CMD_LLM_INFER,
        3,
        make_infer_body(3),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(inf1_flags.contains(FrameFlags::ERROR));
    let inf1_err: ErrorPayload =
        serde_json::from_slice(&inf1_env.body_bytes).unwrap_or_else(|e| panic!("inf1 err: {e}"));
    assert_eq!(inf1_err.code, "worker_crashed");

    let (st1_flags, st1_env) = call(
        CMD_LLM_STATUS,
        4,
        b"{}".to_vec(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!st1_flags.contains(FrameFlags::ERROR));
    let st1: LlmStatusResponse =
        serde_json::from_slice(&st1_env.body_bytes).unwrap_or_else(|e| panic!("st1: {e}"));
    assert_eq!(st1.mode, "local_infer");
    assert!(st1.local_infer);
    assert_eq!(st1.active_engine, None);
    assert_eq!(st1.active_device, None);
    assert_eq!(st1.kv_quant, None);
    assert_eq!(st1.kv_cache_bytes, None);

    // 3b. Reset local crash breaker clears the pending 1st crash idempotently.
    let reset_body = serde_json::to_vec(&ResetQuarantineRequest {
        worker_id: Some(WORKER_ID_LLM_LOCAL_BYTES),
        account_id: None,
    })
    .unwrap_or_default();
    let (rq1_flags, rq1_env) = call(
        CMD_LLM_RESET_QUARANTINE,
        11,
        reset_body.clone(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!rq1_flags.contains(FrameFlags::ERROR));
    let rq1: serde_json::Value =
        serde_json::from_slice(&rq1_env.body_bytes).unwrap_or_else(|e| panic!("rq1: {e}"));
    assert_eq!(rq1["reset"], true);

    let (rq2_flags, rq2_env) = call(
        CMD_LLM_RESET_QUARANTINE,
        12,
        reset_body,
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!rq2_flags.contains(FrameFlags::ERROR));
    let rq2: serde_json::Value =
        serde_json::from_slice(&rq2_env.body_bytes).unwrap_or_else(|e| panic!("rq2: {e}"));
    assert_eq!(rq2["reset"], false);

    // Crash after reset counts as a fresh 1st crash (does not trip yet).
    let (inf_after_reset_flags, inf_after_reset_env) = call(
        CMD_LLM_INFER,
        13,
        make_infer_body(13),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(inf_after_reset_flags.contains(FrameFlags::ERROR));
    let inf_after_reset_err: ErrorPayload = serde_json::from_slice(&inf_after_reset_env.body_bytes)
        .unwrap_or_else(|e| panic!("inf_after_reset err: {e}"));
    assert_eq!(inf_after_reset_err.code, "worker_crashed");

    let (st_mid_flags, st_mid_env) = call(
        CMD_LLM_STATUS,
        14,
        b"{}".to_vec(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!st_mid_flags.contains(FrameFlags::ERROR));
    let st_mid: LlmStatusResponse =
        serde_json::from_slice(&st_mid_env.body_bytes).unwrap_or_else(|e| panic!("st_mid: {e}"));
    assert_eq!(st_mid.mode, "local_infer");
    assert!(st_mid.local_infer);

    // 4. Second crash within 60 s trips LocalCrashBreaker to interop.
    let (inf2_flags, inf2_env) = call(
        CMD_LLM_INFER,
        5,
        make_infer_body(5),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(inf2_flags.contains(FrameFlags::ERROR));
    let inf2_err: ErrorPayload =
        serde_json::from_slice(&inf2_env.body_bytes).unwrap_or_else(|e| panic!("inf2 err: {e}"));
    assert_eq!(inf2_err.code, "worker_crashed");

    let (st2_flags, st2_env) = call(
        CMD_LLM_STATUS,
        6,
        b"{}".to_vec(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!st2_flags.contains(FrameFlags::ERROR));
    let st2: LlmStatusResponse =
        serde_json::from_slice(&st2_env.body_bytes).unwrap_or_else(|e| panic!("st2: {e}"));
    assert_eq!(st2.mode, "interop");
    assert!(!st2.local_infer);

    // 5. Route explain now reflects llama-server.
    let (exp2_flags, exp2_env) = call(
        CMD_LLM_ROUTE_EXPLAIN,
        7,
        explain_body.clone(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!exp2_flags.contains(FrameFlags::ERROR));
    let exp2: RouteExplainResponse =
        serde_json::from_slice(&exp2_env.body_bytes).unwrap_or_else(|e| panic!("exp2: {e}"));
    assert_eq!(exp2.decision, "local:llama-server");

    // 6. Symmetric CMD_LLM_ROLLBACK restores local_infer.
    let (rb_flags, rb_env) = call(
        CMD_LLM_ROLLBACK,
        8,
        serde_json::to_vec(&RollbackRequest {
            target: LlmEngineMode::LocalInfer,
        })
        .unwrap_or_default(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!rb_flags.contains(FrameFlags::ERROR));
    let rb_val: serde_json::Value =
        serde_json::from_slice(&rb_env.body_bytes).unwrap_or_else(|e| panic!("rb val: {e}"));
    assert_eq!(rb_val["active_engine"], "local_infer");

    let (st3_flags, st3_env) = call(
        CMD_LLM_STATUS,
        9,
        b"{}".to_vec(),
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!st3_flags.contains(FrameFlags::ERROR));
    let st3: LlmStatusResponse =
        serde_json::from_slice(&st3_env.body_bytes).unwrap_or_else(|e| panic!("st3: {e}"));
    assert_eq!(st3.mode, "local_infer");
    assert!(st3.local_infer);

    let (exp3_flags, exp3_env) = call(
        CMD_LLM_ROUTE_EXPLAIN,
        10,
        explain_body,
        to_serve_tx.clone(),
        &mut from_serve_rx,
    )
    .await;
    assert!(!exp3_flags.contains(FrameFlags::ERROR));
    let exp3: RouteExplainResponse =
        serde_json::from_slice(&exp3_env.body_bytes).unwrap_or_else(|e| panic!("exp3: {e}"));
    assert_eq!(exp3.decision, "local:srx-llm-local");

    drop(to_serve_tx);
    router_task.abort();
    writer_task.abort();
    if let Some(mut child) = serve_guard.0.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn local_worker_edit_predict_preempts_multiple_queued_foreground_streams() {
    let (mut child, client) = spawn_local_worker();
    assert!(
        client
            .load("nonexistent-stub.gguf".to_owned())
            .await
            .unwrap_or_else(|e| panic!("load: {e}"))
    );

    let (_id1, mut rx1) = client
        .infer_stream(WorkerInferReq {
            req_id: 10,
            model_label: "local".to_owned(),
            prompt: "fg one".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Quick,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer fg1: {e}"));
    let (_id2, mut rx2) = client
        .infer_stream(WorkerInferReq {
            req_id: 11,
            model_label: "local".to_owned(),
            prompt: "fg two".to_owned(),
            max_tokens: 32,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::Standard,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer fg2: {e}"));

    let first1 = tokio::time::timeout(Duration::from_secs(5), rx1.recv())
        .await
        .unwrap_or_else(|_| panic!("timeout waiting for fg1 first chunk"))
        .unwrap_or_else(|| panic!("fg1 closed before first chunk"))
        .unwrap_or_else(|e| panic!("fg1 first chunk error: {e}"));
    let first2 = tokio::time::timeout(Duration::from_secs(5), rx2.recv())
        .await
        .unwrap_or_else(|_| panic!("timeout waiting for fg2 first chunk"))
        .unwrap_or_else(|| panic!("fg2 closed before first chunk"))
        .unwrap_or_else(|e| panic!("fg2 first chunk error: {e}"));
    assert!(!first1.done);
    assert!(!first2.done);

    let (_id3, mut rx3) = client
        .infer_stream(WorkerInferReq {
            req_id: 12,
            model_label: "local".to_owned(),
            prompt: "edit".to_owned(),
            max_tokens: 4,
            grammar: GrammarConstraint::None,
            intent: ModelIntent::EditPredict,
            cache_retention: CacheRetention::Default,
            trace_ctx: None,
        })
        .await
        .unwrap_or_else(|e| panic!("infer edit_predict: {e}"));

    let mut fg1_cancelled = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(2), rx1.recv())
        .await
        .unwrap_or_else(|_| panic!("timeout draining fg1"))
    {
        if matches!(item, Err(LlmError::StreamCancelled)) {
            fg1_cancelled = true;
            break;
        }
    }
    let mut fg2_cancelled = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(2), rx2.recv())
        .await
        .unwrap_or_else(|_| panic!("timeout draining fg2"))
    {
        if matches!(item, Err(LlmError::StreamCancelled)) {
            fg2_cancelled = true;
            break;
        }
    }
    let mut edit_done = false;
    while let Some(item) = tokio::time::timeout(Duration::from_secs(2), rx3.recv())
        .await
        .unwrap_or_else(|_| panic!("timeout draining edit_predict"))
    {
        match item {
            Ok(ch) if ch.done => {
                edit_done = true;
                break;
            }
            Ok(_) => {}
            Err(e) => panic!("unexpected edit_predict error: {e}"),
        }
    }

    assert!(fg1_cancelled, "expected first foreground stream cancelled");
    assert!(fg2_cancelled, "expected second foreground stream cancelled");
    assert!(edit_done, "expected EditPredict stream to finish cleanly");

    drop(client);
    let _ = child.kill();
    let _ = child.wait();
}
