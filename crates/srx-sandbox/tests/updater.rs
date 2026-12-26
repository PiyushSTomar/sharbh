//! Unit tests for the opt-in signed `ocpatch-v1` delta updater (`FF-078`).

use ed25519_dalek::SigningKey;
use srx_sandbox::{
    DeltaOp, IdentityDecompressor, OcpatchCompression, OcpatchError, OcpatchManifest,
    UpdaterPolicy, apply_ocpatch_v1, encode_ocpatch_v1, sha256_bytes, sign_ocpatch_manifest,
};

fn build_signed_fixture() -> (UpdaterPolicy, OcpatchManifest, Vec<u8>, Vec<u8>, Vec<u8>) {
    let base = b"Sharbh runtime v0.3.0 payload".to_vec();
    let target = b"Sharbh runtime v0.4.0 payload!".to_vec();
    // "Sharbh runtime v0." = 18 bytes, '3' = index 18, ".0 payload" = 10 bytes (offset 19..29).
    let ops = vec![
        DeltaOp::Copy {
            base_offset: 0,
            len: 18,
        },
        DeltaOp::Insert(b"4".to_vec()),
        DeltaOp::Copy {
            base_offset: 19,
            len: 10,
        },
        DeltaOp::Insert(b"!".to_vec()),
    ];
    let patch = encode_ocpatch_v1(&ops).unwrap_or_else(|e| panic!("encode failed: {e}"));
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let mut manifest = OcpatchManifest {
        version: "0.4.0".to_owned(),
        base_sha256: sha256_bytes(&base),
        target_sha256: sha256_bytes(&target),
        patch_sha256: sha256_bytes(&patch),
        target_len: target.len() as u64,
        compression: OcpatchCompression::Identity,
        ed25519_sig: [0u8; 64],
    };
    sign_ocpatch_manifest(&mut manifest, &sk);
    let policy = UpdaterPolicy {
        enabled_by_opt_in: true,
        proxy_endpoint: "http://127.0.0.1:43123".to_owned(),
        pinned_verifying_keys: vec![pk],
    };
    (policy, manifest, base, patch, target)
}

#[test]
fn updater_stays_disabled_by_default_and_enforces_proxy_and_signatures() {
    let (policy, manifest, base, patch, target) = build_signed_fixture();
    let url = "http://127.0.0.1:43123/updates/0.4.0.ocpatch";

    // Default policy fails closed until explicit opt-in.
    assert!(matches!(
        apply_ocpatch_v1(
            &UpdaterPolicy::default(),
            &manifest,
            url,
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::UpdaterDisabled)
    ));

    // Direct non-proxy URL rejected.
    assert!(matches!(
        apply_ocpatch_v1(
            &policy,
            &manifest,
            "https://cdn.example.com/0.4.0.ocpatch",
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::ProxyRequired { .. })
    ));

    // Valid signed roundtrip succeeds.
    let out = apply_ocpatch_v1(
        &policy,
        &manifest,
        url,
        &base,
        &patch,
        &IdentityDecompressor,
    )
    .unwrap_or_else(|e| panic!("valid apply failed: {e}"));
    assert_eq!(out, target);

    // Tampered signature rejected.
    let mut bad_sig = manifest.clone();
    bad_sig.ed25519_sig[0] ^= 0xFF;
    assert!(matches!(
        apply_ocpatch_v1(&policy, &bad_sig, url, &base, &patch, &IdentityDecompressor),
        Err(OcpatchError::InvalidSignature)
    ));

    // Tampered base digest rejected.
    assert!(matches!(
        apply_ocpatch_v1(
            &policy,
            &manifest,
            url,
            b"wrong base bytes",
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::BaseDigestMismatch)
    ));

    // Zstd stream without configured decoder fails closed.
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let mut zstd_manifest = manifest.clone();
    zstd_manifest.compression = OcpatchCompression::Zstd;
    sign_ocpatch_manifest(&mut zstd_manifest, &sk);
    assert!(matches!(
        apply_ocpatch_v1(
            &policy,
            &zstd_manifest,
            url,
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::ZstdDecoderUnavailable)
    ));
}

#[test]
fn ocpatch_rejects_out_of_bounds_copy_and_target_hash_mismatch() {
    let sk = SigningKey::from_bytes(&[0x44u8; 32]);
    let pk = sk.verifying_key().to_bytes();
    let policy = UpdaterPolicy {
        enabled_by_opt_in: true,
        proxy_endpoint: "http://127.0.0.1:43123".to_owned(),
        pinned_verifying_keys: vec![pk],
    };
    let base = b"short".to_vec();
    let bad_patch = encode_ocpatch_v1(&[DeltaOp::Copy {
        base_offset: 3,
        len: 10,
    }])
    .unwrap_or_else(|e| panic!("encode failed: {e}"));
    let mut manifest = OcpatchManifest {
        version: "0.4.0".to_owned(),
        base_sha256: sha256_bytes(&base),
        target_sha256: [0xAA; 32],
        patch_sha256: sha256_bytes(&bad_patch),
        target_len: 10,
        compression: OcpatchCompression::Identity,
        ed25519_sig: [0u8; 64],
    };
    sign_ocpatch_manifest(&mut manifest, &sk);
    assert!(matches!(
        apply_ocpatch_v1(
            &policy,
            &manifest,
            "http://127.0.0.1:43123/bad",
            &base,
            &bad_patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::InvalidPatch { .. })
    ));
}

#[test]
fn ocpatch_rejects_proxy_spoofing_bad_version_and_small_order_keys() {
    let (policy, manifest, base, patch, target) = build_signed_fixture();

    for bad_url in [
        "http://127.0.0.1:43123@evil.com/updates/0.4.0.ocpatch",
        "http://127.0.0.1:43123.evil.com/updates/0.4.0.ocpatch",
        "http://127.0.0.1:43123/p\r\nHost: evil",
        "http://127.0.0.1:43123\\updates\\0.4.0.ocpatch",
        "http://127.0.0.1:43123/updates/0.4.0.ocpatch ",
    ] {
        assert!(
            matches!(
                apply_ocpatch_v1(
                    &policy,
                    &manifest,
                    bad_url,
                    &base,
                    &patch,
                    &IdentityDecompressor
                ),
                Err(OcpatchError::ProxyRequired { .. })
            ),
            "expected ProxyRequired for {bad_url:?}"
        );
    }

    for bad_endpoint in [
        "http://127.0.0.1:0",
        "http://127.0.0.1:99999",
        "http://127.0.0.1:43123@evil.com",
        "http://127.0.0.1:43123/prefix",
    ] {
        let mut bad_policy = policy.clone();
        bad_policy.proxy_endpoint = bad_endpoint.to_owned();
        let url = format!("{bad_endpoint}/updates/0.4.0.ocpatch");
        assert!(
            matches!(
                apply_ocpatch_v1(
                    &bad_policy,
                    &manifest,
                    &url,
                    &base,
                    &patch,
                    &IdentityDecompressor
                ),
                Err(OcpatchError::ProxyRequired { .. })
            ),
            "expected ProxyRequired for endpoint {bad_endpoint:?}"
        );
    }

    // Valid IPv6 loopback succeeds.
    let mut ipv6_policy = policy.clone();
    ipv6_policy.proxy_endpoint = "http://[::1]:43123".to_owned();
    let out = apply_ocpatch_v1(
        &ipv6_policy,
        &manifest,
        "http://[::1]:43123/updates/0.4.0.ocpatch",
        &base,
        &patch,
        &IdentityDecompressor,
    )
    .unwrap_or_else(|e| panic!("ipv6 loopback failed: {e}"));
    assert_eq!(out, target);

    // Invalid manifest versions are rejected.
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let url = "http://127.0.0.1:43123/updates/0.4.0.ocpatch";
    for bad_ver in ["", "0.4.0\n", "0.4.0 beta", &"9".repeat(129)] {
        let mut bad_manifest = manifest.clone();
        bad_manifest.version = bad_ver.to_owned();
        sign_ocpatch_manifest(&mut bad_manifest, &sk);
        assert!(
            matches!(
                apply_ocpatch_v1(
                    &policy,
                    &bad_manifest,
                    url,
                    &base,
                    &patch,
                    &IdentityDecompressor
                ),
                Err(OcpatchError::InvalidPatch { .. })
            ),
            "expected InvalidPatch for version len={}",
            bad_ver.len()
        );
    }

    // Small-order public keys are rejected by strict Ed25519 verification.
    let mut small_order_one = [0u8; 32];
    small_order_one[0] = 1;
    let mut weak_policy = policy.clone();
    weak_policy.pinned_verifying_keys = vec![[0u8; 32], small_order_one];
    assert!(matches!(
        apply_ocpatch_v1(
            &weak_policy,
            &manifest,
            url,
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::InvalidSignature)
    ));
}

#[test]
fn ocpatch_rejects_leading_zero_port_invisibles_traversal_zero_digests_and_key_cap() {
    use srx_sandbox::MAX_PINNED_UPDATER_KEYS;

    let (policy, manifest, base, patch, _target) = build_signed_fixture();
    let sk = SigningKey::from_bytes(&[0x33u8; 32]);
    let url = "http://127.0.0.1:43123/updates/0.4.0.ocpatch";

    // Leading-zero proxy port rejected.
    let mut lz_policy = policy.clone();
    lz_policy.proxy_endpoint = "http://127.0.0.1:04312".to_owned();
    assert!(matches!(
        apply_ocpatch_v1(
            &lz_policy,
            &manifest,
            "http://127.0.0.1:04312/updates/0.4.0.ocpatch",
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::ProxyRequired { .. })
    ));

    // Fragment, parent traversal, and invisible chars in fetch URL rejected.
    for bad_url in [
        "http://127.0.0.1:43123/updates/0.4.0.ocpatch#frag",
        "http://127.0.0.1:43123/updates/../secret.ocpatch",
        "http://127.0.0.1:43123/updates/\u{3164}0.4.0.ocpatch",
        "http://127.0.0.1:43123/updates/\u{202E}0.4.0.ocpatch",
    ] {
        assert!(
            matches!(
                apply_ocpatch_v1(
                    &policy,
                    &manifest,
                    bad_url,
                    &base,
                    &patch,
                    &IdentityDecompressor
                ),
                Err(OcpatchError::ProxyRequired { .. })
            ),
            "expected ProxyRequired for {bad_url:?}"
        );
    }

    // Invisible chars in manifest version rejected.
    for bad_ver in ["0.4.0\u{3164}", "0.4.0\u{E0001}"] {
        let mut m = manifest.clone();
        m.version = bad_ver.to_owned();
        sign_ocpatch_manifest(&mut m, &sk);
        assert!(matches!(
            apply_ocpatch_v1(&policy, &m, url, &base, &patch, &IdentityDecompressor),
            Err(OcpatchError::InvalidPatch { .. })
        ));
    }

    // All-zero manifest digests rejected.
    for idx in 0..3 {
        let mut m = manifest.clone();
        match idx {
            0 => m.base_sha256 = [0u8; 32],
            1 => m.target_sha256 = [0u8; 32],
            _ => m.patch_sha256 = [0u8; 32],
        }
        sign_ocpatch_manifest(&mut m, &sk);
        assert!(matches!(
            apply_ocpatch_v1(&policy, &m, url, &base, &patch, &IdentityDecompressor),
            Err(OcpatchError::InvalidPatch { .. })
        ));
    }

    // Pinned verifying key count exceeding cap rejected.
    let mut cap_policy = policy.clone();
    cap_policy.pinned_verifying_keys =
        vec![policy.pinned_verifying_keys[0]; MAX_PINNED_UPDATER_KEYS + 1];
    assert!(matches!(
        apply_ocpatch_v1(
            &cap_policy,
            &manifest,
            url,
            &base,
            &patch,
            &IdentityDecompressor
        ),
        Err(OcpatchError::InvalidSignature)
    ));
}
