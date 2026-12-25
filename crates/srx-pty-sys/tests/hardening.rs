use srx_pty_sys::validate_windows_batch_args;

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
fn unix_pty_guards_dimensions_signals_spawn_and_locks() -> Result<(), Box<dyn std::error::Error>> {
    use srx_pty_sys::{
        SpawnPtyRequest, claim_socket_lock, instant_cancel_200ms, open_pipe_log_nofollow, open_pty,
        resize_pty, spawn_pty, terminate_group,
    };
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    // Zero dimensions rejected.
    assert!(open_pty(0, 24, 8, 16).is_err());
    assert!(open_pty(80, 0, 8, 16).is_err());
    let pair = open_pty(80, 24, 8, 16)?;
    assert!(resize_pty(&pair.master, 80, 0, 8, 16).is_err());
    assert!(resize_pty(&pair.master, 0, 24, 8, 16).is_err());

    // Dangerous pgid values rejected without signaling.
    assert!(terminate_group(0, 10).is_err());
    assert!(terminate_group(1, 10).is_err());
    assert!(terminate_group(-5, 10).is_err());
    assert!(terminate_group(i32::MIN, 10).is_err());
    assert!(instant_cancel_200ms(0).is_err());
    assert!(instant_cancel_200ms(1).is_err());
    assert!(instant_cancel_200ms(-1).is_err());

    // Invalid spawn requests rejected.
    let base_req = SpawnPtyRequest {
        program: "/usr/bin/true".to_owned(),
        args: Vec::new(),
        cwd: "/tmp".to_owned(),
        env: BTreeMap::new(),
        cols: 80,
        rows: 24,
        cell_width_px: 8,
        cell_height_px: 16,
    };
    let mut empty_prog = base_req.clone();
    empty_prog.program = String::new();
    assert!(spawn_pty(&empty_prog).is_err());

    let mut nul_prog = base_req.clone();
    nul_prog.program = "true\0bad".to_owned();
    assert!(spawn_pty(&nul_prog).is_err());

    let mut nul_arg = base_req.clone();
    nul_arg.args = vec!["a\0b".to_owned()];
    assert!(spawn_pty(&nul_arg).is_err());

    let mut bad_cwd = base_req.clone();
    bad_cwd.cwd = "/nonexistent-srx-pty-cwd-12345".to_owned();
    assert!(spawn_pty(&bad_cwd).is_err());

    let mut bad_env_eq = base_req.clone();
    bad_env_eq
        .env
        .insert("BAD=KEY".to_owned(), "val".to_owned());
    assert!(spawn_pty(&bad_env_eq).is_err());

    let mut bad_env_nul = base_req;
    bad_env_nul
        .env
        .insert("GOOD".to_owned(), "val\0bad".to_owned());
    assert!(spawn_pty(&bad_env_nul).is_err());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-pty-hardening-{nanos}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;

    // claim_socket_lock rejects empty/trailing-slash paths and FIFO without blocking.
    assert!(claim_socket_lock(Path::new("")).is_err());
    assert!(claim_socket_lock(Path::new("/tmp/")).is_err());

    let fifo_sock = dir.join("fifo.sock");
    let fifo_lock = dir.join("fifo.sock.claim.lock");
    let status = std::process::Command::new("mkfifo")
        .arg(&fifo_lock)
        .status()?;
    if status.success() {
        assert!(claim_socket_lock(&fifo_sock).is_err());
    }

    // claim_socket_lock enforces 0600 on an existing 0644 lock file.
    let perm_sock = dir.join("perm.sock");
    let perm_lock = dir.join("perm.sock.claim.lock");
    std::fs::write(&perm_lock, b"")?;
    std::fs::set_permissions(&perm_lock, std::fs::Permissions::from_mode(0o644))?;
    let _guard = claim_socket_lock(&perm_sock)?;
    let lock_mode = std::fs::metadata(&perm_lock)?.permissions().mode() & 0o777;
    assert_eq!(lock_mode, 0o600);
    drop(_guard);

    // open_pipe_log_nofollow rejects empty path and enforces 0600 on existing 0644 file.
    assert!(open_pipe_log_nofollow(Path::new("")).is_err());
    let log_path = dir.join("pipe.log");
    std::fs::write(&log_path, b"log")?;
    std::fs::set_permissions(&log_path, std::fs::Permissions::from_mode(0o644))?;
    let _f = open_pipe_log_nofollow(&log_path)?;
    let log_mode = std::fs::metadata(&log_path)?.permissions().mode() & 0o777;
    assert_eq!(log_mode, 0o600);

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn deep_pty_sys_batch_spawn_lock_pipe_log_and_socket_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. Batch validation rejects NTFS ADS, quoted names, BiDi/invisible, C1 control, and backticks.
    assert!(validate_windows_batch_args("run.bat:$DATA", &["a&b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("\"cmd.exe\"", &["a|b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("cmd\u{202E}.exe", &[]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["a\u{200B}b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["a\u{0085}b".to_owned()]).is_err());
    assert!(validate_windows_batch_args("run.cmd", &["`id`".to_owned()]).is_err());
    assert!(validate_windows_batch_args("tool.exe", &["%PATH%".to_owned()]).is_ok());

    #[cfg(unix)]
    {
        use srx_pty_sys::{
            PtySysError, SpawnPtyRequest, claim_socket_lock, format_socket_path,
            open_pipe_log_nofollow, spawn_pty,
        };
        use std::collections::BTreeMap;
        use std::os::unix::fs::PermissionsExt;
        use std::time::{SystemTime, UNIX_EPOCH};

        // 2. format_socket_path normalizes uppercase hex to lowercase.
        let sock = format_socket_path("0123456789ABCDEF")?;
        assert!(sock.to_string_lossy().ends_with("/0123456789abcdef.sock"));

        // 3. spawn_pty rejects BiDi in program/cwd, whitespace/BiDi in env key, and arg flood.
        let base_req = SpawnPtyRequest {
            program: "/usr/bin/true".to_owned(),
            args: Vec::new(),
            cwd: "/tmp".to_owned(),
            env: BTreeMap::new(),
            cols: 80,
            rows: 24,
            cell_width_px: 8,
            cell_height_px: 16,
        };
        let mut bidi_prog = base_req.clone();
        bidi_prog.program = "/usr/bin/true\u{202E}".to_owned();
        assert!(spawn_pty(&bidi_prog).is_err());

        let mut bidi_cwd = base_req.clone();
        bidi_cwd.cwd = "/tmp\u{200B}".to_owned();
        assert!(spawn_pty(&bidi_cwd).is_err());

        let mut ws_env = base_req.clone();
        ws_env.env.insert("BAD KEY".to_owned(), "v".to_owned());
        assert!(spawn_pty(&ws_env).is_err());

        let mut bidi_env = base_req.clone();
        bidi_env.env.insert("A\u{202E}B".to_owned(), "v".to_owned());
        assert!(spawn_pty(&bidi_env).is_err());

        let mut flood_args = base_req;
        flood_args.args = vec!["x".to_owned(); 4_097];
        assert!(spawn_pty(&flood_args).is_err());

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("srx-pty-deep-{nanos}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;

        // 4. open_pipe_log_nofollow rejects traversal, BiDi, symlink parent, 0777 parent, and hardlink.
        assert!(open_pipe_log_nofollow(&dir.join("../escape.log")).is_err());
        assert!(open_pipe_log_nofollow(&dir.join("bad\u{202E}.log")).is_err());

        let real_sub = dir.join("real");
        let sym_sub = dir.join("sym");
        std::fs::create_dir_all(&real_sub)?;
        std::os::unix::fs::symlink(&real_sub, &sym_sub)?;
        assert!(matches!(
            open_pipe_log_nofollow(&sym_sub.join("a.log")),
            Err(PtySysError::SymlinkRejected(_))
        ));

        let ww_dir = dir.join("ww");
        std::fs::create_dir_all(&ww_dir)?;
        std::fs::set_permissions(&ww_dir, std::fs::Permissions::from_mode(0o777))?;
        assert!(open_pipe_log_nofollow(&ww_dir.join("a.log")).is_err());

        let orig = dir.join("orig.log");
        let hard = dir.join("hard.log");
        std::fs::write(&orig, b"x")?;
        std::fs::hard_link(&orig, &hard)?;
        assert!(matches!(
            open_pipe_log_nofollow(&hard),
            Err(PtySysError::SymlinkRejected(_))
        ));

        // 5. claim_socket_lock rejects traversal, BiDi, 0777 parent, hardlink lock, and releases on drop.
        assert!(claim_socket_lock(&dir.join("../escape.sock")).is_err());
        assert!(claim_socket_lock(&dir.join("bad\u{200B}.sock")).is_err());
        assert!(claim_socket_lock(&ww_dir.join("a.sock")).is_err());

        let hl_sock = dir.join("hl.sock");
        let hl_lock = dir.join("hl.sock.claim.lock");
        let hl_other = dir.join("hl.other");
        std::fs::write(&hl_lock, b"")?;
        std::fs::hard_link(&hl_lock, &hl_other)?;
        assert!(matches!(
            claim_socket_lock(&hl_sock),
            Err(PtySysError::SymlinkRejected(_))
        ));

        let ok_sock = dir.join("ok.sock");
        let g1 = claim_socket_lock(&ok_sock)?;
        assert!(matches!(
            claim_socket_lock(&ok_sock),
            Err(PtySysError::SocketClaimHeld(_))
        ));
        drop(g1);
        let g2 = claim_socket_lock(&ok_sock)?;
        drop(g2);

        let _ = std::fs::remove_dir_all(&dir);
    }
    Ok(())
}
