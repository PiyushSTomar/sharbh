#![forbid(unsafe_code)]

//! End-to-end integration tests for the compiled `srx blob` CLI binary (`ADR-0016`).

use ed25519_dalek::SigningKey;
use srx_collab::{encode_blob_pointer_toml, parse_blob_pointer_toml, sign_blob_pointer_manifest};
use srx_proto::{
    BLOB_POINTER_SCHEMA_VERSION, BlobArtifactKind, BlobDigestSet, BlobHints, BlobPointerManifest,
    MIN_BLOB_PIECE_LENGTH,
};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");

fn unique_temp_dir(label: &str) -> PathBuf {
    let tag = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() % 1_000_000);
    std::env::temp_dir().join(format!("srx-b-{label}-{}-{tag}", std::process::id()))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

#[test]
fn blob_cli_help_and_offline_torrent_magnet_verify_roundtrip() -> Result<(), String> {
    let help = Command::new(SRX_BIN)
        .args(["blob", "--help"])
        .output()
        .map_err(|e| format!("run srx blob --help: {e}"))?;
    assert!(help.status.success(), "srx blob --help failed");
    let help_text = String::from_utf8_lossy(&help.stdout);
    for sub in [
        "import",
        "export",
        "fetch",
        "seed",
        "status",
        "stop",
        "explain",
        "inspect-torrent",
        "create-torrent",
        "magnet",
        "verify",
        "anchor",
    ] {
        assert!(
            help_text.contains(sub),
            "missing subcommand '{sub}' in:\n{help_text}"
        );
    }

    let dir = unique_temp_dir("offline");
    fs::create_dir_all(dir.join("ds/a")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("ds/b")).map_err(|e| e.to_string())?;
    fs::write(dir.join("ds/a/one.bin"), vec![0x11u8; 20_000]).map_err(|e| e.to_string())?;
    fs::write(dir.join("ds/b/two.bin"), vec![0x22u8; 4_096]).map_err(|e| e.to_string())?;

    let torrent_path = dir.join("ds.torrent");
    let created = Command::new(SRX_BIN)
        .args(["blob", "create-torrent"])
        .arg(dir.join("ds"))
        .arg("--out")
        .arg(&torrent_path)
        .args(["--webseed", "https://cdn.example/ds", "--json"])
        .output()
        .map_err(|e| format!("create-torrent: {e}"))?;
    assert!(
        created.status.success(),
        "create-torrent stderr={}",
        String::from_utf8_lossy(&created.stderr)
    );
    let created_val: serde_json::Value =
        serde_json::from_slice(&created.stdout).map_err(|e| e.to_string())?;
    assert_eq!(created_val["file_count"], 2);
    let btmh = created_val["btmh_sha256"]
        .as_str()
        .ok_or("missing btmh_sha256")?
        .to_owned();
    assert_eq!(btmh.len(), 64);

    let inspected = Command::new(SRX_BIN)
        .args(["blob", "inspect-torrent"])
        .arg(&torrent_path)
        .arg("--json")
        .output()
        .map_err(|e| format!("inspect-torrent: {e}"))?;
    assert!(inspected.status.success());
    let inspected_val: serde_json::Value =
        serde_json::from_slice(&inspected.stdout).map_err(|e| e.to_string())?;
    assert_eq!(inspected_val["btmh_sha256"], btmh);
    assert_eq!(inspected_val["total_bytes"], 24_096);

    let magnet_out = Command::new(SRX_BIN)
        .args(["blob", "magnet"])
        .arg(&torrent_path)
        .arg("--json")
        .output()
        .map_err(|e| format!("magnet: {e}"))?;
    assert!(magnet_out.status.success());
    let magnet_val: serde_json::Value =
        serde_json::from_slice(&magnet_out.stdout).map_err(|e| e.to_string())?;
    let magnet_uri = magnet_val["magnet"]
        .as_str()
        .ok_or("missing magnet URI")?
        .to_owned();
    assert!(
        magnet_uri.starts_with(&format!("magnet:?xt=urn:btmh:1220{btmh}")),
        "unexpected magnet={magnet_uri}"
    );

    let explain_out = Command::new(SRX_BIN)
        .args(["blob", "explain", &magnet_uri, "--json"])
        .output()
        .map_err(|e| format!("explain: {e}"))?;
    assert!(explain_out.status.success());
    let explain_val: serde_json::Value =
        serde_json::from_slice(&explain_out.stdout).map_err(|e| e.to_string())?;
    assert_eq!(explain_val["allowed"], false);

    // Offline SSHSIG verify: valid key succeeds, wrong key & tampered manifest fail closed.
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let pub_hex = hex_lower(sk.verifying_key().as_bytes());
    let wrong_hex = hex_lower(
        SigningKey::from_bytes(&[0x99u8; 32])
            .verifying_key()
            .as_bytes(),
    );
    let mut manifest = BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "eval-corpus".to_owned(),
        private: true,
        total_bytes: 24_096,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 2,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: btmh.clone(),
            iroh_blake3: "bb".repeat(32),
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: None,
        hints: BlobHints::default(),
        sshsig: None,
    };
    sign_blob_pointer_manifest(&mut manifest, &sk).map_err(|e| e.to_string())?;
    let signed_toml = encode_blob_pointer_toml(&manifest).map_err(|e| e.to_string())?;
    let signed_path = dir.join("signed.toml");
    fs::write(&signed_path, &signed_toml).map_err(|e| e.to_string())?;

    let verify_ok = Command::new(SRX_BIN)
        .args(["blob", "verify"])
        .arg(&signed_path)
        .args(["--pubkey-hex", &pub_hex, "--json"])
        .output()
        .map_err(|e| format!("verify ok: {e}"))?;
    assert!(
        verify_ok.status.success(),
        "verify ok stderr={}",
        String::from_utf8_lossy(&verify_ok.stderr)
    );
    let verify_val: serde_json::Value =
        serde_json::from_slice(&verify_ok.stdout).map_err(|e| e.to_string())?;
    assert_eq!(verify_val["verified"], true);

    let verify_wrong = Command::new(SRX_BIN)
        .args(["blob", "verify"])
        .arg(&signed_path)
        .args(["--pubkey-hex", &wrong_hex])
        .output()
        .map_err(|e| format!("verify wrong: {e}"))?;
    assert!(!verify_wrong.status.success());

    let mut tampered = manifest;
    tampered.total_bytes = 999_999;
    let tampered_path = dir.join("tampered.toml");
    fs::write(
        &tampered_path,
        encode_blob_pointer_toml(&tampered).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let verify_tampered = Command::new(SRX_BIN)
        .args(["blob", "verify"])
        .arg(&tampered_path)
        .args(["--pubkey-hex", &pub_hex])
        .output()
        .map_err(|e| format!("verify tampered: {e}"))?;
    assert!(!verify_tampered.status.success());

    // Fail-closed CLI flag rejections.
    let bad_mix = Command::new(SRX_BIN)
        .args([
            "blob",
            "fetch",
            "eval-corpus",
            "--room-peer",
            r#"{"id":"n1"}"#,
            "--peer",
            "127.0.0.1:6881",
        ])
        .output()
        .map_err(|e| format!("bad mix: {e}"))?;
    assert!(!bad_mix.status.success());

    let bad_peer = Command::new(SRX_BIN)
        .args(["blob", "anchor", "--allow-peer", &"00".repeat(32)])
        .output()
        .map_err(|e| format!("bad peer: {e}"))?;
    assert!(!bad_peer.status.success());

    let bad_timeout = Command::new(SRX_BIN)
        .args(["blob", "anchor", "--idle-timeout-s", "0"])
        .output()
        .map_err(|e| format!("bad timeout: {e}"))?;
    assert!(!bad_timeout.status.success());

    let anchor_peer = "ab".repeat(32);
    let systemd_prof = Command::new(SRX_BIN)
        .args([
            "blob",
            "anchor",
            "--print-profile",
            "systemd",
            "--cas-dir",
            "/var/lib/srx/cas",
            "--staging-dir",
            "/var/lib/srx/stage",
            "--allow-peer",
            &anchor_peer,
            "--idle-timeout-s",
            "300",
        ])
        .output()
        .map_err(|e| format!("print-profile systemd: {e}"))?;
    assert!(systemd_prof.status.success());
    let systemd_out = String::from_utf8_lossy(&systemd_prof.stdout);
    assert!(systemd_out.contains("ProtectSystem=strict"));
    assert!(systemd_out.contains("ReadOnlyPaths=/var/lib/srx/cas"));
    assert!(systemd_out.contains(&format!("--allow-peer {anchor_peer}")));

    let compose_prof = Command::new(SRX_BIN)
        .args([
            "blob",
            "anchor",
            "--print-profile",
            "compose",
            "--cas-dir",
            "/var/lib/srx/cas",
            "--staging-dir",
            "/var/lib/srx/stage",
            "--allow-peer",
            &anchor_peer,
        ])
        .output()
        .map_err(|e| format!("print-profile compose: {e}"))?;
    assert!(compose_prof.status.success());
    let compose_out = String::from_utf8_lossy(&compose_prof.stdout);
    assert!(compose_out.contains("read_only: true"));
    assert!(compose_out.contains("cap_drop:"));
    assert!(compose_out.contains("/var/lib/srx/cas:/var/lib/srx/blobs/blake3:ro"));

    let bad_prof = Command::new(SRX_BIN)
        .args([
            "blob",
            "anchor",
            "--print-profile",
            "compose",
            "--cas-dir",
            "/bad:colon/cas",
        ])
        .output()
        .map_err(|e| format!("bad print-profile: {e}"))?;
    assert!(!bad_prof.status.success());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn blob_cli_live_uds_roundtrip_all_rpc_subcommands() -> Result<(), String> {
    use srx_proto::{
        BlobCheckoutFile, BlobExplainRequest, BlobExplainResponse, BlobExportRequest,
        BlobExportResponse, BlobFetchRequest, BlobFetchResponse, BlobImportRequest,
        BlobSeedRequest, BlobSeedResponse, BlobStageState, BlobStatusRequest, BlobStatusResponse,
        BlobStopRequest, BlobSwarmSummary, BlobWorkerMode, EgressTier, FrameFlags,
        KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane,
        StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
    };
    use std::os::unix::net::UnixListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    let dir = unique_temp_dir("uds");
    let cas_dir = dir.join("blobs/blake3");
    fs::create_dir_all(&cas_dir).map_err(|e| e.to_string())?;
    let payload = b"blob-cli-uds-e2e-payload-bytes".to_vec();
    let payload_b3 = blake3::hash(&payload).to_hex().to_string();
    let btmh_hex = "ab".repeat(32);
    let src_file = dir.join("eval.bin");
    fs::write(&src_file, &payload).map_err(|e| e.to_string())?;
    fs::write(cas_dir.join(&payload_b3), &payload).map_err(|e| e.to_string())?;

    let anchor_json = dir.join("anchor.json");
    fs::write(
        &anchor_json,
        r#"{"mode":"anchor","seeded_count":1,"endpoint_addr":{"id":"anchor-node","addrs":[]}}"#,
    )
    .map_err(|e| e.to_string())?;

    let manifest = BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "eval.bin".to_owned(),
        private: true,
        total_bytes: payload.len() as u64,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 1,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: btmh_hex.clone(),
            iroh_blake3: payload_b3.clone(),
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: None,
        hints: BlobHints::default(),
        sshsig: None,
    };

    let sock_path = dir.join("client.sock");
    let listener = UnixListener::bind(&sock_path).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_srv = Arc::clone(&stop);
    let cas_dir_srv = cas_dir.clone();
    let manifest_srv = manifest.clone();
    let payload_b3_srv = payload_b3.clone();
    let btmh_srv = btmh_hex.clone();

    let server = thread::spawn(move || {
        while !stop_srv.load(Ordering::Relaxed) {
            let Ok((mut stream, _)) = listener.accept() else {
                thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            let _ = stream.set_nonblocking(false);
            let mut rx = StreamSeqTracker::new();
            let Ok((_h, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                continue;
            };
            if hello.kind != KIND_CLIENT_HELLO {
                continue;
            }
            let mut sh_bytes = Vec::with_capacity(36);
            sh_bytes.extend_from_slice(&[1u8, 0u8]);
            sh_bytes.extend_from_slice(&[7u8; 32]);
            sh_bytes.extend_from_slice(&[0u8, 0u8]);
            let sh = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: KIND_SERVER_HELLO,
                body_bytes: sh_bytes,
                ext_bytes: Vec::new(),
            };
            if write_wire_frame(
                &mut stream,
                SocketPlane::Client,
                FrameFlags::empty(),
                0,
                &sh,
                true,
            )
            .is_err()
            {
                continue;
            }
            if read_wire_frame(&mut stream, true, &mut rx).is_err() {
                continue;
            }
            let Ok((_hdr, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                continue;
            };
            let body_bytes = match req.kind {
                rpc_kind::CMD_BLOB_IMPORT => {
                    let Ok(imp) = serde_json::from_slice::<BlobImportRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    if !imp.sign_sshsig {
                        continue;
                    }
                    serde_json::to_vec(&manifest_srv).unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_EXPORT => {
                    let Ok(exp) = serde_json::from_slice::<BlobExportRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    serde_json::to_vec(&BlobExportResponse {
                        out_path: exp.out_path,
                        bytes: 512,
                        btmh_sha256: btmh_srv.clone(),
                    })
                    .unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_FETCH => {
                    let Ok(f_req) = serde_json::from_slice::<BlobFetchRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    let peer_ok = f_req
                        .peer_addr_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                        .and_then(|v| {
                            v.get("room_peers")
                                .and_then(|a| a.as_array())
                                .and_then(|a| a.first())
                                .and_then(|p| p.get("id"))
                                .and_then(|id| id.as_str())
                                .map(|id| id == "anchor-node")
                        })
                        .unwrap_or(false);
                    if !f_req.seed_after || !peer_ok {
                        continue;
                    }
                    let resp = BlobFetchResponse {
                        manifest: manifest_srv.clone(),
                        cas_dir: cas_dir_srv.to_string_lossy().into_owned(),
                        files: vec![BlobCheckoutFile {
                            rel_path: "eval.bin".to_owned(),
                            cas_digest: payload_b3_srv.clone(),
                            byte_len: manifest_srv.total_bytes,
                        }],
                        staged_model_path: None,
                        trace_ctx_hex: None,
                        seed_session: Some(BlobSeedResponse {
                            root_digest: btmh_srv.clone(),
                            iroh_blake3: payload_b3_srv.clone(),
                            endpoint_addr_json: r#"{"id":"bob-seeder"}"#.to_owned(),
                            pid: 4242,
                            trace_ctx_hex: None,
                            stats: None,
                        }),
                    };
                    serde_json::to_vec(&resp).unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_SEED => {
                    let Ok(_s_req) = serde_json::from_slice::<BlobSeedRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    serde_json::to_vec(&BlobSeedResponse {
                        root_digest: btmh_srv.clone(),
                        iroh_blake3: payload_b3_srv.clone(),
                        endpoint_addr_json: r#"{"id":"bob-seeder"}"#.to_owned(),
                        pid: 4242,
                        trace_ctx_hex: None,
                        stats: None,
                    })
                    .unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_STATUS => {
                    let Ok(_st_req) = serde_json::from_slice::<BlobStatusRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    serde_json::to_vec(&BlobStatusResponse {
                        active: vec![BlobSwarmSummary {
                            name: btmh_srv.clone(),
                            root_digest: btmh_srv.clone(),
                            mode: BlobWorkerMode::IrohPrivate,
                            state: BlobStageState::Seeding,
                            bytes_done: 0,
                            total_bytes: 0,
                            peers: 0,
                        }],
                    })
                    .unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_STOP => {
                    let Ok(_stop_req) = serde_json::from_slice::<BlobStopRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    serde_json::to_vec(&serde_json::json!({"stopped": true})).unwrap_or_default()
                }
                rpc_kind::CMD_BLOB_EXPLAIN => {
                    let Ok(ex_req) = serde_json::from_slice::<BlobExplainRequest>(&req.body_bytes)
                    else {
                        continue;
                    };
                    serde_json::to_vec(&BlobExplainResponse {
                        target: ex_req.target,
                        egress_tier: EgressTier::LanVpnMesh,
                        allowed: true,
                        reason: "permitted".to_owned(),
                        stripped_hints: 1,
                    })
                    .unwrap_or_default()
                }
                _ => continue,
            };
            let resp = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: req.kind,
                body_bytes,
                ext_bytes: Vec::new(),
            };
            let _ = write_wire_frame(
                &mut stream,
                SocketPlane::Client,
                FrameFlags::empty(),
                1,
                &resp,
                false,
            );
        }
    });

    let test_res = (|| -> Result<(), String> {
        let xdg_dir = dir.join("xdg");
        fs::create_dir_all(&xdg_dir).map_err(|e| e.to_string())?;
        let ptr_path = dir.join("eval.toml");
        let imp = Command::new(SRX_BIN)
            .env("XDG_CONFIG_HOME", &xdg_dir)
            .args(["blob", "import"])
            .arg(&src_file)
            .args(["--name", "eval.bin", "--sign", "--write-pointer"])
            .arg(&ptr_path)
            .arg("--state-dir")
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("import: {e}"))?;
        if !imp.status.success() {
            return Err(format!(
                "import failed: {}",
                String::from_utf8_lossy(&imp.stderr)
            ));
        }
        let imp_val: serde_json::Value =
            serde_json::from_slice(&imp.stdout).map_err(|e| format!("import json: {e}"))?;
        assert_eq!(imp_val["digests"]["btmh_sha256"], btmh_hex);
        assert!(
            String::from_utf8_lossy(&imp.stderr).contains("[collab.blob] anchor_peers"),
            "expected no-anchor warning on stderr, got: {}",
            String::from_utf8_lossy(&imp.stderr)
        );
        let ptr_raw = fs::read_to_string(&ptr_path).map_err(|e| e.to_string())?;
        let parsed_ptr = parse_blob_pointer_toml(&ptr_raw).map_err(|e| e.to_string())?;
        assert_eq!(parsed_ptr.digests.btmh_sha256, btmh_hex);

        let srx_cfg_dir = xdg_dir.join("srx");
        fs::create_dir_all(&srx_cfg_dir).map_err(|e| e.to_string())?;
        fs::write(
            srx_cfg_dir.join("config.toml"),
            format!("[collab.blob]\nanchor_peers = [\"{}\"]\n", "ab".repeat(32)),
        )
        .map_err(|e| e.to_string())?;
        let imp2 = Command::new(SRX_BIN)
            .env("XDG_CONFIG_HOME", &xdg_dir)
            .args(["blob", "import"])
            .arg(&src_file)
            .args(["--name", "eval.bin", "--sign"])
            .arg("--state-dir")
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("import2: {e}"))?;
        if !imp2.status.success() {
            return Err(format!(
                "import2 failed: {}",
                String::from_utf8_lossy(&imp2.stderr)
            ));
        }
        let imp2_val: serde_json::Value =
            serde_json::from_slice(&imp2.stdout).map_err(|e| format!("import2 json: {e}"))?;
        assert_eq!(imp2_val["digests"]["btmh_sha256"], btmh_hex);
        assert!(
            !String::from_utf8_lossy(&imp2.stderr).contains("anchor_peers"),
            "unexpected anchor warning when configured: {}",
            String::from_utf8_lossy(&imp2.stderr)
        );

        let exp = Command::new(SRX_BIN)
            .args(["blob", "export", &btmh_hex, "--out"])
            .arg(dir.join("out.torrent"))
            .arg("--state-dir")
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("export: {e}"))?;
        if !exp.status.success() {
            return Err(format!(
                "export failed: {}",
                String::from_utf8_lossy(&exp.stderr)
            ));
        }
        let exp_val: serde_json::Value =
            serde_json::from_slice(&exp.stdout).map_err(|e| e.to_string())?;
        assert_eq!(exp_val["btmh_sha256"], btmh_hex);

        let checkout_dir = dir.join("checkout");
        let room_arg = format!("@{}", anchor_json.display());
        let fetch_json = Command::new(SRX_BIN)
            .args(["blob", "fetch"])
            .arg(&ptr_path)
            .args(["--room-peer", &room_arg, "--seed-after", "--out"])
            .arg(&checkout_dir)
            .arg("--state-dir")
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("fetch json: {e}"))?;
        if !fetch_json.status.success() {
            return Err(format!(
                "fetch json failed: {}",
                String::from_utf8_lossy(&fetch_json.stderr)
            ));
        }
        let fetch_val: serde_json::Value =
            serde_json::from_slice(&fetch_json.stdout).map_err(|e| e.to_string())?;
        assert_eq!(fetch_val["seed_session"]["pid"], 4242);
        assert_eq!(
            fs::read(checkout_dir.join("eval.bin")).map_err(|e| e.to_string())?,
            payload
        );

        let fetch_txt = Command::new(SRX_BIN)
            .args(["blob", "fetch"])
            .arg(&ptr_path)
            .args(["--room-peer", &room_arg, "--seed-after", "--state-dir"])
            .arg(&dir)
            .output()
            .map_err(|e| format!("fetch text: {e}"))?;
        if !fetch_txt.status.success() {
            return Err(format!(
                "fetch text failed: {}",
                String::from_utf8_lossy(&fetch_txt.stderr)
            ));
        }
        let fetch_stdout = String::from_utf8_lossy(&fetch_txt.stdout);
        assert!(
            fetch_stdout.contains("seeding pid=4242"),
            "stdout={fetch_stdout}"
        );

        let seed = Command::new(SRX_BIN)
            .args(["blob", "seed", &btmh_hex, "--state-dir"])
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("seed: {e}"))?;
        assert!(seed.status.success());
        let seed_val: serde_json::Value =
            serde_json::from_slice(&seed.stdout).map_err(|e| e.to_string())?;
        assert_eq!(seed_val["pid"], 4242);

        let status = Command::new(SRX_BIN)
            .args(["blob", "status", "--state-dir"])
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("status: {e}"))?;
        assert!(status.status.success());
        let status_val: serde_json::Value =
            serde_json::from_slice(&status.stdout).map_err(|e| e.to_string())?;
        assert_eq!(status_val["active"][0]["state"], "seeding");

        let stop_cmd = Command::new(SRX_BIN)
            .args(["blob", "stop", &btmh_hex, "--state-dir"])
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("stop: {e}"))?;
        assert!(stop_cmd.status.success());
        let stop_val: serde_json::Value =
            serde_json::from_slice(&stop_cmd.stdout).map_err(|e| e.to_string())?;
        assert_eq!(stop_val["stopped"], true);

        let explain = Command::new(SRX_BIN)
            .args(["blob", "explain"])
            .arg(&ptr_path)
            .args(["--state-dir"])
            .arg(&dir)
            .arg("--json")
            .output()
            .map_err(|e| format!("explain: {e}"))?;
        assert!(explain.status.success());
        let explain_val: serde_json::Value =
            serde_json::from_slice(&explain.stdout).map_err(|e| e.to_string())?;
        assert_eq!(explain_val["allowed"], true);
        assert_eq!(explain_val["stripped_hints"], 1);
        Ok(())
    })();

    stop.store(true, Ordering::Relaxed);
    let _ = server.join();
    let _ = fs::remove_dir_all(&dir);
    test_res
}
