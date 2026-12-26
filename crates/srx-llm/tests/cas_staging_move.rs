#![forbid(unsafe_code)]

use srx_llm::cas::{WeightCasStore, verify_model};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn move_from_staging_preserves_inode_and_sets_0400_sidecar() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root =
        std::env::temp_dir().join(format!("srx-llm-stage-move-{}-{nanos}", std::process::id()));
    let staging = root.join("staging");
    let weights = root.join("weights");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&staging).unwrap_or_else(|e| panic!("mkdir staging: {e}"));
    let staged_file = staging.join("0.part");
    let mut payload = b"GGUF".to_vec();
    payload.extend_from_slice(&[3u8, 0, 0, 0]);
    payload.extend_from_slice(&vec![0x55u8; 4096]);
    fs::write(&staged_file, &payload).unwrap_or_else(|e| panic!("write staged: {e}"));

    #[cfg(unix)]
    let orig_ino = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&staged_file)
            .unwrap_or_else(|e| panic!("stat staged: {e}"))
            .ino()
    };

    let cas = WeightCasStore::new(weights.clone(), 4);
    let resp = cas
        .import_from_staging(&staged_file)
        .unwrap_or_else(|e| panic!("import_from_staging: {e}"));
    assert_eq!(resp.bytes, payload.len() as u64);
    assert!(!staged_file.exists());

    let model_dest = cas.model_path(&resp.sha256);
    assert!(model_dest.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let meta = fs::metadata(&model_dest).unwrap_or_else(|e| panic!("stat dest: {e}"));
        assert_eq!(meta.ino(), orig_ino);
        assert_eq!(meta.permissions().mode() & 0o777, 0o400);
    }
    let sc = verify_model(&model_dest).unwrap_or_else(|e| panic!("verify_model: {e}"));
    assert_eq!(sc.sha256, resp.sha256);

    let _ = fs::remove_dir_all(&root);
}

fn make_safetensors_bytes(tensor_name: &str, data: &[u8]) -> Vec<u8> {
    let header = serde_json::json!({
        tensor_name: {
            "dtype": "F16",
            "shape": [data.len() / 2],
            "data_offsets": [0, data.len()],
        }
    })
    .to_string();
    let header_bytes = header.as_bytes();
    let mut out = Vec::with_capacity(8 + header_bytes.len() + data.len());
    out.extend_from_slice(&(header_bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(header_bytes);
    out.extend_from_slice(data);
    out
}

fn unique_test_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("srx-llm-{tag}-{}-{nanos}", std::process::id()))
}

#[test]
fn safetensors_sharded_bundle_import_verify_idempotency_and_tamper_detection() {
    let root = unique_test_dir("st-sharded");
    let src_dir = root.join("src");
    let weights_dir = root.join("weights");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&src_dir).unwrap_or_else(|e| panic!("mkdir src: {e}"));

    let shard1 = make_safetensors_bytes("layers.0.weight", &[1u8; 16]);
    let shard2 = make_safetensors_bytes("layers.1.weight", &[2u8; 24]);
    let index = serde_json::json!({
        "metadata": { "total_size": 40 },
        "weight_map": {
            "layers.0.weight": "model-00001-of-00002.safetensors",
            "layers.1.weight": "model-00002-of-00002.safetensors"
        }
    })
    .to_string();
    let config = r#"{"model_type":"llama"}"#;
    let tokenizer = r#"{"version":"1.0"}"#;

    fs::write(src_dir.join("model-00001-of-00002.safetensors"), &shard1)
        .unwrap_or_else(|e| panic!("write shard1: {e}"));
    fs::write(src_dir.join("model-00002-of-00002.safetensors"), &shard2)
        .unwrap_or_else(|e| panic!("write shard2: {e}"));
    fs::write(src_dir.join("model.safetensors.index.json"), &index)
        .unwrap_or_else(|e| panic!("write index: {e}"));
    fs::write(src_dir.join("config.json"), config).unwrap_or_else(|e| panic!("write config: {e}"));
    fs::write(src_dir.join("tokenizer.json"), tokenizer)
        .unwrap_or_else(|e| panic!("write tokenizer: {e}"));

    let cas = WeightCasStore::new(weights_dir.clone(), 4);
    let resp = cas
        .import_safetensors_bundle(&src_dir)
        .unwrap_or_else(|e| panic!("import_safetensors_bundle: {e}"));
    let expected_total =
        (shard1.len() + shard2.len() + index.len() + config.len() + tokenizer.len()) as u64;
    assert_eq!(resp.bytes, expected_total);
    assert_eq!(cas.safetensors_bundle_count(), 1);
    assert_eq!(cas.list_safetensors_bundles().len(), 1);
    assert_eq!(cas.list_safetensors_bundles()[0].0, resp.sha256);

    let verified = cas
        .verify_safetensors_bundle(&resp.sha256)
        .unwrap_or_else(|e| panic!("verify_safetensors_bundle: {e}"));
    assert_eq!(verified.shard_count, 2);
    assert_eq!(verified.files.len(), 5);
    assert_eq!(
        verified.index_file.as_deref(),
        Some("model.safetensors.index.json")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bundle_dir = cas.bundle_dir(&resp.sha256);
        for name in [
            "model-00001-of-00002.safetensors",
            "model-00002-of-00002.safetensors",
            "bundle_sidecar.json",
        ] {
            let mode = fs::metadata(bundle_dir.join(name))
                .unwrap_or_else(|e| panic!("stat {name}: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o400, "expected 0o400 on {name}");
        }
    }

    // Idempotent re-import bypasses quota only when existing bundle verifies cleanly.
    let zero_quota_cas = WeightCasStore::new(weights_dir.clone(), 0);
    let reimp = zero_quota_cas
        .import_safetensors_bundle(&src_dir)
        .unwrap_or_else(|e| panic!("idempotent re-import: {e}"));
    assert_eq!(reimp.sha256, resp.sha256);

    // Mutate one installed shard and ensure verification fails closed.
    let shard1_dest = cas
        .bundle_dir(&resp.sha256)
        .join("model-00001-of-00002.safetensors");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&shard1_dest, fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod shard1: {e}"));
    }
    let mut tampered = shard1;
    tampered.push(0x99);
    fs::write(&shard1_dest, &tampered).unwrap_or_else(|e| panic!("tamper shard1: {e}"));
    assert!(matches!(
        cas.verify_safetensors_bundle(&resp.sha256),
        Err(srx_llm::LlmError::WeightDigestMismatch { .. })
    ));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn safetensors_single_file_bundle_and_fail_closed_security_checks() {
    let root = unique_test_dir("st-sec");
    let single_src = root.join("single");
    let weights_dir = root.join("weights");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&single_src).unwrap_or_else(|e| panic!("mkdir single: {e}"));

    let single_shard = make_safetensors_bytes("w", &[7u8; 8]);
    fs::write(single_src.join("model.safetensors"), &single_shard)
        .unwrap_or_else(|e| panic!("write single shard: {e}"));

    let cas = WeightCasStore::new(weights_dir.clone(), 4);
    let resp = cas
        .import_safetensors_bundle(&single_src)
        .unwrap_or_else(|e| panic!("import single: {e}"));
    let sc = cas
        .verify_safetensors_bundle(&resp.sha256)
        .unwrap_or_else(|e| panic!("verify single: {e}"));
    assert_eq!(sc.index_file, None);
    assert_eq!(sc.shard_count, 1);
    assert_eq!(sc.files.len(), 1);

    // Fresh import with zero quota fails closed with InsufficientMemory.
    let zero_cas = WeightCasStore::new(root.join("zero-weights"), 0);
    assert!(matches!(
        zero_cas.import_safetensors_bundle(&single_src),
        Err(srx_llm::LlmError::InsufficientMemory { .. })
    ));

    // Path traversal inside weight_map rejected.
    let traversal_src = root.join("traversal");
    fs::create_dir_all(&traversal_src).unwrap_or_else(|e| panic!("mkdir traversal: {e}"));
    fs::write(
        traversal_src.join("model.safetensors.index.json"),
        r#"{"weight_map":{"a":"../escape.safetensors"}}"#,
    )
    .unwrap_or_else(|e| panic!("write traversal index: {e}"));
    assert!(cas.import_safetensors_bundle(&traversal_src).is_err());

    // Out-of-bounds data_offsets rejected.
    let oob_src = root.join("oob");
    fs::create_dir_all(&oob_src).unwrap_or_else(|e| panic!("mkdir oob: {e}"));
    let oob_header = r#"{"a":{"dtype":"F16","shape":[8],"data_offsets":[0,16]}}"#;
    let mut oob = Vec::new();
    oob.extend_from_slice(&(oob_header.len() as u64).to_le_bytes());
    oob.extend_from_slice(oob_header.as_bytes());
    oob.extend_from_slice(&[0u8; 4]);
    fs::write(oob_src.join("model.safetensors"), &oob).unwrap_or_else(|e| panic!("write oob: {e}"));
    assert!(cas.import_safetensors_bundle(&oob_src).is_err());

    // Truncated / bogus header length rejected without OOM.
    let bad_hdr_src = root.join("bad-hdr");
    fs::create_dir_all(&bad_hdr_src).unwrap_or_else(|e| panic!("mkdir bad-hdr: {e}"));
    let mut bad_hdr = (u64::MAX).to_le_bytes().to_vec();
    bad_hdr.extend_from_slice(&[0u8; 16]);
    fs::write(bad_hdr_src.join("model.safetensors"), &bad_hdr)
        .unwrap_or_else(|e| panic!("write bad-hdr: {e}"));
    assert!(cas.import_safetensors_bundle(&bad_hdr_src).is_err());

    // Symlinked shard and symlinked src_dir rejected on Unix.
    #[cfg(unix)]
    {
        let sym_shard_src = root.join("sym-shard");
        fs::create_dir_all(&sym_shard_src).unwrap_or_else(|e| panic!("mkdir sym-shard: {e}"));
        std::os::unix::fs::symlink(
            single_src.join("model.safetensors"),
            sym_shard_src.join("model.safetensors"),
        )
        .unwrap_or_else(|e| panic!("symlink shard: {e}"));
        assert!(cas.import_safetensors_bundle(&sym_shard_src).is_err());

        let sym_dir = root.join("sym-dir");
        std::os::unix::fs::symlink(&single_src, &sym_dir)
            .unwrap_or_else(|e| panic!("symlink dir: {e}"));
        assert!(cas.import_safetensors_bundle(&sym_dir).is_err());
    }

    // Zero-tensor safetensors shard rejected.
    let zero_src = root.join("zero-tensor");
    fs::create_dir_all(&zero_src).unwrap_or_else(|e| panic!("mkdir zero-tensor: {e}"));
    let zero_header = r#"{"__metadata__":{"format":"pt"}}"#;
    let mut zero_shard = Vec::new();
    zero_shard.extend_from_slice(&(zero_header.len() as u64).to_le_bytes());
    zero_shard.extend_from_slice(zero_header.as_bytes());
    fs::write(zero_src.join("model.safetensors"), &zero_shard)
        .unwrap_or_else(|e| panic!("write zero-tensor: {e}"));
    assert!(cas.import_safetensors_bundle(&zero_src).is_err());

    // Sidecar with more than MAX_BUNDLE_FILES (517) entries rejected before allocation.
    let oversized_dir = root.join("oversized-sidecar");
    fs::create_dir_all(&oversized_dir).unwrap_or_else(|e| panic!("mkdir oversized-sidecar: {e}"));
    let files: Vec<serde_json::Value> = (0..518)
        .map(|i| {
            serde_json::json!({
                "name": format!("model-{i:05}.safetensors"),
                "sha256": "a".repeat(64),
                "dev": 0,
                "ino": 0,
                "byte_size": 10,
                "mtime_ns": 0
            })
        })
        .collect();
    let bad_sc = serde_json::json!({
        "schema_version": 1,
        "bundle_sha256": "a".repeat(64),
        "total_bytes": 5180,
        "shard_count": 512,
        "index_file": null,
        "files": files
    });
    fs::write(
        oversized_dir.join("bundle_sidecar.json"),
        serde_json::to_vec(&bad_sc).unwrap_or_else(|e| panic!("serialize bad_sc: {e}")),
    )
    .unwrap_or_else(|e| panic!("write bad_sc: {e}"));
    assert!(srx_llm::cas::verify_safetensors_bundle(&oversized_dir).is_err());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn safetensors_move_from_staging_preserves_inodes_sets_0400_and_auto_dispatches() {
    let root = unique_test_dir("st-move");
    let staged_dir = root.join("staged");
    let staged_dup_dir = root.join("staged-dup");
    let weights_dir = root.join("weights");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&staged_dir).unwrap_or_else(|e| panic!("mkdir staged: {e}"));
    fs::create_dir_all(&staged_dup_dir).unwrap_or_else(|e| panic!("mkdir staged-dup: {e}"));

    let shard1 = make_safetensors_bytes("layers.0.weight", &[3u8; 16]);
    let shard2 = make_safetensors_bytes("layers.1.weight", &[4u8; 24]);
    let index = serde_json::json!({
        "metadata": { "total_size": 40 },
        "weight_map": {
            "layers.0.weight": "model-00001-of-00002.safetensors",
            "layers.1.weight": "model-00002-of-00002.safetensors"
        }
    })
    .to_string();
    let config = r#"{"model_type":"llama"}"#;

    for dir in [&staged_dir, &staged_dup_dir] {
        fs::write(dir.join("model-00001-of-00002.safetensors"), &shard1)
            .unwrap_or_else(|e| panic!("write shard1: {e}"));
        fs::write(dir.join("model-00002-of-00002.safetensors"), &shard2)
            .unwrap_or_else(|e| panic!("write shard2: {e}"));
        fs::write(dir.join("model.safetensors.index.json"), &index)
            .unwrap_or_else(|e| panic!("write index: {e}"));
        fs::write(dir.join("config.json"), config).unwrap_or_else(|e| panic!("write config: {e}"));
    }

    #[cfg(unix)]
    let (ino1, ino2) = {
        use std::os::unix::fs::MetadataExt;
        (
            fs::metadata(staged_dir.join("model-00001-of-00002.safetensors"))
                .unwrap_or_else(|e| panic!("stat shard1: {e}"))
                .ino(),
            fs::metadata(staged_dir.join("model-00002-of-00002.safetensors"))
                .unwrap_or_else(|e| panic!("stat shard2: {e}"))
                .ino(),
        )
    };

    let cas = WeightCasStore::new(weights_dir.clone(), 4);
    let resp = cas
        .import_path(&staged_dir, true)
        .unwrap_or_else(|e| panic!("import_path move dir: {e}"));
    let expected_total = (shard1.len() + shard2.len() + index.len() + config.len()) as u64;
    assert_eq!(resp.bytes, expected_total);
    assert!(!staged_dir.join("model-00001-of-00002.safetensors").exists());
    assert!(!staged_dir.join("model-00002-of-00002.safetensors").exists());

    let bundle_dir = cas.bundle_dir(&resp.sha256);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let m1 = fs::metadata(bundle_dir.join("model-00001-of-00002.safetensors"))
            .unwrap_or_else(|e| panic!("stat dest shard1: {e}"));
        let m2 = fs::metadata(bundle_dir.join("model-00002-of-00002.safetensors"))
            .unwrap_or_else(|e| panic!("stat dest shard2: {e}"));
        let msc = fs::metadata(bundle_dir.join("bundle_sidecar.json"))
            .unwrap_or_else(|e| panic!("stat sidecar: {e}"));
        assert_eq!(m1.ino(), ino1);
        assert_eq!(m2.ino(), ino2);
        assert_eq!(m1.permissions().mode() & 0o777, 0o400);
        assert_eq!(m2.permissions().mode() & 0o777, 0o400);
        assert_eq!(msc.permissions().mode() & 0o777, 0o400);
    }
    let sc = cas
        .verify_safetensors_bundle(&resp.sha256)
        .unwrap_or_else(|e| panic!("verify moved bundle: {e}"));
    assert_eq!(sc.shard_count, 2);
    assert_eq!(sc.files.len(), 4);

    // Idempotent staging move under zero quota cleans up duplicate staged dir.
    let zero_cas = WeightCasStore::new(weights_dir.clone(), 0);
    let dup_resp = zero_cas
        .import_path(&staged_dup_dir, true)
        .unwrap_or_else(|e| panic!("idempotent staging move: {e}"));
    assert_eq!(dup_resp.sha256, resp.sha256);
    assert!(!staged_dup_dir.exists());

    // Auto-dispatch also routes regular `.gguf` files cleanly.
    let gguf_file = root.join("tiny.gguf");
    let mut gguf_payload = b"GGUF".to_vec();
    gguf_payload.extend_from_slice(&[3u8, 0, 0, 0]);
    gguf_payload.extend_from_slice(&[0x33u8; 256]);
    fs::write(&gguf_file, &gguf_payload).unwrap_or_else(|e| panic!("write gguf: {e}"));
    let gguf_resp = cas
        .import_path(&gguf_file, false)
        .unwrap_or_else(|e| panic!("import_path gguf: {e}"));
    assert_eq!(gguf_resp.bytes, gguf_payload.len() as u64);

    // Symlink file and symlink directory both fail closed with WeightDigestMismatch.
    #[cfg(unix)]
    {
        let sym_gguf = root.join("tiny-link.gguf");
        std::os::unix::fs::symlink(&gguf_file, &sym_gguf)
            .unwrap_or_else(|e| panic!("symlink gguf: {e}"));
        assert!(matches!(
            cas.import_path(&sym_gguf, false),
            Err(srx_llm::LlmError::WeightDigestMismatch { .. })
        ));

        let sym_dir = root.join("bundle-link");
        std::os::unix::fs::symlink(&bundle_dir, &sym_dir)
            .unwrap_or_else(|e| panic!("symlink bundle dir: {e}"));
        assert!(matches!(
            cas.import_path(&sym_dir, true),
            Err(srx_llm::LlmError::WeightDigestMismatch { .. })
        ));

        // Hardlinked staged GGUF file (nlink == 2) rejected.
        let hard_gguf = root.join("hard-staged.gguf");
        std::fs::hard_link(&gguf_file, &hard_gguf).unwrap_or_else(|e| panic!("hardlink gguf: {e}"));
        assert!(matches!(
            cas.import_from_staging(&hard_gguf),
            Err(srx_llm::LlmError::WeightDigestMismatch { .. })
        ));

        // Hardlinked staged safetensors shard (nlink == 2) rejected.
        let hard_st_dir = root.join("hard-st");
        fs::create_dir_all(&hard_st_dir).unwrap_or_else(|e| panic!("mkdir hard-st: {e}"));
        let orig_shard = hard_st_dir.join("orig.bin");
        fs::write(&orig_shard, &shard1).unwrap_or_else(|e| panic!("write orig shard: {e}"));
        std::fs::hard_link(&orig_shard, hard_st_dir.join("model.safetensors"))
            .unwrap_or_else(|e| panic!("hardlink shard: {e}"));
        assert!(matches!(
            cas.import_safetensors_bundle_from_staging(&hard_st_dir),
            Err(srx_llm::LlmError::WeightDigestMismatch { .. })
        ));
    }

    let _ = fs::remove_dir_all(&root);
}
