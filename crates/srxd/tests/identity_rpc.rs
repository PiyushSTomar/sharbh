#![forbid(unsafe_code)]

use srx_kernel::{AuditCategory, BreakerConfig};
use srx_proto::{
    CapFlags, ClientHello, HandshakeAuth, IdDeviceAddReq, IdDeviceListResp, IdDeviceRevokeReq,
    IdDeviceRevokeResp, IdInitReq, IdInitResp, IdLinkTvReq, IdLinkTvResp, IdRecoveryExportResp,
    IdStatusResp, IdUnlinkResp, IdVaultSyncReq, IdVaultSyncResp, IdentityFailureCode, RpcEnvelope,
    SocketPlane, SurfaceKind, VAULT_MASK_DISPLAY,
};
use srx_store::AuditStore;
use srxd::server::should_drop_revoked_identity_peer;
use srxd::{
    CMD_ID_DEVICE_ADD, CMD_ID_DEVICE_LIST, CMD_ID_DEVICE_REVOKE, CMD_ID_INIT, CMD_ID_LINK_TV,
    CMD_ID_RECOVERY_EXPORT, CMD_ID_STATUS, CMD_ID_UNLINK, CMD_ID_VAULT_SYNC, CMD_PING,
    DAEMON_PROTO_VERSION, DaemonConfig, DaemonRuntime, DaemonStatus,
};
use std::fs;
use std::path::PathBuf;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "srxd-id-rpc-{label}-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn rpc_env(kind: u16, body: Vec<u8>) -> RpcEnvelope {
    RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind,
        ext_bytes: Vec::new(),
        body_bytes: body,
    }
}

#[test]
fn identity_rpcs_enforce_worker_wall_airgap_audit_and_revocation()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("state");
    let workspace = temp_dir("ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    // Handshake negotiates IDENTITY_V1.
    let hello = ClientHello {
        min_ver: DAEMON_PROTO_VERSION,
        max_ver: DAEMON_PROTO_VERSION,
        plane: SocketPlane::Client,
        client_nonce: [0x11; 32],
        client_caps: CapFlags::IDENTITY_V1.bits(),
        auth: HandshakeAuth::OsPeerCredOnly,
    };
    let (server_hello, _) = DaemonRuntime::handshake(&hello)?;
    assert_ne!(server_hello.session_caps & CapFlags::IDENTITY_V1.bits(), 0);

    // Worker plane is rejected on all identity opcodes.
    for op in [
        CMD_ID_INIT,
        CMD_ID_STATUS,
        CMD_ID_UNLINK,
        CMD_ID_DEVICE_LIST,
        CMD_ID_DEVICE_ADD,
        CMD_ID_DEVICE_REVOKE,
        CMD_ID_LINK_TV,
        CMD_ID_RECOVERY_EXPORT,
        CMD_ID_VAULT_SYNC,
    ] {
        assert!(
            rt.handle_rpc(SocketPlane::Worker, &rpc_env(op, vec![]))
                .is_err()
        );
    }

    // Legacy DaemonStatus JSON omitting identity_active deserializes cleanly.
    let (ping_bytes, _) = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_PING, vec![]))?;
    let mut ping_val: serde_json::Value = serde_json::from_slice(&ping_bytes)?;
    assert_eq!(ping_val["identity_active"], serde_json::json!(false));
    if let Some(obj) = ping_val.as_object_mut() {
        obj.remove("identity_active");
    }
    let legacy_status: DaemonStatus = serde_json::from_value(ping_val)?;
    assert!(!legacy_status.identity_active);

    // CMD_ID_INIT denies untrusted sourceTrustRank (< 4) via inv-16d.
    let untrusted = serde_json::to_vec(&IdInitReq {
        device_label: "Evil".to_owned(),
        export_recovery_kit: false,
        source_trust_rank: 1,
    })?;
    assert!(
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_INIT, untrusted))
            .is_err()
    );

    // CMD_ID_INIT succeeds for operator-signed context.
    let init_req = serde_json::to_vec(&IdInitReq {
        device_label: "Primary".to_owned(),
        export_recovery_kit: true,
        source_trust_rank: 4,
    })?;
    let (init_bytes, _) = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_INIT, init_req))?;
    let init_resp: IdInitResp = serde_json::from_slice(&init_bytes)?;
    assert!(init_resp.srx_id.starts_with("srx:id:"));
    assert!(
        init_resp
            .recovery_kit
            .as_deref()
            .is_some_and(|k| k.starts_with("SRX-RK1-"))
    );

    // CMD_ID_STATUS reflects active identity.
    let (status_bytes, _) = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_STATUS, vec![]))?;
    let status: IdStatusResp = serde_json::from_slice(&status_bytes)?;
    assert!(status.active);
    assert_eq!(status.device_count, 1);

    // CMD_ID_DEVICE_ADD + CMD_ID_LINK_TV + CMD_ID_DEVICE_LIST.
    let laptop_hex = "11".repeat(32);
    let add_req = serde_json::to_vec(&IdDeviceAddReq {
        node_id_hex: laptop_hex.clone(),
        device_label: "Laptop".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: None,
    })?;
    let _ = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_ADD, add_req))?;

    let tv_req = serde_json::to_vec(&IdLinkTvReq {
        pairing_code: "ABCD-1234".to_owned(),
        device_label: "Lobby TV".to_owned(),
        tv_node_id_hex: None,
    })?;
    let (tv_bytes, _) = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_LINK_TV, tv_req))?;
    let tv_resp: IdLinkTvResp = serde_json::from_slice(&tv_bytes)?;
    assert_eq!(tv_resp.vault_mask, VAULT_MASK_DISPLAY);
    assert!(tv_resp.read_only);

    let (list_bytes, _) =
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_LIST, vec![]))?;
    let list_resp: IdDeviceListResp = serde_json::from_slice(&list_bytes)?;
    assert_eq!(list_resp.devices.len(), 3);

    // CMD_ID_RECOVERY_EXPORT never exposes raw SRX-RK1- seed.
    let (rec_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &rpc_env(CMD_ID_RECOVERY_EXPORT, vec![]),
    )?;
    let rec_resp: IdRecoveryExportResp = serde_json::from_slice(&rec_bytes)?;
    assert_eq!(rec_resp.key_prefix, "SRX-RK1-");
    assert_eq!(rec_resp.pk_rec_x25519_hex.len(), 64);

    // CMD_ID_VAULT_SYNC blocks under default AirgapLocal.
    let sync_req = serde_json::to_vec(&IdVaultSyncReq {
        vault_id: None,
        actor_surface: Some(SurfaceKind::DesktopGui),
        write_intent: false,
    })?;
    let (sync_bytes, _) =
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_VAULT_SYNC, sync_req))?;
    let sync_resp: IdVaultSyncResp = serde_json::from_slice(&sync_bytes)?;
    assert!(!sync_resp.ok);
    assert_eq!(
        sync_resp.failure_code,
        Some(IdentityFailureCode::AirgapBlocked)
    );

    // CMD_ID_DEVICE_REVOKE rotates epochs and triggers should_drop_revoked_identity_peer.
    assert!(!should_drop_revoked_identity_peer(&rt, &[0x11u8; 32]));
    let rev_req = serde_json::to_vec(&IdDeviceRevokeReq {
        node_id_hex: laptop_hex,
        reason: Some("lost".to_owned()),
    })?;
    let (rev_bytes, _) =
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_REVOKE, rev_req))?;
    let rev_resp: IdDeviceRevokeResp = serde_json::from_slice(&rev_bytes)?;
    assert_eq!(rev_resp.rotated_vaults.len(), 2);
    assert!(should_drop_revoked_identity_peer(&rt, &[0x11u8; 32]));

    // Verify IdentityEvent rows logged in srx-audit.db without raw recovery kit.
    let audit = AuditStore::open(&state_dir.join("srx-audit.db"), BreakerConfig::default())?;
    let events = audit.recent_events(50, Some(AuditCategory::IdentityEvent))?;
    assert!(!events.is_empty());
    for ev in &events {
        assert!(!ev.payload_jcs.contains("SRX-RK1-"));
    }

    // CMD_ID_UNLINK removes srx-identity.db and .identity-admin.seed cleanly.
    assert!(state_dir.join(".identity-admin.seed").exists());
    let (unlink_bytes, _) = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_UNLINK, vec![]))?;
    let unlink_resp: IdUnlinkResp = serde_json::from_slice(&unlink_bytes)?;
    assert!(unlink_resp.unlinked);
    assert!(!state_dir.join("srx-identity.db").exists());
    assert!(!state_dir.join(".identity-admin.seed").exists());

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn identity_rpcs_reject_bad_labels_reasons_and_unsafe_files()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("hardening");
    let workspace = temp_dir("hardening-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    // Init cleanly first.
    let init_req = serde_json::to_vec(&IdInitReq {
        device_label: "Primary".to_owned(),
        export_recovery_kit: false,
        source_trust_rank: 4,
    })?;
    let _ = rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_INIT, init_req))?;

    // BiDi / control / oversized device_label rejected.
    let bidi_add = serde_json::to_vec(&IdDeviceAddReq {
        node_id_hex: "aa".repeat(32),
        device_label: "Bad\u{202E}Label".to_owned(),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: None,
    })?;
    assert!(
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_ADD, bidi_add))
            .is_err()
    );

    let big_add = serde_json::to_vec(&IdDeviceAddReq {
        node_id_hex: "aa".repeat(32),
        device_label: "x".repeat(129),
        surface_kind: SurfaceKind::DesktopGui,
        vault_mask: None,
    })?;
    assert!(
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_ADD, big_add))
            .is_err()
    );

    // Control / oversized reason rejected.
    let bad_rev = serde_json::to_vec(&IdDeviceRevokeReq {
        node_id_hex: "aa".repeat(32),
        reason: Some("lost\nkey".to_owned()),
    })?;
    assert!(
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_REVOKE, bad_rev))
            .is_err()
    );

    let big_rev = serde_json::to_vec(&IdDeviceRevokeReq {
        node_id_hex: "aa".repeat(32),
        reason: Some("r".repeat(257)),
    })?;
    assert!(
        rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_REVOKE, big_rev))
            .is_err()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};

        // World-readable admin seed rejected fail-closed.
        let seed_path = state_dir.join(".identity-admin.seed");
        fs::set_permissions(&seed_path, fs::Permissions::from_mode(0o644))?;
        let add_req = serde_json::to_vec(&IdDeviceAddReq {
            node_id_hex: "bb".repeat(32),
            device_label: "Laptop".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: None,
        })?;
        assert!(
            rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_ADD, add_req))
                .is_err()
        );

        // Symlinked admin seed rejected fail-closed.
        let real_seed = state_dir.join("real.seed");
        fs::write(&real_seed, [0x42u8; 32])?;
        fs::set_permissions(&real_seed, fs::Permissions::from_mode(0o600))?;
        fs::remove_file(&seed_path)?;
        symlink(&real_seed, &seed_path)?;
        let add_req2 = serde_json::to_vec(&IdDeviceAddReq {
            node_id_hex: "cc".repeat(32),
            device_label: "Tablet".to_owned(),
            surface_kind: SurfaceKind::Tablet,
            vault_mask: None,
        })?;
        assert!(
            rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_DEVICE_ADD, add_req2))
                .is_err()
        );

        // Symlinked srx-identity.db rejected by status, validate_identity_ctx_tlv, and identity_is_active returns false.
        let db_path = state_dir.join("srx-identity.db");
        let real_db = state_dir.join("real-identity.db");
        fs::rename(&db_path, &real_db)?;
        symlink(&real_db, &db_path)?;
        assert!(!srxd::identity::identity_is_active(&state_dir));
        assert!(
            rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_STATUS, vec![]))
                .is_err()
        );
        let ctx = srx_proto::IdentityCtxTlv {
            srx_id: [0x11; 32],
            vault_epoch: 1,
        };
        let ext_bytes = srx_proto::encode_ext_tlv(&[ctx.to_tlv_entry()])?;
        assert!(srxd::identity::validate_identity_ctx_tlv(&state_dir, &ext_bytes).is_err());
    }

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn live_uds_identity_rpc_roundtrip_and_identity_ctx_guard()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        CMD_SHUTDOWN, FrameFlags, IdentityCtxTlv, KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO,
        LocalRpcClient, Ready, ServerHello, StreamSeqTracker, encode_ext_tlv, read_wire_frame,
        write_wire_frame,
    };
    use srxd::server::serve_daemon;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Notify;

    let short_id = &uuid::Uuid::now_v7().simple().to_string()[..8];
    let state_dir = std::env::temp_dir().join(format!("si-{short_id}"));
    let workspace = std::env::temp_dir().join(format!("sw-{short_id}"));
    let _ = fs::create_dir_all(&state_dir);
    let _ = fs::create_dir_all(&workspace);
    let rt = Arc::new(DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?);
    let client_sock = rt.client_sock.clone();
    let admin_sock = rt.admin_sock.clone();
    let shutdown = Arc::new(Notify::new());
    let server_task = tokio::spawn(serve_daemon(Arc::clone(&rt), Arc::clone(&shutdown)));

    for _ in 0..80 {
        if server_task.is_finished() {
            let res = server_task.await?;
            res?;
            return Err("serve_daemon exited before creating sockets".into());
        }
        if client_sock.exists() && admin_sock.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let rt_check = Arc::clone(&rt);
    let client_sock_t = client_sock.clone();
    let join_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
        let mut client = LocalRpcClient::connect(&client_sock_t, SocketPlane::Client)
            .map_err(|e| format!("connect: {e}"))?;

        let init_bytes = client
            .call_raw(
                CMD_ID_INIT,
                serde_json::to_vec(&IdInitReq {
                    device_label: "LiveHost".to_owned(),
                    export_recovery_kit: true,
                    source_trust_rank: 4,
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| format!("init: {e}"))?;
        let init: IdInitResp = serde_json::from_slice(&init_bytes).map_err(|e| e.to_string())?;
        assert!(init.srx_id.starts_with("srx:id:"));
        assert!(
            init.recovery_kit
                .as_deref()
                .is_some_and(|k| k.starts_with("SRX-RK1-"))
        );

        let status_bytes = client
            .call_raw(CMD_ID_STATUS, Vec::new())
            .map_err(|e| format!("status: {e}"))?;
        let status: IdStatusResp =
            serde_json::from_slice(&status_bytes).map_err(|e| e.to_string())?;
        assert!(status.active);
        assert_eq!(status.device_count, 1);

        let laptop_hex = "33".repeat(32);
        let _ = client
            .call_raw(
                CMD_ID_DEVICE_ADD,
                serde_json::to_vec(&IdDeviceAddReq {
                    node_id_hex: laptop_hex.clone(),
                    device_label: "Laptop".to_owned(),
                    surface_kind: SurfaceKind::DesktopGui,
                    vault_mask: None,
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| format!("add: {e}"))?;

        let tv_bytes = client
            .call_raw(
                CMD_ID_LINK_TV,
                serde_json::to_vec(&IdLinkTvReq {
                    pairing_code: "WXYZ-6789".to_owned(),
                    device_label: "Studio TV".to_owned(),
                    tv_node_id_hex: None,
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| format!("link_tv: {e}"))?;
        let tv: IdLinkTvResp = serde_json::from_slice(&tv_bytes).map_err(|e| e.to_string())?;
        assert_eq!(tv.vault_mask, VAULT_MASK_DISPLAY);
        assert!(tv.read_only);

        let list_bytes = client
            .call_raw(CMD_ID_DEVICE_LIST, Vec::new())
            .map_err(|e| format!("list: {e}"))?;
        let list: IdDeviceListResp =
            serde_json::from_slice(&list_bytes).map_err(|e| e.to_string())?;
        assert_eq!(list.devices.len(), 3);

        let rev_bytes = client
            .call_raw(
                CMD_ID_DEVICE_REVOKE,
                serde_json::to_vec(&IdDeviceRevokeReq {
                    node_id_hex: laptop_hex,
                    reason: Some("rotated".to_owned()),
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| format!("revoke: {e}"))?;
        let rev: IdDeviceRevokeResp =
            serde_json::from_slice(&rev_bytes).map_err(|e| e.to_string())?;
        assert_eq!(rev.rotated_vaults.len(), 2);
        assert!(should_drop_revoked_identity_peer(&rt_check, &[0x33u8; 32]));

        let rec_bytes = client
            .call_raw(CMD_ID_RECOVERY_EXPORT, Vec::new())
            .map_err(|e| format!("recovery_export: {e}"))?;
        let rec: IdRecoveryExportResp =
            serde_json::from_slice(&rec_bytes).map_err(|e| e.to_string())?;
        assert_eq!(rec.key_prefix, "SRX-RK1-");

        let sync_bytes = client
            .call_raw(
                CMD_ID_VAULT_SYNC,
                serde_json::to_vec(&IdVaultSyncReq {
                    vault_id: None,
                    actor_surface: Some(SurfaceKind::DesktopGui),
                    write_intent: false,
                })
                .map_err(|e| e.to_string())?,
            )
            .map_err(|e| format!("vault_sync: {e}"))?;
        let sync: IdVaultSyncResp =
            serde_json::from_slice(&sync_bytes).map_err(|e| e.to_string())?;
        assert_eq!(sync.failure_code, Some(IdentityFailureCode::AirgapBlocked));

        // Send a raw frame carrying a mismatched EXT_TAG_IDENTITY_CTX over the live UDS socket.
        let mut raw_stream =
            UnixStream::connect(&client_sock_t).map_err(|e| format!("raw connect: {e}"))?;
        let mut recv_seq = StreamSeqTracker::new();
        let hello = ClientHello {
            min_ver: DAEMON_PROTO_VERSION,
            max_ver: DAEMON_PROTO_VERSION,
            plane: SocketPlane::Client,
            client_nonce: [0x22; 32],
            client_caps: CapFlags::IDENTITY_V1.bits(),
            auth: HandshakeAuth::OsPeerCredOnly,
        };
        let hello_env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: KIND_CLIENT_HELLO,
            body_bytes: postcard::to_allocvec(&hello).map_err(|e| e.to_string())?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut raw_stream,
            SocketPlane::Client,
            FrameFlags::empty(),
            0,
            &hello_env,
            true,
        )
        .map_err(|e| e.to_string())?;
        let (_, sh_env) =
            read_wire_frame(&mut raw_stream, true, &mut recv_seq).map_err(|e| e.to_string())?;
        assert_eq!(sh_env.kind, KIND_SERVER_HELLO);
        let sh: ServerHello =
            postcard::from_bytes(&sh_env.body_bytes).map_err(|e| e.to_string())?;
        let ready = Ready {
            negotiated: sh.negotiated,
            reconnect_mac: None,
        };
        let ready_env = RpcEnvelope {
            proto_version: sh.negotiated,
            kind: KIND_READY,
            body_bytes: postcard::to_allocvec(&ready).map_err(|e| e.to_string())?,
            ext_bytes: Vec::new(),
        };
        write_wire_frame(
            &mut raw_stream,
            SocketPlane::Client,
            FrameFlags::empty(),
            1,
            &ready_env,
            true,
        )
        .map_err(|e| e.to_string())?;

        let bad_ctx = IdentityCtxTlv {
            srx_id: [0xFF; 32],
            vault_epoch: 1,
        };
        let ext_bytes = encode_ext_tlv(&[bad_ctx.to_tlv_entry()]).map_err(|e| e.to_string())?;
        let bad_env = RpcEnvelope {
            proto_version: sh.negotiated,
            kind: CMD_ID_STATUS,
            body_bytes: Vec::new(),
            ext_bytes,
        };
        write_wire_frame(
            &mut raw_stream,
            SocketPlane::Client,
            FrameFlags::empty(),
            2,
            &bad_env,
            false,
        )
        .map_err(|e| e.to_string())?;
        let (resp_hdr, resp_env) =
            read_wire_frame(&mut raw_stream, false, &mut recv_seq).map_err(|e| e.to_string())?;
        assert!(resp_hdr.flags.contains(FrameFlags::ERROR));
        let err_text = String::from_utf8_lossy(&resp_env.body_bytes);
        assert!(err_text.contains("identity context SrxId mismatch"));

        // Unlink and confirm inactive.
        let unlink_bytes = client
            .call_raw(CMD_ID_UNLINK, Vec::new())
            .map_err(|e| format!("unlink: {e}"))?;
        let unlink: IdUnlinkResp =
            serde_json::from_slice(&unlink_bytes).map_err(|e| e.to_string())?;
        assert!(unlink.unlinked);
        let _ = client.call_raw(CMD_SHUTDOWN, Vec::new());
        Ok(())
    })
    .await;

    shutdown.notify_waiters();
    let _ = server_task.await;
    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    join_res.map_err(|e| format!("spawn_blocking join: {e}"))??;
    Ok(())
}
