//! Clean-room `K-INV-15`-compliant headless collaboration workbench model for Wave 4 Zed parity:
//! peer presence, remote cursors, cycle-free follow mode, channel tree, and audio-first calls
//! (`FF-105`, `FF-163`). Zero external Zed Cloud endpoints.

use serde::{Deserialize, Serialize};
use srx_kit::SurfaceError;
use srx_policy::{is_invisible_format, validate_relay_authority};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum peer follow relationships retained in [`CollabWorkbenchModel`].
pub const MAX_UI_FOLLOW_PEERS: usize = 256;

/// One remote peer's presence and cursor position inside [`CollabWorkbenchModel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPeerPresence {
    pub peer_id: String,
    pub display_name: String,
    pub doc_path: String,
    pub line: usize,
    pub col: usize,
    pub muted: bool,
    pub deafened: bool,
}

/// One collaboration channel shown in the Collab panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiCollabChannel {
    pub id: String,
    pub name: String,
    pub notes_doc_id: String,
    pub members: BTreeSet<String>,
}

/// Headless collaboration workbench state (strictly read-only on TV kiosks).
#[derive(Debug, Default)]
pub struct CollabWorkbenchModel {
    pub local_peer_id: String,
    pub relay_url: Option<String>,
    pub following_peer: Option<String>,
    peer_follows: BTreeMap<String, String>,
    peers: BTreeMap<String, UiPeerPresence>,
    channels: BTreeMap<String, UiCollabChannel>,
    pub in_call: bool,
    pub local_muted: bool,
    pub local_deafened: bool,
    pub screen_share_active: bool,
}

impl CollabWorkbenchModel {
    pub fn new(local_peer_id: impl Into<String>) -> Self {
        Self {
            local_peer_id: local_peer_id.into(),
            ..Self::default()
        }
    }

    pub fn peers(&self) -> &BTreeMap<String, UiPeerPresence> {
        &self.peers
    }

    pub fn channels(&self) -> &BTreeMap<String, UiCollabChannel> {
        &self.channels
    }

    /// Configures a self-hosted P2P relay URL, rejecting external Zed Cloud endpoints.
    pub fn set_relay_url(
        &mut self,
        url: impl Into<String>,
        kiosk_tv: bool,
    ) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let url = url.into();
        let validated = validate_relay_authority(url.trim())
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        self.relay_url = Some(validated.canonical_url);
        Ok(())
    }

    /// Updates incoming remote peer presence (allowed on TV kiosks for read-only viewing).
    pub fn upsert_peer_presence(&mut self, presence: UiPeerPresence) -> Result<(), SurfaceError> {
        if presence.peer_id.trim().is_empty()
            || presence.display_name.chars().any(is_invisible_format)
        {
            return Err(SurfaceError::Platform("invalid peer presence".to_owned()));
        }
        self.peers.insert(presence.peer_id.clone(), presence);
        Ok(())
    }

    /// Updates the peer follow graph, ignoring cycles and enforcing [`MAX_UI_FOLLOW_PEERS`].
    pub fn set_peer_follow(&mut self, follower: impl Into<String>, target: Option<String>) {
        let f = follower.into();
        let Some(t) = target else {
            self.peer_follows.remove(&f);
            return;
        };
        if t == f {
            self.peer_follows.remove(&f);
            return;
        }
        if !self.peer_follows.contains_key(&f) && self.peer_follows.len() >= MAX_UI_FOLLOW_PEERS {
            return;
        }
        let mut cursor = Some(t.as_str());
        let mut visited = BTreeSet::new();
        while let Some(id) = cursor {
            if id == f || !visited.insert(id) {
                return;
            }
            cursor = self.peer_follows.get(id).map(String::as_str);
        }
        self.peer_follows.insert(f, t);
    }

    /// Starts following a remote peer unless doing so creates a follow cycle.
    pub fn follow_peer(&mut self, target_id: &str) -> Result<(), SurfaceError> {
        if target_id == self.local_peer_id {
            return Err(SurfaceError::Platform("cannot follow self".to_owned()));
        }
        let mut cursor = Some(target_id);
        let mut visited = BTreeSet::new();
        while let Some(id) = cursor {
            if id == self.local_peer_id {
                return Err(SurfaceError::Platform("follow cycle rejected".to_owned()));
            }
            if !visited.insert(id) {
                return Err(SurfaceError::Platform(
                    "remote follow cycle rejected".to_owned(),
                ));
            }
            cursor = self.peer_follows.get(id).map(String::as_str);
        }
        self.following_peer = Some(target_id.to_owned());
        Ok(())
    }

    pub fn unfollow(&mut self) {
        self.following_peer = None;
    }

    /// Auto-unfollows on local edit and returns `true` if follow mode disengaged.
    pub fn on_local_edit(&mut self) -> bool {
        self.following_peer.take().is_some()
    }

    pub fn synced_cursor(&self) -> Option<(&str, usize, usize)> {
        let id = self.following_peer.as_deref()?;
        let p = self.peers.get(id)?;
        Some((p.doc_path.as_str(), p.line, p.col))
    }

    pub fn remote_cursors_for_doc(&self, doc_path: &str) -> Vec<&UiPeerPresence> {
        self.peers
            .values()
            .filter(|p| p.doc_path == doc_path)
            .collect()
    }

    pub fn create_channel(
        &mut self,
        id: impl Into<String>,
        name: impl Into<String>,
        kiosk_tv: bool,
    ) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let id = id.into();
        let name = name.into();
        if id.trim().is_empty() || name.trim().is_empty() || name.chars().any(is_invisible_format) {
            return Err(SurfaceError::Platform("invalid channel".to_owned()));
        }
        let notes_doc_id = format!("srx:channel:{id}:notes");
        let mut members = BTreeSet::new();
        members.insert(self.local_peer_id.clone());
        self.channels.insert(
            id.clone(),
            UiCollabChannel {
                id,
                name,
                notes_doc_id,
                members,
            },
        );
        Ok(())
    }

    pub fn join_call(&mut self, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.in_call = true;
        self.screen_share_active = false;
        Ok(())
    }

    pub fn leave_call(&mut self, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.in_call = false;
        self.screen_share_active = false;
        Ok(())
    }

    pub fn toggle_mute(&mut self, kiosk_tv: bool) -> Result<bool, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.local_muted = !self.local_muted;
        Ok(self.local_muted)
    }

    pub fn toggle_deafen(&mut self, kiosk_tv: bool) -> Result<bool, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.local_deafened = !self.local_deafened;
        if self.local_deafened {
            self.local_muted = true;
        }
        Ok(self.local_deafened)
    }
}
