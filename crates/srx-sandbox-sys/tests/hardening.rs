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
