#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use proptest::prelude::*;
use srx_collab::{
    DeviceAddPayload, DeviceRevokePayload, decode_recovery_kit, derive_root_ed25519_seed,
    encode_recovery_kit, format_srx_id, merge_id_log_dag, parse_srx_id, sign_id_log_entry,
};
use srx_proto::{IdLogKind, SignerRole, SurfaceKind, VAULT_MASK_ALL_V020};

fn hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

proptest! {
    #[test]
    fn recovery_kit_round_trips_and_rejects_single_char_flip(
        seed in any::<[u8; 32]>(),
        flip_idx in 0usize..64,
    ) {
        let kit = encode_recovery_kit(&seed);
        let decoded = decode_recovery_kit(&kit);
        prop_assert!(decoded.is_ok());
        if let Ok(out) = decoded {
            prop_assert_eq!(*out, seed);
        }

        let body_start = "SRX-RK1-".len();
        let body_len = kit.len().saturating_sub(body_start);
        if body_len > 0 {
            let idx = body_start + (flip_idx % body_len);
            let mut mutated = kit.as_bytes().to_vec();
            if mutated[idx] != b'-' {
                mutated[idx] = if mutated[idx] == b'A' { b'B' } else { b'A' };
                if let Ok(s) = String::from_utf8(mutated) {
                    prop_assert!(decode_recovery_kit(&s).is_err());
                }
            }
        }
    }

    #[test]
    fn srx_id_text_round_trips(srx_id in any::<[u8; 32]>()) {
        let formatted = format_srx_id(&srx_id);
        prop_assert!(formatted.starts_with("srx:id:"));
        let parsed = parse_srx_id(&formatted);
        prop_assert!(parsed.is_ok());
        if let Ok(id) = parsed {
            prop_assert_eq!(id, srx_id);
        }
    }

    #[test]
    fn id_log_dag_merge_is_order_independent_and_idempotent(
        master in any::<[u8; 32]>(),
        dev_a_seed in any::<[u8; 32]>(),
        dev_b_seed in any::<[u8; 32]>(),
        perm in prop::sample::select(vec![0u8, 1, 2, 3]),
        duplicate in any::<bool>(),
    ) {
        let root_sk = SigningKey::from_bytes(&derive_root_ed25519_seed(&master));
        let dev_a_pk = SigningKey::from_bytes(&dev_a_seed).verifying_key().to_bytes();
        let dev_b_pk = SigningKey::from_bytes(&dev_b_seed).verifying_key().to_bytes();
        prop_assume!(dev_a_pk != dev_b_pk);

        let Ok(genesis) = sign_id_log_entry(
            &root_sk,
            vec![],
            IdLogKind::Genesis,
            SignerRole::OfflineRoot,
            "{\"v\":1}".to_owned(),
        ) else {
            return Ok(());
        };
        let Ok(add_a_json) = serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&dev_a_pk),
            device_label: "A".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        }) else {
            return Ok(());
        };
        let Ok(add_b_json) = serde_json::to_string(&DeviceAddPayload {
            node_id_hex: hex_32(&dev_b_pk),
            device_label: "B".to_owned(),
            surface_kind: SurfaceKind::DesktopGui,
            vault_mask: VAULT_MASK_ALL_V020,
            role: SignerRole::Operational,
        }) else {
            return Ok(());
        };
        let Ok(rev_a_json) = serde_json::to_string(&DeviceRevokePayload {
            node_id_hex: hex_32(&dev_a_pk),
            reason: None,
        }) else {
            return Ok(());
        };

        let Ok(add_a) = sign_id_log_entry(&root_sk, vec![genesis.entry_hash], IdLogKind::DeviceAdd, SignerRole::OfflineRoot, add_a_json) else { return Ok(()); };
        let Ok(add_b) = sign_id_log_entry(&root_sk, vec![genesis.entry_hash], IdLogKind::DeviceAdd, SignerRole::OfflineRoot, add_b_json) else { return Ok(()); };
        let Ok(rev_a) = sign_id_log_entry(&root_sk, vec![add_a.entry_hash], IdLogKind::DeviceRevoke, SignerRole::OfflineRoot, rev_a_json) else { return Ok(()); };

        let canonical = vec![genesis.clone(), add_a.clone(), add_b.clone(), rev_a.clone()];
        let mut alt = match perm {
            0 => vec![rev_a.clone(), add_b.clone(), add_a.clone(), genesis.clone()],
            1 => vec![add_b.clone(), genesis.clone(), rev_a.clone(), add_a.clone()],
            2 => vec![add_a.clone(), rev_a.clone(), genesis.clone(), add_b.clone()],
            _ => vec![genesis.clone(), rev_a.clone(), add_a.clone(), add_b.clone()],
        };
        if duplicate {
            alt.push(genesis);
            alt.push(rev_a);
        }

        let m_canon = merge_id_log_dag(&canonical);
        let m_alt = merge_id_log_dag(&alt);
        prop_assert!(m_canon.is_ok());
        prop_assert!(m_alt.is_ok());
        if let (Ok(c), Ok(a)) = (m_canon, m_alt) {
            prop_assert_eq!(c.head_hashes, a.head_hashes);
            prop_assert_eq!(c.revoked_nodes, a.revoked_nodes);
            prop_assert_eq!(c.devices, a.devices);
        }
    }
}
