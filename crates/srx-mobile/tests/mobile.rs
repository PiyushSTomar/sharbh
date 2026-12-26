use ed25519_dalek::{Signer, SigningKey};
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
use srx_mobile::{
    ApprovalDecision, ApprovalReceipt, ApprovalVerifier, BiometricAssertion, DpadDirection,
    EncryptedPushBox, HardwareSig, MAX_PAIRING_TTL_NS, MobileApprovalCard, MobileError,
    MobileEvent, MobileRequest, MobileResponse, OfflineDraftQueue, PairingGuard, PairingTicket,
    PeerRole, PredictiveTerminalState, ProtoVersion, PushBoxDecryptor, PushEventKind,
    SRX_MOBILE_ABI_VERSION, SRX_MOBILE_OK, StylusPoint, StylusQueue, StylusStroke, SurfaceKind,
    TvFocusController, TvResolution, TvSafeArea, approval_receipt_digest,
    pairing_ticket_signing_bytes, srx_abi_version, srx_mobile_create, srx_mobile_destroy,
    srx_mobile_free_buf, srx_mobile_lifecycle, srx_mobile_poll_event, srx_mobile_send_frame,
};
use srx_proto::{ChangeId, ContentDigest, IdempotencyKey, SessionId, Sha256Digest};
use std::ptr;

#[test]
fn ver_surf_13_pairing_expiry_revocation_and_biometric_gate() {
    let mut guard = PairingGuard::new();
    let host = SigningKey::from_bytes(&[11u8; 32]);
    let now_ns = 1_000_000_000i64;
    let mut expired = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: host.verifying_key().to_bytes(),
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: None,
        nonce: [2u8; 32],
        expires_ns: now_ns + MAX_PAIRING_TTL_NS + 1_000_000_000,
        host_sig: [0u8; 64],
    };
    expired.host_sig = host
        .sign(&pairing_ticket_signing_bytes(&expired))
        .to_bytes();
    assert_eq!(
        guard.accept_ticket(&expired, now_ns),
        Err(MobileError::PairingExpired)
    );

    let mut valid = PairingTicket {
        expires_ns: now_ns + 60_000_000_000,
        ..expired
    };
    valid.host_sig = host.sign(&pairing_ticket_signing_bytes(&valid)).to_bytes();
    assert!(guard.accept_ticket(&valid, now_ns).is_ok());
    assert_eq!(
        guard.accept_ticket(&valid, now_ns),
        Err(MobileError::NonceReplayed)
    );

    let card = MobileApprovalCard {
        request_id: [4u8; 16],
        scope_summary: "Push branch main".to_owned(),
        impacted_files: 2,
        impacted_symbols: 5,
        prompt_options: vec!["Approve".to_owned(), "Deny".to_owned()],
        risk_badge: "Non-Reversible".to_owned(),
        reversible: false,
    };
    assert_eq!(
        ApprovalVerifier::authorize_action(&guard, &card, None, true, false, now_ns),
        Err(MobileError::BiometricRequired)
    );

    guard.revoke_device([9u8; 16]);
    let assertion = BiometricAssertion {
        device_id: [9u8; 16],
        action_digest: [0u8; 32],
        expires_ns: now_ns + 30_000_000_000,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    assert_eq!(
        ApprovalVerifier::authorize_action(&guard, &card, Some(&assertion), true, false, now_ns),
        Err(MobileError::DeviceRevoked)
    );
}

#[test]
fn ver_surf_14_and_15_stylus_offline_and_tv_overscan_focus_denial() {
    let mut stylus = StylusQueue::new();
    let stroke = StylusStroke {
        stroke_id: 42,
        doc_ref: "doc-1".to_owned(),
        points: vec![StylusPoint {
            x_px: 10.0,
            y_px: 20.0,
            pressure: 0.5,
            tilt_x_deg: 0.0,
            tilt_y_deg: 0.0,
            timestamp_ns: 1,
        }],
    };
    assert!(stylus.push(stroke.clone()));
    assert!(!stylus.push(stroke));
    assert_eq!(stylus.drain().len(), 1);

    let mut tv = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::Uhd4k,
            overscan_margin_pct: 2, // Must clamp up to 5%.
        },
        3,
        2,
    );
    assert_eq!(tv.safe_area.overscan_margin_pct, 5);
    assert_eq!(tv.step(DpadDirection::Right), Ok(1));
    assert_eq!(tv.step(DpadDirection::Down), Ok(4));
    assert_eq!(
        tv.confirm_mutation(false),
        Err(MobileError::TvRemoteConfirmRejected)
    );
    assert!(tv.confirm_mutation(true).is_ok());
}

#[test]
fn ver_surf_24_mobile_approval_card_blast_radius_and_p256_receipt() {
    let incomplete = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "".to_owned(),
        impacted_files: 0,
        impacted_symbols: 0,
        prompt_options: Vec::new(),
        risk_badge: "High".to_owned(),
        reversible: false,
    };
    assert_eq!(
        ApprovalVerifier::validate_card(&incomplete),
        Err(MobileError::BlastRadiusMissing)
    );

    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
        .unwrap_or_else(|_| panic!("generate P-256 key"));
    let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
        .unwrap_or_else(|_| panic!("parse P-256 key"));

    let mut receipt = ApprovalReceipt {
        receipt_id: [1u8; 16],
        host_node_id: [2u8; 32],
        device_id: [3u8; 16],
        session_id: SessionId([4u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest([8u8; 32]),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: 9_000_000_000,
        signature: HardwareSig::EcdsaP256Der(Vec::new()),
    };
    let digest = approval_receipt_digest(&receipt);
    let sig = kp
        .sign(&rng, &digest)
        .unwrap_or_else(|_| panic!("sign receipt"));
    receipt.signature = HardwareSig::EcdsaP256Der(sig.as_ref().to_vec());

    let guard = PairingGuard::new();
    assert!(
        ApprovalVerifier::verify_receipt(&guard, &receipt, kp.public_key().as_ref(), 1_000).is_ok()
    );

    // Tampered signature must fail closed.
    let mut bad = receipt;
    bad.expires_ns = 9_000_000_001;
    assert_eq!(
        ApprovalVerifier::verify_receipt(&guard, &bad, kp.public_key().as_ref(), 1_000),
        Err(MobileError::InvalidSignature)
    );
}

#[test]
fn ver_surf_45_46_48_c_abi_8_symbols_lifecycle_and_n4_skew() {
    let header = include_str!("../include/srx_mobile.h");
    for sym in [
        "srx_abi_version",
        "srx_mobile_create",
        "srx_mobile_destroy",
        "srx_mobile_send_frame",
        "srx_mobile_poll_event",
        "srx_mobile_lifecycle",
        "srx_mobile_last_error",
        "srx_mobile_free_buf",
    ] {
        assert!(header.contains(sym), "missing symbol {sym} in srx_mobile.h");
    }

    assert_eq!(srx_abi_version(), SRX_MOBILE_ABI_VERSION);
    let handle = srx_mobile_create();
    assert_ne!(handle, 0);

    let req_bytes =
        postcard::to_allocvec(&MobileRequest::Ping).unwrap_or_else(|e| panic!("encode: {e}"));
    let mut out_ptr: *mut u8 = ptr::null_mut();
    let mut out_len: usize = 0;
    // SAFETY: `req_bytes` is a valid slice and output pointers are valid stack locals.
    #[allow(unsafe_code)]
    let rc = unsafe {
        srx_mobile_send_frame(
            handle,
            req_bytes.as_ptr(),
            req_bytes.len(),
            &mut out_ptr,
            &mut out_len,
        )
    };
    assert_eq!(rc, SRX_MOBILE_OK);
    // SAFETY: `out_ptr`/`out_len` were allocated by `srx_mobile_send_frame` and freed once below.
    #[allow(unsafe_code)]
    let resp: MobileResponse = unsafe {
        let slice = std::slice::from_raw_parts(out_ptr, out_len);
        let decoded = postcard::from_bytes(slice).unwrap_or_else(|e| panic!("decode: {e}"));
        srx_mobile_free_buf(out_ptr, out_len);
        decoded
    };
    assert_eq!(
        resp,
        MobileResponse::Pong {
            abi_version: SRX_MOBILE_ABI_VERSION
        }
    );

    assert_eq!(srx_mobile_lifecycle(handle, 2), SRX_MOBILE_OK);
    // SAFETY: Output pointers are valid stack locals.
    #[allow(unsafe_code)]
    let ev_rc = unsafe { srx_mobile_poll_event(handle, &mut out_ptr, &mut out_len) };
    assert_eq!(ev_rc, SRX_MOBILE_OK);
    // SAFETY: `out_ptr`/`out_len` were allocated by `srx_mobile_poll_event` and freed once below.
    #[allow(unsafe_code)]
    let ev: MobileEvent = unsafe {
        let slice = std::slice::from_raw_parts(out_ptr, out_len);
        let decoded = postcard::from_bytes(slice).unwrap_or_else(|e| panic!("decode ev: {e}"));
        srx_mobile_free_buf(out_ptr, out_len);
        decoded
    };
    assert_eq!(ev, MobileEvent::SuspendedCleanly);
    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);

    // N-4 skew matrix (VER-SURF-48).
    let v10 = ProtoVersion { major: 1, minor: 0 };
    let v12 = ProtoVersion { major: 1, minor: 2 };
    let v20 = ProtoVersion { major: 2, minor: 0 };
    assert_eq!(ApprovalVerifier::negotiate_n4(v12, v10, v10), Ok(v10));
    assert_eq!(
        ApprovalVerifier::negotiate_n4(v12, v20, v20),
        Err(MobileError::VersionMismatch)
    );
}

#[test]
fn ver_surf_52_56_61_push_box_echo_and_offline_drafts() {
    let sender = SigningKey::from_bytes(&[13u8; 32]);
    let aead_key = [17u8; 32];
    let mut push_box = EncryptedPushBox {
        version: 1,
        box_id: [1u8; 16],
        device_id: [2u8; 16],
        sender_node_id: sender.verifying_key().to_bytes(),
        sender_ephemeral_x25519: [0u8; 32],
        nonce: [3u8; 12],
        expires_ns: 9_000_000_000,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let mut aad = Vec::new();
    aad.push(push_box.version);
    aad.extend_from_slice(&push_box.box_id);
    aad.extend_from_slice(&push_box.sender_node_id);
    aad.extend_from_slice(&push_box.device_id);
    aad.extend_from_slice(&push_box.expires_ns.to_le_bytes());

    let mut plain = vec![PushEventKind::Clear as u8];
    plain.extend_from_slice(b"dismissed");
    let unbound =
        UnboundKey::new(&CHACHA20_POLY1305, &aead_key).unwrap_or_else(|_| panic!("unbound key"));
    let key = LessSafeKey::new(unbound);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(push_box.nonce),
        Aad::from(&aad),
        &mut plain,
    )
    .unwrap_or_else(|_| panic!("seal"));
    push_box.ciphertext = plain;
    let mut signed = aad;
    signed.extend_from_slice(&push_box.ciphertext);
    push_box.ed25519_sig = sender.sign(&signed).to_bytes();

    let mut decryptor = PushBoxDecryptor::new();
    let (kind, body) = decryptor
        .decrypt(&push_box, &aead_key)
        .unwrap_or_else(|e| panic!("decrypt: {e}"));
    assert_eq!(kind, PushEventKind::Clear);
    assert_eq!(body, b"dismissed");
    assert!(decryptor.is_dismissed(&push_box.box_id));

    let mut term = PredictiveTerminalState::default();
    term.push_speculative("ls");
    assert!(!term.reconcile_daemon_echo("ll"));
    assert_eq!(term.confirmed, "ll");
    assert!(term.speculative.is_empty());

    let mut drafts = OfflineDraftQueue::new();
    assert_eq!(
        drafts.enqueue(IdempotencyKey([1u8; 16]), "token ghp_secret123456", false),
        Err(MobileError::SecretBlocked)
    );
    assert_eq!(
        drafts.enqueue(IdempotencyKey([2u8; 16]), "run check", true),
        Ok(1)
    );
    assert_eq!(
        drafts.enqueue(IdempotencyKey([2u8; 16]), "run check", true),
        Ok(1)
    );
    let replayed = drafts.replay_once();
    assert_eq!(replayed.len(), 1);
    assert!(replayed[0].requires_approval);
    assert!(drafts.replay_once().is_empty());

    let guard = PairingGuard::new();
    let card = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "Deploy".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["Approve".to_owned()],
        risk_badge: "Non-Reversible".to_owned(),
        reversible: false,
    };
    assert_eq!(
        ApprovalVerifier::authorize_action(&guard, &card, None, false, false, 100),
        Err(MobileError::OfflineApprovalRequiresLiveNonce)
    );
    let _unused_change_id: Option<ChangeId> = None;
}

#[test]
fn mobile_hardening_receipt_decision_pairing_hints_replay_and_ffi_bounds() {
    // Decision field tampering invalidates P-256 signature.
    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
        .unwrap_or_else(|_| panic!("generate P-256 key"));
    let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
        .unwrap_or_else(|_| panic!("parse P-256 key"));
    let mut receipt = ApprovalReceipt {
        receipt_id: [1u8; 16],
        host_node_id: [2u8; 32],
        device_id: [3u8; 16],
        session_id: SessionId([4u8; 16]),
        request_id: [5u8; 16],
        challenge_nonce: [6u8; 32],
        card_display_digest: Sha256Digest([7u8; 32]),
        action_digest: ContentDigest([8u8; 32]),
        decision: ApprovalDecision::AllowForSession {
            grant_scope: "read".to_owned(),
            ttl_s: 60,
        },
        expires_ns: 9_000_000_000,
        signature: HardwareSig::EcdsaP256Der(Vec::new()),
    };
    let digest = approval_receipt_digest(&receipt);
    let sig = kp
        .sign(&rng, &digest)
        .unwrap_or_else(|_| panic!("sign receipt"));
    receipt.signature = HardwareSig::EcdsaP256Der(sig.as_ref().to_vec());
    let mut guard = PairingGuard::new();
    assert!(
        ApprovalVerifier::verify_receipt(&guard, &receipt, kp.public_key().as_ref(), 1_000).is_ok()
    );
    let mut flipped = receipt.clone();
    flipped.decision = ApprovalDecision::Deny;
    assert_eq!(
        ApprovalVerifier::verify_receipt(&guard, &flipped, kp.public_key().as_ref(), 1_000),
        Err(MobileError::InvalidSignature)
    );
    let mut extended = receipt;
    extended.decision = ApprovalDecision::AllowForSession {
        grant_scope: "read".to_owned(),
        ttl_s: 3600,
    };
    assert_eq!(
        ApprovalVerifier::verify_receipt(&guard, &extended, kp.public_key().as_ref(), 1_000),
        Err(MobileError::InvalidSignature)
    );

    // Tampering PairingTicket relay_hint fails signature verification.
    let host = SigningKey::from_bytes(&[12u8; 32]);
    let now_ns = 1_000_000_000i64;
    let mut ticket = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: host.verifying_key().to_bytes(),
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: Some("wss://relay.internal".to_owned()),
        nonce: [9u8; 32],
        expires_ns: now_ns + 60_000_000_000,
        host_sig: [0u8; 64],
    };
    ticket.host_sig = host.sign(&pairing_ticket_signing_bytes(&ticket)).to_bytes();
    let mut tampered = ticket;
    tampered.relay_hint = Some("wss://evil.example".to_owned());
    assert_eq!(
        guard.accept_ticket(&tampered, now_ns),
        Err(MobileError::InvalidSignature)
    );

    // Blank prompt_options and empty/zero signatures fail closed.
    let blank_opt = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "Push".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["   ".to_owned()],
        risk_badge: "High".to_owned(),
        reversible: false,
    };
    assert_eq!(
        ApprovalVerifier::validate_card(&blank_opt),
        Err(MobileError::BlastRadiusMissing)
    );
    let card = MobileApprovalCard {
        prompt_options: vec!["Approve".to_owned()],
        ..blank_opt
    };
    let empty_p256 = BiometricAssertion {
        device_id: [7u8; 16],
        action_digest: [0u8; 32],
        expires_ns: now_ns + 10_000_000_000,
        signature: HardwareSig::EcdsaP256Der(Vec::new()),
    };
    assert_eq!(
        ApprovalVerifier::authorize_action(&guard, &card, Some(&empty_p256), true, false, now_ns),
        Err(MobileError::InvalidSignature)
    );
    let zero_ed = BiometricAssertion {
        signature: HardwareSig::Ed25519([0u8; 64]),
        ..empty_p256
    };
    assert_eq!(
        ApprovalVerifier::authorize_action(&guard, &card, Some(&zero_ed), true, false, now_ns),
        Err(MobileError::InvalidSignature)
    );

    // PushBoxDecryptor rejects version != 1 and replayed dismissed box_id.
    let sender = SigningKey::from_bytes(&[13u8; 32]);
    let aead_key = [17u8; 32];
    let mut push_box = EncryptedPushBox {
        version: 2,
        box_id: [44u8; 16],
        device_id: [2u8; 16],
        sender_node_id: sender.verifying_key().to_bytes(),
        sender_ephemeral_x25519: [0u8; 32],
        nonce: [3u8; 12],
        expires_ns: 9_000_000_000,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let mut decryptor = PushBoxDecryptor::new();
    assert_eq!(
        decryptor.decrypt(&push_box, &aead_key),
        Err(MobileError::InvalidSignature)
    );
    push_box.version = 1;
    let mut aad = Vec::new();
    aad.push(push_box.version);
    aad.extend_from_slice(&push_box.box_id);
    aad.extend_from_slice(&push_box.sender_node_id);
    aad.extend_from_slice(&push_box.device_id);
    aad.extend_from_slice(&push_box.expires_ns.to_le_bytes());
    let mut plain = vec![PushEventKind::Clear as u8];
    plain.extend_from_slice(b"clear");
    let unbound =
        UnboundKey::new(&CHACHA20_POLY1305, &aead_key).unwrap_or_else(|_| panic!("unbound key"));
    let key = LessSafeKey::new(unbound);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(push_box.nonce),
        Aad::from(&aad),
        &mut plain,
    )
    .unwrap_or_else(|_| panic!("seal"));
    push_box.ciphertext = plain;
    let mut signed = aad;
    signed.extend_from_slice(&push_box.ciphertext);
    push_box.ed25519_sig = sender.sign(&signed).to_bytes();
    assert!(decryptor.decrypt(&push_box, &aead_key).is_ok());
    assert_eq!(
        decryptor.decrypt(&push_box, &aead_key),
        Err(MobileError::NonceReplayed)
    );

    // TV focus stepping never overflows on u8::MAX or panics on 0.
    let mut tv = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::P1080,
            overscan_margin_pct: 5,
        },
        255,
        255,
    );
    tv.focus_col = 255;
    tv.focus_row = 255;
    assert!(tv.step(DpadDirection::Right).is_ok());
    assert!(tv.step(DpadDirection::Down).is_ok());
    let mut tv_zero = TvFocusController::new(
        TvSafeArea {
            resolution: TvResolution::P1080,
            overscan_margin_pct: 5,
        },
        0,
        0,
    );
    assert!(tv_zero.step(DpadDirection::Right).is_ok());

    // FFI rejects oversize frames and zero-initializes output pointers on error.
    let handle = srx_mobile_create();
    let mut out_ptr: *mut u8 = std::ptr::dangling_mut::<u8>();
    let mut out_len: usize = 999;
    // SAFETY: Valid stack locals for output pointers; pointer unused when len rejected before slice creation.
    #[allow(unsafe_code)]
    let rc = unsafe {
        srx_mobile_send_frame(
            handle,
            [0u8; 1].as_ptr(),
            srx_mobile::ffi::MAX_FFI_FRAME_BYTES + 1,
            &mut out_ptr,
            &mut out_len,
        )
    };
    assert_eq!(rc, srx_mobile::SRX_MOBILE_ERR_INVALID_ARG);
    assert!(out_ptr.is_null());
    assert_eq!(out_len, 0);
    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);
}

#[test]
fn mobile_x25519_rfc7748_ring_interop_and_v2_push_box() -> Result<(), Box<dyn std::error::Error>> {
    use ring::agreement::{EphemeralPrivateKey, UnparsedPublicKey, X25519, agree_ephemeral};
    use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
    use srx_mobile::{
        DeviceX25519Key, MAX_PUSH_BOX_TTL_NS, StaticX25519Key, clear_event_signing_bytes_v2,
    };
    use srx_proto::{PUSH_V2_AEAD_INFO, PUSH_V2_SALT_DOMAIN, push_box_aad, push_box_signing_bytes};

    struct Len32;
    impl KeyType for Len32 {
        fn len(&self) -> usize {
            32
        }
    }

    // RFC 7748 §6.1 Alice / Bob DH vector.
    let alice_sk: [u8; 32] = [
        0x77, 0x07, 0x6d, 0x0a, 0x73, 0x18, 0xa5, 0x7d, 0x3c, 0x16, 0xc1, 0x72, 0x51, 0xb2, 0x66,
        0x45, 0xdf, 0x4c, 0x2f, 0x87, 0xeb, 0xc0, 0x99, 0x2a, 0xb1, 0x77, 0xfb, 0xa5, 0x1d, 0xb9,
        0x2c, 0x2a,
    ];
    let bob_sk: [u8; 32] = [
        0x5d, 0xab, 0x08, 0x7e, 0x62, 0x4a, 0x8a, 0x4b, 0x79, 0xe1, 0x7f, 0x8b, 0x83, 0x80, 0x0e,
        0xe6, 0x6f, 0x3b, 0xb1, 0x29, 0x26, 0x18, 0xb6, 0xfd, 0x1c, 0x2f, 0x8b, 0x27, 0xff, 0x88,
        0xe0, 0xeb,
    ];
    let expected_shared: [u8; 32] = [
        0x4a, 0x5d, 0x9d, 0x5b, 0xa4, 0xce, 0x2d, 0xe1, 0x72, 0x8e, 0x3b, 0xf4, 0x80, 0x35, 0x0f,
        0x25, 0xe0, 0x7e, 0x21, 0xc9, 0x47, 0xd1, 0x9e, 0x33, 0x76, 0xf0, 0x9b, 0x3c, 0x1e, 0x16,
        0x17, 0x42,
    ];
    let alice = StaticX25519Key::from_secret_bytes(alice_sk);
    let bob = StaticX25519Key::from_secret_bytes(bob_sk);
    assert_eq!(*alice.agree_x25519(&bob.public_key())?, expected_shared);
    assert_eq!(*bob.agree_x25519(&alice.public_key())?, expected_shared);

    // Low-order all-zero point rejected.
    assert_eq!(
        alice.agree_x25519(&[0u8; 32]),
        Err(MobileError::InvalidSignature)
    );

    // Live ring::agreement::X25519 cross-interop with PushBoxDecryptor::decrypt_x25519.
    let device_key = StaticX25519Key::generate()?;
    let device_pub = device_key.public_key();
    let sender = SigningKey::from_bytes(&[55u8; 32]);
    let sender_pk = sender.verifying_key().to_bytes();
    let device_id = [7u8; 16];
    let now_ns = 2_000_000_000i64;
    let rng = SystemRandom::new();

    let seal_v2 = |box_id: [u8; 16],
                   nonce: [u8; 12],
                   expires_ns: i64,
                   kind: PushEventKind,
                   payload: &[u8]|
     -> Result<EncryptedPushBox, Box<dyn std::error::Error>> {
        let ephem = EphemeralPrivateKey::generate(&X25519, &rng).map_err(|_| "keygen")?;
        let ephem_pub_bytes = ephem.compute_public_key().map_err(|_| "pub")?;
        let ephem_pub: [u8; 32] = ephem_pub_bytes.as_ref().try_into()?;
        let peer = UnparsedPublicKey::new(&X25519, &device_pub);
        let aead_key = agree_ephemeral(ephem, &peer, |ss| -> Result<[u8; 32], &'static str> {
            let mut salt_in = Vec::new();
            salt_in.extend_from_slice(PUSH_V2_SALT_DOMAIN);
            salt_in.extend_from_slice(&sender_pk);
            salt_in.extend_from_slice(&device_id);
            salt_in.extend_from_slice(&ephem_pub);
            salt_in.extend_from_slice(&box_id);
            salt_in.extend_from_slice(&nonce);
            let prk = Salt::new(HKDF_SHA256, &salt_in).extract(ss);
            let mut out = [0u8; 32];
            prk.expand(&[PUSH_V2_AEAD_INFO], Len32)
                .map_err(|_| "expand")?
                .fill(&mut out)
                .map_err(|_| "fill")?;
            Ok(out)
        })
        .map_err(|_| "agree")??;
        let mut pb = EncryptedPushBox {
            version: 2,
            box_id,
            device_id,
            sender_node_id: sender_pk,
            sender_ephemeral_x25519: ephem_pub,
            nonce,
            expires_ns,
            ciphertext: Vec::new(),
            ed25519_sig: [0u8; 64],
        };
        let aad = push_box_aad(&pb);
        let mut plain = vec![kind as u8];
        plain.extend_from_slice(payload);
        let key = LessSafeKey::new(
            UnboundKey::new(&CHACHA20_POLY1305, &aead_key).map_err(|_| "unbound")?,
        );
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&aad),
            &mut plain,
        )
        .map_err(|_| "seal")?;
        pb.ciphertext = plain;
        pb.ed25519_sig = sender.sign(&push_box_signing_bytes(&pb)).to_bytes();
        Ok(pb)
    };

    let mut dec = PushBoxDecryptor::new();
    let target_box = [0xAA; 16];
    let msg_box = seal_v2(
        target_box,
        [1u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Permission,
        b"approve?",
    )?;
    let (kind, body) = dec.decrypt_x25519(&msg_box, &device_key, &sender_pk, device_id, now_ns)?;
    assert_eq!(kind, PushEventKind::Permission);
    assert_eq!(body, b"approve?");
    assert_eq!(
        dec.decrypt_x25519(&msg_box, &device_key, &sender_pk, device_id, now_ns + 1),
        Err(MobileError::NonceReplayed)
    );

    // v2 Clear dismisses target_box_id.
    let clear_box = seal_v2(
        [0xBB; 16],
        [2u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Clear,
        &target_box,
    )?;
    dec.decrypt_x25519(&clear_box, &device_key, &sender_pk, device_id, now_ns)?;
    assert!(dec.is_dismissed(&target_box));

    // Excessive TTL rejected.
    let long_box = seal_v2(
        [0xCC; 16],
        [3u8; 12],
        now_ns + MAX_PUSH_BOX_TTL_NS + 1,
        PushEventKind::Turn,
        b"late",
    )?;
    assert_eq!(
        dec.decrypt_x25519(&long_box, &device_key, &sender_pk, device_id, now_ns),
        Err(MobileError::PairingExpired)
    );

    // apply_signed_clear verifies v2 signature and marks dismissed.
    let clear_id = [0xDD; 16];
    let clear_exp = now_ns + 60_000_000_000;
    let clear_sig = sender
        .sign(&clear_event_signing_bytes_v2(
            &clear_id, &sender_pk, clear_exp,
        ))
        .to_bytes();
    dec.apply_signed_clear(
        clear_id, &sender_pk, &sender_pk, clear_exp, &clear_sig, now_ns,
    )?;
    assert!(dec.is_dismissed(&clear_id));

    // PushEventKind::Plugin = 4 approval card fits under 2,600 B wire ceiling and rejects BiDi/oversize.
    let card = srx_mobile::PluginPushApprovalCard {
        request_id: [0x42; 16],
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "ab".repeat(32)),
        license_spdx: "Apache-2.0".to_owned(),
        trust_rank: srx_proto::TrustRank::VerifiedArtifact,
        crl_state: srx_proto::PluginCrlState::Fresh,
        bucket_summary: vec![
            "Files: read-only workspace".to_owned(),
            "UI: UiSlotTree status chip".to_owned(),
        ],
        expires_ns: now_ns + 60_000_000_000,
    };
    let encoded_card = srx_mobile::encode_plugin_push_payload(&card)?;
    assert!(encoded_card.len() <= srx_mobile::MAX_PLUGIN_PUSH_PAYLOAD_BYTES);
    let plugin_box = seal_v2(
        [0xEE; 16],
        [4u8; 12],
        now_ns + 60_000_000_000,
        PushEventKind::Plugin,
        &encoded_card,
    )?;
    assert!(postcard::to_allocvec(&plugin_box)?.len() <= srx_mobile::MAX_PUSH_BOX_BYTES);
    let (p_kind, p_body) =
        dec.decrypt_x25519(&plugin_box, &device_key, &sender_pk, device_id, now_ns)?;
    assert_eq!(p_kind, PushEventKind::Plugin);
    let decoded_card = PushBoxDecryptor::decode_plugin_approval_payload(&p_body)?;
    assert_eq!(decoded_card, card);

    let mut bidi_card = card;
    bidi_card.plugin_id = "acme/\u{202E}evil".to_owned();
    assert!(srx_mobile::encode_plugin_push_payload(&bidi_card).is_err());
    assert!(matches!(
        PushBoxDecryptor::decode_plugin_approval_payload(&vec![
            0u8;
            srx_mobile::MAX_PLUGIN_PUSH_PAYLOAD_BYTES
                + 1
        ]),
        Err(MobileError::PushBoxTooLarge { .. })
    ));

    dec.clear_sensitive();
    assert!(!dec.is_dismissed(&clear_id));
    Ok(())
}

#[test]
fn mobile_echo_draft_encryption_context_receipt_and_ffi_trailing()
-> Result<(), Box<dyn std::error::Error>> {
    // Partial-prefix predictive echo and echo suppression.
    let mut term = PredictiveTerminalState::default();
    term.push_speculative("cargo");
    assert!(term.reconcile_daemon_echo("car"));
    assert_eq!(term.confirmed, "car");
    assert_eq!(term.speculative, "go");
    assert!(!term.reconcile_daemon_echo("x"));
    assert!(term.speculative.is_empty());
    term.echo_suppressed = true;
    term.push_speculative("secret");
    assert!(term.speculative.is_empty());

    // Obfuscated secret blocked (ANSI escape + zero-width space inside ghp_ token).
    let mut drafts = OfflineDraftQueue::new();
    let obf = "ghp_\x1b[31m\u{200B}secret1234567890";
    assert_eq!(
        drafts.enqueue(IdempotencyKey([1u8; 16]), obf, false),
        Err(MobileError::SecretBlocked)
    );
    drafts.enqueue(IdempotencyKey([2u8; 16]), "safe note", true)?;
    let key = [0x33u8; 32];
    let sealed = drafts.seal_encrypted_drafts(&key)?;
    let mut reopened = OfflineDraftQueue::new();
    assert_eq!(reopened.open_encrypted_drafts(&sealed, &key)?, 1);
    let mut tampered = sealed.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xFF;
    assert_eq!(
        reopened.open_encrypted_drafts(&tampered, &key),
        Err(MobileError::InvalidSignature)
    );
    let replayed = reopened.replay_once();
    assert_eq!(replayed.len(), 1);
    assert!(replayed[0].requires_approval);

    // PairingGuard rejects zero nonce, TV kiosk Operator, and hint leaks.
    let mut guard = PairingGuard::new();
    let host = SigningKey::from_bytes(&[61u8; 32]);
    let now_ns = 1_000_000_000i64;
    let mut zero_t = PairingTicket {
        ticket_id: [1u8; 16],
        host_node_id: host.verifying_key().to_bytes(),
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        lan_hint: None,
        relay_hint: None,
        nonce: [0u8; 32],
        expires_ns: now_ns + 60_000_000_000,
        host_sig: [0u8; 64],
    };
    zero_t.host_sig = host.sign(&pairing_ticket_signing_bytes(&zero_t)).to_bytes();
    assert_eq!(
        guard.accept_ticket(&zero_t, now_ns),
        Err(MobileError::InvalidSignature)
    );
    let mut tv_t = PairingTicket {
        intended_surface: SurfaceKind::TvKiosk,
        max_role: PeerRole::Operator,
        nonce: [2u8; 32],
        ..zero_t.clone()
    };
    tv_t.host_sig = host.sign(&pairing_ticket_signing_bytes(&tv_t)).to_bytes();
    assert_eq!(
        guard.accept_ticket(&tv_t, now_ns),
        Err(MobileError::TvRemoteConfirmRejected)
    );
    let mut leak_t = PairingTicket {
        intended_surface: SurfaceKind::Mobile,
        max_role: PeerRole::Operator,
        nonce: [0xCD; 32],
        lan_hint: Some(format!("https://host/{}", "cd".repeat(32))),
        ..zero_t
    };
    leak_t.host_sig = host.sign(&pairing_ticket_signing_bytes(&leak_t)).to_bytes();
    assert_eq!(
        guard.accept_ticket(&leak_t, now_ns),
        Err(MobileError::SecretBlocked)
    );

    // authorize_receipt_verified context binding and decision checks.
    let dev = SigningKey::from_bytes(&[62u8; 32]);
    let dev_pk = dev.verifying_key().to_bytes();
    let card = MobileApprovalCard {
        request_id: [1u8; 16],
        scope_summary: "Release tag".to_owned(),
        impacted_files: 1,
        impacted_symbols: 1,
        prompt_options: vec!["Approve".to_owned(), "Deny".to_owned()],
        risk_badge: "Non-Reversible".to_owned(),
        reversible: false,
    };
    let host_id = [2u8; 32];
    let sess = SessionId([4u8; 16]);
    let card_dig = Sha256Digest([7u8; 32]);
    let act_dig = ContentDigest([8u8; 32]);
    let ch = [6u8; 32];
    let mut receipt = ApprovalReceipt {
        receipt_id: [9u8; 16],
        host_node_id: host_id,
        device_id: [3u8; 16],
        session_id: sess,
        request_id: card.request_id,
        challenge_nonce: ch,
        card_display_digest: card_dig,
        action_digest: act_dig,
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: now_ns + 30_000_000_000,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    receipt.signature =
        HardwareSig::Ed25519(dev.sign(&approval_receipt_digest(&receipt)).to_bytes());
    assert_eq!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard,
            &card,
            &receipt,
            &dev_pk,
            &[99u8; 32],
            sess,
            card_dig,
            act_dig,
            &ch,
            true,
            false,
            now_ns,
        ),
        Err(MobileError::InvalidSignature)
    );
    ApprovalVerifier::authorize_receipt_verified(
        &mut guard, &card, &receipt, &dev_pk, &host_id, sess, card_dig, act_dig, &ch, true, false,
        now_ns,
    )?;
    assert_eq!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard, &card, &receipt, &dev_pk, &host_id, sess, card_dig, act_dig, &ch, true,
            false, now_ns,
        ),
        Err(MobileError::NonceReplayed)
    );

    // FFI rejects trailing bytes and SuspendNow clears last_error.
    let handle = srx_mobile_create();
    let mut frame = postcard::to_allocvec(&MobileRequest::Ping)?;
    frame.push(0x99);
    let mut out_ptr: *mut u8 = ptr::null_mut();
    let mut out_len: usize = 0;
    // SAFETY: Valid input slice and stack output pointers.
    #[allow(unsafe_code)]
    let rc = unsafe {
        srx_mobile_send_frame(
            handle,
            frame.as_ptr(),
            frame.len(),
            &mut out_ptr,
            &mut out_len,
        )
    };
    assert_eq!(rc, srx_mobile::SRX_MOBILE_ERR_DECODE);
    assert_eq!(srx_mobile_lifecycle(handle, 2), SRX_MOBILE_OK);
    // SAFETY: Valid stack output pointers.
    #[allow(unsafe_code)]
    let err_rc = unsafe { srx_mobile::srx_mobile_last_error(handle, &mut out_ptr, &mut out_len) };
    assert_eq!(err_rc, SRX_MOBILE_OK);
    assert!(out_ptr.is_null());
    assert_eq!(out_len, 0);
    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);

    // Wave 2 regressions: unterminated OSC and soft-hyphen secret obfuscation.
    let mut obf_drafts = OfflineDraftQueue::new();
    assert_eq!(
        obf_drafts.enqueue(
            IdempotencyKey([10u8; 16]),
            "\x1b]0;ghp_\u{200B}secret1234567890",
            false,
        ),
        Err(MobileError::SecretBlocked)
    );
    assert_eq!(
        obf_drafts.enqueue(
            IdempotencyKey([11u8; 16]),
            "ghp_\u{00AD}secret1234567890",
            false,
        ),
        Err(MobileError::SecretBlocked)
    );

    // Wave 2 regression: open_encrypted_drafts is atomic when a later draft holds a secret.
    {
        use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
        use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
        struct Len32;
        impl KeyType for Len32 {
            fn len(&self) -> usize {
                32
            }
        }
        let store_key = [0x44u8; 32];
        let salt = [0x11u8; 16];
        let nonce = [0x22u8; 12];
        let mut header = [0u8; 33];
        header[0..4].copy_from_slice(b"SRXD");
        header[4] = 1;
        header[5..21].copy_from_slice(&salt);
        header[21..33].copy_from_slice(&nonce);
        let prk = Salt::new(HKDF_SHA256, &salt).extract(&store_key);
        let mut subkey = [0u8; 32];
        prk.expand(&[b"srx.draft.v1".as_slice()], Len32)
            .map_err(|_| "expand")?
            .fill(&mut subkey)
            .map_err(|_| "fill")?;
        let bad_vec = vec![
            srx_mobile::OfflineDraft {
                idempotency_key: IdempotencyKey([20u8; 16]),
                body: "clean first".to_owned(),
                requires_approval: false,
                target_vault_id: None,
                target_rel_path: None,
                capture_utc_date: None,
            },
            srx_mobile::OfflineDraft {
                idempotency_key: IdempotencyKey([21u8; 16]),
                body: "ghp_secret1234567890".to_owned(),
                requires_approval: false,
                target_vault_id: None,
                target_rel_path: None,
                capture_utc_date: None,
            },
        ];
        let mut pt = postcard::to_allocvec(&bad_vec)?;
        let k =
            LessSafeKey::new(UnboundKey::new(&CHACHA20_POLY1305, &subkey).map_err(|_| "unbound")?);
        k.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&header),
            &mut pt,
        )
        .map_err(|_| "seal")?;
        let mut blob = header.to_vec();
        blob.extend_from_slice(&pt);
        assert_eq!(
            obf_drafts.open_encrypted_drafts(&blob, &store_key),
            Err(MobileError::SecretBlocked)
        );
        assert!(obf_drafts.replay_once().is_empty());
    }

    // Wave 2 regression: authorize_receipt_verified rejects zero challenge and invalid decisions.
    let mut rev_card = card.clone();
    rev_card.reversible = true;
    assert_eq!(
        ApprovalVerifier::authorize_receipt_verified(
            &mut guard, &rev_card, &receipt, &dev_pk, &host_id, sess, card_dig, act_dig,
            &[0u8; 32], true, false, now_ns,
        ),
        Err(MobileError::InvalidSignature)
    );
    for bad_decision in [
        ApprovalDecision::SelectOption { option_idx: 9 },
        ApprovalDecision::AllowForSession {
            grant_scope: "   ".to_owned(),
            ttl_s: 60,
        },
        ApprovalDecision::AllowForSession {
            grant_scope: "read".to_owned(),
            ttl_s: 0,
        },
    ] {
        let mut bad_r = receipt.clone();
        bad_r.receipt_id = [12u8; 16];
        bad_r.decision = bad_decision;
        bad_r.signature =
            HardwareSig::Ed25519(dev.sign(&approval_receipt_digest(&bad_r)).to_bytes());
        assert_eq!(
            ApprovalVerifier::authorize_receipt_verified(
                &mut guard, &rev_card, &bad_r, &dev_pk, &host_id, sess, card_dig, act_dig, &ch,
                true, false, now_ns,
            ),
            Err(MobileError::BlastRadiusMissing)
        );
    }

    // Wave 2 regression: apply_signed_clear does not shorten an existing longer tombstone.
    let mut dec = PushBoxDecryptor::new();
    let long_id = [0xEE; 16];
    let long_exp = now_ns + 120_000_000_000;
    let short_exp = now_ns + 1_000;
    let long_sig = dev
        .sign(&srx_mobile::clear_event_signing_bytes_v2(
            &long_id, &dev_pk, long_exp,
        ))
        .to_bytes();
    let short_sig = dev
        .sign(&srx_mobile::clear_event_signing_bytes_v2(
            &long_id, &dev_pk, short_exp,
        ))
        .to_bytes();
    dec.apply_signed_clear(long_id, &dev_pk, &dev_pk, long_exp, &long_sig, now_ns)?;
    dec.apply_signed_clear(long_id, &dev_pk, &dev_pk, short_exp, &short_sig, now_ns)?;
    let check_box = EncryptedPushBox {
        version: 2,
        box_id: long_id,
        device_id: [1u8; 16],
        sender_node_id: dev_pk,
        sender_ephemeral_x25519: [1u8; 32],
        nonce: [1u8; 12],
        expires_ns: long_exp,
        ciphertext: vec![0u8; 20],
        ed25519_sig: [0u8; 64],
    };
    let dev_x = srx_mobile::StaticX25519Key::from_secret_bytes([7u8; 32]);
    assert_eq!(
        dec.decrypt_x25519(&check_box, &dev_x, &dev_pk, [1u8; 16], short_exp + 10),
        Err(MobileError::NonceReplayed)
    );

    // QueueOfflineDraft rejected while session is in SuspendNow phase.
    let susp_handle = srx_mobile_create();
    assert_eq!(srx_mobile_lifecycle(susp_handle, 2), SRX_MOBILE_OK);
    let draft_req = postcard::to_allocvec(&MobileRequest::QueueOfflineDraft {
        idempotency_key: IdempotencyKey([55u8; 16]),
        body: "draft while suspended".to_owned(),
        requires_approval: false,
    })?;
    let mut s_out_ptr: *mut u8 = ptr::null_mut();
    let mut s_out_len: usize = 0;
    // SAFETY: Valid input slice and distinct stack output pointers.
    #[allow(unsafe_code)]
    let susp_rc = unsafe {
        srx_mobile_send_frame(
            susp_handle,
            draft_req.as_ptr(),
            draft_req.len(),
            &mut s_out_ptr,
            &mut s_out_len,
        )
    };
    assert_eq!(susp_rc, srx_mobile::SRX_MOBILE_ERR_INTERNAL);
    assert!(s_out_ptr.is_null());
    assert_eq!(s_out_len, 0);
    assert_eq!(srx_mobile_destroy(susp_handle), SRX_MOBILE_OK);
    Ok(())
}

#[test]
fn mobile_plugin_approval_requires_biometric_and_rejects_tv_voice_expired_and_revoked()
-> Result<(), Box<dyn std::error::Error>> {
    let now_ns = 1_800_000_000_000_000_000i64;
    let card = srx_mobile::PluginPushApprovalCard {
        request_id: [0x51; 16],
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "ab".repeat(32)),
        license_spdx: "Apache-2.0".to_owned(),
        trust_rank: srx_proto::TrustRank::VerifiedArtifact,
        crl_state: srx_proto::PluginCrlState::Fresh,
        bucket_summary: vec![
            "Files: read-only workspace".to_owned(),
            "UI: UiSlotTree status chip".to_owned(),
        ],
        expires_ns: now_ns + 60_000_000_000,
    };
    let repo_hex = "cd".repeat(32);
    let cap_sha = format!("sha256:{}", "ef".repeat(32));
    let device_key = SigningKey::from_bytes(&[0x61u8; 32]);
    let device_pk = device_key.verifying_key().to_bytes();
    let device_id = [0x62u8; 16];
    let action_digest =
        srx_mobile::plugin_approval_action_digest(&card, &repo_hex, &cap_sha, Some("pin-ed25519"));
    let mut assertion = BiometricAssertion {
        device_id,
        action_digest,
        expires_ns: card.expires_ns,
        signature: HardwareSig::Ed25519([0u8; 64]),
    };
    let sig_bytes = device_key
        .sign(&srx_mobile::biometric_assertion_digest(&assertion))
        .to_bytes();
    assertion.signature = HardwareSig::Ed25519(sig_bytes);

    let mut pairing = PairingGuard::new();

    for surface in [SurfaceKind::Mobile, SurfaceKind::Tablet] {
        let req = ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            surface,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        )?;
        assert_eq!(req.repo_root_hash_hex, repo_hex);
        assert_eq!(req.plugin_id, card.plugin_id);
        assert_eq!(req.bundle_cas_digest, card.bundle_cas_digest);
        assert_eq!(req.capability_set_sha256, cap_sha);
        assert_eq!(req.signer_key_pin.as_deref(), Some("pin-ed25519"));
        assert_eq!(req.approval_surface, surface);
        assert_eq!(req.approved_by, "alice");
        assert_eq!(req.principal_kind, "User");
    }

    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::TvKiosk,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::TvRemoteConfirmRejected)
    );
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            true,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::BiometricRequired)
    );
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            false,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::OfflineApprovalRequiresLiveNonce)
    );
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            true,
            "alice",
            None,
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::BiometricRequired)
    );
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            card.expires_ns,
        ),
        Err(MobileError::PairingExpired)
    );

    let mut empty_bucket_card = card.clone();
    empty_bucket_card.bucket_summary.clear();
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &empty_bucket_card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::BlastRadiusMissing)
    );

    let tampered_repo_hex = "99".repeat(32);
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &tampered_repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::InvalidSignature)
    );

    pairing.revoke_device(device_id);
    assert_eq!(
        ApprovalVerifier::authorize_plugin_approval(
            &pairing,
            &card,
            &repo_hex,
            &cap_sha,
            Some("pin-ed25519"),
            SurfaceKind::Mobile,
            false,
            true,
            "alice",
            Some(&assertion),
            Some(&device_pk),
            now_ns,
        ),
        Err(MobileError::DeviceRevoked)
    );

    // FFI DecryptPushBox formats PushEventKind::Plugin with a structured safe preview.
    let sender = SigningKey::from_bytes(&[0x71u8; 32]);
    let sender_pk = sender.verifying_key().to_bytes();
    let eph = srx_mobile::StaticX25519Key::from_secret_bytes([0x72u8; 32]);
    let recipient_secret = [0x73u8; 32];
    let recipient = srx_mobile::StaticX25519Key::from_secret_bytes(recipient_secret);
    let (eph_pub, recipient_pub, shared) = {
        use srx_mobile::DeviceX25519Key;
        let eph_pub = eph.public_key();
        let recipient_pub = recipient.public_key();
        let shared = eph.agree_x25519(&recipient_pub)?;
        (eph_pub, recipient_pub, shared)
    };
    let _ = recipient_pub;
    let box_id = [0x74u8; 16];
    let nonce = [0x75u8; 12];
    let mut salt_input = Vec::new();
    salt_input.extend_from_slice(srx_proto::PUSH_V2_SALT_DOMAIN);
    salt_input.extend_from_slice(&sender_pk);
    salt_input.extend_from_slice(&device_id);
    salt_input.extend_from_slice(&eph_pub);
    salt_input.extend_from_slice(&box_id);
    salt_input.extend_from_slice(&nonce);
    let salt = ring::hkdf::Salt::new(ring::hkdf::HKDF_SHA256, &salt_input);
    let prk = salt.extract(shared.as_ref());
    struct KeyLen(usize);
    impl ring::hkdf::KeyType for KeyLen {
        fn len(&self) -> usize {
            self.0
        }
    }
    let mut aead_key = [0u8; 32];
    prk.expand(&[srx_proto::PUSH_V2_AEAD_INFO], KeyLen(32))
        .map_err(|_| "hkdf expand failed")?
        .fill(&mut aead_key)
        .map_err(|_| "hkdf fill failed")?;
    let mut push_box = EncryptedPushBox {
        version: 2,
        box_id,
        device_id,
        sender_node_id: sender_pk,
        sender_ephemeral_x25519: eph_pub,
        nonce,
        expires_ns: card.expires_ns,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let aad = srx_proto::push_box_aad(&push_box);
    let mut plain = vec![PushEventKind::Plugin as u8];
    plain.extend_from_slice(&srx_mobile::encode_plugin_push_payload(&card)?);
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, &aead_key).map_err(|_| "unbound key")?;
    LessSafeKey::new(unbound)
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&aad),
            &mut plain,
        )
        .map_err(|_| "seal failed")?;
    push_box.ciphertext = plain;
    push_box.ed25519_sig = sender
        .sign(&srx_proto::push_box_signing_bytes(&push_box))
        .to_bytes();
    let sealed_box = postcard::to_allocvec(&push_box)?;

    let handle = srx_mobile_create();
    let req_bytes = postcard::to_allocvec(&MobileRequest::DecryptPushBox {
        sealed_box,
        recipient_secret_key: recipient_secret,
        expected_sender_node_id: sender_pk,
        expected_device_id: device_id,
        now_ns,
    })?;
    let mut out_ptr: *mut u8 = ptr::null_mut();
    let mut out_len: usize = 0;
    // SAFETY: Valid input slice and distinct stack output pointers.
    #[allow(unsafe_code)]
    let rc = unsafe {
        srx_mobile_send_frame(
            handle,
            req_bytes.as_ptr(),
            req_bytes.len(),
            &mut out_ptr,
            &mut out_len,
        )
    };
    assert_eq!(rc, SRX_MOBILE_OK);
    // SAFETY: `out_ptr` is valid for `out_len` bytes when `rc == SRX_MOBILE_OK`.
    #[allow(unsafe_code)]
    let resp_bytes = unsafe {
        let slice = std::slice::from_raw_parts(out_ptr, out_len).to_vec();
        srx_mobile_free_buf(out_ptr, out_len);
        slice
    };
    assert_eq!(srx_mobile_destroy(handle), SRX_MOBILE_OK);

    let resp: MobileResponse = postcard::from_bytes(&resp_bytes)?;
    match resp {
        MobileResponse::DecryptedPushSummary {
            kind,
            bytes,
            safe_preview,
        } => {
            assert_eq!(kind, PushEventKind::Plugin as u8);
            assert!(bytes > 0);
            assert_eq!(safe_preview, "plugin:acme/lint (Apache-2.0)");
        }
        other => panic!("unexpected response: {other:?}"),
    }
    Ok(())
}

#[test]
fn push_box_decryptor_accepts_v2_identity_sync_wakeup_and_rejects_replay_and_secret_leak()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::{Signer, SigningKey};
    use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
    use ring::agreement::{EphemeralPrivateKey, UnparsedPublicKey, X25519, agree_ephemeral};
    use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
    use ring::rand::SystemRandom;
    use srx_mobile::DeviceX25519Key;
    use srx_proto::{PUSH_V2_AEAD_INFO, PUSH_V2_SALT_DOMAIN, push_box_aad, push_box_signing_bytes};

    struct Len32;
    impl KeyType for Len32 {
        fn len(&self) -> usize {
            32
        }
    }

    let device_key = srx_mobile::StaticX25519Key::generate()?;
    let device_pub = device_key.public_key();
    let sender = SigningKey::from_bytes(&[0x66u8; 32]);
    let sender_pk = sender.verifying_key().to_bytes();
    let device_id = [0x17u8; 16];
    let box_id = [0x29u8; 16];
    let nonce = [0x3Au8; 12];
    let now_ns = 3_000_000_000i64;
    let expires_ns = now_ns + 60_000_000_000;
    let wakeup_ptr = b"mailbox:box-01a2-epoch-2";

    let rng = SystemRandom::new();
    let ephem = EphemeralPrivateKey::generate(&X25519, &rng).map_err(|_| "keygen")?;
    let ephem_pub_bytes = ephem.compute_public_key().map_err(|_| "pub")?;
    let ephem_pub: [u8; 32] = ephem_pub_bytes.as_ref().try_into()?;
    let peer = UnparsedPublicKey::new(&X25519, &device_pub);
    let aead_key = agree_ephemeral(ephem, &peer, |ss| -> Result<[u8; 32], &'static str> {
        let mut salt_in = Vec::new();
        salt_in.extend_from_slice(PUSH_V2_SALT_DOMAIN);
        salt_in.extend_from_slice(&sender_pk);
        salt_in.extend_from_slice(&device_id);
        salt_in.extend_from_slice(&ephem_pub);
        salt_in.extend_from_slice(&box_id);
        salt_in.extend_from_slice(&nonce);
        let prk = Salt::new(HKDF_SHA256, &salt_in).extract(ss);
        let mut out = [0u8; 32];
        prk.expand(&[PUSH_V2_AEAD_INFO], Len32)
            .map_err(|_| "expand")?
            .fill(&mut out)
            .map_err(|_| "fill")?;
        Ok(out)
    })
    .map_err(|_| "agree")??;

    let mut pb = EncryptedPushBox {
        version: 2,
        box_id,
        device_id,
        sender_node_id: sender_pk,
        sender_ephemeral_x25519: ephem_pub,
        nonce,
        expires_ns,
        ciphertext: Vec::new(),
        ed25519_sig: [0u8; 64],
    };
    let aad = push_box_aad(&pb);
    let mut plain = vec![PushEventKind::IdentitySync as u8];
    plain.extend_from_slice(wakeup_ptr);
    let key =
        LessSafeKey::new(UnboundKey::new(&CHACHA20_POLY1305, &aead_key).map_err(|_| "unbound")?);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::from(&aad),
        &mut plain,
    )
    .map_err(|_| "seal")?;
    pb.ciphertext = plain;
    pb.ed25519_sig = sender.sign(&push_box_signing_bytes(&pb)).to_bytes();

    assert!(postcard::to_allocvec(&pb)?.len() <= srx_mobile::MAX_PUSH_BOX_BYTES);

    let mut dec = PushBoxDecryptor::new();
    let (kind, payload) = dec.decrypt_x25519(&pb, &device_key, &sender_pk, device_id, now_ns)?;
    assert_eq!(kind, PushEventKind::IdentitySync);
    assert_eq!(
        PushBoxDecryptor::decode_identity_sync_wakeup(&payload)?,
        "mailbox:box-01a2-epoch-2"
    );

    // Replay of the same box_id is rejected.
    assert_eq!(
        dec.decrypt_x25519(&pb, &device_key, &sender_pk, device_id, now_ns + 1),
        Err(MobileError::NonceReplayed)
    );

    // Secret leaks, empty payloads, control/BiDi chars, and oversized payloads are rejected.
    assert!(PushBoxDecryptor::decode_identity_sync_wakeup(b"").is_err());
    assert!(PushBoxDecryptor::decode_identity_sync_wakeup(b"SRX-RK1-LEAK").is_err());
    assert!(PushBoxDecryptor::decode_identity_sync_wakeup(b"bad\nline").is_err());
    assert!(PushBoxDecryptor::decode_identity_sync_wakeup("ok\u{202E}bidi".as_bytes()).is_err());
    assert!(PushBoxDecryptor::decode_identity_sync_wakeup(&vec![b'x'; 513]).is_err());
    Ok(())
}
