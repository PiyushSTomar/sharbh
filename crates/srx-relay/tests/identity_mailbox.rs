#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use ring::agreement::{EphemeralPrivateKey, X25519};
use ring::rand::SystemRandom;
use srx_proto::MAX_PUSH_BOX_BYTES;
use srx_relay::RelayError;
use srx_relay::push::{
    BlindMailbox, BlindMailboxEnvelope, MAILBOX_PAD_LARGE_BYTES, MAILBOX_PAD_SMALL_BYTES,
    pad_mailbox_ciphertext, seal_identity_sync_push_box, unpad_mailbox_ciphertext,
    verify_push_box_envelope,
};

#[test]
fn mailbox_padding_uses_4k_and_64k_buckets_and_rejects_tamper() -> Result<(), RelayError> {
    let small = vec![0xABu8; 128];
    let padded_small = pad_mailbox_ciphertext(&small)?;
    assert_eq!(padded_small.len(), MAILBOX_PAD_SMALL_BYTES);
    assert_eq!(unpad_mailbox_ciphertext(&padded_small)?, small);

    let large = vec![0xCDu8; 5_000];
    let padded_large = pad_mailbox_ciphertext(&large)?;
    assert_eq!(padded_large.len(), MAILBOX_PAD_LARGE_BYTES);
    assert_eq!(unpad_mailbox_ciphertext(&padded_large)?, large);

    let oversized = vec![0xEFu8; MAILBOX_PAD_LARGE_BYTES];
    assert!(pad_mailbox_ciphertext(&oversized).is_err());

    let mut bad_pad = padded_small;
    bad_pad[MAILBOX_PAD_SMALL_BYTES - 1] = 1;
    assert!(unpad_mailbox_ciphertext(&bad_pad).is_err());

    let mut mailbox = BlindMailbox::new();
    let env = BlindMailboxEnvelope::new_padded([1u8; 16], [2u8; 32], [3u8; 32], 1_000, &small)?;
    assert_eq!(env.mls_ciphertext.len(), MAILBOX_PAD_SMALL_BYTES);
    mailbox.deposit(env, 100)?;
    let drained = mailbox.fetch_and_drain([2u8; 32], 200);
    assert_eq!(drained.len(), 1);
    assert_eq!(unpad_mailbox_ciphertext(&drained[0].mls_ciphertext)?, small);
    Ok(())
}

#[test]
fn identity_sync_push_box_hides_vault_metadata_and_fits_ceiling()
-> Result<(), Box<dyn std::error::Error>> {
    let sender = SigningKey::from_bytes(&[0x44u8; 32]);
    let rng = SystemRandom::new();
    let recipient_priv =
        EphemeralPrivateKey::generate(&X25519, &rng).map_err(|_| RelayError::ConfigInvalid {
            detail: "keygen failed".to_owned(),
        })?;
    let recipient_pub_bytes =
        recipient_priv
            .compute_public_key()
            .map_err(|_| RelayError::ConfigInvalid {
                detail: "pubkey failed".to_owned(),
            })?;
    let recipient_pub: [u8; 32] = recipient_pub_bytes.as_ref().try_into()?;

    let opaque_ptr = b"opaque-box-ptr:srx:vault:workspace:v1:epoch=42";
    let push_box = seal_identity_sync_push_box(
        [0x11u8; 16],
        [0x22u8; 16],
        &sender,
        &recipient_pub,
        10_000,
        opaque_ptr,
    )?;
    verify_push_box_envelope(&push_box, 1_000)?;
    let encoded = postcard::to_allocvec(&push_box)?;
    assert!(encoded.len() <= MAX_PUSH_BOX_BYTES);
    assert!(!push_box.ciphertext.windows(9).any(|w| w == b"workspace"));
    assert!(!push_box.ciphertext.windows(5).any(|w| w == b"epoch"));
    Ok(())
}

mod props {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn mailbox_padding_buckets_round_trip(
            len in 0usize..=(MAILBOX_PAD_LARGE_BYTES - 4),
            fill in any::<u8>(),
        ) {
            let payload = vec![fill; len];
            let padded = pad_mailbox_ciphertext(&payload);
            prop_assert!(padded.is_ok());
            if let Ok(buf) = padded {
                let expected_bucket = if len + 4 <= MAILBOX_PAD_SMALL_BYTES {
                    MAILBOX_PAD_SMALL_BYTES
                } else {
                    MAILBOX_PAD_LARGE_BYTES
                };
                prop_assert_eq!(buf.len(), expected_bucket);
                let unpadded = unpad_mailbox_ciphertext(&buf);
                prop_assert!(unpadded.is_ok());
                if let Ok(out) = unpadded {
                    prop_assert_eq!(out, payload);
                }
            }
        }
    }
}
