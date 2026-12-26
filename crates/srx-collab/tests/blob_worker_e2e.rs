#![cfg(feature = "blob-iroh")]
#![forbid(unsafe_code)]

//! Live two-process `srx-blob` loopback QUIC E2E tests over framed `WorkerPipe` IPC (`ADR-0016`).

use srx_collab::compute_bep52_merkle_root;
use srx_proto::rpc_kind::{
    CMD_BLOB_WORKER_FETCH, CMD_BLOB_WORKER_PROGRESS, CMD_BLOB_WORKER_SEED,
    CMD_BLOB_WORKER_SOFT_UNLOAD,
};
use srx_proto::{
    BLOB_POINTER_SCHEMA_VERSION, BlobArtifactKind, BlobDigestSet, BlobHints, BlobPointerManifest,
    BlobSeedResponse, BlobStageState, BlobWorkerFetchRequest, BlobWorkerProgress,
    BlobWorkerSeedRequest, EXT_TAG_TRACE_CTX, ExtTlvEntry, FRAME_HEADER_LEN, FrameFlags,
    MIN_BLOB_PIECE_LENGTH, ProtoVersion, RpcEnvelope, SoftUnloadRequest, StagedBlobReport,
    StreamSeqTracker, decode_ext_tlv, decode_worker_frame, decode_worker_frame_header,
    encode_ext_tlv, encode_worker_frame,
};
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-blob-e2e-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn send_frame<W: Write>(
    writer: &mut W,
    next_tx_seq: &mut u64,
    kind: u16,
    ext_bytes: &[u8],
    body: Vec<u8>,
) {
    let seq = *next_tx_seq;
    *next_tx_seq += 1;
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        ext_bytes: ext_bytes.to_vec(),
        body_bytes: body,
    };
    let wire = encode_worker_frame(FrameFlags::empty(), seq, &env)
        .unwrap_or_else(|e| panic!("encode_worker_frame: {e}"));
    writer
        .write_all(&wire)
        .and_then(|()| writer.flush())
        .unwrap_or_else(|e| panic!("write frame: {e}"));
}

fn recv_frame<R: Read>(reader: &mut R, tracker: &mut StreamSeqTracker) -> Option<RpcEnvelope> {
    let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
    let mut filled = 0usize;
    while filled < FRAME_HEADER_LEN {
        match reader.read(&mut hdr_buf[filled..]) {
            Ok(0) if filled == 0 => return None,
            Ok(0) => panic!("truncated WorkerPipe header"),
            Ok(n) => filled += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => panic!("read WorkerPipe header: {e}"),
        }
    }
    let hdr = decode_worker_frame_header(&hdr_buf)
        .unwrap_or_else(|e| panic!("decode_worker_frame_header: {e}"));
    let mut buf = vec![0u8; FRAME_HEADER_LEN + hdr.payload_len as usize];
    buf[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
    if hdr.payload_len > 0 {
        reader
            .read_exact(&mut buf[FRAME_HEADER_LEN..])
            .unwrap_or_else(|e| panic!("read WorkerPipe body: {e}"));
    }
    let (_h, env) =
        decode_worker_frame(&buf, tracker).unwrap_or_else(|e| panic!("decode_worker_frame: {e}"));
    Some(env)
}

#[cfg(not(feature = "blob-bt"))]
#[test]
fn bt_public_mode_fails_closed_with_exit_3() {
    let dir = unique_temp_dir("bt-public");
    let bin = env!("CARGO_BIN_EXE_srx-blob");
    let out = Command::new(bin)
        .args([
            "--mode",
            "bt-public",
            "--staging-dir",
            &dir.join("stage").to_string_lossy(),
            "--cas-dir",
            &dir.join("cas").to_string_lossy(),
        ])
        .output()
        .unwrap_or_else(|e| panic!("run srx-blob: {e}"));
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("v2_wire_peers_unsupported"),
        "stderr={stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn two_process_iroh_seed_fetch_echoes_trace_ctx_and_soft_unloads_cleanly() {
    let dir = unique_temp_dir("quic-e2e");
    let cas_dir = dir.join("cas");
    let seed_stage = dir.join("seed-stage");
    let fetch_stage = dir.join("fetch-stage");
    fs::create_dir_all(&cas_dir).unwrap_or_else(|e| panic!("mkdir cas: {e}"));
    fs::create_dir_all(&seed_stage).unwrap_or_else(|e| panic!("mkdir seed_stage: {e}"));
    fs::create_dir_all(&fetch_stage).unwrap_or_else(|e| panic!("mkdir fetch_stage: {e}"));

    let payload = b"sharbh-phase4b-two-process-quic-worker-pipe-payload!!";
    let b3_hex = blake3::hash(payload).to_hex().to_string();
    let merkle_hex = hex_lower(&compute_bep52_merkle_root(
        payload,
        MIN_BLOB_PIECE_LENGTH as usize,
    ));
    let cas_file = cas_dir.join(&b3_hex);
    fs::write(&cas_file, payload).unwrap_or_else(|e| panic!("write cas file: {e}"));

    let trace_val = [0x42u8; 24];
    let trace_hex = hex_lower(&trace_val);
    let ext_bytes = encode_ext_tlv(&[ExtTlvEntry {
        tag: EXT_TAG_TRACE_CTX,
        flags: 0,
        value: trace_val.to_vec(),
    }])
    .unwrap_or_else(|e| panic!("encode_ext_tlv: {e}"));

    let bin = env!("CARGO_BIN_EXE_srx-blob");
    let mut seeder = Command::new(bin)
        .args([
            "--mode",
            "iroh-private",
            "--staging-dir",
            &seed_stage.to_string_lossy(),
            "--cas-dir",
            &cas_dir.to_string_lossy(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn seeder: {e}"));

    let mut seed_in = seeder
        .stdin
        .take()
        .unwrap_or_else(|| panic!("seeder stdin"));
    let mut seed_out = seeder
        .stdout
        .take()
        .unwrap_or_else(|| panic!("seeder stdout"));
    let mut seed_tx = 0u64;
    let mut seed_rx = StreamSeqTracker::new();

    let seed_req = BlobWorkerSeedRequest {
        root_digest: merkle_hex.clone(),
        iroh_blake3: b3_hex.clone(),
        cas_file_path: cas_file.to_string_lossy().into_owned(),
        oneshot: true,
        idle_timeout_s: 60,
        files: Vec::new(),
        torrent_meta_cas_path: None,
    };
    let seed_body =
        serde_json::to_vec(&seed_req).unwrap_or_else(|e| panic!("encode seed req: {e}"));
    send_frame(
        &mut seed_in,
        &mut seed_tx,
        CMD_BLOB_WORKER_SEED,
        &ext_bytes,
        seed_body,
    );

    let seed_env =
        recv_frame(&mut seed_out, &mut seed_rx).unwrap_or_else(|| panic!("missing seeder reply"));
    assert_eq!(seed_env.kind, CMD_BLOB_WORKER_SEED);
    let seed_resp: BlobSeedResponse = serde_json::from_slice(&seed_env.body_bytes)
        .unwrap_or_else(|e| panic!("decode BlobSeedResponse: {e}"));
    assert_eq!(seed_resp.iroh_blake3, b3_hex);
    assert_eq!(seed_resp.trace_ctx_hex.as_deref(), Some(trace_hex.as_str()));

    let mut fetcher = Command::new(bin)
        .args([
            "--mode",
            "iroh-private",
            "--staging-dir",
            &fetch_stage.to_string_lossy(),
            "--cas-dir",
            &cas_dir.to_string_lossy(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn fetcher: {e}"));

    let mut fetch_in = fetcher
        .stdin
        .take()
        .unwrap_or_else(|| panic!("fetcher stdin"));
    let mut fetch_out = fetcher
        .stdout
        .take()
        .unwrap_or_else(|| panic!("fetcher stdout"));
    let mut fetch_tx = 0u64;
    let mut fetch_rx = StreamSeqTracker::new();

    let manifest = BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "phase4b.bin".to_owned(),
        private: true,
        total_bytes: payload.len() as u64,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 1,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: merkle_hex,
            iroh_blake3: b3_hex,
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: None,
        hints: BlobHints::default(),
        sshsig: None,
    };
    let fetch_req = BlobWorkerFetchRequest {
        transfer_id: [9u8; 16],
        manifest,
        peer_addr_json: seed_resp.endpoint_addr_json,
        staging_dir: fetch_stage.to_string_lossy().into_owned(),
        rel_path: "phase4b.bin".to_owned(),
        fetch_metadata_via_ut_metadata: false,
        max_fetch_bytes: None,
    };
    let fetch_body =
        serde_json::to_vec(&fetch_req).unwrap_or_else(|e| panic!("encode fetch req: {e}"));
    send_frame(
        &mut fetch_in,
        &mut fetch_tx,
        CMD_BLOB_WORKER_FETCH,
        &ext_bytes,
        fetch_body,
    );
    drop(fetch_in);

    let mut got_report: Option<StagedBlobReport> = None;
    let mut saw_staged_progress = false;
    while let Some(env) = recv_frame(&mut fetch_out, &mut fetch_rx) {
        let tlv = decode_ext_tlv(&env.ext_bytes, &[EXT_TAG_TRACE_CTX])
            .unwrap_or_else(|e| panic!("decode echoed ext TLV: {e}"));
        assert!(
            tlv.iter()
                .any(|e| e.tag == EXT_TAG_TRACE_CTX && e.value == trace_val)
        );
        match env.kind {
            CMD_BLOB_WORKER_PROGRESS => {
                let p: BlobWorkerProgress = serde_json::from_slice(&env.body_bytes)
                    .unwrap_or_else(|e| panic!("decode progress: {e}"));
                if p.state == BlobStageState::Staged {
                    saw_staged_progress = true;
                }
            }
            CMD_BLOB_WORKER_FETCH => {
                got_report = Some(
                    serde_json::from_slice(&env.body_bytes)
                        .unwrap_or_else(|e| panic!("decode report: {e}")),
                );
            }
            other => panic!("unexpected frame kind {other:#06x}"),
        }
    }
    let fetch_status = fetcher
        .wait()
        .unwrap_or_else(|e| panic!("wait fetcher: {e}"));
    assert!(fetch_status.success());
    assert!(saw_staged_progress);
    let report = got_report.unwrap_or_else(|| panic!("missing StagedBlobReport"));
    assert_eq!(report.files.len(), 1);
    let got_bytes = fs::read(&report.files[0].staging_slot)
        .unwrap_or_else(|e| panic!("read staging slot: {e}"));
    assert_eq!(got_bytes.as_slice(), payload);

    // Send CMD_BLOB_WORKER_SOFT_UNLOAD and verify clean exit within <= 2 seconds.
    let unload_start = Instant::now();
    let unload_body = serde_json::to_vec(&SoftUnloadRequest { deadline_ms: 2_000 })
        .unwrap_or_else(|e| panic!("encode soft unload: {e}"));
    send_frame(
        &mut seed_in,
        &mut seed_tx,
        CMD_BLOB_WORKER_SOFT_UNLOAD,
        &ext_bytes,
        unload_body,
    );
    drop(seed_in);

    let stop_env = recv_frame(&mut seed_out, &mut seed_rx)
        .unwrap_or_else(|| panic!("missing stop progress frame"));
    assert_eq!(stop_env.kind, CMD_BLOB_WORKER_PROGRESS);
    let stop_p: BlobWorkerProgress = serde_json::from_slice(&stop_env.body_bytes)
        .unwrap_or_else(|e| panic!("decode stop progress: {e}"));
    assert_eq!(stop_p.state, BlobStageState::Stopped);

    let seed_status = seeder.wait().unwrap_or_else(|e| panic!("wait seeder: {e}"));
    assert!(seed_status.success());
    assert!(unload_start.elapsed() <= Duration::from_secs(2));

    let _ = fs::remove_dir_all(&dir);
}
