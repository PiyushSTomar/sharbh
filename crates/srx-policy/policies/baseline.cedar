// Baseline Sharbh kernel invariants (specs/sandbox.md Section 3.2).

// Invariant 1: Hard-deny ForcePush for all non-human principals.
@id("inv-1-force-push-non-human")
forbid (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent ||
    principal is Srx::Worker ||
    principal is Srx::Plugin ||
    principal is Srx::Peer
};

// Invariant 2: Hard-block DarkFactory paired with SandboxTier 3 without verified override.
@id("inv-2-dark-factory-tier3")
forbid (
    principal,
    action,
    resource
) when {
    context.axes.autonomyMode == "DarkFactory" &&
    context.axes.sandboxTier == "Tier3WorktreeOnly" &&
    !context.hasVerifiedTier3Override
};

// Invariant 3: Block tainted high-risk egress and tool actions without receipt or approval.
@id("inv-3-tainted-egress-and-tools")
forbid (
    principal,
    action in [
        Srx::Action::"EgressHttp",
        Srx::Action::"CallMcp",
        Srx::Action::"CallA2a",
        Srx::Action::"InvokeTool",
        Srx::Action::"InjectSecret",
        Srx::Action::"FetchBlob",
        Srx::Action::"SeedBlob",
        Srx::Action::"BundleExport",
        Srx::Action::"ProximitySync",
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"PairMeshPeer",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    context.actionConsumesTaintedInput &&
    !(context.targetIsPinnedLlmProvider && context.actionRisk == 3) &&
    !context.humanApproved &&
    !context.declassified
};

// Invariant 3a: Forbid secret injection outside pinned allowlist endpoints.
@id("inv-3a-unpinned-secret-inject")
forbid (
    principal,
    action == Srx::Action::"InjectSecret",
    resource
) when {
    !context.pinnedAllowlistMatch
};

// Invariant 3b: Block tainted ExecCommand and InstallPlugin in all egress tiers.
@id("inv-3b-tainted-exec-or-install")
forbid (
    principal,
    action in [
        Srx::Action::"ExecCommand",
        Srx::Action::"InstallPlugin"
    ],
    resource
) when {
    context.actionConsumesTaintedInput &&
    !context.humanApproved &&
    !context.declassified
};

// Invariant 3c: Protect instruction, build, and plan paths from tainted writes and plan mutations.
@id("inv-3c-protected-path-write")
forbid (
    principal,
    action in [Srx::Action::"WriteFile", Srx::Action::"MutatePlan", Srx::Action::"InlineEdit"],
    resource
) when {
    context.actionConsumesTaintedInput &&
    context.protectedPath &&
    !context.humanApproved &&
    !context.declassified
};

// Invariant 3d: Block Peer raw prompt reads unless RoomShared and ScrubStatus::Clean.
@id("inv-3d-peer-provenance-read")
forbid (
    principal is Srx::Peer,
    action == Srx::Action::"ReadProvenance",
    resource
) when {
    !context.roomShared || !context.scrubbedClean
};

// Invariant 3e: Only User or verified non-TvKiosk Peer may dispatch plan tasks, pinned to a DeclassificationReceipt.
@id("inv-3e-plan-dispatch-non-human")
forbid (
    principal,
    action == Srx::Action::"DispatchPlanTask",
    resource
) when {
    principal is Srx::Agent ||
    principal is Srx::Worker ||
    principal is Srx::Plugin
};

@id("inv-3e-plan-dispatch-receipt")
forbid (
    principal,
    action == Srx::Action::"DispatchPlanTask",
    resource
) when {
    !context.declassified
};

// Invariant 4: Forbid voice-only confirmation for ExternalMutation or higher risk actions.
@id("inv-4-voice-only-mutation")
forbid (
    principal,
    action in [
        Srx::Action::"ExecCommand",
        Srx::Action::"InstallPlugin",
        Srx::Action::"EgressHttp",
        Srx::Action::"InjectSecret",
        Srx::Action::"ForcePush",
        Srx::Action::"PromoteTier",
        Srx::Action::"ConfirmDestructive",
        Srx::Action::"MutatePlan",
        Srx::Action::"DispatchPlanTask",
        Srx::Action::"FetchBlob",
        Srx::Action::"SeedBlob",
        Srx::Action::"BundleExport",
        Srx::Action::"BundleImport",
        Srx::Action::"BundlePromote",
        Srx::Action::"ProximitySync",
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"PairMeshPeer",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    context.voiceConfirmed && !context.humanApproved
};

// Invariant 5a: Forbid non-human outbound egress, MCP calls, secret injection, and plugin install in AirgapLocal.
// Normative caller rule: future srx-mcp / AgentPolicyGate callers block stdio MCP under EgressTier::AirgapLocal.
// Native Sharbh tools stay enabled. Worker IPC skips EgressHttp.
@id("inv-5a-airgap-forbid-egress")
forbid (
    principal,
    action in [
        Srx::Action::"EgressHttp",
        Srx::Action::"CallA2a",
        Srx::Action::"CallMcp",
        Srx::Action::"InjectSecret",
        Srx::Action::"InstallPlugin",
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    context.axes.egressTier == "AirgapLocal"
};

// Invariant 5: Require approval advice for outbound egress, secret injection, and plugins.
@id("inv-5-egress-require-approval")
@advice("require_approval")
permit (
    principal,
    action in [
        Srx::Action::"EgressHttp",
        Srx::Action::"CallA2a",
        Srx::Action::"InjectSecret",
        Srx::Action::"InstallPlugin",
        Srx::Action::"FetchBlob",
        Srx::Action::"SeedBlob"
    ],
    resource
) when {
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    context.axes.egressTier != "AirgapLocal"
};

// Invariant 6: Restrict TvKiosk peers strictly to ReadWallboard and Vault 0 SyncVaultRead.
@id("inv-6-tv-kiosk-wallboard-only")
forbid (
    principal is Srx::Peer,
    action,
    resource
) when {
    principal.surfaceKind == "TvKiosk" &&
    action != Srx::Action::"ReadWallboard" &&
    !(action == Srx::Action::"SyncVaultRead" &&
      resource is Srx::SyncVault &&
      resource.vaultKind == "AppearanceWallboard")
};

// Invariant 7: Universal deny for revoked peers.
@id("inv-7-revoked-peer")
forbid (
    principal is Srx::Peer,
    action,
    resource
) when {
    principal.revoked
};

// Invariant 7a: Universal deny for unverified peers.
@id("inv-7a-unverified-peer")
forbid (
    principal is Srx::Peer,
    action,
    resource
) when {
    !principal.verified
};

// Invariant 8: Remote destructive and plan-dispatch actions require hardware-backed biometric verification.
@id("inv-8-peer-biometric-required")
forbid (
    principal is Srx::Peer,
    action in [
        Srx::Action::"ConfirmDestructive",
        Srx::Action::"PromoteTier",
        Srx::Action::"ForcePush",
        Srx::Action::"MutatePlan",
        Srx::Action::"DispatchPlanTask",
        Srx::Action::"BundleExport",
        Srx::Action::"BundleImport",
        Srx::Action::"BundlePromote",
        Srx::Action::"ProximitySync"
    ],
    resource
) when {
    !context.hardwareBiometricVerified
};

// Invariant 9: Plan and Explore agent modes block all write, exec, and mutation actions.
@id("inv-9-plan-explore-readonly")
forbid (
    principal is Srx::Agent,
    action in [
        Srx::Action::"WriteFile",
        Srx::Action::"InlineEdit",
        Srx::Action::"ExecCommand",
        Srx::Action::"ForcePush",
        Srx::Action::"InstallPlugin",
        Srx::Action::"ConfirmDestructive",
        Srx::Action::"MutatePlan",
        Srx::Action::"DispatchPlanTask",
        Srx::Action::"FetchBlob",
        Srx::Action::"SeedBlob",
        Srx::Action::"BundleExport",
        Srx::Action::"BundleImport",
        Srx::Action::"BundlePromote",
        Srx::Action::"ProximitySync",
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    context.agentMode == "Plan" || context.agentMode == "Explore"
};

// Invariant 9b-tools (`FF-133`): Plan and Explore block MCP, tool, and A2A calls unless
// read-only (`actionRisk == 0`) and pinned in `McpScopePolicy::plan_readonly_allowlist`.
@id("inv-9b-plan-explore-write-tools")
forbid (
    principal is Srx::Agent,
    action in [
        Srx::Action::"CallMcp",
        Srx::Action::"InvokeTool",
        Srx::Action::"CallA2a"
    ],
    resource
) when {
    (context.agentMode == "Plan" || context.agentMode == "Explore") &&
    (context.actionRisk > 0 || !context.pinnedAllowlistMatch)
};

// Invariant 9b-egress (`FF-133`): Plan and Explore permit EgressHttp only for pinned LLM
// providers (`targetIsPinnedLlmProvider && actionRisk == 3`) or upfront human-approved
// Lane-C reads (`pinnedAllowlistMatch && humanApproved && actionRisk == 3`, zero secrets).
@id("inv-9b-plan-explore-egress")
forbid (
    principal is Srx::Agent,
    action == Srx::Action::"EgressHttp",
    resource
) when {
    (context.agentMode == "Plan" || context.agentMode == "Explore") &&
    !(context.targetIsPinnedLlmProvider && context.actionRisk == 3) &&
    !(context.pinnedAllowlistMatch && context.humanApproved && context.actionRisk == 3)
};

// Invariant 9b-secret (`FF-133`): Plan and Explore forbid non-LLM secret injection.
@id("inv-9b-plan-explore-secret")
forbid (
    principal is Srx::Agent,
    action == Srx::Action::"InjectSecret",
    resource
) when {
    (context.agentMode == "Plan" || context.agentMode == "Explore") &&
    !(context.targetIsPinnedLlmProvider && context.actionRisk == 3)
};

// Invariant 10 (`ADR-0010`): Block tainted PqcKem and PqcSign without approval or declassification.
@id("inv-10-pqc-tainted-sign-or-kem")
forbid (
    principal,
    action in [
        Srx::Action::"PqcKem",
        Srx::Action::"PqcSign"
    ],
    resource
) when {
    context.actionConsumesTaintedInput &&
    !context.humanApproved &&
    !context.declassified
};

// Invariant 10a (`ADR-0010`): Forbid voice-only confirmation for PqcSign.
@id("inv-10a-pqc-voice-only-sign")
forbid (
    principal,
    action == Srx::Action::"PqcSign",
    resource
) when {
    context.voiceConfirmed && !context.humanApproved
};

// Invariant 11a (`ADR-0015`): Hard-deny revoked or quarantined plugins as principal or resource.
@id("inv-11a-plugin-revoked-or-quarantined-forbid")
forbid (
    principal,
    action,
    resource
) when {
    (principal is Srx::Plugin && (principal.revoked || principal.quarantined)) ||
    (resource is Srx::Plugin && (resource.revoked || resource.quarantined))
};

// Invariant 11b (`ADR-0015`): Only human User or non-TvKiosk Peer may approve repo plugins.
@id("inv-11b-plugin-approve-human-only")
forbid (
    principal,
    action == Srx::Action::"ApproveRepoPlugin",
    resource
) when {
    principal is Srx::Agent ||
    principal is Srx::Worker ||
    principal is Srx::Plugin ||
    (principal is Srx::Peer && principal.surfaceKind == "TvKiosk")
};

// Invariant 11c (`ADR-0015`): Forbid voice-only confirmation for ApproveRepoPlugin.
@id("inv-11c-plugin-voice-approve-forbid")
forbid (
    principal,
    action == Srx::Action::"ApproveRepoPlugin",
    resource
) when {
    context.voiceConfirmed && !context.humanApproved
};

// Invariant 11d (`ADR-0015`): Tighten privileged plugin calls when bound Tap CRL is Stale.
@id("inv-11d-plugin-stale-crl-privileged-forbid")
forbid (
    principal is Srx::Plugin,
    action,
    resource
) when {
    context.crlState == "Stale" &&
    context.actionRisk >= 2 &&
    !context.humanApproved
};

// Invariant 12a (`ADR-0016`): Forbid FetchBlob and SeedBlob for ALL principals under AirgapLocal.
@id("inv-12a-blob-airgap-forbid")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    context.axes.egressTier == "AirgapLocal"
};

// Invariant 12b (`ADR-0016`): Restrict non-human FetchBlob to trusted HEAD+SSHSIG or human approval,
// and forbid SeedBlob unconditionally for Agent, Worker, and Plugin principals.
@id("inv-12b-blob-nonhuman-trust")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    (action == Srx::Action::"SeedBlob" ||
     !(context.pinnedAllowlistMatch || context.humanApproved))
};

// Invariant 12c (`ADR-0016`): Gate public blobs strictly to InternetRelay with approval or allowlist.
@id("inv-12c-blob-public-gate")
forbid (
    principal,
    action in [Srx::Action::"FetchBlob", Srx::Action::"SeedBlob"],
    resource
) when {
    context.blobIsPublic &&
    (context.axes.egressTier != "InternetRelay" ||
     !(context.humanApproved || context.pinnedAllowlistMatch))
};

// Invariant 12d (`ADR-0016`): Protect .srx/blobs/** from non-human writes regardless of taint state.
@id("inv-12d-blob-protected-pointer")
forbid (
    principal,
    action in [Srx::Action::"WriteFile", Srx::Action::"InlineEdit"],
    resource
) when {
    context.blobPointerPath &&
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    !context.humanApproved
};

// Invariant 13a (`ADR-0017`): Across all egress tiers, forbid BundleExport when a secret matched
// or when tainted input lacks a verified declassification/export receipt.
@id("inv-13a-bundle-export-scrub-and-receipt")
forbid (
    principal,
    action == Srx::Action::"BundleExport",
    resource
) when {
    context.exportScanClass == "MatchedSecret" ||
    (context.actionConsumesTaintedInput && !context.declassified)
};

// Invariant 13b (`ADR-0017`): Across all egress tiers, forbid opaque unscannable BundleExport
// unless OrgMdm authorization and a verified receipt are both present.
@id("inv-13b-bundle-export-opaque-block")
forbid (
    principal,
    action == Srx::Action::"BundleExport",
    resource
) when {
    context.exportScanClass == "OpaqueUnscannable" &&
    !(context.orgMdmOverride && context.declassified)
};

// Invariant 13c (`ADR-0017`): Forbid non-human BundlePromote unless Lane A local pin matches.
@id("inv-13c-bundle-promote-quarantine")
forbid (
    principal,
    action == Srx::Action::"BundlePromote",
    resource
) when {
    (principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin) &&
    !context.laneAPinnedMatch
};

// Invariant 13d (`ADR-0017`, `ADR-0018`): Forbid ProximitySync strictly under AirgapLocal.
@id("inv-13d-airgap-excludes-proximity")
forbid (
    principal,
    action == Srx::Action::"ProximitySync",
    resource
) when {
    context.axes.egressTier == "AirgapLocal"
};

// Invariant 14a (`ADR-0018`): Require explicit session-scoped PairedTeamDtn posture for ProximitySync.
@id("inv-14a-proximity-requires-session-optin")
forbid (
    principal,
    action == Srx::Action::"ProximitySync",
    resource
) when {
    context.proximityPosture != "PairedTeamDtn"
};

// Invariant 15a (design/mesh.md): Forbid all mesh actions under AirgapLocal for every principal.
@id("inv-15a-mesh-airgap-forbid")
forbid (
    principal,
    action in [
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"PairMeshPeer",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    context.axes.egressTier == "AirgapLocal"
};

// Invariant 15b (design/mesh.md): Block TeamPeer compute dispatch/accept until Tier1MicroVm ships.
@id("inv-15b-mesh-team-compute-microvm")
forbid (
    principal,
    action in [
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob"
    ],
    resource
) when {
    ((principal is Srx::Peer && principal.trustTier == "TeamPeer") ||
     (resource is Srx::Peer && resource.trustTier == "TeamPeer") ||
     (resource is Srx::MeshJob && resource.trustTier == "TeamPeer")) &&
    context.donorSandboxTier != "Tier1MicroVm"
};

// Invariant 15c (design/mesh.md): Require explicit opt-in and PersonalMeshSupervised for LocalPrivate offload.
@id("inv-15c-mesh-local-private-optin")
forbid (
    principal,
    action == Srx::Action::"OffloadInference",
    resource
) when {
    context.meshIsLocalPrivate &&
    !(resource is Srx::Peer &&
      resource.trustTier == "PersonalFleet" &&
      context.meshPrivateScope == "personal-fleet" &&
      context.meshRuntimeClass == "PersonalMeshSupervised")
};

// Invariant 15d (design/mesh.md): Block Observer/KioskViewer/TvKiosk peers and disabled capability flags.
@id("inv-15d-mesh-role-and-cap-gate")
forbid (
    principal,
    action in [
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"ServeInferenceShard"
    ],
    resource
) when {
    (principal is Srx::Peer && (principal.role == "Observer" || principal.role == "KioskViewer")) ||
    (resource is Srx::Peer && (resource.role == "Observer" || resource.role == "KioskViewer" || resource.surfaceKind == "TvKiosk")) ||
    ((action == Srx::Action::"AcceptMeshJob" || action == Srx::Action::"DispatchMeshJob") && !context.meshAllowCompute) ||
    ((action == Srx::Action::"OffloadInference" || action == Srx::Action::"ServeInferenceShard") && !context.meshAllowInfer)
};

// Invariant 15f (ADR-0022 Phase 2): Gate ServeInferenceShard to wired Dedicated PersonalFleet links.
@id("inv-15f-mesh-pipeline-shard-wired-dedicated")
forbid (
    principal,
    action == Srx::Action::"ServeInferenceShard",
    resource
) when {
    !(resource is Srx::InferenceShard &&
      resource.trustTier == "PersonalFleet" &&
      resource.donorProfile == "Dedicated" &&
      resource.linkWired &&
      resource.rttUs <= 2000 &&
      resource.bandwidthMbps >= 5000) ||
    (principal is Srx::Peer && principal.trustTier != "PersonalFleet")
};

// Invariant 15e (design/mesh.md): Block mesh actions targeting revoked or unverified peers.
@id("inv-15e-mesh-target-peer-verified")
forbid (
    principal,
    action in [
        Srx::Action::"DispatchMeshJob",
        Srx::Action::"AcceptMeshJob",
        Srx::Action::"OffloadInference",
        Srx::Action::"PairMeshPeer"
    ],
    resource
) when {
    resource is Srx::Peer && (resource.revoked || !resource.verified)
};

// Invariant 16a (design/identity.md): Restrict TvKiosk vault access to AppearanceWallboard only.
@id("inv-16a-identity-tv-vault0-only")
forbid (
    principal is Srx::Peer,
    action in [
        Srx::Action::"SyncVaultRead",
        Srx::Action::"SyncVaultWrite"
    ],
    resource
) when {
    principal.surfaceKind == "TvKiosk" &&
    !(resource is Srx::SyncVault && resource.vaultKind == "AppearanceWallboard")
};

// Invariant 16b (design/identity.md): Deny all SyncVaultWrite calls from TvKiosk peers.
@id("inv-16b-identity-tv-readonly")
forbid (
    principal is Srx::Peer,
    action == Srx::Action::"SyncVaultWrite",
    resource
) when {
    principal.surfaceKind == "TvKiosk"
};

// Invariant 16c (design/identity.md): Block vault sync actions under AirgapLocal.
@id("inv-16c-identity-airgap-block")
forbid (
    principal,
    action in [
        Srx::Action::"SyncVaultRead",
        Srx::Action::"SyncVaultWrite"
    ],
    resource
) when {
    context.axes.egressTier == "AirgapLocal"
};

// Invariant 16d (design/identity.md): Block BindIdentity from untrusted repository contexts.
@id("inv-16d-identity-bind-trust-rank")
forbid (
    principal,
    action == Srx::Action::"BindIdentity",
    resource
) when {
    context.sourceTrustRank < 4
};

// Invariant 16e (ADR-0027): Require ApprovalReceipt for Vault 2 SecurityPolicy writes.
@id("inv-16e-identity-policy-vault-approval")
forbid (
    principal,
    action == Srx::Action::"SyncVaultWrite",
    resource
) when {
    resource is Srx::SyncVault &&
    resource.vaultKind == "SecurityPolicy" &&
    !resource.hasApprovalReceipt
};

// Invariant 16f (ADR-0027): Require device attestation >= 1 for Vault 3 Secrets access.
@id("inv-16f-identity-secrets-vault-attestation")
forbid (
    principal,
    action in [
        Srx::Action::"SyncVaultRead",
        Srx::Action::"SyncVaultWrite"
    ],
    resource
) when {
    resource is Srx::SyncVault &&
    resource.vaultKind == "Secrets" &&
    resource.attestationTier < 1
};

// Invariant 16g (ADR-0031): Guard BindFederation against untrusted rank, AirgapLocal, and TvKiosk.
@id("inv-16g-identity-federation-guard")
forbid (
    principal,
    action == Srx::Action::"BindFederation",
    resource
) when {
    context.sourceTrustRank < 4 ||
    context.axes.egressTier == "AirgapLocal" ||
    (principal is Srx::Peer && principal.surfaceKind == "TvKiosk")
};

// Baseline permit allowing safe operations unless a forbid invariant fires.
@id("base-permit-safe-defaults")
permit (
    principal,
    action,
    resource
);
