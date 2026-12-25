use srx_policy::ScrubStatus;
use srx_proto::{EgressTier, SandboxTier, SessionId};
use srx_sandbox::{
    EgressEnforcement, HostSandboxProbe, LocalSandboxProvider, LoopbackPreviewProxy,
    PinnedAllowRule, PreviewProxy, PreviewRoute, SandboxError, SandboxProvider, SandboxSpec,
    StreamingSecretScrubber, check_ip_allowed, check_redirect, match_pinned_allowlist,
    parse_and_check_host_ip, run_doctor_probes, strip_anti_spoof_headers,
};
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::time::Duration;

fn mock_probe(can_enforce_airgap_alone: bool, has_seatbelt: bool) -> HostSandboxProbe {
    HostSandboxProbe {
        os: "macos".to_owned(),
        arch: "aarch64".to_owned(),
        kernel_version: Some("25.0.0".to_owned()),
        has_kvm: false,
        landlock_abi: None,
        has_bwrap: false,
        ptrace_scope: None,
        has_cgroup_v2: false,
        has_seatbelt,
        macos_major: Some(15),
        has_apple_container: false,
        windows_job_objects: false,
        windows_restricted_tokens: false,
        can_enforce_airgap_alone,
        same_uid_ptrace_isolated: false,
        notes: Vec::new(),
    }
}

#[test]
fn v09_strict_airgap_fails_closed_without_kernel_support() {
    let provider = LocalSandboxProvider::from_probe(mock_probe(false, true), true);
    let spec = SandboxSpec {
        session_id: SessionId([1u8; 16]),
        requested_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: Vec::new(),
        command: vec!["/usr/bin/true".to_owned()],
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
    let err = provider.spawn(&spec);
    assert!(matches!(err, Err(SandboxError::InsufficientAirgap { .. })));

    let caps = provider.probe_capabilities();
    assert_eq!(caps.egress_enforcement, EgressEnforcement::BestEffort);
}

#[test]
fn v11_v23_ssrf_blocks_all_reserved_and_transition_ranges() -> Result<(), Box<dyn std::error::Error>>
{
    let blocked = [
        "0.0.0.0",
        "127.0.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "224.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "fe80::1",
        "fc00::1",
        "::ffff:169.254.169.254",
        "64:ff9b::1",
        "2002:7f00:1::",
        "2001::1",
    ];
    for raw in blocked {
        let ip: IpAddr = raw.parse()?;
        assert!(
            check_ip_allowed(ip, EgressTier::InternetRelay, false).is_err(),
            "expected {raw} to be blocked"
        );
    }
    assert!(parse_and_check_host_ip("fe80::1%en0", EgressTier::InternetRelay, false).is_err());

    let lan: IpAddr = "10.1.2.3".parse()?;
    assert!(check_ip_allowed(lan, EgressTier::LanVpnMesh, true).is_ok());

    let public_ip: IpAddr = "93.184.216.34".parse()?;
    assert!(check_ip_allowed(public_ip, EgressTier::InternetRelay, false).is_ok());
    Ok(())
}

#[test]
fn v12_v24_redirect_and_anti_spoof_guards() -> Result<(), Box<dyn std::error::Error>> {
    let rules = vec![
        PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "api.example.com".to_owned(),
            path_prefix: "/v1/".to_owned(),
            credential_slot: "llm".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
        PinnedAllowRule {
            scheme: "https".to_owned(),
            host: "cdn.example.com".to_owned(),
            path_prefix: "/".to_owned(),
            credential_slot: "cdn".to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 3,
        },
    ];

    assert!(
        check_redirect(
            "https",
            "api.example.com",
            "http://169.254.169.254/latest",
            &rules,
            EgressTier::InternetRelay,
            0,
            3,
        )
        .is_err()
    );

    let cross = check_redirect(
        "https",
        "api.example.com",
        "https://cdn.example.com/blob",
        &rules,
        EgressTier::InternetRelay,
        0,
        3,
    )?;
    assert!(cross.strip_auth_headers);

    let mut headers = vec![
        ("x-srx-role".to_owned(), "admin".to_owned()),
        ("srx.policy_applied".to_owned(), "true".to_owned()),
        ("content-type".to_owned(), "application/json".to_owned()),
    ];
    strip_anti_spoof_headers(&mut headers);
    assert_eq!(headers.len(), 1);
    assert_eq!(headers[0].0, "content-type");
    Ok(())
}

#[test]
fn v13_streaming_scrubber_detects_chunk_split_secret() {
    let mut scrubber = StreamingSecretScrubber::new();
    let part1 = b"prefix ghp_1234567890";
    let part2 = b"abcdefghij1234567890123456 suffix";
    let _ = scrubber.push_chunk(part1);
    let second = scrubber.push_chunk(part2);
    assert!(matches!(second, ScrubStatus::SecretFound { .. }));
}

#[test]
fn v20_v23_preview_proxy_isolates_routes_and_rejects_expired()
-> Result<(), Box<dyn std::error::Error>> {
    let proxy = LoopbackPreviewProxy::new();
    let host = LoopbackPreviewProxy::format_loopback_host("feat/login", "wt-1");
    assert!(LoopbackPreviewProxy::is_valid_flat_localhost(&host));
    assert!(!LoopbackPreviewProxy::is_valid_flat_localhost(
        "a.b.localhost"
    ));

    proxy.register_route(
        &PreviewRoute {
            branch_slug: "feat-login".to_owned(),
            worktree_id: "wt-1".to_owned(),
            leased_port: 4123,
            loopback_host: host.clone(),
            expires_ns: 2_000,
        },
        1_000,
    )?;

    let Some(token) = proxy.cookie_token_for("feat-login") else {
        panic!("expected preview cookie token");
    };
    let port = proxy.authorize_request(
        "feat-login",
        &token,
        Some(&host),
        Some("same-origin"),
        1_500,
    )?;
    assert_eq!(port, 4123);

    assert!(
        proxy
            .authorize_request("feat-login", &token, Some(&host), Some("cross-site"), 1_500)
            .is_err()
    );
    assert!(
        proxy
            .authorize_request(
                "feat-login",
                &token,
                Some(&host),
                Some("same-origin"),
                2_500
            )
            .is_err()
    );

    let removed = proxy.remove_worktree_routes("wt-1")?;
    assert_eq!(removed, 1);
    Ok(())
}

#[test]
fn doctor_report_validates_cedar_schema() {
    let report = run_doctor_probes();
    assert!(report.cedar_schema_valid);
    assert_eq!(report.kdf_min_memory_kib, 65_536);
}

#[cfg(feature = "proxy")]
#[test]
fn v14_v21_proxy_features_fail_closed_on_ca_rejection() -> Result<(), Box<dyn std::error::Error>> {
    use srx_sandbox::ProxyMode;
    use srx_sandbox::proxy_server::{
        EphemeralSessionCa, build_rustls_client_config, handle_mitm_handshake_outcome,
    };

    let ca = EphemeralSessionCa::generate("test-ca")?;
    assert!(ca.cert_pem.contains("BEGIN CERTIFICATE"));
    assert!(ca.has_key());
    assert!(matches!(
        handle_mitm_handshake_outcome(ProxyMode::OptInLocalCaMitm, true),
        Err(SandboxError::CaRejectedByClient)
    ));
    let _tls = build_rustls_client_config()?;
    Ok(())
}

#[test]
fn ssrf_airgap_reserved_allowlist_and_redirect_hardening() -> Result<(), Box<dyn std::error::Error>>
{
    let pub_v4: IpAddr = "93.184.216.34".parse()?;
    let pub_v6: IpAddr = "2606:2800:220:1:248:1893:25c8:1946".parse()?;
    assert!(check_ip_allowed(pub_v4, EgressTier::AirgapLocal, false).is_err());
    assert!(check_ip_allowed(pub_v6, EgressTier::AirgapLocal, false).is_err());

    for raw in [
        "192.0.0.1",
        "192.0.2.1",
        "198.18.0.1",
        "198.51.100.1",
        "203.0.113.1",
        "::ffff:0:169.254.169.254",
        "100::1",
        "2001:2::1",
        "2001:db8::1",
    ] {
        let ip: IpAddr = raw.parse()?;
        assert!(
            check_ip_allowed(ip, EgressTier::InternetRelay, false).is_err(),
            "expected {raw} to be blocked"
        );
    }

    let rules = vec![PinnedAllowRule {
        scheme: "https".to_owned(),
        host: "api.example.com".to_owned(),
        path_prefix: "/v1".to_owned(),
        credential_slot: "llm".to_owned(),
        account_handle_header: None,
        require_cedar_permit: true,
        max_redirects: 3,
    }];
    assert!(match_pinned_allowlist("https", "api.example.com", "/v1", &rules).is_some());
    assert!(match_pinned_allowlist("https", "api.example.com", "/v1/chat", &rules).is_some());
    assert!(match_pinned_allowlist("https", "api.example.com", "/v1-evil", &rules).is_none());
    assert!(match_pinned_allowlist("https", "api.example.com", "/v1/../admin", &rules).is_none());
    assert!(
        match_pinned_allowlist("https", "api.example.com", "/v1/%2e%2e/admin", &rules).is_none()
    );

    assert!(
        check_redirect(
            "https",
            "api.example.com",
            "https://api.example.com@169.254.169.254/v1/",
            &rules,
            EgressTier::InternetRelay,
            0,
            3,
        )
        .is_err()
    );
    assert!(
        check_redirect(
            "https",
            "api.example.com",
            "https://api.example.com?@evil/v1/",
            &rules,
            EgressTier::InternetRelay,
            0,
            3,
        )
        .is_err()
    );
    let port_change = check_redirect(
        "https",
        "api.example.com",
        "https://api.example.com:8443/v1/chat",
        &rules,
        EgressTier::InternetRelay,
        0,
        3,
    )?;
    assert!(port_change.strip_auth_headers);
    Ok(())
}

#[test]
fn preview_cookies_unforgeable_and_collisions_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let p1 = LoopbackPreviewProxy::new();
    let p2 = LoopbackPreviewProxy::new();
    let route = PreviewRoute {
        branch_slug: "feat-a".to_owned(),
        worktree_id: "wt-a".to_owned(),
        leased_port: 4200,
        loopback_host: LoopbackPreviewProxy::format_loopback_host("feat-a", "wt-a"),
        expires_ns: 2_000,
    };
    p1.register_route(&route, 1_000)?;
    p2.register_route(&route, 1_000)?;
    assert_ne!(p1.cookie_token_for("feat-a"), p2.cookie_token_for("feat-a"));

    let dup_port = PreviewRoute {
        branch_slug: "feat-b".to_owned(),
        worktree_id: "wt-b".to_owned(),
        leased_port: 4200,
        loopback_host: LoopbackPreviewProxy::format_loopback_host("feat-b", "wt-b"),
        expires_ns: 2_000,
    };
    assert!(matches!(
        p1.register_route(&dup_port, 1_000),
        Err(SandboxError::PolicyDenied(_))
    ));
    Ok(())
}

#[test]
fn streaming_scrubber_handles_split_utf8_and_urlsafe_base64() {
    let mut scrubber = StreamingSecretScrubber::new();
    // Split 4-byte emoji U+1F600 (F0 9F 98 80) across chunks, then URL-safe base64 of "ghp_abcdefghij123456".
    let emoji = "\u{1F600}".as_bytes();
    let _ = scrubber.push_chunk(&emoji[..2]);
    // Standard base64 of "ghp_1234567890abcdef" with URL-safe alphabet check.
    let mut chunk2 = Vec::from(&emoji[2..]);
    chunk2.extend_from_slice(b" Z2hwXzEyMzQ1Njc4OTBhYmNkZWY=");
    let status = scrubber.push_chunk(&chunk2);
    assert!(matches!(status, ScrubStatus::SecretFound { .. }));
}

#[cfg(feature = "proxy")]
#[test]
fn proxy_airgap_kdf_floor_and_ca_file_lifecycle() -> Result<(), Box<dyn std::error::Error>> {
    use srx_sandbox::kdf::BoundedArgon2id;
    use srx_sandbox::proxy_server::{ScopedProxySupervisor, validate_proxy_request};
    use srx_sandbox::{EgressProxy, ProxyConfig, ProxyMode};

    let cfg = ProxyConfig {
        session_id: SessionId([7u8; 16]),
        mode: ProxyMode::OptInLocalCaMitm,
        egress_tier: EgressTier::AirgapLocal,
        allowlist: vec![],
        deny_private_ranges: true,
        max_body_bytes: 1024,
    };
    let mut hdrs = Vec::new();
    assert!(matches!(
        validate_proxy_request(&cfg, "https", "api.example.com", "/v1", 0, &mut hdrs),
        Err(SandboxError::PolicyDenied(_))
    ));
    assert!(matches!(
        BoundedArgon2id::validate_params(32_768, 3, 1),
        Err(SandboxError::KdfMemoryCapViolation { .. })
    ));

    let sup = ScopedProxySupervisor::new();
    let session = sup.start_session(&cfg)?;
    let Some(ca_path) = session.ca_cert_path else {
        panic!("expected CA cert path in OptInLocalCaMitm");
    };
    assert!(std::path::Path::new(&ca_path).is_file());
    sup.stop_session(cfg.session_id)?;
    assert!(!std::path::Path::new(&ca_path).exists());

    // ADR-0010: TLS 1.3-only outbound config constructs cleanly with ring + webpki-roots.
    let _pqc_cfg = srx_sandbox::proxy_server::build_pqc_strict_rustls_client_config()?;
    Ok(())
}

#[test]
fn g17_7_streaming_scrubber_detects_armored_pqc_keys_across_chunk_splits() {
    let mut sk_scrubber = StreamingSecretScrubber::new();
    assert!(matches!(
        sk_scrubber.push_chunk(b"export SRX-PQC-"),
        ScrubStatus::Clean
    ));
    assert!(matches!(
        sk_scrubber.push_chunk(b"SK1:canarydeadbeef0123456789"),
        ScrubStatus::SecretFound { .. }
    ));

    let mut wrap_scrubber = StreamingSecretScrubber::new();
    assert!(matches!(
        wrap_scrubber.push_chunk(b"key=SRX-PQC-WR"),
        ScrubStatus::Clean
    ));
    assert!(matches!(
        wrap_scrubber.push_chunk(b"AP1:canary9876543210fedcba"),
        ScrubStatus::SecretFound { .. }
    ));

    let (redacted_sk, count_sk) = sk_scrubber.redact("SRX-PQC-SK1:canarydeadbeef0123456789");
    assert_eq!(count_sk, 1);
    assert_eq!(redacted_sk, "[REDACTED:SRX]");

    let (redacted_wrap, count_wrap) = wrap_scrubber.redact("SRX-PQC-WRAP1:canary9876543210fedcba");
    assert_eq!(count_wrap, 1);
    assert_eq!(redacted_wrap, "[REDACTED:SRX]");
}

#[test]
fn ff012_broker_secret_refs_parse_resolve_and_reject_unsafe_inputs() {
    use srx_sandbox::{
        BrokerSecretRef, BrokerSecretResolver, InMemoryBrokerResolver, parse_broker_secret_ref,
    };

    let aws = parse_broker_secret_ref("aws://us-east-1/sharbh/gitlab#token")
        .unwrap_or_else(|e| panic!("aws ref: {e}"));
    assert_eq!(
        aws,
        BrokerSecretRef::AwsSecretsManager {
            region: "us-east-1".to_owned(),
            secret_id: "sharbh/gitlab".to_owned(),
            json_key: Some("token".to_owned()),
        }
    );
    assert_eq!(aws.redacted_label(), "aws://us-east-1/sharbh/gitlab#token");

    let op = parse_broker_secret_ref("op://Engineering/Linear/api_key")
        .unwrap_or_else(|e| panic!("op ref: {e}"));
    assert_eq!(
        op,
        BrokerSecretRef::OnePassword {
            vault: "Engineering".to_owned(),
            item: "Linear".to_owned(),
            field: "api_key".to_owned(),
        }
    );

    let kc = parse_broker_secret_ref("keychain://sharbh/gitea")
        .unwrap_or_else(|e| panic!("keychain ref: {e}"));
    assert_eq!(kc.redacted_label(), "keychain://sharbh/gitea");

    for bad in [
        "",
        "http://example.com/secret",
        "aws://us-east-1/../etc/passwd",
        "op://vault/item/field;rm",
        "op://vault/item",
        "keychain://svc/acct$HOME",
        "op://vault/item/ghp_1234567890abcdef1234",
        "aws://us-east-1/bad space",
    ] {
        assert!(
            parse_broker_secret_ref(bad).is_err(),
            "expected rejection for {bad:?}"
        );
    }

    let mut resolver = InMemoryBrokerResolver::new();
    resolver
        .insert("op://Engineering/Linear/api_key", "lin_secret_value_123")
        .unwrap_or_else(|e| panic!("insert: {e}"));
    assert_eq!(
        resolver
            .resolve(&op)
            .unwrap_or_else(|e| panic!("resolve: {e}")),
        "lin_secret_value_123"
    );
    let miss_err = resolver
        .resolve(&kc)
        .err()
        .unwrap_or_else(|| panic!("expected miss"));
    assert!(!miss_err.to_string().contains("lin_secret_value_123"));
}

#[cfg(unix)]
#[test]
fn tier1_microvm_spawn_fails_closed_and_never_stamps_tier1_on_local_process()
-> Result<(), Box<dyn std::error::Error>> {
    let base_spec = |requested_tier| SandboxSpec {
        session_id: SessionId([9u8; 16]),
        requested_tier,
        egress_tier: EgressTier::AirgapLocal,
        worktree_root: "/tmp".to_owned(),
        read_only_mounts: Vec::new(),
        command: vec!["/usr/bin/true".to_owned()],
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

    let mut tier1_probe = mock_probe(true, true);
    tier1_probe.has_kvm = true;
    tier1_probe.has_apple_container = true;
    let provider = LocalSandboxProvider::from_probe(tier1_probe, true);

    assert_eq!(
        provider.probe_capabilities().tier,
        SandboxTier::Tier1MicroVm
    );
    let err = provider.spawn(&base_spec(SandboxTier::Tier1MicroVm));
    assert!(matches!(
        err,
        Err(SandboxError::PlatformMismatch {
            required,
            actual,
        }) if required == "Tier1MicroVm" && actual == "local-process"
    ));

    let tier2_handle = provider.spawn(&base_spec(SandboxTier::Tier2OsSandbox))?;
    assert_eq!(tier2_handle.tier_used, SandboxTier::Tier2OsSandbox);
    assert!(
        tier2_handle
            .residual_risk_note
            .as_deref()
            .is_some_and(|note| note.contains("microvm_backend=unavailable"))
    );
    provider.terminate_tree(&tier2_handle)?;

    let mut kvm_only_probe = mock_probe(true, false);
    kvm_only_probe.os = "linux".to_owned();
    kvm_only_probe.has_kvm = true;
    let kvm_only_provider = LocalSandboxProvider::from_probe(kvm_only_probe, true);

    assert_eq!(
        kvm_only_provider.probe_capabilities().tier,
        SandboxTier::Tier1MicroVm
    );
    let err = kvm_only_provider.spawn(&base_spec(SandboxTier::Tier1MicroVm));
    assert!(matches!(
        err,
        Err(SandboxError::PlatformMismatch {
            required,
            actual,
        }) if required == "Tier1MicroVm" && actual == "local-process"
    ));

    let downgraded_handle = kvm_only_provider.spawn(&base_spec(SandboxTier::Tier2OsSandbox))?;
    assert_eq!(downgraded_handle.tier_used, SandboxTier::Tier3WorktreeOnly);
    assert!(
        downgraded_handle
            .residual_risk_note
            .as_deref()
            .is_some_and(|note| note.contains("microvm_backend=unavailable"))
    );
    kvm_only_provider.terminate_tree(&downgraded_handle)?;
    Ok(())
}
