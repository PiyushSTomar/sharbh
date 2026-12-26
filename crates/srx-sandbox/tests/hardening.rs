//! Hardening tests for `LoopbackPreviewProxy`, `srx-jail`, and `srx-proxy` confinement.

use srx_sandbox::{
    LoopbackPreviewProxy, MAX_PREVIEW_ROUTES, PreviewProxy, PreviewRoute, SandboxError,
};

#[test]
fn preview_proxy_enforces_route_cap_and_reclaims_expired_leases() {
    let proxy = LoopbackPreviewProxy::new();
    let shared_host = LoopbackPreviewProxy::format_loopback_host("feat-a", "wt-1");
    let r1 = PreviewRoute {
        worktree_id: "wt-1".to_owned(),
        branch_slug: "feat-a".to_owned(),
        loopback_host: shared_host.clone(),
        leased_port: 4100,
        expires_ns: 100,
    };
    proxy
        .register_route(&r1, 10)
        .unwrap_or_else(|e| panic!("register r1 failed: {e}"));

    // Active lease blocks reuse by another branch at t=50.
    let conflict = PreviewRoute {
        worktree_id: "wt-2".to_owned(),
        branch_slug: "feat-b".to_owned(),
        loopback_host: shared_host.clone(),
        leased_port: 4100,
        expires_ns: 200,
    };
    assert!(matches!(
        proxy.register_route(&conflict, 50),
        Err(SandboxError::PolicyDenied(_))
    ));

    // At t=100, r1 is expired and purged automatically so feat-b can reuse host and port.
    proxy
        .register_route(&conflict, 100)
        .unwrap_or_else(|e| panic!("reuse after expiry failed: {e}"));
    assert_eq!(proxy.purge_expired(200), Ok(1));

    // Fill route table to MAX_PREVIEW_ROUTES; the next distinct slug must fail closed.
    for i in 0..MAX_PREVIEW_ROUTES {
        let slug = format!("branch-{i}");
        let route = PreviewRoute {
            worktree_id: format!("wt-{i}"),
            branch_slug: slug.clone(),
            loopback_host: LoopbackPreviewProxy::format_loopback_host(&slug, &format!("wt-{i}")),
            leased_port: 5000 + (i as u16),
            expires_ns: 1000,
        };
        proxy
            .register_route(&route, 100)
            .unwrap_or_else(|e| panic!("register {i} failed: {e}"));
    }
    let overflow = PreviewRoute {
        worktree_id: "wt-over".to_owned(),
        branch_slug: "branch-over".to_owned(),
        loopback_host: LoopbackPreviewProxy::format_loopback_host("branch-over", "wt-over"),
        leased_port: 6000,
        expires_ns: 1000,
    };
    assert!(matches!(
        proxy.register_route(&overflow, 100),
        Err(SandboxError::PolicyDenied(_))
    ));

    assert_eq!(proxy.purge_expired(1000), Ok(MAX_PREVIEW_ROUTES));
    assert!(
        proxy
            .list_routes(1000)
            .unwrap_or_else(|e| panic!("list_routes: {e}"))
            .is_empty()
    );
}

#[cfg(feature = "jail")]
#[test]
fn srx_jail_cli_help_probe_and_symlink_guards() {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-jail");
    let help = Command::new(bin)
        .arg("--help")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --help failed: {e}"));
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--probe"));

    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --version failed: {e}"));
    assert!(ver.status.success());

    let probe = Command::new(bin)
        .arg("--probe")
        .output()
        .unwrap_or_else(|e| panic!("srx-jail --probe failed: {e}"));
    assert!(probe.status.success());
    let _: serde_json::Value =
        serde_json::from_slice(&probe.stdout).unwrap_or_else(|e| panic!("probe JSON invalid: {e}"));

    let unknown = Command::new(bin)
        .args(["--evil-flag", "--", "/usr/bin/true"])
        .output()
        .unwrap_or_else(|e| panic!("srx-jail unknown flag failed: {e}"));
    assert!(!unknown.status.success());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-sb-j-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));

    let miss_wt = Command::new(bin)
        .args(["--worktree"])
        .arg(dir.join("missing"))
        .args(["--", "/usr/bin/true"])
        .output()
        .unwrap_or_else(|e| panic!("srx-jail missing wt failed: {e}"));
    assert!(!miss_wt.status.success());

    #[cfg(unix)]
    {
        let real_wt = dir.join("real-wt");
        let real_file = dir.join("real-file");
        let sym_wt = dir.join("sym-wt");
        let sym_file = dir.join("sym-file");
        fs::create_dir_all(&real_wt).unwrap_or_else(|e| panic!("mkdir real-wt: {e}"));
        fs::write(&real_file, b"ok").unwrap_or_else(|e| panic!("write real-file: {e}"));
        std::os::unix::fs::symlink(&real_wt, &sym_wt).unwrap_or_else(|e| panic!("sym wt: {e}"));
        std::os::unix::fs::symlink(&real_file, &sym_file)
            .unwrap_or_else(|e| panic!("sym file: {e}"));

        let sym_wt_out = Command::new(bin)
            .arg("--worktree")
            .arg(&sym_wt)
            .args(["--", "/usr/bin/true"])
            .output()
            .unwrap_or_else(|e| panic!("srx-jail sym wt failed: {e}"));
        assert!(!sym_wt_out.status.success());

        let sym_ro_out = Command::new(bin)
            .arg("--worktree")
            .arg(&real_wt)
            .arg("--read-only-mount")
            .arg(&sym_file)
            .args(["--", "/usr/bin/true"])
            .output()
            .unwrap_or_else(|e| panic!("srx-jail sym ro failed: {e}"));
        assert!(!sym_ro_out.status.success());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(feature = "proxy")]
#[test]
fn srx_proxy_cli_help_and_config_confinement_guards() {
    use std::fs;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-proxy");
    let help = Command::new(bin)
        .arg("--help")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy --help failed: {e}"));
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--kdf-helper"));

    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy --version failed: {e}"));
    assert!(ver.status.success());

    let unknown = Command::new(bin)
        .arg("--evil-flag")
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy unknown flag failed: {e}"));
    assert!(!unknown.status.success());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("sx-sb-p-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir failed: {e}"));

    let fake_key = "0".repeat(64);
    let big_cfg = dir.join("big.json");
    fs::write(&big_cfg, vec![b'a'; 300 * 1024]).unwrap_or_else(|e| panic!("write big cfg: {e}"));
    let big_out = Command::new(bin)
        .args(["--receipt-pubkey-hex", &fake_key, "--config-json"])
        .arg(&big_cfg)
        .output()
        .unwrap_or_else(|e| panic!("srx-proxy big cfg failed: {e}"));
    assert!(!big_out.status.success());

    #[cfg(unix)]
    {
        let small_cfg = dir.join("small.json");
        let sym_cfg = dir.join("sym.json");
        fs::write(&small_cfg, b"{}").unwrap_or_else(|e| panic!("write small cfg: {e}"));
        std::os::unix::fs::symlink(&small_cfg, &sym_cfg).unwrap_or_else(|e| panic!("sym cfg: {e}"));
        let sym_out = Command::new(bin)
            .args(["--receipt-pubkey-hex", &fake_key, "--config-json"])
            .arg(&sym_cfg)
            .output()
            .unwrap_or_else(|e| panic!("srx-proxy sym cfg failed: {e}"));
        assert!(!sym_out.status.success());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn broker_secret_refs_and_resolver_reject_flags_controls_regions_and_bad_secrets() {
    use srx_sandbox::{
        BrokerSecretRef, InMemoryBrokerResolver, MAX_BROKER_SECRET_BYTES, parse_broker_secret_ref,
    };

    for bad in [
        "aws://us-east-1/--endpoint-url=evil",
        "op://-v/i/f",
        "keychain://-s/a",
        "aws://us-east-1/id\u{202E}name",
        "aws://US-EAST-1/secret",
        "aws://useast1/secret",
        "aws://us--east-1/secret",
        "op://vault/item/field'quote",
        "keychain://svc/acct?query",
    ] {
        assert!(
            parse_broker_secret_ref(bad).is_err(),
            "expected broker ref rejection for {bad:?}"
        );
    }

    // Strict serde denies unknown fields.
    let unknown_field = r#"{"OsKeychain":{"service":"s","account":"a","extra":1}}"#;
    assert!(serde_json::from_str::<BrokerSecretRef>(unknown_field).is_err());

    let mut resolver = InMemoryBrokerResolver::new();
    assert!(resolver.insert("keychain://svc/acct", "").is_err());
    assert!(resolver.insert("keychain://svc/acct", "has\0nul").is_err());
    let oversize = "a".repeat(MAX_BROKER_SECRET_BYTES + 1);
    assert!(resolver.insert("keychain://svc/acct", oversize).is_err());
}

#[test]
fn ssrf_and_redirect_block_nonstandard_ipv4_local_hosts_dot_segments_and_downgrades() {
    use srx_proto::EgressTier;
    use srx_sandbox::{
        PinnedAllowRule, check_redirect, match_pinned_allowlist, parse_and_check_host_ip,
    };

    for bad_host in [
        "2130706433",
        "0x7f000001",
        "0177.0.0.1",
        "127.1",
        "localhost",
        "localhost.",
        "foo.localhost",
        "printer.local",
        "metadata.google.internal",
        "api.example.com\u{202E}",
    ] {
        assert!(
            parse_and_check_host_ip(bad_host, EgressTier::InternetRelay, false).is_err(),
            "expected host SSRF block for {bad_host:?}"
        );
    }

    let rules = vec![
        PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "api.example.com".to_owned(),
            path_prefix: "/v1".to_owned(),
            credential_slot: "llm".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
        PinnedAllowRule {
            scheme: "http".to_owned(),
            host: "api.example.com".to_owned(),
            path_prefix: "/v1".to_owned(),
            credential_slot: "llm".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
    ];

    for bad_path in ["/v1/./admin", "/v1/%00evil", "/v1/%252e%252e/admin"] {
        assert!(
            match_pinned_allowlist("https", "api.example.com", bad_path, &rules).is_none(),
            "expected path rejection for {bad_path:?}"
        );
    }

    for bad_location in [
        "http://api.example.com/v1/chat",
        "https://[::1]evil/v1/chat",
        "https://api.example.com:/v1/chat",
        "https://api.example.com:0/v1/chat",
        "https://api.example.com:99999/v1/chat",
        "https://api.example.com/v1/chat\u{202E}",
    ] {
        assert!(
            check_redirect(
                "https",
                "api.example.com",
                bad_location,
                &rules,
                EgressTier::InternetRelay,
                0,
                3,
            )
            .is_err(),
            "expected redirect rejection for {bad_location:?}"
        );
    }
}

#[test]
fn preview_label_and_provider_spawn_validation_guards() {
    use srx_proto::{EgressTier, SandboxTier, SessionId};
    use srx_sandbox::{LocalSandboxProvider, SandboxProvider, SandboxSpec};
    use std::collections::BTreeMap;
    use std::time::Duration;

    let too_long_label = format!("{}.localhost", "a".repeat(64));
    assert!(!LoopbackPreviewProxy::is_valid_flat_localhost(
        &too_long_label
    ));

    let proxy = LoopbackPreviewProxy::new();
    let valid_host = LoopbackPreviewProxy::format_loopback_host("feat", "wt-1");
    assert!(
        proxy
            .register_route(
                &PreviewRoute {
                    branch_slug: "".to_owned(),
                    worktree_id: "wt-1".to_owned(),
                    leased_port: 4300,
                    loopback_host: valid_host.clone(),
                    expires_ns: 1000,
                },
                10,
            )
            .is_err()
    );
    assert!(
        proxy
            .register_route(
                &PreviewRoute {
                    branch_slug: "feat\u{202E}".to_owned(),
                    worktree_id: "wt-1".to_owned(),
                    leased_port: 4300,
                    loopback_host: valid_host,
                    expires_ns: 1000,
                },
                10,
            )
            .is_err()
    );

    let provider = LocalSandboxProvider::new(false);
    let empty_cmd = SandboxSpec {
        session_id: SessionId([1u8; 16]),
        requested_tier: SandboxTier::Tier3WorktreeOnly,
        egress_tier: EgressTier::AirgapLocal,
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: Vec::new(),
        command: Vec::new(),
        clean_env: BTreeMap::new(),
        wall_timeout: Duration::from_secs(5),
        memory_limit_bytes: 64 * 1024 * 1024,
        cpu_quota_percent: 100,
        max_pids: 16,
        local_ca_bundle_path: None,
        proxy_listen_addr: None,
        writable_dirs: Vec::new(),
        allow_unix_socket_dir: None,
        inherit_handles: Vec::new(),
    };
    assert!(matches!(
        provider.spawn(&empty_cmd),
        Err(SandboxError::PolicyDenied(_))
    ));

    let bad_proxy_addr = SandboxSpec {
        command: vec!["/usr/bin/true".to_owned()],
        proxy_listen_addr: Some("0.0.0.0:8080".to_owned()),
        ..empty_cmd
    };
    assert!(matches!(
        provider.spawn(&bad_proxy_addr),
        Err(SandboxError::SsrfBlocked { .. })
    ));
}

#[cfg(feature = "proxy")]
#[test]
fn proxy_kdf_caps_zero_key_oversized_receipt_and_ca_cn_guards() {
    use srx_proto::{EgressTier, SessionId};
    use srx_sandbox::kdf::{
        BoundedArgon2id, MAX_KDF_ITERATIONS, MAX_KDF_MEMORY_KIB, MAX_KDF_PARALLELISM,
        MIN_KDF_ITERATIONS, MIN_KDF_PARALLELISM, derive_sync,
    };
    use srx_sandbox::proxy_server::{
        EphemeralSessionCa, MAX_RECEIPT_B64_BYTES, ScopedProxySupervisor, verify_proxy_receipt,
    };
    use srx_sandbox::{EgressProxy, MIN_KDF_MEMORY_KIB, ProxyConfig, ProxyMode};
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    assert!(
        BoundedArgon2id::validate_params(
            MAX_KDF_MEMORY_KIB + 1,
            MIN_KDF_ITERATIONS,
            MIN_KDF_PARALLELISM
        )
        .is_err()
    );
    assert!(
        BoundedArgon2id::validate_params(
            MIN_KDF_MEMORY_KIB,
            MAX_KDF_ITERATIONS + 1,
            MIN_KDF_PARALLELISM
        )
        .is_err()
    );
    assert!(
        BoundedArgon2id::validate_params(
            MIN_KDF_MEMORY_KIB,
            MIN_KDF_ITERATIONS,
            MAX_KDF_PARALLELISM + 1
        )
        .is_err()
    );
    assert!(
        derive_sync(
            b"",
            &[1u8; 32],
            MIN_KDF_MEMORY_KIB,
            MIN_KDF_ITERATIONS,
            MIN_KDF_PARALLELISM
        )
        .is_err()
    );
    assert!(
        derive_sync(
            b"pass",
            &[0u8; 32],
            MIN_KDF_MEMORY_KIB,
            MIN_KDF_ITERATIONS,
            MIN_KDF_PARALLELISM
        )
        .is_err()
    );

    let consumed = Mutex::new(BTreeMap::new());
    assert!(
        verify_proxy_receipt(
            Some("AAAA"),
            b"body",
            &[0u8; 32],
            "https://api.example.com/v1",
            &consumed,
            100,
        )
        .is_err()
    );
    let huge = "A".repeat(MAX_RECEIPT_B64_BYTES + 1);
    assert!(
        verify_proxy_receipt(
            Some(&huge),
            b"body",
            &[1u8; 32],
            "https://api.example.com/v1",
            &consumed,
            100,
        )
        .is_err()
    );

    assert!(EphemeralSessionCa::generate("").is_err());
    assert!(EphemeralSessionCa::generate("bad\u{202E}cn").is_err());

    let sup = ScopedProxySupervisor::new();
    let zero_sid_cfg = ProxyConfig {
        session_id: SessionId([0u8; 16]),
        mode: ProxyMode::ScopedReverseProxy,
        egress_tier: EgressTier::AirgapLocal,
        allowlist: vec![],
        deny_private_ranges: true,
        max_body_bytes: 1024,
    };
    assert!(sup.start_session(&zero_sid_cfg).is_err());
}

#[cfg(feature = "jail")]
#[test]
fn srx_jail_rejects_excessive_ro_mounts_and_control_worktree() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-jail");
    let mut cmd = Command::new(bin);
    cmd.args(["--worktree", "/tmp"]);
    for _ in 0..65 {
        cmd.args(["--read-only-mount", "/tmp"]);
    }
    cmd.args(["--", "/usr/bin/true"]);
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("srx-jail ro cap run failed: {e}"));
    assert!(!out.status.success());

    let ctrl_out = Command::new(bin)
        .args(["--worktree", "/tmp\u{202E}", "--", "/usr/bin/true"])
        .output()
        .unwrap_or_else(|e| panic!("srx-jail ctrl run failed: {e}"));
    assert!(!ctrl_out.status.success());
}

#[test]
fn sandbox_pass2_preview_csrf_broker_invisibles_and_streaming_scrubber_hardening() {
    use srx_policy::ScrubStatus;
    use srx_sandbox::{StreamingSecretScrubber, parse_broker_secret_ref};

    // Preview rejects untrimmed/whitespace slug or worktree_id and missing (None, None) CSRF headers.
    let proxy = LoopbackPreviewProxy::new();
    let host = LoopbackPreviewProxy::format_loopback_host("feat", "wt-1");
    for (slug, wt) in [
        (" feat", "wt-1"),
        ("feat ", "wt-1"),
        ("fe at", "wt-1"),
        ("feat", "wt 1"),
    ] {
        assert!(
            proxy
                .register_route(
                    &PreviewRoute {
                        branch_slug: slug.to_owned(),
                        worktree_id: wt.to_owned(),
                        leased_port: 4400,
                        loopback_host: host.clone(),
                        expires_ns: 1000,
                    },
                    10,
                )
                .is_err()
        );
    }
    assert!(
        proxy
            .register_route(
                &PreviewRoute {
                    branch_slug: "feat-csrf".to_owned(),
                    worktree_id: "wt-csrf".to_owned(),
                    leased_port: 4401,
                    loopback_host: host.clone(),
                    expires_ns: 1000,
                },
                10,
            )
            .is_ok()
    );
    let token = proxy
        .cookie_token_for("feat-csrf")
        .unwrap_or_else(|| panic!("expected cookie token"));
    assert!(matches!(
        proxy.authorize_request("feat-csrf", &token, None, None, 100),
        Err(SandboxError::PolicyDenied(_))
    ));
    assert_eq!(
        proxy.authorize_request("feat-csrf", &token, Some(&host), None, 100),
        Ok(4401)
    );

    // BrokerSecretRef rejects Hangul filler U+3164 and Unicode tag U+E0001.
    assert!(parse_broker_secret_ref("aws://us-east-1/id\u{3164}name").is_err());
    assert!(parse_broker_secret_ref("keychain://svc/acct\u{E0001}").is_err());

    // StreamingSecretScrubber detects ANSI-split, BiDi/ZWSP-split, and double-URL-encoded secrets.
    let secret = format!("{}{}", "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let mut s1 = StreamingSecretScrubber::new();
    assert!(matches!(
        s1.push_chunk(format!("ghp_\x1b[31m{}", &secret[4..]).as_bytes()),
        ScrubStatus::SecretFound { .. }
    ));

    let mut s2 = StreamingSecretScrubber::new();
    assert!(matches!(
        s2.push_chunk(format!("ghp_\u{200B}\u{3164}{}", &secret[4..]).as_bytes()),
        ScrubStatus::SecretFound { .. }
    ));

    let mut s3 = StreamingSecretScrubber::new();
    let double_encoded = format!("tok=ghp%255F{}", &secret[4..]);
    assert!(matches!(
        s3.push_chunk(double_encoded.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ));
}
