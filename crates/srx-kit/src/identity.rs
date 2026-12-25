#![forbid(unsafe_code)]

//! Headless `wasm32`-clean Sharbh Identity status model for `srx-tui`, `srx-ui`, and `Prangri`.
//!
//! Keeps cryptographic signing, `rusqlite`, `ring`, and network transports out of UI crates.

use crate::secret_compat::{LinearSecretMatcher, SecretMatcher, strip_unsafe_before_redact};
use serde::{Deserialize, Serialize};
use srx_proto::{EgressTier, IdStatusResp};

const RECOVERY_KIT_MARKER: &str = "SRX-RK1-";
const MAX_SRX_ID_SHORT_CHARS: usize = 15;

fn sanitize_short_srx_id(raw: &str) -> Option<String> {
    let cleaned = strip_unsafe_before_redact(raw);
    if cleaned.contains(RECOVERY_KIT_MARKER) {
        return None;
    }
    let matcher = LinearSecretMatcher::new();
    let (redacted, _) = matcher.redact(&cleaned);
    let filtered: String = redacted
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .take(MAX_SRX_ID_SHORT_CHARS)
        .collect();
    if filtered.is_empty() || filtered.contains(RECOVERY_KIT_MARKER) {
        None
    } else {
        Some(filtered)
    }
}

/// Read-only Sharbh Identity status view rendered across desktop, TUI, web, and `Prangri`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityStatusView {
    pub active: bool,
    pub srx_id_short: Option<String>,
    pub device_count: u32,
    pub revoked_count: u32,
    pub vault_count: u32,
    pub sync_paused_airgap: bool,
}

impl IdentityStatusView {
    /// Returns the default inactive standalone state.
    pub fn inactive() -> Self {
        Self::default()
    }

    /// Converts an `IdStatusResp` wire DTO into a sanitized headless status view.
    pub fn from_status_resp(resp: &IdStatusResp, egress_tier: Option<EgressTier>) -> Self {
        let srx_id_short = if resp.active {
            resp.srx_id.as_deref().and_then(sanitize_short_srx_id)
        } else {
            None
        };
        Self {
            active: resp.active,
            srx_id_short,
            device_count: resp.device_count,
            revoked_count: resp.revoked_count,
            vault_count: u32::try_from(resp.vault_epochs.len()).unwrap_or(u32::MAX),
            sync_paused_airgap: egress_tier == Some(EgressTier::AirgapLocal),
        }
    }

    /// Applies `AirgapLocal` override while keeping local `SrxId` active.
    pub fn with_airgap_override(&self) -> Self {
        Self {
            active: self.active,
            srx_id_short: self.srx_id_short.clone(),
            device_count: self.device_count,
            revoked_count: self.revoked_count,
            vault_count: self.vault_count,
            sync_paused_airgap: true,
        }
    }

    /// Returns a compact status badge label (`ID:LOCAL-ONLY` or `ID:<N>D`).
    pub fn badge_label(&self) -> Option<String> {
        if !self.active {
            return None;
        }
        if self.sync_paused_airgap {
            return Some("ID:LOCAL-ONLY".to_owned());
        }
        Some(format!("ID:{}D", self.device_count))
    }

    /// Returns `true` when `AirgapLocal` pauses remote vault sync.
    pub const fn is_airgap_paused(&self) -> bool {
        self.sync_paused_airgap
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{VaultEpochSummary, VaultId};

    #[test]
    fn identity_status_view_badges_scrubbing_and_airgap_override() {
        let off = IdentityStatusView::inactive();
        assert_eq!(off.badge_label(), None);
        assert!(!off.is_airgap_paused());

        let resp = IdStatusResp {
            active: true,
            srx_id: Some("srx:id:abcdef0123456789".to_owned()),
            egress_tier: EgressTier::LanVpnMesh,
            device_count: 3,
            revoked_count: 1,
            vault_epochs: vec![VaultEpochSummary {
                vault_id: VaultId::AppearanceWallboard,
                current_epoch: 2,
                envelope_ver: 1,
            }],
        };
        let view = IdentityStatusView::from_status_resp(&resp, Some(EgressTier::LanVpnMesh));
        assert!(view.active);
        assert_eq!(view.srx_id_short.as_deref(), Some("srx:id:abcdef01"));
        assert_eq!(view.device_count, 3);
        assert_eq!(view.revoked_count, 1);
        assert_eq!(view.vault_count, 1);
        assert_eq!(view.badge_label().as_deref(), Some("ID:3D"));
        assert!(!view.is_airgap_paused());

        let airgap = view.with_airgap_override();
        assert!(airgap.active);
        assert_eq!(airgap.badge_label().as_deref(), Some("ID:LOCAL-ONLY"));
        assert!(airgap.is_airgap_paused());

        let leaked = IdStatusResp {
            srx_id: Some("SRX-RK1-SECRET-DO-NOT-SHOW".to_owned()),
            ..resp
        };
        let scrubbed = IdentityStatusView::from_status_resp(&leaked, None);
        assert_eq!(scrubbed.srx_id_short, None);
    }
}
