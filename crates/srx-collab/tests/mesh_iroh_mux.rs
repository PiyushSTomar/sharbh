#![forbid(unsafe_code)]

//! Integration tests for `srx-mesh`, `sharbh/mesh/1` framing, lease reaping, and relay caps.

#[test]
fn mesh_iroh_mux_compiles_for_all_feature_sets() {
    // Ensures this test target compiles with both `--no-default-features` and `--features compute-mesh`.
}

#[cfg(feature = "compute-mesh")]
mod tests {
    use iroh::RelayMode;
    use srx_collab::compute::{
        DefaultMeshFrameHandler, MAX_MESH_CONTROL_BYTES, MAX_MESH_PROMPT_BYTES,
        MESH_HEARTBEAT_TTL_MS, MeshFrame, MeshLeaseTracker, MeshProtocolHandler, RelayUsageLedger,
        decode_mesh_frame, encode_mesh_frame, read_mesh_frame, write_mesh_frame,
    };
    use srx_collab::iroh::{IrohBlobNode, relay_mode_for_egress};
    use srx_proto::{
        CapacityProbeReq, CapacityProbeResp, DonorProfile, EgressTier, LeaseOrigin,
        MESH_FRAME_MAGIC, MESH_FRAME_VERSION, MeshFrameKind, PressureLevel, TryReserveReq,
        TryReserveResp,
    };
    use std::collections::BTreeSet;
    use std::fs;
    use std::process::Command;
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> Result<std::path::PathBuf, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-mesh-mux-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).map_err(|e| format!("create temp dir: {e}"))?;
        Ok(dir)
    }

    #[tokio::test]
    async fn single_endpoint_serves_blobs_and_mesh_alpn_and_rejects_unpaired_peer()
    -> Result<(), String> {
        let root = unique_temp_dir("mux")?;
        let donor_dir = root.join("donor");
        let client_a_dir = root.join("client-a");
        let client_b_dir = root.join("client-b");
        let stage_dir = root.join("stage");
        fs::create_dir_all(&stage_dir).map_err(|e| format!("create stage: {e}"))?;

        let client_a = IrohBlobNode::start(&client_a_dir)
            .await
            .map_err(|e| format!("start client_a: {e}"))?;
        let client_b = IrohBlobNode::start(&client_b_dir)
            .await
            .map_err(|e| format!("start client_b: {e}"))?;

        let mut allow = BTreeSet::new();
        allow.insert(*client_a.endpoint_id().as_bytes());
        let leases = Arc::new(MeshLeaseTracker::new());
        let handler = MeshProtocolHandler::new(
            leases.clone(),
            Some(allow),
            Arc::new(DefaultMeshFrameHandler),
        );
        let donor = IrohBlobNode::start_with_mesh(&donor_dir, handler, RelayMode::Disabled)
            .await
            .map_err(|e| format!("start donor: {e}"))?;

        // 1. Verify iroh_blobs::ALPN transfer succeeds on the same endpoint.
        let src_blob = root.join("artifact.bin");
        let expected = b"sharbh-mesh-single-endpoint-blob-payload".repeat(64);
        fs::write(&src_blob, &expected).map_err(|e| format!("write src_blob: {e}"))?;
        let hash = donor
            .import_file(&src_blob)
            .await
            .map_err(|e| format!("import_file: {e}"))?;
        let staged = stage_dir.join("fetched.bin");
        let fetched_len = client_a
            .fetch_to_staging_slot(hash, donor.endpoint_addr(), &staged)
            .await
            .map_err(|e| format!("fetch_to_staging_slot: {e}"))?;
        assert_eq!(fetched_len, expected.len() as u64);
        let got = fs::read(&staged).map_err(|e| format!("read staged: {e}"))?;
        assert_eq!(got, expected);

        // 2. Verify paired client_a can run CapacityProbe, TryReserve, Heartbeat, and Cancel on sharbh/mesh/1.
        let conn = client_a
            .connect_mesh(donor.endpoint_addr())
            .await
            .map_err(|e| format!("connect_mesh client_a: {e}"))?;

        let probe_req = CapacityProbeReq {
            probe_id: [0x11; 16],
            want_compute: true,
            want_infer: true,
            model_id: None,
            prefix_hash: None,
        };
        let (mut s, mut r) = conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi probe: {e}"))?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::CapacityProbe,
                flags: 0,
                payload: serde_json::to_vec(&probe_req).map_err(|e| e.to_string())?,
            },
        )
        .await
        .map_err(|e| format!("write probe: {e}"))?;
        let _ = s.finish();
        let probe_resp_frame = read_mesh_frame(&mut r)
            .await
            .map_err(|e| format!("read probe resp: {e}"))?;
        assert_eq!(probe_resp_frame.kind, MeshFrameKind::CapacityProbe);
        let probe_resp: CapacityProbeResp =
            serde_json::from_slice(&probe_resp_frame.payload).map_err(|e| e.to_string())?;
        assert_eq!(probe_resp.probe_id, [0x11; 16]);

        let lease_id = [0x22; 16];
        let reserve_req = TryReserveReq {
            lease_id,
            peer_device_id: [0x33; 16],
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 1024,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        };
        let (mut s, mut r) = conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi reserve: {e}"))?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::TryReserve,
                flags: 0,
                payload: serde_json::to_vec(&reserve_req).map_err(|e| e.to_string())?,
            },
        )
        .await
        .map_err(|e| format!("write reserve: {e}"))?;
        let _ = s.finish();
        let reserve_resp_frame = read_mesh_frame(&mut r)
            .await
            .map_err(|e| format!("read reserve resp: {e}"))?;
        let reserve_resp: TryReserveResp =
            serde_json::from_slice(&reserve_resp_frame.payload).map_err(|e| e.to_string())?;
        assert!(reserve_resp.granted);
        assert!(leases.is_active(lease_id));

        let (mut s, mut r) = conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi heartbeat: {e}"))?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::Heartbeat,
                flags: 0,
                payload: lease_id.to_vec(),
            },
        )
        .await
        .map_err(|e| format!("write heartbeat: {e}"))?;
        let _ = s.finish();
        let hb_resp = read_mesh_frame(&mut r)
            .await
            .map_err(|e| format!("read heartbeat resp: {e}"))?;
        assert_eq!(hb_resp.flags, 1);

        let (mut s, mut r) = conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi cancel: {e}"))?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::Cancel,
                flags: 0,
                payload: lease_id.to_vec(),
            },
        )
        .await
        .map_err(|e| format!("write cancel: {e}"))?;
        let _ = s.finish();
        let cancel_resp = read_mesh_frame(&mut r)
            .await
            .map_err(|e| format!("read cancel resp: {e}"))?;
        assert_eq!(cancel_resp.flags, 1);
        assert!(!leases.is_active(lease_id));

        // 3. Verify unpaired client_b is rejected (zero TOFU).
        let rejected = match client_b.connect_mesh(donor.endpoint_addr()).await {
            Err(_) => true,
            Ok(b_conn) => match b_conn.open_bi().await {
                Err(_) => true,
                Ok((mut bs, mut br)) => {
                    let write_res = write_mesh_frame(
                        &mut bs,
                        &MeshFrame {
                            kind: MeshFrameKind::Heartbeat,
                            flags: 0,
                            payload: lease_id.to_vec(),
                        },
                    )
                    .await;
                    let _ = bs.finish();
                    write_res.is_err() || read_mesh_frame(&mut br).await.is_err()
                }
            },
        };
        assert!(
            rejected,
            "unpaired peer must be rejected by MeshProtocolHandler"
        );

        let _ = client_b.shutdown().await;
        let _ = client_a.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn mesh_frame_enforces_4mib_prompt_and_16mib_control_limits() -> Result<(), String> {
        // Exact 4 MiB prompt frame passes; 4 MiB + 1 B fails.
        let ok_prompt = MeshFrame {
            kind: MeshFrameKind::InferStream,
            flags: 0,
            payload: vec![0xAB; MAX_MESH_PROMPT_BYTES],
        };
        let encoded_prompt = encode_mesh_frame(&ok_prompt).map_err(|e| e.to_string())?;
        let decoded_prompt = decode_mesh_frame(&encoded_prompt).map_err(|e| e.to_string())?;
        assert_eq!(decoded_prompt.payload.len(), MAX_MESH_PROMPT_BYTES);

        let too_big_prompt = MeshFrame {
            kind: MeshFrameKind::InferStream,
            flags: 0,
            payload: vec![0xAB; MAX_MESH_PROMPT_BYTES + 1],
        };
        assert!(encode_mesh_frame(&too_big_prompt).is_err());

        // Exact 16 MiB control frame passes; 16 MiB + 1 B fails.
        let ok_ctrl = MeshFrame {
            kind: MeshFrameKind::JobSubmit,
            flags: 0,
            payload: vec![0xCD; MAX_MESH_CONTROL_BYTES],
        };
        let encoded_ctrl = encode_mesh_frame(&ok_ctrl).map_err(|e| e.to_string())?;
        let decoded_ctrl = decode_mesh_frame(&encoded_ctrl).map_err(|e| e.to_string())?;
        assert_eq!(decoded_ctrl.payload.len(), MAX_MESH_CONTROL_BYTES);

        let too_big_ctrl = MeshFrame {
            kind: MeshFrameKind::JobSubmit,
            flags: 0,
            payload: vec![0xCD; MAX_MESH_CONTROL_BYTES + 1],
        };
        assert!(encode_mesh_frame(&too_big_ctrl).is_err());

        // Bad magic, bad version, and unknown kind are rejected.
        let mut bad_magic = [0u8; 12];
        bad_magic[0..4].copy_from_slice(b"NOPE");
        bad_magic[4] = MESH_FRAME_VERSION;
        assert!(decode_mesh_frame(&bad_magic).is_err());

        let mut bad_ver = [0u8; 12];
        bad_ver[0..4].copy_from_slice(&MESH_FRAME_MAGIC);
        bad_ver[4] = 99;
        assert!(decode_mesh_frame(&bad_ver).is_err());

        let mut bad_kind = [0u8; 12];
        bad_kind[0..4].copy_from_slice(&MESH_FRAME_MAGIC);
        bad_kind[4] = MESH_FRAME_VERSION;
        bad_kind[5] = 0x7F;
        assert!(decode_mesh_frame(&bad_kind).is_err());
        Ok(())
    }

    #[test]
    fn lease_tracker_releases_on_cancel_and_15s_missed_heartbeat() {
        let tracker = MeshLeaseTracker::new();
        let l1 = [1u8; 16];
        let l2 = [2u8; 16];
        tracker.register(l1, 1_000);
        tracker.register(l2, 1_000);
        assert_eq!(tracker.active_count(), 2);

        // Heartbeat keeps l2 alive while l1 expires at 15 s.
        assert!(tracker.heartbeat(l2, 10_000));
        let expired = tracker.reap_expired(1_000 + MESH_HEARTBEAT_TTL_MS, MESH_HEARTBEAT_TTL_MS);
        assert_eq!(expired, vec![l1]);
        assert!(!tracker.is_active(l1));
        assert!(tracker.is_active(l2));

        // Explicit cancel releases l2 immediately.
        assert!(tracker.cancel(l2));
        assert_eq!(tracker.active_count(), 0);
        assert!(!tracker.cancel(l2));
    }

    #[test]
    fn egress_and_relay_caps_enforce_airgap_lan_daily_rollover_and_bulk_override()
    -> Result<(), String> {
        assert!(relay_mode_for_egress(EgressTier::AirgapLocal, None).is_err());
        let lan_mode =
            relay_mode_for_egress(EgressTier::LanVpnMesh, None).map_err(|e| e.to_string())?;
        assert!(matches!(lan_mode, RelayMode::Disabled));

        let root = unique_temp_dir("relay-caps")?;
        let ledger = RelayUsageLedger::new(&root);
        let mib16 = 16 * 1024 * 1024u64;

        // Per-transfer cap rejects 16 MiB + 1 B with cost estimate and --allow-relay-bulk hint.
        let over_err = ledger
            .check_and_record(mib16 + 1, "2026-12-24", false)
            .err()
            .ok_or_else(|| "expected per-transfer cap rejection".to_owned())?;
        let over_msg = over_err.to_string();
        assert!(
            over_msg.contains("$0.09/GB"),
            "missing cost rate: {over_msg}"
        );
        assert!(
            over_msg.contains("--allow-relay-bulk"),
            "missing override flag: {over_msg}"
        );

        // Allow 16 * 16 MiB = 256 MiB on one UTC day, then reject the next byte.
        for _ in 0..16 {
            let _ = ledger
                .check_and_record(mib16, "2026-12-24", false)
                .map_err(|e| e.to_string())?;
        }
        assert!(ledger.check_and_record(1, "2026-12-24", false).is_err());

        // Single-transfer override allows bulk transfer past daily cap.
        let bulk = ledger
            .check_and_record(mib16 * 2, "2026-12-24", true)
            .map_err(|e| e.to_string())?;
        assert_eq!(bulk.bytes, 256 * 1024 * 1024 + mib16 * 2);

        // UTC-day rollover resets counter cleanly.
        let next_day = ledger
            .check_and_record(1024, "2026-12-25", false)
            .map_err(|e| e.to_string())?;
        assert_eq!(next_day.utc_day, "2026-12-25");
        assert_eq!(next_day.bytes, 1024);

        // Compiled srx-mesh binary exits cleanly without binding iroh under airgap-local.
        let bin_path = env!("CARGO_BIN_EXE_srx-mesh");
        let output = Command::new(bin_path)
            .args(["--egress", "airgap-local"])
            .output()
            .map_err(|e| format!("run srx-mesh airgap-local: {e}"))?;
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("\"airgap-local\""),
            "unexpected stdout: {stdout}"
        );

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn spec_draft_verify_frame_enforces_64kib_cap() -> Result<(), String> {
        use srx_proto::{MAX_SPEC_DRAFT_FRAME_BYTES, MeshFrameKind};

        let ok_frame = MeshFrame {
            kind: MeshFrameKind::SpecDraftVerify,
            flags: 0,
            payload: vec![0xAB; MAX_SPEC_DRAFT_FRAME_BYTES],
        };
        let encoded = encode_mesh_frame(&ok_frame).map_err(|e| e.to_string())?;
        let decoded = decode_mesh_frame(&encoded).map_err(|e| e.to_string())?;
        assert_eq!(decoded.kind, MeshFrameKind::SpecDraftVerify);
        assert_eq!(decoded.payload.len(), MAX_SPEC_DRAFT_FRAME_BYTES);

        let too_big = MeshFrame {
            kind: MeshFrameKind::SpecDraftVerify,
            flags: 0,
            payload: vec![0xAB; MAX_SPEC_DRAFT_FRAME_BYTES + 1],
        };
        assert!(encode_mesh_frame(&too_big).is_err());
        Ok(())
    }

    #[test]
    fn tensor_frame_enforces_32mib_cap_and_magic() -> Result<(), String> {
        use srx_collab::compute::{
            MAX_TENSOR_FRAME_BYTES, TENSOR_FRAME_MAGIC, TENSOR_FRAME_VERSION, TensorFrame,
            TensorFrameKind, decode_tensor_frame, encode_tensor_frame,
        };

        for kind in [
            TensorFrameKind::StageInit,
            TensorFrameKind::ActivationChunk,
            TensorFrameKind::FinalLogits,
            TensorFrameKind::Abort,
        ] {
            let frame = TensorFrame {
                kind,
                flags: 1,
                payload: vec![0x55; 128],
            };
            let wire = encode_tensor_frame(&frame).map_err(|e| e.to_string())?;
            let decoded = decode_tensor_frame(&wire).map_err(|e| e.to_string())?;
            assert_eq!(decoded, frame);
        }

        let max_ok = TensorFrame {
            kind: TensorFrameKind::ActivationChunk,
            flags: 0,
            payload: vec![0x7E; MAX_TENSOR_FRAME_BYTES],
        };
        let encoded_max = encode_tensor_frame(&max_ok).map_err(|e| e.to_string())?;
        let decoded_max = decode_tensor_frame(&encoded_max).map_err(|e| e.to_string())?;
        assert_eq!(decoded_max.payload.len(), MAX_TENSOR_FRAME_BYTES);

        let too_big = TensorFrame {
            kind: TensorFrameKind::ActivationChunk,
            flags: 0,
            payload: vec![0x7E; MAX_TENSOR_FRAME_BYTES + 1],
        };
        assert!(encode_tensor_frame(&too_big).is_err());

        let mut bad_magic = [0u8; 12];
        bad_magic[0..4].copy_from_slice(b"NOPE");
        bad_magic[4] = TENSOR_FRAME_VERSION;
        assert!(decode_tensor_frame(&bad_magic).is_err());

        let mut bad_ver = [0u8; 12];
        bad_ver[0..4].copy_from_slice(&TENSOR_FRAME_MAGIC);
        bad_ver[4] = 9;
        assert!(decode_tensor_frame(&bad_ver).is_err());

        let mut bad_kind = [0u8; 12];
        bad_kind[0..4].copy_from_slice(&TENSOR_FRAME_MAGIC);
        bad_kind[4] = TENSOR_FRAME_VERSION;
        bad_kind[5] = 0x7F;
        assert!(decode_tensor_frame(&bad_kind).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn single_endpoint_serves_blobs_mesh_and_tensor_alpn_and_rejects_unpaired_peer()
    -> Result<(), String> {
        use srx_collab::compute::{
            DefaultTensorFrameHandler, TensorFrame, TensorFrameKind, TensorProtocolHandler,
            read_tensor_frame, write_tensor_frame,
        };
        use srx_proto::PipelineStagePlan;

        let root = unique_temp_dir("mux-3alpn")?;
        let donor_dir = root.join("donor");
        let client_a_dir = root.join("client-a");
        let client_b_dir = root.join("client-b");
        let stage_dir = root.join("stage");
        fs::create_dir_all(&stage_dir).map_err(|e| format!("create stage: {e}"))?;

        let client_a = IrohBlobNode::start(&client_a_dir)
            .await
            .map_err(|e| format!("start client_a: {e}"))?;
        let client_b = IrohBlobNode::start(&client_b_dir)
            .await
            .map_err(|e| format!("start client_b: {e}"))?;

        let mut allow = BTreeSet::new();
        allow.insert(*client_a.endpoint_id().as_bytes());
        let leases = Arc::new(MeshLeaseTracker::new());
        let mesh_handler = MeshProtocolHandler::new(
            leases,
            Some(allow.clone()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let tensor_handler = TensorProtocolHandler::new(allow, Arc::new(DefaultTensorFrameHandler));
        let donor = IrohBlobNode::start_with_mesh_and_tensor(
            &donor_dir,
            mesh_handler,
            tensor_handler,
            RelayMode::Disabled,
        )
        .await
        .map_err(|e| format!("start donor: {e}"))?;

        // 1. iroh_blobs::ALPN works on the shared endpoint.
        let src_blob = root.join("shard.bin");
        let expected = b"sharbh-3alpn-tensor-mux-blob".repeat(32);
        fs::write(&src_blob, &expected).map_err(|e| format!("write src_blob: {e}"))?;
        let hash = donor
            .import_file(&src_blob)
            .await
            .map_err(|e| format!("import_file: {e}"))?;
        let staged = stage_dir.join("fetched.bin");
        let fetched_len = client_a
            .fetch_to_staging_slot(hash, donor.endpoint_addr(), &staged)
            .await
            .map_err(|e| format!("fetch_to_staging_slot: {e}"))?;
        assert_eq!(fetched_len, expected.len() as u64);

        // 2. sharbh/mesh/1 works on the shared endpoint.
        let mesh_conn = client_a
            .connect_mesh(donor.endpoint_addr())
            .await
            .map_err(|e| format!("connect_mesh: {e}"))?;
        let probe_req = CapacityProbeReq {
            probe_id: [0x44; 16],
            want_compute: false,
            want_infer: true,
            model_id: None,
            prefix_hash: None,
        };
        let (mut ms, mut mr) = mesh_conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi mesh: {e}"))?;
        write_mesh_frame(
            &mut ms,
            &MeshFrame {
                kind: MeshFrameKind::CapacityProbe,
                flags: 0,
                payload: serde_json::to_vec(&probe_req).map_err(|e| e.to_string())?,
            },
        )
        .await
        .map_err(|e| format!("write probe: {e}"))?;
        let _ = ms.finish();
        let probe_resp = read_mesh_frame(&mut mr)
            .await
            .map_err(|e| format!("read probe: {e}"))?;
        assert_eq!(probe_resp.kind, MeshFrameKind::CapacityProbe);

        // 3. sharbh/tensor/1 StageInit and ActivationChunk work on the shared endpoint.
        let tensor_conn = client_a
            .connect_tensor(donor.endpoint_addr())
            .await
            .map_err(|e| format!("connect_tensor: {e}"))?;
        let plan = PipelineStagePlan {
            stage_index: 0,
            stage_count: 2,
            start_layer: 0,
            end_layer: 16,
            owns_embedding: true,
            owns_lm_head: false,
        };
        let (mut ts, mut tr) = tensor_conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi stage init: {e}"))?;
        write_tensor_frame(
            &mut ts,
            &TensorFrame {
                kind: TensorFrameKind::StageInit,
                flags: 0,
                payload: serde_json::to_vec(&plan).map_err(|e| e.to_string())?,
            },
        )
        .await
        .map_err(|e| format!("write stage init: {e}"))?;
        let _ = ts.finish();
        let init_resp = read_tensor_frame(&mut tr)
            .await
            .map_err(|e| format!("read stage init: {e}"))?;
        assert_eq!(init_resp.kind, TensorFrameKind::StageInit);
        assert_eq!(init_resp.flags, 1);

        let chunk = vec![0x2A; 512];
        let (mut ts, mut tr) = tensor_conn
            .open_bi()
            .await
            .map_err(|e| format!("open_bi activation: {e}"))?;
        write_tensor_frame(
            &mut ts,
            &TensorFrame {
                kind: TensorFrameKind::ActivationChunk,
                flags: 0,
                payload: chunk.clone(),
            },
        )
        .await
        .map_err(|e| format!("write activation: {e}"))?;
        let _ = ts.finish();
        let chunk_resp = read_tensor_frame(&mut tr)
            .await
            .map_err(|e| format!("read activation: {e}"))?;
        assert_eq!(chunk_resp.kind, TensorFrameKind::ActivationChunk);
        assert_eq!(chunk_resp.flags, 1);
        assert_eq!(chunk_resp.payload, (chunk.len() as u32).to_be_bytes());

        // 4. Unpaired client_b is rejected on sharbh/tensor/1 (zero TOFU).
        let rejected = match client_b.connect_tensor(donor.endpoint_addr()).await {
            Err(_) => true,
            Ok(b_conn) => match b_conn.open_bi().await {
                Err(_) => true,
                Ok((mut bs, mut br)) => {
                    let write_res = write_tensor_frame(
                        &mut bs,
                        &TensorFrame {
                            kind: TensorFrameKind::ActivationChunk,
                            flags: 0,
                            payload: vec![0x01; 16],
                        },
                    )
                    .await;
                    let _ = bs.finish();
                    write_res.is_err() || read_tensor_frame(&mut br).await.is_err()
                }
            },
        };
        assert!(
            rejected,
            "unpaired peer must be rejected by TensorProtocolHandler"
        );

        let _ = client_b.shutdown().await;
        let _ = client_a.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn srx_mesh_binary_enforces_allowlist_and_optional_tensor_alpn() -> Result<(), String> {
        let bin_path = env!("CARGO_BIN_EXE_srx-mesh");
        let bad = Command::new(bin_path)
            .args(["--allow-peer", "zzz"])
            .output()
            .map_err(|e| format!("run srx-mesh bad peer: {e}"))?;
        assert_eq!(bad.status.code(), Some(2));

        let zero_peer = Command::new(bin_path)
            .args(["--allow-peer", &"00".repeat(32)])
            .output()
            .map_err(|e| format!("run srx-mesh zero peer: {e}"))?;
        assert_eq!(zero_peer.status.code(), Some(2));

        let dup_flag = Command::new(bin_path)
            .args(["--egress", "lan-vpn-mesh", "--egress", "internet-relay"])
            .output()
            .map_err(|e| format!("run srx-mesh dup flag: {e}"))?;
        assert_eq!(dup_flag.status.code(), Some(2));

        let bad_relay_scheme = Command::new(bin_path)
            .args([
                "--egress",
                "internet-relay",
                "--relay-url",
                "http://relay.example.com",
            ])
            .output()
            .map_err(|e| format!("run srx-mesh http relay: {e}"))?;
        assert_eq!(bad_relay_scheme.status.code(), Some(2));

        let relay_on_lan = Command::new(bin_path)
            .args([
                "--egress",
                "lan-vpn-mesh",
                "--relay-url",
                "https://relay.example.com",
            ])
            .output()
            .map_err(|e| format!("run srx-mesh relay on lan: {e}"))?;
        assert_eq!(relay_on_lan.status.code(), Some(2));

        let root = unique_temp_dir("bin-tensor")?;
        let store_dir = root.join("store");
        let data_dir = root.join("data");
        let staging_dir = root.join("staging");
        let peer_hex = "ab".repeat(32);

        #[cfg(unix)]
        {
            let real_dir = root.join("real-staging");
            fs::create_dir_all(&real_dir).map_err(|e| e.to_string())?;
            let sym_staging = root.join("sym-staging");
            std::os::unix::fs::symlink(&real_dir, &sym_staging).map_err(|e| e.to_string())?;
            let sym_out = Command::new(bin_path)
                .args([
                    "--store-dir",
                    &store_dir.to_string_lossy(),
                    "--data-dir",
                    &data_dir.to_string_lossy(),
                    "--staging-dir",
                    &sym_staging.to_string_lossy(),
                    "--egress",
                    "lan-vpn-mesh",
                    "--allow-peer",
                    &peer_hex,
                    "--idle-timeout-s",
                    "1",
                ])
                .output()
                .map_err(|e| format!("run srx-mesh symlink staging: {e}"))?;
            assert!(!sym_out.status.success());
        }
        let output = Command::new(bin_path)
            .args([
                "--store-dir",
                &store_dir.to_string_lossy(),
                "--data-dir",
                &data_dir.to_string_lossy(),
                "--staging-dir",
                &staging_dir.to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--allow-peer",
                &peer_hex,
                "--enable-tensor",
                "--idle-timeout-s",
                "2",
            ])
            .output()
            .map_err(|e| format!("run srx-mesh tensor: {e}"))?;
        assert!(
            output.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let line = String::from_utf8_lossy(&output.stdout);
        let parsed: serde_json::Value =
            serde_json::from_str(line.trim()).map_err(|e| format!("parse stdout json: {e}"))?;
        assert_eq!(parsed["alpn"], "sharbh/mesh/1");
        assert_eq!(parsed["tensor_alpn"], "sharbh/tensor/1");
        assert_eq!(parsed["allowed_peer_count"].as_u64(), Some(1));

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn daemon_bridge_handler_forwards_try_reserve_heartbeat_and_cancel_over_worker_uds()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::DaemonBridgeMeshFrameHandler;
        use srx_proto::{
            FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
            SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
        };
        use std::os::unix::net::UnixListener;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let root = unique_temp_dir("bridge-uds")?;
        let donor_dir = root.join("donor");
        let client_dir = root.join("client");
        // Keep Unix socket path under macOS SUN_LEN (104 bytes).
        let short_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-mb-{}-{short_nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let worker_sock = sock_dir.join("w.sock");

        let listener = UnixListener::bind(&worker_sock)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let reserve_hits = Arc::new(AtomicUsize::new(0));
        let hb_hits = Arc::new(AtomicUsize::new(0));
        let cancel_hits = Arc::new(AtomicUsize::new(0));
        let r_bg = Arc::clone(&reserve_hits);
        let h_bg = Arc::clone(&hb_hits);
        let c_bg = Arc::clone(&cancel_hits);

        let server = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                let mut rx = StreamSeqTracker::new();
                let Ok((_, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                    continue;
                };
                if hello.kind != KIND_CLIENT_HELLO {
                    continue;
                }
                let mut sh_bytes = Vec::with_capacity(36);
                sh_bytes.extend_from_slice(&[1u8, 0u8]);
                sh_bytes.extend_from_slice(&[9u8; 32]);
                sh_bytes.extend_from_slice(&[0u8, 0u8]);
                let sh = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: KIND_SERVER_HELLO,
                    body_bytes: sh_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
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
                let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                    continue;
                };
                let body = match req.kind {
                    rpc_kind::CMD_MESH_TRY_RESERVE => {
                        let parsed: TryReserveReq = match serde_json::from_slice(&req.body_bytes) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        r_bg.fetch_add(1, Ordering::AcqRel);
                        serde_json::to_vec(&TryReserveResp {
                            lease_id: parsed.lease_id,
                            granted: true,
                            hold_reason: None,
                            cooldown_remaining_ms: 0,
                        })
                        .unwrap_or_default()
                    }
                    rpc_kind::CMD_MESH_HEARTBEAT => {
                        h_bg.fetch_add(1, Ordering::AcqRel);
                        br#"{"acked":true,"ttl_ms":15000}"#.to_vec()
                    }
                    rpc_kind::CMD_MESH_CANCEL_LEASE => {
                        c_bg.fetch_add(1, Ordering::AcqRel);
                        br#"{"cancelled":true}"#.to_vec()
                    }
                    _ => br#"{}"#.to_vec(),
                };
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes: body,
                    ext_bytes: Vec::new(),
                };
                let _ = write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
                    FrameFlags::empty(),
                    1,
                    &resp,
                    false,
                );
            }
        });

        let client = IrohBlobNode::start(&client_dir).await?;
        let mut allow = BTreeSet::new();
        allow.insert(*client.endpoint_id().as_bytes());
        let leases = Arc::new(MeshLeaseTracker::new());
        let ledger = RelayUsageLedger::with_caps(root.join("relay.json"), 1024, 2048);
        let bridge = DaemonBridgeMeshFrameHandler::new(worker_sock.clone(), Some(ledger), false);
        let handler = MeshProtocolHandler::new(leases.clone(), Some(allow), Arc::new(bridge));
        let donor = IrohBlobNode::start_with_mesh(&donor_dir, handler, RelayMode::Disabled).await?;

        let conn = client.connect_mesh(donor.endpoint_addr()).await?;
        let lease_id = [0x77u8; 16];

        // 1. TryReserve forwarded over SocketPlane::Worker.
        let reserve_req = TryReserveReq {
            lease_id,
            peer_device_id: [0x88u8; 16],
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 4096,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        };
        let (mut s, mut r) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::TryReserve,
                flags: 0,
                payload: serde_json::to_vec(&reserve_req)?,
            },
        )
        .await?;
        let _ = s.finish();
        let resp_frame = read_mesh_frame(&mut r).await?;
        let reserve_resp: TryReserveResp = serde_json::from_slice(&resp_frame.payload)?;
        assert!(reserve_resp.granted);
        assert!(leases.is_active(lease_id));
        assert_eq!(reserve_hits.load(Ordering::Acquire), 1);

        // 2. Heartbeat forwarded over SocketPlane::Worker.
        let (mut s, mut r) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::Heartbeat,
                flags: 0,
                payload: lease_id.to_vec(),
            },
        )
        .await?;
        let _ = s.finish();
        let hb_resp = read_mesh_frame(&mut r).await?;
        assert_eq!(hb_resp.flags, 1);
        assert_eq!(hb_hits.load(Ordering::Acquire), 1);

        // 2b. Bridge rejects LeaseOrigin::Local and cross-peer Heartbeat/Cancel without hitting UDS.
        {
            use srx_collab::compute::MeshFrameHandler;
            let direct_ledger =
                RelayUsageLedger::with_caps(root.join("direct-relay.json"), 1024, 2048);
            let direct_bridge =
                DaemonBridgeMeshFrameHandler::new(worker_sock.clone(), Some(direct_ledger), false);
            let other_peer = [0x55u8; 32];
            let local_req = TryReserveReq {
                lease_id: [0x66u8; 16],
                peer_device_id: [0x88u8; 16],
                origin: LeaseOrigin::Local,
                cpu_rss_bytes: 1024,
                gpu_vram_bytes: 0,
                ttl_ms: 15_000,
                model_id: None,
            };
            let denied_local = direct_bridge.handle_frame(
                other_peer,
                MeshFrame {
                    kind: MeshFrameKind::TryReserve,
                    flags: 0,
                    payload: serde_json::to_vec(&local_req)?,
                },
                &leases,
            );
            let denied_resp: TryReserveResp = serde_json::from_slice(&denied_local.payload)?;
            assert!(!denied_resp.granted);
            assert_eq!(
                denied_resp.hold_reason,
                Some(srx_proto::HoldReason::PolicyDenied)
            );

            let spoof_hb = direct_bridge.handle_frame(
                other_peer,
                MeshFrame {
                    kind: MeshFrameKind::Heartbeat,
                    flags: 0,
                    payload: lease_id.to_vec(),
                },
                &leases,
            );
            assert_eq!(spoof_hb.flags, 0);

            let spoof_cancel = direct_bridge.handle_frame(
                other_peer,
                MeshFrame {
                    kind: MeshFrameKind::Cancel,
                    flags: 0,
                    payload: lease_id.to_vec(),
                },
                &leases,
            );
            assert_eq!(spoof_cancel.flags, 0);
            assert!(leases.is_active(lease_id));
            assert_eq!(reserve_hits.load(Ordering::Acquire), 1);
            assert_eq!(hb_hits.load(Ordering::Acquire), 1);
            assert_eq!(cancel_hits.load(Ordering::Acquire), 0);
        }

        // 3. Cancel forwarded over SocketPlane::Worker.
        let (mut s, mut r) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::Cancel,
                flags: 0,
                payload: lease_id.to_vec(),
            },
        )
        .await?;
        let _ = s.finish();
        let cancel_resp = read_mesh_frame(&mut r).await?;
        assert_eq!(cancel_resp.flags, 1);
        assert!(!leases.is_active(lease_id));
        assert_eq!(cancel_hits.load(Ordering::Acquire), 1);

        // 4. Oversized relay frame (> 1024 B) fails closed without hitting UDS.
        let (mut s, mut r) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::JobSubmit,
                flags: 0,
                payload: vec![0x42u8; 1025],
            },
        )
        .await?;
        let _ = s.finish();
        let cap_resp = read_mesh_frame(&mut r).await?;
        assert_eq!(cap_resp.kind, MeshFrameKind::TrailerOrAbort);
        assert!(String::from_utf8_lossy(&cap_resp.payload).contains("RelayCapExceeded"));
        assert_eq!(reserve_hits.load(Ordering::Acquire), 1);
        assert_eq!(hb_hits.load(Ordering::Acquire), 1);
        assert_eq!(cancel_hits.load(Ordering::Acquire), 1);

        stop.store(true, Ordering::Release);
        let _ = std::os::unix::net::UnixStream::connect(&worker_sock);
        let _ = server.join();
        let _ = client.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[test]
    fn pipeline_tensor_handler_validates_activation_header_and_rejects_nan_or_truncated()
    -> Result<(), String> {
        use srx_collab::compute::{
            PipelineTensorFrameHandler, TensorFrame, TensorFrameHandler, TensorFrameKind,
            validate_tensor_activation_payload,
        };

        let mut payload = Vec::with_capacity(96);
        payload.extend_from_slice(&2u32.to_le_bytes()); // seq_len = 2
        payload.extend_from_slice(&32u32.to_le_bytes()); // hidden_dim = 32
        payload.extend_from_slice(&16u16.to_le_bytes()); // group_size = 16
        payload.extend_from_slice(&1u16.to_le_bytes()); // stage_index = 1
        payload.extend_from_slice(&4u32.to_le_bytes()); // scales_count = 4
        for _ in 0..4 {
            payload.extend_from_slice(&0.25f32.to_le_bytes());
        }
        payload.resize(96, 7u8);

        let hdr = validate_tensor_activation_payload(&payload).map_err(|e| e.to_string())?;
        assert_eq!(hdr.seq_len, 2);
        assert_eq!(hdr.hidden_dim, 32);
        assert_eq!(hdr.group_size, 16);
        assert_eq!(hdr.stage_index, 1);
        assert_eq!(hdr.scales_count, 4);

        let handler = PipelineTensorFrameHandler;
        let ok = handler.handle_frame(
            [0u8; 32],
            TensorFrame {
                kind: TensorFrameKind::ActivationChunk,
                flags: 0,
                payload: payload.clone(),
            },
        );
        assert_eq!(ok.kind, TensorFrameKind::ActivationChunk);
        assert_eq!(ok.flags, 1);
        assert_eq!(ok.payload, 1u16.to_be_bytes());

        // Truncated header, length mismatch, zero scale, and NaN scale all fail closed with Abort.
        for bad in [
            payload[..10].to_vec(),
            payload[..95].to_vec(),
            {
                let mut z = payload.clone();
                z[16..20].copy_from_slice(&0.0f32.to_le_bytes());
                z
            },
            {
                let mut n = payload.clone();
                n[16..20].copy_from_slice(&f32::NAN.to_le_bytes());
                n
            },
        ] {
            assert!(validate_tensor_activation_payload(&bad).is_err());
            let resp = handler.handle_frame(
                [0u8; 32],
                TensorFrame {
                    kind: TensorFrameKind::ActivationChunk,
                    flags: 0,
                    payload: bad,
                },
            );
            assert_eq!(resp.kind, TensorFrameKind::Abort);
            assert!(String::from_utf8_lossy(&resp.payload).contains("PolicyDenied"));
        }
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn daemon_bridge_handler_forwards_capacity_probe_and_enforces_peer_lease_on_job_and_infer()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::DaemonBridgeMeshFrameHandler;
        use srx_proto::{
            FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
            SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
        };
        use std::os::unix::net::UnixListener;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let root = unique_temp_dir("bridge-uds-full")?;
        let donor_dir = root.join("donor");
        let peer_a_dir = root.join("peer-a");
        let peer_b_dir = root.join("peer-b");
        let short_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-mb2-{}-{short_nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let worker_sock = sock_dir.join("w.sock");

        let listener = UnixListener::bind(&worker_sock)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let probe_hits = Arc::new(AtomicUsize::new(0));
        let job_hits = Arc::new(AtomicUsize::new(0));
        let infer_hits = Arc::new(AtomicUsize::new(0));
        let p_bg = Arc::clone(&probe_hits);
        let j_bg = Arc::clone(&job_hits);
        let i_bg = Arc::clone(&infer_hits);

        let server = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                let mut rx = StreamSeqTracker::new();
                let Ok((_, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                    continue;
                };
                if hello.kind != KIND_CLIENT_HELLO {
                    continue;
                }
                let mut sh_bytes = Vec::with_capacity(36);
                sh_bytes.extend_from_slice(&[1u8, 0u8]);
                sh_bytes.extend_from_slice(&[9u8; 32]);
                sh_bytes.extend_from_slice(&[0u8, 0u8]);
                let sh = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: KIND_SERVER_HELLO,
                    body_bytes: sh_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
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
                let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                    continue;
                };
                let body = match req.kind {
                    rpc_kind::CMD_MESH_PROBE_PEERS => {
                        let parsed: CapacityProbeReq = match serde_json::from_slice(&req.body_bytes)
                        {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        p_bg.fetch_add(1, Ordering::AcqRel);
                        serde_json::to_vec(&CapacityProbeResp {
                            probe_id: parsed.probe_id,
                            free_ram_mib: 8192,
                            free_vram_mib: 4096,
                            gpu_backend: "metal".to_owned(),
                            donor_profile: DonorProfile::Opportunistic,
                            pressure_level: PressureLevel::Nominal,
                            cooldown_remaining_ms: 0,
                            prefix_warm: false,
                        })
                        .unwrap_or_default()
                    }
                    rpc_kind::CMD_MESH_TRY_RESERVE => {
                        let parsed: TryReserveReq = match serde_json::from_slice(&req.body_bytes) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        serde_json::to_vec(&TryReserveResp {
                            lease_id: parsed.lease_id,
                            granted: true,
                            hold_reason: None,
                            cooldown_remaining_ms: 0,
                        })
                        .unwrap_or_default()
                    }
                    rpc_kind::CMD_MESH_SUBMIT_JOB => {
                        j_bg.fetch_add(1, Ordering::AcqRel);
                        br#"{"accepted":true,"id":"job-1","peer_short_id":"aaaa"}"#.to_vec()
                    }
                    rpc_kind::CMD_MESH_STREAM_INFER => {
                        i_bg.fetch_add(1, Ordering::AcqRel);
                        br#"{"accepted":true,"id":"req-1","peer_short_id":"aaaa"}"#.to_vec()
                    }
                    rpc_kind::CMD_MESH_CANCEL_LEASE => br#"{"cancelled":true}"#.to_vec(),
                    _ => br#"{}"#.to_vec(),
                };
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes: body,
                    ext_bytes: Vec::new(),
                };
                let _ = write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
                    FrameFlags::empty(),
                    1,
                    &resp,
                    false,
                );
            }
        });

        let peer_a = IrohBlobNode::start(&peer_a_dir).await?;
        let peer_b = IrohBlobNode::start(&peer_b_dir).await?;
        let mut allow = BTreeSet::new();
        allow.insert(*peer_a.endpoint_id().as_bytes());
        allow.insert(*peer_b.endpoint_id().as_bytes());
        let leases = Arc::new(MeshLeaseTracker::new());
        let bridge = DaemonBridgeMeshFrameHandler::new(worker_sock.clone(), None, false);
        let handler = MeshProtocolHandler::new(leases.clone(), Some(allow), Arc::new(bridge));
        let donor = IrohBlobNode::start_with_mesh(&donor_dir, handler, RelayMode::Disabled).await?;

        let conn_a = peer_a.connect_mesh(donor.endpoint_addr()).await?;
        let conn_b = peer_b.connect_mesh(donor.endpoint_addr()).await?;

        // 1. CapacityProbe forwarded to CMD_MESH_PROBE_PEERS.
        let probe_id = [0x33u8; 16];
        let probe = CapacityProbeReq {
            probe_id,
            want_compute: true,
            want_infer: true,
            model_id: None,
            prefix_hash: None,
        };
        let (mut s, mut r) = conn_a.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::CapacityProbe,
                flags: 0,
                payload: serde_json::to_vec(&probe)?,
            },
        )
        .await?;
        let _ = s.finish();
        let probe_frame = read_mesh_frame(&mut r).await?;
        assert_eq!(probe_frame.kind, MeshFrameKind::CapacityProbe);
        assert_eq!(probe_frame.flags, 1);
        let probe_resp: CapacityProbeResp = serde_json::from_slice(&probe_frame.payload)?;
        assert_eq!(probe_resp.probe_id, probe_id);
        assert_eq!(probe_resp.free_ram_mib, 8192);
        assert_eq!(probe_hits.load(Ordering::Acquire), 1);

        // 2. JobSubmit and InferStream with unreserved lease_id fail closed before UDS.
        let lease_id = [0x99u8; 16];
        let job_payload = serde_json::to_vec(&serde_json::json!({
            "job_id": "job-1",
            "lease_id": lease_id,
        }))?;
        let infer_payload = serde_json::to_vec(&serde_json::json!({
            "request_id": "req-1",
            "lease_id": lease_id,
        }))?;
        for (kind, payload) in [
            (MeshFrameKind::JobSubmit, &job_payload),
            (MeshFrameKind::InferStream, &infer_payload),
        ] {
            let (mut s, mut r) = conn_a.open_bi().await?;
            write_mesh_frame(
                &mut s,
                &MeshFrame {
                    kind,
                    flags: 0,
                    payload: payload.clone(),
                },
            )
            .await?;
            let _ = s.finish();
            let resp = read_mesh_frame(&mut r).await?;
            assert_eq!(resp.kind, MeshFrameKind::TrailerOrAbort);
            assert!(String::from_utf8_lossy(&resp.payload).contains("PolicyDenied"));
        }
        assert_eq!(job_hits.load(Ordering::Acquire), 0);
        assert_eq!(infer_hits.load(Ordering::Acquire), 0);

        // 3. Reserve lease for peer_a, then JobSubmit and InferStream succeed.
        let reserve_req = TryReserveReq {
            lease_id,
            peer_device_id: [0xAAu8; 16],
            origin: LeaseOrigin::PersonalMesh,
            cpu_rss_bytes: 4096,
            gpu_vram_bytes: 0,
            ttl_ms: 15_000,
            model_id: None,
        };
        let (mut s, mut r) = conn_a.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::TryReserve,
                flags: 0,
                payload: serde_json::to_vec(&reserve_req)?,
            },
        )
        .await?;
        let _ = s.finish();
        let reserve_frame = read_mesh_frame(&mut r).await?;
        let reserve_resp: TryReserveResp = serde_json::from_slice(&reserve_frame.payload)?;
        assert!(reserve_resp.granted);

        for (kind, payload) in [
            (MeshFrameKind::JobSubmit, &job_payload),
            (MeshFrameKind::InferStream, &infer_payload),
        ] {
            let (mut s, mut r) = conn_a.open_bi().await?;
            write_mesh_frame(
                &mut s,
                &MeshFrame {
                    kind,
                    flags: 0,
                    payload: payload.clone(),
                },
            )
            .await?;
            let _ = s.finish();
            let resp = read_mesh_frame(&mut r).await?;
            assert_eq!(resp.kind, kind);
            assert_eq!(resp.flags, 1);
            let parsed: serde_json::Value = serde_json::from_slice(&resp.payload)?;
            assert_eq!(parsed["accepted"], true);
        }
        assert_eq!(job_hits.load(Ordering::Acquire), 1);
        assert_eq!(infer_hits.load(Ordering::Acquire), 1);

        // 4. peer_b cannot hijack peer_a's lease_id for JobSubmit or InferStream.
        for (kind, payload) in [
            (MeshFrameKind::JobSubmit, &job_payload),
            (MeshFrameKind::InferStream, &infer_payload),
        ] {
            let (mut s, mut r) = conn_b.open_bi().await?;
            write_mesh_frame(
                &mut s,
                &MeshFrame {
                    kind,
                    flags: 0,
                    payload: payload.clone(),
                },
            )
            .await?;
            let _ = s.finish();
            let resp = read_mesh_frame(&mut r).await?;
            assert_eq!(resp.kind, MeshFrameKind::TrailerOrAbort);
            assert!(String::from_utf8_lossy(&resp.payload).contains("PolicyDenied"));
        }
        assert_eq!(job_hits.load(Ordering::Acquire), 1);
        assert_eq!(infer_hits.load(Ordering::Acquire), 1);

        // 5. Cancel lease, then peer_a JobSubmit fails closed with zero extra UDS hits.
        let (mut s, mut r) = conn_a.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::Cancel,
                flags: 0,
                payload: lease_id.to_vec(),
            },
        )
        .await?;
        let _ = s.finish();
        let cancel_resp = read_mesh_frame(&mut r).await?;
        assert_eq!(cancel_resp.flags, 1);

        let (mut s, mut r) = conn_a.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::JobSubmit,
                flags: 0,
                payload: job_payload,
            },
        )
        .await?;
        let _ = s.finish();
        let after_cancel = read_mesh_frame(&mut r).await?;
        assert_eq!(after_cancel.kind, MeshFrameKind::TrailerOrAbort);
        assert!(String::from_utf8_lossy(&after_cancel.payload).contains("PolicyDenied"));
        assert_eq!(job_hits.load(Ordering::Acquire), 1);

        stop.store(true, Ordering::Release);
        let _ = std::os::unix::net::UnixStream::connect(&worker_sock);
        let _ = server.join();
        let _ = peer_a.shutdown().await;
        let _ = peer_b.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn stage_worker_bridge_forwards_stage_init_and_activation_over_tensor_uds()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::{
            StageWorkerBridgeTensorFrameHandler, TENSOR_HEADER_LEN, TensorFrame, TensorFrameKind,
            TensorProtocolHandler, encode_tensor_frame, send_tensor_activation,
            send_tensor_stage_init,
        };
        use srx_proto::PipelineStagePlan;
        use std::io::{Read, Write};
        use std::os::unix::net::UnixListener;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let root = unique_temp_dir("tensor-bridge")?;
        let donor_dir = root.join("donor");
        let client_dir = root.join("client");
        let short_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-tb-{}-{short_nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let tensor_sock = sock_dir.join("t.sock");

        let listener = UnixListener::bind(&tensor_sock)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let init_hits = Arc::new(AtomicUsize::new(0));
        let act_hits = Arc::new(AtomicUsize::new(0));
        let i_bg = Arc::clone(&init_hits);
        let a_bg = Arc::clone(&act_hits);

        let server = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                let mut hdr = [0u8; TENSOR_HEADER_LEN];
                if stream.read_exact(&mut hdr).is_err() {
                    continue;
                }
                let kind = hdr[5];
                let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                let mut payload = vec![0u8; len];
                if stream.read_exact(&mut payload).is_err() {
                    continue;
                }
                let resp = match kind {
                    0x00 => {
                        i_bg.fetch_add(1, Ordering::AcqRel);
                        TensorFrame {
                            kind: TensorFrameKind::StageInit,
                            flags: 1,
                            payload,
                        }
                    }
                    0x01 => {
                        a_bg.fetch_add(1, Ordering::AcqRel);
                        let mut logits = Vec::with_capacity(24);
                        logits.extend_from_slice(&1u16.to_le_bytes());
                        logits.extend_from_slice(&4u32.to_le_bytes());
                        logits.extend_from_slice(&0u16.to_le_bytes());
                        for val in [0.5f32, -1.0, 2.25, 0.0] {
                            logits.extend_from_slice(&val.to_le_bytes());
                        }
                        TensorFrame {
                            kind: TensorFrameKind::FinalLogits,
                            flags: 1,
                            payload: logits,
                        }
                    }
                    _ => continue,
                };
                if let Ok(wire) = encode_tensor_frame(&resp) {
                    let _ = stream.write_all(&wire);
                    let _ = stream.flush();
                }
            }
        });

        let client = IrohBlobNode::start(&client_dir).await?;
        let mut allow = BTreeSet::new();
        allow.insert(*client.endpoint_id().as_bytes());
        let leases = Arc::new(MeshLeaseTracker::new());
        let mesh_handler = MeshProtocolHandler::new(
            leases,
            Some(allow.clone()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let tensor_handler = TensorProtocolHandler::new(
            allow,
            Arc::new(StageWorkerBridgeTensorFrameHandler::new(
                tensor_sock.clone(),
            )),
        );
        let donor = IrohBlobNode::start_with_mesh_and_tensor(
            &donor_dir,
            mesh_handler,
            tensor_handler,
            RelayMode::Disabled,
        )
        .await?;

        let conn = client.connect_tensor(donor.endpoint_addr()).await?;
        let plan = PipelineStagePlan {
            stage_index: 1,
            stage_count: 2,
            start_layer: 1,
            end_layer: 2,
            owns_embedding: false,
            owns_lm_head: true,
        };
        let echoed = send_tensor_stage_init(&conn, &plan).await?;
        assert_eq!(echoed, plan);
        assert_eq!(init_hits.load(Ordering::Acquire), 1);

        let mut act = Vec::with_capacity(96);
        act.extend_from_slice(&2u32.to_le_bytes());
        act.extend_from_slice(&32u32.to_le_bytes());
        act.extend_from_slice(&16u16.to_le_bytes());
        act.extend_from_slice(&0u16.to_le_bytes());
        act.extend_from_slice(&4u32.to_le_bytes());
        for _ in 0..4 {
            act.extend_from_slice(&0.25f32.to_le_bytes());
        }
        act.resize(96, 3u8);
        let reply = send_tensor_activation(&conn, act.clone()).await?;
        assert_eq!(reply.kind, TensorFrameKind::FinalLogits);
        assert_eq!(reply.flags, 1);
        assert_eq!(reply.payload.len(), 24);
        assert_eq!(act_hits.load(Ordering::Acquire), 1);

        // NaN scale rejected before hitting UDS.
        let mut bad_act = act;
        bad_act[16..20].copy_from_slice(&f32::NAN.to_le_bytes());
        let direct = StageWorkerBridgeTensorFrameHandler::new(tensor_sock.clone());
        {
            use srx_collab::compute::TensorFrameHandler;
            let abort = direct.handle_frame(
                [0u8; 32],
                TensorFrame {
                    kind: TensorFrameKind::ActivationChunk,
                    flags: 0,
                    payload: bad_act,
                },
            );
            assert_eq!(abort.kind, TensorFrameKind::Abort);
        }
        assert_eq!(act_hits.load(Ordering::Acquire), 1);

        // CLI rejects --tensor-sock without --enable-tensor.
        let bin_path = env!("CARGO_BIN_EXE_srx-mesh");
        let bad_cli = Command::new(bin_path)
            .args([
                "--store-dir",
                &root.join("s").to_string_lossy(),
                "--data-dir",
                &root.join("d").to_string_lossy(),
                "--staging-dir",
                &root.join("g").to_string_lossy(),
                "--tensor-sock",
                &tensor_sock.to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
            ])
            .output()?;
        assert!(!bad_cli.status.success());

        stop.store(true, Ordering::Release);
        let _ = std::os::unix::net::UnixStream::connect(&tensor_sock);
        let _ = server.join();
        let _ = client.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn tensor_proxy_uds_bridges_local_srxt_to_remote_iroh_quic_stage_worker()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::{
            StageWorkerBridgeTensorFrameHandler, TensorFrame, TensorFrameKind,
            TensorProtocolHandler, bind_tensor_proxy_uds, decode_tensor_frame, encode_tensor_frame,
            serve_tensor_proxy_listener,
        };
        use srx_collab::iroh::load_or_create_mesh_secret_key;
        use srx_proto::PipelineStagePlan;
        use std::io::{Read, Write};
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::sync::atomic::{AtomicBool, Ordering};

        let root = unique_temp_dir("tproxy")?;
        let donor_dir = root.join("donor");
        let coord_dir = root.join("coord");

        // Persistent node key round-trip & symlink rejection.
        let k1 = load_or_create_mesh_secret_key(&donor_dir)?;
        let k2 = load_or_create_mesh_secret_key(&donor_dir)?;
        assert_eq!(k1.public(), k2.public());
        let sym_key_dir = root.join("sym-store");
        fs::create_dir_all(&sym_key_dir)?;
        std::os::unix::fs::symlink(
            donor_dir.join("mesh_node.key"),
            sym_key_dir.join("mesh_node.key"),
        )?;
        assert!(load_or_create_mesh_secret_key(&sym_key_dir).is_err());

        // srx-mesh --print-endpoint-id matches persistent key.
        let bin_path = env!("CARGO_BIN_EXE_srx-mesh");
        let id_out = Command::new(bin_path)
            .args(["--print-endpoint-id", "--store-dir"])
            .arg(&donor_dir)
            .output()?;
        assert!(id_out.status.success());
        let id_json: serde_json::Value = serde_json::from_slice(&id_out.stdout)?;
        assert_eq!(
            id_json["endpoint_id"].as_str(),
            Some(k1.public().to_string().as_str())
        );

        // Short /tmp dir for macOS 104-byte SUN_LEN.
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-tp-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let stage_sock = sock_dir.join("stage.sock");
        let proxy_sock = sock_dir.join("proxy.sock");

        let listener = UnixListener::bind(&stage_sock)?;
        let stop_stage = Arc::new(AtomicBool::new(false));
        let stop_stage_srv = Arc::clone(&stop_stage);
        let stage_thread = std::thread::spawn(move || {
            let mut hdr = [0u8; 12];
            while !stop_stage_srv.load(Ordering::Acquire) {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                if stop_stage_srv.load(Ordering::Acquire) {
                    break;
                }
                if stream.read_exact(&mut hdr).is_err() {
                    continue;
                }
                let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                let mut payload = vec![0u8; len];
                if stream.read_exact(&mut payload).is_err() {
                    continue;
                }
                let kind = hdr[5];
                let resp = if kind == TensorFrameKind::StageInit as u8 {
                    TensorFrame {
                        kind: TensorFrameKind::StageInit,
                        flags: 1,
                        payload,
                    }
                } else {
                    TensorFrame {
                        kind: TensorFrameKind::FinalLogits,
                        flags: 1,
                        payload: vec![0u8; 24],
                    }
                };
                if let Ok(wire) = encode_tensor_frame(&resp) {
                    let _ = stream.write_all(&wire);
                    let _ = stream.flush();
                }
            }
        });

        let coord_key = load_or_create_mesh_secret_key(&coord_dir)?;
        let mut donor_allow = BTreeSet::new();
        donor_allow.insert(*coord_key.public().as_bytes());
        let donor_mesh = MeshProtocolHandler::new(
            Arc::new(MeshLeaseTracker::new()),
            Some(donor_allow.clone()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let donor_tensor = TensorProtocolHandler::new(
            donor_allow,
            Arc::new(StageWorkerBridgeTensorFrameHandler::new(stage_sock.clone())),
        );
        let donor = IrohBlobNode::start_with_mesh_and_tensor(
            &donor_dir,
            donor_mesh,
            donor_tensor,
            RelayMode::Disabled,
        )
        .await?;

        let mut coord_allow = BTreeSet::new();
        coord_allow.insert(*donor.endpoint_id().as_bytes());
        let coord_mesh = MeshProtocolHandler::new(
            Arc::new(MeshLeaseTracker::new()),
            Some(coord_allow.clone()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let coord_tensor = TensorProtocolHandler::new(
            coord_allow,
            Arc::new(StageWorkerBridgeTensorFrameHandler::new(stage_sock.clone())),
        );
        let coord = Arc::new(
            IrohBlobNode::start_with_mesh_and_tensor(
                &coord_dir,
                coord_mesh,
                coord_tensor,
                RelayMode::Disabled,
            )
            .await?,
        );

        let proxy_listener = bind_tensor_proxy_uds(&proxy_sock)?;
        let proxy_shutdown = Arc::new(AtomicBool::new(false));
        let proxy_task = tokio::spawn(serve_tensor_proxy_listener(
            proxy_listener,
            proxy_sock.clone(),
            Arc::clone(&coord),
            donor.endpoint_addr(),
            Arc::clone(&proxy_shutdown),
        ));

        let plan = PipelineStagePlan {
            stage_index: 1,
            stage_count: 2,
            start_layer: 1,
            end_layer: 2,
            owns_embedding: false,
            owns_lm_head: true,
        };
        let mut act = Vec::with_capacity(96);
        act.extend_from_slice(&2u32.to_le_bytes());
        act.extend_from_slice(&32u32.to_le_bytes());
        act.extend_from_slice(&16u16.to_le_bytes());
        act.extend_from_slice(&0u16.to_le_bytes());
        act.extend_from_slice(&4u32.to_le_bytes());
        for _ in 0..4 {
            act.extend_from_slice(&0.25f32.to_le_bytes());
        }
        act.resize(96, 3u8);

        let proxy_sock_c = proxy_sock.clone();
        let plan_json = serde_json::to_vec(&plan)?;
        let (init_resp, act_resp) = tokio::task::spawn_blocking(move || -> Result<_, String> {
            let call = |frame: &TensorFrame| -> Result<TensorFrame, String> {
                let mut stream = UnixStream::connect(&proxy_sock_c).map_err(|e| e.to_string())?;
                let wire = encode_tensor_frame(frame).map_err(|e| e.to_string())?;
                stream.write_all(&wire).map_err(|e| e.to_string())?;
                stream.flush().map_err(|e| e.to_string())?;
                let mut hdr = [0u8; 12];
                stream.read_exact(&mut hdr).map_err(|e| e.to_string())?;
                let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                let mut full = Vec::with_capacity(12 + len);
                full.extend_from_slice(&hdr);
                let mut body = vec![0u8; len];
                stream.read_exact(&mut body).map_err(|e| e.to_string())?;
                full.extend_from_slice(&body);
                decode_tensor_frame(&full).map_err(|e| e.to_string())
            };
            let init = call(&TensorFrame {
                kind: TensorFrameKind::StageInit,
                flags: 0,
                payload: plan_json,
            })?;
            let act_r = call(&TensorFrame {
                kind: TensorFrameKind::ActivationChunk,
                flags: 0,
                payload: act,
            })?;
            Ok((init, act_r))
        })
        .await??;

        assert_eq!(init_resp.kind, TensorFrameKind::StageInit);
        assert_eq!(init_resp.flags, 1);
        assert_eq!(
            serde_json::from_slice::<PipelineStagePlan>(&init_resp.payload)?,
            plan
        );
        assert_eq!(act_resp.kind, TensorFrameKind::FinalLogits);
        assert_eq!(act_resp.flags, 1);
        assert_eq!(act_resp.payload.len(), 24);

        // CLI fail-closed checks for proxy flags.
        let addr_file = root.join("donor_addr.json");
        fs::write(&addr_file, serde_json::to_vec(&donor.endpoint_addr())?)?;
        let missing_pair = Command::new(bin_path)
            .args([
                "--store-dir",
                &coord_dir.to_string_lossy(),
                "--data-dir",
                &root.join("d").to_string_lossy(),
                "--staging-dir",
                &root.join("g").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--tensor-proxy-sock",
                &proxy_sock.to_string_lossy(),
            ])
            .output()?;
        assert!(!missing_pair.status.success());

        let missing_tensor_flag = Command::new(bin_path)
            .args([
                "--store-dir",
                &coord_dir.to_string_lossy(),
                "--data-dir",
                &root.join("d").to_string_lossy(),
                "--staging-dir",
                &root.join("g").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--tensor-proxy-sock",
                &proxy_sock.to_string_lossy(),
                "--tensor-peer-addr-file",
                &addr_file.to_string_lossy(),
            ])
            .output()?;
        assert!(!missing_tensor_flag.status.success());

        let unallowed_peer = Command::new(bin_path)
            .args([
                "--store-dir",
                &coord_dir.to_string_lossy(),
                "--data-dir",
                &root.join("d").to_string_lossy(),
                "--staging-dir",
                &root.join("g").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--tensor-proxy-sock",
                &sock_dir.join("proxy2.sock").to_string_lossy(),
                "--tensor-peer-addr-file",
                &addr_file.to_string_lossy(),
            ])
            .output()?;
        assert!(!unallowed_peer.status.success());

        proxy_shutdown.store(true, Ordering::Release);
        let _ = proxy_task.await;
        stop_stage.store(true, Ordering::Release);
        let _ = UnixStream::connect(&stage_sock);
        let _ = stage_thread.join();
        if let Ok(owned) = Arc::try_unwrap(coord) {
            let _ = owned.shutdown().await;
        }
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn multi_proxy_cli_validates_flags_and_binds_multiple_stage_sockets()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::iroh::load_or_create_mesh_secret_key;
        use std::io::{BufRead, BufReader};
        use std::os::unix::fs::PermissionsExt;
        use std::process::{Child, Stdio};

        struct ChildGuard(Option<Child>);
        impl Drop for ChildGuard {
            fn drop(&mut self) {
                if let Some(mut child) = self.0.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }

        let root = unique_temp_dir("mproxy")?;
        let d1_dir = root.join("d1");
        let d2_dir = root.join("d2");
        let c_dir = root.join("coord");
        let d1_key = load_or_create_mesh_secret_key(&d1_dir)?;
        let d2_key = load_or_create_mesh_secret_key(&d2_dir)?;
        let d1_id = d1_key.public().to_string();
        let d2_id = d2_key.public().to_string();

        let addr1 = root.join("addr1.json");
        let addr2 = root.join("addr2.json");
        fs::write(
            &addr1,
            serde_json::to_vec(&serde_json::json!({ "id": d1_id, "addrs": [] }))?,
        )?;
        fs::write(
            &addr2,
            serde_json::to_vec(&serde_json::json!({ "id": d2_id, "addrs": [] }))?,
        )?;

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() % 1_000_000_000);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-mp-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let p1 = sock_dir.join("p1.sock");
        let p2 = sock_dir.join("p2.sock");
        let bin = env!("CARGO_BIN_EXE_srx-mesh");

        // 1. Missing '=' rejected.
        let bad_fmt = Command::new(bin)
            .args([
                "--store-dir",
                &c_dir.to_string_lossy(),
                "--data-dir",
                &root.join("cd").to_string_lossy(),
                "--staging-dir",
                &root.join("cg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--tensor-proxy",
                "/tmp/no-equals",
            ])
            .output()?;
        assert!(!bad_fmt.status.success());

        // 2. Duplicate proxy socket rejected.
        let dup_sock = Command::new(bin)
            .args([
                "--store-dir",
                &c_dir.to_string_lossy(),
                "--data-dir",
                &root.join("cd").to_string_lossy(),
                "--staging-dir",
                &root.join("cg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--allow-peer",
                &d1_id,
                "--allow-peer",
                &d2_id,
                "--tensor-proxy",
                &format!("{}={}", p1.display(), addr1.display()),
                "--tensor-proxy",
                &format!("{}={}", p1.display(), addr2.display()),
            ])
            .output()?;
        assert!(!dup_sock.status.success());

        // 3. Missing --enable-tensor rejected.
        let no_tensor = Command::new(bin)
            .args([
                "--store-dir",
                &c_dir.to_string_lossy(),
                "--data-dir",
                &root.join("cd").to_string_lossy(),
                "--staging-dir",
                &root.join("cg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--allow-peer",
                &d1_id,
                "--tensor-proxy",
                &format!("{}={}", p1.display(), addr1.display()),
            ])
            .output()?;
        assert!(!no_tensor.status.success());

        // 4. Second peer absent from --allow-peer rejected.
        let missing_allow = Command::new(bin)
            .args([
                "--store-dir",
                &c_dir.to_string_lossy(),
                "--data-dir",
                &root.join("cd").to_string_lossy(),
                "--staging-dir",
                &root.join("cg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--allow-peer",
                &d1_id,
                "--tensor-proxy",
                &format!("{}={}", p1.display(), addr1.display()),
                "--tensor-proxy",
                &format!("{}={}", p2.display(), addr2.display()),
            ])
            .output()?;
        assert!(!missing_allow.status.success());

        // 5. Valid 2-proxy spawn binds both 0o600 sockets on one endpoint.
        let mut child = Command::new(bin)
            .args([
                "--store-dir",
                &c_dir.to_string_lossy(),
                "--data-dir",
                &root.join("cd").to_string_lossy(),
                "--staging-dir",
                &root.join("cg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--enable-tensor",
                "--allow-peer",
                &d1_id,
                "--allow-peer",
                &d2_id,
                "--tensor-proxy",
                &format!("{}={}", p1.display(), addr1.display()),
                "--tensor-proxy",
                &format!("{}={}", p2.display(), addr2.display()),
                "--idle-timeout-s",
                "5",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdout = child.stdout.take().ok_or("missing srx-mesh stdout")?;
        let _guard = ChildGuard(Some(child));

        let mut line = String::new();
        BufReader::new(stdout).read_line(&mut line)?;
        let ready: serde_json::Value = serde_json::from_str(line.trim())?;
        let socks = ready["tensor_proxy_socks"]
            .as_array()
            .ok_or("missing tensor_proxy_socks array")?;
        assert_eq!(socks.len(), 2);
        assert_eq!(socks[0].as_str(), Some(p1.to_string_lossy().as_ref()));
        assert_eq!(socks[1].as_str(), Some(p2.to_string_lossy().as_ref()));
        assert_eq!(fs::metadata(&p1)?.permissions().mode() & 0o777, 0o600);
        assert_eq!(fs::metadata(&p2)?.permissions().mode() & 0o777, 0o600);

        drop(_guard);
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn spec_draft_verify_bridge_and_proxy_over_live_iroh_quic()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::{
            MESH_HEADER_LEN, MeshFrame, MeshProtocolHandler, SPEC_FLAG_FRONTIER_SYNC, SPEC_FLAG_OK,
            SPEC_FLAG_VERIFY_GREEDY, SpecBridgeMeshFrameHandler, bind_spec_proxy_uds,
            encode_mesh_frame, send_spec_draft_verify, serve_spec_proxy_listener,
        };
        use srx_proto::{
            HoldReason, MAX_SPEC_DRAFT_FRAME_BYTES, SpecDraftBatchReq, SpecVerifyBatchResp,
            TokenFrontierSnapshot,
        };
        use std::io::{Read, Write};
        use std::os::unix::fs::PermissionsExt;
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::process::Command;
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

        let root = unique_temp_dir("spec-quic-bridge")?;
        let donor_dir = root.join("donor");
        let coord_dir = root.join("coord");
        let short_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-spq-{}-{short_nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let spec_sock = sock_dir.join("v.sock");
        let proxy_sock = sock_dir.join("p.sock");
        let sym_sock = sock_dir.join("sym.sock");
        std::os::unix::fs::symlink(&spec_sock, &sym_sock)?;

        // 1. CLI rejects symlink --spec-sock fail-closed.
        let bin = env!("CARGO_BIN_EXE_srx-mesh");
        let bad_sym = Command::new(bin)
            .args([
                "--store-dir",
                &donor_dir.to_string_lossy(),
                "--data-dir",
                &root.join("dd").to_string_lossy(),
                "--staging-dir",
                &root.join("dg").to_string_lossy(),
                "--egress",
                "lan-vpn-mesh",
                "--spec-sock",
                &sym_sock.to_string_lossy(),
            ])
            .output()?;
        assert!(!bad_sym.status.success());

        // 2. Mock 0o600 SRXM SpecDraftVerify UDS server.
        let listener = UnixListener::bind(&spec_sock)?;
        fs::set_permissions(&spec_sock, fs::Permissions::from_mode(0o600))?;
        let hits = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let hits_bg = Arc::clone(&hits);
        let stop_bg = Arc::clone(&stop);

        let server = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let mut hdr = [0u8; MESH_HEADER_LEN];
                if stream.read_exact(&mut hdr).is_err() {
                    continue;
                }
                let flags = u16::from_be_bytes([hdr[6], hdr[7]]);
                let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                if len > MAX_SPEC_DRAFT_FRAME_BYTES {
                    continue;
                }
                let mut payload = vec![0u8; len];
                if stream.read_exact(&mut payload).is_err() {
                    continue;
                }
                hits_bg.fetch_add(1, Ordering::AcqRel);
                let resp = if flags == SPEC_FLAG_FRONTIER_SYNC {
                    let Ok(snap) = serde_json::from_slice::<TokenFrontierSnapshot>(&payload) else {
                        continue;
                    };
                    SpecVerifyBatchResp {
                        session_id: snap.session_id,
                        round_seq: 0,
                        accepted_count: 0,
                        bonus_token: snap.prompt_tokens.last().copied(),
                        hold_reason: None,
                    }
                } else {
                    let Ok(req) = serde_json::from_slice::<SpecDraftBatchReq>(&payload) else {
                        continue;
                    };
                    SpecVerifyBatchResp {
                        session_id: req.session_id,
                        round_seq: req.round_seq,
                        accepted_count: u16::try_from(req.draft_tokens.len()).unwrap_or(0),
                        bonus_token: Some(7),
                        hold_reason: None,
                    }
                };
                let Ok(resp_bytes) = serde_json::to_vec(&resp) else {
                    continue;
                };
                let Ok(wire) = encode_mesh_frame(&MeshFrame {
                    kind: MeshFrameKind::SpecDraftVerify,
                    flags: SPEC_FLAG_OK,
                    payload: resp_bytes,
                }) else {
                    continue;
                };
                let _ = stream.write_all(&wire);
                let _ = stream.flush();
            }
        });

        // 3. Spin up paired donor + coordinator iroh nodes and spec proxy.
        let coord_leases = Arc::new(MeshLeaseTracker::new());
        let coord_handler = MeshProtocolHandler::new(
            coord_leases,
            Some(BTreeSet::new()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let coord_node = Arc::new(
            IrohBlobNode::start_with_mesh(&coord_dir, coord_handler, iroh::RelayMode::Disabled)
                .await?,
        );
        let mut allow = BTreeSet::new();
        allow.insert(*coord_node.endpoint_id().as_bytes());
        let donor_leases = Arc::new(MeshLeaseTracker::new());
        let donor_handler = MeshProtocolHandler::new(
            donor_leases,
            Some(allow),
            Arc::new(SpecBridgeMeshFrameHandler::new(
                spec_sock.clone(),
                None,
                false,
            )),
        );
        let donor_node =
            IrohBlobNode::start_with_mesh(&donor_dir, donor_handler, iroh::RelayMode::Disabled)
                .await?;
        let donor_addr = donor_node.endpoint_addr();

        // 4. Direct QUIC roundtrip via send_spec_draft_verify.
        let conn = coord_node.connect_mesh(donor_addr.clone()).await?;
        let session_id = [0x33u8; 16];
        let tok_sha = [0x44u8; 32];
        let sync_bytes = serde_json::to_vec(&TokenFrontierSnapshot {
            session_id,
            tokenizer_sha256: tok_sha,
            prompt_tokens: vec![1, 2, 3],
            emitted_tokens: Vec::new(),
        })?;
        let init_resp = send_spec_draft_verify(&conn, SPEC_FLAG_FRONTIER_SYNC, sync_bytes).await?;
        assert_eq!(init_resp.session_id, session_id);
        assert_eq!(init_resp.bonus_token, Some(3));
        assert_eq!(init_resp.hold_reason, None);

        let verify_bytes = serde_json::to_vec(&SpecDraftBatchReq {
            session_id,
            round_seq: 1,
            tokenizer_sha256: tok_sha,
            prefix_len: 2,
            draft_tokens: vec![4, 5],
            draft_probs_bps: vec![9_000, 8_000],
        })?;
        let v_resp = send_spec_draft_verify(&conn, SPEC_FLAG_VERIFY_GREEDY, verify_bytes).await?;
        assert_eq!(v_resp.accepted_count, 2);
        assert_eq!(v_resp.bonus_token, Some(7));
        assert_eq!(v_resp.hold_reason, None);
        assert_eq!(hits.load(Ordering::Acquire), 2);

        // 5. Malformed and oversize frames fail closed without touching UDS.
        assert!(
            send_spec_draft_verify(&conn, SPEC_FLAG_VERIFY_GREEDY, b"{bad".to_vec())
                .await
                .is_err()
        );
        assert!(
            send_spec_draft_verify(
                &conn,
                SPEC_FLAG_VERIFY_GREEDY,
                vec![b'a'; MAX_SPEC_DRAFT_FRAME_BYTES + 1]
            )
            .await
            .is_err()
        );
        let (mut s, mut r) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s,
            &MeshFrame {
                kind: MeshFrameKind::SpecDraftVerify,
                flags: SPEC_FLAG_VERIFY_GREEDY,
                payload: b"{bad".to_vec(),
            },
        )
        .await?;
        let _ = s.finish();
        let bad_resp_frame = read_mesh_frame(&mut r).await?;
        let bad_resp: SpecVerifyBatchResp = serde_json::from_slice(&bad_resp_frame.payload)?;
        assert_eq!(bad_resp.hold_reason, Some(HoldReason::PolicyDenied));
        assert_eq!(hits.load(Ordering::Acquire), 2);

        // 6. Local 0o600 UDS spec proxy forwards over QUIC.
        let proxy_listener = bind_spec_proxy_uds(&proxy_sock)?;
        assert_eq!(
            fs::metadata(&proxy_sock)?.permissions().mode() & 0o777,
            0o600
        );
        let proxy_sd = Arc::new(AtomicBool::new(false));
        let proxy_task = tokio::spawn(serve_spec_proxy_listener(
            proxy_listener,
            proxy_sock.clone(),
            Arc::clone(&coord_node),
            donor_addr,
            Arc::clone(&proxy_sd),
        ));
        let req_wire = encode_mesh_frame(&MeshFrame {
            kind: MeshFrameKind::SpecDraftVerify,
            flags: SPEC_FLAG_VERIFY_GREEDY,
            payload: serde_json::to_vec(&SpecDraftBatchReq {
                session_id,
                round_seq: 2,
                tokenizer_sha256: tok_sha,
                prefix_len: 5,
                draft_tokens: vec![9],
                draft_probs_bps: vec![10_000],
            })?,
        })?;
        let proxy_sock_c = proxy_sock.clone();
        let proxy_resp_bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
            let mut st = UnixStream::connect(&proxy_sock_c).map_err(|e| e.to_string())?;
            st.write_all(&req_wire).map_err(|e| e.to_string())?;
            st.flush().map_err(|e| e.to_string())?;
            let mut hdr = [0u8; MESH_HEADER_LEN];
            st.read_exact(&mut hdr).map_err(|e| e.to_string())?;
            let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
            let mut buf = vec![0u8; len];
            st.read_exact(&mut buf).map_err(|e| e.to_string())?;
            Ok(buf)
        })
        .await
        .map_err(|e| e.to_string())??;
        let proxy_resp: SpecVerifyBatchResp = serde_json::from_slice(&proxy_resp_bytes)?;
        assert_eq!(proxy_resp.round_seq, 2);
        assert_eq!(proxy_resp.accepted_count, 1);
        assert_eq!(proxy_resp.bonus_token, Some(7));
        assert_eq!(hits.load(Ordering::Acquire), 3);

        proxy_sd.store(true, Ordering::Release);
        let _ = proxy_task.await;
        stop.store(true, Ordering::Release);
        let _ = UnixStream::connect(&spec_sock);
        let _ = server.join();
        drop(conn);
        if let Ok(owned) = Arc::try_unwrap(coord_node) {
            let _ = owned.shutdown().await;
        }
        let _ = donor_node.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[tokio::test]
    async fn tensor_alpn_and_cli_forbid_internet_relay_and_cap_spec_proxies()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::CollabError;
        use srx_collab::compute::{
            PipelineTensorFrameHandler, TensorProtocolHandler, current_unix_ms,
        };
        let root = std::env::temp_dir().join(format!(
            "srx-tensor-wan-guard-{}-{}",
            std::process::id(),
            current_unix_ms()
        ));
        let store_dir = root.join("store");
        let data_dir = root.join("data");
        let staging_dir = root.join("staging");
        fs::create_dir_all(&store_dir)?;
        fs::create_dir_all(&data_dir)?;
        fs::create_dir_all(&staging_dir)?;

        let leases = Arc::new(MeshLeaseTracker::new());
        let mesh_handler =
            MeshProtocolHandler::new(leases, None, Arc::new(DefaultMeshFrameHandler));
        let tensor_handler =
            TensorProtocolHandler::new(BTreeSet::new(), Arc::new(PipelineTensorFrameHandler));
        let res = IrohBlobNode::start_with_mesh_and_tensor(
            &store_dir,
            mesh_handler,
            tensor_handler,
            iroh::RelayMode::Default,
        )
        .await;
        assert!(matches!(res, Err(CollabError::Transport(_))));

        let wan_status = Command::new(env!("CARGO_BIN_EXE_srx-mesh"))
            .args([
                "--store-dir",
                &store_dir.to_string_lossy(),
                "--data-dir",
                &data_dir.to_string_lossy(),
                "--staging-dir",
                &staging_dir.to_string_lossy(),
                "--egress",
                "internet-relay",
                "--enable-tensor",
            ])
            .status()?;
        assert_eq!(wan_status.code(), Some(2));

        let mut cmd = Command::new(env!("CARGO_BIN_EXE_srx-mesh"));
        cmd.args([
            "--store-dir",
            &store_dir.to_string_lossy(),
            "--data-dir",
            &data_dir.to_string_lossy(),
            "--staging-dir",
            &staging_dir.to_string_lossy(),
            "--egress",
            "lan-vpn-mesh",
        ]);
        for i in 0..17 {
            let sock = root.join(format!("s{i}.sock"));
            let addr = root.join(format!("a{i}.json"));
            cmd.args([
                "--spec-proxy",
                &format!("{}={}", sock.display(), addr.display()),
            ]);
        }
        let cap_status = cmd.status()?;
        assert_eq!(cap_status.code(), Some(2));

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mesh_protocol_handler_survives_stream_error_and_avoids_hol_blocking()
    -> Result<(), Box<dyn std::error::Error>> {
        use iroh::RelayMode;
        use srx_collab::compute::{
            DefaultMeshFrameHandler, MeshFrame, MeshLeaseTracker, MeshProtocolHandler,
            read_mesh_frame, write_mesh_frame,
        };
        use srx_collab::iroh::IrohBlobNode;
        use srx_proto::{CapacityProbeReq, CapacityProbeResp, MeshFrameKind};
        use std::collections::BTreeSet;
        use std::sync::Arc;
        use std::time::Duration;

        let root = std::env::temp_dir().join(format!(
            "srx-mesh-accept-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir_all(&root)?;
        let donor_dir = root.join("donor");
        let prober_dir = root.join("prober");

        let handler = MeshProtocolHandler::new(
            Arc::new(MeshLeaseTracker::new()),
            Some(BTreeSet::new()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let donor =
            IrohBlobNode::start_with_mesh(&donor_dir, handler.clone(), RelayMode::Disabled).await?;
        let prober = IrohBlobNode::start(&prober_dir).await?;
        handler.allow_peer(*prober.endpoint_id().as_bytes());

        let conn = prober.connect_mesh(donor.endpoint_addr()).await?;

        // 1. Truncated bogus stream fails read_mesh_frame on server without dropping connection.
        let (mut bad_send, _bad_recv) = conn.open_bi().await?;
        bad_send.write_all(b"XX").await?;
        let _ = bad_send.finish();
        drop(bad_send);

        // 2. Subsequent CapacityProbe on the same connection succeeds without reconnecting.
        let probe_1 = [0x42u8; 16];
        let req_1 = serde_json::to_vec(&CapacityProbeReq {
            probe_id: probe_1,
            want_compute: true,
            want_infer: false,
            model_id: None,
            prefix_hash: None,
        })?;
        let (mut s1, mut r1) = conn.open_bi().await?;
        write_mesh_frame(
            &mut s1,
            &MeshFrame {
                kind: MeshFrameKind::CapacityProbe,
                flags: 0,
                payload: req_1,
            },
        )
        .await?;
        let _ = s1.finish();
        let f1 = tokio::time::timeout(Duration::from_secs(3), read_mesh_frame(&mut r1)).await??;
        assert_eq!(f1.kind, MeshFrameKind::CapacityProbe);
        assert_eq!(f1.flags, 1);
        let resp_1: CapacityProbeResp = serde_json::from_slice(&f1.payload)?;
        assert_eq!(resp_1.probe_id, probe_1);

        // 3. Stalled open stream does not head-of-line block another stream on the same connection.
        let (mut stalled_send, _stalled_recv) = conn.open_bi().await?;
        stalled_send.write_all(b"S").await?;

        let probe_2 = [0x43u8; 16];
        let req_2 = serde_json::to_vec(&CapacityProbeReq {
            probe_id: probe_2,
            want_compute: true,
            want_infer: false,
            model_id: None,
            prefix_hash: None,
        })?;
        let f2 = tokio::time::timeout(Duration::from_secs(3), async {
            let (mut s2, mut r2) = conn
                .open_bi()
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            write_mesh_frame(
                &mut s2,
                &MeshFrame {
                    kind: MeshFrameKind::CapacityProbe,
                    flags: 0,
                    payload: req_2,
                },
            )
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let _ = s2.finish();
            read_mesh_frame(&mut r2)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
        })
        .await??;
        assert_eq!(f2.kind, MeshFrameKind::CapacityProbe);
        assert_eq!(f2.flags, 1);
        let resp_2: CapacityProbeResp = serde_json::from_slice(&f2.payload)?;
        assert_eq!(resp_2.probe_id, probe_2);

        let _ = stalled_send.finish();
        drop(stalled_send);
        drop(conn);
        let _ = prober.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tensor_protocol_handler_survives_stream_error_on_same_connection()
    -> Result<(), Box<dyn std::error::Error>> {
        use iroh::RelayMode;
        use srx_collab::compute::{
            DefaultMeshFrameHandler, DefaultTensorFrameHandler, MeshLeaseTracker,
            MeshProtocolHandler, TensorFrame, TensorFrameKind, TensorProtocolHandler,
            read_tensor_frame, write_tensor_frame,
        };
        use srx_collab::iroh::IrohBlobNode;
        use std::collections::BTreeSet;
        use std::sync::Arc;
        use std::time::Duration;

        let root = std::env::temp_dir().join(format!(
            "srx-tensor-accept-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir_all(&root)?;
        let donor_dir = root.join("donor");
        let client_dir = root.join("client");

        let client = IrohBlobNode::start(&client_dir).await?;
        let mut allow = BTreeSet::new();
        allow.insert(*client.endpoint_id().as_bytes());
        let mesh_handler = MeshProtocolHandler::new(
            Arc::new(MeshLeaseTracker::new()),
            Some(allow.clone()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let tensor_handler = TensorProtocolHandler::new(allow, Arc::new(DefaultTensorFrameHandler));
        let donor = IrohBlobNode::start_with_mesh_and_tensor(
            &donor_dir,
            mesh_handler,
            tensor_handler,
            RelayMode::Disabled,
        )
        .await?;

        let conn = client.connect_tensor(donor.endpoint_addr()).await?;

        // 1. Truncated bogus bytes fail read_tensor_frame without closing the QUIC connection.
        let (mut bad_send, _bad_recv) = conn.open_bi().await?;
        bad_send.write_all(b"BAD").await?;
        let _ = bad_send.finish();
        drop(bad_send);

        // 2. Subsequent valid frame on the same connection receives a response within 3s.
        let frame = tokio::time::timeout(Duration::from_secs(3), async {
            let (mut s, mut r) = conn
                .open_bi()
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            write_tensor_frame(
                &mut s,
                &TensorFrame {
                    kind: TensorFrameKind::Abort,
                    flags: 0,
                    payload: Vec::new(),
                },
            )
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
            let _ = s.finish();
            read_tensor_frame(&mut r)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
        })
        .await??;
        assert_eq!(frame.kind, TensorFrameKind::Abort);

        drop(conn);
        let _ = client.shutdown().await;
        let _ = donor.shutdown().await;
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn spec_proxy_enforces_relay_usage_ledger_and_returns_relay_cap_exceeded()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::{
            MESH_HEADER_LEN, MeshFrame, RelayUsageLedger, SPEC_FLAG_OK, SPEC_FLAG_VERIFY_GREEDY,
            SpecBridgeMeshFrameHandler, bind_spec_proxy_uds, current_utc_day, encode_mesh_frame,
            serve_spec_proxy_listener_with_relay,
        };
        use srx_proto::{
            HoldReason, MAX_SPEC_DRAFT_FRAME_BYTES, MeshFrameKind, SpecDraftBatchReq,
            SpecVerifyBatchResp,
        };
        use std::io::{Read, Write};
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::sync::atomic::{AtomicBool, Ordering};

        let root = std::env::temp_dir().join(format!(
            "srx-spec-relay-cap-{}-{}",
            std::process::id(),
            srx_collab::compute::current_unix_ms()
        ));
        let sock_dir = std::env::temp_dir().join(format!("srx-sr-{}", std::process::id()));
        let coord_dir = root.join("coord");
        let donor_dir = root.join("donor");
        let ledger_path = root.join("mesh-relay-usage.json");
        fs::create_dir_all(&coord_dir)?;
        fs::create_dir_all(&donor_dir)?;
        fs::create_dir_all(&sock_dir)?;
        let spec_sock = sock_dir.join("v.sock");
        let proxy_sock = sock_dir.join("p.sock");
        let _ = fs::remove_file(&spec_sock);
        let _ = fs::remove_file(&proxy_sock);

        let listener = UnixListener::bind(&spec_sock)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_srv = Arc::clone(&stop);
        let server = std::thread::spawn(move || {
            for conn in listener.incoming() {
                if stop_srv.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = conn else {
                    break;
                };
                let mut hdr = [0u8; MESH_HEADER_LEN];
                if stream.read_exact(&mut hdr).is_err() {
                    continue;
                }
                let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                if len > MAX_SPEC_DRAFT_FRAME_BYTES {
                    continue;
                }
                let mut payload = vec![0u8; len];
                if stream.read_exact(&mut payload).is_err() {
                    continue;
                }
                let Ok(req) = serde_json::from_slice::<SpecDraftBatchReq>(&payload) else {
                    continue;
                };
                let resp = SpecVerifyBatchResp {
                    session_id: req.session_id,
                    round_seq: req.round_seq,
                    accepted_count: u16::try_from(req.draft_tokens.len()).unwrap_or(0),
                    bonus_token: Some(11),
                    hold_reason: None,
                };
                let Ok(resp_bytes) = serde_json::to_vec(&resp) else {
                    continue;
                };
                let Ok(wire) = encode_mesh_frame(&MeshFrame {
                    kind: MeshFrameKind::SpecDraftVerify,
                    flags: SPEC_FLAG_OK,
                    payload: resp_bytes,
                }) else {
                    continue;
                };
                let _ = stream.write_all(&wire);
                let _ = stream.flush();
            }
        });

        let coord_leases = Arc::new(MeshLeaseTracker::new());
        let coord_handler = MeshProtocolHandler::new(
            coord_leases,
            Some(BTreeSet::new()),
            Arc::new(DefaultMeshFrameHandler),
        );
        let coord_node = Arc::new(
            IrohBlobNode::start_with_mesh(&coord_dir, coord_handler, iroh::RelayMode::Disabled)
                .await?,
        );
        let mut allow = BTreeSet::new();
        allow.insert(*coord_node.endpoint_id().as_bytes());
        let donor_leases = Arc::new(MeshLeaseTracker::new());
        let donor_handler = MeshProtocolHandler::new(
            donor_leases,
            Some(allow),
            Arc::new(SpecBridgeMeshFrameHandler::new(
                spec_sock.clone(),
                None,
                false,
            )),
        );
        let donor_node =
            IrohBlobNode::start_with_mesh(&donor_dir, donor_handler, iroh::RelayMode::Disabled)
                .await?;
        let donor_addr = donor_node.endpoint_addr();

        let ledger = RelayUsageLedger::with_caps(ledger_path.clone(), 65_536, 450);
        let proxy_listener = bind_spec_proxy_uds(&proxy_sock)?;
        let proxy_sd = Arc::new(AtomicBool::new(false));
        let proxy_task = tokio::spawn(serve_spec_proxy_listener_with_relay(
            proxy_listener,
            proxy_sock.clone(),
            Arc::clone(&coord_node),
            donor_addr,
            Arc::clone(&proxy_sd),
            Some(ledger.clone()),
            false,
        ));

        let send_one = |round_seq: u32| {
            let sock = proxy_sock.clone();
            async move {
                let wire = encode_mesh_frame(&MeshFrame {
                    kind: MeshFrameKind::SpecDraftVerify,
                    flags: SPEC_FLAG_VERIFY_GREEDY,
                    payload: serde_json::to_vec(&SpecDraftBatchReq {
                        session_id: [0x55u8; 16],
                        round_seq,
                        tokenizer_sha256: [0x66u8; 32],
                        prefix_len: 4,
                        draft_tokens: vec![7, 8],
                        draft_probs_bps: vec![9_000, 9_000],
                    })?,
                })?;
                let bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>, String> {
                    let mut st = UnixStream::connect(&sock).map_err(|e| e.to_string())?;
                    st.write_all(&wire).map_err(|e| e.to_string())?;
                    st.flush().map_err(|e| e.to_string())?;
                    let mut hdr = [0u8; MESH_HEADER_LEN];
                    st.read_exact(&mut hdr).map_err(|e| e.to_string())?;
                    let len = u32::from_be_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]) as usize;
                    let mut buf = vec![0u8; len];
                    st.read_exact(&mut buf).map_err(|e| e.to_string())?;
                    Ok(buf)
                })
                .await
                .map_err(|e| e.to_string())??;
                Ok::<SpecVerifyBatchResp, Box<dyn std::error::Error>>(serde_json::from_slice(
                    &bytes,
                )?)
            }
        };

        let first = send_one(1).await?;
        assert_eq!(first.hold_reason, None);
        assert_eq!(first.accepted_count, 2);
        let rec = ledger.load(&current_utc_day())?;
        assert!(rec.bytes > 0);

        let mut capped = false;
        for seq in 2..=5 {
            let resp = send_one(seq).await?;
            if resp.hold_reason == Some(HoldReason::RelayCapExceeded) {
                capped = true;
                break;
            }
        }
        assert!(capped, "expected RelayCapExceeded once daily cap is hit");

        proxy_sd.store(true, Ordering::Release);
        let _ = proxy_task.await;
        stop.store(true, Ordering::Release);
        let _ = UnixStream::connect(&spec_sock);
        let _ = server.join();
        if let Ok(owned) = Arc::try_unwrap(coord_node) {
            let _ = owned.shutdown().await;
        }
        let _ = donor_node.shutdown().await;
        let _ = fs::remove_dir_all(&sock_dir);
        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn reaper_forwards_cmd_mesh_cancel_lease_to_worker_uds_for_expired_leases()
    -> Result<(), Box<dyn std::error::Error>> {
        use srx_collab::compute::reap_expired_and_notify_worker;
        use srx_proto::{
            FrameFlags, KIND_CLIENT_HELLO, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope,
            SocketPlane, StreamSeqTracker, read_wire_frame, rpc_kind, write_wire_frame,
        };
        use std::os::unix::net::{UnixListener, UnixStream};
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};

        let short_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let sock_dir =
            std::path::PathBuf::from(format!("/tmp/srx-rc-{}-{short_nanos}", std::process::id()));
        fs::create_dir_all(&sock_dir)?;
        let worker_sock = sock_dir.join("w.sock");
        let listener = UnixListener::bind(&worker_sock)?;

        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let cancelled = Arc::new(Mutex::new(Vec::<[u8; 16]>::new()));
        let cancelled_bg = Arc::clone(&cancelled);

        let server = std::thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_bg.load(Ordering::Acquire) {
                    break;
                }
                let Ok(mut stream) = incoming else {
                    break;
                };
                let mut rx = StreamSeqTracker::new();
                let Ok((_, hello)) = read_wire_frame(&mut stream, true, &mut rx) else {
                    continue;
                };
                if hello.kind != KIND_CLIENT_HELLO {
                    continue;
                }
                let mut sh_bytes = Vec::with_capacity(36);
                sh_bytes.extend_from_slice(&[1u8, 0u8]);
                sh_bytes.extend_from_slice(&[9u8; 32]);
                sh_bytes.extend_from_slice(&[0u8, 0u8]);
                let sh = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: KIND_SERVER_HELLO,
                    body_bytes: sh_bytes,
                    ext_bytes: Vec::new(),
                };
                if write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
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
                let Ok((_, req)) = read_wire_frame(&mut stream, false, &mut rx) else {
                    continue;
                };
                if req.kind == rpc_kind::CMD_MESH_CANCEL_LEASE
                    && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&req.body_bytes)
                    && let Ok(id) = serde_json::from_value::<[u8; 16]>(
                        val.get("lease_id").cloned().unwrap_or_default(),
                    )
                    && let Ok(mut guard) = cancelled_bg.lock()
                {
                    guard.push(id);
                }
                let resp = RpcEnvelope {
                    proto_version: ProtoVersion::CURRENT,
                    kind: req.kind,
                    body_bytes: br#"{"cancelled":true}"#.to_vec(),
                    ext_bytes: Vec::new(),
                };
                let _ = write_wire_frame(
                    &mut stream,
                    SocketPlane::Worker,
                    FrameFlags::empty(),
                    1,
                    &resp,
                    false,
                );
            }
        });

        let tracker = MeshLeaseTracker::new();
        let stale_lease = [0x11u8; 16];
        let fresh_lease = [0x22u8; 16];
        tracker.register(stale_lease, 1_000);
        tracker.register(fresh_lease, 15_000);

        let reaped = reap_expired_and_notify_worker(
            &tracker,
            Some(&worker_sock),
            1_000 + MESH_HEARTBEAT_TTL_MS,
            MESH_HEARTBEAT_TTL_MS,
        );
        assert_eq!(reaped, 1);
        assert!(!tracker.is_active(stale_lease));
        assert!(tracker.is_active(fresh_lease));
        {
            let guard = cancelled.lock().map_err(|_| "cancelled lock poisoned")?;
            assert_eq!(guard.as_slice(), &[stale_lease]);
        }

        // Clean-shutdown drain cancels all remaining active leases (ttl_ms = 0).
        let drained = reap_expired_and_notify_worker(
            &tracker,
            Some(&worker_sock),
            1_000 + MESH_HEARTBEAT_TTL_MS,
            0,
        );
        assert_eq!(drained, 1);
        assert_eq!(tracker.active_count(), 0);
        {
            let guard = cancelled.lock().map_err(|_| "cancelled lock poisoned")?;
            assert_eq!(guard.as_slice(), &[stale_lease, fresh_lease]);
        }

        stop.store(true, Ordering::Release);
        let _ = UnixStream::connect(&worker_sock);
        let _ = server.join();
        let _ = fs::remove_dir_all(&sock_dir);
        Ok(())
    }
}
