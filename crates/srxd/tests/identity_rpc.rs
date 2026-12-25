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

        // Symlinked srx-identity.db rejected by status and identity_is_active returns false.
        let db_path = state_dir.join("srx-identity.db");
        let real_db = state_dir.join("real-identity.db");
        fs::rename(&db_path, &real_db)?;
        symlink(&real_db, &db_path)?;
        assert!(!srxd::identity::identity_is_active(&state_dir));
        assert!(
            rt.handle_rpc(SocketPlane::Client, &rpc_env(CMD_ID_STATUS, vec![]))
                .is_err()
        );
    }

    let _ = fs::remove_dir_all(&state_dir);
    let _ = fs::remove_dir_all(&workspace);
    Ok(())
}
