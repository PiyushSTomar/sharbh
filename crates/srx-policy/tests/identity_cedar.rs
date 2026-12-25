#![forbid(unsafe_code)]

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, IdentityPolicyContext, LinearSecretMatcher, PolicyContext, PolicyRequest,
    PolicyVerdict, SandboxTier, ScrubStatus, SecretMatcher, SessionId, SurfaceKind, TrustRank,
    inspect_cedar_policies,
};

fn engine() -> CedarPolicyEngine {
    CedarPolicyEngine::new([11u8; 32]).unwrap_or_else(|e| panic!("init cedar engine: {e}"))
}

fn base_req(principal_type: &str, action: &str, resource_type: &str) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "p1".to_owned(),
        action: action.to_owned(),
        resource_type: resource_type.to_owned(),
        resource_id: "r1".to_owned(),
        context: PolicyContext {
            session_id: SessionId([2u8; 16]),
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::LanVpnMesh,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::VerifiedArtifact,
            action_risk: ActionRisk::ReadOnly,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: true,
            hardware_biometric_verified: true,
            voice_confirmed: false,
            pinned_allowlist_match: true,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: SurfaceKind::DesktopGui,
            peer_role: "Member".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            declassification: None,
            expected_source_digest: None,
        },
    }
}

fn vault_ctx(kind: &str) -> IdentityPolicyContext {
    IdentityPolicyContext {
        sync_vault_id: Some(format!("vault-{kind}")),
        sync_vault_kind: Some(kind.to_owned()),
        target_peer_verified: true,
        target_peer_revoked: false,
        ..IdentityPolicyContext::default()
    }
}

#[test]
fn strict_schema_validation_includes_identity_invariants() {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)
        .unwrap_or_else(|e| panic!("strict cedar validation failed: {e}"));
    for expected in [
        "inv-6-tv-kiosk-wallboard-only",
        "inv-16a-identity-tv-vault0-only",
        "inv-16b-identity-tv-readonly",
        "inv-16c-identity-airgap-block",
        "inv-16d-identity-bind-trust-rank",
        "inv-16e-identity-policy-vault-approval",
        "inv-16f-identity-secrets-vault-attestation",
        "inv-16g-identity-federation-guard",
    ] {
        assert!(
            metas.iter().any(|m| m.id == expected && m.is_forbid),
            "missing forbid rule {expected}"
        );
    }
}

#[test]
fn inv_6_and_16a_allow_tv_read_vault0_and_deny_vault1() {
    let eng = engine();

    let mut read_v0 = base_req("Peer", "SyncVaultRead", "SyncVault");
    read_v0.context.surface_kind = SurfaceKind::TvKiosk;
    read_v0.context.peer_role = "KioskViewer".to_owned();
    let d0 = eng
        .evaluate_with_identity_attrs(&read_v0, &vault_ctx("AppearanceWallboard"), 100)
        .unwrap_or_else(|e| panic!("eval tv read v0: {e}"));
    assert_eq!(d0.verdict, PolicyVerdict::Permit);

    let mut read_v1 = read_v0.clone();
    let d1 = eng
        .evaluate_with_identity_attrs(&read_v1, &vault_ctx("Workspace"), 100)
        .unwrap_or_else(|e| panic!("eval tv read v1: {e}"));
    assert!(matches!(d1.verdict, PolicyVerdict::Forbid { .. }));

    read_v1.action = "ReadFile".to_owned();
    read_v1.resource_type = "File".to_owned();
    let d_other = eng
        .evaluate_with_identity_attrs(&read_v1, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval tv read file: {e}"));
    assert!(matches!(d_other.verdict, PolicyVerdict::Forbid { .. }));
}

#[test]
fn inv_16b_denies_all_tv_kiosk_writes() {
    let eng = engine();
    let mut write_v0 = base_req("Peer", "SyncVaultWrite", "SyncVault");
    write_v0.context.surface_kind = SurfaceKind::TvKiosk;
    write_v0.context.peer_role = "KioskViewer".to_owned();
    let d = eng
        .evaluate_with_identity_attrs(&write_v0, &vault_ctx("AppearanceWallboard"), 100)
        .unwrap_or_else(|e| panic!("eval tv write v0: {e}"));
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    let mut desk_write = base_req("Peer", "SyncVaultWrite", "SyncVault");
    desk_write.context.surface_kind = SurfaceKind::DesktopGui;
    let d_desk = eng
        .evaluate_with_identity_attrs(&desk_write, &vault_ctx("Workspace"), 100)
        .unwrap_or_else(|e| panic!("eval desktop write v1: {e}"));
    assert_eq!(d_desk.verdict, PolicyVerdict::Permit);
}

#[test]
fn inv_16c_blocks_vault_sync_under_airgap_local() {
    let eng = engine();
    let mut read_airgap = base_req("User", "SyncVaultRead", "SyncVault");
    read_airgap.context.egress_tier = EgressTier::AirgapLocal;
    let d = eng
        .evaluate_with_identity_attrs(&read_airgap, &vault_ctx("AppearanceWallboard"), 100)
        .unwrap_or_else(|e| panic!("eval airgap read: {e}"));
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));

    let mut write_airgap = base_req("User", "SyncVaultWrite", "SyncVault");
    write_airgap.context.egress_tier = EgressTier::AirgapLocal;
    let d_w = eng
        .evaluate_with_identity_attrs(&write_airgap, &vault_ctx("Workspace"), 100)
        .unwrap_or_else(|e| panic!("eval airgap write: {e}"));
    assert!(matches!(d_w.verdict, PolicyVerdict::Forbid { .. }));
}

#[test]
fn inv_16d_blocks_bind_identity_from_untrusted_context() {
    let eng = engine();
    let mut req = base_req("User", "BindIdentity", "Peer");
    req.context.source_trust_rank = TrustRank::RepoUnverified;
    let denied = eng
        .evaluate_with_identity_attrs(&req, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval untrusted bind: {e}"));
    assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));

    req.context.source_trust_rank = TrustRank::OperatorSigned;
    let allowed = eng
        .evaluate_with_identity_attrs(&req, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval human bind: {e}"));
    assert_eq!(allowed.verdict, PolicyVerdict::Permit);
}

#[test]
fn secret_matcher_redacts_recovery_kit_prefix() {
    let matcher = LinearSecretMatcher::new();
    let sample = "backup key SRX-RK1-MFRGGZDFMZTWQ2LKNNWG23TPOBYXE43UOV3HO6DZPI saved";
    assert_eq!(
        matcher.scan(sample.as_bytes()),
        ScrubStatus::SecretFound { match_count: 1 }
    );
    let (redacted, count) = matcher.redact(sample);
    assert_eq!(count, 1);
    assert!(!redacted.contains("SRX-RK1-"));
    assert!(redacted.contains("[REDACTED:SRX]"));
}

#[test]
fn invalid_sync_vault_kind_fails_closed() {
    let eng = engine();
    let req = base_req("User", "SyncVaultRead", "SyncVault");
    let res = eng.evaluate_with_identity_attrs(&req, &vault_ctx("UnknownVault"), 100);
    assert!(res.is_err());
}

#[test]
fn inv_16e_requires_approval_receipt_for_security_policy_writes() {
    let eng = engine();
    let req = base_req("Peer", "SyncVaultWrite", "SyncVault");
    let mut ctx = vault_ctx("SecurityPolicy");
    ctx.has_approval_receipt = false;
    let denied = eng
        .evaluate_with_identity_attrs(&req, &ctx, 100)
        .unwrap_or_else(|e| panic!("eval policy write without receipt: {e}"));
    assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));

    ctx.has_approval_receipt = true;
    let allowed = eng
        .evaluate_with_identity_attrs(&req, &ctx, 100)
        .unwrap_or_else(|e| panic!("eval policy write with receipt: {e}"));
    assert_eq!(allowed.verdict, PolicyVerdict::Permit);
}

#[test]
fn inv_16f_requires_attestation_for_secrets_vault_and_blocks_tv_and_airgap() {
    let eng = engine();
    for action in ["SyncVaultRead", "SyncVaultWrite"] {
        let req = base_req("Peer", action, "SyncVault");
        let mut ctx = vault_ctx("Secrets");
        ctx.attestation_tier = 0;
        let denied = eng
            .evaluate_with_identity_attrs(&req, &ctx, 100)
            .unwrap_or_else(|e| panic!("eval unattested secrets {action}: {e}"));
        assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));

        ctx.attestation_tier = 1;
        let allowed = eng
            .evaluate_with_identity_attrs(&req, &ctx, 100)
            .unwrap_or_else(|e| panic!("eval attested secrets {action}: {e}"));
        assert_eq!(allowed.verdict, PolicyVerdict::Permit);
    }

    for kind in ["SecurityPolicy", "Secrets", "HistoryMemory"] {
        for action in ["SyncVaultRead", "SyncVaultWrite"] {
            let mut tv_req = base_req("Peer", action, "SyncVault");
            tv_req.context.surface_kind = SurfaceKind::TvKiosk;
            tv_req.context.peer_role = "KioskViewer".to_owned();
            let mut ctx = vault_ctx(kind);
            ctx.has_approval_receipt = true;
            ctx.attestation_tier = 2;
            let d_tv = eng
                .evaluate_with_identity_attrs(&tv_req, &ctx, 100)
                .unwrap_or_else(|e| panic!("eval tv {kind} {action}: {e}"));
            assert!(matches!(d_tv.verdict, PolicyVerdict::Forbid { .. }));

            let mut air_req = base_req("User", action, "SyncVault");
            air_req.context.egress_tier = EgressTier::AirgapLocal;
            let d_air = eng
                .evaluate_with_identity_attrs(&air_req, &ctx, 100)
                .unwrap_or_else(|e| panic!("eval airgap {kind} {action}: {e}"));
            assert!(matches!(d_air.verdict, PolicyVerdict::Forbid { .. }));
        }
    }
}

#[test]
fn inv_16g_guards_federation_bind_against_untrusted_airgap_and_tv() {
    let eng = engine();

    // Permitted: OperatorSigned + LanVpnMesh + DesktopGui.
    let mut ok_req = base_req("Peer", "BindFederation", "Peer");
    ok_req.context.source_trust_rank = TrustRank::OperatorSigned;
    ok_req.context.egress_tier = EgressTier::LanVpnMesh;
    ok_req.context.surface_kind = SurfaceKind::DesktopGui;
    let d_ok = eng
        .evaluate_with_identity_attrs(&ok_req, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval bind federation ok: {e}"));
    assert_eq!(d_ok.verdict, PolicyVerdict::Permit);

    // Denied: sourceTrustRank < 4.
    let mut untrusted = ok_req.clone();
    untrusted.context.source_trust_rank = TrustRank::VerifiedArtifact;
    let d_rank = eng
        .evaluate_with_identity_attrs(&untrusted, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval bind federation rank: {e}"));
    assert!(matches!(d_rank.verdict, PolicyVerdict::Forbid { .. }));

    // Denied: AirgapLocal.
    let mut airgap = ok_req.clone();
    airgap.context.egress_tier = EgressTier::AirgapLocal;
    let d_air = eng
        .evaluate_with_identity_attrs(&airgap, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval bind federation airgap: {e}"));
    assert!(matches!(d_air.verdict, PolicyVerdict::Forbid { .. }));

    // Denied: TvKiosk.
    let mut tv = ok_req;
    tv.context.surface_kind = SurfaceKind::TvKiosk;
    let d_tv = eng
        .evaluate_with_identity_attrs(&tv, &IdentityPolicyContext::default(), 100)
        .unwrap_or_else(|e| panic!("eval bind federation tv: {e}"));
    assert!(matches!(d_tv.verdict, PolicyVerdict::Forbid { .. }));
}
