//! Clean-room live P2P collaboration models: peer cursors, cycle-free follow mode,
//! channel trees with CRDT notes, and audio-first call rooms (`FF-105`, `FF-163`).
//!
//! Uses local/self-hosted `iroh`/`str0m` abstractions with zero Zed Cloud dependencies.

use crate::mesh::{LocalAvRoomTransport, resolve_sdp_glare};
use crate::{AvRoomTransport, CollabError, PeerIdentity, SdpGlareRole};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum collaboration channels tracked in one [`CollabChannelTree`].
pub const MAX_COLLAB_CHANNELS: usize = 128;
/// Maximum chat messages retained per channel tree.
pub const MAX_CHANNEL_MESSAGES: usize = 512;
/// Maximum participants permitted in one [`AudioCallRoom`].
pub const MAX_CALL_PARTICIPANTS: usize = 32;
/// Maximum peers tracked in [`FollowModeState`].
pub const MAX_FOLLOW_PEERS: usize = 256;
/// Maximum members permitted in one [`CollabChannel`].
pub const MAX_CHANNEL_MEMBERS: usize = 256;
/// Maximum nesting depth permitted in [`CollabChannelTree`].
pub const MAX_CHANNEL_DEPTH: usize = 16;

fn has_bad_text(s: &str, allow_newlines: bool) -> bool {
    s.chars().any(|c| {
        crate::is_invisible_format(c)
            || (c.is_control() && (!allow_newlines || !matches!(c, '\n' | '\r' | '\t')))
    })
}

fn validate_label(field: &str, s: &str, max_len: usize) -> Result<(), CollabError> {
    if s.trim().is_empty() || s.len() > max_len || has_bad_text(s, false) {
        return Err(CollabError::Transport(format!(
            "invalid {field} (length 1..={max_len}, no control/BiDi)"
        )));
    }
    Ok(())
}

/// Rejects external Zed/Delta Cloud and SSRF relay URLs using `srx_policy::validate_relay_authority`.
pub fn reject_zed_cloud_endpoint(url: &str) -> Result<(), CollabError> {
    srx_policy::validate_relay_authority(url)
        .map(|_| ())
        .map_err(|e| CollabError::Transport(e.to_string()))
}

/// Ephemeral remote cursor and optional selection anchored to a CRDT document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerCursorState {
    pub node_id: [u8; 32],
    pub device_label: String,
    pub doc_id: String,
    pub line: usize,
    pub col: usize,
    pub selection_end: Option<(usize, usize)>,
    pub updated_lamport: u64,
}

/// Cycle-free follow mode tracker for collaborative editing sessions.
#[derive(Debug, Clone, Default)]
pub struct FollowModeState {
    local_node_id: [u8; 32],
    following: Option<[u8; 32]>,
    peer_follows: BTreeMap<[u8; 32], [u8; 32]>,
    cursors: BTreeMap<[u8; 32], PeerCursorState>,
}

impl FollowModeState {
    pub fn new(local_node_id: [u8; 32]) -> Self {
        Self {
            local_node_id,
            following: None,
            peer_follows: BTreeMap::new(),
            cursors: BTreeMap::new(),
        }
    }

    pub fn following(&self) -> Option<[u8; 32]> {
        self.following
    }

    /// Updates a peer's follow edge, rejecting zero IDs, cycles, and unbounded peer growth.
    pub fn set_peer_follow(&mut self, follower: [u8; 32], target: Option<[u8; 32]>) {
        if follower == [0u8; 32] {
            self.peer_follows.remove(&follower);
            return;
        }
        match target {
            Some(t) if t != follower && t != [0u8; 32] => {
                if !self.peer_follows.contains_key(&follower)
                    && self.peer_follows.len() >= MAX_FOLLOW_PEERS
                {
                    return;
                }
                let mut cursor = Some(t);
                let mut visited = BTreeSet::new();
                while let Some(node) = cursor {
                    if node == follower || !visited.insert(node) {
                        return;
                    }
                    cursor = self.peer_follows.get(&node).copied();
                }
                self.peer_follows.insert(follower, t);
            }
            _ => {
                self.peer_follows.remove(&follower);
            }
        }
    }

    /// Begins following `target` if doing so does not introduce a zero peer, self-follow, or cycle.
    pub fn start_following(&mut self, target: [u8; 32]) -> Result<(), CollabError> {
        if target == [0u8; 32] {
            return Err(CollabError::Transport(
                "cannot follow zero node_id".to_owned(),
            ));
        }
        if target == self.local_node_id {
            return Err(CollabError::Transport("cannot follow self".to_owned()));
        }
        let mut cursor = Some(target);
        let mut visited = BTreeSet::new();
        while let Some(node) = cursor {
            if node == self.local_node_id {
                return Err(CollabError::Transport(
                    "follow cycle detected; target chain loops back to local peer".to_owned(),
                ));
            }
            if !visited.insert(node) {
                return Err(CollabError::Transport(
                    "follow cycle detected among remote peers".to_owned(),
                ));
            }
            cursor = self.peer_follows.get(&node).copied();
        }
        self.following = Some(target);
        Ok(())
    }

    /// Stops following (called on manual unfollow, local edit, or explicit scroll).
    pub fn unfollow(&mut self) {
        self.following = None;
    }

    /// Auto-unfollows on local edit and returns `true` when follow mode was disengaged.
    pub fn on_local_edit(&mut self) -> bool {
        self.following.take().is_some()
    }

    /// Auto-unfollows on explicit viewport scroll.
    pub fn on_explicit_scroll(&mut self) -> bool {
        self.following.take().is_some()
    }

    /// Applies an incoming peer cursor update (last-writer-wins by `updated_lamport`).
    pub fn update_cursor(&mut self, cursor: PeerCursorState) -> Result<bool, CollabError> {
        if cursor.node_id == [0u8; 32] {
            return Err(CollabError::Transport(
                "zero node_id rejected in cursor update".to_owned(),
            ));
        }
        validate_label("device_label", &cursor.device_label, 128)?;
        validate_label("doc_id", &cursor.doc_id, 256)?;
        if !self.cursors.contains_key(&cursor.node_id) && self.cursors.len() >= MAX_FOLLOW_PEERS {
            return Err(CollabError::Transport(format!(
                "follow cursor peer cap exceeded ({MAX_FOLLOW_PEERS})"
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

    /// Returns the `(doc_id, line, col)` of the currently followed peer, if known.
    pub fn synced_viewport(&self) -> Option<(&str, usize, usize)> {
        let target = self.following?;
        let c = self.cursors.get(&target)?;
        Some((c.doc_id.as_str(), c.line, c.col))
    }

    pub fn cursors(&self) -> &BTreeMap<[u8; 32], PeerCursorState> {
        &self.cursors
    }
}

/// One hierarchical channel with an associated CRDT shared-notes document ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollabChannel {
    pub channel_id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub notes_doc_id: String,
    pub members: BTreeSet<[u8; 32]>,
}

/// One chat message inside a [`CollabChannelTree`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelChatMessage {
    pub msg_id: u64,
    pub channel_id: String,
    pub sender_node_id: [u8; 32],
    pub body: String,
    pub lamport: u64,
}

/// Self-hosted channel hierarchy and bounded chat log.
#[derive(Debug, Default)]
pub struct CollabChannelTree {
    channels: BTreeMap<String, CollabChannel>,
    messages: Vec<ChannelChatMessage>,
    next_msg_id: u64,
}

impl CollabChannelTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_channel(
        &mut self,
        channel_id: impl Into<String>,
        name: impl Into<String>,
        parent_id: Option<String>,
    ) -> Result<(), CollabError> {
        if self.channels.len() >= MAX_COLLAB_CHANNELS {
            return Err(CollabError::Transport(format!(
                "channel limit exceeded ({MAX_COLLAB_CHANNELS})"
            )));
        }
        let cid = channel_id.into();
        let nm = name.into();
        validate_label("channel_id", &cid, 64)?;
        validate_label("channel_name", &nm, 128)?;
        if self.channels.contains_key(&cid) {
            return Err(CollabError::Transport(format!(
                "channel `{cid}` already exists"
            )));
        }
        if parent_id.as_deref() == Some(cid.as_str()) {
            return Err(CollabError::Transport(
                "channel cannot be its own parent".to_owned(),
            ));
        }
        if let Some(pid) = parent_id.as_deref() {
            if !self.channels.contains_key(pid) {
                return Err(CollabError::Transport(format!(
                    "parent channel `{pid}` not found"
                )));
            }
            let mut depth = 1usize;
            let mut cur = Some(pid);
            let mut visited = BTreeSet::new();
            while let Some(id) = cur {
                if !visited.insert(id) || depth >= MAX_CHANNEL_DEPTH {
                    return Err(CollabError::Transport(format!(
                        "channel depth limit exceeded ({MAX_CHANNEL_DEPTH})"
                    )));
                }
                cur = self.channels.get(id).and_then(|c| c.parent_id.as_deref());
                depth += 1;
            }
        }
        let notes_doc_id = format!("srx:channel:{cid}:notes");
        self.channels.insert(
            cid.clone(),
            CollabChannel {
                channel_id: cid,
                name: nm,
                parent_id,
                notes_doc_id,
                members: BTreeSet::new(),
            },
        );
        Ok(())
    }

    pub fn join_channel(&mut self, channel_id: &str, peer: [u8; 32]) -> Result<(), CollabError> {
        if peer == [0u8; 32] {
            return Err(CollabError::Transport(
                "zero node_id rejected in join_channel".to_owned(),
            ));
        }
        let ch = self
            .channels
            .get_mut(channel_id)
            .ok_or_else(|| CollabError::Transport(format!("channel `{channel_id}` not found")))?;
        if !ch.members.contains(&peer) && ch.members.len() >= MAX_CHANNEL_MEMBERS {
            return Err(CollabError::Transport(format!(
                "channel member cap exceeded ({MAX_CHANNEL_MEMBERS})"
            )));
        }
        ch.members.insert(peer);
        Ok(())
    }

    pub fn post_message(
        &mut self,
        channel_id: &str,
        sender_node_id: [u8; 32],
        body: impl Into<String>,
        lamport: u64,
    ) -> Result<u64, CollabError> {
        if sender_node_id == [0u8; 32] {
            return Err(CollabError::Transport(
                "zero node_id rejected in post_message".to_owned(),
            ));
        }
        let ch = self
            .channels
            .get(channel_id)
            .ok_or_else(|| CollabError::Transport(format!("channel `{channel_id}` not found")))?;
        if !ch.members.contains(&sender_node_id) {
            return Err(CollabError::Transport(format!(
                "sender is not a member of channel `{channel_id}`"
            )));
        }
        let body = body.into();
        if body.trim().is_empty() || body.len() > 8_192 || has_bad_text(&body, true) {
            return Err(CollabError::Transport(
                "invalid channel chat message body".to_owned(),
            ));
        }
        if self.messages.len() >= MAX_CHANNEL_MESSAGES {
            self.messages.remove(0);
        }
        self.next_msg_id = self.next_msg_id.saturating_add(1);
        let id = self.next_msg_id;
        self.messages.push(ChannelChatMessage {
            msg_id: id,
            channel_id: channel_id.to_owned(),
            sender_node_id,
            body,
            lamport,
        });
        Ok(id)
    }

    pub fn channels(&self) -> &BTreeMap<String, CollabChannel> {
        &self.channels
    }

    pub fn messages_for(&self, channel_id: &str) -> Vec<&ChannelChatMessage> {
        self.messages
            .iter()
            .filter(|m| m.channel_id == channel_id)
            .collect()
    }
}

/// Participant state inside an audio-first [`AudioCallRoom`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioCallParticipant {
    pub node_id: [u8; 32],
    pub device_label: String,
    pub muted: bool,
    pub deafened: bool,
    pub speaking: bool,
}

/// Audio-first peer call room wrapping [`LocalAvRoomTransport`] (screen share off by default).
pub struct AudioCallRoom {
    room_id: String,
    transport: LocalAvRoomTransport,
    participants: BTreeMap<[u8; 32], AudioCallParticipant>,
    pub screen_share_active: bool,
}

impl AudioCallRoom {
    pub fn new(room_id: impl Into<String>) -> Result<Self, CollabError> {
        let room_id = room_id.into();
        validate_label("room_id", &room_id, 64)?;
        Ok(Self {
            room_id,
            transport: LocalAvRoomTransport::new(),
            participants: BTreeMap::new(),
            screen_share_active: false,
        })
    }

    pub fn room_id(&self) -> &str {
        &self.room_id
    }

    pub fn join(&mut self, peer: &PeerIdentity) -> Result<(), CollabError> {
        if peer.revoked {
            return Err(CollabError::Transport(
                "revoked peer cannot join audio call".to_owned(),
            ));
        }
        if peer.node_id == [0u8; 32] {
            return Err(CollabError::Transport(
                "zero node_id cannot join audio call".to_owned(),
            ));
        }
        validate_label("device_label", &peer.device_label, 128)?;
        if self.participants.len() >= MAX_CALL_PARTICIPANTS
            && !self.participants.contains_key(&peer.node_id)
        {
            return Err(CollabError::Transport(format!(
                "call participant cap exceeded ({MAX_CALL_PARTICIPANTS})"
            )));
        }
        self.transport.join_room(&self.room_id, peer)?;
        self.participants.insert(
            peer.node_id,
            AudioCallParticipant {
                node_id: peer.node_id,
                device_label: peer.device_label.clone(),
                muted: false,
                deafened: false,
                speaking: false,
            },
        );
        Ok(())
    }

    pub fn leave(&mut self, node_id: &[u8; 32]) {
        self.participants.remove(node_id);
        if self.participants.is_empty() {
            let _ = self.transport.leave_room(&self.room_id);
            self.screen_share_active = false;
        }
    }

    pub fn set_muted(&mut self, node_id: &[u8; 32], muted: bool) -> Result<(), CollabError> {
        let p = self
            .participants
            .get_mut(node_id)
            .ok_or_else(|| CollabError::Transport("participant not in call".to_owned()))?;
        p.muted = muted;
        Ok(())
    }

    pub fn set_deafened(&mut self, node_id: &[u8; 32], deafened: bool) -> Result<(), CollabError> {
        let p = self
            .participants
            .get_mut(node_id)
            .ok_or_else(|| CollabError::Transport("participant not in call".to_owned()))?;
        p.deafened = deafened;
        if deafened {
            p.muted = true;
        }
        Ok(())
    }

    pub fn glare_role(&self, local: &[u8; 32], remote: &[u8; 32]) -> SdpGlareRole {
        resolve_sdp_glare(local, remote)
    }

    pub fn participants(&self) -> &BTreeMap<[u8; 32], AudioCallParticipant> {
        &self.participants
    }
}
