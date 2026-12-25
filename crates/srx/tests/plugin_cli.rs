#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srx plugin` CLI subcommands and `--safe-mode`.

use std::path::PathBuf;
use std::process::Command;
use uuid::Uuid;

fn srx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_srx")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-plugin-cli-{tag}-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn plugin_cli_end_to_end_and_safe_mode() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("e2e");
    let plugin_dir = base.join("lint");
    let state_dir = base.join("state");
    let foreign_dir = base.join("foreign");
    std::fs::create_dir_all(foreign_dir.join("hooks"))?;
    std::fs::write(foreign_dir.join("SKILL.md"), b"# Skill")?;
    std::fs::write(foreign_dir.join("hooks/pre.sh"), b"#!/bin/sh\necho hi")?;

    // init
    let out = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/lint",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // validate
    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        val_out.status.success(),
        "validate failed: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&val_out.stdout)?;
    let digest = val_json["bundle_cas_digest"]
        .as_str()
        .ok_or("missing bundle_cas_digest")?
        .to_owned();
    assert!(digest.starts_with("blake3:"));

    // preview
    let prev = Command::new(srx_bin())
        .args([
            "plugin",
            "preview",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(prev.status.success());

    // --safe-mode refuses install --activate
    let safe_fail = Command::new(srx_bin())
        .args([
            "--safe-mode",
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
        ])
        .output()?;
    assert!(!safe_fail.status.success());

    // install + activate
    let inst = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
            "--json",
        ])
        .output()?;
    assert!(
        inst.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&inst.stderr)
    );

    // list
    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(list.status.success());
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    assert_eq!(list_json["plugins"].as_array().map(Vec::len), Some(1));

    // approve
    let app = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "acme/lint",
            "--digest",
            &digest,
            "--repo",
            base.to_str().unwrap_or(""),
            "--surface",
            "cli",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        app.status.success(),
        "approve failed: {}",
        String::from_utf8_lossy(&app.stderr)
    );

    // explain
    let exp = Command::new(srx_bin())
        .args([
            "plugin",
            "explain",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(exp.status.success());

    // revoke
    let rev = Command::new(srx_bin())
        .args([
            "plugin",
            "revoke",
            "--kind",
            "plugin-id",
            "--value",
            "acme/lint",
            "--reason",
            "test-revoke",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rev.status.success(),
        "revoke failed: {}",
        String::from_utf8_lossy(&rev.stderr)
    );

    // remove
    let rm = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/lint",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rm.status.success(),
        "remove failed: {}",
        String::from_utf8_lossy(&rm.stderr)
    );

    // hooks --list
    let hooks = Command::new(srx_bin())
        .args(["plugin", "hooks", "--list", "--json"])
        .output()?;
    assert!(hooks.status.success());

    // import --from claude --dry-run
    let imp = Command::new(srx_bin())
        .args([
            "plugin",
            "import",
            "--from",
            "claude",
            foreign_dir.to_str().unwrap_or(""),
            "--dry-run",
            "--json",
        ])
        .output()?;
    assert!(
        imp.status.success(),
        "import failed: {}",
        String::from_utf8_lossy(&imp.stderr)
    );
    let imp_json: serde_json::Value = serde_json::from_slice(&imp.stdout)?;
    assert_eq!(imp_json["imported_clean_count"].as_u64(), Some(1));
    assert_eq!(imp_json["quarantined_shell_hook_count"].as_u64(), Some(1));

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_tap_sync_age_gate_and_verify_repo() -> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_policy::hub::{
        HubSnapshotSigningKeys, HubSnapshotVersions, build_signed_hub_snapshot, mirror_locator,
    };
    use srx_proto::{
        HUB_SNAPSHOT_SCHEMA_VERSION, HubArtifactClass, HubManifest, TufRevocationMetadata,
        TufRoleDelegation, TufRootMetadata,
    };
    use std::collections::BTreeMap;

    fn key_hex(sk: &SigningKey) -> String {
        sk.verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    let base = temp_dir("tap-repo");
    let state_dir = base.join("state");
    let plugin_dir = base.join("plug");
    let repo_dir = base.join("repo");
    std::fs::create_dir_all(repo_dir.join(".srx"))?;

    // Init & validate a local plugin for age-gate and verify-repo tests.
    let init_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/check",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init_ok.status.success());
    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(val_out.status.success());
    let digest = serde_json::from_slice::<serde_json::Value>(&val_out.stdout)?["bundle_cas_digest"]
        .as_str()
        .ok_or("missing digest")?
        .to_owned();

    // 72h witness age-gate rejects recent tap install, accepts explicit --bypass-age-gate --reason.
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;
    let blocked = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "sharbh-hub",
            "--tap-first-seen-secs",
            &(now_secs - 60).to_string(),
        ])
        .output()?;
    assert!(!blocked.status.success());

    let bypassed = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "sharbh-hub",
            "--tap-first-seen-secs",
            &(now_secs - 60).to_string(),
            "--bypass-age-gate",
            "--reason",
            "incident-hotfix",
        ])
        .output()?;
    assert!(
        bypassed.status.success(),
        "bypass failed: {}",
        String::from_utf8_lossy(&bypassed.stderr)
    );

    // verify-repo rejects path: source, rejects unapproved pin, passes once approved.
    std::fs::write(
        repo_dir.join(".srx/plugins.toml"),
        format!(
            "schema_version = 1\n[[plugins]]\nid = \"acme/check\"\ndigest = \"{digest}\"\nsource = \"path:./local\"\n"
        ),
    )?;
    assert!(
        !Command::new(srx_bin())
            .args([
                "plugin",
                "verify-repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    std::fs::write(
        repo_dir.join(".srx/plugins.toml"),
        format!(
            "schema_version = 1\n[[plugins]]\nid = \"acme/check\"\ndigest = \"{digest}\"\nsource = \"https://github.com/acme/check.git#rev=deadbeef\"\n"
        ),
    )?;
    assert!(
        !Command::new(srx_bin())
            .args([
                "plugin",
                "verify-repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new(srx_bin())
            .args([
                "plugin",
                "approve",
                "acme/check",
                "--digest",
                &digest,
                "--repo",
                repo_dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
            ])
            .output()?
            .status
            .success()
    );
    let ok_repo = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-repo",
            repo_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        ok_repo.status.success(),
        "verify-repo failed: {}",
        String::from_utf8_lossy(&ok_repo.stderr)
    );

    // Real Ed25519-signed Hub snapshot sync + list + rollback denial.
    let root_a = SigningKey::from_bytes(&[1u8; 32]);
    let root_b = SigningKey::from_bytes(&[2u8; 32]);
    let ts_sk = SigningKey::from_bytes(&[3u8; 32]);
    let snap_sk = SigningKey::from_bytes(&[4u8; 32]);
    let rev_sk = SigningKey::from_bytes(&[5u8; 32]);
    let skills_sk = SigningKey::from_bytes(&[6u8; 32]);
    let mut keys = BTreeMap::new();
    keys.insert("root-a".to_owned(), key_hex(&root_a));
    keys.insert("root-b".to_owned(), key_hex(&root_b));
    keys.insert("ts-1".to_owned(), key_hex(&ts_sk));
    keys.insert("snap-1".to_owned(), key_hex(&snap_sk));
    keys.insert("rev-1".to_owned(), key_hex(&rev_sk));
    keys.insert("skills-1".to_owned(), key_hex(&skills_sk));
    let mut targets = BTreeMap::new();
    targets.insert(
        HubArtifactClass::Skill,
        TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["skills-1".to_owned()],
        },
    );
    let root = TufRootMetadata {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        version: 1,
        expires_utc_secs: 2_000_000_000,
        keys,
        root: TufRoleDelegation {
            threshold: 2,
            key_ids: vec!["root-a".to_owned(), "root-b".to_owned()],
        },
        timestamp: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["ts-1".to_owned()],
        },
        snapshot: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["snap-1".to_owned()],
        },
        revocation: TufRoleDelegation {
            threshold: 1,
            key_ids: vec!["rev-1".to_owned()],
        },
        targets,
    };
    let manifest = HubManifest {
        schema_version: HUB_SNAPSHOT_SCHEMA_VERSION,
        id: "skills/demo".to_owned(),
        class: HubArtifactClass::Skill,
        version: "1.0.0".to_owned(),
        license_spdx: "MIT".to_owned(),
        sha256: "aa".repeat(32),
        byte_size: 16,
        chunk_size: 0,
        chunk_sha256s: vec![],
        mirrors: vec![mirror_locator(
            "https://hub.sharbh.dev/skills/demo.tar",
            None,
            "r2",
        )],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: None,
    };
    let mut targets_versions = BTreeMap::new();
    targets_versions.insert(HubArtifactClass::Skill, 1);
    let mut target_signing = BTreeMap::new();
    target_signing.insert(HubArtifactClass::Skill, vec![("skills-1", &skills_sk)]);
    let signing_keys = HubSnapshotSigningKeys {
        root: vec![("root-a", &root_a), ("root-b", &root_b)],
        timestamp: vec![("ts-1", &ts_sk)],
        snapshot: vec![("snap-1", &snap_sk)],
        revocation: vec![("rev-1", &rev_sk)],
        targets: target_signing,
    };
    let snap_v2 = build_signed_hub_snapshot(
        &root,
        &TufRevocationMetadata {
            epoch: 2,
            expires_utc_secs: 2_000_000_000,
            revoked_key_ids: vec!["old-key".to_owned()],
            revoked_manifest_sha256s: vec![],
        },
        std::slice::from_ref(&manifest),
        &HubSnapshotVersions {
            generated_utc_secs: 1_700_000_000,
            timestamp_version: 2,
            snapshot_version: 2,
            expires_utc_secs: 2_000_000_000,
            targets_versions: targets_versions.clone(),
        },
        &signing_keys,
    )?;
    let snap_v1 = build_signed_hub_snapshot(
        &root,
        &TufRevocationMetadata {
            epoch: 1,
            expires_utc_secs: 2_000_000_000,
            revoked_key_ids: vec![],
            revoked_manifest_sha256s: vec![],
        },
        &[manifest],
        &HubSnapshotVersions {
            generated_utc_secs: 1_700_000_000,
            timestamp_version: 1,
            snapshot_version: 1,
            expires_utc_secs: 2_000_000_000,
            targets_versions,
        },
        &signing_keys,
    )?;
    let root_path = base.join("root.json");
    let snap2_path = base.join("snap2.json");
    let snap1_path = base.join("snap1.json");
    std::fs::write(&root_path, serde_json::to_vec(&root)?)?;
    std::fs::write(&snap2_path, serde_json::to_vec(&snap_v2)?)?;
    std::fs::write(&snap1_path, serde_json::to_vec(&snap_v1)?)?;

    let sync_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "sync",
            "--tap-id",
            "sharbh-hub",
            "--snapshot",
            snap2_path.to_str().unwrap_or(""),
            "--root",
            root_path.to_str().unwrap_or(""),
            "--now-utc",
            "1800000000",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        sync_ok.status.success(),
        "tap sync failed: {}",
        String::from_utf8_lossy(&sync_ok.stderr)
    );
    let list_taps = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(list_taps.status.success());
    let taps_json: serde_json::Value = serde_json::from_slice(&list_taps.stdout)?;
    assert_eq!(taps_json["taps"][0]["crl_epoch"].as_u64(), Some(2));

    // Replaying older epoch=1 snapshot must fail closed.
    let rollback = Command::new(srx_bin())
        .args([
            "plugin",
            "tap",
            "sync",
            "--tap-id",
            "sharbh-hub",
            "--snapshot",
            snap1_path.to_str().unwrap_or(""),
            "--root",
            root_path.to_str().unwrap_or(""),
            "--now-utc",
            "1800000000",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!rollback.status.success());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_via_daemon_fails_closed_when_offline() -> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("via-daemon-offline");
    let out = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--via-daemon",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!out.status.success());
    assert!(!state_dir.join("srx-kernel.db").exists());
    let _ = std::fs::remove_dir_all(&state_dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn plugin_cli_rejects_symlink_manifests() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("symlink-reject");
    let real_manifest = base.join("real-plugin.toml");
    std::fs::write(
        &real_manifest,
        "schema_version = 1\nid = \"acme/sym\"\nname = \"sym\"\nversion = \"0.1.0\"\nspdx_license = \"MIT\"\ndescription = \"sym\"\n",
    )?;
    let bundle_dir = base.join("bundle");
    std::fs::create_dir_all(&bundle_dir)?;
    std::os::unix::fs::symlink(&real_manifest, bundle_dir.join("plugin.toml"))?;

    let val = Command::new(srx_bin())
        .args(["plugin", "validate", bundle_dir.to_str().unwrap_or("")])
        .output()?;
    assert!(
        !val.status.success(),
        "symlink plugin.toml must fail closed"
    );

    let repo_dir = base.join("repo");
    std::fs::create_dir_all(repo_dir.join(".srx"))?;
    let real_repo_cfg = base.join("real-plugins.toml");
    std::fs::write(&real_repo_cfg, "schema_version = 1\nplugins = []\n")?;
    std::os::unix::fs::symlink(&real_repo_cfg, repo_dir.join(".srx/plugins.toml"))?;
    let state_dir = base.join("state");

    let vr = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-repo",
            repo_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        !vr.status.success(),
        "symlink .srx/plugins.toml must fail closed"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[cfg(unix)]
#[test]
fn live_srxd_via_daemon_plugin_lifecycle() -> Result<(), Box<dyn std::error::Error>> {
    use std::process::Child;
    use std::time::{Duration, Instant};

    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let exe = std::env::current_exe()?;
    let srxd_bin = exe
        .ancestors()
        .map(|a| a.join("srxd"))
        .find(|c| c.is_file())
        .unwrap_or_else(|| {
            panic!(
                "missing srxd binary near {} (run `cargo build -p srxd --no-default-features` first)",
                exe.display()
            )
        });

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("sp-{}-{nanos:x}", std::process::id()));
    let state_dir = base.join("s");
    let work_dir = base.join("w");
    let plugin_dir = base.join("d");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&work_dir)?;

    let init_out = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/live",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        init_out.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let _srxd = ChildGuard(
        Command::new(&srxd_bin)
            .args([
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
                "--workspace",
                work_dir.to_str().unwrap_or(""),
            ])
            .spawn()?,
    );
    let sock_path = state_dir.join("client.sock");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !sock_path.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(sock_path.exists(), "srxd client.sock did not appear");

    // 1. Install via daemon.
    let inst = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            plugin_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        inst.status.success(),
        "install --via-daemon failed: {}",
        String::from_utf8_lossy(&inst.stderr)
    );

    // 2. List via daemon.
    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        list.status.success(),
        "list --via-daemon failed: {}",
        String::from_utf8_lossy(&list.stderr)
    );
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    assert_eq!(list_json["plugins"][0]["plugin_id"], "acme/live");
    let digest = list_json["plugins"][0]["bundle_cas_digest"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    assert!(digest.starts_with("blake3:"));

    // 3. Approve via daemon.
    let approve = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "acme/live",
            "--digest",
            &digest,
            "--repo",
            work_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        approve.status.success(),
        "approve --via-daemon failed: {}",
        String::from_utf8_lossy(&approve.stderr)
    );

    // 4. Explain via daemon.
    let explain = Command::new(srx_bin())
        .args([
            "plugin",
            "explain",
            "acme/live",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        explain.status.success(),
        "explain --via-daemon failed: {}",
        String::from_utf8_lossy(&explain.stderr)
    );
    let exp_json: serde_json::Value = serde_json::from_slice(&explain.stdout)?;
    assert_eq!(exp_json["plugin"]["plugin_id"], "acme/live");
    assert!(exp_json.get("cedar_decision").is_some());

    // 4b. Slots query via daemon returns empty live slot list.
    let slots = Command::new(srx_bin())
        .args([
            "plugin",
            "slots",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        slots.status.success(),
        "slots failed: {}",
        String::from_utf8_lossy(&slots.stderr)
    );
    let slots_json: serde_json::Value = serde_json::from_slice(&slots.stdout)?;
    assert_eq!(slots_json["safe_mode"], false);
    assert_eq!(slots_json["slots"].as_array().map(Vec::len), Some(0));

    // 4c. Offline unquarantine --via-daemon fails closed.
    let offline_dir = base.join("offline");
    let offline_unq = Command::new(srx_bin())
        .args([
            "plugin",
            "unquarantine",
            "acme/live",
            "--via-daemon",
            "--state-dir",
            offline_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!offline_unq.status.success());

    // 5. Revoke via daemon.
    let revoke = Command::new(srx_bin())
        .args([
            "plugin",
            "revoke",
            "--kind",
            "plugin-id",
            "--value",
            "acme/live",
            "--reason",
            "incident",
            "--epoch",
            "1",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        revoke.status.success(),
        "revoke --via-daemon failed: {}",
        String::from_utf8_lossy(&revoke.stderr)
    );

    // 6. Enable on revoked plugin must fail closed.
    let enable = Command::new(srx_bin())
        .args([
            "plugin",
            "enable",
            "acme/live",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
        ])
        .output()?;
    assert!(
        !enable.status.success(),
        "enable on revoked plugin must fail closed"
    );

    // 7. Remove via daemon -> Purged.
    let remove = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/live",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        remove.status.success(),
        "remove --via-daemon failed: {}",
        String::from_utf8_lossy(&remove.stderr)
    );
    let rm_json: serde_json::Value = serde_json::from_slice(&remove.stdout)?;
    assert_eq!(rm_json["state"], "Purged");

    drop(_srxd);
    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_lock_and_mirror_rewrite() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("lock-mirror");
    let bundle = base.join("lock-demo");
    let lock_path = base.join("plugins.lock");
    let mirror_cfg = base.join("mirrors.toml");

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/lock-demo",
            "--dir",
            bundle.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init.status.success());

    let locked = Command::new(srx_bin())
        .args([
            "plugin",
            "lock",
            bundle.to_str().unwrap_or(""),
            "--out",
            lock_path.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        locked.status.success(),
        "lock failed: {}",
        String::from_utf8_lossy(&locked.stderr)
    );
    let lock_json: serde_json::Value = serde_json::from_slice(&locked.stdout)?;
    assert_eq!(lock_json["plugin_id"], "acme/lock-demo");
    let lock_toml = std::fs::read_to_string(&lock_path)?;
    assert!(lock_toml.contains("schema_version = 1"));
    assert!(lock_toml.contains("blake3:"));

    // verify-lock passes on untouched bundle and fails after tampering.
    let vlock_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-lock",
            lock_path.to_str().unwrap_or(""),
            bundle.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        vlock_ok.status.success(),
        "verify-lock failed: {}",
        String::from_utf8_lossy(&vlock_ok.stderr)
    );
    let vlock_json: serde_json::Value = serde_json::from_slice(&vlock_ok.stdout)?;
    assert_eq!(vlock_json["verified"], true);

    std::fs::write(bundle.join("tamper.txt"), b"changed")?;
    let vlock_bad = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-lock",
            lock_path.to_str().unwrap_or(""),
            bundle.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!vlock_bad.status.success());
    let _ = std::fs::remove_file(bundle.join("tamper.txt"));

    // Adding a .cwasm artifact must cause lock to fail closed.
    std::fs::write(bundle.join("bad.cwasm"), b"precompiled")?;
    let bad_lock = Command::new(srx_bin())
        .args(["plugin", "lock", bundle.to_str().unwrap_or("")])
        .output()?;
    assert!(!bad_lock.status.success());

    // Longest-prefix HTTPS mirror rewrite succeeds; HTTP fails closed.
    std::fs::write(
        &mirror_cfg,
        "[plugins.mirrors]\n\"https://github.com/\" = \"https://mirror.corp/gh/\"\n\"https://github.com/SharbhDev/\" = \"https://mirror.corp/sharbh/\"\n",
    )?;
    let mirror_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "mirror",
            "https://github.com/SharbhDev/hub.git",
            "--config",
            mirror_cfg.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        mirror_ok.status.success(),
        "mirror failed: {}",
        String::from_utf8_lossy(&mirror_ok.stderr)
    );
    let mirror_json: serde_json::Value = serde_json::from_slice(&mirror_ok.stdout)?;
    assert_eq!(
        mirror_json["resolved"],
        "https://mirror.corp/sharbh/hub.git"
    );

    let mirror_http = Command::new(srx_bin())
        .args([
            "plugin",
            "mirror",
            "http://insecure.example/x",
            "--config",
            mirror_cfg.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!mirror_http.status.success());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_dev_and_reimport_detects_and_updates_drift() -> Result<(), Box<dyn std::error::Error>>
{
    let base = temp_dir("dev-reimport");
    let bundle = base.join("demo-pack");
    let lock_path = base.join("plugins.lock");
    let foreign = base.join("foreign-claude");

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/demo-pack",
            "--dir",
            bundle.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        init.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let dev = Command::new(srx_bin())
        .args(["plugin", "dev", bundle.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        dev.status.success(),
        "dev failed: {}",
        String::from_utf8_lossy(&dev.stderr)
    );
    let dev_json: serde_json::Value = serde_json::from_slice(&dev.stdout)?;
    assert_eq!(dev_json["mode"], "DEV-UNSIGNED");
    assert!(
        dev_json["bundle_merkle_blake3"]
            .as_str()
            .is_some_and(|s| s.starts_with("blake3:"))
    );

    let lock = Command::new(srx_bin())
        .args([
            "plugin",
            "lock",
            bundle.to_str().unwrap_or(""),
            "--out",
            lock_path.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        lock.status.success(),
        "lock failed: {}",
        String::from_utf8_lossy(&lock.stderr)
    );

    std::fs::create_dir_all(foreign.join("hooks"))?;
    std::fs::write(foreign.join("SKILL.md"), b"# Foreign skill\n")?;
    std::fs::write(foreign.join("hooks/pre.sh"), b"#!/bin/sh\necho hi\n")?;

    let check_drift = Command::new(srx_bin())
        .args([
            "plugin",
            "reimport",
            "--from",
            "claude",
            foreign.to_str().unwrap_or(""),
            "--lockfile",
            lock_path.to_str().unwrap_or(""),
            "--plugin-id",
            "acme/demo-pack",
            "--json",
        ])
        .output()?;
    assert!(
        check_drift.status.success(),
        "reimport check failed: {}",
        String::from_utf8_lossy(&check_drift.stderr)
    );
    let drift_json: serde_json::Value = serde_json::from_slice(&check_drift.stdout)?;
    assert_eq!(drift_json["drifted"], true);
    assert_eq!(drift_json["updated"], false);
    assert_eq!(drift_json["quarantined_shell_hook_count"], 1);

    let write_drift = Command::new(srx_bin())
        .args([
            "plugin",
            "reimport",
            "--from",
            "claude",
            foreign.to_str().unwrap_or(""),
            "--lockfile",
            lock_path.to_str().unwrap_or(""),
            "--plugin-id",
            "acme/demo-pack",
            "--write",
            "--json",
        ])
        .output()?;
    assert!(
        write_drift.status.success(),
        "reimport --write failed: {}",
        String::from_utf8_lossy(&write_drift.stderr)
    );
    let written_json: serde_json::Value = serde_json::from_slice(&write_drift.stdout)?;
    assert_eq!(written_json["drifted"], true);
    assert_eq!(written_json["updated"], true);
    assert_eq!(written_json["quarantined_shell_hook_count"], 1);

    let recheck = Command::new(srx_bin())
        .args([
            "plugin",
            "reimport",
            "--from",
            "claude",
            foreign.to_str().unwrap_or(""),
            "--lockfile",
            lock_path.to_str().unwrap_or(""),
            "--plugin-id",
            "acme/demo-pack",
            "--json",
        ])
        .output()?;
    assert!(
        recheck.status.success(),
        "reimport recheck failed: {}",
        String::from_utf8_lossy(&recheck.stderr)
    );
    let recheck_json: serde_json::Value = serde_json::from_slice(&recheck.stdout)?;
    assert_eq!(recheck_json["drifted"], false);
    assert_eq!(recheck_json["updated"], false);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_add_alias_installs_local_bundle() -> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("add-alias");
    let bundle = base.join("add-demo");
    let state = base.join("state");

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/add-demo",
            "--dir",
            bundle.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        init.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let add = Command::new(srx_bin())
        .args([
            "plugin",
            "add",
            bundle.to_str().unwrap_or(""),
            "--state-dir",
            state.to_str().unwrap_or(""),
            "--activate",
            "--json",
        ])
        .output()?;
    assert!(
        add.status.success(),
        "add alias failed: {}",
        String::from_utf8_lossy(&add.stderr)
    );

    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--state-dir",
            state.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        list.status.success(),
        "list failed: {}",
        String::from_utf8_lossy(&list.stderr)
    );
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    assert!(
        list_json["plugins"]
            .as_array()
            .is_some_and(|arr| arr.iter().any(|p| p["plugin_id"] == "acme/add-demo")),
        "expected acme/add-demo in plugin list: {list_json}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_ff172_oci_wasi_and_live_crl_gossip() -> Result<(), Box<dyn std::error::Error>> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!(
        "sp-c-{}-{:x}",
        std::process::id(),
        nanos & 0xFFFF_FFFF
    ));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base)?;

    // 1. parse-oci accepts digest-pinned URI and rejects mutable :latest tag.
    let digest = "ab".repeat(32);
    let oci_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "parse-oci",
            &format!("oci://ghcr.io/sharbhdev/plugins/lint@sha256:{digest}"),
            "--json",
        ])
        .output()?;
    assert!(
        oci_ok.status.success(),
        "parse-oci failed: {}",
        String::from_utf8_lossy(&oci_ok.stderr)
    );
    let oci_json: serde_json::Value = serde_json::from_slice(&oci_ok.stdout)?;
    assert_eq!(oci_json["registry"], "ghcr.io");

    let oci_bad = Command::new(srx_bin())
        .args([
            "plugin",
            "parse-oci",
            "oci://ghcr.io/sharbhdev/plugins/lint:latest",
        ])
        .output()?;
    assert!(!oci_bad.status.success());

    // 2. verify-wasi accepts valid v2 proof and rejects cross-world escalation.
    let ok_proof_path = base.join("proof-ok.json");
    let bad_proof_path = base.join("proof-bad.json");
    let ok_proof = serde_json::json!({
        "wit_world": "sharbh:core/ui-slot-provider@2.0.0",
        "declared_capabilities": [
            "sharbh:core/cas-store@2.0.0",
            "sharbh:core/policy-gate@2.0.0",
            "sharbh:core/ui-slot-host@2.0.0"
        ],
        "cedar_policy_sha256": "a".repeat(64),
        "max_fuel_budget": 1000000,
        "max_linear_memory_bytes": 16777216,
        "max_wall_timeout_ms": 5000,
        "max_table_elements": 1024
    });
    std::fs::write(&ok_proof_path, serde_json::to_vec(&ok_proof)?)?;
    let wasi_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-wasi",
            ok_proof_path.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        wasi_ok.status.success(),
        "verify-wasi failed: {}",
        String::from_utf8_lossy(&wasi_ok.stderr)
    );

    let mut bad_proof = ok_proof;
    bad_proof["declared_capabilities"] = serde_json::json!(["sharbh:core/tool-host@2.0.0"]);
    std::fs::write(&bad_proof_path, serde_json::to_vec(&bad_proof)?)?;
    let wasi_bad = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-wasi",
            bad_proof_path.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!wasi_bad.status.success());

    // 3. Signed Ed25519 CRL gossip verify + live srxd 0x0F0C ingest + anti-rollback.
    let key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
    let pub_hex: String = key
        .verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let bad_pub_hex = "00".repeat(32);
    let now_ns = 1_800_000_000i64 * 1_000_000_000;
    let mut env = srx_collab::PluginCrlGossipEnvelope {
        tap_id: "hub".to_owned(),
        epoch: 1,
        issued_ns: now_ns,
        expires_ns: now_ns + 3_600 * 1_000_000_000,
        revoked_plugin_ids: vec!["acme/crl-live".to_owned()],
        revoked_bundle_digests: vec![],
        revoked_signer_pins: vec![],
        signer_pubkey: [0u8; 32],
        sshsig_armor: String::new(),
    };
    srx_collab::sign_plugin_crl_gossip(&mut env, &key)?;
    let env_path = base.join("crl-e1.json");
    std::fs::write(&env_path, serde_json::to_vec(&env)?)?;

    let crl_verify_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "crl",
            "verify",
            env_path.to_str().unwrap_or(""),
            "--pubkey-hex",
            &pub_hex,
            "--now-ns",
            &(now_ns + 10).to_string(),
            "--json",
        ])
        .output()?;
    assert!(
        crl_verify_ok.status.success(),
        "crl verify failed: {}",
        String::from_utf8_lossy(&crl_verify_ok.stderr)
    );
    let crl_verify_bad = Command::new(srx_bin())
        .args([
            "plugin",
            "crl",
            "verify",
            env_path.to_str().unwrap_or(""),
            "--pubkey-hex",
            &bad_pub_hex,
            "--now-ns",
            &(now_ns + 10).to_string(),
        ])
        .output()?;
    assert!(!crl_verify_bad.status.success());

    let state_dir = base.join("s");
    let work_dir = base.join("w");
    let bundle = base.join("b");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&work_dir)?;
    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/crl-live",
            "--dir",
            bundle.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init.status.success());

    struct ChildGuard(std::process::Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let exe = std::env::current_exe()?;
    let srxd_bin = exe
        .ancestors()
        .map(|a| a.join("srxd"))
        .find(|c| c.is_file())
        .unwrap_or_else(|| {
            panic!(
                "missing srxd binary near {} (run `cargo build -p srxd --no-default-features` first)",
                exe.display()
            )
        });
    let _srxd = ChildGuard(
        Command::new(&srxd_bin)
            .args([
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
                "--workspace",
                work_dir.to_str().unwrap_or(""),
            ])
            .spawn()?,
    );
    let sock_path = state_dir.join("client.sock");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !sock_path.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let install = Command::new(srx_bin())
        .args([
            "plugin",
            "add",
            bundle.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        install.status.success(),
        "install --via-daemon failed: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let ingest = Command::new(srx_bin())
        .args([
            "plugin",
            "crl",
            "ingest",
            env_path.to_str().unwrap_or(""),
            "--pubkey-hex",
            &pub_hex,
            "--now-ns",
            &(now_ns + 20).to_string(),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--json",
        ])
        .output()?;
    assert!(
        ingest.status.success(),
        "crl ingest --via-daemon failed: {}",
        String::from_utf8_lossy(&ingest.stderr)
    );
    let ingest_json: serde_json::Value = serde_json::from_slice(&ingest.stdout)?;
    assert_eq!(ingest_json["epoch"], 1);
    assert_eq!(ingest_json["plugins_revoked"], 1);

    // Enabling revoked plugin fails closed.
    let enable = Command::new(srx_bin())
        .args([
            "plugin",
            "enable",
            "acme/crl-live",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
        ])
        .output()?;
    assert!(!enable.status.success());

    // Replaying epoch 1 fails closed (anti-rollback).
    let replay = Command::new(srx_bin())
        .args([
            "plugin",
            "crl",
            "ingest",
            env_path.to_str().unwrap_or(""),
            "--pubkey-hex",
            &pub_hex,
            "--now-ns",
            &(now_ns + 30).to_string(),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--via-daemon",
        ])
        .output()?;
    assert!(!replay.status.success());

    drop(_srxd);
    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_ff172_offline_sigstore_verify_and_rekor_witness_precedence()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_policy::{
        OFFLINE_SIGSTORE_SCHEMA_VERSION, OfflineSigstoreTrustedRoot, TrustedSignerIdentity,
        sign_offline_sigstore_bundle,
    };

    let base = temp_dir("ff172-sigstore");
    let bundle_dir = base.join("sig-demo");
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/sig-demo",
            "--dir",
            bundle_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init.status.success());

    let validate = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            bundle_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        validate.status.success(),
        "validate failed: {}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&validate.stdout)?;
    let raw_jcs_sha = val_json["manifest_jcs_sha256"]
        .as_str()
        .ok_or("missing manifest_jcs_sha256")?;
    let jcs_sha = raw_jcs_sha.strip_prefix("sha256:").unwrap_or(raw_jcs_sha);

    let signer_seed = [0x33u8; 32];
    let tlog_seed = [0x44u8; 32];
    let signer_pk_hex: String = SigningKey::from_bytes(&signer_seed)
        .verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let tlog_pk_hex: String = SigningKey::from_bytes(&tlog_seed)
        .verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let root = OfflineSigstoreTrustedRoot {
        schema_version: OFFLINE_SIGSTORE_SCHEMA_VERSION,
        tlog_id: "rekor-local-1".to_owned(),
        tlog_origin: "rekor.sharbh.test".to_owned(),
        tlog_public_key_hex: tlog_pk_hex,
        signer_identities: vec![TrustedSignerIdentity {
            id: "ci@sharbh.test".to_owned(),
            public_key_hex: signer_pk_hex,
            valid_from_secs: None,
            valid_until_secs: None,
        }],
    };
    let root_path = base.join("trusted-root.json");
    std::fs::write(&root_path, serde_json::to_vec(&root)?)?;

    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs() as i64;
    let fresh_secs = now_secs - 3_600; // 1 h old
    let aged_secs = now_secs - (100 * 3_600); // 100 h old
    let peers: [&[u8]; 2] = [b"other-entry-0", b"other-entry-1"];

    let fresh_bundle = sign_offline_sigstore_bundle(
        &root.tlog_id,
        &root.tlog_origin,
        "ci@sharbh.test",
        jcs_sha,
        fresh_secs,
        &signer_seed,
        &tlog_seed,
        &peers,
        1,
    )?;
    let fresh_path = base.join("bundle-fresh.json");
    std::fs::write(&fresh_path, serde_json::to_vec(&fresh_bundle)?)?;

    let aged_bundle = sign_offline_sigstore_bundle(
        &root.tlog_id,
        &root.tlog_origin,
        "ci@sharbh.test",
        jcs_sha,
        aged_secs,
        &signer_seed,
        &tlog_seed,
        &peers,
        1,
    )?;
    let aged_path = base.join("bundle-aged.json");
    std::fs::write(&aged_path, serde_json::to_vec(&aged_bundle)?)?;

    // 1. CLI verify-sigstore succeeds and returns exact rekor_integrated_ns.
    let vs_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-sigstore",
            "--bundle",
            fresh_path.to_str().unwrap_or(""),
            "--trusted-root",
            root_path.to_str().unwrap_or(""),
            "--artifact-sha256",
            jcs_sha,
            "--json",
        ])
        .output()?;
    assert!(
        vs_ok.status.success(),
        "verify-sigstore failed: {}",
        String::from_utf8_lossy(&vs_ok.stderr)
    );
    let vs_json: serde_json::Value = serde_json::from_slice(&vs_ok.stdout)?;
    assert_eq!(vs_json["rekor_integrated_ns"], fresh_secs * 1_000_000_000);

    // 2. Tampered bundle fails closed.
    let mut tampered = fresh_bundle.clone();
    tampered.artifact_signature_hex = "00".repeat(64);
    let tampered_path = base.join("bundle-tampered.json");
    std::fs::write(&tampered_path, serde_json::to_vec(&tampered)?)?;
    let vs_bad = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-sigstore",
            "--bundle",
            tampered_path.to_str().unwrap_or(""),
            "--trusted-root",
            root_path.to_str().unwrap_or(""),
            "--artifact-sha256",
            jcs_sha,
        ])
        .output()?;
    assert!(!vs_bad.status.success());

    // 3. Fresh Rekor witness (1 h) overrides backdated official tap (100 h) -> BLOCKED.
    let blocked = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            bundle_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "official",
            "--tap-first-seen-secs",
            &aged_secs.to_string(),
            "--sigstore-bundle",
            fresh_path.to_str().unwrap_or(""),
            "--sigstore-root",
            root_path.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        !blocked.status.success(),
        "expected fresh Rekor witness to block install"
    );

    // 4. Aged Rekor witness (100 h) passes witness age-gate -> SUCCEEDS.
    let allowed = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            bundle_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--tap-id",
            "official",
            "--tap-first-seen-secs",
            &aged_secs.to_string(),
            "--sigstore-bundle",
            aged_path.to_str().unwrap_or(""),
            "--sigstore-root",
            root_path.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        allowed.status.success(),
        "expected aged Rekor witness to allow install: {}",
        String::from_utf8_lossy(&allowed.stderr)
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_doctor_reports_cuj6_cas_zone0_and_cedar_ids() -> Result<(), Box<dyn std::error::Error>>
{
    let base = temp_dir("doctor-cuj6");
    let bundle_dir = base.join("doc-demo");
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir)?;

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/doc-demo",
            "--dir",
            bundle_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init.status.success());

    let install = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            bundle_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
        ])
        .output()?;
    assert!(
        install.status.success(),
        "install failed: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let doctor = Command::new(srx_bin())
        .args([
            "doctor",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        doctor.status.success(),
        "doctor failed: {}",
        String::from_utf8_lossy(&doctor.stderr)
    );
    let doc: serde_json::Value = serde_json::from_slice(&doctor.stdout)?;
    let plugins = &doc["plugins"];
    assert_eq!(plugins["installed"], 1);
    assert_eq!(plugins["active"], 1);
    assert_eq!(plugins["cas_digests_valid"], 1);
    assert_eq!(plugins["cas_digests_invalid"], 0);
    assert_eq!(plugins["zone0_max_stubs"], 8);
    assert_eq!(plugins["zone0_max_tokens"], 600);
    assert!(plugins["cedar_plugin_policy_ids"].is_array());

    // Revoking adds inv-11a determining Cedar policy ID.
    let revoke = Command::new(srx_bin())
        .args([
            "plugin",
            "revoke",
            "--kind",
            "plugin-id",
            "--value",
            "acme/doc-demo",
            "--reason",
            "cuj6 test",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(revoke.status.success());

    let doctor_revoked = Command::new(srx_bin())
        .args([
            "doctor",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(doctor_revoked.status.success());
    let doc_rev: serde_json::Value = serde_json::from_slice(&doctor_revoked.stdout)?;
    let ids = doc_rev["plugins"]["cedar_plugin_policy_ids"]
        .as_array()
        .ok_or("missing cedar_plugin_policy_ids")?;
    assert!(
        ids.iter()
            .any(|v| v.as_str() == Some("inv-11a-plugin-revoked-or-quarantined-forbid")),
        "expected inv-11a in {ids:?}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_theme_wcag_safety_capsule_and_pull_oci_guards()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("theme-and-pull-oci");

    // 1. Valid passive theme bundle passes srx plugin validate.
    let ok_dir = base.join("theme-ok");
    std::fs::create_dir_all(&ok_dir)?;
    std::fs::write(
        ok_dir.join("plugin.toml"),
        "schema_version = 1\nid = \"acme/theme-ok\"\nname = \"Theme OK\"\nversion = \"0.1.0\"\nspdx_license = \"MIT\"\nthemes = [\"colors.toml\"]\n",
    )?;
    std::fs::write(
        ok_dir.join("colors.toml"),
        "[colors]\nfg = \"#F5F5F5\"\nbg = \"#121212\"\n",
    )?;
    let ok_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            ok_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        ok_out.status.success(),
        "valid theme failed: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json: serde_json::Value = serde_json::from_slice(&ok_out.stdout)?;
    assert_eq!(ok_json["valid"], true);

    // 2. Low-contrast theme fails with WCAG error.
    let low_dir = base.join("theme-low");
    std::fs::create_dir_all(&low_dir)?;
    std::fs::write(
        low_dir.join("plugin.toml"),
        "schema_version = 1\nid = \"acme/theme-low\"\nname = \"Theme Low\"\nversion = \"0.1.0\"\nspdx_license = \"MIT\"\nthemes = [\"colors.toml\"]\n",
    )?;
    std::fs::write(
        low_dir.join("colors.toml"),
        "[colors]\nfg = \"#777777\"\nbg = \"#888888\"\n",
    )?;
    let low_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            low_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(!low_out.status.success());
    let low_err = String::from_utf8_lossy(&low_out.stderr);
    assert!(low_err.contains("WCAG"), "unexpected stderr: {low_err}");

    // 3. SafetyCapsuleLock override fails closed.
    let cap_dir = base.join("theme-capsule");
    std::fs::create_dir_all(&cap_dir)?;
    std::fs::write(
        cap_dir.join("plugin.toml"),
        "schema_version = 1\nid = \"acme/theme-cap\"\nname = \"Theme Cap\"\nversion = \"0.1.0\"\nspdx_license = \"MIT\"\nthemes = [\"colors.toml\"]\n",
    )?;
    std::fs::write(
        cap_dir.join("colors.toml"),
        "[colors]\nfg = \"#FFFFFF\"\nbg = \"#000000\"\ncedar_deny = \"#000000\"\n",
    )?;
    let cap_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            cap_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(!cap_out.status.success());
    let cap_err = String::from_utf8_lossy(&cap_out.stderr);
    assert!(
        cap_err.contains("SafetyCapsuleLock"),
        "unexpected stderr: {cap_err}"
    );

    // 4. srx plugin pull-oci --dry-run --json emits matching OciPullSpecFile payload.
    let digest = "a".repeat(64);
    let pinned_uri = format!("oci://ghcr.io/sharbh/demo@sha256:{digest}");
    let out_blob = base.join("demo.wasm");
    let dry_out = Command::new(srx_bin())
        .args([
            "plugin",
            "pull-oci",
            &pinned_uri,
            "--out",
            out_blob.to_str().unwrap_or(""),
            "--egress",
            "internet",
            "--allow-registry",
            "ghcr.io",
            "--allow-redirect-host",
            "objects.githubusercontent.com",
            "--dry-run",
            "--json",
        ])
        .output()?;
    assert!(
        dry_out.status.success(),
        "pull-oci --dry-run failed: {}",
        String::from_utf8_lossy(&dry_out.stderr)
    );
    let dry_json: serde_json::Value = serde_json::from_slice(&dry_out.stdout)?;
    assert_eq!(dry_json["dry_run"], true);
    assert_eq!(dry_json["registry"], "ghcr.io");
    assert_eq!(dry_json["digest_sha256"], digest);
    assert_eq!(dry_json["spec"]["oci_ref"], pinned_uri);
    assert_eq!(dry_json["spec"]["allowed_registries"][0], "ghcr.io");
    assert_eq!(
        dry_json["spec"]["allowed_redirect_hosts"][0],
        "objects.githubusercontent.com"
    );
    assert_eq!(dry_json["spec"]["max_redirects"], 5);
    assert_eq!(dry_json["spec"]["allow_lan_rfc1918"], false);

    // 5. Missing --allow-registry fails closed.
    let no_reg = Command::new(srx_bin())
        .args([
            "plugin",
            "pull-oci",
            &pinned_uri,
            "--out",
            out_blob.to_str().unwrap_or(""),
            "--egress",
            "internet",
            "--dry-run",
        ])
        .output()?;
    assert!(!no_reg.status.success());

    // 6. Unpinned tag fails closed.
    let unpinned = Command::new(srx_bin())
        .args([
            "plugin",
            "pull-oci",
            "oci://ghcr.io/sharbh/demo:latest",
            "--out",
            out_blob.to_str().unwrap_or(""),
            "--egress",
            "internet",
            "--allow-registry",
            "ghcr.io",
            "--dry-run",
        ])
        .output()?;
    assert!(!unpinned.status.success());

    // 7. Non-dry-run default AirgapLocal fails closed.
    let airgap = Command::new(srx_bin())
        .args([
            "plugin",
            "pull-oci",
            &pinned_uri,
            "--out",
            out_blob.to_str().unwrap_or(""),
            "--allow-registry",
            "ghcr.io",
        ])
        .output()?;
    assert!(!airgap.status.success());
    let airgap_err = String::from_utf8_lossy(&airgap.stderr);
    assert!(
        airgap_err.contains("AirgapLocal"),
        "unexpected stderr: {airgap_err}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_cuj1_cas_stage_legacy_json_doctor_and_committed_head_verify_repo()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("cuj1-legacy-cas-head");
    let legacy_dir = base.join("legacy-bundle");
    let state_dir = base.join("state");
    let plain_repo = base.join("plain-repo");
    let git_repo = base.join("git-repo");
    std::fs::create_dir_all(&legacy_dir)?;
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(plain_repo.join(".srx"))?;
    std::fs::create_dir_all(git_repo.join(".srx"))?;

    // 1. Legacy plugin.json bridge (no plugin.toml).
    let legacy_json = serde_json::json!({
        "id": "old-demo",
        "name": "Old Demo",
        "version": "0.1.0",
        "description": "Legacy JSON bundle",
        "skills": [],
        "rules": [],
        "mcp_servers": [],
        "sidecars": [],
        "enabled": true
    });
    std::fs::write(
        legacy_dir.join("plugin.json"),
        serde_json::to_vec_pretty(&legacy_json)?,
    )?;

    let val_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            legacy_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        val_out.status.success(),
        "legacy validate failed: {}",
        String::from_utf8_lossy(&val_out.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&val_out.stdout)?;
    assert_eq!(val_json["valid"], true);
    assert_eq!(val_json["plugin_id"], "legacy/old-demo");
    assert_eq!(val_json["deprecated_plugin_json"], true);
    let val_warnings = val_json["warnings"]
        .as_array()
        .ok_or("missing warnings array")?;
    assert!(
        val_warnings
            .iter()
            .any(|w| w.as_str().is_some_and(|s| s.contains("plugin.json"))),
        "expected plugin.json warning, got {val_warnings:?}"
    );

    // 2. Install stages 0700 CAS copy on disk and surfaces legacy warning.
    let inst_out = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            legacy_dir.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--activate",
            "--json",
        ])
        .output()?;
    assert!(
        inst_out.status.success(),
        "legacy install failed: {}",
        String::from_utf8_lossy(&inst_out.stderr)
    );
    let inst_json: serde_json::Value = serde_json::from_slice(&inst_out.stdout)?;
    assert_eq!(inst_json["deprecated_plugin_json"], true);
    let digest = inst_json["bundle_cas_digest"]
        .as_str()
        .ok_or("missing bundle_cas_digest")?
        .to_owned();
    let hex = digest
        .strip_prefix("blake3:")
        .ok_or("expected blake3: prefix")?;
    let cas_dir = state_dir.join("plugins").join("cas").join(hex);
    assert!(
        cas_dir.is_dir(),
        "expected CAS dir at {}",
        cas_dir.display()
    );
    assert_eq!(
        inst_json["cas_dir"].as_str(),
        Some(cas_dir.to_str().unwrap_or(""))
    );

    // 3. srx doctor reports valid CAS digest and legacy plugin.json warning.
    let doc_out = Command::new(srx_bin())
        .args([
            "doctor",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        doc_out.status.success(),
        "doctor failed: {}",
        String::from_utf8_lossy(&doc_out.stderr)
    );
    let doc_json: serde_json::Value = serde_json::from_slice(&doc_out.stdout)?;
    assert_eq!(doc_json["plugins"]["cas_digests_valid"], 1);
    assert_eq!(doc_json["plugins"]["cas_digests_invalid"], 0);
    let legacy_warns = doc_json["plugins"]["legacy_plugin_json_warnings"]
        .as_array()
        .ok_or("missing legacy_plugin_json_warnings")?;
    assert!(
        legacy_warns.iter().any(|w| {
            w.as_str()
                .is_some_and(|s| s.contains("legacy/old-demo") && s.contains("deprecated"))
        }),
        "expected legacy warning for legacy/old-demo, got {legacy_warns:?}"
    );

    // 4. PlainFolder verify-repo --require-committed-head fails closed.
    let repo_toml_d1 = format!(
        "schema_version = 1\n\n[[plugins]]\nid = \"legacy/old-demo\"\ndigest = \"{digest}\"\nsource = \"https://github.com/acme/old-demo.git\"\n"
    );
    std::fs::write(plain_repo.join(".srx").join("plugins.toml"), &repo_toml_d1)?;
    let plain_out = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-repo",
            plain_repo.to_str().unwrap_or(""),
            "--require-committed-head",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(!plain_out.status.success());
    let plain_err = String::from_utf8_lossy(&plain_out.stderr);
    assert!(
        plain_err.contains("PlainFolder"),
        "expected PlainFolder rejection, got {plain_err}"
    );

    // 5. Committed HEAD verify-repo ignores uncommitted working-tree tampering.
    let git_init = Command::new("git")
        .args(["-C", git_repo.to_str().unwrap_or(""), "init", "-q"])
        .output()?;
    assert!(git_init.status.success());
    std::fs::write(git_repo.join(".srx").join("plugins.toml"), &repo_toml_d1)?;
    let git_add = Command::new("git")
        .args([
            "-C",
            git_repo.to_str().unwrap_or(""),
            "add",
            ".srx/plugins.toml",
        ])
        .output()?;
    assert!(git_add.status.success());
    let git_commit = Command::new("git")
        .args([
            "-C",
            git_repo.to_str().unwrap_or(""),
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-q",
            "-m",
            "pin legacy plugin",
        ])
        .output()?;
    assert!(
        git_commit.status.success(),
        "test git commit failed: {}",
        String::from_utf8_lossy(&git_commit.stderr)
    );
    let approve = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "legacy/old-demo",
            "--digest",
            &digest,
            "--repo",
            git_repo.to_str().unwrap_or(""),
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        approve.status.success(),
        "approve failed: {}",
        String::from_utf8_lossy(&approve.stderr)
    );

    // Overwrite working tree without committing.
    let tampered_toml = format!(
        "schema_version = 1\n\n[[plugins]]\nid = \"legacy/old-demo\"\ndigest = \"blake3:{}\"\nsource = \"https://github.com/acme/old-demo.git\"\n",
        "0".repeat(64)
    );
    std::fs::write(git_repo.join(".srx").join("plugins.toml"), tampered_toml)?;
    let verify_head = Command::new(srx_bin())
        .args([
            "plugin",
            "verify-repo",
            git_repo.to_str().unwrap_or(""),
            "--require-committed-head",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        verify_head.status.success(),
        "verify-repo HEAD failed: {}",
        String::from_utf8_lossy(&verify_head.stderr)
    );
    let vh_json: serde_json::Value = serde_json::from_slice(&verify_head.stdout)?;
    assert_eq!(vh_json["ok"], true);
    assert_eq!(vh_json["source"], "committed_head");
    assert_eq!(vh_json["unapproved"], serde_json::json!([]));

    // 6. On-disk CAS tamper is detected by srx doctor.
    let cas_manifest = cas_dir.join("plugin.json");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&cas_manifest, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::write(&cas_manifest, b"{\"tampered\":true}")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&cas_manifest, std::fs::Permissions::from_mode(0o400))?;
    }
    let doc_tampered = Command::new(srx_bin())
        .args([
            "doctor",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(doc_tampered.status.success());
    let dt_json: serde_json::Value = serde_json::from_slice(&doc_tampered.stdout)?;
    assert_eq!(dt_json["plugins"]["cas_digests_valid"], 0);
    assert_eq!(dt_json["plugins"]["cas_digests_invalid"], 1);

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_remove_reclaims_unreferenced_cas_and_hooks_reports_agents_yaml()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("cas-gc-and-hooks");
    let state_dir = base.join("state");
    let ws_dir = base.join("workspace");
    let bundle_a = base.join("gc-a");
    let bundle_b = base.join("gc-b");
    let bundle_c = base.join("gc-c");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&ws_dir)?;

    let install_one = |id: &str,
                       dir: &std::path::Path|
     -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
        let init = Command::new(srx_bin())
            .args(["plugin", "init", id, "--dir", dir.to_str().unwrap_or("")])
            .output()?;
        assert!(init.status.success());
        let inst = Command::new(srx_bin())
            .args([
                "plugin",
                "install",
                dir.to_str().unwrap_or(""),
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
                "--activate",
                "--json",
            ])
            .output()?;
        assert!(
            inst.status.success(),
            "install {id} failed: {}",
            String::from_utf8_lossy(&inst.stderr)
        );
        let j: serde_json::Value = serde_json::from_slice(&inst.stdout)?;
        let cas = j["cas_dir"].as_str().ok_or("missing cas_dir")?;
        Ok(std::path::PathBuf::from(cas))
    };

    // 1. Removing acme/cas-gc-a reclaims its unreferenced CAS dir.
    let cas_a = install_one("acme/cas-gc-a", &bundle_a)?;
    assert!(cas_a.is_dir());
    let rm_a = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/cas-gc-a",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        rm_a.status.success(),
        "remove a failed: {}",
        String::from_utf8_lossy(&rm_a.stderr)
    );
    let rm_a_json: serde_json::Value = serde_json::from_slice(&rm_a.stdout)?;
    assert_eq!(rm_a_json["state"], "Purged");
    assert_eq!(rm_a_json["cas_reclaimed_dirs"], 1);
    assert!(!cas_a.exists(), "expected CAS dir A to be reclaimed");

    // 2. Removing acme/cas-gc-c leaves active acme/cas-gc-b CAS dir intact.
    let cas_b = install_one("acme/cas-gc-b", &bundle_b)?;
    let cas_c = install_one("acme/cas-gc-c", &bundle_c)?;
    assert!(cas_b.is_dir());
    assert!(cas_c.is_dir());
    let rm_c = Command::new(srx_bin())
        .args([
            "plugin",
            "remove",
            "acme/cas-gc-c",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(rm_c.status.success());
    let rm_c_json: serde_json::Value = serde_json::from_slice(&rm_c.stdout)?;
    assert_eq!(rm_c_json["cas_reclaimed_dirs"], 1);
    assert!(!cas_c.exists(), "expected CAS dir C to be reclaimed");
    assert!(cas_b.is_dir(), "expected active CAS dir B to remain intact");

    // 3. srx plugin hooks --list --workspace inspects .agents/hooks.yaml safely.
    let hooks_absent = Command::new(srx_bin())
        .args([
            "plugin",
            "hooks",
            "--list",
            "--workspace",
            ws_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(hooks_absent.status.success());
    let ha_json: serde_json::Value = serde_json::from_slice(&hooks_absent.stdout)?;
    assert_eq!(ha_json["agents_hooks_present"], false);
    assert!(ha_json["agents_hooks_bytes"].is_null());

    std::fs::create_dir_all(ws_dir.join(".agents"))?;
    let hooks_body = b"version: 1\nhooks: []\n";
    std::fs::write(ws_dir.join(".agents").join("hooks.yaml"), hooks_body)?;
    let hooks_present = Command::new(srx_bin())
        .args([
            "plugin",
            "hooks",
            "--list",
            "--workspace",
            ws_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(hooks_present.status.success());
    let hp_json: serde_json::Value = serde_json::from_slice(&hooks_present.stdout)?;
    assert_eq!(hp_json["agents_hooks_present"], true);
    assert_eq!(hp_json["agents_hooks_bytes"], hooks_body.len());

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_rejects_disguised_native_wasm_component_and_accepts_portable()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("wasm-magic-cli");
    let ok_dir = base.join("wasm-ok");
    let bad_dir = base.join("wasm-bad");
    std::fs::create_dir_all(&ok_dir)?;
    std::fs::create_dir_all(&bad_dir)?;

    let manifest = "schema_version = 1\nid = \"acme/wasm-demo\"\nname = \"Wasm Demo\"\nversion = \"0.1.0\"\nspdx_license = \"MIT\"\nwasm_components = [\"plugin.wasm\"]\n";
    std::fs::write(ok_dir.join("plugin.toml"), manifest)?;
    std::fs::write(
        ok_dir.join("plugin.wasm"),
        [0x00u8, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00],
    )?;

    let ok_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            ok_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        ok_out.status.success(),
        "valid portable wasm failed: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );

    std::fs::write(bad_dir.join("plugin.toml"), manifest)?;
    std::fs::write(bad_dir.join("plugin.wasm"), b"\x7fELF\x02\x01\x01\x00")?;
    let bad_out = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            bad_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(!bad_out.status.success());
    let bad_err = String::from_utf8_lossy(&bad_out.stderr);
    assert!(
        bad_err.contains("precompiled"),
        "expected precompiled rejection, got {bad_err}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn cli_plugin_validate_enforces_language_bundle_queries_and_lsp_profile()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("lang-bundle-cli");
    let dir = base.join("lang-plug");
    std::fs::create_dir_all(dir.join("queries"))?;
    let manifest = r#"
schema_version = 1
id = "acme/lang-cli"
name = "Lang CLI"
version = "0.1.0"
spdx_license = "MIT"
languages = ["queries/highlights.scm", "lsp.toml"]
"#;
    let good_lsp = r#"
language_id = "demo"
command = "/usr/local/bin/demo-lsp"
args = ["--stdio"]
file_extensions = [".dm"]
sandbox_tier = "Tier2OsSandbox"
max_rss_bytes = 67108864
"#;
    std::fs::write(dir.join("plugin.toml"), manifest)?;
    std::fs::write(
        dir.join("queries/highlights.scm"),
        "(identifier) @variable\n",
    )?;
    std::fs::write(dir.join("lsp.toml"), good_lsp)?;

    let ok_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        ok_out.status.success(),
        "valid language bundle failed: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json: serde_json::Value = serde_json::from_slice(&ok_out.stdout)?;
    assert_eq!(ok_json["valid"], true);

    std::fs::write(
        dir.join("lsp.toml"),
        good_lsp.replace("/usr/local/bin/demo-lsp", "sh"),
    )?;
    let bad_lsp_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(!bad_lsp_out.status.success());

    std::fs::write(dir.join("lsp.toml"), good_lsp)?;
    std::fs::write(
        dir.join("queries/highlights.scm"),
        b"\x7fELF\x02\x01\x01\x00",
    )?;
    let bad_elf_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(!bad_elf_out.status.success());
    let elf_err = String::from_utf8_lossy(&bad_elf_out.stderr);
    assert!(
        elf_err.contains("NG-7"),
        "expected NG-7 error, got {elf_err}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_add_hub_coordinate_fails_closed_under_airgap_and_validates_coordinate()
-> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::temp_dir().join(format!("srx-plugin-hub-coord-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base)?;
    let state_dir = base.join("state");

    let airgap = Command::new(srx_bin())
        .args([
            "plugin",
            "add",
            "hub/themes/aranya@0.0.1",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(
        !airgap.status.success(),
        "expected AirgapLocal default to block Hub coordinate install"
    );
    let stderr = String::from_utf8_lossy(&airgap.stderr);
    assert!(
        stderr.contains("--egress-tier internet_relay"),
        "expected actionable egress-tier hint, got: {stderr}"
    );
    assert!(
        !state_dir.join("plugins").join("cas").exists(),
        "AirgapLocal failure must not write CAS entries"
    );
    assert!(
        !state_dir.join("srx-kernel.db").exists(),
        "AirgapLocal failure must not create kernel DB"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn cli_plugin_validate_enforces_skills_rules_hooks_mcp_and_ui_slots()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("decl-assets-cli");
    let dir = base.join("decl-plug");
    for sub in ["rules", "agents", "hooks", "mcp", "ui"] {
        std::fs::create_dir_all(dir.join(sub))?;
    }
    let manifest = r#"
schema_version = 1
id = "acme/decl-cli"
name = "Decl CLI"
version = "0.1.0"
spdx_license = "MIT"
skills = ["SKILL.md"]
rules = ["rules/style.md"]
subagents = ["agents/review.md"]
hooks = ["hooks/pre.toml"]
mcp_servers = ["mcp/server.toml"]
ui_slots = ["ui/chip.json"]
"#;
    let good_rule = "# Style\nKeep functions short.\n";
    let good_slot = r#"{"schema_version":1,"plugin_id":"acme/decl-cli","slot_id":"chip","title":"Status","nodes":[{"Text":"Ready"}]}"#;
    std::fs::write(dir.join("plugin.toml"), manifest)?;
    std::fs::write(
        dir.join("SKILL.md"),
        "---\nname: cli-skill\ndescription: Manual helper\n---\n# Skill\n",
    )?;
    std::fs::write(dir.join("rules/style.md"), good_rule)?;
    std::fs::write(dir.join("agents/review.md"), "# Review\nCheck PR diffs.\n")?;
    std::fs::write(
        dir.join("hooks/pre.toml"),
        "event = \"PreToolUse\"\ncommand = \"/usr/local/bin/check\"\n",
    )?;
    std::fs::write(
        dir.join("mcp/server.toml"),
        "command = \"/usr/local/bin/demo-mcp\"\n",
    )?;
    std::fs::write(dir.join("ui/chip.json"), good_slot)?;

    let ok_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        ok_out.status.success(),
        "valid declarative bundle failed: {}",
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let ok_json: serde_json::Value = serde_json::from_slice(&ok_out.stdout)?;
    assert_eq!(ok_json["valid"], true);

    std::fs::write(
        dir.join("ui/chip.json"),
        good_slot.replace("acme/decl-cli", "other/evil"),
    )?;
    let spoof_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(!spoof_out.status.success());

    std::fs::write(dir.join("ui/chip.json"), good_slot)?;
    std::fs::write(
        dir.join("rules/style.md"),
        "token = ghp_1234567890abcdefghijklmnop\n",
    )?;
    let secret_out = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(!secret_out.status.success());
    let secret_err = String::from_utf8_lossy(&secret_out.stderr);
    assert!(
        secret_err.contains("K-INV-12"),
        "expected K-INV-12 secret error, got {secret_err}"
    );

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_init_starter_template_validates_and_dev_watch_reloads_and_recovers()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead as _, BufReader};
    use std::process::Stdio;

    let base = temp_dir("starter-watch");
    let dir = base.join("starter");

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/starter-demo",
            "--template",
            "starter",
            "--dir",
            dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        init.status.success(),
        "init --template starter failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    let init_json: serde_json::Value = serde_json::from_slice(&init.stdout)?;
    assert_eq!(init_json["template"], "starter");
    for rel in [
        "plugin.toml",
        "SKILL.md",
        "rules/conventions.md",
        "ui/status.json",
        "queries/highlights.scm",
    ] {
        assert!(dir.join(rel).is_file(), "missing starter file: {rel}");
    }

    let validate = Command::new(srx_bin())
        .args(["plugin", "validate", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        validate.status.success(),
        "validate starter failed: {}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&validate.stdout)?;
    assert_eq!(val_json["valid"], true);

    let preview = Command::new(srx_bin())
        .args(["plugin", "preview", dir.to_str().unwrap_or(""), "--json"])
        .output()?;
    assert!(
        preview.status.success(),
        "preview starter failed: {}",
        String::from_utf8_lossy(&preview.stderr)
    );

    let mut child = Command::new(srx_bin())
        .args([
            "plugin",
            "dev",
            dir.to_str().unwrap_or(""),
            "--watch",
            "--poll-ms",
            "50",
            "--max-reloads",
            "2",
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("missing piped stdout")?;
    let mut reader = BufReader::new(stdout);

    let mut line0 = String::new();
    reader.read_line(&mut line0)?;
    let ev0: serde_json::Value = serde_json::from_str(&line0)?;
    assert_eq!(ev0["mode"], "DEV-UNSIGNED");
    assert_eq!(ev0["event"], "initial");
    assert_eq!(ev0["valid"], true);

    std::fs::write(
        dir.join("rules/conventions.md"),
        "token = ghp_1234567890abcdefghijklmnop\n",
    )?;
    let mut line1 = String::new();
    reader.read_line(&mut line1)?;
    let ev1: serde_json::Value = serde_json::from_str(&line1)?;
    assert_eq!(ev1["event"], "error");
    assert_eq!(ev1["valid"], false);
    assert!(
        ev1["error"].as_str().unwrap_or("").contains("K-INV-12"),
        "expected K-INV-12 error, got {ev1}"
    );

    std::fs::write(
        dir.join("rules/conventions.md"),
        "# Conventions\n\nKeep functions concise and pure.\n",
    )?;
    let mut line2 = String::new();
    reader.read_line(&mut line2)?;
    let ev2: serde_json::Value = serde_json::from_str(&line2)?;
    assert_eq!(ev2["event"], "reload");
    assert_eq!(ev2["valid"], true);
    assert_eq!(ev2["reload_count"], 2);
    assert_ne!(ev2["bundle_merkle_blake3"], ev0["bundle_merkle_blake3"]);

    let status = child.wait()?;
    assert!(status.success(), "dev --watch exited with {status}");

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_init_and_lock_reject_symlink_targets_and_traversal()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("hardening-sym");
    let escape_out = Command::new(srx_bin())
        .args(["plugin", "init", "acme/bad", "--dir", "../escape"])
        .output()?;
    assert!(!escape_out.status.success());

    let valid_dir = base.join("valid");
    let init_ok = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/valid-demo",
            "--dir",
            valid_dir.to_str().unwrap_or(""),
        ])
        .output()?;
    assert!(init_ok.status.success());

    #[cfg(unix)]
    {
        let victim = base.join("victim.txt");
        std::fs::write(&victim, "untouched")?;

        let sym_manifest_dir = base.join("sym-manifest");
        std::fs::create_dir_all(&sym_manifest_dir)?;
        std::os::unix::fs::symlink(&victim, sym_manifest_dir.join("plugin.toml"))?;
        let out1 = Command::new(srx_bin())
            .args([
                "plugin",
                "init",
                "acme/bad",
                "--template",
                "starter",
                "--dir",
                sym_manifest_dir.to_str().unwrap_or(""),
            ])
            .output()?;
        assert!(!out1.status.success());
        assert_eq!(std::fs::read_to_string(&victim)?, "untouched");

        let real_rules = base.join("real-rules");
        std::fs::create_dir_all(&real_rules)?;
        let sym_rules_dir = base.join("sym-rules");
        std::fs::create_dir_all(&sym_rules_dir)?;
        std::os::unix::fs::symlink(&real_rules, sym_rules_dir.join("rules"))?;
        let out2 = Command::new(srx_bin())
            .args([
                "plugin",
                "init",
                "acme/bad",
                "--template",
                "starter",
                "--dir",
                sym_rules_dir.to_str().unwrap_or(""),
            ])
            .output()?;
        assert!(!out2.status.success());

        let sym_lock = base.join("plugins.lock");
        std::os::unix::fs::symlink(&victim, &sym_lock)?;
        let lock_out = Command::new(srx_bin())
            .args([
                "plugin",
                "lock",
                valid_dir.to_str().unwrap_or(""),
                "--out",
                sym_lock.to_str().unwrap_or(""),
            ])
            .output()?;
        assert!(!lock_out.status.success());
        assert_eq!(std::fs::read_to_string(&victim)?, "untouched");

        let sym_dev = base.join("dev-sym");
        std::os::unix::fs::symlink(&valid_dir, &sym_dev)?;
        let dev_out = Command::new(srx_bin())
            .args(["plugin", "dev", sym_dev.to_str().unwrap_or("")])
            .output()?;
        assert!(!dev_out.status.success());
    }

    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn live_srxd_plugin_dev_watch_hot_reloads_cas_and_daemon_state()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::{BufRead as _, BufReader};
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let exe = std::env::current_exe()?;
    let srxd_bin = exe
        .ancestors()
        .map(|a| a.join("srxd"))
        .find(|c| c.is_file())
        .unwrap_or_else(|| {
            panic!(
                "missing srxd binary near {} (run `cargo build -p srxd --no-default-features` first)",
                exe.display()
            )
        });

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("sd-{}-{nanos:x}", std::process::id()));
    let state_dir = base.join("s");
    let work_dir = base.join("w");
    let plugin_dir = base.join("d");
    let offline_dir = base.join("o");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&work_dir)?;
    std::fs::create_dir_all(&offline_dir)?;

    let init = Command::new(srx_bin())
        .args([
            "plugin",
            "init",
            "acme/hot-dev",
            "--template",
            "starter",
            "--dir",
            plugin_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        init.status.success(),
        "init starter failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let offline = Command::new(srx_bin())
        .args([
            "plugin",
            "dev",
            plugin_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--state-dir",
            offline_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        !offline.status.success(),
        "single-shot dev --via-daemon must fail closed when srxd is offline"
    );

    let _srxd = ChildGuard(
        Command::new(&srxd_bin)
            .args([
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
                "--workspace",
                work_dir.to_str().unwrap_or(""),
            ])
            .spawn()?,
    );
    let sock_path = state_dir.join("client.sock");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !sock_path.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(sock_path.exists(), "srxd client.sock did not appear");

    let mut child = Command::new(srx_bin())
        .args([
            "plugin",
            "dev",
            plugin_dir.to_str().unwrap_or(""),
            "--watch",
            "--via-daemon",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--poll-ms",
            "50",
            "--max-reloads",
            "1",
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("missing piped stdout")?;
    let mut reader = BufReader::new(stdout);

    let mut line0 = String::new();
    reader.read_line(&mut line0)?;
    let ev0: serde_json::Value = serde_json::from_str(&line0)?;
    assert_eq!(ev0["event"], "initial", "got {ev0}");
    assert_eq!(ev0["valid"], true);
    assert_eq!(ev0["daemon_staged"], true);
    assert_eq!(ev0["daemon_state"], "Dormant");

    std::fs::write(
        plugin_dir.join("rules/conventions.md"),
        "# Conventions\n\nKeep changes atomic and verified.\n",
    )?;
    let mut line1 = String::new();
    reader.read_line(&mut line1)?;
    let ev1: serde_json::Value = serde_json::from_str(&line1)?;
    assert_eq!(ev1["event"], "reload", "got {ev1}");
    assert_eq!(ev1["valid"], true);
    assert_eq!(ev1["reload_count"], 1);
    assert_eq!(ev1["daemon_staged"], true);
    assert_eq!(ev1["daemon_state"], "Dormant");
    assert_ne!(ev1["bundle_merkle_blake3"], ev0["bundle_merkle_blake3"]);

    let status = child.wait()?;
    assert!(
        status.success(),
        "dev --watch --via-daemon exited with {status}"
    );

    let list = Command::new(srx_bin())
        .args([
            "plugin",
            "list",
            "--via-daemon",
            "--state-dir",
            state_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        list.status.success(),
        "plugin list --via-daemon failed: {}",
        String::from_utf8_lossy(&list.stderr)
    );
    let list_json: serde_json::Value = serde_json::from_slice(&list.stdout)?;
    let plugins = list_json["plugins"]
        .as_array()
        .ok_or("missing plugins array")?;
    let entry = plugins
        .iter()
        .find(|p| p["plugin_id"] == "acme/hot-dev")
        .ok_or("missing acme/hot-dev in live srxd plugin list")?;
    assert_eq!(entry["bundle_cas_digest"], ev1["bundle_merkle_blake3"]);
    assert_eq!(entry["state"], "Dormant");

    drop(_srxd);
    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn plugin_cli_validates_and_runs_committed_scenarios_plugin_showcase()
-> Result<(), Box<dyn std::error::Error>> {
    use std::path::Path;
    use std::process::Child;
    use std::time::{Duration, Instant};

    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let fixture_dir = root.join("scenarios/plugin");
    let scenario_yaml = root.join("scenarios/plugin.yaml");
    assert!(fixture_dir.is_dir(), "missing scenarios/plugin fixture dir");
    assert!(scenario_yaml.is_file(), "missing scenarios/plugin.yaml");
    let yaml_raw = std::fs::read_to_string(&scenario_yaml)?;
    assert!(yaml_raw.contains("VER-PLUG-01"));
    assert!(yaml_raw.contains("example/showcase"));

    let validate = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            fixture_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        validate.status.success(),
        "validate scenarios/plugin failed: {}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let val_json: serde_json::Value = serde_json::from_slice(&validate.stdout)?;
    assert_eq!(val_json["valid"], true);
    assert_eq!(val_json["plugin_id"], "example/showcase");
    let digest = val_json["bundle_cas_digest"]
        .as_str()
        .ok_or("missing bundle_cas_digest")?
        .to_owned();

    let preview = Command::new(srx_bin())
        .args([
            "plugin",
            "preview",
            fixture_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        preview.status.success(),
        "preview scenarios/plugin failed: {}",
        String::from_utf8_lossy(&preview.stderr)
    );

    let dev = Command::new(srx_bin())
        .args([
            "plugin",
            "dev",
            fixture_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        dev.status.success(),
        "dev scenarios/plugin failed: {}",
        String::from_utf8_lossy(&dev.stderr)
    );
    let dev_json: serde_json::Value = serde_json::from_slice(&dev.stdout)?;
    assert_eq!(dev_json["mode"], "DEV-UNSIGNED");
    assert_eq!(dev_json["contributions"]["skills"], 1);
    assert_eq!(dev_json["contributions"]["rules"], 1);
    assert_eq!(dev_json["contributions"]["subagents"], 1);
    assert_eq!(dev_json["contributions"]["ui_slots"], 1);
    assert_eq!(dev_json["contributions"]["languages"], 1);
    assert_eq!(dev_json["contributions"]["themes"], 0);
    assert_eq!(dev_json["contributions"]["wasm_components"], 1);

    let theme_dir = root.join("scenarios/theme");
    let theme_val = Command::new(srx_bin())
        .args([
            "plugin",
            "validate",
            theme_dir.to_str().unwrap_or(""),
            "--json",
        ])
        .output()?;
    assert!(
        theme_val.status.success(),
        "validate scenarios/theme failed: {}",
        String::from_utf8_lossy(&theme_val.stderr)
    );
    let theme_json: serde_json::Value = serde_json::from_slice(&theme_val.stdout)?;
    assert_eq!(theme_json["valid"], true);
    assert_eq!(theme_json["plugin_id"], "example/calm-theme");

    let exe = std::env::current_exe()?;
    let srxd_bin = exe
        .ancestors()
        .map(|a| a.join("srxd"))
        .find(|c| c.is_file())
        .unwrap_or_else(|| {
            panic!(
                "missing srxd binary near {} (run `cargo build -p srxd --no-default-features` first)",
                exe.display()
            )
        });
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("sc-{}-{nanos:x}", std::process::id()));
    let state_dir = base.join("s");
    let work_dir = base.join("w");
    std::fs::create_dir_all(&state_dir)?;
    std::fs::create_dir_all(&work_dir)?;

    let _srxd = ChildGuard(
        Command::new(&srxd_bin)
            .args([
                "--state-dir",
                state_dir.to_str().unwrap_or(""),
                "--workspace",
                work_dir.to_str().unwrap_or(""),
            ])
            .spawn()?,
    );
    let sock_path = state_dir.join("client.sock");
    let deadline = Instant::now() + Duration::from_secs(5);
    while !sock_path.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(sock_path.exists(), "srxd client.sock did not appear");

    let state_str = state_dir.to_str().unwrap_or("");
    let work_str = work_dir.to_str().unwrap_or("");

    let install = Command::new(srx_bin())
        .args([
            "plugin",
            "install",
            fixture_dir.to_str().unwrap_or(""),
            "--via-daemon",
            "--state-dir",
            state_str,
            "--json",
        ])
        .output()?;
    assert!(
        install.status.success(),
        "install showcase failed: {}",
        String::from_utf8_lossy(&install.stderr)
    );

    let approve = Command::new(srx_bin())
        .args([
            "plugin",
            "approve",
            "example/showcase",
            "--digest",
            &digest,
            "--repo",
            work_str,
            "--via-daemon",
            "--state-dir",
            state_str,
            "--json",
        ])
        .output()?;
    assert!(
        approve.status.success(),
        "approve showcase failed: {}",
        String::from_utf8_lossy(&approve.stderr)
    );

    for (args, expected_state) in [
        (
            vec![
                "plugin",
                "enable",
                "example/showcase",
                "--via-daemon",
                "--state-dir",
                state_str,
                "--json",
            ],
            Some("Active"),
        ),
        (
            vec![
                "plugin",
                "explain",
                "example/showcase",
                "--via-daemon",
                "--state-dir",
                state_str,
                "--json",
            ],
            None,
        ),
        (
            vec![
                "plugin",
                "revoke",
                "--kind",
                "plugin-id",
                "--value",
                "example/showcase",
                "--reason",
                "showcase-cleanup",
                "--via-daemon",
                "--state-dir",
                state_str,
                "--json",
            ],
            Some("Revoked"),
        ),
        (
            vec![
                "plugin",
                "remove",
                "example/showcase",
                "--via-daemon",
                "--state-dir",
                state_str,
                "--json",
            ],
            Some("Purged"),
        ),
    ] {
        let out = Command::new(srx_bin()).args(&args).output()?;
        assert!(
            out.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        if let Some(expected) = expected_state {
            let body: serde_json::Value = serde_json::from_slice(&out.stdout)?;
            assert_eq!(body["state"], expected, "{args:?} unexpected state: {body}");
        }
    }

    drop(_srxd);
    let _ = std::fs::remove_dir_all(&base);
    Ok(())
}
