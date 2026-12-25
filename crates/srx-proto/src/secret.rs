//! Constant-time, zeroizing fixed-size secret digest wrapper (`no_std`).

use core::fmt;
use subtle::ConstantTimeEq;
use zeroize::ZeroizeOnDrop;

/// Fixed-size secret digest or token compared in constant time and zeroized on drop.
///
/// Intentionally omits `PartialEq`, `Eq`, `Ord`, `PartialOrd`, `Hash`, `Deref`,
/// `AsRef<[u8]>`, `Display`, `Clone`, and `Copy` so callers cannot compare bytes
/// with non-constant-time operators or leak raw bytes via formatting.
#[derive(ZeroizeOnDrop)]
pub struct SecretDigest<const N: usize>([u8; N]);

impl<const N: usize> SecretDigest<N> {
    /// Constructs a `SecretDigest` from raw bytes.
    pub const fn from_bytes(bytes: [u8; N]) -> Self {
        Self(bytes)
    }

    /// Compares two digests of equal length in constant time.
    pub fn ct_eq(&self, other: &Self) -> bool {
        bool::from(self.0.ct_eq(&other.0))
    }

    /// Exposes the underlying byte array explicitly for cryptographic boundaries.
    pub fn expose_secret(&self) -> &[u8; N] {
        &self.0
    }
}

impl<const N: usize> fmt::Debug for SecretDigest<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretDigest([REDACTED])")
    }
}
