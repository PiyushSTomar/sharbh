#![forbid(unsafe_code)]

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, MeshPolicyContext, PluginCrlState, PluginEntityAttrs, PolicyContext, PolicyRequest,
    PolicyVerdict, SandboxTier, SessionId, SurfaceKind, TrustRank, inspect_cedar_policies,
};
use std::collections::BTreeSet;

fn engine() -> CedarPolicyEngine {
    CedarPolicyEngine::new([7u8; 32]).unwrap_or_else(|e| panic!("init cedar engine: {e}"))
}

fn base_req(principal_type: &str, action: &str, resource_type: &str) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "p1".to_owned(),
        action: action.to_owned(),
        resource_type: resource_type.to_owned(),
        resource_id: "r1".to_owned(),
        context: PolicyContext {
            session_id: SessionId([1u8; 16]),
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::LanVpnMesh,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::VerifiedArtifact,
            action_risk: ActionRisk::ExternalMutation,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: false,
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

fn allowed_peer_mesh(tier: &str) -> MeshPolicyContext {
    MeshPolicyContext {
        target_peer_trust_tier: Some(tier.to_owned()),
        target_peer_verified: true,
        target_peer_revoked: false,
        mesh_allow_compute: true,
        mesh_allow_infer: true,
        ..MeshPolicyContext::default()
    }
}

#[test]
fn strict_schema_validation_passes_for_baseline_policies() {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)
        .unwrap_or_else(|e| panic!("strict cedar validation failed: {e}"));
    for expected in [
        "inv-15a-mesh-airgap-forbid",
        "inv-15b-mesh-team-compute-microvm",
        "inv-15c-mesh-local-private-optin",
        "inv-15d-mesh-role-and-cap-gate",
        "inv-15e-mesh-target-peer-verified",
    ] {
        assert!(
            metas.iter().any(|m| m.id == expected && m.is_forbid),
            "missing forbid rule {expected}"
        );
    }
}

#[test]
fn inv_15a_and_inv_5a_block_mesh_under_airgap_local() {
    let eng = engine();
    let mesh = allowed_peer_mesh("PersonalFleet");
    for (p, a, r) in [
        ("User", "DispatchMeshJob", "Peer"),
        ("Agent", "DispatchMeshJob", "Peer"),
        ("Peer", "AcceptMeshJob", "MeshJob"),
        ("Agent", "OffloadInference", "Peer"),
        ("User", "PairMeshPeer", "Peer"),
    ] {
        let mut req = base_req(p, a, r);
        req.context.egress_tier = EgressTier::AirgapLocal;
        let dec = eng
            .evaluate_with_mesh(&req, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval {a}: {e}"));
        assert!(
            matches!(dec.verdict, PolicyVerdict::Forbid { .. }),
            "expected forbid for {p}/{a}/{r} under AirgapLocal, got {:?}",
            dec.verdict
        );
    }
}

#[test]
fn inv_15b_blocks_team_peer_compute_until_tier1_microvm() {
    let eng = engine();
    let req = base_req("User", "DispatchMeshJob", "Peer");
    let mut mesh = allowed_peer_mesh("TeamPeer");
    mesh.donor_sandbox_tier = "Tier2OsSandbox".to_owned();
    let denied = eng
        .evaluate_with_mesh(&req, &mesh, 10)
        .unwrap_or_else(|e| panic!("eval denied: {e}"));
    assert!(matches!(denied.verdict, PolicyVerdict::Forbid { .. }));

    mesh.donor_sandbox_tier = "Tier1MicroVm".to_owned();
    let allowed = eng
        .evaluate_with_mesh(&req, &mesh, 10)
        .unwrap_or_else(|e| panic!("eval allowed: {e}"));
    assert_eq!(allowed.verdict, PolicyVerdict::Permit);
}

#[test]
fn inv_15c_enforces_local_private_personal_fleet_optin() {
    let eng = engine();
    let req = base_req("User", "OffloadInference", "Peer");
    let mut mesh = allowed_peer_mesh("PersonalFleet");
    mesh.mesh_is_local_private = true;

    // Default local-only scope must deny.
    let d1 = eng
        .evaluate_with_mesh(&req, &mesh, 10)
        .unwrap_or_else(|e| panic!("eval default scope: {e}"));
    assert!(matches!(d1.verdict, PolicyVerdict::Forbid { .. }));

    // Opt-in + PersonalMeshSupervised + PersonalFleet permits.
    mesh.mesh_private_scope = "personal-fleet".to_owned();
    mesh.mesh_runtime_class = "PersonalMeshSupervised".to_owned();
    let ok = eng
        .evaluate_with_mesh(&req, &mesh, 10)
        .unwrap_or_else(|e| panic!("eval opt-in: {e}"));
    assert_eq!(ok.verdict, PolicyVerdict::Permit);

    // TeamPeer with opt-in still fails closed.
    mesh.target_peer_trust_tier = Some("TeamPeer".to_owned());
    let d2 = eng
        .evaluate_with_mesh(&req, &mesh, 10)
        .unwrap_or_else(|e| panic!("eval team private: {e}"));
    assert!(matches!(d2.verdict, PolicyVerdict::Forbid { .. }));
}

#[test]
fn inv_15d_blocks_observer_kiosk_roles_and_disabled_flags() {
    let eng = engine();
    let req = base_req("User", "OffloadInference", "Peer");

    let mut obs_res = allowed_peer_mesh("PersonalFleet");
    obs_res.target_peer_role = Some("Observer".to_owned());
    assert!(matches!(
        eng.evaluate_with_mesh(&req, &obs_res, 10)
            .unwrap_or_else(|e| panic!("eval observer res: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let mut no_infer = allowed_peer_mesh("PersonalFleet");
    no_infer.mesh_allow_infer = false;
    assert!(matches!(
        eng.evaluate_with_mesh(&req, &no_infer, 10)
            .unwrap_or_else(|e| panic!("eval no_infer: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let mut kiosk_principal = base_req("Peer", "AcceptMeshJob", "MeshJob");
    kiosk_principal.context.peer_role = "KioskViewer".to_owned();
    let mut mesh = allowed_peer_mesh("PersonalFleet");
    mesh.job_clean_head = true;
    assert!(matches!(
        eng.evaluate_with_mesh(&kiosk_principal, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval kiosk principal: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let accept_req = base_req("Peer", "AcceptMeshJob", "MeshJob");
    mesh.mesh_allow_compute = false;
    assert!(matches!(
        eng.evaluate_with_mesh(&accept_req, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval no_compute: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let dispatch_no_compute = base_req("User", "DispatchMeshJob", "Peer");
    assert!(matches!(
        eng.evaluate_with_mesh(&dispatch_no_compute, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval dispatch no_compute: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));
}

#[test]
fn inv_15e_inv_3_inv_4_inv_9_and_inv_11d_enforce_fail_closed_rules() {
    let eng = engine();
    let mesh = allowed_peer_mesh("PersonalFleet");

    // inv-15e: revoked or unverified target peer.
    let req = base_req("User", "DispatchMeshJob", "Peer");
    let mut revoked = mesh.clone();
    revoked.target_peer_revoked = true;
    assert!(matches!(
        eng.evaluate_with_mesh(&req, &revoked, 10)
            .unwrap_or_else(|e| panic!("eval revoked: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));
    let mut unverified = mesh.clone();
    unverified.target_peer_verified = false;
    assert!(matches!(
        eng.evaluate_with_mesh(&req, &unverified, 10)
            .unwrap_or_else(|e| panic!("eval unverified: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // inv-3: tainted input without declassification receipt.
    let mut tainted = base_req("Agent", "OffloadInference", "Peer");
    tainted.context.action_consumes_tainted_input = true;
    assert!(matches!(
        eng.evaluate_with_mesh(&tainted, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval tainted: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // inv-4: voice-only confirmation without human approval.
    let mut voice = base_req("User", "DispatchMeshJob", "Peer");
    voice.context.voice_confirmed = true;
    assert!(matches!(
        eng.evaluate_with_mesh(&voice, &mesh, 10)
            .unwrap_or_else(|e| panic!("eval voice: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // inv-9-plan-explore-readonly: Agent in Plan/Explore modes.
    for mode in [AgentMode::Plan, AgentMode::Explore] {
        let mut ro = base_req("Agent", "DispatchMeshJob", "Peer");
        ro.context.agent_mode = mode;
        assert!(matches!(
            eng.evaluate_with_mesh(&ro, &mesh, 10)
                .unwrap_or_else(|e| panic!("eval {mode:?}: {e}"))
                .verdict,
            PolicyVerdict::Forbid { .. }
        ));
    }

    // inv-11d remains Srx::Plugin-only on stale CRL.
    let plugin_attrs = PluginEntityAttrs {
        plugin_id: "p1".to_owned(),
        cas_digest: "a".repeat(64),
        signed: true,
        revoked: false,
        quarantined: false,
        trust_origin: "hub".to_owned(),
        repo_id: "r1".to_owned(),
        granted_caps: BTreeSet::new(),
    };
    let plugin_req = base_req("Plugin", "OffloadInference", "Endpoint");
    assert!(matches!(
        eng.evaluate_with_plugin_attrs(&plugin_req, Some(&plugin_attrs), PluginCrlState::Stale, 10)
            .unwrap_or_else(|e| panic!("eval plugin stale: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));
}

#[test]
fn inv_15b_inv_15d_and_mesh_context_validation_block_bypasses() {
    let eng = engine();

    // inv-15b covers AcceptMeshJob when principal peer or job is TeamPeer.
    let accept_job = base_req("Peer", "AcceptMeshJob", "MeshJob");
    let mut team_principal = allowed_peer_mesh("PersonalFleet");
    team_principal.principal_peer_trust_tier = "TeamPeer".to_owned();
    team_principal.job_trust_tier = Some("PersonalFleet".to_owned());
    team_principal.donor_sandbox_tier = "Tier2OsSandbox".to_owned();
    assert!(matches!(
        eng.evaluate_with_mesh(&accept_job, &team_principal, 10)
            .unwrap_or_else(|e| panic!("eval accept team principal: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));
    team_principal.donor_sandbox_tier = "Tier1MicroVm".to_owned();
    assert_eq!(
        eng.evaluate_with_mesh(&accept_job, &team_principal, 10)
            .unwrap_or_else(|e| panic!("eval accept team microvm: {e}"))
            .verdict,
        PolicyVerdict::Permit
    );

    let mut team_job = allowed_peer_mesh("PersonalFleet");
    team_job.job_trust_tier = Some("TeamPeer".to_owned());
    team_job.donor_sandbox_tier = "Tier2OsSandbox".to_owned();
    assert!(matches!(
        eng.evaluate_with_mesh(&accept_job, &team_job, 10)
            .unwrap_or_else(|e| panic!("eval accept team job: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // inv-15d blocks DispatchMeshJob targeting Observer, KioskViewer, TvKiosk, or casing variants.
    let dispatch = base_req("User", "DispatchMeshJob", "Peer");
    for role in [
        "Observer",
        "observer",
        "OBSERVER",
        "KioskViewer",
        "kiosk_viewer",
        "kiosk-viewer",
    ] {
        let mut m = allowed_peer_mesh("PersonalFleet");
        m.target_peer_role = Some(role.to_owned());
        assert!(
            matches!(
                eng.evaluate_with_mesh(&dispatch, &m, 10)
                    .unwrap_or_else(|e| panic!("eval dispatch role {role}: {e}"))
                    .verdict,
                PolicyVerdict::Forbid { .. }
            ),
            "expected forbid for target_peer_role={role}"
        );
    }
    let mut tv_target = allowed_peer_mesh("PersonalFleet");
    tv_target.target_peer_surface_kind = Some("TvKiosk".to_owned());
    assert!(matches!(
        eng.evaluate_with_mesh(&dispatch, &tv_target, 10)
            .unwrap_or_else(|e| panic!("eval tvkiosk target: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let mut lower_principal = base_req("Peer", "OffloadInference", "Peer");
    lower_principal.principal_id = "p-src".to_owned();
    lower_principal.resource_id = "p-dst".to_owned();
    lower_principal.context.peer_role = "kiosk_viewer".to_owned();
    assert!(matches!(
        eng.evaluate_with_mesh(&lower_principal, &allowed_peer_mesh("PersonalFleet"), 10)
            .unwrap_or_else(|e| panic!("eval lower principal role: {e}"))
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Self-targeting Peer -> Peer is rejected fail-closed.
    let mut self_peer = base_req("Peer", "OffloadInference", "Peer");
    self_peer.principal_id = "p1".to_owned();
    self_peer.resource_id = "p1".to_owned();
    assert!(
        eng.evaluate_with_mesh(&self_peer, &allowed_peer_mesh("PersonalFleet"), 10)
            .is_err()
    );

    // Malformed / unknown / BiDi mesh context fields fail closed before policy eval.
    let base_mesh = allowed_peer_mesh("PersonalFleet");
    let invalid_cases = [
        MeshPolicyContext {
            principal_peer_trust_tier: "teampeer".to_owned(),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            target_peer_trust_tier: Some("Unknown".to_owned()),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            job_trust_tier: Some("personal-fleet".to_owned()),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            donor_sandbox_tier: "None".to_owned(),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            mesh_private_scope: "team-fleet".to_owned(),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            mesh_runtime_class: "Direct".to_owned(),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            target_peer_surface_kind: Some("tvkiosk".to_owned()),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            target_peer_id: Some("peer\u{202e}1".to_owned()),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            job_id: Some("job\u{200b}1".to_owned()),
            ..base_mesh.clone()
        },
        MeshPolicyContext {
            target_peer_role: Some(" Member".to_owned()),
            ..base_mesh
        },
    ];
    for (idx, bad_mesh) in invalid_cases.iter().enumerate() {
        assert!(
            eng.evaluate_with_mesh(&dispatch, bad_mesh, 10).is_err(),
            "expected error for invalid mesh case {idx}"
        );
    }
}

#[test]
fn inv_15f_gates_serve_inference_shard_to_wired_dedicated_personal_fleet()
-> Result<(), Box<dyn std::error::Error>> {
    let eng = engine();
    let req = base_req("User", "ServeInferenceShard", "InferenceShard");
    let ok_mesh = MeshPolicyContext {
        mesh_allow_infer: true,
        shard_id: Some("shard-0".to_owned()),
        shard_trust_tier: "PersonalFleet".to_owned(),
        shard_donor_profile: "Dedicated".to_owned(),
        shard_link_wired: true,
        shard_rtt_us: 1_200,
        shard_bandwidth_mbps: 10_000,
        ..MeshPolicyContext::default()
    };
    assert_eq!(
        eng.evaluate_with_mesh(&req, &ok_mesh, 10)?.verdict,
        PolicyVerdict::Permit
    );

    let denied_cases = [
        ("airgap", EgressTier::AirgapLocal, ok_mesh.clone()),
        (
            "team_peer",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                shard_trust_tier: "TeamPeer".to_owned(),
                ..ok_mesh.clone()
            },
        ),
        (
            "opportunistic",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                shard_donor_profile: "Opportunistic".to_owned(),
                ..ok_mesh.clone()
            },
        ),
        (
            "wifi",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                shard_link_wired: false,
                ..ok_mesh.clone()
            },
        ),
        (
            "rtt_2001",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                shard_rtt_us: 2_001,
                ..ok_mesh.clone()
            },
        ),
        (
            "bw_4999",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                shard_bandwidth_mbps: 4_999,
                ..ok_mesh.clone()
            },
        ),
        (
            "infer_disabled",
            EgressTier::LanVpnMesh,
            MeshPolicyContext {
                mesh_allow_infer: false,
                ..ok_mesh
            },
        ),
    ];
    for (label, egress, mesh) in denied_cases {
        let mut r = req.clone();
        r.context.egress_tier = egress;
        let dec = eng.evaluate_with_mesh(&r, &mesh, 10)?;
        assert!(
            matches!(dec.verdict, PolicyVerdict::Forbid { .. }),
            "case {label} must forbid, got {:?}",
            dec.verdict
        );
    }
    Ok(())
}
