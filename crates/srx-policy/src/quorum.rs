//! Multi-signature `OrgMdm` v2 overlay, sticky emergency freeze, quorum rotation,
//! and dual-anchor offline lease evaluation (`SEAM-03`, `specs/sandbox.md` §3.3.1).

use crate::{ParsedCedarPolicyMeta, inspect_cedar_policies};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use srx_proto::{
    EmergencyFreezeFrameV1, OrgFreezeClearReq, OrgKeySig, OrgMdmEnvelopeV2, OrgQuorumRotateReq,
};
use std::collections::{BTreeMap, BTreeSet};

/// Domain-separation prefix for `OrgMdmEnvelopeV2` (`2-of-3` tighten-only overlay).
pub const ORG_MDM_V2_DOMAIN: &[u8] = b"sharbh-org-mdm-v2\n";
/// Domain-separation prefix for `EmergencyFreezeFrameV1` (`1-of-3` emergency freeze).
pub const ORG_FREEZE_V1_DOMAIN: &[u8] = b"sharbh-org-freeze-v1\n";
/// Domain-separation prefix for `OrgFreezeClearReq` (`2-of-3` sticky freeze clear).
pub const ORG_FREEZE_CLEAR_V1_DOMAIN: &[u8] = b"sharbh-org-freeze-clear-v1\n";
/// Domain-separation prefix for `OrgQuorumRotateReq` (`2-of-3` cool-down / `3-of-3` immediate).
pub const ORG_QUORUM_V1_DOMAIN: &[u8] = b"sharbh-org-quorum-v1\n";

/// Maximum accepted byte length for `OrgMdmEnvelopeV2.cedar_payload` (`256 KiB`).
pub const MAX_ORG_MDM_V2_CEDAR_BYTES: usize = 256 * 1024;
/// Maximum accepted UTF-8 byte length for `org_scope` and key identifiers.
pub const MAX_ORG_SCOPE_BYTES: usize = 128;
/// Maximum number of signatures or pinned trust-root keys accepted per quorum check.
pub const MAX_QUORUM_SIGNATURES: usize = 32;
/// Mandatory cool-down window (`48 h`) for `2-of-3` single-key break-glass rotation.
pub const ORG_QUORUM_COOLDOWN_NS: i64 = 48 * 3600 * 1_000_000_000;
/// Permitted selector scopes for `EmergencyFreezeFrameV1`.
pub const ALLOWED_FREEZE_SCOPES: &[&str] = &["global", "enclave", "team", "principal", "repo"];

/// Fail-closed verification errors for `SEAM-03` multi-key `OrgMdm` operations.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OrgQuorumError {
    #[error("invalid field: {0}")]
    InvalidField(String),
    #[error("epoch rollback rejected: {0}")]
    Rollback(String),
    #[error("quorum threshold not met: {0}")]
    QuorumInsufficient(String),
    #[error("duplicate signer key_id: {0}")]
    DuplicateSigner(String),
    #[error("signature verification failed: {0}")]
    InvalidSignature(String),
    #[error("policy overlay rejected: {0}")]
    PolicyViolation(String),
    #[error("2-of-3 rotation requires 48h cooldown: {0}")]
    CooldownRequired(String),
}

/// Pinned signer-set trust root for one monotonic `signer_set_epoch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgQuorumTrustRoot {
    pub signer_set_epoch: u64,
    pub keys: BTreeMap<String, [u8; 32]>,
}

/// Outcome of validating an [`OrgQuorumRotateReq`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgQuorumRotationOutcome {
    pub next_root: OrgQuorumTrustRoot,
    pub immediate: bool,
    pub effective_after_ns: i64,
}

/// Capability-segmented offline grace state derived from dual-anchor lease checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrgLeaseGraceMode {
    Active,
    GraceTightened,
    Frozen,
}

impl OrgLeaseGraceMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::GraceTightened => "grace_tightened",
            Self::Frozen => "frozen",
        }
    }
}

/// Dual-anchor offline lease and sticky freeze snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrgLeaseState {
    pub not_after_ns: i64,
    pub max_wall_ns: u64,
    pub elapsed_wall_ns: u64,
    pub freeze_active: bool,
}

fn validate_safe_ident(field: &str, value: &str, allow_empty: bool) -> Result<(), OrgQuorumError> {
    if !allow_empty && value.is_empty() {
        return Err(OrgQuorumError::InvalidField(format!(
            "{field} must not be empty"
        )));
    }
    if value != value.trim() {
        return Err(OrgQuorumError::InvalidField(format!(
            "{field} must not have leading or trailing whitespace"
        )));
    }
    if value.len() > MAX_ORG_SCOPE_BYTES {
        return Err(OrgQuorumError::InvalidField(format!(
            "{field} exceeds {MAX_ORG_SCOPE_BYTES} bytes"
        )));
    }
    if value.chars().any(|c| {
        c.is_control() || crate::is_invisible_format(c) || matches!(c, '\u{E0000}'..='\u{E007F}')
    }) {
        return Err(OrgQuorumError::InvalidField(format!(
            "{field} contains control or invisible format characters"
        )));
    }
    Ok(())
}

fn parse_strong_verifying_key(bytes: &[u8; 32], field: &str) -> Result<VerifyingKey, String> {
    if bytes == &[0u8; 32] {
        return Err(format!("{field} must not be all-zero"));
    }
    let vk = VerifyingKey::from_bytes(bytes).map_err(|e| format!("invalid {field}: {e}"))?;
    if vk.is_weak() {
        return Err(format!("{field} is a weak small-order Ed25519 key"));
    }
    Ok(vk)
}

fn push_len_prefixed(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex_lower_fixed<const N: usize>(
    field: &str,
    raw: &str,
) -> Result<[u8; N], OrgQuorumError> {
    let expected_len = N * 2;
    if raw.len() != expected_len {
        return Err(OrgQuorumError::InvalidField(format!(
            "{field} must be {expected_len} lowercase hex characters"
        )));
    }
    let src = raw.as_bytes();
    let mut out = [0u8; N];
    for (idx, slot) in out.iter_mut().enumerate() {
        let hi = match src[idx * 2] {
            b'0'..=b'9' => src[idx * 2] - b'0',
            b'a'..=b'f' => src[idx * 2] - b'a' + 10,
            _ => {
                return Err(OrgQuorumError::InvalidField(format!(
                    "{field} must contain lowercase hex digits"
                )));
            }
        };
        let lo = match src[idx * 2 + 1] {
            b'0'..=b'9' => src[idx * 2 + 1] - b'0',
            b'a'..=b'f' => src[idx * 2 + 1] - b'a' + 10,
            _ => {
                return Err(OrgQuorumError::InvalidField(format!(
                    "{field} must contain lowercase hex digits"
                )));
            }
        };
        *slot = (hi << 4) | lo;
    }
    Ok(out)
}

/// Canonical domain-separated signing bytes for [`OrgMdmEnvelopeV2`].
pub fn org_mdm_v2_signing_bytes(env: &OrgMdmEnvelopeV2) -> Vec<u8> {
    let mut out = Vec::with_capacity(128 + env.cedar_payload.len());
    out.extend_from_slice(ORG_MDM_V2_DOMAIN);
    out.extend_from_slice(&env.schema_ver.to_le_bytes());
    push_len_prefixed(&mut out, env.org_scope.as_bytes());
    out.extend_from_slice(&env.signer_set_epoch.to_le_bytes());
    out.extend_from_slice(&env.policy_epoch.to_le_bytes());
    out.extend_from_slice(&env.not_after_ns.to_le_bytes());
    out.extend_from_slice(&env.max_wall_ns.to_le_bytes());
    push_len_prefixed(&mut out, env.cedar_payload.as_bytes());
    out
}

/// Canonical domain-separated signing bytes for [`EmergencyFreezeFrameV1`].
pub fn org_freeze_v1_signing_bytes(frame: &EmergencyFreezeFrameV1) -> Vec<u8> {
    let mut out = Vec::with_capacity(128);
    out.extend_from_slice(ORG_FREEZE_V1_DOMAIN);
    out.extend_from_slice(&frame.schema_ver.to_le_bytes());
    push_len_prefixed(&mut out, frame.org_scope.as_bytes());
    out.extend_from_slice(&frame.signer_set_epoch.to_le_bytes());
    out.extend_from_slice(&frame.policy_epoch.to_le_bytes());
    push_len_prefixed(&mut out, frame.selector_scope.as_bytes());
    push_len_prefixed(&mut out, frame.selector_value.as_bytes());
    out.extend_from_slice(&frame.reason_code.to_le_bytes());
    out.extend_from_slice(&frame.issued_ns.to_le_bytes());
    out.extend_from_slice(&frame.expires_ns.to_le_bytes());
    out
}

/// Canonical domain-separated signing bytes for [`OrgFreezeClearReq`].
pub fn org_freeze_clear_v1_signing_bytes(req: &OrgFreezeClearReq) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    out.extend_from_slice(ORG_FREEZE_CLEAR_V1_DOMAIN);
    out.extend_from_slice(&req.schema_ver.to_le_bytes());
    push_len_prefixed(&mut out, req.org_scope.as_bytes());
    out.extend_from_slice(&req.signer_set_epoch.to_le_bytes());
    out.extend_from_slice(&req.clear_epoch.to_le_bytes());
    out.extend_from_slice(&req.issued_ns.to_le_bytes());
    out
}

/// Canonical domain-separated signing bytes for [`OrgQuorumRotateReq`].
pub fn org_quorum_rotate_v1_signing_bytes(req: &OrgQuorumRotateReq) -> Vec<u8> {
    let mut out = Vec::with_capacity(160);
    out.extend_from_slice(ORG_QUORUM_V1_DOMAIN);
    out.extend_from_slice(&req.schema_ver.to_le_bytes());
    push_len_prefixed(&mut out, req.org_scope.as_bytes());
    out.extend_from_slice(&req.signer_set_epoch.to_le_bytes());
    push_len_prefixed(&mut out, req.remove_key_id.as_bytes());
    push_len_prefixed(&mut out, req.add_key_id.as_bytes());
    push_len_prefixed(&mut out, req.add_verifying_key_hex.as_bytes());
    out.extend_from_slice(&req.effective_after_ns.to_le_bytes());
    out
}

/// Signs [`OrgMdmEnvelopeV2`] canonical bytes with one Ed25519 key.
pub fn sign_org_mdm_v2(env: &OrgMdmEnvelopeV2, key_id: &str, key: &SigningKey) -> OrgKeySig {
    let msg = org_mdm_v2_signing_bytes(env);
    OrgKeySig {
        key_id: key_id.to_owned(),
        signature_hex: hex_lower(&key.sign(&msg).to_bytes()),
    }
}

/// Signs [`EmergencyFreezeFrameV1`] canonical bytes with one Ed25519 key.
pub fn sign_org_freeze_v1(
    frame: &EmergencyFreezeFrameV1,
    key_id: &str,
    key: &SigningKey,
) -> OrgKeySig {
    let msg = org_freeze_v1_signing_bytes(frame);
    OrgKeySig {
        key_id: key_id.to_owned(),
        signature_hex: hex_lower(&key.sign(&msg).to_bytes()),
    }
}

/// Signs [`OrgFreezeClearReq`] canonical bytes with one Ed25519 key.
pub fn sign_org_freeze_clear_v1(
    req: &OrgFreezeClearReq,
    key_id: &str,
    key: &SigningKey,
) -> OrgKeySig {
    let msg = org_freeze_clear_v1_signing_bytes(req);
    OrgKeySig {
        key_id: key_id.to_owned(),
        signature_hex: hex_lower(&key.sign(&msg).to_bytes()),
    }
}

/// Signs [`OrgQuorumRotateReq`] canonical bytes with one Ed25519 key.
pub fn sign_org_quorum_rotate_v1(
    req: &OrgQuorumRotateReq,
    key_id: &str,
    key: &SigningKey,
) -> OrgKeySig {
    let msg = org_quorum_rotate_v1_signing_bytes(req);
    OrgKeySig {
        key_id: key_id.to_owned(),
        signature_hex: hex_lower(&key.sign(&msg).to_bytes()),
    }
}

fn verify_one_sig(
    msg: &[u8],
    sig: &OrgKeySig,
    root: &OrgQuorumTrustRoot,
) -> Result<(), OrgQuorumError> {
    validate_safe_ident("key_id", &sig.key_id, false)?;
    let vk_bytes = root.keys.get(&sig.key_id).ok_or_else(|| {
        OrgQuorumError::InvalidSignature(format!("unknown signer key_id '{}'", sig.key_id))
    })?;
    let vk = parse_strong_verifying_key(vk_bytes, "pinned key")
        .map_err(OrgQuorumError::InvalidSignature)?;
    let sig_bytes = decode_hex_lower_fixed::<64>("signature_hex", &sig.signature_hex)?;
    let ed_sig = Signature::from_bytes(&sig_bytes);
    vk.verify_strict(msg, &ed_sig).map_err(|e| {
        OrgQuorumError::InvalidSignature(format!("Ed25519 verify failed for '{}': {e}", sig.key_id))
    })
}

fn verify_distinct_threshold(
    msg: &[u8],
    sigs: &[OrgKeySig],
    root: &OrgQuorumTrustRoot,
    min_required: usize,
) -> Result<usize, OrgQuorumError> {
    if root.keys.len() > MAX_QUORUM_SIGNATURES {
        return Err(OrgQuorumError::InvalidField(format!(
            "trust root key count {} exceeds {MAX_QUORUM_SIGNATURES}",
            root.keys.len()
        )));
    }
    if sigs.len() > MAX_QUORUM_SIGNATURES {
        return Err(OrgQuorumError::InvalidField(format!(
            "signature count {} exceeds {MAX_QUORUM_SIGNATURES}",
            sigs.len()
        )));
    }
    let mut seen = BTreeSet::new();
    for sig in sigs {
        if !seen.insert(sig.key_id.as_str()) {
            return Err(OrgQuorumError::DuplicateSigner(sig.key_id.clone()));
        }
        verify_one_sig(msg, sig, root)?;
    }
    if seen.len() < min_required {
        return Err(OrgQuorumError::QuorumInsufficient(format!(
            "got {} valid signatures, need >= {min_required}",
            seen.len()
        )));
    }
    Ok(seen.len())
}

/// Verifies a `2-of-3` tighten-only `forbid` [`OrgMdmEnvelopeV2`] overlay.
pub fn verify_org_mdm_v2(
    env: &OrgMdmEnvelopeV2,
    root: &OrgQuorumTrustRoot,
    min_policy_epoch: u64,
) -> Result<Vec<ParsedCedarPolicyMeta>, OrgQuorumError> {
    if env.schema_ver != 2 {
        return Err(OrgQuorumError::InvalidField(
            "OrgMdmEnvelopeV2 schema_ver must equal 2".to_owned(),
        ));
    }
    validate_safe_ident("org_scope", &env.org_scope, false)?;
    if env.signer_set_epoch != root.signer_set_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "signer_set_epoch {} != pinned {}",
            env.signer_set_epoch, root.signer_set_epoch
        )));
    }
    if env.policy_epoch < min_policy_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "policy_epoch {} < active {}",
            env.policy_epoch, min_policy_epoch
        )));
    }
    if env.cedar_payload.len() > MAX_ORG_MDM_V2_CEDAR_BYTES {
        return Err(OrgQuorumError::InvalidField(format!(
            "cedar_payload exceeds {MAX_ORG_MDM_V2_CEDAR_BYTES} bytes"
        )));
    }
    let msg = org_mdm_v2_signing_bytes(env);
    verify_distinct_threshold(&msg, &env.signatures, root, 2)?;

    let metas = inspect_cedar_policies(&env.cedar_payload)
        .map_err(|e| OrgQuorumError::PolicyViolation(e.to_string()))?;
    if metas.is_empty() {
        return Err(OrgQuorumError::PolicyViolation(
            "OrgMdm v2 overlay must contain at least one forbid policy".to_owned(),
        ));
    }
    if metas.iter().any(|m| !m.is_forbid) {
        return Err(OrgQuorumError::PolicyViolation(
            "OrgMdm v2 overlay allows forbid policies only (permit rejected)".to_owned(),
        ));
    }
    Ok(metas)
}

/// Verifies a `1-of-3` emergency freeze frame with strict selector-scope allowlist.
pub fn verify_org_freeze_v1(
    frame: &EmergencyFreezeFrameV1,
    root: &OrgQuorumTrustRoot,
    min_policy_epoch: u64,
) -> Result<(), OrgQuorumError> {
    if frame.schema_ver != 1 {
        return Err(OrgQuorumError::InvalidField(
            "EmergencyFreezeFrameV1 schema_ver must equal 1".to_owned(),
        ));
    }
    validate_safe_ident("org_scope", &frame.org_scope, false)?;
    if frame.signer_set_epoch != root.signer_set_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "signer_set_epoch {} != pinned {}",
            frame.signer_set_epoch, root.signer_set_epoch
        )));
    }
    if frame.policy_epoch < min_policy_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "freeze policy_epoch {} < active {}",
            frame.policy_epoch, min_policy_epoch
        )));
    }
    if !ALLOWED_FREEZE_SCOPES.contains(&frame.selector_scope.as_str()) {
        return Err(OrgQuorumError::InvalidField(format!(
            "selector_scope '{}' is not allowed",
            frame.selector_scope
        )));
    }
    let allow_empty_val = frame.selector_scope == "global";
    validate_safe_ident("selector_value", &frame.selector_value, allow_empty_val)?;
    if frame.expires_ns <= frame.issued_ns {
        return Err(OrgQuorumError::InvalidField(
            "freeze expires_ns must exceed issued_ns".to_owned(),
        ));
    }
    let msg = org_freeze_v1_signing_bytes(frame);
    verify_one_sig(&msg, &frame.signature, root)
}

/// Verifies a `2-of-3` request to clear a sticky emergency freeze.
pub fn verify_org_freeze_clear_v1(
    req: &OrgFreezeClearReq,
    root: &OrgQuorumTrustRoot,
    active_freeze_epoch: u64,
) -> Result<(), OrgQuorumError> {
    if req.schema_ver != 1 {
        return Err(OrgQuorumError::InvalidField(
            "OrgFreezeClearReq schema_ver must equal 1".to_owned(),
        ));
    }
    validate_safe_ident("org_scope", &req.org_scope, false)?;
    if req.signer_set_epoch != root.signer_set_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "signer_set_epoch {} != pinned {}",
            req.signer_set_epoch, root.signer_set_epoch
        )));
    }
    if req.clear_epoch < active_freeze_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "clear_epoch {} < active_freeze_epoch {}",
            req.clear_epoch, active_freeze_epoch
        )));
    }
    let msg = org_freeze_clear_v1_signing_bytes(req);
    verify_distinct_threshold(&msg, &req.signatures, root, 2)?;
    Ok(())
}

/// Verifies single-key quorum rotation (`2-of-3` requires `48 h` cool-down; `3-of-3` is immediate).
pub fn verify_org_quorum_rotate_v1(
    req: &OrgQuorumRotateReq,
    root: &OrgQuorumTrustRoot,
    now_ns: i64,
) -> Result<OrgQuorumRotationOutcome, OrgQuorumError> {
    if req.schema_ver != 1 {
        return Err(OrgQuorumError::InvalidField(
            "OrgQuorumRotateReq schema_ver must equal 1".to_owned(),
        ));
    }
    validate_safe_ident("org_scope", &req.org_scope, false)?;
    let expected_epoch = root
        .signer_set_epoch
        .checked_add(1)
        .ok_or_else(|| OrgQuorumError::Rollback("signer_set_epoch overflow".to_owned()))?;
    if req.signer_set_epoch != expected_epoch {
        return Err(OrgQuorumError::Rollback(format!(
            "signer_set_epoch {} != expected {expected_epoch}",
            req.signer_set_epoch
        )));
    }
    if !root.keys.contains_key(&req.remove_key_id) {
        return Err(OrgQuorumError::InvalidField(format!(
            "remove_key_id '{}' not found in trust root",
            req.remove_key_id
        )));
    }
    validate_safe_ident("add_key_id", &req.add_key_id, false)?;
    let new_vk_bytes =
        decode_hex_lower_fixed::<32>("add_verifying_key_hex", &req.add_verifying_key_hex)?;
    parse_strong_verifying_key(&new_vk_bytes, "add_verifying_key_hex")
        .map_err(OrgQuorumError::InvalidField)?;
    if req.remove_key_id == req.add_key_id
        && root.keys.get(&req.remove_key_id) == Some(&new_vk_bytes)
    {
        return Err(OrgQuorumError::InvalidField(
            "rotation must change key_id or verifying key".to_owned(),
        ));
    }

    let mut next_keys = root.keys.clone();
    next_keys.remove(&req.remove_key_id);
    if next_keys.contains_key(&req.add_key_id) {
        return Err(OrgQuorumError::InvalidField(format!(
            "add_key_id '{}' duplicates a remaining signer",
            req.add_key_id
        )));
    }
    if next_keys.values().any(|k| k == &new_vk_bytes) {
        return Err(OrgQuorumError::InvalidField(
            "add_verifying_key_hex duplicates a remaining signer key".to_owned(),
        ));
    }
    next_keys.insert(req.add_key_id.clone(), new_vk_bytes);

    let msg = org_quorum_rotate_v1_signing_bytes(req);
    let valid_count = verify_distinct_threshold(&msg, &req.signatures, root, 2)?;
    let immediate = valid_count >= 3;
    if !immediate {
        let min_effective = now_ns.saturating_add(ORG_QUORUM_COOLDOWN_NS);
        if req.effective_after_ns < min_effective {
            return Err(OrgQuorumError::CooldownRequired(format!(
                "effective_after_ns {} < required {min_effective}",
                req.effective_after_ns
            )));
        }
    }

    Ok(OrgQuorumRotationOutcome {
        next_root: OrgQuorumTrustRoot {
            signer_set_epoch: expected_epoch,
            keys: next_keys,
        },
        immediate,
        effective_after_ns: req.effective_after_ns,
    })
}

/// Validates an [`OrgQuorumTrustRoot`] against size, identifier, and Ed25519 key-strength rules.
pub fn validate_org_quorum_trust_root(root: &OrgQuorumTrustRoot) -> Result<(), OrgQuorumError> {
    if root.keys.is_empty() {
        return Err(OrgQuorumError::InvalidField(
            "trust root keys must not be empty".to_owned(),
        ));
    }
    if root.keys.len() > MAX_QUORUM_SIGNATURES {
        return Err(OrgQuorumError::InvalidField(format!(
            "trust root keys exceed {MAX_QUORUM_SIGNATURES} entries"
        )));
    }
    for (key_id, bytes) in &root.keys {
        validate_safe_ident("key_id", key_id, false)?;
        parse_strong_verifying_key(bytes, "verifying_key").map_err(OrgQuorumError::InvalidField)?;
    }
    Ok(())
}

/// Evaluates dual-anchor offline lease status with sticky freeze precedence (`SEAM-03`).
pub fn evaluate_org_lease(
    state: &OrgLeaseState,
    wall_now_ns: i64,
    last_seen_wall_ns: i64,
    skew_budget_ns: i64,
) -> OrgLeaseGraceMode {
    if state.freeze_active {
        return OrgLeaseGraceMode::Frozen;
    }
    let backwards_jump = wall_now_ns < last_seen_wall_ns.saturating_sub(skew_budget_ns.max(0));
    if backwards_jump
        || wall_now_ns > state.not_after_ns
        || state.elapsed_wall_ns > state.max_wall_ns
    {
        return OrgLeaseGraceMode::GraceTightened;
    }
    OrgLeaseGraceMode::Active
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORBID_CEDAR: &str = r#"
forbid (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent
};
"#;

    const PERMIT_CEDAR: &str = r#"
permit (
    principal,
    action == Srx::Action::"ForcePush",
    resource
) when {
    principal is Srx::Agent
};
"#;

    fn test_keys_and_root() -> (Vec<(&'static str, SigningKey)>, OrgQuorumTrustRoot) {
        let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
        let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
        let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), k1.verifying_key().to_bytes());
        keys.insert("k2".to_owned(), k2.verifying_key().to_bytes());
        keys.insert("k3".to_owned(), k3.verifying_key().to_bytes());
        let root = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };
        (vec![("k1", k1), ("k2", k2), ("k3", k3)], root)
    }

    #[test]
    fn org_mdm_v2_enforces_2of3_forbid_only_and_anti_rollback() -> Result<(), OrgQuorumError> {
        let (keys, root) = test_keys_and_root();
        let mut env = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 10,
            not_after_ns: 50_000,
            max_wall_ns: 10_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        let s1 = sign_org_mdm_v2(&env, keys[0].0, &keys[0].1);
        let s2 = sign_org_mdm_v2(&env, keys[1].0, &keys[1].1);

        // Single signature fails quorum.
        env.signatures = vec![s1.clone()];
        assert!(matches!(
            verify_org_mdm_v2(&env, &root, 10),
            Err(OrgQuorumError::QuorumInsufficient(_))
        ));

        // Duplicate signer fails closed.
        env.signatures = vec![s1.clone(), s1.clone()];
        assert!(matches!(
            verify_org_mdm_v2(&env, &root, 10),
            Err(OrgQuorumError::DuplicateSigner(_))
        ));

        // Valid 2-of-3 forbid overlay passes.
        env.signatures = vec![s1, s2];
        let metas = verify_org_mdm_v2(&env, &root, 10)?;
        assert_eq!(metas.len(), 1);
        assert!(metas[0].is_forbid);

        // Epoch rollback fails closed.
        assert!(matches!(
            verify_org_mdm_v2(&env, &root, 11),
            Err(OrgQuorumError::Rollback(_))
        ));

        // Permit policy fails closed even with valid 2-of-3 signatures.
        let mut permit_env = env;
        permit_env.cedar_payload = PERMIT_CEDAR.to_owned();
        permit_env.signatures = vec![
            sign_org_mdm_v2(&permit_env, keys[0].0, &keys[0].1),
            sign_org_mdm_v2(&permit_env, keys[1].0, &keys[1].1),
        ];
        assert!(matches!(
            verify_org_mdm_v2(&permit_env, &root, 10),
            Err(OrgQuorumError::PolicyViolation(_))
        ));
        Ok(())
    }

    #[test]
    fn freeze_is_1of3_and_clear_requires_2of3_and_epoch() -> Result<(), OrgQuorumError> {
        let (keys, root) = test_keys_and_root();
        let mut frame = EmergencyFreezeFrameV1 {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 12,
            selector_scope: "team".to_owned(),
            selector_value: "payments".to_owned(),
            reason_code: 1001,
            issued_ns: 1_000,
            expires_ns: 5_000,
            signature: OrgKeySig {
                key_id: String::new(),
                signature_hex: String::new(),
            },
        };
        frame.signature = sign_org_freeze_v1(&frame, keys[2].0, &keys[2].1);
        verify_org_freeze_v1(&frame, &root, 12)?;

        let mut bad_scope = frame.clone();
        bad_scope.selector_scope = "invalid".to_owned();
        bad_scope.signature = sign_org_freeze_v1(&bad_scope, keys[0].0, &keys[0].1);
        assert!(matches!(
            verify_org_freeze_v1(&bad_scope, &root, 12),
            Err(OrgQuorumError::InvalidField(_))
        ));

        let mut clear = OrgFreezeClearReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            clear_epoch: 12,
            issued_ns: 2_000,
            signatures: Vec::new(),
        };
        clear.signatures = vec![sign_org_freeze_clear_v1(&clear, keys[0].0, &keys[0].1)];
        assert!(matches!(
            verify_org_freeze_clear_v1(&clear, &root, 12),
            Err(OrgQuorumError::QuorumInsufficient(_))
        ));

        clear.signatures = vec![
            sign_org_freeze_clear_v1(&clear, keys[0].0, &keys[0].1),
            sign_org_freeze_clear_v1(&clear, keys[1].0, &keys[1].1),
        ];
        verify_org_freeze_clear_v1(&clear, &root, 12)?;
        assert!(matches!(
            verify_org_freeze_clear_v1(&clear, &root, 13),
            Err(OrgQuorumError::Rollback(_))
        ));
        Ok(())
    }

    #[test]
    fn quorum_rotate_enforces_cooldown_for_2of3_and_immediate_for_3of3()
    -> Result<(), OrgQuorumError> {
        let (keys, root) = test_keys_and_root();
        let k4 = SigningKey::from_bytes(&[0x44u8; 32]);
        let now_ns: i64 = 1_000_000;
        let mut req = OrgQuorumRotateReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            remove_key_id: "k3".to_owned(),
            add_key_id: "k4".to_owned(),
            add_verifying_key_hex: hex_lower(&k4.verifying_key().to_bytes()),
            effective_after_ns: now_ns + 10,
            signatures: Vec::new(),
        };
        req.signatures = vec![
            sign_org_quorum_rotate_v1(&req, keys[0].0, &keys[0].1),
            sign_org_quorum_rotate_v1(&req, keys[1].0, &keys[1].1),
        ];
        assert!(matches!(
            verify_org_quorum_rotate_v1(&req, &root, now_ns),
            Err(OrgQuorumError::CooldownRequired(_))
        ));

        // Adding the 3rd signature bypasses cool-down immediately.
        req.signatures
            .push(sign_org_quorum_rotate_v1(&req, keys[2].0, &keys[2].1));
        let immediate = verify_org_quorum_rotate_v1(&req, &root, now_ns)?;
        assert!(immediate.immediate);
        assert_eq!(immediate.next_root.signer_set_epoch, 2);
        assert!(immediate.next_root.keys.contains_key("k4"));
        assert!(!immediate.next_root.keys.contains_key("k3"));

        // 2-of-3 with full 48h cool-down succeeds with immediate = false.
        req.effective_after_ns = now_ns + ORG_QUORUM_COOLDOWN_NS;
        req.signatures = vec![
            sign_org_quorum_rotate_v1(&req, keys[0].0, &keys[0].1),
            sign_org_quorum_rotate_v1(&req, keys[1].0, &keys[1].1),
        ];
        let delayed = verify_org_quorum_rotate_v1(&req, &root, now_ns)?;
        assert!(!delayed.immediate);
        Ok(())
    }

    #[test]
    fn dual_anchor_lease_handles_wall_elapsed_backwards_jump_and_sticky_freeze() {
        let base = OrgLeaseState {
            not_after_ns: 10_000,
            max_wall_ns: 5_000,
            elapsed_wall_ns: 1_000,
            freeze_active: false,
        };
        assert_eq!(
            evaluate_org_lease(&base, 5_000, 4_900, 500),
            OrgLeaseGraceMode::Active
        );
        assert_eq!(
            evaluate_org_lease(&base, 10_001, 10_000, 500),
            OrgLeaseGraceMode::GraceTightened
        );
        let elapsed_expired = OrgLeaseState {
            elapsed_wall_ns: 5_001,
            ..base
        };
        assert_eq!(
            evaluate_org_lease(&elapsed_expired, 5_000, 4_900, 500),
            OrgLeaseGraceMode::GraceTightened
        );
        assert_eq!(
            evaluate_org_lease(&base, 4_000, 5_000, 500),
            OrgLeaseGraceMode::GraceTightened
        );
        let frozen = OrgLeaseState {
            freeze_active: true,
            ..base
        };
        assert_eq!(
            evaluate_org_lease(&frozen, 5_000, 4_900, 500),
            OrgLeaseGraceMode::Frozen
        );
    }

    #[test]
    fn quorum_rejects_weak_keys_sig_flood_c1_controls_and_noop_rotation()
    -> Result<(), OrgQuorumError> {
        let (keys, mut root) = test_keys_and_root();
        let mut small_order = [0u8; 32];
        small_order[0] = 1; // Ed25519 identity point (order 1, weak key).

        // Weak/all-zero keys rejected in verify_org_quorum_rotate_v1.
        for bad_key in [[0u8; 32], small_order] {
            let mut req = OrgQuorumRotateReq {
                schema_ver: 1,
                org_scope: "acme".to_owned(),
                signer_set_epoch: 2,
                remove_key_id: "k3".to_owned(),
                add_key_id: "k4".to_owned(),
                add_verifying_key_hex: hex_lower(&bad_key),
                effective_after_ns: ORG_QUORUM_COOLDOWN_NS + 10,
                signatures: Vec::new(),
            };
            req.signatures = vec![
                sign_org_quorum_rotate_v1(&req, keys[0].0, &keys[0].1),
                sign_org_quorum_rotate_v1(&req, keys[1].0, &keys[1].1),
            ];
            assert!(matches!(
                verify_org_quorum_rotate_v1(&req, &root, 0),
                Err(OrgQuorumError::InvalidField(_))
            ));
        }

        // No-op rotation (same key_id and same bytes) rejected.
        let mut noop = OrgQuorumRotateReq {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 2,
            remove_key_id: "k3".to_owned(),
            add_key_id: "k3".to_owned(),
            add_verifying_key_hex: hex_lower(&keys[2].1.verifying_key().to_bytes()),
            effective_after_ns: ORG_QUORUM_COOLDOWN_NS + 10,
            signatures: Vec::new(),
        };
        noop.signatures = vec![
            sign_org_quorum_rotate_v1(&noop, keys[0].0, &keys[0].1),
            sign_org_quorum_rotate_v1(&noop, keys[1].0, &keys[1].1),
        ];
        assert!(matches!(
            verify_org_quorum_rotate_v1(&noop, &root, 0),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // C1 control and leading/trailing whitespace rejected in org_scope.
        for bad_scope in ["acme\u{0085}", " acme", "acme "] {
            let mut env = OrgMdmEnvelopeV2 {
                schema_ver: 2,
                org_scope: bad_scope.to_owned(),
                signer_set_epoch: 1,
                policy_epoch: 1,
                not_after_ns: 5_000,
                max_wall_ns: 1_000,
                cedar_payload: FORBID_CEDAR.to_owned(),
                signatures: Vec::new(),
            };
            env.signatures = vec![
                sign_org_mdm_v2(&env, keys[0].0, &keys[0].1),
                sign_org_mdm_v2(&env, keys[1].0, &keys[1].1),
            ];
            assert!(matches!(
                verify_org_mdm_v2(&env, &root, 1),
                Err(OrgQuorumError::InvalidField(_))
            ));
        }

        // Signature flood beyond MAX_QUORUM_SIGNATURES rejected.
        let mut flood_env = OrgMdmEnvelopeV2 {
            schema_ver: 2,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 1,
            not_after_ns: 5_000,
            max_wall_ns: 1_000,
            cedar_payload: FORBID_CEDAR.to_owned(),
            signatures: Vec::new(),
        };
        let one = sign_org_mdm_v2(&flood_env, keys[0].0, &keys[0].1);
        flood_env.signatures = vec![one; MAX_QUORUM_SIGNATURES + 1];
        assert!(matches!(
            verify_org_mdm_v2(&flood_env, &root, 1),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // Weak pinned key in trust root rejected by verify_org_freeze_v1.
        root.keys.insert("weak".to_owned(), small_order);
        let freeze = EmergencyFreezeFrameV1 {
            schema_ver: 1,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            policy_epoch: 1,
            selector_scope: "global".to_owned(),
            selector_value: String::new(),
            reason_code: 1,
            issued_ns: 100,
            expires_ns: 500,
            signature: OrgKeySig {
                key_id: "weak".to_owned(),
                signature_hex: hex_lower(&[0u8; 64]),
            },
        };
        assert!(matches!(
            verify_org_freeze_v1(&freeze, &root, 1),
            Err(OrgQuorumError::InvalidSignature(_))
        ));
        Ok(())
    }

    #[test]
    fn validate_org_quorum_trust_root_rejects_empty_zero_weak_and_bad_ids()
    -> Result<(), OrgQuorumError> {
        let (_, mut root) = test_keys_and_root();
        validate_org_quorum_trust_root(&root)?;

        // Empty map fails closed.
        let empty = OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys: BTreeMap::new(),
        };
        assert!(matches!(
            validate_org_quorum_trust_root(&empty),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // All-zero key rejected.
        let mut zero_root = root.clone();
        zero_root.keys.insert("z".to_owned(), [0u8; 32]);
        assert!(matches!(
            validate_org_quorum_trust_root(&zero_root),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // Small-order weak Ed25519 identity point rejected.
        let mut small_order = [0u8; 32];
        small_order[0] = 1;
        let mut weak_root = root.clone();
        weak_root.keys.insert("w".to_owned(), small_order);
        assert!(matches!(
            validate_org_quorum_trust_root(&weak_root),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // Invalid key_id with whitespace rejected.
        let valid_bytes = root
            .keys
            .get("k1")
            .copied()
            .ok_or_else(|| OrgQuorumError::InvalidField("missing k1".to_owned()))?;
        root.keys.insert(" bad".to_owned(), valid_bytes);
        assert!(matches!(
            validate_org_quorum_trust_root(&root),
            Err(OrgQuorumError::InvalidField(_))
        ));

        // Overflow beyond MAX_QUORUM_SIGNATURES rejected.
        let mut over = BTreeMap::new();
        for idx in 0..=MAX_QUORUM_SIGNATURES {
            over.insert(format!("k{idx}"), valid_bytes);
        }
        assert!(matches!(
            validate_org_quorum_trust_root(&OrgQuorumTrustRoot {
                signer_set_epoch: 1,
                keys: over,
            }),
            Err(OrgQuorumError::InvalidField(_))
        ));
        Ok(())
    }
}
