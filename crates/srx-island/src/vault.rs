//! Zero-dependency pure-Rust mirror of Sharbh Sensitive Vaults (`baseline.cedar`
//! `inv-16a..inv-16f`, `ADR-0027`) and deterministic `HistoryMemory` scrub previews.

use super::optical::sha256_hex;

/// Vault surface flag: caller is a read-only `TvKiosk` peer (`inv-16a`, `inv-16b`).
pub const VAULT_FLAG_TV_KIOSK: u32 = 1;
/// Vault egress flag: `AirgapLocal` active (`inv-16c`).
pub const VAULT_FLAG_AIRGAP: u32 = 2;
/// Vault approval flag: `ApprovalReceipt` verified for Vault 2 (`inv-16e`).
pub const VAULT_FLAG_APPROVAL_RECEIPT: u32 = 4;
/// Vault scrub flag: request includes deterministic `HistoryMemory` purge preview.
pub const VAULT_FLAG_SCRUB_PREVIEW: u32 = 8;
/// Bitmask of all recognized `VAULT_FLAG_*` bits.
pub const VAULT_KNOWN_FLAGS_MASK: u32 = VAULT_FLAG_TV_KIOSK
    | VAULT_FLAG_AIRGAP
    | VAULT_FLAG_APPROVAL_RECEIPT
    | VAULT_FLAG_SCRUB_PREVIEW;

/// Vault kind names matching `crates/srx-policy/src/engine.rs`.
#[must_use]
pub fn vault_kind_name(vault_kind: u32) -> &'static str {
    match vault_kind {
        0 => "AppearanceWallboard",
        1 => "Workspace",
        2 => "SecurityPolicy",
        3 => "Secrets",
        4 => "HistoryMemory",
        _ => "Unknown",
    }
}

/// Vault action names matching `baseline.cedar`.
#[must_use]
pub fn vault_action_name(action: u32) -> &'static str {
    match action {
        0 => "SyncVaultRead",
        1 => "SyncVaultWrite",
        2 => "BindIdentity",
        _ => "Unknown",
    }
}

/// Evaluation result mirroring `baseline.cedar` `inv-16a..inv-16f`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultEvalOutcome {
    pub allowed: bool,
    pub decision: &'static str,
    pub vault_kind: &'static str,
    pub action: &'static str,
    pub forbid_rules: Vec<(&'static str, &'static str)>,
    pub tombstone_sha256: &'static str,
    pub scrub_preview: bool,
}

/// Compute a deterministic SHA-256 preview digest for a `HistoryMemory` purge tombstone.
#[must_use]
pub fn preview_tombstone_sha256(vault_kind: u32, action: u32, trust_rank: u32) -> String {
    let payload = format!(
        "srx.vault.purge-preview.v1|kind={}|action={}|trust={}",
        vault_kind_name(vault_kind),
        vault_action_name(action),
        trust_rank.min(4),
    );
    sha256_hex(payload.as_bytes())
}

/// Evaluate one vault/identity request against `baseline.cedar` `inv-16a..inv-16f`.
///
/// - `action`: `0` = `SyncVaultRead`, `1` = `SyncVaultWrite`, `2` = `BindIdentity`
/// - `vault_kind`: `0` = `AppearanceWallboard`, `1` = `Workspace`, `2` = `SecurityPolicy`,
///   `3` = `Secrets`, `4` = `HistoryMemory`
/// - `trust_rank`: `0..=4` (`OperatorSigned` = `4`)
/// - `attestation_tier`: `0..=3` (`>= 1` required for Vault 3 `Secrets`)
/// - `flags`: bitmask of `VAULT_FLAG_*`
#[must_use]
pub fn evaluate_vault_request(
    action: u32,
    vault_kind: u32,
    trust_rank: u32,
    attestation_tier: u32,
    flags: u32,
) -> (u32, String, String) {
    let tv_kiosk = (flags & VAULT_FLAG_TV_KIOSK) != 0;
    let airgap = (flags & VAULT_FLAG_AIRGAP) != 0;
    let has_approval = (flags & VAULT_FLAG_APPROVAL_RECEIPT) != 0;
    let scrub_preview = (flags & VAULT_FLAG_SCRUB_PREVIEW) != 0;
    let a_name = vault_action_name(action);
    let v_name = vault_kind_name(vault_kind);
    let mut forbids: Vec<(&'static str, &'static str)> = Vec::new();

    if action > 2 {
        forbids.push((
            "inv-16-unknown-action",
            "Unknown vault action rejected fail-closed.",
        ));
    }
    if vault_kind > 4 {
        forbids.push((
            "inv-16-unknown-vault-kind",
            "Unknown SyncVault kind rejected fail-closed.",
        ));
    }
    if (flags & !VAULT_KNOWN_FLAGS_MASK) != 0 {
        forbids.push((
            "inv-16-unknown-flags",
            "Unknown vault policy flag bits rejected fail-closed.",
        ));
    }

    if matches!(action, 0 | 1) {
        if tv_kiosk && vault_kind != 0 {
            forbids.push((
                "inv-16a-identity-tv-vault0-only",
                "TvKiosk peers may access AppearanceWallboard (Vault 0) only.",
            ));
        }
        if tv_kiosk && action == 1 {
            forbids.push((
                "inv-16b-identity-tv-readonly",
                "TvKiosk peers cannot write to any SyncVault.",
            ));
        }
        if airgap {
            forbids.push((
                "inv-16c-identity-airgap-block",
                "AirgapLocal blocks all SyncVaultRead and SyncVaultWrite actions.",
            ));
        }
        if action == 1 && vault_kind == 2 && !has_approval {
            forbids.push((
                "inv-16e-identity-policy-vault-approval",
                "SecurityPolicy (Vault 2) writes require a verified ApprovalReceipt.",
            ));
        }
        if vault_kind == 3 && attestation_tier < 1 {
            forbids.push((
                "inv-16f-identity-secrets-vault-attestation",
                "Secrets (Vault 3) access requires device attestation tier >= 1.",
            ));
        }
    } else if action == 2 && trust_rank < 4 {
        forbids.push((
            "inv-16d-identity-bind-trust-rank",
            "BindIdentity requires OperatorSigned source trust rank (>= 4).",
        ));
    }

    let (rc, decision) = if forbids.is_empty() {
        (1u32, "ALLOW")
    } else {
        (2u32, "DENY")
    };

    let mut rule_ids = String::from("[");
    let mut explain = String::from("[");
    for (idx, (id, msg)) in forbids.iter().enumerate() {
        if idx > 0 {
            rule_ids.push_str(", ");
            explain.push_str(", ");
        }
        rule_ids.push('"');
        rule_ids.push_str(id);
        rule_ids.push('"');
        explain.push_str("{\"rule\":\"");
        explain.push_str(id);
        explain.push_str("\",\"reason\":\"");
        explain.push_str(msg);
        explain.push_str("\"}");
    }
    rule_ids.push(']');
    explain.push(']');

    let tombstone_json = if rc == 1 && scrub_preview && vault_kind == 4 {
        format!(
            "\"{}\"",
            preview_tombstone_sha256(vault_kind, action, trust_rank)
        )
    } else {
        "null".to_owned()
    };

    let receipt = format!(
        "{{\n  \"provenance\": \"Live Code · Browser Policy Mirror (Sample Vault State)\",\n  \"decision\": \"{decision}\",\n  \"action\": \"{a_name}\",\n  \"vault_kind\": \"{v_name}\",\n  \"trust_rank\": {},\n  \"attestation_tier\": {},\n  \"has_approval_receipt\": {has_approval},\n  \"forbid_rules\": {rule_ids},\n  \"tombstone_sha256\": {tombstone_json},\n  \"explanations\": {explain},\n  \"custody_note\": \"Real BYOK zeroization and SQLite Vault 2-4 custody run locally via srx demo --lab scrub.\"\n}}",
        trust_rank.min(4),
        attestation_tier.min(3),
    );
    let status = if rc == 1 {
        format!("ALLOW · {v_name} {a_name} · 0 forbid rules · 0 Hz idle")
    } else {
        format!(
            "DENY · {v_name} {a_name} · {} forbid rule(s) · 0 Hz idle",
            forbids.len()
        )
    };
    (rc, receipt, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_rules_match_adr0027_invariants() {
        let (rc, json, _) = evaluate_vault_request(1, 2, 4, 1, 0);
        assert_eq!(rc, 2);
        assert!(json.contains("inv-16e-identity-policy-vault-approval"));

        let (rc_ok, json_ok, _) = evaluate_vault_request(1, 2, 4, 1, VAULT_FLAG_APPROVAL_RECEIPT);
        assert_eq!(rc_ok, 1);
        assert!(json_ok.contains("\"decision\": \"ALLOW\""));

        let (rc_sec, json_sec, _) = evaluate_vault_request(0, 3, 4, 0, 0);
        assert_eq!(rc_sec, 2);
        assert!(json_sec.contains("inv-16f-identity-secrets-vault-attestation"));

        let (rc_scrub, json_scrub, _) =
            evaluate_vault_request(1, 4, 4, 1, VAULT_FLAG_SCRUB_PREVIEW);
        assert_eq!(rc_scrub, 1);
        assert!(json_scrub.contains("\"tombstone_sha256\": \""));
    }

    #[test]
    fn vault_evaluator_fails_closed_on_unknown_inputs_and_hides_denied_tombstone() {
        for bad_action in [3u32, u32::MAX] {
            let (rc, json, _) = evaluate_vault_request(bad_action, 0, 4, 1, 0);
            assert_eq!(rc, 2);
            assert!(json.contains("\"decision\": \"DENY\""));
            assert!(json.contains("\"action\": \"Unknown\""));
            assert!(json.contains("inv-16-unknown-action"));
        }
        for bad_kind in [5u32, u32::MAX] {
            let (rc, json, _) = evaluate_vault_request(0, bad_kind, 4, 1, 0);
            assert_eq!(rc, 2);
            assert!(json.contains("\"decision\": \"DENY\""));
            assert!(json.contains("\"vault_kind\": \"Unknown\""));
            assert!(json.contains("inv-16-unknown-vault-kind"));
        }
        for bad_flags in [0x10u32, u32::MAX] {
            let (rc, json, _) = evaluate_vault_request(0, 0, 4, 1, bad_flags);
            assert_eq!(rc, 2);
            assert!(json.contains("\"decision\": \"DENY\""));
            assert!(json.contains("inv-16-unknown-flags"));
        }
        let (rc_denied_scrub, json_denied_scrub, _) =
            evaluate_vault_request(1, 4, 4, 1, VAULT_FLAG_AIRGAP | VAULT_FLAG_SCRUB_PREVIEW);
        assert_eq!(rc_denied_scrub, 2);
        assert!(json_denied_scrub.contains("\"tombstone_sha256\": null"));
    }
}
