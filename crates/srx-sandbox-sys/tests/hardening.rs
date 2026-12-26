use srx_sandbox_sys::{
    SbplConfig, generate_sbpl_profile, is_blocked_env_key, scrub_child_env,
    validate_windows_batch_args,
};
use std::collections::BTreeMap;

#[test]
fn sbpl_rule_order_and_safe_path_guards() {
    let profile = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/tmp/wt".to_owned(),
        read_only_mounts: vec!["/tmp/ro".to_owned(), "/tmp/../etc".to_owned()],
        writable_dirs: Vec::new(),
        deny_network: true,
        allow_loopback_port: Some(0),
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: Some("/tmp/wt/sock".to_owned()),
        allow_metal: false,
        metal_cache_dir: Some("/tmp/wt/metal".to_owned()),
    });

    let metal_allow = profile
        .find("(allow file-read* file-write* (subpath \"/tmp/wt/metal\"))")
        .unwrap_or_else(|| panic!("missing metal cache allow"));
    let sock_allow = profile
        .find("(allow file-read* file-write* (subpath \"/tmp/wt/sock\"))")
        .unwrap_or_else(|| panic!("missing socket dir allow"));
    let ro_deny = profile
        .find("(deny file-write* (subpath \"/tmp/ro\"))")
        .unwrap_or_else(|| panic!("missing read_only_mounts deny"));
    let git_deny = profile
        .find("(deny file-write* (subpath \"/tmp/wt/.git\"))")
        .unwrap_or_else(|| panic!("missing .git deny"));

    assert!(metal_allow < ro_deny);
    assert!(metal_allow < git_deny);
    assert!(sock_allow < ro_deny);
    assert!(sock_allow < git_deny);
    assert!(!profile.contains("localhost:0"));
    assert!(!profile.contains("/tmp/../etc"));

    let bad_paths = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/".to_owned(),
        read_only_mounts: vec!["relative/path".to_owned()],
        writable_dirs: Vec::new(),
        deny_network: true,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: Some("/tmp/../escape".to_owned()),
        allow_metal: false,
        metal_cache_dir: Some("relative-cache\n".to_owned()),
    });
    assert!(!bad_paths.contains("(allow file-write* (subpath \"/\"))"));
    assert!(!bad_paths.contains("relative/path"));
    assert!(!bad_paths.contains("escape"));
    assert!(!bad_paths.contains("relative-cache"));
}

#[test]
fn scrub_child_env_blocks_loader_cloud_and_invalid_entries() {
    let blocked = [
        "LD_DEBUG",
        "DYLD_FALLBACK_LIBRARY_PATH",
        "AWS_PROFILE",
        "SSH_AGENT_PID",
        "GOOGLE_APPLICATION_CREDENTIALS",
        "PYTHONPATH",
        "GIT_CONFIG_PARAMETERS",
        "FOO_SECRET_KEY",
        "BAD=KEY",
        "",
        "BAD\nKEY",
    ];
    for key in blocked {
        assert!(is_blocked_env_key(key), "expected {key:?} to be blocked");
    }

    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    env.insert("LDFLAGS".to_owned(), "-L/opt/lib".to_owned());
    env.insert("HTTP_PROXY".to_owned(), "http://127.0.0.1:9000".to_owned());
    env.insert("NUL_VAL".to_owned(), "ok\0evil".to_owned());
    env.insert("LD_DEBUG".to_owned(), "all".to_owned());
    env.insert("AWS_PROFILE".to_owned(), "prod".to_owned());

    let clean = scrub_child_env(&env);
    assert_eq!(clean.len(), 3);
    assert!(clean.contains_key("PATH"));
    assert!(clean.contains_key("LDFLAGS"));
    assert!(clean.contains_key("HTTP_PROXY"));
}

#[test]
fn batch_validation_rejects_control_and_aliases() {
    assert!(validate_windows_batch_args("", &[]).is_err());
    assert!(validate_windows_batch_args("cmd\0.exe", &[]).is_err());
    assert!(validate_windows_batch_args("cmd\n.exe", &[]).is_err());
    assert!(validate_windows_batch_args(" cmd.exe ", &["a&b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.btm", &["a|b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("command.com", &["safe".to_owned()]).is_ok());
    assert!(validate_windows_batch_args("command.com", &["\x1b[2J".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["a\tb".to_owned()]).is_err());
}

#[cfg(unix)]
#[test]
fn spawn_and_mmap_input_guards() {
    use srx_sandbox_sys::{JailPlan, MappedWeightFile, spawn_confined_process};
    use std::path::Path;

    let base = |command: Vec<String>, worktree_root: String| JailPlan {
        worktree_root,
        read_only_mounts: Vec::new(),
        writable_dirs: Vec::new(),
        command,
        clean_env: BTreeMap::new(),
        deny_network: false,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: false,
        stdio_piped: false,
        use_seatbelt_if_available: false,
        inherit_handles: Vec::new(),
    };

    assert!(spawn_confined_process(&base(vec!["".to_owned()], "/tmp".to_owned())).is_err());
    assert!(
        spawn_confined_process(&base(
            vec!["/usr/bin/true".to_owned(), "bad\0arg".to_owned()],
            "/tmp".to_owned()
        ))
        .is_err()
    );
    assert!(
        spawn_confined_process(&base(
            vec!["/usr/bin/true".to_owned()],
            "/nonexistent-srx-wt-12345".to_owned()
        ))
        .is_err()
    );

    assert!(MappedWeightFile::open_readonly(Path::new("")).is_err());
    assert!(MappedWeightFile::open_readonly(Path::new("/tmp/")).is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_proc_probes_reject_zero() {
    assert_eq!(srx_sandbox_sys::proc_pidpath(0), None);
    assert_eq!(srx_sandbox_sys::listener_pid_for_port(0), None);
}

#[test]
fn sbpl_writable_dirs_and_network_isolation() {
    let tcp_only = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/tmp/wt".to_owned(),
        read_only_mounts: vec!["/tmp/ro".to_owned()],
        writable_dirs: vec!["/tmp/staging".to_owned()],
        deny_network: false,
        allow_loopback_port: Some(8088),
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
    });
    assert!(tcp_only.contains("(allow file-read* (subpath \"/tmp/wt\"))"));
    assert!(!tcp_only.contains("(allow file-write* (subpath \"/tmp/wt\"))"));
    assert!(tcp_only.contains("(allow file-read* file-write* (subpath \"/tmp/staging\"))"));
    assert!(tcp_only.contains("(deny network*)"));
    assert!(tcp_only.contains("(allow network-outbound (remote tcp))"));
    let uds_deny = tcp_only
        .find("(deny network-outbound (remote unix-socket))")
        .unwrap_or_else(|| panic!("missing remote unix-socket deny"));
    let lo_deny = tcp_only
        .find("(deny network-outbound (remote ip \"localhost:*\"))")
        .unwrap_or_else(|| panic!("missing localhost:* deny"));
    let proxy_allow = tcp_only
        .find("(allow network-outbound (remote tcp \"localhost:8088\"))")
        .unwrap_or_else(|| panic!("missing explicit proxy port allow"));
    let tcp_out = tcp_only
        .find("(allow network-outbound (remote tcp))")
        .unwrap_or_else(|| panic!("missing tcp outbound allow"));
    assert!(tcp_out < uds_deny);
    assert!(tcp_out < lo_deny);
    assert!(lo_deny < proxy_allow);
    assert!(!tcp_only.contains("(allow network-bind"));
    assert!(!tcp_only.contains("(allow network-inbound"));

    let quic = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/tmp/wt".to_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: vec!["/tmp/staging".to_owned()],
        deny_network: false,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: true,
        allow_network_inbound: true,
        allow_udp: true,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
    });
    assert!(quic.contains("(allow network-outbound (remote ip))"));
    assert!(quic.contains("(allow network-bind (local ip))"));
    assert!(quic.contains("(allow network-inbound (local ip))"));
}

#[cfg(target_os = "macos")]
#[test]
fn seatbelt_enforces_writable_dirs_live() {
    use srx_sandbox_sys::{JailPlan, spawn_confined_process};
    if !std::path::Path::new("/usr/bin/sandbox-exec").is_file() {
        return;
    }
    let root = std::env::temp_dir().join(format!("srx-sbpl-live-{}", std::process::id()));
    let wt = root.join("wt");
    let staging = root.join("staging");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&wt).unwrap_or_else(|e| panic!("mkdir wt: {e}"));
    std::fs::create_dir_all(&staging).unwrap_or_else(|e| panic!("mkdir staging: {e}"));

    let wt_file = wt.join("denied.txt");
    let st_file = staging.join("ok.txt");
    let mut ok_child = spawn_confined_process(&JailPlan {
        worktree_root: wt.to_string_lossy().into_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: vec![staging.to_string_lossy().into_owned()],
        command: vec![
            "/usr/bin/touch".to_owned(),
            st_file.to_string_lossy().into_owned(),
        ],
        clean_env: BTreeMap::new(),
        deny_network: false,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: true,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: false,
        stdio_piped: false,
        use_seatbelt_if_available: true,
        inherit_handles: Vec::new(),
    })
    .unwrap_or_else(|e| panic!("spawn ok_child: {e}"));
    assert_eq!(ok_child.wait().unwrap_or(-1), 0);
    assert!(st_file.is_file());

    let mut denied_child = spawn_confined_process(&JailPlan {
        worktree_root: wt.to_string_lossy().into_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: vec![staging.to_string_lossy().into_owned()],
        command: vec![
            "/usr/bin/touch".to_owned(),
            wt_file.to_string_lossy().into_owned(),
        ],
        clean_env: BTreeMap::new(),
        deny_network: false,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: false,
        stdio_piped: false,
        use_seatbelt_if_available: true,
        inherit_handles: Vec::new(),
    })
    .unwrap_or_else(|e| panic!("spawn denied_child: {e}"));
    assert_ne!(denied_child.wait().unwrap_or(0), 0);
    assert!(!wt_file.exists());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn deep_sandbox_sys_env_sbpl_batch_spawn_and_mmap_hardening() {
    // 1. Expanded env scrubbing blocks hijack/credential/whitespace/BiDi/overlong keys.
    let overlong = "A".repeat(257);
    let extra_blocked = [
        "ZDOTDIR",
        "IFS",
        "GLIBC_TUNABLES",
        "BASH_FUNC_evil%%",
        "GIT_CONFIG_KEY_0",
        "FOO_CREDENTIALS",
        "BAD KEY",
        "A\u{202E}B",
        overlong.as_str(),
    ];
    for key in extra_blocked {
        assert!(is_blocked_env_key(key), "expected {key:?} to be blocked");
    }
    let mut env = BTreeMap::new();
    env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    env.insert("LDFLAGS".to_owned(), "-L/opt/lib".to_owned());
    env.insert("HTTP_PROXY".to_owned(), "http://127.0.0.1:8080".to_owned());
    env.insert("ZDOTDIR".to_owned(), "/tmp/evil".to_owned());
    let clean = scrub_child_env(&env);
    assert_eq!(clean.len(), 3);
    assert!(clean.contains_key("PATH"));
    assert!(clean.contains_key("LDFLAGS"));
    assert!(clean.contains_key("HTTP_PROXY"));

    // 2. SBPL rejects BiDi/invisible chars and '.' segments, and trims trailing slashes.
    let sbpl = generate_sbpl_profile(&SbplConfig {
        worktree_root: "/tmp/./wt".to_owned(),
        read_only_mounts: vec!["/tmp/ro/".to_owned(), "/tmp/bad\u{202E}ro".to_owned()],
        writable_dirs: Vec::new(),
        deny_network: true,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
        allow_unix_socket_dir: Some("/tmp/bad\u{200B}sock".to_owned()),
        allow_metal: false,
        metal_cache_dir: Some("/tmp/./metal".to_owned()),
    });
    assert!(!sbpl.contains("/tmp/./wt"));
    assert!(!sbpl.contains("bad\u{202E}ro"));
    assert!(!sbpl.contains("bad\u{200B}sock"));
    assert!(!sbpl.contains("/tmp/./metal"));
    assert!(sbpl.contains("(deny file-write* (subpath \"/tmp/ro\"))"));

    #[cfg(unix)]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir().join(format!("srx-sbpl-sym-{nanos}"));
        let _ = std::fs::remove_dir_all(&base);
        let real_target = base.join("real-secret-target");
        let sym_metal = base.join("sym-metal");
        let sym_sock = base.join("sym-sock");
        let wt = base.join("wt");
        std::fs::create_dir_all(&real_target).unwrap_or_else(|e| panic!("mkdir real_target: {e}"));
        std::fs::create_dir_all(&wt).unwrap_or_else(|e| panic!("mkdir wt: {e}"));
        std::os::unix::fs::symlink(&real_target, &sym_metal)
            .unwrap_or_else(|e| panic!("symlink metal: {e}"));
        std::os::unix::fs::symlink(&real_target, &sym_sock)
            .unwrap_or_else(|e| panic!("symlink sock: {e}"));

        let sym_profile = generate_sbpl_profile(&SbplConfig {
            worktree_root: wt.to_string_lossy().into_owned(),
            read_only_mounts: Vec::new(),
            writable_dirs: Vec::new(),
            deny_network: true,
            allow_loopback_port: None,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: Some(sym_sock.to_string_lossy().into_owned()),
            allow_metal: false,
            metal_cache_dir: Some(sym_metal.to_string_lossy().into_owned()),
        });
        assert!(!sym_profile.contains("real-secret-target"));
        assert!(!sym_profile.contains("sym-metal"));
        assert!(!sym_profile.contains("sym-sock"));
        let _ = std::fs::remove_dir_all(&base);
    }

    // 3. Batch validation rejects NTFS ADS, quoted names, BiDi/invisible, C1 control, and backticks.
    assert!(validate_windows_batch_args("run.bat:$DATA", &["a&b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("\"cmd.exe\"", &["a|b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("cmd\u{202E}.exe", &[]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["a\u{200B}b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["a\u{0085}b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["`id`".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.exe", &["%PATH%".to_owned()]).is_ok());

    // 4. Spawn guards reject BiDi, loopback port 0, arg flood, and unsafe Seatbelt worktree_root.
    #[cfg(unix)]
    {
        use srx_sandbox_sys::{JailPlan, spawn_confined_process};

        let make_plan = |command: Vec<String>,
                         worktree_root: String,
                         deny_net: bool,
                         port: Option<u16>,
                         use_sb: bool| JailPlan {
            worktree_root,
            read_only_mounts: Vec::new(),
            writable_dirs: Vec::new(),
            command,
            clean_env: BTreeMap::new(),
            deny_network: deny_net,
            allow_loopback_port: port,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: None,
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: false,
            stdio_piped: false,
            use_seatbelt_if_available: use_sb,
            inherit_handles: Vec::new(),
        };

        assert!(
            spawn_confined_process(&make_plan(
                vec!["/usr/bin/true\u{202E}".to_owned()],
                "/tmp".to_owned(),
                false,
                None,
                false
            ))
            .is_err()
        );
        assert!(
            spawn_confined_process(&make_plan(
                vec!["/usr/bin/true".to_owned()],
                "/tmp\u{200B}".to_owned(),
                false,
                None,
                false
            ))
            .is_err()
        );
        assert!(
            spawn_confined_process(&make_plan(
                vec!["/usr/bin/true".to_owned()],
                "/tmp".to_owned(),
                true,
                Some(0),
                false
            ))
            .is_err()
        );
        let too_many_args = vec!["/usr/bin/true".to_owned(); 4_097];
        assert!(
            spawn_confined_process(&make_plan(
                too_many_args,
                "/tmp".to_owned(),
                false,
                None,
                false
            ))
            .is_err()
        );
        #[cfg(target_os = "macos")]
        {
            assert!(
                spawn_confined_process(&make_plan(
                    vec!["/usr/bin/true".to_owned()],
                    ".".to_owned(),
                    true,
                    None,
                    true
                ))
                .is_err()
            );
            assert!(
                spawn_confined_process(&make_plan(
                    vec!["/usr/bin/true".to_owned()],
                    "/".to_owned(),
                    true,
                    None,
                    true
                ))
                .is_err()
            );
        }
    }
}

#[test]
fn windows_wfp_airgap_and_pinned_loopback_policies_fail_closed() {
    use srx_sandbox_sys::{
        WfpAction, WfpAddrScope, WfpLayer, WfpProtocol, WindowsEgressConfig,
        build_windows_egress_policy, render_wfp_audit_summary, validate_windows_egress_policy,
    };

    let airgap_cfg = WindowsEgressConfig {
        appcontainer_name: "sharbh.blob.airgap".to_owned(),
        worktree_root: "C:\\work\\repo".to_owned(),
        read_only_mounts: vec!["C:\\Program Files\\srx".to_owned()],
        writable_dirs: vec!["C:\\srx\\staging".to_owned()],
        deny_network: true,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
    };
    let airgap =
        build_windows_egress_policy(&airgap_cfg).unwrap_or_else(|e| panic!("airgap policy: {e}"));
    assert!(airgap.capabilities.is_empty());
    assert!(!airgap.allow_loopback_exemption);
    assert!(airgap.rules.iter().all(|r| r.action == WfpAction::Block));
    assert!(
        airgap
            .read_only_paths
            .contains(&"C:\\work\\repo".to_owned())
    );
    assert_eq!(airgap.writable_paths, vec!["C:\\srx\\staging".to_owned()]);
    assert!(validate_windows_egress_policy(&airgap).is_ok());
    let summary = render_wfp_audit_summary(&airgap);
    assert!(summary.contains("appcontainer=sharbh.blob.airgap"));
    assert!(summary.contains("loopback_exemption=false"));

    let pinned_cfg = WindowsEgressConfig {
        allow_loopback_port: Some(43_123),
        ..airgap_cfg
    };
    let pinned = build_windows_egress_policy(&pinned_cfg)
        .unwrap_or_else(|e| panic!("pinned loopback policy: {e}"));
    assert!(pinned.capabilities.is_empty());
    assert!(pinned.allow_loopback_exemption);
    let permits: Vec<_> = pinned
        .rules
        .iter()
        .filter(|r| r.action == WfpAction::Permit)
        .collect();
    assert_eq!(permits.len(), 2);
    for rule in permits {
        assert!(matches!(
            rule.layer,
            WfpLayer::AleAuthConnectV4 | WfpLayer::AleAuthConnectV6
        ));
        assert_eq!(rule.protocol, WfpProtocol::Tcp);
        assert_eq!(rule.scope, WfpAddrScope::LoopbackPort(43_123));
        assert_eq!(rule.weight, 200);
    }
}

#[test]
fn windows_wfp_blob_worker_and_tcp_proxy_profiles_and_validation_rejections() {
    use srx_sandbox_sys::{
        AppContainerCapability, JailPlan, WfpAction, WfpAddrScope, WfpLayer, WfpProtocol,
        WindowsEgressConfig, build_windows_egress_policy, build_windows_egress_policy_from_plan,
        validate_windows_egress_policy,
    };
    use std::collections::BTreeMap;

    let blob_plan = JailPlan {
        worktree_root: "C:\\work\\repo".to_owned(),
        read_only_mounts: vec!["C:\\srx\\bin".to_owned()],
        writable_dirs: vec!["C:\\srx\\blobs\\staging".to_owned()],
        command: vec!["srx-blob.exe".to_owned()],
        clean_env: BTreeMap::new(),
        deny_network: false,
        allow_loopback_port: None,
        allow_loopback_bind: false,
        allow_network_bind: true,
        allow_network_inbound: true,
        allow_udp: true,
        allow_unix_socket_dir: None,
        allow_metal: false,
        metal_cache_dir: None,
        restrict_socket_umask: false,
        stdio_piped: true,
        use_seatbelt_if_available: false,
        inherit_handles: Vec::new(),
    };
    let blob_policy = build_windows_egress_policy_from_plan(&blob_plan, "sharbh.blob.iroh")
        .unwrap_or_else(|e| panic!("blob policy: {e}"));
    assert!(
        blob_policy
            .capabilities
            .contains(&AppContainerCapability::InternetClient)
    );
    assert!(
        blob_policy
            .capabilities
            .contains(&AppContainerCapability::PrivateNetworkClientServer)
    );
    assert!(
        blob_policy
            .capabilities
            .contains(&AppContainerCapability::InternetClientServer)
    );
    assert!(
        blob_policy
            .read_only_paths
            .contains(&"C:\\work\\repo".to_owned())
    );
    assert!(blob_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthConnectV4
            && r.action == WfpAction::Block
            && r.scope == WfpAddrScope::LoopbackOnly
            && r.weight == 250
    }));
    assert!(blob_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthConnectV6
            && r.action == WfpAction::Permit
            && r.protocol == WfpProtocol::Udp
            && r.scope == WfpAddrScope::NonLoopback
    }));
    assert!(blob_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthBindRedirectV4
            && r.action == WfpAction::Permit
            && r.protocol == WfpProtocol::Udp
    }));
    assert!(blob_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthRecvAcceptV4
            && r.action == WfpAction::Permit
            && r.protocol == WfpProtocol::Tcp
    }));

    let proxy_cfg = WindowsEgressConfig {
        appcontainer_name: "sharbh.proxy.tcp".to_owned(),
        worktree_root: "C:\\work\\repo".to_owned(),
        read_only_mounts: Vec::new(),
        writable_dirs: vec!["C:\\srx\\staging".to_owned()],
        deny_network: false,
        allow_loopback_port: Some(8080),
        allow_loopback_bind: false,
        allow_network_bind: false,
        allow_network_inbound: false,
        allow_udp: false,
    };
    let proxy_policy =
        build_windows_egress_policy(&proxy_cfg).unwrap_or_else(|e| panic!("proxy policy: {e}"));
    assert!(proxy_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthConnectV4
            && r.action == WfpAction::Block
            && r.protocol == WfpProtocol::Udp
            && r.weight == 250
    }));
    assert!(proxy_policy.rules.iter().any(|r| {
        r.layer == WfpLayer::AleAuthConnectV4
            && r.action == WfpAction::Permit
            && r.protocol == WfpProtocol::Tcp
            && r.scope == WfpAddrScope::LoopbackPort(8080)
            && r.weight == 300
    }));

    // Validation rejections.
    let zero_port = WindowsEgressConfig {
        allow_loopback_port: Some(0),
        ..proxy_cfg.clone()
    };
    assert!(build_windows_egress_policy(&zero_port).is_err());

    let long_name = "a".repeat(65);
    for bad_name in ["", "../evil", "-bad", long_name.as_str()] {
        let bad = WindowsEgressConfig {
            appcontainer_name: bad_name.to_owned(),
            ..proxy_cfg.clone()
        };
        assert!(
            build_windows_egress_policy(&bad).is_err(),
            "expected bad AppContainer name rejected: {bad_name:?}"
        );
    }

    for bad_path in [
        "C:\\work\\..\\evil",
        "C:\\work\\*",
        "C:\\work\\\u{202E}a",
        "\\\\server\\share",
        "\\\\?\\C:\\work",
        "C:\\work\\file.txt:ads",
        "C:\\work\\NUL",
    ] {
        let bad = WindowsEgressConfig {
            worktree_root: bad_path.to_owned(),
            ..proxy_cfg.clone()
        };
        assert!(
            build_windows_egress_policy(&bad).is_err(),
            "expected bad path rejected: {bad_path:?}"
        );
    }

    // Tampered policy missing fallback block fails closed.
    let mut missing_fallback = proxy_policy.clone();
    missing_fallback.rules.retain(|r| {
        !(r.layer == WfpLayer::AleAuthConnectV6
            && r.action == WfpAction::Block
            && r.protocol == WfpProtocol::Any
            && r.scope == WfpAddrScope::Any)
    });
    assert!(validate_windows_egress_policy(&missing_fallback).is_err());

    // Tampered policy permitting NonLoopback without InternetClient fails closed.
    let mut missing_cap = proxy_policy.clone();
    missing_cap.capabilities.clear();
    assert!(validate_windows_egress_policy(&missing_cap).is_err());

    // Tampered Permit + Any fails closed.
    let mut permit_any = proxy_policy.clone();
    permit_any.rules.push(srx_sandbox_sys::WfpFilterRule {
        layer: WfpLayer::AleAuthConnectV4,
        action: WfpAction::Permit,
        protocol: WfpProtocol::Tcp,
        scope: WfpAddrScope::Any,
        weight: 400,
        reason: "bypass".to_owned(),
    });
    assert!(validate_windows_egress_policy(&permit_any).is_err());

    // Tampered writable_paths traversal fails closed.
    let mut bad_writable = proxy_policy.clone();
    bad_writable
        .writable_paths
        .push("C:\\work\\..\\escape".to_owned());
    assert!(validate_windows_egress_policy(&bad_writable).is_err());

    // Tampered rule.reason newline log injection fails closed.
    let mut bad_reason = proxy_policy.clone();
    bad_reason.rules[0].reason = "bad\nline".to_owned();
    assert!(validate_windows_egress_policy(&bad_reason).is_err());

    // Tampered AleAuthRecvAcceptV4 non-loopback Permit without InternetClientServer fails closed.
    let mut missing_inbound_cap = proxy_policy;
    missing_inbound_cap
        .rules
        .push(srx_sandbox_sys::WfpFilterRule {
            layer: WfpLayer::AleAuthRecvAcceptV4,
            action: WfpAction::Permit,
            protocol: WfpProtocol::Tcp,
            scope: WfpAddrScope::NonLoopback,
            weight: 250,
            reason: "inbound".to_owned(),
        });
    assert!(validate_windows_egress_policy(&missing_inbound_cap).is_err());
}
