#![forbid(unsafe_code)]

//! Gate `G17.1` official NIST ACVP (`FIPS 203` & `FIPS 204`) Known-Answer Tests
//! and `10,000`-round release differential stress suite for `srx-pqc-sys`.

use libcrux_sha3::sha256 as sha3_256;
use srx_pqc_sys::{
    COMPSIG_KEYGEN_SEED_BYTES, COMPSIG_RAND_BYTES, COMPSIG_SIGN_RAND_BYTES, ED25519_SIG_BYTES,
    MLDSA65_KEYGEN_SEED_BYTES, MLDSA65_SIG_BYTES, MLDSA65_SIGN_RAND_BYTES, MLDSA65_SK_BYTES,
    MLDSA65_VK_BYTES, MLKEM768_CT_BYTES, MLKEM768_DK_BYTES, MLKEM768_EK_BYTES,
    MLKEM768_ENCAP_SEED_BYTES, MLKEM768_KEYGEN_SEED_BYTES, MLKEM768_SS_BYTES,
    OID_MLDSA65_ED25519_SHA512, OID_SLHDSA_SHAKE_192S, SLHDSA_SHAKE_192S_PK_BYTES,
    SLHDSA_SHAKE_192S_SIG_BYTES, XWING_LABEL, compsig_keypair, compsig_sign, compsig_verify,
    compsig_verify_with_oid, ct_eq_slices, mldsa65_keypair, mldsa65_sign, mldsa65_verify,
    mlkem768_decapsulate, mlkem768_encapsulate, mlkem768_keypair, slhdsa_shake_192s_verify,
    slhdsa_shake_192s_verify_with_oid, xwing_combine,
};

#[path = "vectors/slhdsa_192s_vec.rs"]
mod slhdsa_192s_vec;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

type YamlEntry = BTreeMap<String, String>;

fn load_vector_sections() -> Result<BTreeMap<String, Vec<YamlEntry>>, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/nist_acvp_g17_1.yaml");
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("failed reading '{}': {e}", path.display()))?;

    let mut sections: BTreeMap<String, Vec<YamlEntry>> = BTreeMap::new();
    let mut current_section: Option<String> = None;
    let mut current_entry: Option<YamlEntry> = None;

    let flush = |sections: &mut BTreeMap<String, Vec<YamlEntry>>,
                 sec: &Option<String>,
                 entry: &mut Option<YamlEntry>| {
        if let (Some(sec_name), Some(map)) = (sec, entry.take()) {
            sections.entry(sec_name.clone()).or_default().push(map);
        }
    };

    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !raw_line.starts_with(' ') {
            if let Some(sec_name) = trimmed.strip_suffix(':') {
                flush(&mut sections, &current_section, &mut current_entry);
                current_section = Some(sec_name.to_owned());
            } else {
                flush(&mut sections, &current_section, &mut current_entry);
                current_section = None;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- ") {
            flush(&mut sections, &current_section, &mut current_entry);
            let mut map = YamlEntry::new();
            if let Some((k, v)) = split_kv(rest) {
                map.insert(k, v);
            }
            current_entry = Some(map);
        } else if let Some((k, v)) = split_kv(trimmed)
            && let Some(map) = current_entry.as_mut()
        {
            map.insert(k, v);
        }
    }
    flush(&mut sections, &current_section, &mut current_entry);
    Ok(sections)
}

fn split_kv(line: &str) -> Option<(String, String)> {
    let (k, v) = line.split_once(':')?;
    let key = k.trim().to_owned();
    let val = v.trim().trim_matches('"').to_owned();
    Some((key, val))
}

fn field<'a>(entry: &'a YamlEntry, key: &str, section: &str) -> Result<&'a str, String> {
    entry
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing field '{key}' in section '{section}'"))
}

fn parse_bool(val: &str, key: &str) -> Result<bool, String> {
    match val {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!("invalid bool '{other}' for '{key}'")),
    }
}

fn nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        other => Err(format!("invalid hex byte 0x{other:02x}")),
    }
}

fn parse_hex_vec(hex: &str) -> Result<Vec<u8>, String> {
    let bytes = hex.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(format!("odd hex length: {}", bytes.len()));
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = nibble(bytes[i])?;
        let lo = nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn parse_hex_array<const N: usize>(hex: &str, label: &str) -> Result<[u8; N], String> {
    let v = parse_hex_vec(hex)?;
    v.try_into()
        .map_err(|bad: Vec<u8>| format!("{label}: expected {N} bytes, got {}", bad.len()))
}

#[test]
fn g17_1_acvp_mlkem768_keygen_all_25_vectors() -> Result<(), String> {
    let sections = load_vector_sections()?;
    let entries = sections
        .get("mlkem768_keygen")
        .ok_or_else(|| "missing mlkem768_keygen section".to_owned())?;
    assert_eq!(
        entries.len(),
        25,
        "expected all 25 ML-KEM-768 keyGen vectors"
    );

    for entry in entries {
        let tc = field(entry, "tc_id", "mlkem768_keygen")?;
        let d = parse_hex_array::<32>(field(entry, "d", "mlkem768_keygen")?, "d")?;
        let z = parse_hex_array::<32>(field(entry, "z", "mlkem768_keygen")?, "z")?;
        let ek_sha = parse_hex_array::<32>(
            field(entry, "ek_sha3_256", "mlkem768_keygen")?,
            "ek_sha3_256",
        )?;
        let dk_sha = parse_hex_array::<32>(
            field(entry, "dk_sha3_256", "mlkem768_keygen")?,
            "dk_sha3_256",
        )?;

        let mut seed64 = [0u8; MLKEM768_KEYGEN_SEED_BYTES];
        seed64[..32].copy_from_slice(&d);
        seed64[32..].copy_from_slice(&z);

        let (ek, dk) = mlkem768_keypair(seed64);
        assert!(
            ct_eq_slices(&sha3_256(&ek), &ek_sha),
            "ML-KEM-768 keyGen tcId={tc}: ek SHA3-256 mismatch"
        );
        assert!(
            ct_eq_slices(&sha3_256(&dk), &dk_sha),
            "ML-KEM-768 keyGen tcId={tc}: dk SHA3-256 mismatch"
        );
    }
    Ok(())
}

#[test]
fn g17_1_acvp_mlkem768_encap_decap_implicit_reject_and_ek_check() -> Result<(), String> {
    let sections = load_vector_sections()?;

    let encap_entries = sections
        .get("mlkem768_encap")
        .ok_or_else(|| "missing mlkem768_encap section".to_owned())?;
    assert_eq!(encap_entries.len(), 3);
    for entry in encap_entries {
        let tc = field(entry, "tc_id", "mlkem768_encap")?;
        let ek = parse_hex_array::<MLKEM768_EK_BYTES>(field(entry, "ek", "mlkem768_encap")?, "ek")?;
        let m = parse_hex_array::<MLKEM768_ENCAP_SEED_BYTES>(
            field(entry, "m", "mlkem768_encap")?,
            "m",
        )?;
        let ct_sha = parse_hex_array::<32>(
            field(entry, "ct_sha3_256", "mlkem768_encap")?,
            "ct_sha3_256",
        )?;
        let k = parse_hex_array::<MLKEM768_SS_BYTES>(field(entry, "k", "mlkem768_encap")?, "k")?;

        let Some((ct, ss)) = mlkem768_encapsulate(&ek, m) else {
            return Err(format!(
                "ML-KEM-768 encap tcId={tc}: encapsulate returned None"
            ));
        };
        assert!(
            ct_eq_slices(&sha3_256(&ct), &ct_sha),
            "ML-KEM-768 encap tcId={tc}: ct SHA3-256 mismatch"
        );
        assert!(
            ct_eq_slices(&ss, &k),
            "ML-KEM-768 encap tcId={tc}: shared secret mismatch"
        );
    }

    let decap_entries = sections
        .get("mlkem768_decap")
        .ok_or_else(|| "missing mlkem768_decap section".to_owned())?;
    assert_eq!(decap_entries.len(), 2);
    for entry in decap_entries {
        let tc = field(entry, "tc_id", "mlkem768_decap")?;
        let reason = field(entry, "reason", "mlkem768_decap")?;
        let dk = parse_hex_array::<MLKEM768_DK_BYTES>(field(entry, "dk", "mlkem768_decap")?, "dk")?;
        let c = parse_hex_array::<MLKEM768_CT_BYTES>(field(entry, "c", "mlkem768_decap")?, "c")?;
        let k = parse_hex_array::<MLKEM768_SS_BYTES>(field(entry, "k", "mlkem768_decap")?, "k")?;

        let ss = mlkem768_decapsulate(&dk, &c);
        assert!(
            ct_eq_slices(&ss, &k),
            "ML-KEM-768 decap tcId={tc} ({reason}): shared secret mismatch"
        );
    }

    let ek_check_entries = sections
        .get("mlkem768_ek_check")
        .ok_or_else(|| "missing mlkem768_ek_check section".to_owned())?;
    assert_eq!(ek_check_entries.len(), 2);
    for entry in ek_check_entries {
        let tc = field(entry, "tc_id", "mlkem768_ek_check")?;
        let reason = field(entry, "reason", "mlkem768_ek_check")?;
        let expected = parse_bool(
            field(entry, "test_passed", "mlkem768_ek_check")?,
            "test_passed",
        )?;
        let ek =
            parse_hex_array::<MLKEM768_EK_BYTES>(field(entry, "ek", "mlkem768_ek_check")?, "ek")?;
        let actual = mlkem768_encapsulate(&ek, [0x42u8; MLKEM768_ENCAP_SEED_BYTES]).is_some();
        assert_eq!(
            actual, expected,
            "ML-KEM-768 ekCheck tcId={tc} ({reason}): expected {expected}, got {actual}"
        );
    }
    Ok(())
}

#[test]
fn g17_1_acvp_mldsa65_keygen_all_25_vectors() -> Result<(), String> {
    let sections = load_vector_sections()?;
    let entries = sections
        .get("mldsa65_keygen")
        .ok_or_else(|| "missing mldsa65_keygen section".to_owned())?;
    assert_eq!(
        entries.len(),
        25,
        "expected all 25 ML-DSA-65 keyGen vectors"
    );

    for entry in entries {
        let tc = field(entry, "tc_id", "mldsa65_keygen")?;
        let seed = parse_hex_array::<MLDSA65_KEYGEN_SEED_BYTES>(
            field(entry, "seed", "mldsa65_keygen")?,
            "seed",
        )?;
        let vk_sha = parse_hex_array::<32>(
            field(entry, "vk_sha3_256", "mldsa65_keygen")?,
            "vk_sha3_256",
        )?;
        let sk_sha = parse_hex_array::<32>(
            field(entry, "sk_sha3_256", "mldsa65_keygen")?,
            "sk_sha3_256",
        )?;

        let (vk, sk) = mldsa65_keypair(seed);
        assert!(
            ct_eq_slices(&sha3_256(&vk), &vk_sha),
            "ML-DSA-65 keyGen tcId={tc}: vk SHA3-256 mismatch"
        );
        assert!(
            ct_eq_slices(&sha3_256(&sk), &sk_sha),
            "ML-DSA-65 keyGen tcId={tc}: sk SHA3-256 mismatch"
        );
    }
    Ok(())
}

#[test]
fn g17_1_acvp_mldsa65_siggen_and_sigver_vectors() -> Result<(), String> {
    let sections = load_vector_sections()?;

    let siggen_entries = sections
        .get("mldsa65_siggen")
        .ok_or_else(|| "missing mldsa65_siggen section".to_owned())?;
    assert_eq!(siggen_entries.len(), 4);
    for entry in siggen_entries {
        let tc = field(entry, "tc_id", "mldsa65_siggen")?;
        let det = parse_bool(
            field(entry, "deterministic", "mldsa65_siggen")?,
            "deterministic",
        )?;
        let sk = parse_hex_array::<MLDSA65_SK_BYTES>(field(entry, "sk", "mldsa65_siggen")?, "sk")?;
        let pk = parse_hex_array::<MLDSA65_VK_BYTES>(field(entry, "pk", "mldsa65_siggen")?, "pk")?;
        let msg = parse_hex_vec(field(entry, "message", "mldsa65_siggen")?)?;
        let ctx = parse_hex_vec(field(entry, "context", "mldsa65_siggen")?)?;
        let rnd = parse_hex_array::<MLDSA65_SIGN_RAND_BYTES>(
            field(entry, "rnd", "mldsa65_siggen")?,
            "rnd",
        )?;
        let sig_sha = parse_hex_array::<32>(
            field(entry, "sig_sha3_256", "mldsa65_siggen")?,
            "sig_sha3_256",
        )?;

        let Some(sig) = mldsa65_sign(&sk, &msg, &ctx, rnd) else {
            return Err(format!(
                "ML-DSA-65 sigGen tcId={tc} (det={det}): sign returned None"
            ));
        };
        assert!(
            ct_eq_slices(&sha3_256(&sig), &sig_sha),
            "ML-DSA-65 sigGen tcId={tc} (det={det}): signature SHA3-256 mismatch"
        );
        assert!(
            mldsa65_verify(&pk, &msg, &ctx, &sig),
            "ML-DSA-65 sigGen tcId={tc} (det={det}): self-verify failed"
        );
    }

    let sigver_entries = sections
        .get("mldsa65_sigver")
        .ok_or_else(|| "missing mldsa65_sigver section".to_owned())?;
    assert_eq!(sigver_entries.len(), 3);
    for entry in sigver_entries {
        let tc = field(entry, "tc_id", "mldsa65_sigver")?;
        let reason = field(entry, "reason", "mldsa65_sigver")?;
        let expected = parse_bool(
            field(entry, "test_passed", "mldsa65_sigver")?,
            "test_passed",
        )?;
        let pk = parse_hex_array::<MLDSA65_VK_BYTES>(field(entry, "pk", "mldsa65_sigver")?, "pk")?;
        let msg = parse_hex_vec(field(entry, "message", "mldsa65_sigver")?)?;
        let ctx = parse_hex_vec(field(entry, "context", "mldsa65_sigver")?)?;
        let sig = parse_hex_array::<MLDSA65_SIG_BYTES>(
            field(entry, "signature", "mldsa65_sigver")?,
            "signature",
        )?;

        let actual = mldsa65_verify(&pk, &msg, &ctx, &sig);
        assert_eq!(
            actual, expected,
            "ML-DSA-65 sigVer tcId={tc} ({reason}): expected {expected}, got {actual}"
        );
    }
    Ok(())
}

#[test]
fn g17_1_xwing_combiner_1000_differential_vectors() {
    let mut state = 0x243f_6a88_85a3_08d3u64;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15u64);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9u64);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11ebu64);
        z ^ (z >> 31)
    };
    let mut fill32 = |buf: &mut [u8; 32]| {
        for chunk in buf.as_chunks_mut::<8>().0 {
            chunk.copy_from_slice(&next_u64().to_le_bytes());
        }
    };

    for i in 0..1_000usize {
        let mut ss_m = [0u8; 32];
        let mut ss_x = [0u8; 32];
        let mut ct_x = [0u8; 32];
        let mut pk_x = [0u8; 32];
        fill32(&mut ss_m);
        fill32(&mut ss_x);
        fill32(&mut ct_x);
        fill32(&mut pk_x);

        let got = xwing_combine(&ss_m, &ss_x, &ct_x, &pk_x);
        let mut oracle_in = [0u8; 134];
        oracle_in[0..32].copy_from_slice(&ss_m);
        oracle_in[32..64].copy_from_slice(&ss_x);
        oracle_in[64..96].copy_from_slice(&ct_x);
        oracle_in[96..128].copy_from_slice(&pk_x);
        oracle_in[128..134].copy_from_slice(&XWING_LABEL);
        let expected = sha3_256(&oracle_in);
        assert!(
            ct_eq_slices(&got, &expected),
            "X-Wing differential mismatch at vector {i}"
        );

        let mut flipped = pk_x;
        flipped[i % 32] ^= 1u8 << (i % 8);
        assert!(
            !ct_eq_slices(&got, &xwing_combine(&ss_m, &ss_x, &ct_x, &flipped)),
            "X-Wing failed bit sensitivity at vector {i}"
        );
    }
}

#[test]
#[ignore = "10,000-round release stress test; run via `cargo xtask pqc kat`"]
fn g17_1_release_10000_mlkem768_and_mldsa65_differential_roundtrips() -> Result<(), String> {
    let mut state = 0x1319_8a2e_0370_7344u64;
    let mut next_byte = || -> u8 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as u8
    };

    let mut total_roundtrips = 0usize;
    let mut total_rejects = 0usize;
    for kp_idx in 0..100usize {
        let mut kg_seed = [0u8; MLKEM768_KEYGEN_SEED_BYTES];
        for b in &mut kg_seed {
            *b = next_byte();
        }
        let (ek, dk) = mlkem768_keypair(kg_seed);

        for enc_idx in 0..100usize {
            let mut enc_seed = [0u8; MLKEM768_ENCAP_SEED_BYTES];
            for b in &mut enc_seed {
                *b = next_byte();
            }
            let Some((ct, ss_enc)) = mlkem768_encapsulate(&ek, enc_seed) else {
                return Err(format!("encapsulate failed at kp={kp_idx} enc={enc_idx}"));
            };
            let ss_dec = mlkem768_decapsulate(&dk, &ct);
            assert!(
                ct_eq_slices(&ss_enc, &ss_dec),
                "ML-KEM-768 roundtrip mismatch at kp={kp_idx} enc={enc_idx}"
            );
            total_roundtrips += 1;

            if enc_idx == 0 {
                let mut bad_ct = ct;
                bad_ct[kp_idx % MLKEM768_CT_BYTES] ^= 0x01;
                let rej1 = mlkem768_decapsulate(&dk, &bad_ct);
                let rej2 = mlkem768_decapsulate(&dk, &bad_ct);
                assert!(ct_eq_slices(&rej1, &rej2));
                assert!(!ct_eq_slices(&ss_enc, &rej1));
                total_rejects += 1;
            }
        }
    }
    assert_eq!(total_roundtrips, 10_000);
    assert_eq!(total_rejects, 100);

    for i in 0..100usize {
        let mut seed32 = [0u8; MLDSA65_KEYGEN_SEED_BYTES];
        let mut rand32 = [0u8; MLDSA65_SIGN_RAND_BYTES];
        for b in &mut seed32 {
            *b = next_byte();
        }
        for b in &mut rand32 {
            *b = next_byte();
        }
        let (vk, sk) = mldsa65_keypair(seed32);
        let msg = [i as u8, 0x5Au8, (i.wrapping_mul(7)) as u8];
        let ctx = b"srx-g17-1";
        let Some(sig) = mldsa65_sign(&sk, &msg, ctx, rand32) else {
            return Err(format!("ML-DSA-65 sign failed at round {i}"));
        };
        assert!(mldsa65_verify(&vk, &msg, ctx, &sig));
        assert!(!mldsa65_verify(&vk, &msg, b"srx-other", &sig));
        let mut tampered = sig;
        tampered[i % MLDSA65_SIG_BYTES] ^= 0x80;
        assert!(!mldsa65_verify(&vk, &msg, ctx, &tampered));
    }
    Ok(())
}

#[test]
fn g17_1_slhdsa_shake_192s_fips205_oracle_vector() -> Result<(), String> {
    let pk =
        parse_hex_array::<SLHDSA_SHAKE_192S_PK_BYTES>(slhdsa_192s_vec::SLHDSA_PK_HEX, "slhdsa_pk")?;
    let sig = parse_hex_array::<SLHDSA_SHAKE_192S_SIG_BYTES>(
        slhdsa_192s_vec::SLHDSA_SIG_CTX_HEX,
        "slhdsa_sig",
    )?;
    let msg = b"shulni-fips205-release-manifest";
    let ctx = b"srx.firmware";

    assert!(slhdsa_shake_192s_verify(&pk, msg, ctx, &sig));
    assert!(slhdsa_shake_192s_verify_with_oid(
        OID_SLHDSA_SHAKE_192S,
        &pk,
        msg,
        ctx,
        &sig
    ));
    assert!(!slhdsa_shake_192s_verify(
        &pk,
        b"tampered-manifest",
        ctx,
        &sig
    ));
    assert!(!slhdsa_shake_192s_verify(&pk, msg, b"wrong.ctx", &sig));
    assert!(!slhdsa_shake_192s_verify_with_oid(
        OID_MLDSA65_ED25519_SHA512,
        &pk,
        msg,
        ctx,
        &sig
    ));

    let mut bad_pk = pk;
    bad_pk[0] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&bad_pk, msg, ctx, &sig));

    let mut bad_r = sig;
    bad_r[0] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_r));

    let mut bad_fors = sig;
    bad_fors[24] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_fors));

    let mut bad_ht = sig;
    bad_ht[SLHDSA_SHAKE_192S_SIG_BYTES - 1] ^= 0x01;
    assert!(!slhdsa_shake_192s_verify(&pk, msg, ctx, &bad_ht));
    Ok(())
}

#[test]
#[ignore = "100-round composite signature stress test; run via `cargo xtask pqc kat`"]
fn g17_1_release_compsig_and_strict_and_combiner_stress() -> Result<(), String> {
    let mut state = 0x0370_7344_a409_3822u64;
    let mut next_byte = || -> u8 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as u8
    };

    for i in 0..100usize {
        let mut seed64 = [0u8; COMPSIG_KEYGEN_SEED_BYTES];
        let mut rand64 = [0u8; COMPSIG_SIGN_RAND_BYTES];
        for b in &mut seed64 {
            *b = next_byte();
        }
        for b in &mut rand64 {
            *b = next_byte();
        }
        let Some((vk, sk)) = compsig_keypair(seed64) else {
            return Err(format!("compsig_keypair failed at round {i}"));
        };
        let msg = [i as u8, 0x3Au8, (i.wrapping_mul(13)) as u8, 0xF1u8];
        let ctx = b"srx-g17-1-compsig";
        let Some(sig) = compsig_sign(&sk, &msg, ctx, rand64) else {
            return Err(format!("compsig_sign failed at round {i}"));
        };
        assert!(compsig_verify(&vk, &msg, ctx, &sig));
        assert!(compsig_verify_with_oid(
            OID_MLDSA65_ED25519_SHA512,
            &vk,
            &msg,
            ctx,
            &sig
        ));
        assert!(!compsig_verify(&vk, &msg, b"srx-other-ctx", &sig));

        let mut bad_msg = msg;
        bad_msg[0] ^= 0x01;
        assert!(!compsig_verify(&vk, &bad_msg, ctx, &sig));

        // Strict AND-combiner must reject tampering in r, ML-DSA-65 leg, or Ed25519 leg alone.
        let mut bad_r = sig;
        bad_r[i % COMPSIG_RAND_BYTES] ^= 0x01;
        assert!(!compsig_verify(&vk, &msg, ctx, &bad_r));

        let mut bad_mldsa = sig;
        bad_mldsa[COMPSIG_RAND_BYTES + (i % MLDSA65_SIG_BYTES)] ^= 0x80;
        assert!(!compsig_verify(&vk, &msg, ctx, &bad_mldsa));

        let mut bad_ed = sig;
        bad_ed[COMPSIG_RAND_BYTES + MLDSA65_SIG_BYTES + (i % ED25519_SIG_BYTES)] ^= 0x01;
        assert!(!compsig_verify(&vk, &msg, ctx, &bad_ed));
    }
    Ok(())
}
