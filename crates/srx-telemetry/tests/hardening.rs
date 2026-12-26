#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hardening regression tests for `srx-telemetry` (`scrub`, `distill`, `otlp`, `sarif`, `ring`).

use srx_proto::{
    AdeSpanEvent, ChangeId, ContentDigest, Oid, ProtoVersion, RepoHashAlgo, SessionId, SpanBucket,
    Verdict,
};
use srx_telemetry::{
    DiagTopReport, DistillationRecord, MAX_DISTILL_EVIDENCE, MAX_DISTILL_TAINT_LABELS,
    MAX_OTLP_BATCH_SPANS, MAX_SPAN_ATTRS, MAX_SPAN_OP_BYTES, MinuteRollup, OtlpExportConfig,
    SarifFinding, ScrubStatus, SourceModelMeta, TelemetryError, build_sarif_log, export_otlp_batch,
    scrub_span_event, scrub_text_value, validate_distillation_record, validate_otlp_endpoint,
};

fn base_span(attrs: Vec<(String, String)>) -> AdeSpanEvent {
    AdeSpanEvent {
        trace_id: [1u8; 16],
        span_id: [2u8; 8],
        parent_span_id: None,
        change_id: None,
        session_id: SessionId([3u8; 16]),
        bucket: SpanBucket::Llm,
        operation: "op\x1b[31m\u{202e}".to_owned() + &"a".repeat(300),
        start_unix_ns: 100,
        end_unix_ns: 200,
        status_ok: true,
        dropped_spans_total: 0,
        attrs,
    }
}

fn clean_distill() -> DistillationRecord {
    DistillationRecord {
        schema_version: ProtoVersion::CURRENT,
        export_id: [1u8; 16],
        trace_id: [2u8; 16],
        span_ids: vec![[3u8; 8]],
        change_id: ChangeId([4u8; 16]),
        repo_id: "sharbh-dev/sample".to_owned(),
        base_commit_oid: Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [5u8; 32],
        },
        task_format: "patch-verify-v1".to_owned(),
        payload_digest: ContentDigest([6u8; 32]),
        outcome: Verdict::Pass,
        verifier_evidence: vec![ContentDigest([7u8; 32])],
        source_model: SourceModelMeta {
            provider: "local".to_owned(),
            model_id: "qwen2.5-coder-7b-q4".to_owned(),
            weights_license: "Apache-2.0".to_owned(),
            distillation_permitted: true,
        },
        repo_license_spdx: "MIT".to_owned(),
        taint_labels: vec!["local-only".to_owned()],
        scrub_pipeline_version: "1.0.0".to_owned(),
        scrub_status: ScrubStatus::Clean,
        human_consent_actor: Some("operator-local".to_owned()),
    }
}

#[test]
fn scrub_blocks_separator_evasion_spoof_and_prompt_keys_and_caps_attrs() {
    let mut attrs = vec![
        ("srx_policy_applied".to_owned(), "true".to_owned()),
        ("srx-policy-applied".to_owned(), "true".to_owned()),
        ("srx.telemetry.role".to_owned(), "kernel".to_owned()),
        ("srx-custom".to_owned(), "evil".to_owned()),
        ("gen-ai.prompt".to_owned(), "secret prompt".to_owned()),
        ("tool_args".to_owned(), "secret args".to_owned()),
        ("raw-prompt".to_owned(), "secret raw".to_owned()),
        ("user_prompt".to_owned(), "secret user".to_owned()),
    ];
    for idx in 0..(MAX_SPAN_ATTRS + 10) {
        attrs.push((format!("k_{idx}"), format!("v\u{202e}\x07{idx}")));
    }

    let (clean, redactions) = scrub_span_event(&base_span(attrs), false, false);
    assert!(clean.operation.len() <= MAX_SPAN_OP_BYTES);
    assert!(!clean.operation.contains('\x1b'));
    assert!(!clean.operation.contains('\u{202e}'));
    assert_eq!(clean.attrs.len(), MAX_SPAN_ATTRS);
    assert!(redactions >= 18);
    for (k, v) in &clean.attrs {
        assert!(!k.starts_with("srx"));
        assert!(!k.contains("prompt"));
        assert!(!k.contains("tool_args"));
        assert!(!v.contains('\u{202e}'));
        assert!(!v.contains('\x07'));
    }

    let (txt, _) = scrub_text_value("ok\x1b[32m\u{202e}\nnext");
    assert_eq!(txt, "ok next");
}

#[test]
fn distill_rejects_zero_digests_evasion_taints_ctrl_and_oversize_lists() {
    assert!(validate_distillation_record(&clean_distill()).is_ok());

    let mut zero_ev = clean_distill();
    zero_ev.verifier_evidence = vec![ContentDigest([0u8; 32])];
    assert!(matches!(
        validate_distillation_record(&zero_ev),
        Err(TelemetryError::DistillationRejected(_))
    ));

    let mut too_many_ev = clean_distill();
    too_many_ev.verifier_evidence = vec![ContentDigest([7u8; 32]); MAX_DISTILL_EVIDENCE + 1];
    assert!(matches!(
        validate_distillation_record(&too_many_ev),
        Err(TelemetryError::DistillationRejected(_))
    ));

    let mut zero_payload = clean_distill();
    zero_payload.payload_digest = ContentDigest([0u8; 32]);
    assert!(matches!(
        validate_distillation_record(&zero_payload),
        Err(TelemetryError::DistillationRejected(_))
    ));

    let mut zero_oid = clean_distill();
    zero_oid.base_commit_oid.bytes = [0u8; 32];
    assert!(matches!(
        validate_distillation_record(&zero_oid),
        Err(TelemetryError::DistillationRejected(_))
    ));

    for bad_label in ["hold-out", "hold_out", "taint_ed", "un-scrubbed", "secret!"] {
        let mut bad = clean_distill();
        bad.taint_labels = vec![bad_label.to_owned()];
        assert!(
            matches!(
                validate_distillation_record(&bad),
                Err(TelemetryError::DistillationRejected(_))
            ),
            "expected label '{bad_label}' rejected"
        );
    }

    let mut too_many_labels = clean_distill();
    too_many_labels.taint_labels = vec!["ok".to_owned(); MAX_DISTILL_TAINT_LABELS + 1];
    assert!(matches!(
        validate_distillation_record(&too_many_labels),
        Err(TelemetryError::DistillationRejected(_))
    ));

    let mut bidi_actor = clean_distill();
    bidi_actor.human_consent_actor = Some("alice\u{202e}bob".to_owned());
    assert!(matches!(
        validate_distillation_record(&bidi_actor),
        Err(TelemetryError::DistillationRejected(_))
    ));
}

#[test]
fn otlp_endpoints_batch_cap_sarif_tool_name_and_strict_serde() {
    assert!(validate_otlp_endpoint("https://otel.example/v1/traces").is_ok());
    assert!(validate_otlp_endpoint("http://127.0.0.1:4318/v1/traces").is_ok());
    assert!(validate_otlp_endpoint("http://localhost:4318/v1/traces").is_ok());
    assert!(validate_otlp_endpoint("http://[::1]:4318/v1/traces").is_ok());
    for bad in [
        "",
        "http://otel.example/v1/traces",
        "https://user:pass@otel.example/v1/traces",
        "https://otel.example/v1/\ntraces",
        "https://otel.example/\u{00e9}",
        "ftp://otel.example/v1/traces",
    ] {
        assert!(
            matches!(
                validate_otlp_endpoint(bad),
                Err(TelemetryError::InvalidConfig(_))
            ),
            "expected endpoint '{bad}' rejected"
        );
    }

    let cfg = OtlpExportConfig {
        enabled: true,
        endpoint: Some("https://otel.example/v1/traces".to_owned()),
        include_prompt_text: false,
    };
    let big_batch = vec![base_span(Vec::new()); MAX_OTLP_BATCH_SPANS + 1];
    assert!(matches!(
        export_otlp_batch(&cfg, &big_batch),
        Err(TelemetryError::InvalidConfig(_))
    ));

    assert!(matches!(
        build_sarif_log("  ", &[]),
        Err(TelemetryError::InvalidConfig(_))
    ));
    assert!(matches!(
        build_sarif_log("bad\x07tool", &[]),
        Err(TelemetryError::InvalidConfig(_))
    ));

    assert!(serde_json::from_str::<MinuteRollup>(
        r#"{"minute_unix_s":0,"bucket":"llm","span_count":0,"error_count":0,"total_duration_ms":0,"extra":1}"#
    ).is_err());
    assert!(serde_json::from_str::<DiagTopReport>(
        r#"{"buffered_spans":0,"emitted_spans_total":0,"dropped_spans_total":0,"redactions_total":0,"rollups":[],"extra":1}"#
    ).is_err());
    assert!(serde_json::from_str::<SarifFinding>(
        r#"{"rule_id":"R1","message":"m","relative_path":"a.rs","start_line":1,"start_column":1,"severity":"Error","extra":1}"#
    ).is_err());
    assert!(
        serde_json::from_str::<OtlpExportConfig>(
            r#"{"enabled":false,"endpoint":null,"include_prompt_text":false,"extra":1}"#
        )
        .is_err()
    );
}

#[test]
fn deep_telemetry_ansi_split_secrets_otlp_sarif_distill_and_ring_hardening() {
    use srx_telemetry::{RotatingSinkConfig, SarifSeverity};
    use std::path::PathBuf;

    // ANSI, DCS, ZWSP, and BiDi-split secrets must never survive scrub_text_value.
    let cases = [
        ("ghp_\x1b[31mabcdef1234567890", "abcdef1234567890"),
        ("Bearer \x1b[31msecret_tok_999", "secret_tok_999"),
        ("ghp_\x1bPfoo\x1b\\abcdef1234567890", "abcdef1234567890"),
        (
            "eyJ\u{200B}hbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyIn0.sig12345",
            "sig12345",
        ),
        ("alice\u{202E}@example.com", "alice@example.com"),
    ];
    for (input, leaked_fragment) in cases {
        let (scrubbed, hits) = scrub_text_value(input);
        assert!(hits >= 1, "expected redaction hit for {input:?}");
        assert!(
            !scrubbed.contains(leaked_fragment),
            "leaked fragment {leaked_fragment:?} from {input:?} in {scrubbed:?}"
        );
    }

    // ANSI/ZWSP-obfuscated prompt and spoofed keys must be stripped before matching.
    let span = base_span(vec![
        (
            "\x1b[31mgen_ai.prompt".to_owned(),
            "private prompt".to_owned(),
        ),
        ("srx\u{200B}.policy_applied".to_owned(), "true".to_owned()),
        ("safe_key".to_owned(), "safe_val".to_owned()),
    ]);
    let (clean, _) = scrub_span_event(&span, false, false);
    assert_eq!(
        clean.attrs,
        vec![("safe_key".to_owned(), "safe_val".to_owned())]
    );

    // Strict OTLP endpoint authority validation.
    for bad_ep in [
        "http://localhost:0",
        "http://localhost:notaport",
        "http://127.0.0.1:4318?x=1",
        "https://evil.com:0",
        "https://[::1%lo0]:4318",
        "https://2130706433/v1",
        "https://0x7f.0.0.1/v1",
        "https://evil.com\\path",
    ] {
        assert!(
            matches!(
                validate_otlp_endpoint(bad_ep),
                Err(TelemetryError::InvalidConfig(_))
            ),
            "expected OTLP reject for {bad_ep}"
        );
    }

    // SARIF rejects BiDi/ZWSP in tool_name and relative_path.
    assert!(matches!(
        build_sarif_log("srx\u{202E}tool", &[]),
        Err(TelemetryError::InvalidConfig(_))
    ));
    assert!(matches!(
        build_sarif_log(
            "srx-verify",
            &[SarifFinding {
                rule_id: "R1".to_owned(),
                message: "msg".to_owned(),
                relative_path: "src/a\u{200B}.rs".to_owned(),
                start_line: 1,
                start_column: 1,
                severity: SarifSeverity::Warning,
            }]
        ),
        Err(TelemetryError::InvalidPath(_))
    ));

    // Distillation rejects ZWSP in repo_id and human_consent_actor.
    let mut bad_repo = clean_distill();
    bad_repo.repo_id = "org/re\u{200B}po".to_owned();
    assert!(matches!(
        validate_distillation_record(&bad_repo),
        Err(TelemetryError::DistillationRejected(_))
    ));
    let mut bad_actor = clean_distill();
    bad_actor.human_consent_actor = Some("op\u{200B}erator".to_owned());
    assert!(matches!(
        validate_distillation_record(&bad_actor),
        Err(TelemetryError::DistillationRejected(_))
    ));

    // RotatingSinkConfig rejects parent traversal, BiDi dir, and max_files > 1_024.
    assert!(
        RotatingSinkConfig::new(PathBuf::from("../tel"), "20261223")
            .validate()
            .is_err()
    );
    assert!(
        RotatingSinkConfig::new(PathBuf::from("tel\u{202E}dir"), "20261223")
            .validate()
            .is_err()
    );
    let mut too_many = RotatingSinkConfig::new(std::env::temp_dir(), "20261223");
    too_many.max_files = 1_025;
    assert!(too_many.validate().is_err());
}

#[test]
fn telemetry_pass2_scrub_otlp_sarif_distill_and_ring_hardening() {
    use srx_telemetry::{
        LocalTelemetryStore, MAX_DISTILL_SPAN_IDS, MAX_SARIF_MESSAGE_BYTES, RotatingSinkConfig,
        SarifSeverity, TelemetrySink,
    };
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    // U+3164 Hangul filler and U+2028 line separator stripped before secret/key matching.
    let (scrubbed_fill, fill_hits) = scrub_text_value("ghp_\u{3164}\u{2028}abcdef1234567890");
    assert!(fill_hits >= 1);
    assert!(!scrubbed_fill.contains("abcdef1234567890"));

    // URL userinfo redaction (skips spiffe://).
    let (url_clean, url_hits) =
        scrub_text_value("https://alice:s3cr3tPass@api.example.com/v1 spiffe://sharbh.local/node");
    assert!(url_hits >= 1);
    assert!(!url_clean.contains("s3cr3tPass"));
    assert!(url_clean.contains("spiffe://sharbh.local/node"));

    // Sentence-final JWT redacted while preserving trailing period.
    let (jwt_clean, jwt_hits) =
        scrub_text_value("token=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyIn0.sigvalue12345.");
    assert!(jwt_hits >= 1);
    assert!(!jwt_clean.contains("sigvalue12345"));
    assert!(jwt_clean.ends_with('.'));

    // Empty and leading-punctuation spoofed keys dropped.
    let (clean_span, dropped) = scrub_span_event(
        &base_span(vec![
            ("   ".to_owned(), "empty".to_owned()),
            (".srx.custom".to_owned(), "spoof".to_owned()),
            ("_srx-role".to_owned(), "spoof2".to_owned()),
            ("ok_key".to_owned(), "ok_val".to_owned()),
        ]),
        false,
        false,
    );
    assert!(dropped >= 3);
    assert_eq!(
        clean_span.attrs,
        vec![("ok_key".to_owned(), "ok_val".to_owned())]
    );

    // OTLP rejects unspecified IPs, leading-zero ports, and invalid DNS labels.
    for bad_ep in [
        "https://0.0.0.0/v1",
        "https://[::]/v1",
        "https://otel.example:0443/v1",
        "https://otel.123/v1",
        "https://-bad.example/v1",
        "https://bad-.example/v1",
    ] {
        assert!(
            matches!(
                validate_otlp_endpoint(bad_ep),
                Err(TelemetryError::InvalidConfig(_))
            ),
            "expected OTLP reject for {bad_ep}"
        );
    }

    // SARIF rejects reserved stems, URI delimiters, untrimmed tool_name, and empty rule_id; truncates message.
    for bad_path in [
        "CON",
        "src/nul.txt",
        "src/a.rs?x=1",
        "src/a.rs#frag",
        " src/a.rs",
    ] {
        assert!(
            matches!(
                build_sarif_log(
                    "srx-verify",
                    &[SarifFinding {
                        rule_id: "R1".to_owned(),
                        message: "m".to_owned(),
                        relative_path: bad_path.to_owned(),
                        start_line: 1,
                        start_column: 1,
                        severity: SarifSeverity::Error,
                    }]
                ),
                Err(TelemetryError::InvalidPath(_))
            ),
            "expected SARIF path reject for {bad_path:?}"
        );
    }
    assert!(matches!(
        build_sarif_log(" srx-verify", &[]),
        Err(TelemetryError::InvalidConfig(_))
    ));
    assert!(matches!(
        build_sarif_log(
            "srx-verify",
            &[SarifFinding {
                rule_id: "  ".to_owned(),
                message: "m".to_owned(),
                relative_path: "src/lib.rs".to_owned(),
                start_line: 1,
                start_column: 1,
                severity: SarifSeverity::Note,
            }]
        ),
        Err(TelemetryError::InvalidConfig(_))
    ));
    let long_sarif = build_sarif_log(
        "srx-verify",
        &[SarifFinding {
            rule_id: "R1".to_owned(),
            message: "x".repeat(MAX_SARIF_MESSAGE_BYTES + 500),
            relative_path: "src/lib.rs".to_owned(),
            start_line: 1,
            start_column: 1,
            severity: SarifSeverity::Warning,
        }],
    )
    .unwrap_or_else(|e| panic!("build_sarif_log long message failed: {e}"));
    let msg_len = long_sarif["runs"][0]["results"][0]["message"]["text"]
        .as_str()
        .map(str::len)
        .unwrap_or(usize::MAX);
    assert_eq!(msg_len, MAX_SARIF_MESSAGE_BYTES);

    // Distillation rejects untrimmed strings, nil IDs, and invalid span_ids.
    let mut pad_repo = clean_distill();
    pad_repo.repo_id = " sharbh-dev/sample".to_owned();
    assert!(matches!(
        validate_distillation_record(&pad_repo),
        Err(TelemetryError::DistillationRejected(_))
    ));
    let mut zero_export = clean_distill();
    zero_export.export_id = [0u8; 16];
    assert!(validate_distillation_record(&zero_export).is_err());
    let mut zero_trace = clean_distill();
    zero_trace.trace_id = [0u8; 16];
    assert!(validate_distillation_record(&zero_trace).is_err());
    let mut zero_change = clean_distill();
    zero_change.change_id = ChangeId([0u8; 16]);
    assert!(validate_distillation_record(&zero_change).is_err());
    let mut empty_spans = clean_distill();
    empty_spans.span_ids.clear();
    assert!(validate_distillation_record(&empty_spans).is_err());
    let mut too_many_spans = clean_distill();
    too_many_spans.span_ids = vec![[1u8; 8]; MAX_DISTILL_SPAN_IDS + 1];
    assert!(validate_distillation_record(&too_many_spans).is_err());
    let mut zero_span = clean_distill();
    zero_span.span_ids = vec![[0u8; 8]];
    assert!(validate_distillation_record(&zero_span).is_err());

    // Ring flush rollover sorts numerically (9999 < 10000) and Unix hardlinks fail without dropping spans.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-tel-pass2-{}-{nanos}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let store = LocalTelemetryStore::new(16);
    assert!(store.emit(&base_span(Vec::new())).is_ok());
    assert!(fs::write(dir.join("spans-20261226-9999.jsonl"), b"{}\n").is_ok());
    assert!(fs::write(dir.join("spans-20261226-10000.jsonl"), b"{}\n").is_ok());
    let roll_cfg = RotatingSinkConfig {
        dir: dir.clone(),
        max_file_bytes: 1024 * 1024,
        max_files: 2,
        date_tag: "20261226".to_owned(),
    };
    assert_eq!(store.flush_to_jsonl(&roll_cfg), Ok(1));
    assert!(dir.join("spans-20261226-9999.jsonl").exists());
    assert!(dir.join("spans-20261226-10000.jsonl").exists());
    assert!(!dir.join("spans-20261226-0001.jsonl").exists());

    #[cfg(unix)]
    {
        let hard_dir = dir.join("hard");
        assert!(fs::create_dir_all(&hard_dir).is_ok());
        let target = hard_dir.join("target.jsonl");
        let log_file = hard_dir.join("spans-20261226-0001.jsonl");
        assert!(fs::write(&target, b"keep").is_ok());
        assert!(fs::hard_link(&target, &log_file).is_ok());
        let hard_store = LocalTelemetryStore::new(16);
        assert!(hard_store.emit(&base_span(Vec::new())).is_ok());
        let hard_cfg = RotatingSinkConfig::new(hard_dir, "20261226");
        assert!(matches!(
            hard_store.flush_to_jsonl(&hard_cfg),
            Err(TelemetryError::InvalidPath(_))
        ));
        assert_eq!(hard_store.diag_top().buffered_spans, 1);
    }

    let _ = fs::remove_dir_all(&dir);
}
