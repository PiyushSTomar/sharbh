#![forbid(unsafe_code)]

//! Custom `rustls 0.23` `CryptoProvider` combining `ring` with `srx-pqc-sys` `X25519MLKEM768`
//! over the safe `srx-sandbox-sys::pqc` FFI seam (`ADR-0010` §§1, 4).

use crate::SandboxError;
use rustls::crypto::{
    ActiveKeyExchange, CompletedKeyExchange, CryptoProvider, SharedSecret, SupportedKxGroup,
};
use rustls::ffdhe_groups::FfdheGroup;
use rustls::{ClientConfig, Error, NamedGroup, PeerMisbehaved, ProtocolVersion, RootCertStore};
use srx_sandbox_sys::pqc::{
    PQC_MLKEM768_CT_BYTES, PQC_MLKEM768_DK_BYTES, PQC_MLKEM768_EK_BYTES,
    PQC_MLKEM768_ENCAP_SEED_BYTES, PQC_MLKEM768_KEYGEN_SEED_BYTES, PQC_MLKEM768_SS_BYTES,
    is_pqc_archive_linked, mlkem768_decapsulate, mlkem768_encapsulate, mlkem768_keypair,
};
use std::sync::Arc;
use zeroize::Zeroizing;

const X25519_PUB_LEN: usize = 32;
const CLIENT_SHARE_LEN: usize = PQC_MLKEM768_EK_BYTES + X25519_PUB_LEN;
const SERVER_SHARE_LEN: usize = PQC_MLKEM768_CT_BYTES + X25519_PUB_LEN;
const INVALID_KEY_SHARE: Error = Error::PeerMisbehaved(PeerMisbehaved::InvalidKeyShare);
const ARCHIVE_MISSING_ERR: &str = "srx-pqc-sys archive is not linked";

/// Hybrid `RFC 10024` `X25519MLKEM768` key exchange group backed by `srx-pqc-sys` and `ring`.
pub static X25519MLKEM768: &dyn SupportedKxGroup = &X25519MlKem768Group;

fn is_all_zero(slice: &[u8]) -> bool {
    let mut acc = 0u8;
    for &b in slice {
        acc |= b;
    }
    core::hint::black_box(acc) == 0
}

fn fill_random(buf: &mut [u8]) -> Result<(), Error> {
    // `ring` stays the pinned default random/classical provider under `deny.toml`.
    #[allow(deprecated)]
    let rng = rustls::crypto::ring::default_provider().secure_random;
    rng.fill(buf).map_err(Error::from)?;
    if is_all_zero(buf) {
        return Err(Error::General("CSPRNG returned all-zero entropy".into()));
    }
    Ok(())
}

#[derive(Debug)]
struct X25519MlKem768Group;

impl SupportedKxGroup for X25519MlKem768Group {
    fn start(&self) -> Result<Box<dyn ActiveKeyExchange>, Error> {
        if !is_pqc_archive_linked() {
            return Err(Error::General(ARCHIVE_MISSING_ERR.into()));
        }
        let classical = rustls::crypto::ring::kx_group::X25519.start()?;
        let mut seed64 = Zeroizing::new([0u8; PQC_MLKEM768_KEYGEN_SEED_BYTES]);
        fill_random(&mut *seed64)?;
        let (ek, dk) = mlkem768_keypair(&seed64)
            .map_err(|e| Error::General(format!("mlkem768_keypair failed: {e}")))?;
        let mlkem_dk = Zeroizing::new(dk);
        if ek.len() != PQC_MLKEM768_EK_BYTES
            || is_all_zero(&ek)
            || mlkem_dk.len() != PQC_MLKEM768_DK_BYTES
            || is_all_zero(&mlkem_dk)
            || classical.pub_key().len() != X25519_PUB_LEN
            || is_all_zero(classical.pub_key())
        {
            return Err(INVALID_KEY_SHARE);
        }

        let mut combined_pub_key = Vec::with_capacity(CLIENT_SHARE_LEN);
        combined_pub_key.extend_from_slice(&ek);
        combined_pub_key.extend_from_slice(classical.pub_key());

        Ok(Box::new(ActiveX25519MlKem768 {
            classical,
            mlkem_dk,
            combined_pub_key,
        }))
    }

    fn start_and_complete(&self, client_share: &[u8]) -> Result<CompletedKeyExchange, Error> {
        if !is_pqc_archive_linked() {
            return Err(Error::General(ARCHIVE_MISSING_ERR.into()));
        }
        if client_share.len() != CLIENT_SHARE_LEN {
            return Err(INVALID_KEY_SHARE);
        }
        let (pq_ek_bytes, classical_pk) = client_share.split_at(PQC_MLKEM768_EK_BYTES);
        if is_all_zero(pq_ek_bytes) || is_all_zero(classical_pk) {
            return Err(INVALID_KEY_SHARE);
        }
        let cl = rustls::crypto::ring::kx_group::X25519.start_and_complete(classical_pk)?;
        let mut seed32 = Zeroizing::new([0u8; PQC_MLKEM768_ENCAP_SEED_BYTES]);
        fill_random(&mut *seed32)?;
        let (ct, pq_ss) =
            mlkem768_encapsulate(pq_ek_bytes, &seed32).map_err(|_| INVALID_KEY_SHARE)?;
        let pq_ss = Zeroizing::new(pq_ss);
        if ct.len() != PQC_MLKEM768_CT_BYTES
            || is_all_zero(&ct)
            || cl.pub_key.len() != X25519_PUB_LEN
            || is_all_zero(&cl.pub_key)
        {
            return Err(INVALID_KEY_SHARE);
        }

        let mut pub_key = Vec::with_capacity(SERVER_SHARE_LEN);
        pub_key.extend_from_slice(&ct);
        pub_key.extend_from_slice(&cl.pub_key);

        let cl_bytes = cl.secret.secret_bytes();
        if pq_ss.len() != PQC_MLKEM768_SS_BYTES
            || cl_bytes.len() != X25519_PUB_LEN
            || is_all_zero(&*pq_ss)
            || is_all_zero(cl_bytes)
        {
            return Err(INVALID_KEY_SHARE);
        }
        let mut secret_bytes =
            Zeroizing::new(Vec::with_capacity(PQC_MLKEM768_SS_BYTES + cl_bytes.len()));
        secret_bytes.extend_from_slice(&*pq_ss);
        secret_bytes.extend_from_slice(cl_bytes);

        Ok(CompletedKeyExchange {
            group: NamedGroup::X25519MLKEM768,
            pub_key,
            secret: SharedSecret::from(secret_bytes.as_slice()),
        })
    }

    fn ffdhe_group(&self) -> Option<FfdheGroup<'static>> {
        None
    }

    fn name(&self) -> NamedGroup {
        NamedGroup::X25519MLKEM768
    }

    fn usable_for_version(&self, version: ProtocolVersion) -> bool {
        version == ProtocolVersion::TLSv1_3
    }
}

struct ActiveX25519MlKem768 {
    classical: Box<dyn ActiveKeyExchange>,
    mlkem_dk: Zeroizing<Vec<u8>>,
    combined_pub_key: Vec<u8>,
}

impl ActiveKeyExchange for ActiveX25519MlKem768 {
    fn complete(self: Box<Self>, peer_pub_key: &[u8]) -> Result<SharedSecret, Error> {
        if !is_pqc_archive_linked() {
            return Err(Error::General(ARCHIVE_MISSING_ERR.into()));
        }
        if peer_pub_key.len() != SERVER_SHARE_LEN {
            return Err(INVALID_KEY_SHARE);
        }
        let (pq_ct_bytes, classical_pk) = peer_pub_key.split_at(PQC_MLKEM768_CT_BYTES);
        if is_all_zero(pq_ct_bytes) || is_all_zero(classical_pk) {
            return Err(INVALID_KEY_SHARE);
        }
        let ActiveX25519MlKem768 {
            classical,
            mlkem_dk,
            ..
        } = *self;
        if mlkem_dk.len() != PQC_MLKEM768_DK_BYTES || is_all_zero(&mlkem_dk) {
            return Err(INVALID_KEY_SHARE);
        }

        let cl_ss = classical.complete(classical_pk)?;
        let pq_ss = Zeroizing::new(
            mlkem768_decapsulate(&mlkem_dk, pq_ct_bytes).map_err(|_| INVALID_KEY_SHARE)?,
        );

        let cl_bytes = cl_ss.secret_bytes();
        if pq_ss.len() != PQC_MLKEM768_SS_BYTES
            || cl_bytes.len() != X25519_PUB_LEN
            || is_all_zero(&*pq_ss)
            || is_all_zero(cl_bytes)
        {
            return Err(INVALID_KEY_SHARE);
        }
        let mut secret_bytes =
            Zeroizing::new(Vec::with_capacity(PQC_MLKEM768_SS_BYTES + cl_bytes.len()));
        secret_bytes.extend_from_slice(&*pq_ss);
        secret_bytes.extend_from_slice(cl_bytes);

        Ok(SharedSecret::from(secret_bytes.as_slice()))
    }

    fn hybrid_component(&self) -> Option<(NamedGroup, &[u8])> {
        Some((self.classical.group(), self.classical.pub_key()))
    }

    fn complete_hybrid_component(
        self: Box<Self>,
        peer_pub_key: &[u8],
    ) -> Result<SharedSecret, Error> {
        if peer_pub_key.len() != X25519_PUB_LEN || is_all_zero(peer_pub_key) {
            return Err(INVALID_KEY_SHARE);
        }
        let ss = self.classical.complete(peer_pub_key)?;
        if ss.secret_bytes().len() != X25519_PUB_LEN || is_all_zero(ss.secret_bytes()) {
            return Err(INVALID_KEY_SHARE);
        }
        Ok(ss)
    }

    fn pub_key(&self) -> &[u8] {
        &self.combined_pub_key
    }

    fn ffdhe_group(&self) -> Option<FfdheGroup<'static>> {
        None
    }

    fn group(&self) -> NamedGroup {
        NamedGroup::X25519MLKEM768
    }
}

/// Returns a `rustls::crypto::CryptoProvider` combining `ring` with `X25519MLKEM768` preferred first.
pub fn pqc_ring_provider() -> CryptoProvider {
    // Keeps `aws-lc-rs` and `aws-lc-sys` banned in `deny.toml` (`ADR-0010` §1).
    #[allow(deprecated)]
    let mut provider = rustls::crypto::ring::default_provider();
    provider.kx_groups.insert(0, X25519MLKEM768);
    provider
}

/// Builds a TLS 1.3-only `ClientConfig` backed by [`pqc_ring_provider`].
///
/// Fails closed when the excluded `srx-pqc-sys` static archive is not linked.
pub fn build_pqc_tls13_client_config(roots: RootCertStore) -> Result<ClientConfig, SandboxError> {
    if !is_pqc_archive_linked() {
        return Err(SandboxError::HelperSpawnFailed(
            ARCHIVE_MISSING_ERR.to_owned(),
        ));
    }
    if roots.is_empty() {
        return Err(SandboxError::HelperSpawnFailed(
            "TLS root certificate store must not be empty".to_owned(),
        ));
    }
    let cfg = ClientConfig::builder_with_provider(Arc::new(pqc_ring_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("rustls PQC TLS 1.3 failed: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(cfg)
}

/// Builds a TLS 1.3-only `X25519MLKEM768` `ClientConfig` pinned to `webpki-roots`.
pub fn build_pqc_strict_webpki_client_config() -> Result<ClientConfig, SandboxError> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    build_pqc_tls13_client_config(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pqc_tls_share_sizes_and_zero_checks() {
        assert_eq!(CLIENT_SHARE_LEN, 1216);
        assert_eq!(SERVER_SHARE_LEN, 1120);
        assert!(is_all_zero(&[0u8; 32]));
        assert!(!is_all_zero(&[0u8, 0, 1, 0]));
        assert!(
            X25519MLKEM768
                .start_and_complete(&[0u8; CLIENT_SHARE_LEN])
                .is_err()
        );
        assert!(X25519MLKEM768.usable_for_version(ProtocolVersion::TLSv1_3));
        assert!(!X25519MLKEM768.usable_for_version(ProtocolVersion::TLSv1_2));
        assert!(build_pqc_tls13_client_config(RootCertStore::empty()).is_err());
    }
}
