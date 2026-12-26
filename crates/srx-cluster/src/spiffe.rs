//! Exact-match SPIFFE ID parsing and constant-time SVID digest pinning (`FF-114`, `TC-31`).

use crate::types::{HoldReason, Principal, PrincipalId};
use serde::{Deserialize, Deserializer, Serialize};
use srx_proto::ContentDigest;
use std::collections::BTreeMap;
use subtle::ConstantTimeEq;

/// Maximum byte length of a validated SPIFFE URI.
pub const MAX_SPIFFE_ID_BYTES: usize = 256;
/// Maximum number of pinned SPIFFE identities held in one registry.
pub const MAX_SPIFFE_PINS: usize = 1_024;

/// Validated exact `spiffe://<trust-domain>/<workload-path>` identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct SpiffeId(String);

impl<'de> Deserialize<'de> for SpiffeId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

impl SpiffeId {
    /// Parses a strict SPIFFE ID with no wildcards, traversal, query, fragment, or userinfo.
    pub fn parse(raw: &str) -> Result<Self, HoldReason> {
        if raw.is_empty()
            || raw.len() > MAX_SPIFFE_ID_BYTES
            || raw.chars().any(|c| c.is_control() || c.is_whitespace())
            || raw.contains('*')
            || raw.contains('?')
            || raw.contains('>')
            || raw.contains('#')
            || raw.contains('@')
            || raw.contains('\\')
        {
            return Err(HoldReason::SpiffeIdentityMismatch(format!(
                "invalid or wildcard SPIFFE ID '{raw}'"
            )));
        }
        let Some(rest) = raw.strip_prefix("spiffe://") else {
            return Err(HoldReason::SpiffeIdentityMismatch(format!(
                "SPIFFE ID must start with 'spiffe://': '{raw}'"
            )));
        };
        let Some((trust_domain, path)) = rest.split_once('/') else {
            return Err(HoldReason::SpiffeIdentityMismatch(format!(
                "SPIFFE ID missing workload path: '{raw}'"
            )));
        };
        if trust_domain.is_empty()
            || trust_domain.len() > 255
            || trust_domain
                .rsplit('.')
                .next()
                .is_some_and(|tld| !tld.is_empty() && tld.bytes().all(|b| b.is_ascii_digit()))
            || !trust_domain.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
        {
            return Err(HoldReason::SpiffeIdentityMismatch(format!(
                "invalid trust domain in SPIFFE ID '{raw}'"
            )));
        }
        if path.is_empty() {
            return Err(HoldReason::SpiffeIdentityMismatch(format!(
                "empty workload path in SPIFFE ID '{raw}'"
            )));
        }
        for seg in path.split('/') {
            if seg.is_empty()
                || seg == "."
                || seg == ".."
                || seg.bytes().all(|b| b == b'.')
                || !seg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
            {
                return Err(HoldReason::SpiffeIdentityMismatch(format!(
                    "invalid path segment in SPIFFE ID '{raw}'"
                )));
            }
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Registry mapping exact [`SpiffeId`]s to pinned SHA-256 SVID digests.
#[derive(Debug, Clone, Default)]
pub struct SpiffePinRegistry {
    pins: BTreeMap<SpiffeId, [u8; 32]>,
}

impl SpiffePinRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an exact `(spiffe_id, svid_sha256)` pin. Rejects all-zero digests.
    pub fn pin(&mut self, spiffe_id: SpiffeId, svid_sha256: [u8; 32]) -> Result<(), HoldReason> {
        if bool::from(svid_sha256.ct_eq(&[0u8; 32])) {
            return Err(HoldReason::SpiffeUnpinned(
                "refusing all-zero SVID digest pin".to_owned(),
            ));
        }
        if !self.pins.contains_key(&spiffe_id) && self.pins.len() >= MAX_SPIFFE_PINS {
            return Err(HoldReason::SpiffeUnpinned(
                "SPIFFE pin registry capacity exceeded".to_owned(),
            ));
        }
        self.pins.insert(spiffe_id, svid_sha256);
        Ok(())
    }

    /// Verifies `raw_id` and `presented_digest` strictly in constant time (`subtle`).
    pub fn verify_exact(
        &self,
        raw_id: &str,
        presented_digest: &[u8; 32],
    ) -> Result<SpiffeId, HoldReason> {
        if bool::from(presented_digest.ct_eq(&[0u8; 32])) {
            return Err(HoldReason::SpiffeIdentityMismatch(
                "refusing all-zero presented SVID digest".to_owned(),
            ));
        }
        let id = SpiffeId::parse(raw_id)?;
        let Some(expected) = self.pins.get(&id) else {
            return Err(HoldReason::SpiffeUnpinned(id.as_str().to_owned()));
        };
        if !bool::from(expected.ct_eq(presented_digest)) {
            return Err(HoldReason::SpiffeIdentityMismatch(id.as_str().to_owned()));
        }
        Ok(id)
    }
}

/// Cluster [`Principal`] backed by a pinned [`SpiffePinRegistry`].
#[derive(Debug, Clone)]
pub struct SpiffePrincipal {
    id: PrincipalId,
    registry: SpiffePinRegistry,
}

impl SpiffePrincipal {
    pub fn new(self_id: SpiffeId, registry: SpiffePinRegistry) -> Self {
        Self {
            id: PrincipalId(self_id.as_str().to_owned()),
            registry,
        }
    }
}

impl Principal for SpiffePrincipal {
    fn identity(&self) -> &PrincipalId {
        &self.id
    }

    fn verify_peer(
        &self,
        peer: &PrincipalId,
        token_digest: &ContentDigest,
    ) -> Result<(), HoldReason> {
        let _ = self.registry.verify_exact(&peer.0, &token_digest.0)?;
        Ok(())
    }
}
