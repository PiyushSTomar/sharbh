//! Tenant- and `TrustRank`-partitioned content-addressed cache (`FF-114`, `TC-28`).

use crate::types::HoldReason;
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::TrustRank;
use std::collections::BTreeMap;
use subtle::ConstantTimeEq;

/// Ownership marker checked before pruning any cache entry (`CMP-10`).
pub const CACHE_OWNER_MARKER: &str = "srx-compute-v1";
/// Maximum entries retained in [`TenantCacheStore`].
pub const MAX_CACHE_ENTRIES: usize = 4_096;
/// Maximum byte length allowed for one cached artifact (`16 MiB`).
pub const MAX_CACHE_ENTRY_BYTES: usize = 16 * 1024 * 1024;
/// Maximum cumulative bytes retained across all entries in [`TenantCacheStore`] (`64 MiB`).
pub const MAX_CACHE_TOTAL_BYTES: usize = 64 * 1024 * 1024;

/// Validated tenant identifier (`1..=64` ASCII `[a-z0-9_-]`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct TenantId(String);

impl<'de> Deserialize<'de> for TenantId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

impl TenantId {
    pub fn parse(raw: &str) -> Result<Self, HoldReason> {
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(HoldReason::TenantCacheViolation(format!(
                "invalid tenant id '{raw}'"
            )));
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Strictly isolated cache partition key binding `(tenant, trust_rank, cache_key)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct CachePartitionKey {
    pub tenant: TenantId,
    pub trust_rank: TrustRank,
    pub cache_key: String,
}

impl<'de> Deserialize<'de> for CachePartitionKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawCachePartitionKey {
            tenant: TenantId,
            trust_rank: TrustRank,
            cache_key: String,
        }
        let raw = RawCachePartitionKey::deserialize(deserializer)?;
        Self::new(raw.tenant, raw.trust_rank, raw.cache_key).map_err(serde::de::Error::custom)
    }
}

impl CachePartitionKey {
    pub fn new(
        tenant: TenantId,
        trust_rank: TrustRank,
        cache_key: impl Into<String>,
    ) -> Result<Self, HoldReason> {
        let key = cache_key.into();
        if key.is_empty()
            || key.len() > 128
            || key == "."
            || key.starts_with('.')
            || key.ends_with('.')
            || key.contains("..")
            || key.bytes().all(|b| b == b'.')
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(HoldReason::TenantCacheViolation(format!(
                "invalid cache_key '{key}'"
            )));
        }
        Ok(Self {
            tenant,
            trust_rank,
            cache_key: key,
        })
    }

    /// Returns the deterministic isolated namespace path `tenant/<t>/rank-<r>/<key>`.
    pub fn namespace_path(&self) -> String {
        format!(
            "tenant/{}/rank-{}/{}",
            self.tenant.as_str(),
            self.trust_rank as u8,
            self.cache_key
        )
    }
}

#[derive(Debug, Clone)]
struct CacheRecord {
    owner_marker: String,
    sha256: [u8; 32],
    bytes: Vec<u8>,
}

/// In-memory content-pinned tenant cache store enforcing exact partition isolation.
#[derive(Debug, Default)]
pub struct TenantCacheStore {
    entries: BTreeMap<CachePartitionKey, CacheRecord>,
    total_bytes: usize,
}

impl TenantCacheStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `bytes` under `key` stamped with [`CACHE_OWNER_MARKER`] and SHA-256 digest.
    pub fn put(
        &mut self,
        key: CachePartitionKey,
        bytes: Vec<u8>,
        owner_marker: &str,
    ) -> Result<[u8; 32], HoldReason> {
        let _ = TenantId::parse(key.tenant.as_str())?;
        let key = CachePartitionKey::new(key.tenant, key.trust_rank, key.cache_key)?;
        if owner_marker != CACHE_OWNER_MARKER {
            return Err(HoldReason::TenantCacheViolation(format!(
                "unexpected cache owner_marker '{owner_marker}'"
            )));
        }
        if bytes.len() > MAX_CACHE_ENTRY_BYTES {
            return Err(HoldReason::TenantCacheViolation(format!(
                "cache entry exceeds {MAX_CACHE_ENTRY_BYTES} byte cap"
            )));
        }
        let prev_len = self.entries.get(&key).map_or(0, |r| r.bytes.len());
        if prev_len == 0
            && !self.entries.contains_key(&key)
            && self.entries.len() >= MAX_CACHE_ENTRIES
        {
            return Err(HoldReason::TenantCacheViolation(format!(
                "tenant cache exceeded {MAX_CACHE_ENTRIES} entries"
            )));
        }
        let new_total = self
            .total_bytes
            .saturating_sub(prev_len)
            .checked_add(bytes.len())
            .ok_or_else(|| {
                HoldReason::TenantCacheViolation("cache byte total overflow".to_owned())
            })?;
        if new_total > MAX_CACHE_TOTAL_BYTES {
            return Err(HoldReason::TenantCacheViolation(format!(
                "tenant cache exceeded {MAX_CACHE_TOTAL_BYTES} byte cap"
            )));
        }
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        self.entries.insert(
            key,
            CacheRecord {
                owner_marker: owner_marker.to_owned(),
                sha256: digest,
                bytes,
            },
        );
        self.total_bytes = new_total;
        Ok(digest)
    }

    /// Fetches bytes strictly from the caller's `(tenant, trust_rank)` partition and checks digest.
    pub fn get(
        &self,
        caller_tenant: &TenantId,
        caller_rank: TrustRank,
        key: &CachePartitionKey,
    ) -> Result<Option<&[u8]>, HoldReason> {
        let _ = CachePartitionKey::new(key.tenant.clone(), key.trust_rank, &key.cache_key)?;
        if &key.tenant != caller_tenant || key.trust_rank != caller_rank {
            return Err(HoldReason::TenantCacheViolation(
                "cross-tenant or cross-TrustRank cache access denied".to_owned(),
            ));
        }
        let Some(rec) = self.entries.get(key) else {
            return Ok(None);
        };
        let actual: [u8; 32] = Sha256::digest(&rec.bytes).into();
        if !bool::from(actual.ct_eq(&rec.sha256)) {
            return Err(HoldReason::TenantCacheViolation(
                "cached entry SHA-256 mismatch".to_owned(),
            ));
        }
        Ok(Some(&rec.bytes))
    }

    /// Prunes entries belonging strictly to `tenant` bearing [`CACHE_OWNER_MARKER`].
    pub fn prune_tenant(&mut self, tenant: &TenantId) -> usize {
        let mut removed = 0usize;
        let mut freed_bytes = 0usize;
        self.entries.retain(|k, v| {
            let prune = &k.tenant == tenant && v.owner_marker == CACHE_OWNER_MARKER;
            if prune {
                removed = removed.saturating_add(1);
                freed_bytes = freed_bytes.saturating_add(v.bytes.len());
            }
            !prune
        });
        self.total_bytes = self.total_bytes.saturating_sub(freed_bytes);
        removed
    }
}
