//! Narrow `G17.5` `id-MLDSA65-Ed25519-SHA512` FFI seam over excluded `srx-pqc-sys` (`ADR-0017`).

use crate::SandboxSysError;

/// Domain-separation context passed to `srx_pqc_compsig_{sign,verify}` for `.srx-depot/` manifests.
pub const PQC_BUNDLE_DOMAIN: &[u8] = b"SRX-BUNDLE-MANIFEST-V1\0";

/// Composite key generation seed length (`ML-DSA-65` 32 B + `Ed25519` 32 B).
pub const PQC_COMPSIG_KEYGEN_SEED_BYTES: usize = 64;

/// Composite signing randomness length (`r` 32 B + `ML-DSA-65` 32 B).
pub const PQC_COMPSIG_SIGN_RAND_BYTES: usize = 64;

/// Composite verification (public) key length (`1,952 + 32 = 1,984 B`).
pub const PQC_COMPSIG_VK_BYTES: usize = 1_984;

/// Composite signing (private) key length (`4,032 + 32 = 4,064 B`).
pub const PQC_COMPSIG_SK_BYTES: usize = 4_064;

/// Composite detached signature length (`r` 32 B + `ML-DSA-65` 3,309 B + `Ed25519` 64 B = `3,405 B`).
pub const PQC_COMPSIG_SIG_BYTES: usize = 3_405;

/// Maximum domain context length accepted by `srx-pqc-sys`.
pub const PQC_MAX_CTX_BYTES: usize = 255;

/// Domain-separation context for optical `SyncFrontier` waterline signatures (`ADR-0017`).
pub const PQC_FRONTIER_DOMAIN: &[u8] = b"SRX-FRONTIER-WATERLINE-V1\0";

/// FIPS 203 `ML-KEM-768` encapsulation (public) key length in bytes.
pub const PQC_MLKEM768_EK_BYTES: usize = 1_184;

/// FIPS 203 `ML-KEM-768` decapsulation (private) key length in bytes.
pub const PQC_MLKEM768_DK_BYTES: usize = 2_400;

/// FIPS 203 `ML-KEM-768` ciphertext length in bytes.
pub const PQC_MLKEM768_CT_BYTES: usize = 1_088;

/// FIPS 203 `ML-KEM-768` shared secret length in bytes.
pub const PQC_MLKEM768_SS_BYTES: usize = 32;

/// FIPS 203 `ML-KEM-768` key generation seed length in bytes.
pub const PQC_MLKEM768_KEYGEN_SEED_BYTES: usize = 64;

/// FIPS 203 `ML-KEM-768` encapsulation randomness length in bytes.
pub const PQC_MLKEM768_ENCAP_SEED_BYTES: usize = 32;

/// Frozen C-ABI version exported by `srx-pqc-sys`.
pub const PQC_ABI_VERSION: u32 = 1;

/// FIPS 204 `ML-DSA-65` key generation seed length in bytes.
pub const PQC_MLDSA65_KEYGEN_SEED_BYTES: usize = 32;

/// FIPS 204 `ML-DSA-65` signing randomness length in bytes.
pub const PQC_MLDSA65_SIGN_RAND_BYTES: usize = 32;

/// FIPS 204 `ML-DSA-65` verification (public) key length in bytes.
pub const PQC_MLDSA65_VK_BYTES: usize = 1_952;

/// FIPS 204 `ML-DSA-65` signing (private) key length in bytes.
pub const PQC_MLDSA65_SK_BYTES: usize = 4_032;

/// FIPS 204 `ML-DSA-65` signature length in bytes.
pub const PQC_MLDSA65_SIG_BYTES: usize = 3_309;

/// FIPS 205 `SLH-DSA-SHAKE-192s` verification (public) key length in bytes.
pub const PQC_SLHDSA_SHAKE_192S_PK_BYTES: usize = 48;

/// FIPS 205 `SLH-DSA-SHAKE-192s` signature length in bytes.
pub const PQC_SLHDSA_SHAKE_192S_SIG_BYTES: usize = 16_224;

/// `X-Wing` combined shared secret length in bytes.
pub const PQC_XWING_SS_BYTES: usize = 32;

#[cfg(not(srx_pqc_sys_linked))]
const PQC_ARCHIVE_MISSING_MSG: &str = "srx-pqc-sys G17.5 archive absent; build libsrx_pqc_sys.a via `cargo xtask pqc verify-archive` and set SRX_PQC_SYS_LIB_DIR";

fn is_all_zero(bytes: &[u8]) -> bool {
    let mut acc = 0u8;
    for &b in bytes {
        acc |= b;
    }
    core::hint::black_box(acc) == 0
}

/// Returns `true` only when the excluded `srx-pqc-sys` static archive is linked at build time.
pub const fn is_pqc_archive_linked() -> bool {
    cfg!(srx_pqc_sys_linked)
}

#[cfg(srx_pqc_sys_linked)]
#[allow(unsafe_code)]
// SAFETY: These C-ABI symbols are exported by the excluded srx-pqc-sys static archive with matching signatures when srx_pqc_sys_linked is enabled.
unsafe extern "C" {
    fn srx_pqc_abi_version() -> u32;
    fn srx_pqc_compsig_keypair(seed64: *const u8, vk_out: *mut u8, sk_out: *mut u8) -> u8;
    fn srx_pqc_compsig_sign(
        sk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        rand64: *const u8,
        sig_out: *mut u8,
    ) -> u8;
    fn srx_pqc_compsig_verify(
        vk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        sig: *const u8,
    ) -> u8;
    fn srx_pqc_mldsa65_keypair(seed32: *const u8, vk_out: *mut u8, sk_out: *mut u8) -> u8;
    fn srx_pqc_mldsa65_sign(
        sk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        rand32: *const u8,
        sig_out: *mut u8,
    ) -> u8;
    fn srx_pqc_mldsa65_verify(
        vk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        sig: *const u8,
    ) -> u8;
    fn srx_pqc_slhdsa_shake_192s_verify(
        vk: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        sig: *const u8,
    ) -> u8;
    fn srx_pqc_mlkem768_keypair(seed64: *const u8, ek_out: *mut u8, dk_out: *mut u8) -> u8;
    fn srx_pqc_mlkem768_encapsulate(
        ek: *const u8,
        seed32: *const u8,
        ct_out: *mut u8,
        ss_out: *mut u8,
    ) -> u8;
    fn srx_pqc_mlkem768_decapsulate(dk: *const u8, ct: *const u8, ss_out: *mut u8) -> u8;
    fn srx_pqc_xwing_combine(
        ss_m: *const u8,
        ss_x: *const u8,
        ct_x: *const u8,
        pk_x: *const u8,
        out: *mut u8,
    ) -> u8;
}

/// Returns the frozen C-ABI version exported by the linked `srx-pqc-sys` archive.
pub fn pqc_abi_version() -> Result<u32, SandboxSysError> {
    #[cfg(srx_pqc_sys_linked)]
    {
        #[allow(unsafe_code)]
        // SAFETY: `srx_pqc_abi_version` takes no pointers and returns a constant `u32`.
        Ok(unsafe { srx_pqc_abi_version() })
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Generates a deterministic FIPS 204 `ML-DSA-65` keypair via `srx-pqc-sys`.
pub fn mldsa65_keypair(
    seed32: &[u8; PQC_MLDSA65_KEYGEN_SEED_BYTES],
) -> Result<(Vec<u8>, Vec<u8>), SandboxSysError> {
    if is_all_zero(seed32) {
        return Err(SandboxSysError::Unsupported(
            "ML-DSA-65 keygen seed must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut vk = vec![0u8; PQC_MLDSA65_VK_BYTES];
        let mut sk = vec![0u8; PQC_MLDSA65_SK_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `seed32`, `vk`, and `sk` are valid non-overlapping buffers matching ABI lengths.
        let rc =
            unsafe { srx_pqc_mldsa65_keypair(seed32.as_ptr(), vk.as_mut_ptr(), sk.as_mut_ptr()) };
        if rc == 1 {
            Ok((vk, sk))
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_mldsa65_keypair failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = seed32;
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Signs `msg` under domain context `ctx` with standalone FIPS 204 `ML-DSA-65`.
pub fn mldsa65_sign(
    sk: &[u8],
    msg: &[u8],
    ctx: &[u8],
    rand32: &[u8; PQC_MLDSA65_SIGN_RAND_BYTES],
) -> Result<Vec<u8>, SandboxSysError> {
    if sk.len() != PQC_MLDSA65_SK_BYTES {
        return Err(SandboxSysError::Unsupported(
            "ML-DSA-65 secret key length mismatch".to_owned(),
        ));
    }
    if is_all_zero(sk) {
        return Err(SandboxSysError::Unsupported(
            "ML-DSA-65 secret key must not be all zeros".to_owned(),
        ));
    }
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut sig = vec![0u8; PQC_MLDSA65_SIG_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `sk`, `rand32`, and `sig` match exact ABI lengths; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_mldsa65_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                rand32.as_ptr(),
                sig.as_mut_ptr(),
            )
        };
        if rc == 1 {
            Ok(sig)
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_mldsa65_sign failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (sk, msg, ctx, rand32);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Verifies a standalone FIPS 204 `ML-DSA-65` signature (`Ok(true)` valid, `Ok(false)` rejected).
pub fn mldsa65_verify(
    vk: &[u8],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8],
) -> Result<bool, SandboxSysError> {
    if vk.len() != PQC_MLDSA65_VK_BYTES || sig.len() != PQC_MLDSA65_SIG_BYTES {
        return Err(SandboxSysError::Unsupported(
            "ML-DSA-65 vk or sig length mismatch".to_owned(),
        ));
    }
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        #[allow(unsafe_code)]
        // SAFETY: `vk` and `sig` match exact ABI lengths; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_mldsa65_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            )
        };
        Ok(rc == 1)
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (vk, msg, ctx, sig);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Verifies a FIPS 205 `SLH-DSA-SHAKE-192s` signature (verify-only per `G17.4`).
pub fn slhdsa_shake_192s_verify(
    vk: &[u8],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8],
) -> Result<bool, SandboxSysError> {
    if vk.len() != PQC_SLHDSA_SHAKE_192S_PK_BYTES || sig.len() != PQC_SLHDSA_SHAKE_192S_SIG_BYTES {
        return Err(SandboxSysError::Unsupported(
            "SLH-DSA-SHAKE-192s vk or sig length mismatch".to_owned(),
        ));
    }
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        #[allow(unsafe_code)]
        // SAFETY: `vk` and `sig` match exact ABI lengths; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_slhdsa_shake_192s_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            )
        };
        Ok(rc == 1)
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (vk, msg, ctx, sig);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Generates a deterministic composite `id-MLDSA65-Ed25519-SHA512` keypair.
pub fn compsig_keypair(
    seed64: &[u8; PQC_COMPSIG_KEYGEN_SEED_BYTES],
) -> Result<([u8; PQC_COMPSIG_VK_BYTES], [u8; PQC_COMPSIG_SK_BYTES]), SandboxSysError> {
    if is_all_zero(&seed64[..32]) || is_all_zero(&seed64[32..]) {
        return Err(SandboxSysError::Unsupported(
            "compsig keygen seed halves must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut vk = [0u8; PQC_COMPSIG_VK_BYTES];
        let mut sk = [0u8; PQC_COMPSIG_SK_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `seed64`, `vk`, and `sk` are valid non-overlapping buffers matching ABI lengths.
        let rc =
            unsafe { srx_pqc_compsig_keypair(seed64.as_ptr(), vk.as_mut_ptr(), sk.as_mut_ptr()) };
        if rc == 1 {
            Ok((vk, sk))
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_compsig_keypair failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = seed64;
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Signs `msg` under domain context `ctx` with composite `id-MLDSA65-Ed25519-SHA512`.
pub fn compsig_sign(
    sk: &[u8; PQC_COMPSIG_SK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    rand64: &[u8; PQC_COMPSIG_SIGN_RAND_BYTES],
) -> Result<[u8; PQC_COMPSIG_SIG_BYTES], SandboxSysError> {
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    if is_all_zero(sk) || is_all_zero(&rand64[..32]) || is_all_zero(&rand64[32..]) {
        return Err(SandboxSysError::Unsupported(
            "compsig signing key and randomness halves must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut sig = [0u8; PQC_COMPSIG_SIG_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `sk`, `rand64`, and `sig` match exact ABI sizes; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_compsig_sign(
                sk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                rand64.as_ptr(),
                sig.as_mut_ptr(),
            )
        };
        if rc == 1 {
            Ok(sig)
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_compsig_sign failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (sk, msg, rand64);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Verifies a composite `id-MLDSA65-Ed25519-SHA512` signature (`Ok(true)` valid, `Ok(false)` rejected).
pub fn compsig_verify(
    vk: &[u8; PQC_COMPSIG_VK_BYTES],
    msg: &[u8],
    ctx: &[u8],
    sig: &[u8; PQC_COMPSIG_SIG_BYTES],
) -> Result<bool, SandboxSysError> {
    if ctx.len() > PQC_MAX_CTX_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "PQC context length {} exceeds {PQC_MAX_CTX_BYTES}",
            ctx.len()
        )));
    }
    if is_all_zero(vk) || is_all_zero(sig) {
        return Err(SandboxSysError::Unsupported(
            "compsig verifying key and signature must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        #[allow(unsafe_code)]
        // SAFETY: `vk` and `sig` match exact ABI sizes; `msg`/`ctx` slices are valid for their lengths.
        let rc = unsafe {
            srx_pqc_compsig_verify(
                vk.as_ptr(),
                msg.as_ptr(),
                msg.len(),
                ctx.as_ptr(),
                ctx.len(),
                sig.as_ptr(),
            )
        };
        Ok(rc == 1)
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (vk, msg, sig);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Generates a deterministic FIPS 203 `ML-KEM-768` keypair via `srx-pqc-sys`.
pub fn mlkem768_keypair(
    seed64: &[u8; PQC_MLKEM768_KEYGEN_SEED_BYTES],
) -> Result<(Vec<u8>, Vec<u8>), SandboxSysError> {
    if is_all_zero(&seed64[..32]) || is_all_zero(&seed64[32..]) {
        return Err(SandboxSysError::Unsupported(
            "ML-KEM-768 keygen seed halves must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut ek = vec![0u8; PQC_MLKEM768_EK_BYTES];
        let mut dk = vec![0u8; PQC_MLKEM768_DK_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `seed64`, `ek`, and `dk` are valid non-overlapping buffers matching ABI lengths.
        let rc =
            unsafe { srx_pqc_mlkem768_keypair(seed64.as_ptr(), ek.as_mut_ptr(), dk.as_mut_ptr()) };
        if rc == 1 {
            Ok((ek, dk))
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_mlkem768_keypair failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = seed64;
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Encapsulates a shared secret to an `ML-KEM-768` public key via `srx-pqc-sys`.
pub fn mlkem768_encapsulate(
    ek: &[u8],
    seed32: &[u8; PQC_MLKEM768_ENCAP_SEED_BYTES],
) -> Result<(Vec<u8>, [u8; PQC_MLKEM768_SS_BYTES]), SandboxSysError> {
    if ek.len() != PQC_MLKEM768_EK_BYTES {
        return Err(SandboxSysError::Unsupported(format!(
            "ML-KEM-768 ek length {} != {PQC_MLKEM768_EK_BYTES}",
            ek.len()
        )));
    }
    if is_all_zero(ek) || is_all_zero(seed32) {
        return Err(SandboxSysError::Unsupported(
            "ML-KEM-768 encapsulation key and seed must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut ct = vec![0u8; PQC_MLKEM768_CT_BYTES];
        let mut ss = [0u8; PQC_MLKEM768_SS_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `ek`, `seed32`, `ct`, and `ss` match exact ABI lengths.
        let rc = unsafe {
            srx_pqc_mlkem768_encapsulate(
                ek.as_ptr(),
                seed32.as_ptr(),
                ct.as_mut_ptr(),
                ss.as_mut_ptr(),
            )
        };
        if rc == 1 {
            Ok((ct, ss))
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_mlkem768_encapsulate rejected key".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (ek, seed32);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Decapsulates an `ML-KEM-768` ciphertext with implicit rejection via `srx-pqc-sys`.
pub fn mlkem768_decapsulate(
    dk: &[u8],
    ct: &[u8],
) -> Result<[u8; PQC_MLKEM768_SS_BYTES], SandboxSysError> {
    if dk.len() != PQC_MLKEM768_DK_BYTES || ct.len() != PQC_MLKEM768_CT_BYTES {
        return Err(SandboxSysError::Unsupported(
            "ML-KEM-768 dk or ct length mismatch".to_owned(),
        ));
    }
    if is_all_zero(dk) || is_all_zero(ct) {
        return Err(SandboxSysError::Unsupported(
            "ML-KEM-768 decapsulation key and ciphertext must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut ss = [0u8; PQC_MLKEM768_SS_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: `dk`, `ct`, and `ss` match exact ABI lengths.
        let rc = unsafe { srx_pqc_mlkem768_decapsulate(dk.as_ptr(), ct.as_ptr(), ss.as_mut_ptr()) };
        if rc == 1 {
            Ok(ss)
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_mlkem768_decapsulate failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (dk, ct);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

/// Combines `ML-KEM-768` and `X25519` shared secrets via `X-Wing` (`SHA3-256`).
pub fn xwing_combine(
    ss_m: &[u8; PQC_MLKEM768_SS_BYTES],
    ss_x: &[u8; 32],
    ct_x: &[u8; 32],
    pk_x: &[u8; 32],
) -> Result<[u8; PQC_XWING_SS_BYTES], SandboxSysError> {
    if is_all_zero(ss_m) || is_all_zero(ss_x) || is_all_zero(ct_x) || is_all_zero(pk_x) {
        return Err(SandboxSysError::Unsupported(
            "X-Wing shared secrets, ciphertext, and public key must not be all zeros".to_owned(),
        ));
    }
    #[cfg(srx_pqc_sys_linked)]
    {
        let mut out = [0u8; PQC_XWING_SS_BYTES];
        #[allow(unsafe_code)]
        // SAFETY: all 5 arrays are 32 bytes matching `srx_pqc_xwing_combine` contract.
        let rc = unsafe {
            srx_pqc_xwing_combine(
                ss_m.as_ptr(),
                ss_x.as_ptr(),
                ct_x.as_ptr(),
                pk_x.as_ptr(),
                out.as_mut_ptr(),
            )
        };
        if rc == 1 {
            Ok(out)
        } else {
            Err(SandboxSysError::Unsupported(
                "srx_pqc_xwing_combine failed".to_owned(),
            ))
        }
    }
    #[cfg(not(srx_pqc_sys_linked))]
    {
        let _ = (ss_m, ss_x, ct_x, pk_x);
        Err(SandboxSysError::Unsupported(
            PQC_ARCHIVE_MISSING_MSG.to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_constants_match_header() {
        assert_eq!(PQC_ABI_VERSION, 1);
        assert_eq!(PQC_COMPSIG_KEYGEN_SEED_BYTES, 64);
        assert_eq!(PQC_COMPSIG_SIGN_RAND_BYTES, 64);
        assert_eq!(PQC_COMPSIG_VK_BYTES, 1_984);
        assert_eq!(PQC_COMPSIG_SK_BYTES, 4_064);
        assert_eq!(PQC_COMPSIG_SIG_BYTES, 3_405);
        assert_eq!(PQC_MLDSA65_KEYGEN_SEED_BYTES, 32);
        assert_eq!(PQC_MLDSA65_SIGN_RAND_BYTES, 32);
        assert_eq!(PQC_MLDSA65_VK_BYTES, 1_952);
        assert_eq!(PQC_MLDSA65_SK_BYTES, 4_032);
        assert_eq!(PQC_MLDSA65_SIG_BYTES, 3_309);
        assert_eq!(PQC_SLHDSA_SHAKE_192S_PK_BYTES, 48);
        assert_eq!(PQC_SLHDSA_SHAKE_192S_SIG_BYTES, 16_224);
        assert_eq!(PQC_BUNDLE_DOMAIN, b"SRX-BUNDLE-MANIFEST-V1\0");
    }

    #[test]
    fn mldsa65_and_slhdsa_helpers_reject_bad_lengths_and_fail_closed_without_archive() {
        let seed32 = [0x11u8; PQC_MLDSA65_KEYGEN_SEED_BYTES];
        let rand32 = [0x22u8; PQC_MLDSA65_SIGN_RAND_BYTES];
        let sk_nonzero = [0x33u8; PQC_MLDSA65_SK_BYTES];
        let vk_mldsa = [0x44u8; PQC_MLDSA65_VK_BYTES];
        let sig_mldsa = [0x55u8; PQC_MLDSA65_SIG_BYTES];
        let vk_slh = [0x66u8; PQC_SLHDSA_SHAKE_192S_PK_BYTES];
        let sig_slh = [0x77u8; PQC_SLHDSA_SHAKE_192S_SIG_BYTES];
        let long_ctx = [0x41u8; PQC_MAX_CTX_BYTES + 1];

        assert!(mldsa65_keypair(&[0u8; PQC_MLDSA65_KEYGEN_SEED_BYTES]).is_err());
        assert!(mldsa65_sign(&[0x33u8; 8], b"m", b"", &rand32).is_err());
        assert!(mldsa65_sign(&[0u8; PQC_MLDSA65_SK_BYTES], b"m", b"", &rand32).is_err());
        assert!(mldsa65_sign(&sk_nonzero, b"m", &long_ctx, &rand32).is_err());
        assert!(mldsa65_verify(&[0u8; 8], b"m", b"", &sig_mldsa).is_err());
        assert!(mldsa65_verify(&vk_mldsa, b"m", b"", &[0u8; 8]).is_err());
        assert!(mldsa65_verify(&vk_mldsa, b"m", &long_ctx, &sig_mldsa).is_err());
        assert!(slhdsa_shake_192s_verify(&[0u8; 8], b"m", b"", &sig_slh).is_err());
        assert!(slhdsa_shake_192s_verify(&vk_slh, b"m", b"", &[0u8; 8]).is_err());
        assert!(slhdsa_shake_192s_verify(&vk_slh, b"m", &long_ctx, &sig_slh).is_err());

        if !is_pqc_archive_linked() {
            assert!(matches!(
                pqc_abi_version(),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                mldsa65_keypair(&seed32),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                mldsa65_sign(&sk_nonzero, b"m", b"ctx", &rand32),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                mldsa65_verify(&vk_mldsa, b"m", b"ctx", &sig_mldsa),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                slhdsa_shake_192s_verify(&vk_slh, b"m", b"ctx", &sig_slh),
                Err(SandboxSysError::Unsupported(_))
            ));
        }
    }

    #[cfg(srx_pqc_sys_linked)]
    fn hex_nibble(b: u8) -> Result<u8, SandboxSysError> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(10 + b - b'a'),
            b'A'..=b'F' => Ok(10 + b - b'A'),
            _ => Err(SandboxSysError::Unsupported(format!(
                "invalid hex byte 0x{b:02x}"
            ))),
        }
    }

    #[cfg(srx_pqc_sys_linked)]
    fn decode_hex_bytes(hex: &str) -> Result<Vec<u8>, SandboxSysError> {
        let bytes = hex.as_bytes();
        if !bytes.len().is_multiple_of(2) {
            return Err(SandboxSysError::Unsupported(
                "hex string length must be even".to_owned(),
            ));
        }
        let mut out = Vec::with_capacity(bytes.len() / 2);
        let mut i = 0;
        while i < bytes.len() {
            let hi = hex_nibble(bytes[i])?;
            let lo = hex_nibble(bytes[i + 1])?;
            out.push((hi << 4) | lo);
            i += 2;
        }
        Ok(out)
    }

    #[cfg(srx_pqc_sys_linked)]
    fn load_slhdsa_oracle_vector() -> Result<(Vec<u8>, Vec<u8>), SandboxSysError> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../srx-pqc-sys/tests/vectors/slhdsa_192s_vec.rs");
        let src = std::fs::read_to_string(&path).map_err(|e| {
            SandboxSysError::Unsupported(format!("failed reading '{}': {e}", path.display()))
        })?;
        let mut pk_hex = String::new();
        let mut sig_hex = String::new();
        let mut in_sig = false;
        for line in src.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("pub const SLHDSA_PK_HEX: &str = \"")
                && let Some(val) = rest.strip_suffix("\";")
            {
                pk_hex.push_str(val);
            } else if trimmed.starts_with("pub const SLHDSA_SIG_CTX_HEX:") {
                in_sig = true;
            } else if in_sig {
                if trimmed == ");" {
                    in_sig = false;
                } else if let Some(rest) = trimmed.strip_prefix('"')
                    && let Some(val) = rest.strip_suffix("\",")
                {
                    sig_hex.push_str(val);
                }
            }
        }
        let pk = decode_hex_bytes(&pk_hex)?;
        let sig = decode_hex_bytes(&sig_hex)?;
        if pk.len() != PQC_SLHDSA_SHAKE_192S_PK_BYTES
            || sig.len() != PQC_SLHDSA_SHAKE_192S_SIG_BYTES
        {
            return Err(SandboxSysError::Unsupported(format!(
                "unexpected SLH-DSA oracle lengths: pk={} sig={}",
                pk.len(),
                sig.len()
            )));
        }
        Ok((pk, sig))
    }

    #[test]
    #[cfg(srx_pqc_sys_linked)]
    fn live_archive_mldsa65_and_slhdsa_verify_roundtrip() -> Result<(), SandboxSysError> {
        assert_eq!(pqc_abi_version()?, PQC_ABI_VERSION);

        let seed32 = [0x31u8; PQC_MLDSA65_KEYGEN_SEED_BYTES];
        let rand32 = [0x67u8; PQC_MLDSA65_SIGN_RAND_BYTES];
        let msg = b"sharbh-mldsa65-seam-check";
        let (vk, sk) = mldsa65_keypair(&seed32)?;

        for ctx in [b"srx.release".as_slice(), b"".as_slice()] {
            let sig = mldsa65_sign(&sk, msg, ctx, &rand32)?;
            assert_eq!(sig.len(), PQC_MLDSA65_SIG_BYTES);
            assert!(mldsa65_verify(&vk, msg, ctx, &sig)?);

            let mut bad_msg = msg.to_vec();
            bad_msg[0] ^= 0x01;
            assert!(!mldsa65_verify(&vk, &bad_msg, ctx, &sig)?);

            let bad_ctx: &[u8] = if ctx.is_empty() { b"x" } else { b"srx.releasE" };
            assert!(!mldsa65_verify(&vk, msg, bad_ctx, &sig)?);

            let mut bad_vk = vk.clone();
            bad_vk[0] ^= 0x01;
            assert!(!mldsa65_verify(&bad_vk, msg, ctx, &sig)?);

            let mut bad_sig = sig;
            bad_sig[0] ^= 0x01;
            assert!(!mldsa65_verify(&vk, msg, ctx, &bad_sig)?);
        }

        let (slh_pk, slh_sig) = load_slhdsa_oracle_vector()?;
        let oracle_msg = b"shulni-fips205-release-manifest";
        let oracle_ctx = b"srx.firmware";
        assert!(slhdsa_shake_192s_verify(
            &slh_pk, oracle_msg, oracle_ctx, &slh_sig
        )?);
        assert!(!slhdsa_shake_192s_verify(
            &slh_pk,
            b"shulni-fips205-release-manifesT",
            oracle_ctx,
            &slh_sig
        )?);
        assert!(!slhdsa_shake_192s_verify(
            &slh_pk,
            oracle_msg,
            b"srx.firmwarE",
            &slh_sig
        )?);

        let mut bad_slh_pk = slh_pk.clone();
        bad_slh_pk[0] ^= 0x01;
        assert!(!slhdsa_shake_192s_verify(
            &bad_slh_pk,
            oracle_msg,
            oracle_ctx,
            &slh_sig
        )?);

        let mut bad_slh_sig = slh_sig;
        bad_slh_sig[0] ^= 0x01;
        assert!(!slhdsa_shake_192s_verify(
            &slh_pk,
            oracle_msg,
            oracle_ctx,
            &bad_slh_sig
        )?);
        Ok(())
    }

    #[test]
    fn rejects_oversized_context_and_fails_closed_without_archive() {
        let sk = [0u8; PQC_COMPSIG_SK_BYTES];
        let vk = [0u8; PQC_COMPSIG_VK_BYTES];
        let sig = [0u8; PQC_COMPSIG_SIG_BYTES];
        let rand = [0u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        let seed = [0u8; PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let long_ctx = [0x41u8; PQC_MAX_CTX_BYTES + 1];

        assert!(compsig_sign(&sk, b"m", &long_ctx, &rand).is_err());
        assert!(compsig_verify(&vk, b"m", &long_ctx, &sig).is_err());

        if !is_pqc_archive_linked() {
            assert!(matches!(
                compsig_keypair(&seed),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                compsig_sign(&sk, b"m", PQC_BUNDLE_DOMAIN, &rand),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                compsig_verify(&vk, b"m", PQC_BUNDLE_DOMAIN, &sig),
                Err(SandboxSysError::Unsupported(_))
            ));
        }
    }

    #[test]
    #[cfg(srx_pqc_sys_linked)]
    fn live_archive_compsig_roundtrip_and_tamper_rejection() -> Result<(), SandboxSysError> {
        assert!(is_pqc_archive_linked());
        let seed = [0x42u8; PQC_COMPSIG_KEYGEN_SEED_BYTES];
        let rand = [0x77u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        let msg = b"format_version = 1\nbundle_id = \"live-g17-5\"\n";

        let (vk, sk) = compsig_keypair(&seed)?;
        let sig = compsig_sign(&sk, msg, PQC_BUNDLE_DOMAIN, &rand)?;
        assert_eq!(sig.len(), PQC_COMPSIG_SIG_BYTES);
        assert!(sig.iter().any(|&b| b != 0));
        assert!(compsig_verify(&vk, msg, PQC_BUNDLE_DOMAIN, &sig)?);

        let mut bad_msg = msg.to_vec();
        bad_msg[0] ^= 0x01;
        assert!(!compsig_verify(&vk, &bad_msg, PQC_BUNDLE_DOMAIN, &sig)?);

        let mut bad_ctx = PQC_BUNDLE_DOMAIN.to_vec();
        bad_ctx[0] ^= 0x01;
        assert!(!compsig_verify(&vk, msg, &bad_ctx, &sig)?);

        let mut bad_sig = sig;
        bad_sig[17] ^= 0x01;
        assert!(!compsig_verify(&vk, msg, PQC_BUNDLE_DOMAIN, &bad_sig)?);
        Ok(())
    }

    #[test]
    fn xwing_helpers_reject_bad_lengths_and_fail_closed_without_archive() {
        let seed64 = [0x11u8; PQC_MLKEM768_KEYGEN_SEED_BYTES];
        let seed32 = [0x22u8; PQC_MLKEM768_ENCAP_SEED_BYTES];
        let ss = [0x33u8; PQC_MLKEM768_SS_BYTES];
        assert!(mlkem768_encapsulate(&[0u8; 8], &seed32).is_err());
        assert!(mlkem768_decapsulate(&[0u8; 8], &[0u8; PQC_MLKEM768_CT_BYTES]).is_err());
        assert!(compsig_keypair(&[0u8; PQC_COMPSIG_KEYGEN_SEED_BYTES]).is_err());
        assert!(mlkem768_keypair(&[0u8; PQC_MLKEM768_KEYGEN_SEED_BYTES]).is_err());
        assert!(mlkem768_encapsulate(&[0x11u8; PQC_MLKEM768_EK_BYTES], &[0u8; 32]).is_err());
        assert!(xwing_combine(&[0u8; 32], &ss, &ss, &ss).is_err());
        assert!(xwing_combine(&ss, &[0u8; 32], &ss, &ss).is_err());
        assert!(xwing_combine(&ss, &ss, &[0u8; 32], &ss).is_err());
        assert!(xwing_combine(&ss, &ss, &ss, &[0u8; 32]).is_err());
        let nonzero_sk = [0x42u8; PQC_COMPSIG_SK_BYTES];
        let mut half_zero_rand = [0x11u8; PQC_COMPSIG_SIGN_RAND_BYTES];
        half_zero_rand[32..].fill(0);
        assert!(compsig_sign(&nonzero_sk, b"m", PQC_BUNDLE_DOMAIN, &half_zero_rand).is_err());
        assert!(
            mlkem768_decapsulate(
                &[0x11u8; PQC_MLKEM768_DK_BYTES],
                &[0u8; PQC_MLKEM768_CT_BYTES]
            )
            .is_err()
        );
        if !is_pqc_archive_linked() {
            assert!(matches!(
                mlkem768_keypair(&seed64),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                mlkem768_encapsulate(&[0u8; PQC_MLKEM768_EK_BYTES], &seed32),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                mlkem768_decapsulate(&[0u8; PQC_MLKEM768_DK_BYTES], &[0u8; PQC_MLKEM768_CT_BYTES]),
                Err(SandboxSysError::Unsupported(_))
            ));
            assert!(matches!(
                xwing_combine(&ss, &ss, &ss, &ss),
                Err(SandboxSysError::Unsupported(_))
            ));
        }
    }

    #[test]
    #[cfg(srx_pqc_sys_linked)]
    fn live_archive_mlkem768_and_xwing_combine_roundtrip() -> Result<(), SandboxSysError> {
        let seed64 = [0x55u8; PQC_MLKEM768_KEYGEN_SEED_BYTES];
        let seed32 = [0x66u8; PQC_MLKEM768_ENCAP_SEED_BYTES];
        let (ek, dk) = mlkem768_keypair(&seed64)?;
        let (ct, ss_enc) = mlkem768_encapsulate(&ek, &seed32)?;
        let ss_dec = mlkem768_decapsulate(&dk, &ct)?;
        assert_eq!(ss_enc, ss_dec);

        let mut bad_ct = ct.clone();
        bad_ct[0] ^= 0x80;
        let ss_bad = mlkem768_decapsulate(&dk, &bad_ct)?;
        assert_ne!(ss_enc, ss_bad);

        let ss_x = [0xAAu8; 32];
        let ct_x = [0xBBu8; 32];
        let pk_x = [0xCCu8; 32];
        let combined_ok = xwing_combine(&ss_enc, &ss_x, &ct_x, &pk_x)?;
        let combined_bad = xwing_combine(&ss_bad, &ss_x, &ct_x, &pk_x)?;
        assert_ne!(combined_ok, combined_bad);
        Ok(())
    }
}
