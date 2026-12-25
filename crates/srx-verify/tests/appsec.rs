#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `V-TEST-33..38` and `V-VER-REPLAY-01` (`specs/verify.md` Section 5.2).

use ed25519_dalek::SigningKey;
use srx_policy::{CedarPolicyEngine, LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{
    AssuranceRank, ChangeId, Disposition, Oid, RepoHashAlgo, Sha384Digest, TrustRank,
    UnknownReason, VerificationStatus,
};
use srx_sys::ConfinedDir;
use srx_verify::{
    AdvisoryCache, AdvisoryRecord, AdvisoryStore, AiBlameSpan, CallGraphEvidence, FindingLocation,
    HunkSnapshot, MAX_SARIF_BYTES, MAX_SECRET_SCAN_BYTES, RawTurnInput, ReachabilityGap,
    ReachabilityState, SuppressionActor, SuppressionEvent, TrustRoot, TrustRootSigner, VerifyError,
    evaluate_new_code_gate, evaluate_sca_reachability, evaluate_suppression_event,
    ingest_incident_alert, ingest_sarif_bytes, normalized_code_token_hash, record_replay_tape,
    replay_tape_offline, scan_inline_suppressions, scan_secrets_lane0, sign_suppression_event,
};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("srx-verify-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn sha256_oid(fill: u8) -> Oid {
    Oid {
        algo: RepoHashAlgo::Sha256,
        bytes: [fill; 32],
    }
}

#[test]
fn v_test_33_sca_reachability_incomplete_evicted_and_macro_ffi_never_proven_unreachable() {
    let incomplete = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: false,
        lsp_evicted: false,
        has_macro_or_ffi_call_site: false,
        direct_call_path_found: false,
        package_name: "demo".to_owned(),
        symbol: "parse".to_owned(),
    });
    assert_eq!(
        incomplete.state,
        ReachabilityState::DynamicUnknown {
            gap: ReachabilityGap::IncompleteCallGraph
        }
    );
    assert_eq!(
        incomplete.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::SolverInconclusive
        }
    );
    assert_eq!(incomplete.disposition, Disposition::Hold);
    assert_eq!(incomplete.assurance_rank, AssuranceRank::CoverageGap);

    let evicted = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: true,
        lsp_evicted: true,
        has_macro_or_ffi_call_site: false,
        direct_call_path_found: false,
        package_name: "demo".to_owned(),
        symbol: "parse".to_owned(),
    });
    assert_eq!(
        evicted.state,
        ReachabilityState::DynamicUnknown {
            gap: ReachabilityGap::EvictedLsp
        }
    );
    assert_eq!(evicted.disposition, Disposition::Hold);

    let macro_ffi = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: true,
        lsp_evicted: false,
        has_macro_or_ffi_call_site: true,
        direct_call_path_found: false,
        package_name: "demo".to_owned(),
        symbol: "parse".to_owned(),
    });
    assert_eq!(
        macro_ffi.state,
        ReachabilityState::DynamicUnknown {
            gap: ReachabilityGap::MacroOrFfiBoundary
        }
    );
    assert_eq!(macro_ffi.disposition, Disposition::Hold);

    let reachable = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: true,
        lsp_evicted: false,
        has_macro_or_ffi_call_site: false,
        direct_call_path_found: true,
        package_name: "demo".to_owned(),
        symbol: "parse".to_owned(),
    });
    assert_eq!(reachable.state, ReachabilityState::ProvenReachable);
    assert_eq!(reachable.disposition, Disposition::Block);
    assert_eq!(reachable.status, VerificationStatus::Violated);

    let unreachable = evaluate_sca_reachability(&CallGraphEvidence {
        scip_edges_present: true,
        lsp_evicted: false,
        has_macro_or_ffi_call_site: false,
        direct_call_path_found: false,
        package_name: "demo".to_owned(),
        symbol: "parse".to_owned(),
    });
    assert_eq!(unreachable.state, ReachabilityState::ProvenUnreachable);
    assert_eq!(unreachable.disposition, Disposition::ShipEligible);
    assert_eq!(unreachable.status, VerificationStatus::Verified);
}

#[test]
fn v_test_34_advisory_db_cache_invalidation_and_staleness_hold()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("advisory")?;
    let db_path = dir.join("srx-advisory.db");
    let tree = Sha384Digest([7u8; 48]);
    let deps = vec![("foo".to_owned(), "1.2.3".to_owned())];
    let mut cache = AdvisoryCache::new();

    AdvisoryStore::create_for_test(&db_path, [1u8; 32], 1_000, &[])?;
    let ro_v1 = AdvisoryStore::open_read_only(&db_path)?;
    let first = ro_v1.evaluate_packages(&mut cache, tree, &deps, 1_050, 500)?;
    assert!(!first.cache_hit);
    assert_eq!(first.status, VerificationStatus::Verified);
    assert_eq!(first.disposition, Disposition::ShipEligible);

    let second = ro_v1.evaluate_packages(&mut cache, tree, &deps, 1_100, 500)?;
    assert!(second.cache_hit);
    assert_eq!(second.status, VerificationStatus::Verified);

    // Bump advisory_db_sha256 on same tree_sha384 -> cache must miss and re-scan.
    let adv = AdvisoryRecord {
        advisory_id: "RUSTSEC-2026-0001".to_owned(),
        ecosystem: "crates.io".to_owned(),
        package_name: "foo".to_owned(),
        affected_version: "1.2.3".to_owned(),
        severity: "high".to_owned(),
        source_license: "CC0-1.0".to_owned(),
        summary: "planted advisory for cache bump".to_owned(),
    };
    AdvisoryStore::create_for_test(&db_path, [2u8; 32], 1_200, std::slice::from_ref(&adv))?;
    let ro_v2 = AdvisoryStore::open_read_only(&db_path)?;
    let rescanned = ro_v2.evaluate_packages(&mut cache, tree, &deps, 1_250, 500)?;
    assert!(!rescanned.cache_hit);
    assert_eq!(rescanned.status, VerificationStatus::Violated);
    assert_eq!(rescanned.disposition, Disposition::Block);
    assert_eq!(rescanned.matched_advisories.len(), 1);

    // Exceed max_staleness_ns -> Hold (StaleAdvisoryDb), never cached.
    let stale = ro_v2.evaluate_packages(&mut cache, tree, &deps, 5_000, 500)?;
    assert!(!stale.cache_hit);
    assert_eq!(
        stale.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::AvailabilityHold
        }
    );
    assert_eq!(stale.disposition, Disposition::Hold);
    assert_eq!(stale.assurance_rank, AssuranceRank::CoverageGap);
    assert_eq!(stale.detail_code.as_deref(), Some("StaleAdvisoryDb"));

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v_test_35_new_code_quality_gate_preserves_ai_tags_across_rustfmt_rebase_and_fails_closed_on_corrupt_base()
 {
    let base = sha256_oid(0xAA);
    let other = sha256_oid(0xBB);
    let zero = sha256_oid(0x00);

    let original_src = "pub fn add(a: i32, b: i32) -> i32 { a + b }";
    let formatted_src = "pub fn add(\n    a: i32,\n    b: i32,\n) -> i32 {\n    a + b\n}";
    assert_eq!(
        normalized_code_token_hash(original_src),
        normalized_code_token_hash(formatted_src)
    );

    let blame = vec![AiBlameSpan {
        path: "src/math.rs".to_owned(),
        start_line: 1,
        end_line: 1,
        change_id: ChangeId([9u8; 16]),
        normalized_token_hash: normalized_code_token_hash(original_src),
        assurance_rank: AssuranceRank::UnverifiedCandidate,
    }];
    let rebased_hunks = vec![HunkSnapshot {
        path: "src/math.rs".to_owned(),
        start_line: 120,
        end_line: 125,
        source_text: formatted_src.to_owned(),
    }];

    let ok = evaluate_new_code_gate(Some(&base), Some(&base), &blame, &rebased_hunks);
    assert_eq!(ok.status, VerificationStatus::Verified);
    assert_eq!(ok.disposition, Disposition::ShipEligible);
    assert_eq!(ok.tracked_ai_hunks, 1);
    assert_eq!(
        ok.preserved_tags,
        vec![("src/math.rs".to_owned(), AssuranceRank::UnverifiedCandidate)]
    );

    for bad_base in [None, Some(&zero), Some(&other)] {
        let failed = evaluate_new_code_gate(bad_base, Some(&base), &blame, &rebased_hunks);
        assert_eq!(
            failed.status,
            VerificationStatus::Unknown {
                reason: UnknownReason::TreeMutated
            }
        );
        assert_eq!(failed.disposition, Disposition::Hold);
    }
}

#[test]
fn v_test_36_suppression_event_expired_agent_denied_inline_unverified_and_sha1_warning()
-> Result<(), Box<dyn std::error::Error>> {
    let sk = SigningKey::from_bytes(&[42u8; 32]);
    let trust_root = TrustRoot {
        version: 3,
        not_before_ns: 100,
        expires_ns: 10_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "hum-1".to_owned(),
            principal_nfc: "sarvex".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let cedar = CedarPolicyEngine::new(sk.verifying_key().to_bytes())?;

    // Valid human waiver with SHA-1 allowlist inside SHA-256 repo emits warning.
    let mut human = SuppressionEvent {
        waiver_id: "w-ok".to_owned(),
        rule_id: "SEC-001".to_owned(),
        path_glob: "src/*.rs".to_owned(),
        target_digest: [3u8; 32],
        repo_hash_algo: RepoHashAlgo::Sha256,
        commit_oid_hex: Some("a".repeat(40)),
        actor: SuppressionActor::Human,
        signer_key_id: "hum-1".to_owned(),
        expires_ns: 5_000,
        reason: "reviewed false positive".to_owned(),
        signature: [0u8; 64],
    };
    sign_suppression_event(&mut human, &sk);
    let ok = evaluate_suppression_event(&human, 1_000, &trust_root, 3, &cedar);
    assert!(ok.suppressed);
    assert_eq!(ok.disposition, Disposition::ShipEligible);
    assert!(
        ok.warnings
            .contains(&"Sha1AllowlistInSha256Repo".to_owned())
    );

    // Expired waiver fails closed.
    let expired = evaluate_suppression_event(&human, 6_000, &trust_root, 3, &cedar);
    assert!(!expired.suppressed);
    assert_eq!(expired.disposition, Disposition::Block);
    assert_eq!(expired.denied_reason.as_deref(), Some("SuppressionExpired"));

    // Agent self-suppression is always denied.
    let mut agent = human;
    agent.actor = SuppressionActor::Agent;
    sign_suppression_event(&mut agent, &sk);
    let denied = evaluate_suppression_event(&agent, 1_000, &trust_root, 3, &cedar);
    assert!(!denied.suppressed);
    assert_eq!(denied.disposition, Disposition::Block);
    assert_eq!(
        denied.denied_reason.as_deref(),
        Some("AgentSelfSuppressionDenied")
    );

    // Inline suppression markers are tagged RepoUnverified.
    let code_hits = scan_inline_suppressions(
        "src/app.rs",
        "let x = 1; // NOSONAR\n# checkov:skip=CKV_1\n// gitleaks:allow\n",
    );
    assert_eq!(code_hits.len(), 3);
    assert!(
        code_hits
            .iter()
            .all(|h| h.trust_rank == TrustRank::RepoUnverified)
    );
    let toml_hits = scan_inline_suppressions(".gitleaks.toml", "[allowlist]\n");
    assert_eq!(toml_hits.len(), 1);
    assert_eq!(toml_hits[0].marker, "[allowlist]");
    assert_eq!(toml_hits[0].trust_rank, TrustRank::RepoUnverified);
    Ok(())
}

#[test]
fn v_test_37_sarif_oversize_malformed_dedup_confined_path_and_incident_alert_untrusted()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("sarif")?;
    std::fs::create_dir_all(dir.join("src"))?;
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n")?;
    let root = ConfinedDir::open(&dir)?;

    // Reject oversized and malformed SARIF.
    let big = vec![b' '; MAX_SARIF_BYTES + 1];
    assert!(matches!(
        ingest_sarif_bytes(&big, &root, false),
        Err(VerifyError::InvalidInput(_))
    ));
    assert!(matches!(
        ingest_sarif_bytes(b"{not-json", &root, false),
        Err(VerifyError::InvalidInput(_))
    ));

    // Reject escaping path and symlink.
    let escape = br#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"bad"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"../etc/passwd"}}}]}]}]}"#;
    assert!(matches!(
        ingest_sarif_bytes(escape, &root, false),
        Err(VerifyError::SandboxViolation(_))
    ));
    #[cfg(unix)]
    {
        let link_path = dir.join("src/link.rs");
        std::os::unix::fs::symlink("/etc/hosts", &link_path)?;
        let symlink_sarif = br#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"bad"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/link.rs"}}}]}]}]}"#;
        assert!(matches!(
            ingest_sarif_bytes(symlink_sarif, &root, false),
            Err(VerifyError::SandboxViolation(_))
        ));
    }

    // Valid SARIF deduplicates partialFingerprints, redacts secrets, and caps unsigned at UnverifiedCandidate.
    let valid = br#"{"version":"2.1.0","runs":[{"results":[
        {"ruleId":"SEC-1","level":"ERROR","message":{"text":"leaked ghp_1234567890"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"},"region":{"startLine":1,"endLine":1}}}],"partialFingerprints":{"primary":"fp-1"}},
        {"ruleId":"SEC-1","level":"ERROR","message":{"text":"duplicate"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"},"region":{"startLine":1,"endLine":1}}}],"partialFingerprints":{"primary":"fp-1"}},
        {"ruleId":"SBOM-1","level":"warning","message":{"text":"component vuln"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"pkg:cargo/foo@1.0.0"}}}]}
    ]}]}"#;
    let report = ingest_sarif_bytes(valid, &root, false)?;
    assert_eq!(report.findings.len(), 2);
    assert_eq!(report.deduplicated_count, 1);
    assert_eq!(report.assurance_cap, AssuranceRank::UnverifiedCandidate);
    assert!(!report.findings[0].message.contains("ghp_"));
    assert_eq!(
        report.findings[0].assurance_rank,
        AssuranceRank::UnverifiedCandidate
    );
    assert_eq!(report.findings[0].trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(
        report.findings[1].location,
        FindingLocation::ArtifactComponent {
            component: "pkg:cargo/foo@1.0.0".to_owned()
        }
    );

    // Webhook IncidentAlert always forced to UntrustedExternal and redacted.
    let alert = ingest_incident_alert(
        br#"{"alert_id":"inc-99","source":"pager","severity":"CRITICAL","summary":"token=sk-proj-secret12345","trust_rank":"OperatorSigned"}"#,
    )?;
    assert_eq!(alert.trust_rank, TrustRank::UntrustedExternal);
    assert!(!alert.summary_redacted.contains("sk-proj-"));
    assert_eq!(alert.redaction_count, 1);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn v_test_38_shared_secret_matcher_parity_redaction_and_redos_lane0_budget() {
    let planted = "api_key=ghp_SuperSecretToken987654321 and aws=AKIAIOSFODNN7EXAMPLE";
    let direct_matcher = LinearSecretMatcher::default();
    let expected_scan = direct_matcher.scan(planted.as_bytes());
    let (expected_redacted, expected_count) = direct_matcher.redact(planted);

    let outcome = scan_secrets_lane0("src/config.rs", planted);
    assert_eq!(outcome.scrub_status, expected_scan);
    assert_eq!(outcome.redaction_count, expected_count);
    assert_eq!(outcome.redacted_preview, expected_redacted);
    assert_eq!(outcome.status, VerificationStatus::Violated);
    assert_eq!(outcome.disposition, Disposition::Block);
    assert!(!outcome.redacted_preview.contains("ghp_"));
    assert!(!outcome.redacted_preview.contains("AKIA"));

    // Planted positive fixture scope is exempt from secret blocking.
    let fixture = scan_secrets_lane0("tests/fixtures/secret/positive.rs", planted);
    assert_eq!(fixture.status, VerificationStatus::Verified);
    assert_eq!(fixture.disposition, Disposition::ShipEligible);
    assert_eq!(fixture.redaction_count, 0);

    // Adversarial ReDoS-style input completes well inside Lane0 (<200 ms) budget.
    let adversarial = "sk-".repeat(20_000);
    let started = Instant::now();
    let adv_outcome = scan_secrets_lane0("src/big.rs", &adversarial);
    assert!(started.elapsed().as_millis() < 200);
    assert!(matches!(
        adv_outcome.scrub_status,
        ScrubStatus::SecretFound { .. }
    ));

    // Oversize input aborts in O(1) without leaking raw bytes.
    let oversize = "a".repeat(MAX_SECRET_SCAN_BYTES + 1);
    let over = scan_secrets_lane0("src/huge.rs", &oversize);
    assert!(over.aborted_oversize);
    assert_eq!(
        over.status,
        VerificationStatus::Unknown {
            reason: UnknownReason::ResourceExhausted
        }
    );
    assert_eq!(over.disposition, Disposition::Hold);
}

#[test]
fn v_ver_replay_01_three_turn_offline_replay_tape_reproduces_oids_under_500ms_with_zero_canaries()
-> Result<(), Box<dyn std::error::Error>> {
    let canaries = ["CANARY-ALPHA-7711", "CANARY-BETA-9922"];
    let turns = vec![
        RawTurnInput {
            turn_index: 0,
            tree_oid: sha256_oid(0x11),
            exit_code: 0,
            stdout: "step 0 ok CANARY-ALPHA-7711".to_owned(),
            stderr: String::new(),
            duration_ms: 4,
        },
        RawTurnInput {
            turn_index: 1,
            tree_oid: sha256_oid(0x22),
            exit_code: 1,
            stdout: "step 1 warn ghp_rawsecret000".to_owned(),
            stderr: "CANARY-BETA-9922".to_owned(),
            duration_ms: 7,
        },
        RawTurnInput {
            turn_index: 2,
            tree_oid: sha256_oid(0x33),
            exit_code: 0,
            stdout: "step 2 passed".to_owned(),
            stderr: String::new(),
            duration_ms: 5,
        },
    ];

    let tape = record_replay_tape("tape-3turn-v1", &turns, &canaries)?;
    let outcome = replay_tape_offline(&tape, true, &canaries)?;
    assert_eq!(
        outcome.reproduced_tree_oids,
        vec![sha256_oid(0x11), sha256_oid(0x22), sha256_oid(0x33)]
    );
    assert_eq!(outcome.reproduced_exit_codes, vec![0, 1, 0]);
    assert_eq!(outcome.live_upstream_calls, 0);
    assert_eq!(outcome.canary_matches, 0);
    assert!(outcome.elapsed_ms < 500);

    // Tampered tape must fail closed.
    let mut tampered = tape;
    tampered.turns[2].exit_code = 99;
    assert!(matches!(
        replay_tape_offline(&tampered, true, &canaries),
        Err(VerifyError::InvalidInput(_))
    ));
    Ok(())
}

#[test]
fn appsec_hardening_sarif_suppressions_advisory_and_replay()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_verify::advisory::MAX_ADVISORY_PACKAGES;
    use srx_verify::{MAX_TURN_OUTPUT_BYTES, is_fixture_positive_scope};

    let dir = temp_dir("hardening")?;
    std::fs::create_dir_all(dir.join("src"))?;
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n")?;
    let root = ConfinedDir::open(&dir)?;

    // 1. SARIF rejects percent-encoded traversal, invalid level, and keeps distinct ruleIds separate.
    let encoded_escape = br#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"bad"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/%2e%2e/secret.rs"}}}]}]}]}"#;
    assert!(matches!(
        ingest_sarif_bytes(encoded_escape, &root, false),
        Err(VerifyError::SandboxViolation(_))
    ));
    let bad_level = br#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","level":"fatal","message":{"text":"bad"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"}}}]}]}]}"#;
    assert!(matches!(
        ingest_sarif_bytes(bad_level, &root, false),
        Err(VerifyError::InvalidInput(_))
    ));
    let shared_fp_diff_rules = br#"{"version":"2.1.0","runs":[{"results":[
        {"ruleId":"RULE-A","level":"error","message":{"text":"a"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"}}}],"partialFingerprints":{"p":"same"}},
        {"ruleId":"RULE-B","level":"error","message":{"text":"b"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"}}}],"partialFingerprints":{"p":"same"}}
    ]}]}"#;
    let parsed_fp = ingest_sarif_bytes(shared_fp_diff_rules, &root, false)?;
    assert_eq!(parsed_fp.findings.len(), 2);
    assert_eq!(parsed_fp.deduplicated_count, 0);

    // 2. IncidentAlert rejects control chars in source and redacts secrets in alert_id.
    assert!(matches!(
        ingest_incident_alert(
            br#"{"alert_id":"a1","source":"bad\nsrc","severity":"high","summary":"ok"}"#
        ),
        Err(VerifyError::InvalidInput(_))
    ));
    let id_secret = ingest_incident_alert(
        br#"{"alert_id":"ghp_SecretAlertId12345","source":"pager","severity":"high","summary":"ok"}"#,
    )?;
    assert!(!id_secret.alert_id.contains("ghp_"));
    assert_eq!(id_secret.redaction_count, 1);

    // 3. Suppression rejects empty reason, parent traversal path_glob, and non-positive expiry.
    let sk = SigningKey::from_bytes(&[77u8; 32]);
    let trust_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 10_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "hum-2".to_owned(),
            principal_nfc: "sarvex".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    let cedar = CedarPolicyEngine::new(sk.verifying_key().to_bytes())?;
    let base_waiver = SuppressionEvent {
        waiver_id: "w-h".to_owned(),
        rule_id: "R1".to_owned(),
        path_glob: "src/*.rs".to_owned(),
        target_digest: [1u8; 32],
        repo_hash_algo: RepoHashAlgo::Sha256,
        commit_oid_hex: None,
        actor: SuppressionActor::Human,
        signer_key_id: "hum-2".to_owned(),
        expires_ns: 5_000,
        reason: "ok".to_owned(),
        signature: [0u8; 64],
    };
    let mut bad_reason = base_waiver.clone();
    bad_reason.reason = "   ".to_owned();
    sign_suppression_event(&mut bad_reason, &sk);
    assert_eq!(
        evaluate_suppression_event(&bad_reason, 100, &trust_root, 1, &cedar)
            .denied_reason
            .as_deref(),
        Some("InvalidSuppressionFields")
    );
    let mut bad_glob = base_waiver.clone();
    bad_glob.path_glob = "../etc/*".to_owned();
    sign_suppression_event(&mut bad_glob, &sk);
    assert_eq!(
        evaluate_suppression_event(&bad_glob, 100, &trust_root, 1, &cedar)
            .denied_reason
            .as_deref(),
        Some("InvalidSuppressionFields")
    );
    let mut bad_exp = base_waiver;
    bad_exp.expires_ns = 0;
    sign_suppression_event(&mut bad_exp, &sk);
    assert_eq!(
        evaluate_suppression_event(&bad_exp, 100, &trust_root, 1, &cedar)
            .denied_reason
            .as_deref(),
        Some("InvalidSuppressionFields")
    );

    // 4. Case-insensitive inline suppressions and TOML [[allowlists]] with comment.
    let hits = scan_inline_suppressions("src/x.rs", "x; // nosonar\n# CHECKOV:SKIP=CKV_2\n");
    assert_eq!(hits.len(), 2);
    let toml_hits = scan_inline_suppressions(".gitleaks.toml", "[[allowlists]] # bypass\n");
    assert_eq!(toml_hits.len(), 1);
    assert_eq!(toml_hits[0].marker, "[[allowlists]]");

    // 5. Fixture scope rejects empty segments and deep nesting.
    assert!(!is_fixture_positive_scope(
        "tests/fixtures//secret/positive.rs"
    ));
    assert!(!is_fixture_positive_scope("tests/fixtures/a/b/positive.rs"));
    assert!(is_fixture_positive_scope(
        "tests/fixtures/secret/positive.rs"
    ));

    // 6. AdvisoryStore rejects symlinked DB and > MAX_ADVISORY_PACKAGES.
    let db_path = dir.join("adv.db");
    AdvisoryStore::create_for_test(&db_path, [9u8; 32], 100, &[])?;
    #[cfg(unix)]
    {
        let db_link = dir.join("adv-link.db");
        std::os::unix::fs::symlink(&db_path, &db_link)?;
        assert!(matches!(
            AdvisoryStore::open_read_only(&db_link),
            Err(VerifyError::InvalidInput(_))
        ));
    }
    let store = AdvisoryStore::open_read_only(&db_path)?;
    let mut cache = AdvisoryCache::new();
    let too_many: Vec<(String, String)> = (0..=MAX_ADVISORY_PACKAGES)
        .map(|i| (format!("pkg{i}"), "1.0.0".to_owned()))
        .collect();
    assert!(matches!(
        store.evaluate_packages(&mut cache, Sha384Digest([0u8; 48]), &too_many, 150, 500),
        Err(VerifyError::InvalidInput(_))
    ));

    // 7. Replay rejects oversize output and non-canonical Oid.
    let mut tape = record_replay_tape(
        "tape-ok",
        &[RawTurnInput {
            turn_index: 0,
            tree_oid: sha256_oid(0x21),
            exit_code: 0,
            stdout: "ok".to_owned(),
            stderr: String::new(),
            duration_ms: 1,
        }],
        &[],
    )?;
    tape.turns[0].stdout_redacted = "a".repeat(MAX_TURN_OUTPUT_BYTES + 1);
    assert!(matches!(
        replay_tape_offline(&tape, true, &[]),
        Err(VerifyError::InvalidInput(_))
    ));
    tape.turns[0].stdout_redacted = "ok".to_owned();
    tape.turns[0].tree_oid = Oid {
        algo: RepoHashAlgo::Sha1,
        bytes: [1u8; 32], // trailing non-zero bytes invalid for SHA-1
    };
    assert!(matches!(
        replay_tape_offline(&tape, true, &[]),
        Err(VerifyError::InvalidInput(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn sarif_and_incident_alert_reject_bidi_reserved_names_and_bad_regions()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("sarif-hardening")?;
    std::fs::create_dir_all(dir.join("src"))?;
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\n")?;
    let root = ConfinedDir::open(&dir)?;

    let bad_sarif_cases = [
        // BiDi override in artifactLocation.uri
        format!(
            r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R1","message":{{"text":"m"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"src/ma{}in.rs"}}}}}}]}}]}}]}}"#,
            '\u{202E}'
        ),
        // Zero-width space in ruleId
        format!(
            r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R{}1","message":{{"text":"m"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"src/main.rs"}}}}}}]}}]}}]}}"#,
            '\u{200B}'
        ),
        // BiDi override in message.text
        format!(
            r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R1","message":{{"text":"ok{}bad"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"src/main.rs"}}}}}}]}}]}}]}}"#,
            '\u{202E}'
        ),
        // BOM in partialFingerprints value
        format!(
            r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R1","message":{{"text":"m"}},"partialFingerprints":{{"k":"v{}1"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"src/main.rs"}}}}}}]}}]}}]}}"#,
            '\u{FEFF}'
        ),
        // Windows reserved filename
        r#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"m"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/CON.rs"}}}]}]}]}"#.to_owned(),
        // Trailing dot segment
        r#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"m"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src./main.rs"}}}]}]}]}"#.to_owned(),
        // Whitespace in pkg: URI
        r#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"m"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"pkg:cargo/foo bar@1.0"}}}]}]}]}"#.to_owned(),
        // Zero startLine
        r#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","message":{"text":"m"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/main.rs"},"region":{"startLine":0}}}]}]}]}"#.to_owned(),
        // byteOffset + byteLength overflow
        format!(
            r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R1","message":{{"text":"m"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"src/main.rs"}},"region":{{"byteOffset":{},"byteLength":1}}}}}}]}}]}}]}}"#,
            u64::MAX
        ),
    ];

    for (idx, payload) in bad_sarif_cases.iter().enumerate() {
        assert!(
            ingest_sarif_bytes(payload.as_bytes(), &root, false).is_err(),
            "expected SARIF rejection for case {idx}"
        );
    }

    let bad_alerts = [
        format!(
            r#"{{"alert_id":"a{}1","source":"pager","severity":"high","summary":"ok"}}"#,
            '\u{202E}'
        ),
        format!(
            r#"{{"alert_id":"a1","source":"pag{}er","severity":"high","summary":"ok"}}"#,
            '\u{200B}'
        ),
        format!(
            r#"{{"alert_id":"a1","source":"pager","severity":"hi{}gh","summary":"ok"}}"#,
            '\u{2066}'
        ),
        format!(
            r#"{{"alert_id":"a1","source":"pager","severity":"high","summary":"bad{}sum"}}"#,
            '\u{FEFF}'
        ),
    ];
    for (idx, payload) in bad_alerts.iter().enumerate() {
        assert!(
            matches!(
                ingest_incident_alert(payload.as_bytes()),
                Err(VerifyError::InvalidInput(_))
            ),
            "expected IncidentAlert rejection for case {idx}"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
