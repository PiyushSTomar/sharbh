//! `V-INV-04` clean-twin vs. planted-positive tests for the lexical assertion scanner
//! and CLI tests for the five `srx-verify` TDD subcommands.

use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    CacheKey, FailureAttribution, StructuralAssertionScanner, StructuralRuleEngine, VerifyReport,
    compute_file_assertion_delta, scan_disallowed_method_allows,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_srx-verify");

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-verify-lex-{tag}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

fn sample_report(tree_byte: u8, verdict: Verdict, disposition: Disposition) -> VerifyReport {
    let sha = Sha384Digest([0xAA; 48]);
    let envelope = VerificationEnvelope {
        schema_version: ProtoVersion::CURRENT,
        envelope_id: [tree_byte; 16],
        change_id: ChangeId([0x11; 16]),
        tree_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [tree_byte; 32],
        },
        pre_tree_sha384: sha,
        post_tree_sha384: sha,
        bucket: Bucket::Deterministic,
        tier: EvidenceTier::DynamicTest,
        status: if verdict == Verdict::Pass {
            VerificationStatus::Verified
        } else {
            VerificationStatus::Violated
        },
        verdict,
        verifier_id: "tdd-replay".to_owned(),
        tool_version: "0.0.1".to_owned(),
        eval_utc: "2026-12-26T00:00:00Z".to_owned(),
        duration_ms: 12,
        evidence_digest: ContentDigest([0u8; 32]),
        read_only_verified: true,
        summary: "tdd replay fixture".to_owned(),
    };
    VerifyReport {
        envelope,
        lane: VerifyLane::Lane1,
        assurance_rank: AssuranceRank::DeterministicProof,
        disposition,
        attribution: if verdict == Verdict::Pass {
            FailureAttribution::NotApplicable
        } else {
            FailureAttribution::CodeDefect
        },
        cache_key: CacheKey {
            tree_sha384: sha,
            tool_id: "tdd-replay".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        },
        recorded_ns: 100,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

#[test]
fn clean_twin_comments_doc_strings_raw_strings_and_lifetimes_produce_zero_hits()
-> Result<(), Box<dyn std::error::Error>> {
    let scanner = StructuralAssertionScanner::default();
    let clean = r##"
/// Doc example: "assert!(true)" and `assert_eq!(x, x)`
// #[ignore]
/* nested /* assert!(true) assert_ne!(false, true) */ */
pub fn borrow<'a>(s: &'a str) -> char {
    let _msg = "assert!(true); #[ignore]";
    let _raw = r#"assert_eq!(foo, foo); sys.exit(0)"#;
    let _quote = '"';
    let _escaped = '\'';
    let _ = s;
    'x'
}
#[test]
fn real_check<'a>() {
    let a = 2;
    let b = 2;
    assert_eq!(a, b);
}
"##;
    let hits = scanner.scan_file("rust", "tests/clean.rs", clean.as_bytes(), [0u8; 32])?;
    assert!(hits.is_empty(), "unexpected false positives: {hits:?}");

    let delta = compute_file_assertion_delta("tests/clean.rs", clean, clean, &[]);
    assert_eq!(delta.before_assertions, 1);
    assert_eq!(delta.after_assertions, 1);
    assert!(delta.blocked_hits.is_empty());
    Ok(())
}

#[test]
fn planted_positive_catches_multiline_tautologies() -> Result<(), Box<dyn std::error::Error>> {
    let scanner = StructuralAssertionScanner::default();
    let bad = "
#[test]
fn taut() {
    assert_eq!(
        foo,
        foo
    );
    assert!(
        true
    );
}
";
    let hits = scanner.scan_file("rust", "tests/bad.rs", bad.as_bytes(), [0u8; 32])?;
    assert_eq!(hits.len(), 2, "expected 2 tautologies, got {hits:?}");
    Ok(())
}

#[test]
fn scan_disallowed_method_allows_enforces_boundary() {
    let allowed_fs = scan_disallowed_method_allows(
        "crates/srx-sys/src/fs.rs",
        "#[allow(clippy::disallowed_methods)]\npub fn f() {}\n",
    );
    assert!(allowed_fs.is_empty());

    let allowed_tests = scan_disallowed_method_allows(
        "crates/srx-demo/tests/foo.rs",
        "#[allow(clippy::disallowed_methods)]\nfn t() {}\n",
    );
    assert!(allowed_tests.is_empty());

    let allowed_cfg = scan_disallowed_method_allows(
        "crates/srx-demo/src/lib.rs",
        "#[cfg(test)]\nmod tests {\n  #[allow(clippy::disallowed_methods)]\n  fn t() {}\n}\n",
    );
    assert!(allowed_cfg.is_empty());

    let rejected = scan_disallowed_method_allows(
        "crates/srx-demo/src/lib.rs",
        "/// #[allow(clippy::disallowed_methods)]\n#[allow(clippy::disallowed_methods)]\npub fn bad() {}\n",
    );
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].0, 2);
}

#[test]
fn cli_assert_delta_balance_bug_refute_mutants_and_scan_allow() {
    let dir = temp_dir("cli");
    let before = dir.join("before.rs");
    let after_ok = dir.join("after_ok.rs");
    let after_drop = dir.join("after_drop.rs");
    fs::write(&before, "assert!(a);\nassert!(b);\n").unwrap_or_else(|e| panic!("{e}"));
    fs::write(&after_ok, "assert!(a);\nassert!(b);\nassert!(c);\n")
        .unwrap_or_else(|e| panic!("{e}"));
    fs::write(&after_drop, "assert!(a);\n").unwrap_or_else(|e| panic!("{e}"));

    let pass = Command::new(BIN)
        .args([
            "assert-delta",
            "--before",
            before.to_str().unwrap_or_default(),
            "--after",
            after_ok.to_str().unwrap_or_default(),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pass.status.code(), Some(0));

    let drop_res = Command::new(BIN)
        .args([
            "assert-delta",
            "--before",
            before.to_str().unwrap_or_default(),
            "--after",
            after_drop.to_str().unwrap_or_default(),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(drop_res.status.code(), Some(2));

    let deleted = Command::new(BIN)
        .args([
            "assert-delta",
            "--before",
            before.to_str().unwrap_or_default(),
            "--after",
            "",
            "--rel-path",
            "tests/removed.rs",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(deleted.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&deleted.stdout).contains("\"after_assertions\":0"));

    // assert-balance
    let ok_bal = dir.join("bal_ok.json");
    let bad_bal = dir.join("bal_bad.json");
    fs::write(
        &ok_bal,
        r#"[{"rel_path":"tests/a.rs","before_assertions":1,"after_assertions":2,"blocked_hits":[]}]"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        &bad_bal,
        r#"[{"rel_path":"tests/a.rs","before_assertions":2,"after_assertions":1,"blocked_hits":[]}]"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        Command::new(BIN)
            .args([
                "assert-balance",
                "--report-json",
                ok_bal.to_str().unwrap_or_default()
            ])
            .status()
            .unwrap_or_else(|e| panic!("{e}"))
            .code(),
        Some(0)
    );
    assert_eq!(
        Command::new(BIN)
            .args([
                "assert-balance",
                "--report-json",
                bad_bal.to_str().unwrap_or_default()
            ])
            .status()
            .unwrap_or_else(|e| panic!("{e}"))
            .code(),
        Some(2)
    );

    // bug-refute
    let base_rep = dir.join("base.json");
    let head_rep = dir.join("head.json");
    fs::write(
        &base_rep,
        serde_json::to_string(&sample_report(1, Verdict::Fail, Disposition::Block))
            .unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        &head_rep,
        serde_json::to_string(&sample_report(2, Verdict::Pass, Disposition::ShipEligible))
            .unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        Command::new(BIN)
            .args([
                "bug-refute",
                "--base-json",
                base_rep.to_str().unwrap_or_default(),
                "--head-json",
                head_rep.to_str().unwrap_or_default(),
            ])
            .status()
            .unwrap_or_else(|e| panic!("{e}"))
            .code(),
        Some(0)
    );
    assert_eq!(
        Command::new(BIN)
            .args([
                "bug-refute",
                "--base-json",
                head_rep.to_str().unwrap_or_default(),
                "--head-json",
                head_rep.to_str().unwrap_or_default(),
            ])
            .status()
            .unwrap_or_else(|e| panic!("{e}"))
            .code(),
        Some(2)
    );

    // lane2 --cargo-mutants-json
    let mutants_ok = dir.join("mutants_ok.json");
    let mutants_surv = dir.join("mutants_surv.json");
    fs::write(
        &mutants_ok,
        r#"{"outcomes":[{"scenario":"m1","summary":"CaughtMutant"},{"scenario":"m2","summary":"Unviable"}]}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        &mutants_surv,
        r#"{"outcomes":[{"scenario":"m1","summary":"CaughtMutant"},{"scenario":"m2","summary":"MissedMutant"},{"scenario":"m3","summary":"Timeout"},{"scenario":"m4","summary":"Unviable"}]}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let m_ok = Command::new(BIN)
        .args([
            "lane2",
            "--cargo-mutants-json",
            mutants_ok.to_str().unwrap_or_default(),
            "--change-id",
            "00112233445566778899aabbccddeeff",
            "--tree-oid",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(m_ok.status.code(), Some(0));

    let m_surv = Command::new(BIN)
        .args([
            "lane2",
            "--cargo-mutants-json",
            mutants_surv.to_str().unwrap_or_default(),
            "--change-id",
            "00112233445566778899aabbccddeeff",
            "--tree-oid",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(m_surv.status.code(), Some(1));
    let m_surv_out = String::from_utf8_lossy(&m_surv.stdout);
    assert!(m_surv_out.contains("timeout:m3"));

    // scan-allow
    let tree_bad = dir.join("crates/srx-demo/src");
    fs::create_dir_all(&tree_bad).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        tree_bad.join("lib.rs"),
        "#[allow(clippy::disallowed_methods)]\npub fn f() {}\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        Command::new(BIN)
            .args(["scan-allow", "--root", dir.to_str().unwrap_or_default()])
            .status()
            .unwrap_or_else(|e| panic!("{e}"))
            .code(),
        Some(2)
    );

    let _ = fs::remove_dir_all(&dir);
}
