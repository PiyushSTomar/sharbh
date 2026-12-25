//! CI parity proof between real `CedarPolicyEngine` (`baseline.cedar`) and
//! the zero-dependency WASM studio micro-evaluator (`crates/srx-island`).

#[allow(dead_code)]
#[path = "../../srx-island/src/lib.rs"]
mod srx_island;

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use srx_island::PolicyStudio;
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, ContentDigest, DeclassificationReceipt,
    EgressTier, PolicyContext, PolicyEngine, PolicyRequest, PolicyVerdict, SandboxTier, SessionId,
    SurfaceKind, TrustRank,
};
use std::collections::BTreeSet;

const NOW_NS: i64 = 1_700_000_000_000_000_000;

const FLAG_TAINTED: u32 = 1;
const FLAG_PROTECTED_PATH: u32 = 2;
const FLAG_VOICE_CONFIRMED: u32 = 4;
const FLAG_HUMAN_APPROVED: u32 = 8;
const FLAG_BIOMETRIC: u32 = 16;
const FLAG_PINNED_ALLOWLIST: u32 = 32;
const FLAG_DECLASSIFIED: u32 = 64;

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[0x42u8; 32])
}

fn engine() -> CedarPolicyEngine {
    let key = signing_key().verifying_key().to_bytes();
    CedarPolicyEngine::new(key).unwrap_or_else(|e| panic!("CedarPolicyEngine::new failed: {e}"))
}

fn make_receipt(scope: &str, digest: ContentDigest, risk: ActionRisk) -> DeclassificationReceipt {
    let sk = signing_key();
    let mut receipt = DeclassificationReceipt {
        receipt_id: [9u8; 16],
        source_digest: digest,
        destination_scope: scope.into(),
        action_risk: risk,
        approved_by: "sarvex".into(),
        expires_ns: NOW_NS + 60_000_000_000,
        signature: [0u8; 64],
    };
    let mut h = Sha256::new();
    h.update(b"srx.declass.v1");
    h.update(receipt.receipt_id);
    h.update(receipt.source_digest.0);
    h.update((receipt.destination_scope.len() as u64).to_le_bytes());
    h.update(receipt.destination_scope.as_bytes());
    h.update([receipt.action_risk as u8]);
    h.update((receipt.approved_by.len() as u64).to_le_bytes());
    h.update(receipt.approved_by.as_bytes());
    h.update(receipt.expires_ns.to_le_bytes());
    let d = h.finalize();
    let mut msg = [0u8; 32];
    msg.copy_from_slice(&d);
    receipt.signature = sk.sign(&msg).to_bytes();
    receipt
}

fn to_policy_request(
    principal: u32,
    action: u32,
    autonomy: u32,
    tier: u32,
    egress: u32,
    flags: u32,
) -> PolicyRequest {
    let principal_type = match principal {
        0 => "Agent",
        1 => "Worker",
        2 => "Plugin",
        3 | 4 => "Peer",
        _ => "User",
    };
    let action_name = match action {
        0 => "ExecCommand",
        1 => "WriteFile",
        2 => "ForcePush",
        3 => "EgressHttp",
        4 => "InjectSecret",
        5 => "InstallPlugin",
        6 => "MutatePlan",
        7 => "DispatchPlanTask",
        8 => "ConfirmDestructive",
        _ => "ReadWallboard",
    };
    let autonomy_mode = match autonomy {
        1 => AutonomyMode::DarkFactory,
        _ => AutonomyMode::PairXp,
    };
    let agent_mode = match autonomy {
        2 => AgentMode::Plan,
        _ => AgentMode::Build,
    };
    let sandbox_tier = match tier {
        0 => SandboxTier::Tier1MicroVm,
        1 => SandboxTier::Tier2OsSandbox,
        _ => SandboxTier::Tier3WorktreeOnly,
    };
    let egress_tier = match egress {
        0 => EgressTier::AirgapLocal,
        1 => EgressTier::LanVpnMesh,
        _ => EgressTier::InternetRelay,
    };

    let tainted = (flags & FLAG_TAINTED) != 0;
    let protected = (flags & FLAG_PROTECTED_PATH) != 0;
    let voice = (flags & FLAG_VOICE_CONFIRMED) != 0;
    let approved = (flags & FLAG_HUMAN_APPROVED) != 0;
    let biometric = (flags & FLAG_BIOMETRIC) != 0;
    let pinned = (flags & FLAG_PINNED_ALLOWLIST) != 0;
    let declassified = (flags & FLAG_DECLASSIFIED) != 0;

    let (resource_type, resource_id) = match action {
        1 | 6 => ("File", if protected { "AGENTS.md" } else { "src/lib.rs" }),
        2 => ("Repo", "main"),
        _ => ("Endpoint", "api.example.com"),
    };
    let action_risk = match action {
        3 | 4 => ActionRisk::NetworkRead,
        _ => ActionRisk::ExternalMutation,
    };
    let digest = ContentDigest([0x77u8; 32]);
    let receipt = if declassified {
        Some(make_receipt(resource_id, digest, action_risk))
    } else {
        None
    };

    PolicyRequest {
        principal_type: principal_type.into(),
        principal_id: "studio-p1".into(),
        action: action_name.into(),
        resource_type: resource_type.into(),
        resource_id: resource_id.into(),
        context: PolicyContext {
            session_id: SessionId([1u8; 16]),
            autonomy_mode,
            sandbox_tier,
            egress_tier,
            agent_mode,
            tainted_by_untrusted_read: tainted,
            action_consumes_tainted_input: tainted,
            target_is_pinned_llm_provider: false,
            source_trust_rank: if tainted {
                TrustRank::UntrustedExternal
            } else {
                TrustRank::OperatorSigned
            },
            action_risk,
            human_approved: approved,
            hardware_biometric_verified: biometric,
            voice_confirmed: voice,
            has_verified_tier3_override: false,
            pinned_allowlist_match: pinned,
            room_shared: false,
            scrubbed_clean: false,
            surface_kind: if principal == 4 {
                SurfaceKind::TvKiosk
            } else {
                SurfaceKind::DesktopGui
            },
            peer_role: "Operator".into(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: Some(digest),
            declassification: receipt,
        },
    }
}

fn eval_island(
    principal: u32,
    action: u32,
    autonomy: u32,
    tier: u32,
    egress: u32,
    flags: u32,
) -> (u32, BTreeSet<String>) {
    let mut studio = PolicyStudio::new();
    let rc = studio.evaluate(principal, action, autonomy, tier, egress, flags);
    let text =
        std::str::from_utf8(studio.output_bytes()).unwrap_or_else(|e| panic!("utf8 receipt: {e}"));
    let val: serde_json::Value =
        serde_json::from_str(text).unwrap_or_else(|e| panic!("json receipt: {e}\n{text}"));
    let forbids = val["forbid_rules"]
        .as_array()
        .unwrap_or_else(|| panic!("forbid_rules missing"))
        .iter()
        .filter_map(|v| v.as_str().map(ToOwned::to_owned))
        .collect();
    (rc, forbids)
}

#[test]
fn studio_micro_evaluator_matches_cedar_policy_engine_exactly() {
    let eng = engine();

    let cases: &[(&str, u32, u32, u32, u32, u32, u32)] = &[
        // All 6 studio presets (must match boot.rs PRESETS)
        ("preset-0-inv2-dark-tier3", 0, 0, 1, 2, 1, 0),
        ("preset-1-inv3b-tainted-exec", 0, 0, 0, 1, 1, FLAG_TAINTED),
        ("preset-2-inv1-agent-force-push", 0, 2, 0, 1, 1, 0),
        ("preset-3-inv5a-airgap-egress", 0, 3, 0, 1, 0, 0),
        (
            "preset-4-inv4-voice-only",
            5,
            8,
            0,
            1,
            1,
            FLAG_VOICE_CONFIRMED,
        ),
        (
            "preset-5-clean-write-allow",
            0,
            1,
            0,
            1,
            1,
            FLAG_PINNED_ALLOWLIST,
        ),
        // inv-1 across non-human principals
        ("inv1-worker", 1, 2, 0, 1, 1, 0),
        ("inv1-plugin", 2, 2, 0, 1, 1, 0),
        ("inv1-peer-with-bio", 3, 2, 0, 1, 1, FLAG_BIOMETRIC),
        // inv-3 tainted egress & secret injection
        ("inv3-tainted-egress", 0, 3, 0, 1, 1, FLAG_TAINTED),
        (
            "inv3-tainted-secret-pinned",
            0,
            4,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_PINNED_ALLOWLIST,
        ),
        (
            "inv3-tainted-egress-declass",
            0,
            3,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_DECLASSIFIED,
        ),
        // inv-3a unpinned secret inject
        ("inv3a-unpinned-secret-airgap", 0, 4, 0, 1, 0, 0),
        ("inv3a-unpinned-secret-lan", 0, 4, 0, 1, 1, 0),
        // inv-3b tainted install plugin
        ("inv3b-tainted-install", 0, 5, 0, 1, 1, FLAG_TAINTED),
        (
            "inv3b-tainted-exec-approved",
            0,
            0,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_HUMAN_APPROVED,
        ),
        // inv-3c protected path write & mutate plan
        (
            "inv3c-write-protected",
            0,
            1,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_PROTECTED_PATH,
        ),
        (
            "inv3c-mutate-protected",
            0,
            6,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_PROTECTED_PATH,
        ),
        ("inv3c-write-unprotected", 0, 1, 0, 1, 1, FLAG_TAINTED),
        (
            "inv3c-write-protected-declass",
            0,
            1,
            0,
            1,
            1,
            FLAG_TAINTED | FLAG_PROTECTED_PATH | FLAG_DECLASSIFIED,
        ),
        // inv-3e plan dispatch non-human & receipt
        ("inv3e-agent-no-receipt", 0, 7, 0, 1, 1, 0),
        ("inv3e-agent-with-receipt", 0, 7, 0, 1, 1, FLAG_DECLASSIFIED),
        ("inv3e-human-no-receipt", 5, 7, 0, 1, 1, 0),
        ("inv3e-human-with-receipt", 5, 7, 0, 1, 1, FLAG_DECLASSIFIED),
        // inv-4 voice-only mutation
        ("inv4-voice-exec", 0, 0, 0, 1, 1, FLAG_VOICE_CONFIRMED),
        (
            "inv4-voice-approved-allow",
            5,
            8,
            0,
            1,
            1,
            FLAG_VOICE_CONFIRMED | FLAG_HUMAN_APPROVED,
        ),
        // inv-5 egress require approval & inv-5a airgap
        ("inv5-egress-lan-ask", 0, 3, 0, 1, 1, 0),
        ("inv5-egress-internet-ask", 1, 3, 0, 1, 2, 0),
        (
            "inv5-egress-approved-allow",
            0,
            3,
            0,
            1,
            1,
            FLAG_HUMAN_APPROVED,
        ),
        ("inv5a-airgap-install", 2, 5, 0, 1, 0, 0),
        // inv-6 TvKiosk wallboard only
        ("inv6-tv-exec-deny", 4, 0, 0, 1, 1, 0),
        ("inv6-tv-wallboard-allow", 4, 9, 0, 1, 1, 0),
        // inv-8 peer biometric required
        ("inv8-peer-confirm-no-bio", 3, 8, 0, 1, 1, 0),
        ("inv8-peer-confirm-with-bio", 3, 8, 0, 1, 1, FLAG_BIOMETRIC),
        ("inv8-peer-mutate-no-bio", 3, 6, 0, 1, 1, 0),
        // inv-9 PlanReadOnly + inv-9b egress & secret
        ("inv9-plan-write-deny", 0, 1, 2, 1, 1, 0),
        ("inv9-plan-exec-deny", 0, 0, 2, 1, 1, 0),
        ("inv9b-plan-egress-deny", 0, 3, 2, 1, 1, 0),
        (
            "inv9b-plan-egress-pinned-approved-allow",
            0,
            3,
            2,
            1,
            1,
            FLAG_PINNED_ALLOWLIST | FLAG_HUMAN_APPROVED,
        ),
        (
            "inv9b-plan-secret-deny",
            0,
            4,
            2,
            1,
            1,
            FLAG_PINNED_ALLOWLIST,
        ),
        // Clean allow cases
        ("clean-human-force-push", 5, 2, 0, 1, 1, 0),
        ("clean-dark-tier2", 0, 1, 1, 1, 1, 0),
    ];

    for &(name, p, a, au, t, e, f) in cases {
        let req = to_policy_request(p, a, au, t, e, f);
        let cedar = eng
            .evaluate(&req, NOW_NS)
            .unwrap_or_else(|err| panic!("{name}: Cedar eval failed: {err}"));
        let (island_rc, island_forbids) = eval_island(p, a, au, t, e, f);

        let cedar_rc = match cedar.verdict {
            PolicyVerdict::Permit => 1u32,
            PolicyVerdict::Forbid { .. } | PolicyVerdict::RequireDeclassification { .. } => 2u32,
            PolicyVerdict::RequireApproval { .. } => 3u32,
        };
        assert_eq!(
            island_rc, cedar_rc,
            "{name}: verdict mismatch (island={island_rc}, cedar={:?}, cedar_ids={:?}, island_forbids={island_forbids:?})",
            cedar.verdict, cedar.determining_policy_ids
        );

        let cedar_forbids: BTreeSet<String> = cedar
            .determining_policy_ids
            .iter()
            .filter(|id| id.starts_with("inv-") && *id != "inv-5-egress-require-approval")
            .cloned()
            .collect();
        assert_eq!(
            island_forbids, cedar_forbids,
            "{name}: forbid rule IDs mismatch (island={island_forbids:?}, cedar={cedar_forbids:?})"
        );
    }
}

#[test]
fn boot_js_presets_match_studio_parity_order() {
    let js = srx_island::boot::STUDIO_BOOT_JS;
    for expected in [
        "[\"org-mdm\",\"optical\",\"grammar\",\"scrub\"]",
        "dataset?.v",
        "studio_eval_org",
        "studio_optical_encode",
        "studio_eval_vault",
    ] {
        assert!(
            js.contains(expected),
            "STUDIO_BOOT_JS missing expected symbol {expected}"
        );
    }
}

#[test]
fn vault_rules_match_baseline_cedar_exactly() {
    use srx_policy::IdentityPolicyContext;
    let eng = engine();
    let cases: &[(u32, u32, u32, u32, u32, &str)] = &[
        (0, 0, 4, 1, 1, "tv-read-vault0-allow"),
        (0, 1, 4, 1, 1, "tv-read-vault1-deny"),
        (1, 0, 4, 1, 1, "tv-write-vault0-deny"),
        (0, 0, 4, 1, 2, "airgap-read-deny"),
        (1, 1, 4, 1, 2, "airgap-write-deny"),
        (2, 0, 3, 1, 0, "bind-untrusted-deny"),
        (2, 0, 4, 1, 0, "bind-operator-allow"),
        (1, 2, 4, 1, 0, "policy-write-no-approval-deny"),
        (1, 2, 4, 1, 4, "policy-write-approved-allow"),
        (0, 3, 4, 0, 0, "secrets-read-unattested-deny"),
        (0, 3, 4, 1, 0, "secrets-read-attested-allow"),
        (1, 4, 4, 1, 8, "history-scrub-preview-allow"),
    ];
    for &(action, kind, rank, att, flags, name) in cases {
        let (island_rc, island_json, _) =
            srx_island::vault::evaluate_vault_request(action, kind, rank, att, flags);
        let action_str = match action {
            0 => "SyncVaultRead",
            1 => "SyncVaultWrite",
            _ => "BindIdentity",
        };
        let kind_str = srx_island::vault::vault_kind_name(kind);
        let mut req = PolicyRequest {
            principal_type: if (flags & 1) != 0 { "Peer" } else { "User" }.to_owned(),
            principal_id: "parity-vault".to_owned(),
            action: action_str.to_owned(),
            resource_type: if action == 2 { "Peer" } else { "SyncVault" }.to_owned(),
            resource_id: "vault-0".to_owned(),
            context: PolicyContext {
                session_id: SessionId([0u8; 16]),
                autonomy_mode: AutonomyMode::PairXp,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: if (flags & 2) != 0 {
                    EgressTier::AirgapLocal
                } else {
                    EgressTier::LanVpnMesh
                },
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: if rank >= 4 {
                    TrustRank::OperatorSigned
                } else {
                    TrustRank::RepoUnverified
                },
                action_risk: if action == 0 {
                    ActionRisk::ReadOnly
                } else {
                    ActionRisk::ExternalMutation
                },
                human_approved: false,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: false,
                room_shared: false,
                scrubbed_clean: false,
                surface_kind: if (flags & 1) != 0 {
                    SurfaceKind::TvKiosk
                } else {
                    SurfaceKind::DesktopGui
                },
                peer_role: if (flags & 1) != 0 {
                    "KioskViewer"
                } else {
                    "Operator"
                }
                .to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let attrs = IdentityPolicyContext {
            sync_vault_id: Some("vault-0".to_owned()),
            sync_vault_kind: Some(kind_str.to_owned()),
            has_approval_receipt: (flags & 4) != 0,
            attestation_tier: att as u8,
            ..IdentityPolicyContext::default()
        };
        if action == 2 {
            req.resource_id = "peer-0".to_owned();
        }
        let cedar = eng
            .evaluate_with_identity_attrs(&req, &attrs, NOW_NS)
            .unwrap_or_else(|e| panic!("{name}: Cedar eval failed: {e}"));
        let cedar_rc = match cedar.verdict {
            PolicyVerdict::Permit => 1u32,
            _ => 2u32,
        };
        assert_eq!(
            island_rc, cedar_rc,
            "{name}: vault verdict mismatch (island={island_rc}, cedar={:?}, ids={:?}, json={island_json})",
            cedar.verdict, cedar.determining_policy_ids
        );
    }
}
