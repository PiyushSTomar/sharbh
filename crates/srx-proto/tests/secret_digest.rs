//! Property and boundary tests for `SecretDigest<const N: usize>`.

use proptest::prelude::*;
use srx_proto::SecretDigest;
use zeroize::ZeroizeOnDrop;

fn assert_zeroize_on_drop<T: ZeroizeOnDrop>() {}

#[test]
fn implements_zeroize_on_drop_and_redacts_debug() {
    assert_zeroize_on_drop::<SecretDigest<16>>();
    assert_zeroize_on_drop::<SecretDigest<32>>();
    assert_zeroize_on_drop::<SecretDigest<48>>();

    let sample = [0xABu8; 32];
    let digest = SecretDigest::from_bytes(sample);
    let rendered = format!("{digest:?}");
    assert_eq!(rendered, "SecretDigest([REDACTED])");
    assert!(!rendered.contains("ab"));
    assert!(!rendered.contains("AB"));
    assert_eq!(digest.expose_secret(), &sample);
}

proptest! {
    #[test]
    fn ct_eq_matches_exact_bytes_16(
        bytes in any::<[u8; 16]>(),
        flip_idx in 0usize..16,
        flip_bit in 0u8..8,
    ) {
        let a = SecretDigest::from_bytes(bytes);
        let b = SecretDigest::from_bytes(bytes);
        prop_assert!(a.ct_eq(&b));
        prop_assert_eq!(a.expose_secret(), &bytes);

        let mut other = bytes;
        other[flip_idx] ^= 1u8 << flip_bit;
        let c = SecretDigest::from_bytes(other);
        prop_assert!(!a.ct_eq(&c));
    }

    #[test]
    fn ct_eq_matches_exact_bytes_32(
        bytes in any::<[u8; 32]>(),
        flip_idx in 0usize..32,
        flip_bit in 0u8..8,
    ) {
        let a = SecretDigest::from_bytes(bytes);
        let b = SecretDigest::from_bytes(bytes);
        prop_assert!(a.ct_eq(&b));
        prop_assert_eq!(format!("{a:?}"), "SecretDigest([REDACTED])");

        let mut other = bytes;
        other[flip_idx] ^= 1u8 << flip_bit;
        let c = SecretDigest::from_bytes(other);
        prop_assert!(!a.ct_eq(&c));
    }

    #[test]
    fn ct_eq_matches_exact_bytes_48(
        bytes in any::<[u8; 48]>(),
        flip_idx in 0usize..48,
        flip_bit in 0u8..8,
    ) {
        let a = SecretDigest::from_bytes(bytes);
        let b = SecretDigest::from_bytes(bytes);
        prop_assert!(a.ct_eq(&b));
        prop_assert_eq!(a.expose_secret(), &bytes);

        let mut other = bytes;
        other[flip_idx] ^= 1u8 << flip_bit;
        let c = SecretDigest::from_bytes(other);
        prop_assert!(!a.ct_eq(&c));
    }
}
