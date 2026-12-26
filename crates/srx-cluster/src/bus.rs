//! Fenced local [`ClusterEventBus`] rejecting wildcards and stale `fence_token`s (`TC-31`).

use crate::types::{BusEnvelope, ClusterEventBus, HoldReason};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Mutex;
use subtle::ConstantTimeEq;

/// Maximum deduplication keys retained in [`FencedEventBus`].
pub const MAX_SEEN_KEYS: usize = 16_384;
/// Maximum acknowledged `(topic, seq)` records retained in [`FencedEventBus`].
pub const MAX_ACKED_ENTRIES: usize = 16_384;
/// Maximum payload bytes allowed in one [`BusEnvelope`] (`1 MiB`).
pub const MAX_BUS_PAYLOAD_BYTES: usize = 1024 * 1024;

fn validate_topic(topic: &str) -> Result<(), HoldReason> {
    if topic.is_empty() || topic.len() > 128 {
        return Err(HoldReason::WildcardTopicRejected(topic.to_owned()));
    }
    let all_valid = topic.split('.').all(|seg| {
        !seg.is_empty()
            && seg
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    });
    if !all_valid {
        return Err(HoldReason::WildcardTopicRejected(topic.to_owned()));
    }
    Ok(())
}

struct BusState {
    next_seq: u64,
    active_fence: u64,
    seen_keys: BTreeMap<[u8; 16], (u64, String, [u8; 32])>,
    seq_topics: BTreeMap<u64, String>,
    acked: BTreeMap<(String, u64), u64>,
}

/// In-memory fenced event bus matching `specs/compute.md` §2.3 (zero `async-nats`).
pub struct FencedEventBus {
    state: Mutex<BusState>,
}

impl Default for FencedEventBus {
    fn default() -> Self {
        Self::new(1)
    }
}

impl FencedEventBus {
    pub fn new(initial_fence: u64) -> Self {
        Self {
            state: Mutex::new(BusState {
                next_seq: 1,
                active_fence: initial_fence.max(1),
                seen_keys: BTreeMap::new(),
                seq_topics: BTreeMap::new(),
                acked: BTreeMap::new(),
            }),
        }
    }

    /// Advances the active fencing epoch monotonically.
    pub fn advance_fence(&self, new_fence: u64) -> Result<(), HoldReason> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if new_fence == 0 || new_fence < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: new_fence,
            });
        }
        guard.active_fence = new_fence;
        Ok(())
    }
}

impl ClusterEventBus for FencedEventBus {
    fn publish(&self, env: &BusEnvelope) -> Result<u64, HoldReason> {
        validate_topic(&env.topic)?;
        if env.payload_bytes.len() > MAX_BUS_PAYLOAD_BYTES {
            return Err(HoldReason::InvalidJobSpec(format!(
                "bus envelope payload exceeds {MAX_BUS_PAYLOAD_BYTES} bytes"
            )));
        }
        if env.idempotency_key.0 == [0u8; 16] {
            return Err(HoldReason::InvalidJobSpec(
                "bus envelope idempotency_key cannot be all zeros".to_owned(),
            ));
        }
        let actual_digest: [u8; 32] = Sha256::digest(&env.payload_bytes).into();
        if !bool::from(actual_digest.ct_eq(&env.payload_digest.0)) {
            return Err(HoldReason::InvalidJobSpec(
                "bus envelope payload_digest mismatch".to_owned(),
            ));
        }

        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if env.fence_token == 0 || env.fence_token < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: env.fence_token,
            });
        }
        if let Some((seq, seen_topic, seen_digest)) = guard.seen_keys.get(&env.idempotency_key.0) {
            if seen_topic == &env.topic && bool::from(seen_digest.ct_eq(&env.payload_digest.0)) {
                return Ok(*seq);
            }
            return Err(HoldReason::InvalidJobSpec(
                "idempotency key reused with different topic or payload".to_owned(),
            ));
        }
        if guard.seen_keys.len() >= MAX_SEEN_KEYS {
            return Err(HoldReason::TransportLost(
                "event bus capacity exceeded".to_owned(),
            ));
        }
        let next_seq = guard
            .next_seq
            .checked_add(1)
            .ok_or_else(|| HoldReason::TransportLost("event bus sequence exhausted".to_owned()))?;
        let seq = guard.next_seq;
        guard.next_seq = next_seq;
        guard.seen_keys.insert(
            env.idempotency_key.0,
            (seq, env.topic.clone(), env.payload_digest.0),
        );
        if env.fence_token > guard.active_fence {
            guard.active_fence = env.fence_token;
        }
        guard.seq_topics.insert(seq, env.topic.clone());
        Ok(seq)
    }

    fn ack(&self, topic: &str, seq: u64, fence_token: u64) -> Result<(), HoldReason> {
        validate_topic(topic)?;
        let mut guard = self
            .state
            .lock()
            .map_err(|_| HoldReason::TransportLost("event bus lock poisoned".to_owned()))?;
        if fence_token == 0 || fence_token < guard.active_fence {
            return Err(HoldReason::StaleFenceToken {
                active: guard.active_fence,
                received: fence_token,
            });
        }
        if seq == 0 || seq >= guard.next_seq {
            return Err(HoldReason::InvalidJobSpec(
                "cannot ack unpublished sequence number".to_owned(),
            ));
        }
        if guard.seq_topics.get(&seq).map(String::as_str) != Some(topic) {
            return Err(HoldReason::InvalidJobSpec(
                "cannot ack sequence number for mismatched topic".to_owned(),
            ));
        }
        let key = (topic.to_owned(), seq);
        if !guard.acked.contains_key(&key) && guard.acked.len() >= MAX_ACKED_ENTRIES {
            return Err(HoldReason::TransportLost(
                "event bus capacity exceeded".to_owned(),
            ));
        }
        if fence_token > guard.active_fence {
            guard.active_fence = fence_token;
        }
        guard.acked.insert(key, fence_token);
        Ok(())
    }
}
