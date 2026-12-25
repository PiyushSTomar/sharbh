//! Clean-room live collaboration worker engine (`collab-live`, `FF-105`, `FF-163`).
//!
//! Uses Sharbh's existing `Apache-2.0` `LocalCrdtStore`, `FollowModeState`,
//! `CollabChannelTree`, `AudioCallRoom`, `ed25519-dalek` delta signing, and
//! `srx_policy::validate_relay_authority` with zero `loro`/`MPL-2.0`, `xxhash-rust`/`BSL-1.0`,
//! or `str0m`/`aws-lc-rs` dependencies.

use crate::crdt::{CrdtDeltaFrame, LocalCrdtStore};
use crate::live::{AudioCallRoom, CollabChannelTree, FollowModeState, reject_zed_cloud_endpoint};
use crate::{CollabError, CrdtStore, PeerIdentity, hex_encode};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use srx_policy::ActorPrincipal;
use srx_proto::EgressTier;
use std::collections::BTreeMap;
use std::net::IpAddr;

/// Hard snapshot size cap enforced on import and export (`8 MiB`).
pub const MAX_WORKER_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
/// Default idle TTL for `srx-collab-worker` before clean exit (`60 s`).
pub const DEFAULT_WORKER_IDLE_TTL_SECS: u64 = 60;
/// Maximum configurable idle TTL (`24 h`).
pub const MAX_WORKER_IDLE_TTL_SECS: u64 = 86_400;
/// Domain separator for signed collaboration delta envelopes.
const COLLAB_DELTA_DOMAIN: &[u8] = b"SRX-COLLAB-DELTA-V1\0";

/// Actor origin evaluated by collaboration worker privilege checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollabPeerOrigin {
    /// Local human/agent origin carrying a workspace [`ActorPrincipal`].
    Local(ActorPrincipal),
    /// Remote collaboration peer (denied local privileged execution).
    RemotePeer,
}

/// Signed collaboration CRDT delta envelope verified before merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedDeltaEnvelope {
    pub doc_id: String,
    pub author_pubkey: [u8; 32],
    pub frame_bytes: Vec<u8>,
    pub signature: Vec<u8>,
}

fn delta_signing_bytes(doc_id: &str, author_pubkey: &[u8; 32], frame_bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        COLLAB_DELTA_DOMAIN.len() + 4 + doc_id.len() + 32 + 4 + frame_bytes.len(),
    );
    out.extend_from_slice(COLLAB_DELTA_DOMAIN);
    out.extend_from_slice(&(doc_id.len() as u32).to_le_bytes());
    out.extend_from_slice(doc_id.as_bytes());
    out.extend_from_slice(author_pubkey);
    out.extend_from_slice(&(frame_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(frame_bytes);
    out
}

/// Signs a serialized [`CrdtDeltaFrame`] with an Ed25519 signing key.
pub fn sign_delta_frame(
    doc_id: &str,
    frame: &CrdtDeltaFrame,
    signing_key: &SigningKey,
) -> Result<SignedDeltaEnvelope, CollabError> {
    let frame_bytes =
        serde_json::to_vec(frame).map_err(|e| CollabError::Transport(e.to_string()))?;
    if frame_bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
        return Err(CollabError::CrdtRssBudgetExceeded {
            rss_bytes: frame_bytes.len(),
            limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
        });
    }
    let author_pubkey = signing_key.verifying_key().to_bytes();
    let msg = delta_signing_bytes(doc_id, &author_pubkey, &frame_bytes);
    let sig = signing_key.sign(&msg);
    Ok(SignedDeltaEnvelope {
        doc_id: doc_id.to_owned(),
        author_pubkey,
        frame_bytes,
        signature: sig.to_bytes().to_vec(),
    })
}

/// Rejects local privileged execution requests initiated by a remote collaboration peer.
pub fn authorize_local_exec(origin: CollabPeerOrigin) -> Result<(), CollabError> {
    match origin {
        CollabPeerOrigin::RemotePeer => Err(CollabError::Transport(
            "RemotePeer is denied local privileged execution".to_owned(),
        )),
        CollabPeerOrigin::Local(_) => Ok(()),
    }
}

/// Filters ICE candidates so local/host IPs never leak under `AirgapLocal` or relay-only tiers.
pub fn filter_ice_candidates(egress: EgressTier, candidates: &[String]) -> Vec<String> {
    if egress == EgressTier::AirgapLocal {
        return Vec::new();
    }
    candidates
        .iter()
        .filter(|cand| !is_local_ice_candidate(cand))
        .cloned()
        .collect()
}

fn is_local_ice_candidate(candidate: &str) -> bool {
    let lower = candidate.to_ascii_lowercase();
    if lower.contains(" typ host") || lower.contains(".local") {
        return true;
    }
    for token in lower.split_whitespace() {
        let stripped = token.trim_matches(|c| matches!(c, '[' | ']' | ','));
        if let Ok(ip) = stripped.parse::<IpAddr>()
            && is_local_or_private_ip(ip)
        {
            return true;
        }
    }
    false
}

fn is_local_or_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || (v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1]))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_local_or_private_ip(IpAddr::V4(v4));
            }
            if let Some(v4) = v6.to_ipv4() {
                return is_local_or_private_ip(IpAddr::V4(v4));
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg0 & 0xfe00) == 0xfc00
                || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

/// Pure-Rust live collaboration engine run inside `srx-collab-worker`.
pub struct CollabLiveEngine {
    egress: EgressTier,
    relay_url: Option<String>,
    peers: BTreeMap<[u8; 32], PeerIdentity>,
    pub crdt: LocalCrdtStore,
    pub follow: FollowModeState,
    pub channels: CollabChannelTree,
    pub active_room: Option<AudioCallRoom>,
}

impl CollabLiveEngine {
    /// Creates a new fail-closed collaboration engine bound to `local_node_id` and `egress`.
    pub fn new(local_node_id: [u8; 32], egress: EgressTier) -> Self {
        Self {
            egress,
            relay_url: None,
            peers: BTreeMap::new(),
            crdt: LocalCrdtStore::new(),
            follow: FollowModeState::new(local_node_id),
            channels: CollabChannelTree::new(),
            active_room: None,
        }
    }

    /// Returns the active relay URL once validated.
    pub fn relay_url(&self) -> Option<&str> {
        self.relay_url.as_deref()
    }

    /// Registers a known peer identity (or marks revocation updates).
    pub fn register_peer(&mut self, peer: PeerIdentity) {
        self.peers.insert(peer.node_id, peer);
    }

    /// Joins a live room, blocking `AirgapLocal` and refusing Zed/Delta cloud or SSRF relays.
    pub fn join_room(
        &mut self,
        room_id: &str,
        relay_url: Option<&str>,
        egress: EgressTier,
    ) -> Result<(), CollabError> {
        if egress == EgressTier::AirgapLocal {
            return Err(CollabError::RelayDeniedByEgress { tier: egress });
        }
        if let Some(url) = relay_url {
            reject_zed_cloud_endpoint(url)?;
        }
        let room = AudioCallRoom::new(room_id)?;
        self.egress = egress;
        self.relay_url = relay_url.map(str::to_owned);
        self.active_room = Some(room);
        Ok(())
    }

    /// Leaves the active collaboration room and clears the validated relay pointer.
    pub fn leave_room(&mut self) {
        self.active_room = None;
        self.relay_url = None;
        self.follow.unfollow();
    }

    /// Verifies peer registration, revocation status, size cap, and Ed25519 signature before merge.
    pub fn verify_and_merge_delta(
        &self,
        envelope: &SignedDeltaEnvelope,
    ) -> Result<(), CollabError> {
        if envelope.frame_bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
            return Err(CollabError::CrdtRssBudgetExceeded {
                rss_bytes: envelope.frame_bytes.len(),
                limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
            });
        }
        let op_id_hex = hex_encode(&envelope.author_pubkey[..8]);
        let peer = self.peers.get(&envelope.author_pubkey).ok_or_else(|| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        if peer.revoked {
            return Err(CollabError::PeerRevoked {
                node_id_hex: hex_encode(&peer.node_id),
            });
        }
        let vk = VerifyingKey::from_bytes(&envelope.author_pubkey).map_err(|_| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        if vk.is_weak() {
            return Err(CollabError::SignatureInvalid { op_id_hex });
        }
        let sig_bytes: [u8; 64] = envelope.signature.as_slice().try_into().map_err(|_| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        let sig = Signature::from_bytes(&sig_bytes);
        let msg = delta_signing_bytes(
            &envelope.doc_id,
            &envelope.author_pubkey,
            &envelope.frame_bytes,
        );
        vk.verify_strict(&msg, &sig)
            .map_err(|_| CollabError::SignatureInvalid { op_id_hex })?;
        self.crdt
            .apply_delta(&envelope.doc_id, &envelope.frame_bytes)
    }

    /// Exports a bounded JSON snapshot enforcing [`MAX_WORKER_SNAPSHOT_BYTES`].
    pub fn export_bounded_snapshot(&self, doc_id: &str) -> Result<Vec<u8>, CollabError> {
        let bytes = self.crdt.export_interop_json(doc_id)?;
        if bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
            return Err(CollabError::CrdtRssBudgetExceeded {
                rss_bytes: bytes.len(),
                limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
            });
        }
        Ok(bytes)
    }
}
