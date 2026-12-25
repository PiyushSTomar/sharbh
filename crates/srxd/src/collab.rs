//! Lean resident `srxd` live collaboration state (`CMD_COLLAB_*`, `0x00D0..=0x00D4`).
//!
//! Pure Rust, zero `iroh`/`str0m`/`srx-collab` dependencies (`srx-proto` + `srx-policy` only).
//! Enforces `AirgapLocal` fail-closed joins, shared relay-authority/SSRF validation, cycle-free
//! follow tracking, bounded cursor retention, and idle-reap signaling.

use crate::DaemonError;
use srx_policy::{is_invisible_format, validate_relay_authority};
use srx_proto::{
    CMD_COLLAB_JOIN, CollabFollowReq, CollabFollowResp, CollabJoinReq, CollabJoinResp,
    CollabLeaveReq, CollabLeaveResp, CollabPeerCursorDto, CollabPeerCursorsReq,
    CollabPeerCursorsResp, CollabVoiceStateReq, CollabVoiceStateResp, EgressTier, SocketPlane,
};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum follow edges tracked inside [`CollabDaemonState`].
pub const MAX_DAEMON_FOLLOW_PEERS: usize = 256;
/// Maximum remote peer cursors tracked inside [`CollabDaemonState`].
pub const MAX_DAEMON_PEER_CURSORS: usize = 256;
/// Maximum ASCII length accepted for a collaboration `thread_id` or `room_id`.
pub const MAX_COLLAB_ID_BYTES: usize = 64;
const MAX_CURSOR_LABEL_BYTES: usize = 128;
const MAX_CURSOR_DOC_ID_BYTES: usize = 256;

fn validate_clean_text(field: &str, raw: &str, max_bytes: usize) -> Result<(), DaemonError> {
    if raw.trim().is_empty()
        || raw.len() > max_bytes
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_format(c))
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {field} (length 1..={max_bytes}, no control or BiDi chars)"
        )));
    }
    Ok(())
}

fn validate_collab_id(field: &str, raw: &str) -> Result<(), DaemonError> {
    if raw.is_empty()
        || raw.len() > MAX_COLLAB_ID_BYTES
        || !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(DaemonError::BadRequest(format!(
            "invalid {field} (expected 1..={MAX_COLLAB_ID_BYTES} ASCII [A-Za-z0-9_-])"
        )));
    }
    Ok(())
}

/// Resident collaboration coordination state owned by `DaemonRuntime`.
#[derive(Debug, Clone)]
pub struct CollabDaemonState {
    local_node_id: [u8; 32],
    active_room: Option<String>,
    active_relay_url: Option<String>,
    active_egress: EgressTier,
    idle_reap_started: bool,
    muted: bool,
    deafened: bool,
    following: Option<[u8; 32]>,
    peer_follows: BTreeMap<[u8; 32], [u8; 32]>,
    cursors: BTreeMap<[u8; 32], CollabPeerCursorDto>,
}

impl Default for CollabDaemonState {
    fn default() -> Self {
        Self::new([1u8; 32])
    }
}

impl CollabDaemonState {
    /// Creates a new fail-closed collaboration state anchored to `local_node_id`.
    pub fn new(local_node_id: [u8; 32]) -> Self {
        Self {
            local_node_id,
            active_room: None,
            active_relay_url: None,
            active_egress: EgressTier::AirgapLocal,
            idle_reap_started: false,
            muted: false,
            deafened: false,
            following: None,
            peer_follows: BTreeMap::new(),
            cursors: BTreeMap::new(),
        }
    }

    pub fn active_room(&self) -> Option<&str> {
        self.active_room.as_deref()
    }

    pub fn active_relay_url(&self) -> Option<&str> {
        self.active_relay_url.as_deref()
    }

    pub fn idle_reap_started(&self) -> bool {
        self.idle_reap_started
    }

    pub fn following(&self) -> Option<[u8; 32]> {
        self.following
    }

    /// Joins a live collaboration room (`CMD_COLLAB_JOIN`, `0x00D0`).
    pub fn join(&mut self, req: &CollabJoinReq) -> Result<CollabJoinResp, DaemonError> {
        if req.plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(CMD_COLLAB_JOIN));
        }
        if req.egress == EgressTier::AirgapLocal {
            return Err(DaemonError::BadRequest(
                "collab join blocked under AirgapLocal egress".to_owned(),
            ));
        }
        validate_collab_id("thread_id", &req.thread_id)?;
        let validated_relay = match req.relay_url.as_deref() {
            Some(url) => Some(
                validate_relay_authority(url.trim())
                    .map_err(|e| DaemonError::BadRequest(e.to_string()))?
                    .canonical_url,
            ),
            None => None,
        };
        self.active_room = Some(req.thread_id.clone());
        self.active_relay_url = validated_relay;
        self.active_egress = req.egress;
        self.idle_reap_started = false;
        let peer_count = u32::try_from(self.cursors.len().saturating_add(1)).unwrap_or(u32::MAX);
        Ok(CollabJoinResp {
            joined: true,
            room_id: req.thread_id.clone(),
            peer_count,
        })
    }

    /// Leaves the active collaboration room and starts idle reap (`CMD_COLLAB_LEAVE`, `0x00D1`).
    pub fn leave(&mut self, req: &CollabLeaveReq) -> Result<CollabLeaveResp, DaemonError> {
        validate_clean_text("room_id", &req.room_id, MAX_COLLAB_ID_BYTES)?;
        self.active_room = None;
        self.active_relay_url = None;
        self.active_egress = EgressTier::AirgapLocal;
        self.following = None;
        self.muted = false;
        self.deafened = false;
        self.idle_reap_started = true;
        Ok(CollabLeaveResp {
            left: true,
            idle_reap_started: true,
        })
    }

    /// Updates a peer follow edge, rejecting zero IDs, capacity overflow, and cycles.
    pub fn set_peer_follow(
        &mut self,
        follower: [u8; 32],
        target: Option<[u8; 32]>,
    ) -> Result<(), DaemonError> {
        if follower == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "zero follower node_id rejected".to_owned(),
            ));
        }
        match target {
            Some(t) => {
                if t == [0u8; 32] || t == follower {
                    return Err(DaemonError::BadRequest(
                        "invalid peer follow target".to_owned(),
                    ));
                }
                if !self.peer_follows.contains_key(&follower)
                    && self.peer_follows.len() >= MAX_DAEMON_FOLLOW_PEERS
                {
                    return Err(DaemonError::BadRequest(format!(
                        "follow edge limit exceeded ({MAX_DAEMON_FOLLOW_PEERS})"
                    )));
                }
                let mut cursor = Some(t);
                let mut visited = BTreeSet::new();
                while let Some(node) = cursor {
                    if node == follower || !visited.insert(node) {
                        return Err(DaemonError::BadRequest("follow cycle detected".to_owned()));
                    }
                    cursor = self.peer_follows.get(&node).copied();
                }
                self.peer_follows.insert(follower, t);
            }
            None => {
                self.peer_follows.remove(&follower);
            }
        }
        Ok(())
    }

    /// Sets or clears the local peer's follow target (`CMD_COLLAB_FOLLOW`, `0x00D2`).
    pub fn follow(&mut self, req: &CollabFollowReq) -> Result<CollabFollowResp, DaemonError> {
        match req.target_node_id {
            None => {
                self.following = None;
                Ok(CollabFollowResp {
                    following_node_id: None,
                })
            }
            Some(target) => {
                if target == [0u8; 32] {
                    return Err(DaemonError::BadRequest(
                        "cannot follow zero node_id".to_owned(),
                    ));
                }
                if target == self.local_node_id {
                    return Err(DaemonError::BadRequest("cannot follow self".to_owned()));
                }
                let mut cursor = Some(target);
                let mut visited = BTreeSet::new();
                while let Some(node) = cursor {
                    if node == self.local_node_id {
                        return Err(DaemonError::BadRequest(
                            "follow cycle detected; target loops to local peer".to_owned(),
                        ));
                    }
                    if !visited.insert(node) {
                        return Err(DaemonError::BadRequest(
                            "follow cycle detected among remote peers".to_owned(),
                        ));
                    }
                    cursor = self.peer_follows.get(&node).copied();
                }
                self.following = Some(target);
                Ok(CollabFollowResp {
                    following_node_id: Some(target),
                })
            }
        }
    }

    /// Updates local mute/deafen state (`CMD_COLLAB_VOICE_STATE`, `0x00D3`).
    pub fn voice_state(
        &mut self,
        req: &CollabVoiceStateReq,
    ) -> Result<CollabVoiceStateResp, DaemonError> {
        if self.active_egress == EgressTier::AirgapLocal {
            return Err(DaemonError::BadRequest(
                "voice state blocked under AirgapLocal egress".to_owned(),
            ));
        }
        let active = self
            .active_room
            .as_deref()
            .ok_or_else(|| DaemonError::BadRequest("no active collaboration room".to_owned()))?;
        if active != req.room_id {
            return Err(DaemonError::BadRequest(
                "room_id does not match active collaboration room".to_owned(),
            ));
        }
        self.deafened = req.deafened;
        self.muted = req.muted || req.deafened;
        Ok(CollabVoiceStateResp {
            muted: self.muted,
            deafened: self.deafened,
        })
    }

    /// Applies one bounded LWW peer cursor update.
    pub fn upsert_cursor(&mut self, cursor: CollabPeerCursorDto) -> Result<bool, DaemonError> {
        if cursor.node_id == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "zero node_id rejected in cursor update".to_owned(),
            ));
        }
        validate_clean_text("device_label", &cursor.device_label, MAX_CURSOR_LABEL_BYTES)?;
        validate_clean_text("doc_id", &cursor.doc_id, MAX_CURSOR_DOC_ID_BYTES)?;
        if !self.cursors.contains_key(&cursor.node_id)
            && self.cursors.len() >= MAX_DAEMON_PEER_CURSORS
        {
            return Err(DaemonError::BadRequest(format!(
                "peer cursor limit exceeded ({MAX_DAEMON_PEER_CURSORS})"
            )));
        }
        let replace = self
            .cursors
            .get(&cursor.node_id)
            .is_none_or(|prev| cursor.updated_lamport >= prev.updated_lamport);
        if replace {
            self.cursors.insert(cursor.node_id, cursor);
        }
        Ok(replace)
    }

    /// Lists bounded peer cursors optionally filtered by `doc_id` (`CMD_COLLAB_PEER_CURSORS`, `0x00D4`).
    pub fn peer_cursors(
        &self,
        req: &CollabPeerCursorsReq,
    ) -> Result<CollabPeerCursorsResp, DaemonError> {
        validate_clean_text("room_id", &req.room_id, MAX_COLLAB_ID_BYTES)?;
        if let Some(doc_id) = req.doc_id.as_deref() {
            validate_clean_text("doc_id", doc_id, MAX_CURSOR_DOC_ID_BYTES)?;
        }
        let cursors = self
            .cursors
            .values()
            .filter(|c| req.doc_id.as_deref().is_none_or(|d| c.doc_id == d))
            .take(MAX_DAEMON_PEER_CURSORS)
            .cloned()
            .collect();
        Ok(CollabPeerCursorsResp { cursors })
    }
}
