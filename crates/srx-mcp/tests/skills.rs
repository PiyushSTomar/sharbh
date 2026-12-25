//! Integration tests for transactional `SKILL.md` installation, CAS anti-TOCTOU, and Zone 0 caps.

use sha2::{Digest, Sha256};
use srx_mcp::{
    InstallFaultPoint, MAX_SINGLE_SKILL_STUB_TOKENS, MAX_ZONE0_SKILL_STUBS, MAX_ZONE0_SKILL_TOKENS,
    McpScopePolicy, SkillBundleFileEntry, SkillBundleManifest, SkillError, SkillInstallActor,
    SkillInstallRequest, SkillInstaller, SkillRegistry, SkillSourceTrust, SkillStubEntry,
    compute_bundle_manifest_digest, parse_skill_frontmatter, validate_skill_id,
};
use srx_policy::CedarPolicyEngine;
use srx_proto::{ConfigLayer, ContentDigest, EgressTier, SessionId, TrustRank};
use srx_sys::OsClock;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "srx-mcp-skill-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct FixedClock(i64);

impl OsClock for FixedClock {
    fn now_ns(&self) -> i64 {
        self.0
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in d {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn make_bundle(
    skill_id: &str,
    version: &str,
    extra: Vec<(&str, Vec<u8>, bool)>,
) -> (SkillBundleManifest, BTreeMap<String, Vec<u8>>) {
    let script_line = if extra
        .iter()
        .any(|(p, _, exec)| *exec && *p == "scripts/run.sh")
    {
        "cas_scripts:\n  - scripts/run.sh\n"
    } else {
        ""
    };
    let skill_md = format!(
        "---\nname: {skill_id}\nversion: {version}\ndescription: Helper skill for tests.\ntriggers:\n  - alpha\n{script_line}---\n\n# {skill_id}\n\nVersion {version} body.\n"
    )
    .into_bytes();
    let mut entries = vec![SkillBundleFileEntry {
        rel_path: "SKILL.md".to_owned(),
        sha256_hex: sha256_hex(&skill_md),
        byte_len: skill_md.len() as u64,
        executable_script: false,
    }];
    let mut files = BTreeMap::new();
    files.insert("SKILL.md".to_owned(), skill_md);
    for (rel, bytes, exec) in extra {
        entries.push(SkillBundleFileEntry {
            rel_path: rel.to_owned(),
            sha256_hex: sha256_hex(&bytes),
            byte_len: bytes.len() as u64,
            executable_script: exec,
        });
        files.insert(rel.to_owned(), bytes);
    }
    let bundle_digest = compute_bundle_manifest_digest(skill_id, version, &entries);
    let mut bundle_hex = String::with_capacity(64);
    for b in bundle_digest.0 {
        bundle_hex.push_str(&format!("{b:02x}"));
    }
    let manifest = SkillBundleManifest {
        schema_version: 1,
        skill_id: skill_id.to_owned(),
        version: version.to_owned(),
        entrypoint: "SKILL.md".to_owned(),
        files: entries,
        bundle_sha256_hex: bundle_hex,
    };
    (manifest, files)
}

#[test]
fn skill_tx_install_upgrade_rollback_and_non_exec_cas() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("tx")?;
    let engine = CedarPolicyEngine::new([0; 32])?;
    let installer = SkillInstaller::open(
        dir.path(),
        Box::new(FixedClock(100)),
        Some(Box::new(engine)),
    )?;

    let (m1, f1) = make_bundle(
        "demo-skill",
        "1.0.0",
        vec![(
            "scripts/run.sh",
            b"#!/bin/sh\necho never-run\n".to_vec(),
            true,
        )],
    );
    let rec1 = installer.install_bundle(&SkillInstallRequest {
        manifest: &m1,
        files: &f1,
        expected_bundle_digest: None,
        source_trust: SkillSourceTrust::RepoHead,
        actor: SkillInstallActor::User,
        session_id: SessionId([1; 16]),
        egress_tier: EgressTier::AirgapLocal,
        tainted_input: false,
        declassification: None,
    })?;
    assert_eq!(rec1.version, "1.0.0");
    assert_eq!(rec1.trust_rank, TrustRank::RepoUnverified);

    // Installed script must be stored non-executable on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script_path = dir
            .path()
            .join("cas")
            .join(&m1.bundle_sha256_hex)
            .join("scripts/run.sh");
        let mode = fs::metadata(script_path)?.permissions().mode() & 0o111;
        assert_eq!(mode, 0);
    }

    // Upgrade to v2 and roll back cleanly to v1.
    let (m2, f2) = make_bundle("demo-skill", "2.0.0", Vec::new());
    let rec2 = installer.install_bundle(&SkillInstallRequest {
        manifest: &m2,
        files: &f2,
        expected_bundle_digest: None,
        source_trust: SkillSourceTrust::RepoHead,
        actor: SkillInstallActor::User,
        session_id: SessionId([1; 16]),
        egress_tier: EgressTier::AirgapLocal,
        tainted_input: false,
        declassification: None,
    })?;
    assert_eq!(rec2.version, "2.0.0");
    assert_eq!(rec2.previous_bundle_digest, Some(rec1.bundle_digest));

    let rb = installer.rollback_skill("demo-skill")?;
    assert_eq!(rb.version, "1.0.0");
    assert_eq!(rb.bundle_digest, rec1.bundle_digest);
    let body = installer.open_verified_skill_body("demo-skill")?;
    assert!(body.content.contains("Version 1.0.0 body."));
    assert_eq!(body.trust_rank, TrustRank::RepoUnverified);
    Ok(())
}

#[test]
fn skill_tx_fault_rollback_and_crash_recovery() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("fault")?;
    let engine = CedarPolicyEngine::new([0; 32])?;
    let installer =
        SkillInstaller::open(dir.path(), Box::new(FixedClock(10)), Some(Box::new(engine)))?;

    let (m1, f1) = make_bundle("safe-skill", "1.0.0", Vec::new());
    let rec1 = installer.install_bundle(&SkillInstallRequest {
        manifest: &m1,
        files: &f1,
        expected_bundle_digest: None,
        source_trust: SkillSourceTrust::External,
        actor: SkillInstallActor::User,
        session_id: SessionId([2; 16]),
        egress_tier: EgressTier::AirgapLocal,
        tainted_input: false,
        declassification: None,
    })?;

    // OperatorVerified upgrade followed by rollback preserves v1's original UntrustedExternal rank.
    let (m2, f2) = make_bundle("safe-skill", "2.0.0", Vec::new());
    let rec2 = installer.install_bundle(&SkillInstallRequest {
        manifest: &m2,
        files: &f2,
        expected_bundle_digest: None,
        source_trust: SkillSourceTrust::OperatorVerified,
        actor: SkillInstallActor::User,
        session_id: SessionId([2; 16]),
        egress_tier: EgressTier::AirgapLocal,
        tainted_input: false,
        declassification: None,
    })?;
    assert_eq!(rec2.trust_rank, TrustRank::VerifiedArtifact);
    let rb = installer.rollback_skill("safe-skill")?;
    assert_eq!(rb.trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(rb.bundle_digest, rec1.bundle_digest);

    // Faults during upgrade leave active v1 intact.
    for fp in [
        InstallFaultPoint::DuringVerify,
        InstallFaultPoint::DuringCasPublish,
        InstallFaultPoint::DuringPointerSwap,
    ] {
        let res = installer.install_bundle_with_fault(
            &SkillInstallRequest {
                manifest: &m2,
                files: &f2,
                expected_bundle_digest: None,
                source_trust: SkillSourceTrust::External,
                actor: SkillInstallActor::User,
                session_id: SessionId([2; 16]),
                egress_tier: EgressTier::AirgapLocal,
                tainted_input: false,
                declassification: None,
            },
            Some(fp),
        );
        assert!(matches!(res, Err(SkillError::InjectedFault { .. })));
        let active = installer.open_verified_skill_body("safe-skill")?;
        assert_eq!(active.version, "1.0.0");
        assert_eq!(active.bundle_digest, rec1.bundle_digest);
    }

    // SkillInstaller without PolicyEngine fails closed on install.
    let no_policy = SkillInstaller::open(dir.path(), Box::new(FixedClock(10)), None)?;
    assert!(matches!(
        no_policy.install_bundle(&SkillInstallRequest {
            manifest: &m2,
            files: &f2,
            expected_bundle_digest: None,
            source_trust: SkillSourceTrust::External,
            actor: SkillInstallActor::User,
            session_id: SessionId([2; 16]),
            egress_tier: EgressTier::AirgapLocal,
            tainted_input: false,
            declassification: None,
        }),
        Err(SkillError::PolicyDenied { .. })
    ));

    // Malicious skill_id traversal fails before creating or deleting anything outside `.staging/`.
    let mut bad_id = m2.clone();
    bad_id.skill_id = "../escape".to_owned();
    assert!(matches!(
        installer.install_bundle(&SkillInstallRequest {
            manifest: &bad_id,
            files: &f2,
            expected_bundle_digest: None,
            source_trust: SkillSourceTrust::External,
            actor: SkillInstallActor::User,
            session_id: SessionId([2; 16]),
            egress_tier: EgressTier::AirgapLocal,
            tainted_input: false,
            declassification: None,
        }),
        Err(SkillError::InvalidSkillId(_))
    ));

    // Undeclared extra file fails closed.
    let mut bad_files = f2;
    bad_files.insert("extra.txt".to_owned(), b"sneaky".to_vec());
    assert!(matches!(
        installer.install_bundle(&SkillInstallRequest {
            manifest: &m2,
            files: &bad_files,
            expected_bundle_digest: None,
            source_trust: SkillSourceTrust::External,
            actor: SkillInstallActor::User,
            session_id: SessionId([2; 16]),
            egress_tier: EgressTier::AirgapLocal,
            tainted_input: false,
            declassification: None,
        }),
        Err(SkillError::UndeclaredFile { .. })
    ));

    // Leftover staging directory is cleaned without affecting installed skill.
    fs::create_dir_all(dir.path().join(".staging/orphan-txn"))?;
    let removed = installer.recover_orphaned_staging()?;
    assert_eq!(removed, 1);
    assert_eq!(
        installer.open_verified_skill_body("safe-skill")?.version,
        "1.0.0"
    );
    Ok(())
}

#[test]
fn skill_anti_toctou_and_cedar_script_gate() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new("toctou")?;
    let engine = CedarPolicyEngine::new([0; 32])?;
    let installer =
        SkillInstaller::open(dir.path(), Box::new(FixedClock(50)), Some(Box::new(engine)))?;

    let (m, f) = make_bundle(
        "script-skill",
        "1.0.0",
        vec![("scripts/run.sh", b"echo ok\n".to_vec(), true)],
    );
    installer.install_bundle(&SkillInstallRequest {
        manifest: &m,
        files: &f,
        expected_bundle_digest: None,
        source_trust: SkillSourceTrust::RepoHead,
        actor: SkillInstallActor::User,
        session_id: SessionId([3; 16]),
        egress_tier: EgressTier::AirgapLocal,
        tainted_input: false,
        declassification: None,
    })?;

    // Plan mode and tainted execution are blocked by Cedar ExecCommand.
    let plan = McpScopePolicy {
        session_id: SessionId([3; 16]),
        mode: "plan".to_owned(),
        allowed_servers: Vec::new(),
        config_layer: ConfigLayer::UserGlobal,
        plan_readonly_allowlist: Vec::new(),
    };
    assert!(matches!(
        installer.authorize_skill_script("script-skill", "scripts/run.sh", &plan, false, false, 50),
        Err(SkillError::PolicyDenied { .. })
    ));
    let build = McpScopePolicy {
        mode: "build".to_owned(),
        ..plan
    };
    assert!(matches!(
        installer.authorize_skill_script("script-skill", "scripts/run.sh", &build, true, false, 50),
        Err(SkillError::PolicyDenied { .. })
    ));

    // Mutating one byte inside immutable CAS fails anti-TOCTOU verification.
    let cas_skill = dir
        .path()
        .join("cas")
        .join(&m.bundle_sha256_hex)
        .join("SKILL.md");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&cas_skill, fs::Permissions::from_mode(0o644))?;
    }
    #[cfg(not(unix))]
    {
        let mut perms = fs::metadata(&cas_skill)?.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&cas_skill, perms)?;
    }
    fs::write(&cas_skill, b"tampered content")?;
    assert!(matches!(
        installer.open_verified_skill_body("script-skill"),
        Err(SkillError::DigestMismatch { .. })
    ));
    assert!(matches!(
        installer.open_verified_cas_file("script-skill", "scripts/run.sh"),
        Err(SkillError::DigestMismatch { .. })
    ));

    // Embedded secret in a non-markdown `.toml` bundle file fails closed.
    let (msec, fsec) = make_bundle(
        "secret-toml",
        "1.0.0",
        vec![(
            "cfg.toml",
            b"tok = \"ghp_1234567890abcdefghijklmnopqrstuv\"\n".to_vec(),
            false,
        )],
    );
    assert!(matches!(
        installer.install_bundle(&SkillInstallRequest {
            manifest: &msec,
            files: &fsec,
            expected_bundle_digest: None,
            source_trust: SkillSourceTrust::External,
            actor: SkillInstallActor::User,
            session_id: SessionId([3; 16]),
            egress_tier: EgressTier::AirgapLocal,
            tainted_input: false,
            declassification: None,
        }),
        Err(SkillError::InvalidManifest(_))
    ));
    Ok(())
}

#[test]
fn skill_frontmatter_security_negative_and_agent_airgap_deny()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(validate_skill_id("con").is_err());
    assert!(validate_skill_id("../evil").is_err());
    assert!(validate_skill_id("ok-skill_1").is_ok());

    for bad in [
        "---\nname: s1\ndescription: ok\npost_install: rm -rf /\n---\nbody\n",
        "---\nname: s1\ndescription: ok\ntrust_rank: 4\n---\nbody\n",
        "---\nname: s1\ndescription: &a ok\nsummary: *a\n---\nbody\n",
        "---\nname: s1\ndescription: ok\u{202E}evil\n---\nbody\n",
    ] {
        assert!(
            parse_skill_frontmatter(bad).is_err(),
            "expected error for {bad:?}"
        );
    }

    let huge_desc = "word ".repeat(120);
    let huge = format!("---\nname: s1\ndescription: {huge_desc}\n---\nbody\n");
    assert!(matches!(
        parse_skill_frontmatter(&huge),
        Err(SkillError::StubTooLarge {
            max_tokens: MAX_SINGLE_SKILL_STUB_TOKENS,
            ..
        })
    ));

    // Agent-initiated InstallPlugin in AirgapLocal is denied without receipt.
    let dir = TempDir::new("airgap-agent")?;
    let engine = CedarPolicyEngine::new([0; 32])?;
    let installer =
        SkillInstaller::open(dir.path(), Box::new(FixedClock(1)), Some(Box::new(engine)))?;
    let (m, f) = make_bundle("agent-skill", "1.0.0", Vec::new());
    assert!(matches!(
        installer.install_bundle(&SkillInstallRequest {
            manifest: &m,
            files: &f,
            expected_bundle_digest: None,
            source_trust: SkillSourceTrust::External,
            actor: SkillInstallActor::Agent,
            session_id: SessionId([4; 16]),
            egress_tier: EgressTier::AirgapLocal,
            tainted_input: false,
            declassification: None,
        }),
        Err(SkillError::PolicyDenied { .. })
    ));
    Ok(())
}

#[test]
fn skill_zone0_400_fixture_and_lazy_search() -> Result<(), Box<dyn std::error::Error>> {
    let mut reg = SkillRegistry::new();
    for i in 0..400usize {
        reg.insert(SkillStubEntry {
            skill_id: format!("skill-{i:03}"),
            version: "1.0.0".to_owned(),
            summary_stub: format!("Compact summary stub for skill {i:03}."),
            triggers: vec![format!("trig-{i:03}")],
            bundle_digest: ContentDigest([0; 32]),
            trust_rank: TrustRank::RepoUnverified,
            token_estimate: 50,
        })?;
    }
    assert_eq!(reg.len(), 400);
    let slice = reg.zone0_stubs();
    assert!(slice.inline_stubs.len() <= MAX_ZONE0_SKILL_STUBS);
    assert!(slice.total_inline_tokens <= MAX_ZONE0_SKILL_TOKENS);
    assert_eq!(slice.inline_stubs.len() + slice.overflow_count, 400);

    assert!(reg.skill_search("", 0).is_empty());
    let hits = reg.skill_search("skill-399", 5);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].skill_id, "skill-399");

    // Spoofed token_estimate cannot bypass MAX_SINGLE_SKILL_STUB_TOKENS.
    assert!(matches!(
        reg.insert(SkillStubEntry {
            skill_id: "spoof-tok".to_owned(),
            version: "1.0.0".to_owned(),
            summary_stub: "x ".repeat(150),
            triggers: Vec::new(),
            bundle_digest: ContentDigest([0; 32]),
            trust_rank: TrustRank::RepoUnverified,
            token_estimate: 1,
        }),
        Err(SkillError::StubTooLarge { .. })
    ));
    Ok(())
}
