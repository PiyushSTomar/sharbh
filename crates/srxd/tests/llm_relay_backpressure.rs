#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! A caller that stops reading its socket must not stall `srx-llm serve` replies for other callers.

#[cfg(unix)]
mod unix_tests {
    use srx_proto::rpc_kind::{CMD_LLM_CANCEL, CMD_LLM_INFER, CMD_LLM_REGISTER, CMD_LLM_STATUS};
    use srx_proto::{
        CacheRetention, ClientHello, EXT_TAG_REQ_ID, EgressTier, ExtTlvEntry, FRAME_HEADER_LEN,
        FrameFlags, HandshakeAuth, KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO, LlmInferChunk,
        LlmInferRequest, LlmStatusResponse, LocalRpcClient, MAX_HANDSHAKE_FRAME_BYTES, ModelIntent,
        ProtoVersion, Ready, RpcEnvelope, ServerHandshakeReply, ServerHello, SocketPlane,
        StreamChunk, StreamSeqTracker, decode_ext_tlv, decode_handshake_msg, decode_worker_frame,
        decode_worker_frame_header, encode_ext_tlv, encode_handshake_msg, encode_worker_frame,
        read_wire_frame, write_wire_frame,
    };
    use srxd::server::serve_daemon;
    use srxd::{DaemonConfig, DaemonRuntime};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixStream;
    use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
    use tokio::sync::{Notify, mpsc};

    /// Requests from the stalled caller. Their replies exceed the socket buffers and the
    /// daemon's per-connection out channel, so many replies must wait.
    const FLOOD_REQUESTS: usize = 4_000;
    /// Chunks that the fake `srx-llm serve` streams to the stalled caller.
    const FLOOD_CHUNKS: u32 = 4_000;
    /// A healthy caller must get its reply well inside the daemon's 5 s relay send timeout.
    const HEALTHY_BOUND: Duration = Duration::from_secs(3);
    /// The stalled stream must be cancelled upstream inside the timeout plus a margin.
    const CANCEL_BOUND: Duration = Duration::from_secs(10);
    /// Chunks for a caller that reads slowly. This is more than the daemon's 64-slot out
    /// channel plus the socket buffer, so some replies must wait for room.
    const SLOW_READER_CHUNKS: u32 = 240;
    /// Delay per chunk for the slow reader, so the stream takes about one second to read.
    const SLOW_READ_DELAY: Duration = Duration::from_millis(4);
    /// Time for in-flight relay tasks to settle after a flood.
    const SETTLE: Duration = Duration::from_millis(500);

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        // Tests run in parallel; the counter keeps names unique when the clock is coarse.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        // Keep the path short: macOS caps Unix socket paths near 104 bytes.
        let dir = std::env::temp_dir().join(format!("srxd-bp-{tag}-{pid}-{n}-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    fn nonce() -> [u8; 32] {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let mut out = [0x5a; 32];
        out[..16].copy_from_slice(&nanos.to_le_bytes());
        out
    }

    fn req_id_ext(req_id: u64) -> Vec<u8> {
        encode_ext_tlv(&[ExtTlvEntry {
            tag: EXT_TAG_REQ_ID,
            flags: 0,
            value: req_id.to_le_bytes().to_vec(),
        }])
        .unwrap_or_else(|e| panic!("encode ext: {e}"))
    }

    fn ext_req_id(ext: &[u8]) -> Option<u64> {
        let entries = decode_ext_tlv(ext, &[EXT_TAG_REQ_ID]).ok()?;
        let entry = entries.into_iter().find(|e| e.tag == EXT_TAG_REQ_ID)?;
        let arr: [u8; 8] = entry.value.as_slice().try_into().ok()?;
        Some(u64::from_le_bytes(arr))
    }

    async fn start_in_process(
        state_dir: &Path,
        work_dir: &Path,
    ) -> (Arc<DaemonRuntime>, Arc<Notify>) {
        let rt = Arc::new(
            DaemonRuntime::open(DaemonConfig::zero_config(
                state_dir.to_path_buf(),
                work_dir.to_path_buf(),
            ))
            .unwrap_or_else(|e| panic!("open runtime: {e}")),
        );
        let shutdown = Arc::new(Notify::new());
        tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));
        for _ in 0..200 {
            if rt.client_sock.exists() && rt.worker_sock.exists() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        (rt, shutdown)
    }

    /// Completes the worker-plane handshake on `worker.sock`.
    async fn worker_connect(sock: &Path) -> (OwnedReadHalf, OwnedWriteHalf) {
        let stream = UnixStream::connect(sock)
            .await
            .unwrap_or_else(|e| panic!("connect {}: {e}", sock.display()));
        let (mut rd, mut wr) = stream.into_split();
        let hello = ClientHello {
            min_ver: ProtoVersion::CURRENT,
            max_ver: ProtoVersion::CURRENT,
            plane: SocketPlane::Worker,
            client_nonce: nonce(),
            client_caps: 0,
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        let bytes = encode_handshake_msg(&hello).unwrap_or_else(|e| panic!("enc hello: {e}"));
        wr.write_all(&bytes)
            .await
            .unwrap_or_else(|e| panic!("wr hello: {e}"));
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
        let negotiated = match decode_handshake_msg::<ServerHandshakeReply>(&buf)
            .unwrap_or_else(|e| panic!("dec sh: {e}"))
        {
            ServerHandshakeReply::Ok(sh) => sh.negotiated,
            ServerHandshakeReply::Reject(rej) => panic!("rejected ({}): {}", rej.code, rej.detail),
        };
        let ready = Ready {
            negotiated,
            reconnect_mac: None,
        };
        let bytes = encode_handshake_msg(&ready).unwrap_or_else(|e| panic!("enc ready: {e}"));
        wr.write_all(&bytes)
            .await
            .unwrap_or_else(|e| panic!("wr ready: {e}"));
        (rd, wr)
    }

    async fn read_worker_frame(
        rd: &mut OwnedReadHalf,
        seq: &mut StreamSeqTracker,
    ) -> Option<(FrameFlags, RpcEnvelope)> {
        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        rd.read_exact(&mut hdr_buf).await.ok()?;
        let hdr = decode_worker_frame_header(&hdr_buf).ok()?;
        let mut frame = vec![0u8; FRAME_HEADER_LEN + hdr.payload_len as usize];
        frame[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        rd.read_exact(&mut frame[FRAME_HEADER_LEN..]).await.ok()?;
        let (fhdr, env) = decode_worker_frame(&frame, seq).ok()?;
        Some((fhdr.flags, env))
    }

    /// Writes worker frames in order from one task, so sequence numbers stay monotonic.
    fn spawn_worker_writer(
        mut wr: OwnedWriteHalf,
    ) -> mpsc::UnboundedSender<(FrameFlags, RpcEnvelope)> {
        let (tx, mut rx) = mpsc::unbounded_channel::<(FrameFlags, RpcEnvelope)>();
        tokio::spawn(async move {
            let mut send_seq = 0u64;
            while let Some((flags, env)) = rx.recv().await {
                let Ok(frame) = encode_worker_frame(flags, send_seq, &env) else {
                    break;
                };
                if wr.write_all(&frame).await.is_err() {
                    break;
                }
                send_seq = send_seq.saturating_add(1);
            }
        });
        tx
    }

    fn worker_env(kind: u16, req_id: u64, body_bytes: Vec<u8>) -> RpcEnvelope {
        RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind,
            body_bytes,
            ext_bytes: req_id_ext(req_id),
        }
    }

    const INFER_REQ_ID: u64 = 7;

    fn infer_frame(prompt: &str, max_tokens: u32) -> (FrameFlags, RpcEnvelope) {
        let req = LlmInferRequest {
            req_id: INFER_REQ_ID,
            session: [7; 16],
            intent: ModelIntent::Quick,
            model_id: "fake".to_owned(),
            prompt: prompt.to_owned(),
            max_tokens,
            grammar_json: None,
            cache_retention: CacheRetention::Default,
            egress_tier: EgressTier::AirgapLocal,
            upstream_host: None,
            upstream_scheme: None,
            declassification_receipt_b64: None,
            prefix_hash: None,
        };
        let body = serde_json::to_vec(&req).unwrap_or_default();
        (
            FrameFlags::empty(),
            worker_env(CMD_LLM_INFER, INFER_REQ_ID, body),
        )
    }

    fn status_body() -> Vec<u8> {
        serde_json::to_vec(&LlmStatusResponse {
            mode: "interop".to_owned(),
            local_infer: false,
            active_engine: Some("fake-serve".to_owned()),
            resident_model_sha256: None,
            pressure_level: None,
            active_grants: 0,
            active_device: None,
            kv_backend: None,
            kv_quant: None,
            kv_cache_bytes: None,
        })
        .unwrap_or_default()
    }

    /// Events that the fake `srx-llm serve` reports to the test.
    struct FakeServe {
        /// Relay id of each `CMD_LLM_CANCEL` that the daemon sends.
        cancels: mpsc::UnboundedReceiver<u64>,
        /// Relay id of each `CMD_LLM_INFER` stream, sent after all its chunks are queued.
        streamed: mpsc::UnboundedReceiver<u64>,
    }

    /// Registers a fake `srx-llm serve` that answers `CMD_LLM_STATUS` and floods infer streams.
    async fn start_fake_serve(rt: &Arc<DaemonRuntime>) -> FakeServe {
        // The daemon accepts CMD_LLM_REGISTER only from the PID that it spawned as serve.
        rt.llm_serve_spawn()
            .0
            .store(std::process::id(), Ordering::Release);
        let (mut rd, wr) = worker_connect(&rt.worker_sock).await;
        let tx = spawn_worker_writer(wr);
        let _ = tx.send((
            FrameFlags::empty(),
            worker_env(CMD_LLM_REGISTER, 1, b"{}".to_vec()),
        ));
        let mut seq = StreamSeqTracker::new();
        loop {
            let (flags, env) = read_worker_frame(&mut rd, &mut seq)
                .await
                .unwrap_or_else(|| panic!("serve connection closed before register reply"));
            if env.kind == CMD_LLM_REGISTER && flags.contains(FrameFlags::RESPONSE) {
                assert!(!flags.contains(FrameFlags::ERROR), "register rejected");
                break;
            }
        }
        let (cancel_tx, cancels) = mpsc::unbounded_channel();
        let (streamed_tx, streamed) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            let status = status_body();
            while let Some((flags, env)) = read_worker_frame(&mut rd, &mut seq).await {
                if flags.contains(FrameFlags::RESPONSE) {
                    continue;
                }
                let Some(relay_id) = ext_req_id(&env.ext_bytes) else {
                    continue;
                };
                match env.kind {
                    CMD_LLM_STATUS => {
                        let _ = tx.send((
                            FrameFlags::RESPONSE,
                            worker_env(CMD_LLM_STATUS, relay_id, status.clone()),
                        ));
                    }
                    CMD_LLM_INFER => {
                        let Ok(req) = serde_json::from_slice::<LlmInferRequest>(&env.body_bytes)
                        else {
                            continue;
                        };
                        // `max_tokens` sets the chunk count. Prompt "finish" ends with a done chunk.
                        let count = u64::from(req.max_tokens);
                        for seq in 0..count {
                            let chunk = LlmInferChunk {
                                req_id: req.req_id,
                                chunk: StreamChunk {
                                    seq,
                                    text_delta: "x".repeat(200),
                                    done: req.prompt == "finish" && seq + 1 == count,
                                    usage: None,
                                },
                            };
                            let body = serde_json::to_vec(&chunk).unwrap_or_default();
                            let _ = tx.send((
                                FrameFlags::RESPONSE,
                                worker_env(CMD_LLM_INFER, relay_id, body),
                            ));
                            // Pace like token generation, below the daemon's in-flight cap.
                            if seq % 16 == 15 {
                                tokio::time::sleep(Duration::from_millis(1)).await;
                            }
                        }
                        let _ = streamed_tx.send(req.req_id);
                    }
                    CMD_LLM_CANCEL => {
                        #[derive(serde::Deserialize)]
                        struct CancelBody {
                            req_id: u64,
                        }
                        if let Ok(body) = serde_json::from_slice::<CancelBody>(&env.body_bytes) {
                            let _ = cancel_tx.send(body.req_id);
                        }
                        let _ = tx.send((
                            FrameFlags::RESPONSE,
                            worker_env(CMD_LLM_CANCEL, relay_id, b"{\"cancelled\":true}".to_vec()),
                        ));
                    }
                    _ => {}
                }
            }
        });
        FakeServe { cancels, streamed }
    }

    /// Connects to `client.sock`, sends `FLOOD_REQUESTS` status requests, and never reads.
    fn flood_status_without_reading(sock: &Path) -> std::os::unix::net::UnixStream {
        let mut stream = std::os::unix::net::UnixStream::connect(sock)
            .unwrap_or_else(|e| panic!("connect {}: {e}", sock.display()));
        let plane = SocketPlane::Client;
        let hello = ClientHello {
            min_ver: ProtoVersion::CURRENT,
            max_ver: ProtoVersion::CURRENT,
            plane,
            client_nonce: nonce(),
            client_caps: 0,
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: KIND_CLIENT_HELLO,
            body_bytes: postcard::to_allocvec(&hello).unwrap_or_default(),
            ext_bytes: Vec::new(),
        };
        write_wire_frame(&mut stream, plane, FrameFlags::empty(), 0, &env, true)
            .unwrap_or_else(|e| panic!("hello: {e}"));
        let mut recv_seq = StreamSeqTracker::new();
        let (_, sh_env) = read_wire_frame(&mut stream, true, &mut recv_seq)
            .unwrap_or_else(|e| panic!("server hello: {e}"));
        assert_eq!(sh_env.kind, KIND_SERVER_HELLO);
        let sh: ServerHello =
            postcard::from_bytes(&sh_env.body_bytes).unwrap_or_else(|e| panic!("sh: {e}"));
        let ready = RpcEnvelope {
            proto_version: sh.negotiated,
            kind: KIND_READY,
            body_bytes: postcard::to_allocvec(&Ready {
                negotiated: sh.negotiated,
                reconnect_mac: None,
            })
            .unwrap_or_default(),
            ext_bytes: Vec::new(),
        };
        write_wire_frame(&mut stream, plane, FrameFlags::empty(), 1, &ready, true)
            .unwrap_or_else(|e| panic!("ready: {e}"));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        for i in 0..FLOOD_REQUESTS {
            let req_id = u64::try_from(i).unwrap_or(0).saturating_add(1);
            let env = RpcEnvelope {
                proto_version: sh.negotiated,
                kind: CMD_LLM_STATUS,
                body_bytes: Vec::new(),
                ext_bytes: req_id_ext(req_id),
            };
            if write_wire_frame(
                &mut stream,
                plane,
                FrameFlags::empty(),
                req_id + 1,
                &env,
                false,
            )
            .is_err()
            {
                break;
            }
            // Pace the flood so most requests reach srx-llm instead of the per-connection cap.
            if i % 16 == 15 {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        stream
    }

    /// Sends one `CMD_LLM_STATUS` from a caller that reads normally.
    async fn healthy_status(client_sock: PathBuf) -> Result<LlmStatusResponse, String> {
        tokio::task::spawn_blocking(move || {
            let mut client = LocalRpcClient::connect(&client_sock, SocketPlane::Client)
                .map_err(|e| format!("connect: {e}"))?;
            client
                .set_read_timeout(Some(HEALTHY_BOUND))
                .map_err(|e| format!("timeout: {e}"))?;
            let raw = client
                .call_raw(CMD_LLM_STATUS, Vec::new())
                .map_err(|e| format!("status: {e}"))?;
            serde_json::from_slice::<LlmStatusResponse>(&raw).map_err(|e| format!("json: {e}"))
        })
        .await
        .map_err(|e| format!("join: {e}"))?
    }

    #[tokio::test]
    async fn stalled_status_caller_does_not_starve_other_llm_callers() {
        // Given: a registered srx-llm serve and a client that floods CMD_LLM_STATUS and never reads.
        let state_dir = temp_dir("s");
        let work_dir = temp_dir("w");
        let (rt, shutdown) = start_in_process(&state_dir, &work_dir).await;
        let _fake = start_fake_serve(&rt).await;
        let sock = rt.client_sock.clone();
        let stalled = tokio::task::spawn_blocking(move || flood_status_without_reading(&sock))
            .await
            .unwrap_or_else(|e| panic!("flood join: {e}"));
        tokio::time::sleep(SETTLE).await;

        // When: a second client that reads normally asks for LLM status.
        let outcome = healthy_status(rt.client_sock.clone()).await;

        // Then: the reply comes from srx-llm serve while the stalled client stays connected.
        drop(stalled);
        shutdown.notify_waiters();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        let status = outcome.unwrap_or_else(|e| {
            panic!("healthy CMD_LLM_STATUS failed behind a stalled caller: {e}")
        });
        assert_eq!(status.active_engine.as_deref(), Some("fake-serve"));
    }

    #[tokio::test]
    async fn stalled_infer_stream_is_cancelled_and_other_callers_proceed() {
        // Given: a registered srx-llm serve and a worker that starts a stream and never reads.
        let state_dir = temp_dir("s");
        let work_dir = temp_dir("w");
        let (rt, shutdown) = start_in_process(&state_dir, &work_dir).await;
        let mut fake = start_fake_serve(&rt).await;
        let (stalled_rd, stalled_wr) = worker_connect(&rt.worker_sock).await;
        let stalled_tx = spawn_worker_writer(stalled_wr);
        let _ = stalled_tx.send(infer_frame("hello", FLOOD_CHUNKS));
        let relay_id = tokio::time::timeout(CANCEL_BOUND, fake.streamed.recv())
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("fake serve never received CMD_LLM_INFER"));
        tokio::time::sleep(SETTLE).await;

        // When: a client that reads normally asks for LLM status during the stalled stream.
        let outcome = healthy_status(rt.client_sock.clone()).await;
        let cancelled = tokio::time::timeout(CANCEL_BOUND, async {
            while let Some(id) = fake.cancels.recv().await {
                if id == relay_id {
                    return true;
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        // Then: the status reply arrives, and the daemon cancels the stalled stream upstream.
        drop(stalled_rd);
        drop(stalled_tx);
        shutdown.notify_waiters();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        let status = outcome.unwrap_or_else(|e| {
            panic!("healthy CMD_LLM_STATUS failed behind a stalled stream: {e}")
        });
        assert_eq!(status.active_engine.as_deref(), Some("fake-serve"));
        assert!(
            cancelled,
            "daemon did not send CMD_LLM_CANCEL for stalled stream {relay_id}"
        );
    }

    #[tokio::test]
    async fn slow_reader_receives_full_stream_without_cancel() {
        // Given: a registered srx-llm serve and a worker that reads its stream slowly.
        let state_dir = temp_dir("s");
        let work_dir = temp_dir("w");
        let (rt, shutdown) = start_in_process(&state_dir, &work_dir).await;
        let mut fake = start_fake_serve(&rt).await;
        let (mut rd, wr) = worker_connect(&rt.worker_sock).await;
        let tx = spawn_worker_writer(wr);

        // When: the stream sends more chunks than the daemon's out channel holds.
        let _ = tx.send(infer_frame("finish", SLOW_READER_CHUNKS));
        let mut seq = StreamSeqTracker::new();
        let mut received = Vec::new();
        let finished = tokio::time::timeout(CANCEL_BOUND, async {
            while let Some((flags, env)) = read_worker_frame(&mut rd, &mut seq).await {
                if env.kind != CMD_LLM_INFER || flags.contains(FrameFlags::ERROR) {
                    return false;
                }
                let Ok(chunk) = serde_json::from_slice::<LlmInferChunk>(&env.body_bytes) else {
                    return false;
                };
                assert_eq!(chunk.req_id, INFER_REQ_ID);
                received.push(chunk.chunk.seq);
                if chunk.chunk.done {
                    return true;
                }
                tokio::time::sleep(SLOW_READ_DELAY).await;
            }
            false
        })
        .await
        .unwrap_or(false);
        let cancelled = fake.cancels.try_recv().is_ok();

        // Then: every chunk arrives in order with the done chunk, and no cancel goes upstream.
        drop(tx);
        shutdown.notify_waiters();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        assert!(
            finished,
            "stream ended early after {} chunks",
            received.len()
        );
        let expected: Vec<u64> = (0..u64::from(SLOW_READER_CHUNKS)).collect();
        assert_eq!(received, expected);
        assert!(!cancelled, "daemon cancelled a stream whose caller reads");
    }
}
