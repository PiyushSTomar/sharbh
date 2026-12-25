#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use srx_collab::bencode::{
    Bep52FileEntry, decode_bencode, encode_bencode, encode_bep52_torrent_v2, parse_bep52_torrent,
    validate_file_list_collisions, validate_torrent_rel_path,
};
use srx_collab::{
    BlobManifestFileRow, CollabDb, HaveBlobRateLimiter, MAX_HAVE_BLOB_PER_MIN,
    blob_manifest_signing_jcs, check_v2_peer_wire_support, encode_blob_pointer_toml,
    parse_blob_pointer_toml, sanitize_url_for_audit, sign_blob_pointer_manifest,
    verify_blob_pointer_manifest,
};
use srx_proto::{
    BLOB_POINTER_SCHEMA_VERSION, BlobArtifactKind, BlobDigestSet, BlobError, BlobHints,
    BlobPointerManifest, MIN_BLOB_PIECE_LENGTH,
};
use std::collections::BTreeMap;

fn sample_manifest() -> BlobPointerManifest {
    BlobPointerManifest {
        schema_version: BLOB_POINTER_SCHEMA_VERSION,
        name: "eval-corpus".to_owned(),
        private: true,
        total_bytes: 32_768,
        piece_length: MIN_BLOB_PIECE_LENGTH,
        file_count: 1,
        artifact_kind: BlobArtifactKind::Dataset,
        digests: BlobDigestSet {
            btmh_sha256: "a".repeat(64),
            iroh_blake3: "b".repeat(64),
            btih_sha1: None,
            file_sha256: None,
        },
        torrent_meta_blake3: Some("c".repeat(64)),
        hints: BlobHints::default(),
        sshsig: None,
    }
}

#[test]
fn bencode_rejects_bad_order_leading_zeros_and_deep_nesting() {
    assert!(decode_bencode(b"i01e").is_err());
    assert!(decode_bencode(b"i-0e").is_err());
    assert!(decode_bencode(b"d1:bi1e1:ai2ee").is_err());
    assert!(decode_bencode(b"d1:ai1e1:ai2ee").is_err());
    let mut deep = vec![b'l'; 40];
    deep.extend(vec![b'e'; 40]);
    assert!(decode_bencode(&deep).is_err());
    let ok = decode_bencode(b"d1:ai1e1:bi2ee").unwrap_or_else(|e| panic!("decode: {e}"));
    assert_eq!(encode_bencode(&ok), b"d1:ai1e1:bi2ee");
}

#[test]
fn bep52_round_trip_path_guards_and_bep47_reject() {
    let files = vec![
        Bep52FileEntry {
            rel_path: "data/train.bin".to_owned(),
            byte_len: 16_384,
            pieces_root: Some([0x11u8; 32]),
        },
        Bep52FileEntry {
            rel_path: "data/val.bin".to_owned(),
            byte_len: 16_384,
            pieces_root: Some([0x22u8; 32]),
        },
    ];
    let bytes1 = encode_bep52_torrent_v2("eval-corpus", true, 16_384, &files, &BTreeMap::new())
        .unwrap_or_else(|e| panic!("encode 1: {e}"));
    let bytes2 = encode_bep52_torrent_v2("eval-corpus", true, 16_384, &files, &BTreeMap::new())
        .unwrap_or_else(|e| panic!("encode 2: {e}"));
    assert_eq!(bytes1, bytes2);

    let parsed = parse_bep52_torrent(&bytes1).unwrap_or_else(|e| panic!("parse: {e}"));
    assert!(parsed.private);
    assert_eq!(parsed.files.len(), 2);
    assert_eq!(parsed.total_bytes, 32_768);
    assert!(parsed.btih_sha1.is_none());

    for bad in ["../escape", "/abs", "a\\b", "a:ads", "CON.txt", "trail."] {
        assert!(
            validate_torrent_rel_path(bad).is_err(),
            "expected {bad} rejected"
        );
    }
    let case_clash = vec![
        Bep52FileEntry {
            rel_path: "Readme.md".to_owned(),
            byte_len: 1,
            pieces_root: None,
        },
        Bep52FileEntry {
            rel_path: "readme.md".to_owned(),
            byte_len: 1,
            pieces_root: None,
        },
    ];
    assert!(validate_file_list_collisions(&case_clash).is_err());

    // BEP 47 symlink attribute must be rejected.
    let symlink_torrent = b"d4:infod9:file treed4:linkd0:d4:attr1:l6:lengthi4eeeee12:meta version i2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(symlink_torrent).is_err());
    let symlink_clean = b"d4:infod9:file treed4:linkd0:d4:attr1:l6:lengthi4eeeee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(symlink_clean).is_err());
}

#[test]
fn toml_pointer_jcs_sshsig_hints_and_v2_gate() {
    let mut m = sample_manifest();
    let sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let vk = sk.verifying_key();
    sign_blob_pointer_manifest(&mut m, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
    let toml_s = encode_blob_pointer_toml(&m).unwrap_or_else(|e| panic!("encode toml: {e}"));
    let mut parsed = parse_blob_pointer_toml(&toml_s).unwrap_or_else(|e| panic!("parse toml: {e}"));
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_ok());

    // Advisory hints are excluded from SSHSIG payload.
    let jcs_before = blob_manifest_signing_jcs(&parsed).unwrap_or_else(|e| panic!("jcs: {e}"));
    parsed
        .hints
        .trackers
        .push("https://tracker.example/announce?passkey=secret".to_owned());
    let jcs_after = blob_manifest_signing_jcs(&parsed).unwrap_or_else(|e| panic!("jcs 2: {e}"));
    assert_eq!(jcs_before, jcs_after);
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_ok());

    // Tampering total_bytes breaks SSHSIG.
    parsed.total_bytes = 999_999;
    assert!(verify_blob_pointer_manifest(&parsed, &[vk]).is_err());

    // Reject oversized, float, and datetime TOML.
    assert!(parse_blob_pointer_toml(&"x".repeat(4097)).is_err());
    assert!(parse_blob_pointer_toml("schema_version = 1.0\n").is_err());
    assert!(parse_blob_pointer_toml("schema_version = 2026-12-23T00:00:00Z\n").is_err());

    // Pure-v2 fail-closed gate.
    assert_eq!(
        check_v2_peer_wire_support(&m, false, false, false),
        Err(BlobError::V2WirePeersUnsupported)
    );
    assert!(check_v2_peer_wire_support(&m, true, false, false).is_ok());
    assert!(check_v2_peer_wire_support(&m, false, true, false).is_ok());
}

#[test]
fn sanitize_url_collab_db_and_have_blob_rate_limit() {
    assert_eq!(
        sanitize_url_for_audit("https://user:pass@tracker.example/announce?passkey=abc&foo=1#frag"),
        "https://tracker.example/announce"
    );
    assert_eq!(
        sanitize_url_for_audit("https://tracker.example/ann?a=1&passkey=xyz"),
        "https://tracker.example/ann"
    );

    let db = CollabDb::open_in_memory().unwrap_or_else(|e| panic!("open db: {e}"));
    assert_eq!(db.table_count().unwrap_or(0), 5);
    let root = [0xAAu8; 32];
    let rows = vec![
        BlobManifestFileRow {
            manifest_root: root,
            file_idx: 0,
            rel_path: "a/one.bin".to_owned(),
            byte_len: 128,
            cas_digest: [0x11u8; 32],
            torrent_meta_blake3: Some([0x33u8; 32]),
        },
        BlobManifestFileRow {
            manifest_root: root,
            file_idx: 1,
            rel_path: "b/two.bin".to_owned(),
            byte_len: 256,
            cas_digest: [0x22u8; 32],
            torrent_meta_blake3: Some([0x33u8; 32]),
        },
    ];
    db.put_blob_manifest_files(&rows)
        .unwrap_or_else(|e| panic!("put rows: {e}"));
    let loaded = db
        .list_blob_manifest_files(&root)
        .unwrap_or_else(|e| panic!("list rows: {e}"));
    assert_eq!(loaded, rows);

    let limiter = HaveBlobRateLimiter::new();
    let peer = [0x99u8; 32];
    for i in 0..MAX_HAVE_BLOB_PER_MIN {
        assert!(
            limiter
                .check_and_record(peer, 100_000_000_000 + i as i64)
                .unwrap_or(false)
        );
    }
    assert!(
        !limiter
            .check_and_record(peer, 100_000_000_010)
            .unwrap_or(true)
    );
    assert!(
        limiter
            .check_and_record(peer, 161_000_000_000)
            .unwrap_or(false)
    );
}

#[cfg(feature = "blob-iroh")]
#[tokio::test]
async fn iroh_blob_node_transfers_file_over_loopback_quic() {
    use srx_collab::iroh::IrohBlobNode;
    let base = std::env::temp_dir().join(format!("srx-iroh-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir base: {e}"));
    let src_file = base.join("artifact.bin");
    let payload: Vec<u8> = (0..65_536u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&src_file, &payload).unwrap_or_else(|e| panic!("write src: {e}"));
    let expected_b3 = *blake3::hash(&payload).as_bytes();

    let node_a = IrohBlobNode::start(&base.join("node-a"))
        .await
        .unwrap_or_else(|e| panic!("start node_a: {e}"));
    let node_b = IrohBlobNode::start(&base.join("node-b"))
        .await
        .unwrap_or_else(|e| panic!("start node_b: {e}"));

    let hash = node_a
        .import_file(&src_file)
        .await
        .unwrap_or_else(|e| panic!("import: {e}"));
    assert_eq!(hash, expected_b3);

    let staging_slot = base.join("staging").join("0.part");
    let written = node_b
        .fetch_to_staging_slot(hash, node_a.endpoint_addr(), &staging_slot)
        .await
        .unwrap_or_else(|e| panic!("fetch: {e}"));
    assert_eq!(written, payload.len() as u64);
    let got = std::fs::read(&staging_slot).unwrap_or_else(|e| panic!("read staging: {e}"));
    assert_eq!(got, payload);

    let _ = node_b.shutdown().await;
    let _ = node_a.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn phase3_deep_hardening_bencode_manifest_rate_limiter_and_store() {
    use srx_collab::bencode::{MAX_BENCODE_ITEMS, MAX_TORRENT_PATH_DEPTH};
    use srx_collab::{HaveBlobRateLimiter, MAX_HAVE_BLOB_PEERS};

    // 1. Bencode signed `+` integer and item-count cap.
    assert!(decode_bencode(b"i+1e").is_err());
    let mut many = Vec::with_capacity(MAX_BENCODE_ITEMS + 10);
    many.push(b'l');
    for _ in 0..=MAX_BENCODE_ITEMS {
        many.extend_from_slice(b"i1e");
    }
    many.push(b'e');
    assert!(decode_bencode(&many).is_err());

    // 2. BEP 52 piece length u32 truncation, multi-segment name, non-binary private,
    // hybrid leaf+dir dict, symlink path, attr=h, missing pieces root, orphan piece layers.
    let truncated_pl = format!(
        "d4:infod9:file treed4:file.bin{}ee12:meta versioni2e4:name4:demo12:piece lengthi{}eee",
        "d0:d6:lengthi1e11:pieces root32:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaee",
        (1i64 << 32) + 16_384
    );
    assert!(parse_bep52_torrent(truncated_pl.as_bytes()).is_err());
    assert!(encode_bep52_torrent_v2("a/b", false, 16_384, &[], &BTreeMap::new()).is_err());
    assert!(validate_torrent_rel_path(".git/config").is_err());
    let deep = format!("{}/f.bin", vec!["d"; MAX_TORRENT_PATH_DEPTH].join("/"));
    assert!(validate_torrent_rel_path(&deep).is_err());

    let non_binary_priv = b"d4:infod9:file treed1:ad0:d6:lengthi1e11:pieces root32:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaeee12:meta versioni2e4:name4:demo12:piece lengthi16384e7:privatei2eee";
    assert!(parse_bep52_torrent(non_binary_priv).is_err());

    let missing_root = b"d4:infod9:file treed1:ad0:d6:lengthi1eee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(missing_root).is_err());

    let hybrid_leaf_dir = b"d4:infod9:file treed1:ad0:d6:lengthi0ee1:bd0:d6:lengthi0eeee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(hybrid_leaf_dir).is_err());

    let symlink_path_key = b"d4:infod9:file treed1:ad0:d6:lengthi0e12:symlink pathl3:etceeee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(symlink_path_key).is_err());

    let attr_hidden = b"d4:infod9:file treed1:ad0:d4:attr1:h6:lengthi0eeee12:meta versioni2e4:name4:demo12:piece lengthi16384eee";
    assert!(parse_bep52_torrent(attr_hidden).is_err());

    let orphan_layers = b"d4:infod9:file treed1:ad0:d6:lengthi1e11:pieces root32:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaeee12:meta versioni2e4:name4:demo12:piece lengthi16384ee12:piece layersd32:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb32:ccccccccccccccccccccccccccccccccee";
    assert!(parse_bep52_torrent(orphan_layers).is_err());

    // 3. Blob pointer rejects zero digests, non-https hints, invisible hint chars; truncates audit URL.
    let mut zero_digest = sample_manifest();
    zero_digest.digests.iroh_blake3 = "0".repeat(64);
    assert!(encode_blob_pointer_toml(&zero_digest).is_err());

    let mut bad_hint = sample_manifest();
    bad_hint
        .hints
        .trackers
        .push("http://tracker.example/ann".to_owned());
    assert!(encode_blob_pointer_toml(&bad_hint).is_err());

    let mut invis_hint = sample_manifest();
    invis_hint
        .hints
        .webseeds
        .push("https://cdn.example/\u{200B}x".to_owned());
    assert!(encode_blob_pointer_toml(&invis_hint).is_err());

    let long_url = format!("https://cdn.example/{}", "a".repeat(1_000));
    assert!(sanitize_url_for_audit(&long_url).len() <= 512);

    // 4. HaveBlobRateLimiter rejects zero peer and enforces bounded peer table.
    let limiter = HaveBlobRateLimiter::new();
    assert!(!limiter.check_and_record([0u8; 32], 1_000).unwrap_or(true));
    for i in 1..=MAX_HAVE_BLOB_PEERS {
        let mut id = [0u8; 32];
        let v = i as u32;
        id[..4].copy_from_slice(&v.to_le_bytes());
        assert!(
            limiter
                .check_and_record(id, 100_000_000_000)
                .unwrap_or(false)
        );
    }
    assert!(
        !limiter
            .check_and_record([0xfeu8; 32], 100_000_000_001)
            .unwrap_or(true)
    );

    // 5. CollabDb::put_blob_manifest_files rejects zero root, zero digest, dup & colliding paths.
    let db = CollabDb::open_in_memory().unwrap_or_else(|e| panic!("open db: {e}"));
    let zero_root_row = BlobManifestFileRow {
        manifest_root: [0u8; 32],
        file_idx: 0,
        rel_path: "a.bin".to_owned(),
        byte_len: 1,
        cas_digest: [0x11u8; 32],
        torrent_meta_blake3: None,
    };
    assert!(db.put_blob_manifest_files(&[zero_root_row]).is_err());

    let zero_cas_row = BlobManifestFileRow {
        manifest_root: [0x11u8; 32],
        file_idx: 0,
        rel_path: "a.bin".to_owned(),
        byte_len: 1,
        cas_digest: [0u8; 32],
        torrent_meta_blake3: None,
    };
    assert!(db.put_blob_manifest_files(&[zero_cas_row]).is_err());

    let dup_case = vec![
        BlobManifestFileRow {
            manifest_root: [0x22u8; 32],
            file_idx: 0,
            rel_path: "Dir/File.bin".to_owned(),
            byte_len: 1,
            cas_digest: [0x11u8; 32],
            torrent_meta_blake3: None,
        },
        BlobManifestFileRow {
            manifest_root: [0x22u8; 32],
            file_idx: 1,
            rel_path: "dir/file.bin".to_owned(),
            byte_len: 1,
            cas_digest: [0x22u8; 32],
            torrent_meta_blake3: None,
        },
    ];
    assert!(db.put_blob_manifest_files(&dup_case).is_err());

    let dir_file_clash = vec![
        BlobManifestFileRow {
            manifest_root: [0x33u8; 32],
            file_idx: 0,
            rel_path: "a/b".to_owned(),
            byte_len: 1,
            cas_digest: [0x11u8; 32],
            torrent_meta_blake3: None,
        },
        BlobManifestFileRow {
            manifest_root: [0x33u8; 32],
            file_idx: 1,
            rel_path: "a/b/c".to_owned(),
            byte_len: 1,
            cas_digest: [0x22u8; 32],
            torrent_meta_blake3: None,
        },
    ];
    assert!(db.put_blob_manifest_files(&dir_file_clash).is_err());
}

#[cfg(all(feature = "blob-iroh", unix))]
#[tokio::test]
async fn iroh_blob_node_rejects_symlink_store_dir_and_import_file() {
    use srx_collab::iroh::IrohBlobNode;
    use std::os::unix::fs::symlink;

    let base = std::env::temp_dir().join(format!("srx-iroh-sym-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let real_dir = base.join("real");
    let link_dir = base.join("link");
    std::fs::create_dir_all(&real_dir).unwrap_or_else(|e| panic!("mkdir real: {e}"));
    symlink(&real_dir, &link_dir).unwrap_or_else(|e| panic!("symlink dir: {e}"));
    assert!(IrohBlobNode::start(&link_dir).await.is_err());

    let src = base.join("src.bin");
    let src_link = base.join("src_link.bin");
    std::fs::write(&src, b"hello").unwrap_or_else(|e| panic!("write src: {e}"));
    symlink(&src, &src_link).unwrap_or_else(|e| panic!("symlink file: {e}"));
    let node = IrohBlobNode::start(&real_dir)
        .await
        .unwrap_or_else(|e| panic!("start real: {e}"));
    assert!(node.import_file(&src_link).await.is_err());
    let _ = node.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn parse_magnet_v2_uri_enforces_bep52_and_rejects_v1_or_unsafe_inputs() {
    use srx_collab::{MAX_MAGNET_URI_BYTES, parse_magnet_v2_uri};

    let btmh = "ab".repeat(32);
    let btih = "cd".repeat(20);
    let valid = format!(
        "magnet:?xt=urn:btmh:1220{btmh}&dn=eval+corpus.tar&xl=4096&tr=https%3A%2F%2Ftrk.example%2Fann%3Ftok%3D1&ws=https%3A%2F%2Fcdn.example%2Ffile"
    );
    let p = parse_magnet_v2_uri(&valid).unwrap_or_else(|e| panic!("valid v2: {e}"));
    assert_eq!(p.btmh_sha256, btmh);
    assert_eq!(p.btih_sha1, None);
    assert_eq!(p.display_name.as_deref(), Some("eval corpus.tar"));
    assert_eq!(p.total_bytes, Some(4096));
    assert_eq!(p.trackers.len(), 1);
    assert_eq!(p.webseeds.len(), 1);

    // Hybrid v2 + v1 accepted.
    let hybrid = format!(
        "magnet:?xt=urn:btih:{btih}&xt=urn:btmh:1220{}",
        btmh.to_ascii_uppercase()
    );
    let h = parse_magnet_v2_uri(&hybrid).unwrap_or_else(|e| panic!("hybrid: {e}"));
    assert_eq!(h.btmh_sha256, btmh);
    assert_eq!(h.btih_sha1.as_deref(), Some(btih.as_str()));

    // v1-only rejected.
    assert!(parse_magnet_v2_uri(&format!("magnet:?xt=urn:btih:{btih}")).is_err());
    // Conflicting duplicate btmh rejected.
    assert!(
        parse_magnet_v2_uri(&format!(
            "magnet:?xt=urn:btmh:1220{btmh}&xt=urn:btmh:1220{}",
            "ef".repeat(32)
        ))
        .is_err()
    );
    // Path traversal in dn rejected.
    assert!(parse_magnet_v2_uri(&format!("magnet:?xt=urn:btmh:1220{btmh}&dn=..%2Fevil")).is_err());
    // BiDi invisible char rejected.
    assert!(parse_magnet_v2_uri(&format!("magnet:?xt=urn:btmh:1220{btmh}\u{202E}")).is_err());
    // Oversized rejected.
    let huge = format!(
        "magnet:?xt=urn:btmh:1220{btmh}&tr={}",
        "a".repeat(MAX_MAGNET_URI_BYTES)
    );
    assert!(parse_magnet_v2_uri(&huge).is_err());
}

#[cfg(feature = "blob-iroh")]
#[tokio::test]
async fn iroh_have_blob_discovery_rate_limit_anti_spoof_and_allowlist() {
    use iroh::RelayMode;
    use srx_collab::iroh::{HaveBlobAdvertisement, HaveBlobInventory, IrohBlobNode};
    use srx_proto::{HaveBlobQuery, HaveBlobReplyStatus};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    let base = std::env::temp_dir().join(format!("srx-have-blob-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir base: {e}"));

    let src_file = base.join("dataset.bin");
    let payload: Vec<u8> = (0..32_768u32).map(|i| ((i * 13 + 7) % 251) as u8).collect();
    std::fs::write(&src_file, &payload).unwrap_or_else(|e| panic!("write src: {e}"));
    let expected_b3 = *blake3::hash(&payload).as_bytes();

    let node_b = IrohBlobNode::start(&base.join("node-b"))
        .await
        .unwrap_or_else(|e| panic!("start node_b: {e}"));
    let node_c = IrohBlobNode::start(&base.join("node-c"))
        .await
        .unwrap_or_else(|e| panic!("start node_c: {e}"));

    let mut allow = BTreeSet::new();
    allow.insert(*node_b.endpoint_id().as_bytes());
    let inventory = Arc::new(HaveBlobInventory::new());
    let node_a = IrohBlobNode::start_with_have_blob(
        &base.join("node-a"),
        inventory.clone(),
        Some(allow),
        RelayMode::Disabled,
    )
    .await
    .unwrap_or_else(|e| panic!("start node_a: {e}"));

    let hash = node_a
        .import_file(&src_file)
        .await
        .unwrap_or_else(|e| panic!("import: {e}"));
    assert_eq!(hash, expected_b3);
    inventory
        .insert(HaveBlobAdvertisement {
            root_blake3: hash,
            total_bytes: payload.len() as u64,
            bundle_index_blake3: None,
            torrent_meta_blake3: None,
            file_count: Some(1),
        })
        .unwrap_or_else(|e| panic!("insert adv: {e}"));

    // 1. Unauthorized peer (Node C) is rejected by allowlist on both HAVE_BLOB_ALPN and iroh_blobs::ALPN.
    assert!(
        node_c
            .query_have_blob(node_a.endpoint_addr(), hash)
            .await
            .is_err(),
        "unallowlisted peer must be rejected by HaveBlobProtocolHandler"
    );
    let unauth_slot = base.join("staging").join("unauth.part");
    assert!(
        node_c
            .fetch_to_staging_slot(hash, node_a.endpoint_addr(), &unauth_slot)
            .await
            .is_err(),
        "unallowlisted peer must be rejected by AllowlistedBlobsHandler"
    );

    // 2. Spoofed sender_node_id is rejected with InvalidRequest (anti-spoofing).
    let spoofed = HaveBlobQuery {
        root_blake3: hash,
        sender_node_id: *node_c.endpoint_id().as_bytes(),
        sent_ns: 1_000,
    };
    let spoof_reply = node_b
        .send_have_blob_query(node_a.endpoint_addr(), &spoofed)
        .await
        .unwrap_or_else(|e| panic!("spoof query transport: {e}"));
    assert_eq!(spoof_reply.status, HaveBlobReplyStatus::InvalidRequest);

    // 3. Unknown root returns NotFound (token 1 of 4).
    let missing_reply = node_b
        .query_have_blob(node_a.endpoint_addr(), [0x55u8; 32])
        .await
        .unwrap_or_else(|e| panic!("missing query: {e}"));
    assert_eq!(missing_reply.status, HaveBlobReplyStatus::NotFound);

    // 4. discover_blob_peer deduplicates candidates, skips Node C, and finds Node A (token 2 of 4), then downloads blob.
    let found = node_b
        .discover_blob_peer(
            &[
                node_c.endpoint_addr(),
                node_c.endpoint_addr(),
                node_a.endpoint_addr(),
            ],
            hash,
        )
        .await
        .unwrap_or_else(|e| panic!("discover_blob_peer: {e}"))
        .unwrap_or_else(|| panic!("expected Node A to advertise blob"));
    assert_eq!(found.0.id, node_a.endpoint_id());
    assert_eq!(found.1.status, HaveBlobReplyStatus::Have);
    assert_eq!(found.1.total_bytes, payload.len() as u64);
    assert_eq!(found.1.file_count, Some(1));

    let staging_slot = base.join("staging").join("0.part");
    let written = node_b
        .fetch_to_staging_slot(hash, found.0, &staging_slot)
        .await
        .unwrap_or_else(|e| panic!("fetch: {e}"));
    assert_eq!(written, payload.len() as u64);
    assert_eq!(
        std::fs::read(&staging_slot).unwrap_or_else(|e| panic!("read staging: {e}")),
        payload
    );

    // 5. Tokens 3 and 4 succeed; 5th request within 60s window is RateLimited live over QUIC.
    for n in 3..=MAX_HAVE_BLOB_PER_MIN {
        let r = node_b
            .query_have_blob(node_a.endpoint_addr(), hash)
            .await
            .unwrap_or_else(|e| panic!("query {n}: {e}"));
        assert_eq!(r.status, HaveBlobReplyStatus::Have, "query {n}");
    }
    let limited = node_b
        .query_have_blob(node_a.endpoint_addr(), hash)
        .await
        .unwrap_or_else(|e| panic!("rate-limited query: {e}"));
    assert_eq!(limited.status, HaveBlobReplyStatus::RateLimited);

    let _ = node_c.shutdown().await;
    let _ = node_b.shutdown().await;
    let _ = node_a.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(feature = "blob-iroh")]
#[tokio::test]
async fn srx_blob_anchor_mode_seeds_cas_dir_with_have_blob_and_peer_allowlist() {
    use iroh::EndpointAddr;
    use srx_collab::iroh::IrohBlobNode;
    use srx_proto::HaveBlobReplyStatus;
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let base = std::env::temp_dir().join(format!("srx-anchor-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let cas_dir = base.join("cas");
    let staging_dir = base.join("staging");
    std::fs::create_dir_all(&cas_dir).unwrap_or_else(|e| panic!("mkdir cas: {e}"));
    std::fs::create_dir_all(&staging_dir).unwrap_or_else(|e| panic!("mkdir staging: {e}"));

    let p1 = b"anchor-blob-one-contents".to_vec();
    let p2 = b"anchor-blob-two-contents-longer".to_vec();
    let h1 = *blake3::hash(&p1).as_bytes();
    let h2 = *blake3::hash(&p2).as_bytes();
    let h1_hex = blake3::hash(&p1).to_hex().to_string();
    let h2_hex = blake3::hash(&p2).to_hex().to_string();
    std::fs::write(cas_dir.join(&h1_hex), &p1).unwrap_or_else(|e| panic!("write p1: {e}"));
    std::fs::write(cas_dir.join(&h2_hex), &p2).unwrap_or_else(|e| panic!("write p2: {e}"));
    std::fs::write(cas_dir.join("README.txt"), b"ignore-me")
        .unwrap_or_else(|e| panic!("write decoy: {e}"));

    let allowed = IrohBlobNode::start(&base.join("allowed"))
        .await
        .unwrap_or_else(|e| panic!("start allowed: {e}"));
    let denied = IrohBlobNode::start(&base.join("denied"))
        .await
        .unwrap_or_else(|e| panic!("start denied: {e}"));
    let allowed_hex = allowed
        .endpoint_id()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

    let bin = env!("CARGO_BIN_EXE_srx-blob");
    let mut child = Command::new(bin)
        .args([
            "--mode",
            "iroh-private",
            "--anchor",
            "--staging-dir",
            staging_dir.to_str().unwrap_or(""),
            "--cas-dir",
            cas_dir.to_str().unwrap_or(""),
            "--idle-timeout-s",
            "30",
            "--allow-peer",
            &allowed_hex,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn srx-blob --anchor: {e}"));

    let stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("missing stdout"));
    let ready_line = tokio::task::spawn_blocking(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("read anchor line: {e}"))?;
        Ok::<String, String>(line)
    })
    .await
    .unwrap_or_else(|e| panic!("join read_line: {e}"))
    .unwrap_or_else(|e| panic!("{e}"));

    let test_res = async {
        let val: serde_json::Value = serde_json::from_str(ready_line.trim())
            .map_err(|e| format!("decode anchor ready json '{ready_line}': {e}"))?;
        if val.get("mode").and_then(|v| v.as_str()) != Some("anchor") {
            return Err(format!("unexpected mode in {val}"));
        }
        if val.get("seeded_count").and_then(|v| v.as_u64()) != Some(2) {
            return Err(format!("expected seeded_count=2 in {val}"));
        }
        let anchor_addr: EndpointAddr = serde_json::from_value(
            val.get("endpoint_addr")
                .cloned()
                .ok_or_else(|| format!("missing endpoint_addr in {val}"))?,
        )
        .map_err(|e| format!("parse anchor endpoint_addr: {e}"))?;

        if denied
            .query_have_blob(anchor_addr.clone(), h1)
            .await
            .is_ok()
        {
            return Err("denied peer must be rejected by anchor allowlist".to_owned());
        }

        let found = allowed
            .discover_blob_peer(std::slice::from_ref(&anchor_addr), h1)
            .await
            .map_err(|e| format!("discover h1: {e}"))?
            .ok_or_else(|| "anchor did not advertise h1".to_owned())?;
        if found.1.status != HaveBlobReplyStatus::Have || found.1.total_bytes != p1.len() as u64 {
            return Err(format!("unexpected h1 reply: {:?}", found.1));
        }
        let s1 = base.join("out1.part");
        let w1 = allowed
            .fetch_to_staging_slot(h1, found.0, &s1)
            .await
            .map_err(|e| format!("fetch h1: {e}"))?;
        if w1 != p1.len() as u64 || std::fs::read(&s1).ok().as_deref() != Some(p1.as_slice()) {
            return Err("h1 payload mismatch".to_owned());
        }
        let s2 = base.join("out2.part");
        let w2 = allowed
            .fetch_to_staging_slot(h2, anchor_addr, &s2)
            .await
            .map_err(|e| format!("fetch h2: {e}"))?;
        if w2 != p2.len() as u64 || std::fs::read(&s2).ok().as_deref() != Some(p2.as_slice()) {
            return Err("h2 payload mismatch".to_owned());
        }
        Ok::<(), String>(())
    }
    .await;

    let _ = child.kill();
    let _ = child.wait();
    let _ = denied.shutdown().await;
    let _ = allowed.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);

    if let Err(e) = test_res {
        panic!("anchor test failed: {e}");
    }
}
