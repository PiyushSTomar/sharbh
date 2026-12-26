//! OS-keychain-style key custody, `HKDF-SHA256` derivation, and `AES-256-GCM` sealing for PTC checkpoints.

use crate::DaemonError;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Filename storing the 32-byte owner-only (`0600`) daemon PTC checkpoint master seal key.
pub const PTC_SEAL_KEY_FILENAME: &str = "ptc-seal.key";
const PTC_HKDF_SALT: &[u8] = b"srx:ptc:ckpt:v1";
const PTC_AAD_DOMAIN: &[u8] = b"srx:ptc:ckpt:aad:v1";

/// Associated authenticated data fields bound to every encrypted PTC checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointAadMeta<'a> {
    pub checkpoint_id: &'a [u8; 16],
    pub session_id: &'a [u8; 16],
    pub exec_id: u64,
    pub resume_seq: u32,
    pub approval_nonce: &'a [u8; 32],
    pub head_oid: &'a str,
    pub touched_digests_json: &'a str,
    pub expires_ns: i64,
}

/// Master seal-key custody seam allowing OS-backed file storage or in-memory test fixtures.
pub trait PtcKeyCustody: Send + Sync {
    /// Loads or creates the 32-byte daemon checkpoint master seal key.
    fn load_or_create_master_key(&self) -> Result<Zeroizing<[u8; 32]>, DaemonError>;
}

/// Hardened owner-only (`0600`) file-backed seal key custody matching `identity.rs` invariants.
pub struct FileSealKeyCustody {
    state_dir: PathBuf,
}

impl FileSealKeyCustody {
    pub fn new(state_dir: PathBuf) -> Self {
        Self { state_dir }
    }
}

impl PtcKeyCustody for FileSealKeyCustody {
    fn load_or_create_master_key(&self) -> Result<Zeroizing<[u8; 32]>, DaemonError> {
        load_or_create_seal_key(&self.state_dir)
    }
}

/// Deterministic in-memory seal key custody for unit and integration tests.
pub struct MemorySealKeyCustody {
    key: Zeroizing<[u8; 32]>,
}

impl MemorySealKeyCustody {
    pub fn new(key: [u8; 32]) -> Self {
        Self {
            key: Zeroizing::new(key),
        }
    }
}

impl PtcKeyCustody for MemorySealKeyCustody {
    fn load_or_create_master_key(&self) -> Result<Zeroizing<[u8; 32]>, DaemonError> {
        Ok(self.key.clone())
    }
}

struct Len32;

impl KeyType for Len32 {
    fn len(&self) -> usize {
        32
    }
}

/// Builds domain-separated length-prefixed AAD for `AES-256-GCM` checkpoint sealing.
pub fn build_checkpoint_aad(meta: &CheckpointAadMeta<'_>) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        PTC_AAD_DOMAIN.len()
            + 16
            + 16
            + 8
            + 4
            + 32
            + 8
            + meta.head_oid.len()
            + 8
            + meta.touched_digests_json.len()
            + 8,
    );
    out.extend_from_slice(PTC_AAD_DOMAIN);
    out.extend_from_slice(meta.checkpoint_id);
    out.extend_from_slice(meta.session_id);
    out.extend_from_slice(&meta.exec_id.to_le_bytes());
    out.extend_from_slice(&meta.resume_seq.to_le_bytes());
    out.extend_from_slice(meta.approval_nonce);
    let head_bytes = meta.head_oid.as_bytes();
    out.extend_from_slice(&(head_bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(head_bytes);
    let touched_bytes = meta.touched_digests_json.as_bytes();
    out.extend_from_slice(&(touched_bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(touched_bytes);
    out.extend_from_slice(&meta.expires_ns.to_le_bytes());
    out
}

/// Derives a per-resume 32-byte `AES-256-GCM` key via `HKDF-SHA256`.
pub fn derive_resume_key(
    master: &[u8; 32],
    session_id: &[u8; 16],
    exec_id: u64,
    resume_seq: u32,
) -> Result<Zeroizing<[u8; 32]>, DaemonError> {
    if master == &[0u8; 32] {
        return Err(DaemonError::BadRequest(
            "PTC checkpoint master key must be non-zero".to_owned(),
        ));
    }
    let salt = Salt::new(HKDF_SHA256, PTC_HKDF_SALT);
    let prk = salt.extract(master);
    let exec_bytes = exec_id.to_le_bytes();
    let seq_bytes = resume_seq.to_le_bytes();
    let info = [
        session_id.as_slice(),
        exec_bytes.as_slice(),
        seq_bytes.as_slice(),
    ];
    let okm = prk
        .expand(&info, Len32)
        .map_err(|_| DaemonError::Io("HKDF expand failed for PTC checkpoint key".to_owned()))?;
    let mut derived = Zeroizing::new([0u8; 32]);
    okm.fill(derived.as_mut())
        .map_err(|_| DaemonError::Io("HKDF fill failed for PTC checkpoint key".to_owned()))?;
    Ok(derived)
}

/// Encrypts `plaintext` with `HKDF-SHA256` + `AES-256-GCM` using a fresh CSPRNG 12-byte nonce.
pub fn seal_checkpoint_payload(
    master: &[u8; 32],
    meta: &CheckpointAadMeta<'_>,
    plaintext: &[u8],
) -> Result<([u8; 12], Vec<u8>), DaemonError> {
    let key_bytes = derive_resume_key(master, meta.session_id, meta.exec_id, meta.resume_seq)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| DaemonError::Io("AES-256-GCM key init failed".to_owned()))?;
    let key = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; 12];
    getrandom::fill(&mut nonce_bytes)
        .map_err(|e| DaemonError::Io(format!("CSPRNG nonce failed: {e}")))?;
    let aad_bytes = build_checkpoint_aad(meta);
    let mut buf = Zeroizing::new(plaintext.to_vec());
    let tag = key
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::from(&aad_bytes),
            &mut buf,
        )
        .map_err(|_| DaemonError::Io("AES-256-GCM seal failed".to_owned()))?;
    let mut out = std::mem::take(&mut *buf);
    out.extend_from_slice(tag.as_ref());
    Ok((nonce_bytes, out))
}

/// Decrypts and authenticates an `AES-256-GCM` PTC checkpoint envelope into zeroizing memory.
pub fn unseal_checkpoint_payload(
    master: &[u8; 32],
    meta: &CheckpointAadMeta<'_>,
    nonce_bytes: [u8; 12],
    ciphertext: &[u8],
) -> Result<Zeroizing<Vec<u8>>, DaemonError> {
    if ciphertext.len() < AES_256_GCM.tag_len() {
        return Err(DaemonError::BadRequest(
            "PTC checkpoint ciphertext shorter than GCM tag".to_owned(),
        ));
    }
    let key_bytes = derive_resume_key(master, meta.session_id, meta.exec_id, meta.resume_seq)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| DaemonError::Io("AES-256-GCM key init failed".to_owned()))?;
    let key = LessSafeKey::new(unbound);
    let aad_bytes = build_checkpoint_aad(meta);
    let mut buf = Zeroizing::new(ciphertext.to_vec());
    let plain = key
        .open_in_place(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::from(&aad_bytes),
            &mut buf,
        )
        .map_err(|_| {
            DaemonError::BadRequest("PTC checkpoint AEAD authentication failed".to_owned())
        })?;
    let plain_len = plain.len();
    buf.truncate(plain_len);
    Ok(buf)
}

fn reject_dir_symlink(dir: &Path) -> Result<(), DaemonError> {
    if let Ok(meta) = std::fs::symlink_metadata(dir)
        && meta.file_type().is_symlink()
    {
        return Err(DaemonError::BadRequest(
            "state_dir must not be a symlink".to_owned(),
        ));
    }
    Ok(())
}

fn load_existing_seal_key(key_path: &Path) -> Result<Zeroizing<[u8; 32]>, DaemonError> {
    let pre = std::fs::symlink_metadata(key_path)
        .map_err(|e| DaemonError::Io(format!("stat ptc seal key: {e}")))?;
    if pre.file_type().is_symlink() || !pre.is_file() {
        return Err(DaemonError::Io(
            "ptc seal key path is not a regular non-symlink file".to_owned(),
        ));
    }
    let file = srx_sys::open_regular_read_nofollow(key_path)
        .map_err(|e| DaemonError::Io(format!("open ptc seal key: {e}")))?;
    let post = file
        .metadata()
        .map_err(|e| DaemonError::Io(format!("fstat ptc seal key: {e}")))?;
    if !post.is_file() || post.len() != 32 {
        return Err(DaemonError::Store(
            "corrupt ptc seal key metadata".to_owned(),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if pre.dev() != post.dev() || pre.ino() != post.ino() {
            return Err(DaemonError::Io(
                "ptc seal key changed during open".to_owned(),
            ));
        }
        if post.nlink() != 1 {
            return Err(DaemonError::Io(
                "ptc seal key must not have multiple hard links".to_owned(),
            ));
        }
        if (post.mode() & 0o077) != 0 {
            return Err(DaemonError::Io(
                "ptc seal key permissions must be owner-only (0600)".to_owned(),
            ));
        }
    }
    let mut raw = Zeroizing::new(Vec::with_capacity(32));
    file.take(33)
        .read_to_end(&mut raw)
        .map_err(|e| DaemonError::Io(format!("read ptc seal key: {e}")))?;
    if raw.len() != 32 {
        return Err(DaemonError::Store("corrupt ptc seal key length".to_owned()));
    }
    let mut arr = Zeroizing::new([0u8; 32]);
    arr.copy_from_slice(&raw);
    if *arr == [0u8; 32] {
        return Err(DaemonError::Store(
            "corrupt all-zero ptc seal key".to_owned(),
        ));
    }
    Ok(arr)
}

fn load_or_create_seal_key(state_dir: &Path) -> Result<Zeroizing<[u8; 32]>, DaemonError> {
    reject_dir_symlink(state_dir)?;
    std::fs::create_dir_all(state_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    let key_path = state_dir.join(PTC_SEAL_KEY_FILENAME);
    match std::fs::symlink_metadata(&key_path) {
        Ok(_) => load_existing_seal_key(&key_path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut seed = Zeroizing::new([0u8; 32]);
            getrandom::fill(seed.as_mut())
                .map_err(|err| DaemonError::Io(format!("CSPRNG failed: {err}")))?;
            if *seed == [0u8; 32] {
                return Err(DaemonError::Io("CSPRNG produced all-zero key".to_owned()));
            }
            if write_private_key_exclusive(&key_path, &seed)? {
                Ok(seed)
            } else {
                load_existing_seal_key(&key_path)
            }
        }
        Err(e) => Err(DaemonError::Io(format!("stat ptc seal key: {e}"))),
    }
}

/// Returns `Ok(true)` if this caller installed `seed`, `Ok(false)` if another caller won the race.
fn write_private_key_exclusive(path: &Path, seed: &[u8; 32]) -> Result<bool, DaemonError> {
    #[cfg(unix)]
    {
        let parent = path
            .parent()
            .ok_or_else(|| DaemonError::Io("ptc seal key missing parent".to_owned()))?;
        let tmp = parent.join(format!(".ptc-seal-{}.tmp", uuid::Uuid::now_v7()));
        let mut file = srx_sys::open_new_private_file(&tmp, "ptc seal key tmp")
            .map_err(|e| DaemonError::Io(format!("create ptc seal key tmp: {e}")))?;
        file.write_all(seed)
            .and_then(|()| file.sync_all())
            .map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                DaemonError::Io(format!("write ptc seal key tmp: {e}"))
            })?;
        drop(file);
        match std::fs::hard_link(&tmp, path) {
            Ok(()) => {
                let _ = std::fs::remove_file(&tmp);
                Ok(true)
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let _ = std::fs::remove_file(&tmp);
                Ok(false)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                Err(DaemonError::Io(format!("link ptc seal key: {e}")))
            }
        }
    }
    #[cfg(not(unix))]
    {
        match srx_sys::open_new_private_file(path, "ptc seal key") {
            Ok(mut file) => {
                file.write_all(seed)
                    .and_then(|()| file.sync_all())
                    .map_err(|e| {
                        let _ = std::fs::remove_file(path);
                        DaemonError::Io(format!("write ptc seal key: {e}"))
                    })?;
                Ok(true)
            }
            Err(e)
                if e.to_string().contains("AlreadyExists") || e.to_string().contains("exists") =>
            {
                Ok(false)
            }
            Err(e) => Err(DaemonError::Io(format!("create ptc seal key: {e}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_meta() -> CheckpointAadMeta<'static> {
        CheckpointAadMeta {
            checkpoint_id: &[0x11; 16],
            session_id: &[0x22; 16],
            exec_id: 77,
            resume_seq: 1,
            approval_nonce: &[0x33; 32],
            head_oid: "0123456789abcdef0123456789abcdef01234567",
            touched_digests_json: r#"{"src/lib.rs":"ab"}"#,
            expires_ns: 99_999,
        }
    }

    #[test]
    fn seal_unseal_roundtrip_and_aad_tamper_rejection() -> Result<(), DaemonError> {
        let master = [0x42u8; 32];
        let meta = sample_meta();
        let plaintext = b"serialized-ptc-vm-checkpoint";
        let (nonce, ct) = seal_checkpoint_payload(&master, &meta, plaintext)?;
        assert_ne!(ct.as_slice(), plaintext.as_slice());

        let opened = unseal_checkpoint_payload(&master, &meta, nonce, &ct)?;
        assert_eq!(opened.as_slice(), plaintext.as_slice());

        // Wrong master key fails.
        assert!(unseal_checkpoint_payload(&[0x43u8; 32], &meta, nonce, &ct).is_err());

        // Wrong resume_seq fails (HKDF + AAD mismatch).
        let mut wrong_seq = meta.clone();
        wrong_seq.resume_seq = 2;
        assert!(unseal_checkpoint_payload(&master, &wrong_seq, nonce, &ct).is_err());

        // Wrong head_oid fails (AAD mismatch).
        let mut wrong_head = meta.clone();
        wrong_head.head_oid = "ffffffffffffffffffffffffffffffffffffffff";
        assert!(unseal_checkpoint_payload(&master, &wrong_head, nonce, &ct).is_err());

        // Wrong touched_digests_json fails (AAD mismatch).
        let mut wrong_touched = meta.clone();
        wrong_touched.touched_digests_json = r#"{"src/lib.rs":"cd"}"#;
        assert!(unseal_checkpoint_payload(&master, &wrong_touched, nonce, &ct).is_err());

        // Flipped ciphertext byte fails GCM verification.
        let mut bad_ct = ct;
        bad_ct[0] ^= 0x01;
        assert!(unseal_checkpoint_payload(&master, &meta, nonce, &bad_ct).is_err());

        Ok(())
    }

    #[test]
    fn file_seal_key_custody_persists_with_0600_mode() -> Result<(), DaemonError> {
        let dir = std::env::temp_dir().join(format!("srx-ptc-key-{}", uuid::Uuid::now_v7()));
        let custody = FileSealKeyCustody::new(dir.clone());
        let k1 = custody.load_or_create_master_key()?;
        let k2 = custody.load_or_create_master_key()?;
        assert_eq!(k1.as_ref(), k2.as_ref());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::symlink_metadata(dir.join(PTC_SEAL_KEY_FILENAME))
                .map_err(|e| DaemonError::Io(e.to_string()))?
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn rejects_zero_master_short_ciphertext_and_concurrent_create_matches()
    -> Result<(), DaemonError> {
        let meta = sample_meta();
        assert!(
            derive_resume_key(&[0u8; 32], meta.session_id, meta.exec_id, meta.resume_seq).is_err()
        );
        assert!(seal_checkpoint_payload(&[0u8; 32], &meta, b"abc").is_err());
        assert!(unseal_checkpoint_payload(&[0u8; 32], &meta, [1u8; 12], &[0u8; 32]).is_err());
        assert!(unseal_checkpoint_payload(&[0x42u8; 32], &meta, [1u8; 12], &[0u8; 8]).is_err());

        // All-zero persisted key file is rejected.
        let zero_dir = std::env::temp_dir().join(format!("srx-ptc-zero-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&zero_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
        let zero_path = zero_dir.join(PTC_SEAL_KEY_FILENAME);
        std::fs::write(&zero_path, [0u8; 32]).map_err(|e| DaemonError::Io(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&zero_path, std::fs::Permissions::from_mode(0o600));
        }
        assert!(
            FileSealKeyCustody::new(zero_dir.clone())
                .load_or_create_master_key()
                .is_err()
        );
        let _ = std::fs::remove_dir_all(&zero_dir);

        // Concurrent creation across threads yields the exact same key without clobbering.
        let race_dir = std::env::temp_dir().join(format!("srx-ptc-race-{}", uuid::Uuid::now_v7()));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
        let mut handles = Vec::new();
        for _ in 0..8 {
            let d = race_dir.clone();
            let b = std::sync::Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                b.wait();
                FileSealKeyCustody::new(d)
                    .load_or_create_master_key()
                    .map(|k| *k)
            }));
        }
        let mut keys = Vec::new();
        for h in handles {
            let res = h
                .join()
                .map_err(|_| DaemonError::Io("thread panicked".to_owned()))??;
            keys.push(res);
        }
        let first = keys[0];
        assert_ne!(first, [0u8; 32]);
        for k in &keys {
            assert_eq!(*k, first);
        }
        let _ = std::fs::remove_dir_all(&race_dir);
        Ok(())
    }

    #[test]
    fn rejects_tampering_on_every_aad_field() -> Result<(), DaemonError> {
        let master = [0x42u8; 32];
        let meta = sample_meta();
        let (nonce, ct) = seal_checkpoint_payload(&master, &meta, b"checkpoint-state")?;

        let mut bad_ckpt = meta.clone();
        bad_ckpt.checkpoint_id = &[0x99; 16];
        assert!(unseal_checkpoint_payload(&master, &bad_ckpt, nonce, &ct).is_err());

        let mut bad_sess = meta.clone();
        bad_sess.session_id = &[0x88; 16];
        assert!(unseal_checkpoint_payload(&master, &bad_sess, nonce, &ct).is_err());

        let mut bad_exec = meta.clone();
        bad_exec.exec_id = meta.exec_id + 1;
        assert!(unseal_checkpoint_payload(&master, &bad_exec, nonce, &ct).is_err());

        let mut bad_seq = meta.clone();
        bad_seq.resume_seq = meta.resume_seq + 1;
        assert!(unseal_checkpoint_payload(&master, &bad_seq, nonce, &ct).is_err());

        let mut bad_nonce = meta.clone();
        bad_nonce.approval_nonce = &[0x77; 32];
        assert!(unseal_checkpoint_payload(&master, &bad_nonce, nonce, &ct).is_err());

        let mut bad_head = meta.clone();
        bad_head.head_oid = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        assert!(unseal_checkpoint_payload(&master, &bad_head, nonce, &ct).is_err());

        let mut bad_touched = meta.clone();
        bad_touched.touched_digests_json = r#"{"src/lib.rs":"ff"}"#;
        assert!(unseal_checkpoint_payload(&master, &bad_touched, nonce, &ct).is_err());

        let mut bad_exp = meta;
        bad_exp.expires_ns = 100_000;
        assert!(unseal_checkpoint_payload(&master, &bad_exp, nonce, &ct).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlink_and_loose_mode_seal_keys() -> Result<(), DaemonError> {
        use std::os::unix::fs::PermissionsExt;

        let base = std::env::temp_dir().join(format!("srx-ptc-sec-{}", uuid::Uuid::now_v7()));
        let sym_dir = base.join("sym");
        let mode_dir = base.join("mode");
        std::fs::create_dir_all(&sym_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
        std::fs::create_dir_all(&mode_dir).map_err(|e| DaemonError::Io(e.to_string()))?;

        let real_key = base.join("real.key");
        std::fs::write(&real_key, [0x55u8; 32]).map_err(|e| DaemonError::Io(e.to_string()))?;
        std::os::unix::fs::symlink(&real_key, sym_dir.join(PTC_SEAL_KEY_FILENAME))
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        assert!(
            FileSealKeyCustody::new(sym_dir)
                .load_or_create_master_key()
                .is_err()
        );

        let loose_key = mode_dir.join(PTC_SEAL_KEY_FILENAME);
        std::fs::write(&loose_key, [0x66u8; 32]).map_err(|e| DaemonError::Io(e.to_string()))?;
        std::fs::set_permissions(&loose_key, std::fs::Permissions::from_mode(0o644))
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        assert!(
            FileSealKeyCustody::new(mode_dir)
                .load_or_create_master_key()
                .is_err()
        );

        let _ = std::fs::remove_dir_all(&base);
        Ok(())
    }
}
