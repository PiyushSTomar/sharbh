//! Confined child process launch, Linux jail hook, and tree termination.

use crate::SandboxSysError;
use crate::env::scrub_child_env;
use std::collections::BTreeMap;
use std::time::Duration;

const MAX_COMMAND_ARGS: usize = 4_096;

/// Plan describing one OS-confined process execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JailPlan {
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub writable_dirs: Vec<String>,
    pub command: Vec<String>,
    pub clean_env: BTreeMap<String, String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
    pub allow_loopback_bind: bool,
    pub allow_network_bind: bool,
    pub allow_network_inbound: bool,
    pub allow_udp: bool,
    pub allow_unix_socket_dir: Option<String>,
    pub allow_metal: bool,
    pub metal_cache_dir: Option<String>,
    pub restrict_socket_umask: bool,
    pub stdio_piped: bool,
    pub use_seatbelt_if_available: bool,
    /// Raw OS socket or pipe descriptors/handles to inherit exclusively (Unix clears `FD_CLOEXEC`; Windows uses `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`).
    pub inherit_handles: Vec<u64>,
}

/// Handle to one launched confined child process tree.
#[derive(Debug)]
pub struct ChildProcessHandle {
    pub pid: u32,
    #[cfg(unix)]
    pub pgid: i32,
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
    #[cfg(windows)]
    raw_proc: Option<std::os::windows::io::OwnedHandle>,
    child: Option<std::process::Child>,
}

impl ChildProcessHandle {
    /// Returns the child exit code if the process exited already.
    pub fn try_wait(&mut self) -> Result<Option<i32>, SandboxSysError> {
        if let Some(child) = self.child.as_mut() {
            return child
                .try_wait()
                .map(|opt| opt.map(|s| s.code().unwrap_or(-1)))
                .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()));
        }
        #[cfg(windows)]
        if let Some(proc_handle) = self.raw_proc.as_ref() {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
            use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
            #[allow(unsafe_code)]
            // SAFETY: `proc_handle` is a valid owned Win32 process handle.
            let waited = unsafe { WaitForSingleObject(proc_handle.as_raw_handle(), 0) };
            if waited == WAIT_OBJECT_0 {
                let mut code: u32 = 0;
                #[allow(unsafe_code)]
                // SAFETY: `proc_handle` is valid and `code` is writable stack storage.
                let ok = unsafe { GetExitCodeProcess(proc_handle.as_raw_handle(), &mut code) };
                if ok == 0 {
                    return Err(SandboxSysError::SpawnFailed(format!(
                        "GetExitCodeProcess failed: {}",
                        std::io::Error::last_os_error()
                    )));
                }
                return Ok(Some(code as i32));
            }
            return Ok(None);
        }
        Ok(Some(0))
    }

    /// Waits until the child exits and returns the exit code.
    pub fn wait(&mut self) -> Result<i32, SandboxSysError> {
        if let Some(child) = self.child.as_mut() {
            return child
                .wait()
                .map(|s| s.code().unwrap_or(-1))
                .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()));
        }
        #[cfg(windows)]
        if let Some(proc_handle) = self.raw_proc.as_ref() {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::System::Threading::{
                GetExitCodeProcess, INFINITE, WaitForSingleObject,
            };
            #[allow(unsafe_code)]
            // SAFETY: `proc_handle` is a valid owned Win32 process handle.
            unsafe {
                WaitForSingleObject(proc_handle.as_raw_handle(), INFINITE);
            }
            let mut code: u32 = 0;
            #[allow(unsafe_code)]
            // SAFETY: `proc_handle` is valid and `code` is writable stack storage.
            let ok = unsafe { GetExitCodeProcess(proc_handle.as_raw_handle(), &mut code) };
            if ok == 0 {
                return Err(SandboxSysError::SpawnFailed(format!(
                    "GetExitCodeProcess failed: {}",
                    std::io::Error::last_os_error()
                )));
            }
            return Ok(code as i32);
        }
        Ok(0)
    }

    /// Takes the piped `stdin` handle if `stdio_piped` was enabled.
    pub fn take_stdin(&mut self) -> Option<std::process::ChildStdin> {
        self.child.as_mut().and_then(|c| c.stdin.take())
    }

    /// Takes the piped `stdout` handle if `stdio_piped` was enabled.
    pub fn take_stdout(&mut self) -> Option<std::process::ChildStdout> {
        self.child.as_mut().and_then(|c| c.stdout.take())
    }

    /// Takes the piped `stderr` handle if `stdio_piped` was enabled.
    pub fn take_stderr(&mut self) -> Option<std::process::ChildStderr> {
        self.child.as_mut().and_then(|c| c.stderr.take())
    }
}

/// Validates `.cmd`, `.bat`, `.btm`, `cmd.exe`, and `command.com` arguments against CVE-2024-24576 command injection.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), SandboxSysError> {
    if program.is_empty()
        || program
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return Err(SandboxSysError::UnsafeBatchArgument(program.to_owned()));
    }
    let trimmed = program
        .trim()
        .trim_matches('"')
        .trim_end_matches([' ', '.'])
        .to_ascii_lowercase();
    let after_drive = if trimmed.len() >= 2
        && trimmed.as_bytes()[0].is_ascii_alphabetic()
        && trimmed.as_bytes()[1] == b':'
    {
        2
    } else {
        0
    };
    let no_ads = match trimmed[after_drive..].find(':') {
        Some(idx) => trimmed[..after_drive + idx].trim_end_matches([' ', '.']),
        None => trimmed.as_str(),
    };
    let basename = no_ads.rsplit(['\\', '/']).next().unwrap_or(no_ads);
    let is_batch = no_ads.ends_with(".cmd")
        || no_ads.ends_with(".bat")
        || no_ads.ends_with(".btm")
        || basename == "cmd"
        || basename == "cmd.exe"
        || basename == "command.com";
    if !is_batch {
        return Ok(());
    }
    for arg in args {
        if arg
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
            || arg.contains(['"', '%', '&', '|', '<', '>', '^', '!', '(', ')', ';', '`'])
        {
            return Err(SandboxSysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}

/// Spawns a confined child process with cleared environment and isolated process group.
pub fn spawn_confined_process(plan: &JailPlan) -> Result<ChildProcessHandle, SandboxSysError> {
    if plan.command.len() > MAX_COMMAND_ARGS {
        return Err(SandboxSysError::SpawnFailed(
            "command exceeds MAX_COMMAND_ARGS".into(),
        ));
    }
    let Some((program, args)) = plan.command.split_first() else {
        return Err(SandboxSysError::EmptyCommand);
    };
    if program.is_empty()
        || program
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return Err(SandboxSysError::SpawnFailed("invalid program name".into()));
    }
    if args.iter().any(|a| a.contains('\0')) {
        return Err(SandboxSysError::SpawnFailed(
            "argument contains NUL byte".into(),
        ));
    }
    if plan.worktree_root.is_empty()
        || plan
            .worktree_root
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
        || !std::path::Path::new(&plan.worktree_root).is_dir()
    {
        return Err(SandboxSysError::SpawnFailed(
            "worktree_root is not an existing directory".into(),
        ));
    }
    if plan.deny_network && plan.allow_loopback_port == Some(0) {
        return Err(SandboxSysError::SpawnFailed(
            "allow_loopback_port must be > 0".into(),
        ));
    }
    validate_windows_batch_args(program, args)?;
    let scrubbed = scrub_child_env(&plan.clean_env);

    #[cfg(target_os = "macos")]
    let mut cmd = if plan.use_seatbelt_if_available
        && std::path::Path::new("/usr/bin/sandbox-exec").is_file()
    {
        if !crate::sbpl::is_safe_abs_subpath(&plan.worktree_root, false) {
            return Err(SandboxSysError::SpawnFailed(
                "Seatbelt worktree_root must be a safe non-root absolute path".into(),
            ));
        }
        let profile = crate::sbpl::generate_sbpl_profile(&crate::sbpl::SbplConfig {
            worktree_root: plan.worktree_root.clone(),
            read_only_mounts: plan.read_only_mounts.clone(),
            writable_dirs: plan.writable_dirs.clone(),
            deny_network: plan.deny_network,
            allow_loopback_port: plan.allow_loopback_port,
            allow_loopback_bind: plan.allow_loopback_bind,
            allow_network_bind: plan.allow_network_bind,
            allow_network_inbound: plan.allow_network_inbound,
            allow_udp: plan.allow_udp,
            allow_unix_socket_dir: plan.allow_unix_socket_dir.clone(),
            allow_metal: plan.allow_metal,
            metal_cache_dir: plan.metal_cache_dir.clone(),
        });
        let mut c = std::process::Command::new("/usr/bin/sandbox-exec");
        c.arg("-p").arg(profile).arg("--").arg(program).args(args);
        c
    } else {
        let mut c = std::process::Command::new(program);
        c.args(args);
        c
    };

    #[cfg(not(target_os = "macos"))]
    let mut cmd = {
        let mut c = std::process::Command::new(program);
        c.args(args);
        c
    };

    cmd.current_dir(&plan.worktree_root);
    cmd.env_clear();
    cmd.envs(&scrubbed);
    if plan.stdio_piped {
        cmd.stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
    }

    #[cfg(windows)]
    if !plan.inherit_handles.is_empty() {
        return spawn_windows_with_handle_list(
            program,
            args,
            &plan.worktree_root,
            &scrubbed,
            &plan.inherit_handles,
        );
    }

    #[cfg(unix)]
    let inherit_fds: Vec<libc::c_int> = {
        let mut fds = Vec::with_capacity(plan.inherit_handles.len());
        for &raw in &plan.inherit_handles {
            if raw < 3 || raw > i32::MAX as u64 {
                return Err(SandboxSysError::SpawnFailed(format!(
                    "invalid inherited worker fd: {raw}"
                )));
            }
            fds.push(raw as libc::c_int);
        }
        fds
    };

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let restrict_umask = plan.restrict_socket_umask;
        // SAFETY: `setpgid(0, 0)`, `umask(0o077)`, and `fcntl(F_GETFD/F_SETFD)` are
        // async-signal-safe and allocate zero memory.
        #[allow(unsafe_code)]
        unsafe {
            cmd.pre_exec(move || {
                if libc::setpgid(0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if restrict_umask {
                    libc::umask(0o077);
                }
                for &fd in &inherit_fds {
                    let flags = libc::fcntl(fd, libc::F_GETFD);
                    if flags < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    if libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| SandboxSysError::SpawnFailed(e.to_string()))?;
    let pid = child.id();
    #[cfg(unix)]
    let pgid =
        i32::try_from(pid).map_err(|_| SandboxSysError::SpawnFailed("invalid pid".into()))?;
    #[cfg(unix)]
    if pgid <= 1 {
        return Err(SandboxSysError::SpawnFailed(
            "invalid process group id".into(),
        ));
    }
    #[cfg(windows)]
    let job = {
        use std::os::windows::io::AsRawHandle;
        match assign_raw_proc_kill_on_close_job(child.as_raw_handle()) {
            Ok(h) => Some(h),
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(err);
            }
        }
    };
    #[cfg(not(windows))]
    let _ = &mut child;
    Ok(ChildProcessHandle {
        pid,
        #[cfg(unix)]
        pgid,
        #[cfg(windows)]
        job,
        #[cfg(windows)]
        raw_proc: None,
        child: Some(child),
    })
}

#[cfg(windows)]
fn spawn_windows_with_handle_list(
    program: &str,
    args: &[String],
    worktree_root: &str,
    clean_env: &BTreeMap<String, String>,
    inherit_handles: &[u64],
) -> Result<ChildProcessHandle, SandboxSysError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::{
        CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
        DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
        InitializeProcThreadAttributeList, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROCESS_INFORMATION,
        STARTUPINFOEXW, TerminateProcess, UpdateProcThreadAttribute,
    };

    let mut handles: Vec<HANDLE> = Vec::with_capacity(inherit_handles.len());
    for &raw in inherit_handles {
        if raw == 0 || raw == u64::MAX {
            return Err(SandboxSysError::SpawnFailed(format!(
                "invalid inherited Windows handle: {raw}"
            )));
        }
        let h = raw as usize as HANDLE;
        #[allow(unsafe_code)]
        // SAFETY: `h` is a caller-owned handle being marked inheritable for the child attribute list.
        let ok = unsafe { SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
        if ok == 0 {
            return Err(SandboxSysError::SpawnFailed(format!(
                "SetHandleInformation failed for handle {raw}: {}",
                std::io::Error::last_os_error()
            )));
        }
        handles.push(h);
    }

    let mut attr_size: usize = 0;
    #[allow(unsafe_code)]
    // SAFETY: First probe call with null buffer returns required byte size in `attr_size`.
    unsafe {
        InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut attr_size);
    }
    if attr_size == 0 {
        return Err(SandboxSysError::SpawnFailed(
            "InitializeProcThreadAttributeList returned size 0".into(),
        ));
    }
    let mut attr_buf = vec![0u64; attr_size.div_ceil(std::mem::size_of::<u64>())];
    let attr_list = attr_buf.as_mut_ptr().cast();
    #[allow(unsafe_code)]
    // SAFETY: `attr_buf` is 8-byte aligned and at least `attr_size` bytes.
    let init_ok = unsafe { InitializeProcThreadAttributeList(attr_list, 1, 0, &mut attr_size) };
    if init_ok == 0 {
        return Err(SandboxSysError::SpawnFailed(format!(
            "InitializeProcThreadAttributeList failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    let update_ok = {
        #[allow(unsafe_code)]
        // SAFETY: `attr_list` is initialized and `handles` outlives `CreateProcessW`.
        unsafe {
            UpdateProcThreadAttribute(
                attr_list,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                handles.as_mut_ptr().cast(),
                handles.len() * std::mem::size_of::<HANDLE>(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        }
    };
    if update_ok == 0 {
        #[allow(unsafe_code)]
        // SAFETY: `attr_list` was successfully initialized above.
        unsafe {
            DeleteProcThreadAttributeList(attr_list);
        }
        return Err(SandboxSysError::SpawnFailed(format!(
            "UpdateProcThreadAttribute failed: {}",
            std::io::Error::last_os_error()
        )));
    }

    let quote_arg = |s: &str| {
        if s.contains([' ', '\t', '"']) || s.is_empty() {
            format!("\"{}\"", s.replace('"', "\\\""))
        } else {
            s.to_owned()
        }
    };
    let mut cmdline = quote_arg(program);
    for arg in args {
        cmdline.push(' ');
        cmdline.push_str(&quote_arg(arg));
    }
    let mut cmdline_w: Vec<u16> = OsStr::new(&cmdline).encode_wide().chain([0]).collect();
    let cwd_w: Vec<u16> = OsStr::new(worktree_root).encode_wide().chain([0]).collect();
    let mut env_w: Vec<u16> = Vec::new();
    for (k, v) in clean_env {
        env_w.extend(OsStr::new(k).encode_wide());
        env_w.push(b'=' as u16);
        env_w.extend(OsStr::new(v).encode_wide());
        env_w.push(0);
    }
    env_w.push(0);

    let mut si: STARTUPINFOEXW = {
        #[allow(unsafe_code)]
        // SAFETY: Zero-initialization is valid for this Win32 POD struct.
        unsafe {
            std::mem::zeroed()
        }
    };
    si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    si.lpAttributeList = attr_list;
    let mut pi: PROCESS_INFORMATION = {
        #[allow(unsafe_code)]
        // SAFETY: Zero-initialization is valid for this Win32 POD struct.
        unsafe {
            std::mem::zeroed()
        }
    };

    #[allow(unsafe_code)]
    // SAFETY: All pointers reference live NUL-terminated UTF-16 buffers and initialized attribute list.
    let created = unsafe {
        CreateProcessW(
            std::ptr::null(),
            cmdline_w.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW,
            env_w.as_ptr().cast(),
            cwd_w.as_ptr(),
            &si.StartupInfo,
            &mut pi,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: `attr_list` was initialized above and is no longer needed after `CreateProcessW`.
    unsafe {
        DeleteProcThreadAttributeList(attr_list);
    }
    if created == 0 {
        return Err(SandboxSysError::SpawnFailed(format!(
            "CreateProcessW failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    #[allow(unsafe_code)]
    // SAFETY: Closes the unneeded primary thread handle returned by `CreateProcessW`.
    unsafe {
        CloseHandle(pi.hThread);
    }
    #[allow(unsafe_code)]
    // SAFETY: `pi.hProcess` is a live owned process handle returned by `CreateProcessW`.
    let raw_proc = unsafe { OwnedHandle::from_raw_handle(pi.hProcess) };
    let job = match assign_raw_proc_kill_on_close_job(raw_proc.as_raw_handle()) {
        Ok(h) => Some(h),
        Err(err) => {
            #[allow(unsafe_code)]
            // SAFETY: Terminates the just-created child on Job Object failure.
            unsafe {
                TerminateProcess(raw_proc.as_raw_handle(), 1);
            }
            return Err(err);
        }
    };
    Ok(ChildProcessHandle {
        pid: pi.dwProcessId,
        job,
        raw_proc: Some(raw_proc),
        child: None,
    })
}

#[cfg(windows)]
fn assign_raw_proc_kill_on_close_job(
    proc_handle: std::os::windows::io::RawHandle,
) -> Result<std::os::windows::io::OwnedHandle, SandboxSysError> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    #[allow(unsafe_code)]
    // SAFETY: Creating an anonymous Job Object with null security attributes and name is valid.
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return Err(SandboxSysError::SpawnFailed(format!(
            "CreateJobObjectW failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    #[allow(unsafe_code)]
    // SAFETY: `job` is a non-null owned Win32 Job Object handle returned by `CreateJobObjectW`.
    let handle = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = {
        #[allow(unsafe_code)]
        // SAFETY: All-zero initialization is valid for this Win32 POD struct.
        unsafe {
            std::mem::zeroed()
        }
    };
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let info_len = u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
        .map_err(|_| SandboxSysError::SpawnFailed("job info size overflow".into()))?;
    #[allow(unsafe_code)]
    // SAFETY: `info` is properly initialized and `handle` is a valid Job Object handle.
    let set_ok = unsafe {
        SetInformationJobObject(
            handle.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            info_len,
        )
    };
    if set_ok == 0 {
        return Err(SandboxSysError::SpawnFailed(format!(
            "SetInformationJobObject failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    #[allow(unsafe_code)]
    // SAFETY: `proc_handle` is a live process handle owned by the caller.
    let assign_ok = unsafe { AssignProcessToJobObject(handle.as_raw_handle(), proc_handle) };
    if assign_ok == 0 {
        return Err(SandboxSysError::SpawnFailed(format!(
            "AssignProcessToJobObject failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    Ok(handle)
}

/// Terminates a spawned process group using graceful `SIGTERM` then `SIGKILL`.
pub fn terminate_process_group(
    handle: &mut ChildProcessHandle,
    grace: Duration,
) -> Result<(), SandboxSysError> {
    #[cfg(unix)]
    {
        if handle.pgid <= 1 {
            return Err(SandboxSysError::SpawnFailed(
                "invalid process group id".into(),
            ));
        }
        if handle.try_wait()?.is_some() {
            return Ok(());
        }
        let _ = {
            #[allow(unsafe_code)]
            // SAFETY: Negative pgid targets the isolated child process group created in `pre_exec`.
            unsafe {
                libc::kill(-handle.pgid, libc::SIGTERM)
            }
        };
        let start = std::time::Instant::now();
        let total_deadline = start.checked_add(Duration::from_secs(5)).unwrap_or(start);
        let max_grace = Duration::from_secs(5).saturating_sub(Duration::from_millis(250));
        let deadline = start.checked_add(grace.min(max_grace)).unwrap_or(start);
        while std::time::Instant::now() < deadline {
            if handle.try_wait()?.is_some() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if handle.try_wait()?.is_some() {
            return Ok(());
        }
        let _ = {
            #[allow(unsafe_code)]
            // SAFETY: Negative pgid targets the isolated child process group created in `pre_exec`.
            unsafe {
                libc::kill(-handle.pgid, libc::SIGKILL)
            }
        };
        while std::time::Instant::now() < total_deadline {
            if handle.try_wait()?.is_some() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if handle.try_wait()?.is_some() {
            return Ok(());
        }
        Err(SandboxSysError::SpawnFailed("reap timeout".into()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        let _ = grace;
        if let Some(job) = &handle.job {
            #[allow(unsafe_code)]
            // SAFETY: `job` is a valid owned Job Object handle assigned to the child tree.
            let _ = unsafe {
                windows_sys::Win32::System::JobObjects::TerminateJobObject(job.as_raw_handle(), 1)
            };
        }
        if let Some(child) = handle.child.as_mut() {
            let _ = child.kill();
        } else if let Some(proc_handle) = handle.raw_proc.as_ref() {
            #[allow(unsafe_code)]
            // SAFETY: `proc_handle` is a valid owned Win32 process handle.
            unsafe {
                windows_sys::Win32::System::Threading::TerminateProcess(
                    proc_handle.as_raw_handle(),
                    1,
                );
            }
        }
        let _ = handle.wait();
        Ok(())
    }
}

/// Applies Linux Landlock and `seccompiler` BPF restrictions in the current process.
///
/// Intended exclusively for the single-threaded `srx-jail` helper right before `exec`.
#[cfg(all(target_os = "linux", feature = "jail"))]
pub fn apply_linux_jail_in_current_process(plan: &JailPlan) -> Result<(), SandboxSysError> {
    use landlock::{
        ABI, Access, AccessFs, AccessNet, CompatLevel, Compatible, NetPort, PathBeneath, PathFd,
        Ruleset, RulesetAttr, RulesetCreatedAttr,
    };
    use std::path::Path;

    if plan.restrict_socket_umask {
        // SAFETY: `umask(0o077)` is async-signal-safe and restricts created sockets/files to the owner.
        #[allow(unsafe_code)]
        unsafe {
            libc::umask(0o077);
        }
    }

    let abi = ABI::V5;
    let mut builder = Ruleset::default()
        .set_compatibility(CompatLevel::BestEffort)
        .handle_access(AccessFs::from_all(abi))
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock handle_access: {e}")))?;
    if plan.deny_network {
        if !crate::probe::probe_host_sandbox()
            .landlock_abi
            .is_some_and(|v| v >= 4)
        {
            return Err(SandboxSysError::JailFailed(
                "strict network denial requires Landlock ABI >= 4".into(),
            ));
        }
        builder = builder
            .handle_access(AccessNet::from_all(abi))
            .map_err(|e| SandboxSysError::JailFailed(format!("landlock handle_net: {e}")))?;
    }
    let mut ruleset = builder
        .create()
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock create: {e}")))?;

    if plan.deny_network {
        if plan.allow_loopback_port == Some(0) {
            return Err(SandboxSysError::JailFailed(
                "allow_loopback_port must be > 0".into(),
            ));
        }
        if let Some(port) = plan.allow_loopback_port {
            ruleset = ruleset
                .add_rule(NetPort::new(port, AccessNet::ConnectTcp))
                .map_err(|e| {
                    SandboxSysError::JailFailed(format!("landlock net port {port}: {e}"))
                })?;
        }
        if plan.allow_loopback_bind {
            ruleset = ruleset
                .add_rule(NetPort::new(0, AccessNet::BindTcp))
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock bind port 0: {e}")))?;
        }
    }

    if let Some(sock_dir) = &plan.allow_unix_socket_dir {
        if !crate::sbpl::is_safe_abs_subpath(sock_dir, false) {
            return Err(SandboxSysError::JailFailed(
                "allow_unix_socket_dir must be a safe non-root absolute path".into(),
            ));
        }
        match std::fs::symlink_metadata(sock_dir) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(SandboxSysError::JailFailed(
                        "allow_unix_socket_dir must be a non-symlink directory".into(),
                    ));
                }
                let fd = PathFd::new(sock_dir).map_err(|e| {
                    SandboxSysError::JailFailed(format!("landlock sock_dir fd: {e}"))
                })?;
                ruleset = ruleset
                    .add_rule(PathBeneath::new(fd, AccessFs::from_all(abi)))
                    .map_err(|e| {
                        SandboxSysError::JailFailed(format!("landlock sock_dir rule: {e}"))
                    })?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(SandboxSysError::JailFailed(format!(
                    "landlock sock_dir stat: {e}"
                )));
            }
        }
    }

    for ro in ["/usr", "/bin", "/lib", "/lib64", "/etc", "/dev/null"] {
        if Path::new(ro).exists() {
            let fd = PathFd::new(ro)
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock fd {ro}: {e}")))?;
            ruleset = ruleset
                .add_rule(PathBeneath::new(fd, AccessFs::from_read(abi)))
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock ro {ro}: {e}")))?;
        }
    }

    if !crate::sbpl::is_safe_abs_subpath(&plan.worktree_root, false) {
        return Err(SandboxSysError::JailFailed(
            "worktree_root must be a safe non-root absolute path".into(),
        ));
    }
    let wt_fd = PathFd::new(&plan.worktree_root)
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock worktree fd: {e}")))?;
    let wt_access = if plan.writable_dirs.is_empty() {
        AccessFs::from_all(abi)
    } else {
        AccessFs::from_read(abi)
    };
    ruleset = ruleset
        .add_rule(PathBeneath::new(wt_fd, wt_access))
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock worktree rule: {e}")))?;

    for wdir in &plan.writable_dirs {
        if Path::new(wdir).exists() {
            let fd = PathFd::new(wdir).map_err(|e| {
                SandboxSysError::JailFailed(format!("landlock writable_dir fd: {e}"))
            })?;
            ruleset = ruleset
                .add_rule(PathBeneath::new(fd, AccessFs::from_all(abi)))
                .map_err(|e| {
                    SandboxSysError::JailFailed(format!("landlock writable_dir rule: {e}"))
                })?;
        }
    }

    for ro in &plan.read_only_mounts {
        if !crate::sbpl::is_safe_abs_subpath(ro, true) {
            return Err(SandboxSysError::JailFailed(
                "read_only_mount must be a safe absolute path".into(),
            ));
        }
        if Path::new(ro).exists() {
            let fd = PathFd::new(ro)
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock mount fd: {e}")))?;
            ruleset = ruleset
                .add_rule(PathBeneath::new(fd, AccessFs::from_read(abi)))
                .map_err(|e| SandboxSysError::JailFailed(format!("landlock mount rule: {e}")))?;
        }
    }

    let status = ruleset
        .restrict_self()
        .map_err(|e| SandboxSysError::JailFailed(format!("landlock restrict_self: {e}")))?;
    if status.ruleset == landlock::RulesetStatus::NotEnforced {
        return Err(SandboxSysError::JailFailed(
            "landlock ruleset not enforced by kernel".into(),
        ));
    }

    let nnp_rc = {
        #[allow(unsafe_code)]
        // SAFETY: PR_SET_NO_NEW_PRIVS takes constant integer arguments and cannot cause UB.
        unsafe {
            libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)
        }
    };
    if nnp_rc != 0 {
        return Err(SandboxSysError::JailFailed(format!(
            "prctl PR_SET_NO_NEW_PRIVS failed: {}",
            std::io::Error::last_os_error()
        )));
    }

    apply_seccomp_filter(plan.allow_udp)?;
    Ok(())
}

#[cfg(all(target_os = "linux", feature = "jail"))]
fn apply_seccomp_filter(allow_udp: bool) -> Result<(), SandboxSysError> {
    use seccompiler::{
        BpfMap, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule, TargetArch, apply_filter,
    };
    use std::collections::BTreeMap;

    let arch = if cfg!(target_arch = "x86_64") {
        TargetArch::x86_64
    } else if cfg!(target_arch = "aarch64") {
        TargetArch::aarch64
    } else {
        return Err(SandboxSysError::JailFailed(
            "unsupported Linux architecture for seccompiler".to_owned(),
        ));
    };

    // `libc` omits `SYS_kexec_file_load` on `aarch64-unknown-linux-musl`;
    // Linux `asm-generic/unistd.h` assigns `__NR_kexec_file_load = 294`.
    #[cfg(all(target_arch = "aarch64", target_env = "musl"))]
    const SYS_KEXEC_FILE_LOAD: libc::c_long = 294;
    #[cfg(not(all(target_arch = "aarch64", target_env = "musl")))]
    const SYS_KEXEC_FILE_LOAD: libc::c_long = libc::SYS_kexec_file_load;

    let mut rules = BTreeMap::new();
    for nr in [
        libc::SYS_io_uring_setup,
        libc::SYS_io_uring_enter,
        libc::SYS_io_uring_register,
        libc::SYS_bpf,
        libc::SYS_userfaultfd,
        libc::SYS_ptrace,
        libc::SYS_keyctl,
        libc::SYS_kexec_load,
        libc::SYS_process_vm_readv,
        libc::SYS_process_vm_writev,
        libc::SYS_perf_event_open,
        libc::SYS_open_by_handle_at,
        SYS_KEXEC_FILE_LOAD,
        libc::SYS_init_module,
        libc::SYS_finit_module,
        libc::SYS_delete_module,
        libc::SYS_mount,
        libc::SYS_umount2,
        libc::SYS_pivot_root,
        libc::SYS_unshare,
        libc::SYS_setns,
        libc::SYS_chroot,
        libc::SYS_reboot,
        libc::SYS_swapon,
        libc::SYS_swapoff,
        libc::SYS_add_key,
        libc::SYS_request_key,
        libc::SYS_personality,
        libc::SYS_name_to_handle_at,
    ] {
        rules.insert(nr, vec![]);
    }

    // Block TIOCSTI (0x5412) and TIOCLINUX (0x541C) terminal input injection via ioctl.
    let tiocsti_cond = SeccompCondition::new(1, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, 0x5412)
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tiocsti cond: {e}")))?;
    let tiocsti_rule = SeccompRule::new(vec![tiocsti_cond])
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tiocsti rule: {e}")))?;
    let tioclinux_cond =
        SeccompCondition::new(1, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, 0x541C)
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tioclinux cond: {e}")))?;
    let tioclinux_rule = SeccompRule::new(vec![tioclinux_cond])
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp tioclinux rule: {e}")))?;
    rules.insert(libc::SYS_ioctl, vec![tiocsti_rule, tioclinux_rule]);

    // Block raw packet sockets (AF_PACKET) and SOCK_RAW on every jailed process;
    // block IPv4/IPv6 SOCK_DGRAM strictly when `allow_udp` is false so QUIC/iroh profiles work.
    let af_packet_cond = SeccompCondition::new(
        0,
        SeccompCmpArgLen::Dword,
        SeccompCmpOp::Eq,
        libc::AF_PACKET as u64,
    )
    .map_err(|e| SandboxSysError::JailFailed(format!("seccomp af_packet cond: {e}")))?;
    let af_packet_rule = SeccompRule::new(vec![af_packet_cond])
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp af_packet rule: {e}")))?;
    let sock_raw_cond = SeccompCondition::new(
        1,
        SeccompCmpArgLen::Dword,
        SeccompCmpOp::MaskedEq(0xF),
        libc::SOCK_RAW as u64,
    )
    .map_err(|e| SandboxSysError::JailFailed(format!("seccomp sock_raw cond: {e}")))?;
    let sock_raw_rule = SeccompRule::new(vec![sock_raw_cond])
        .map_err(|e| SandboxSysError::JailFailed(format!("seccomp sock_raw rule: {e}")))?;
    let mut socket_rules = vec![af_packet_rule, sock_raw_rule];
    if !allow_udp {
        for domain in [libc::AF_INET as u64, libc::AF_INET6 as u64] {
            let domain_cond =
                SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Eq, domain)
                    .map_err(|e| {
                        SandboxSysError::JailFailed(format!("seccomp udp domain cond: {e}"))
                    })?;
            let dgram_cond = SeccompCondition::new(
                1,
                SeccompCmpArgLen::Dword,
                SeccompCmpOp::MaskedEq(0xF),
                libc::SOCK_DGRAM as u64,
            )
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp udp dgram cond: {e}")))?;
            let rule = SeccompRule::new(vec![domain_cond, dgram_cond])
                .map_err(|e| SandboxSysError::JailFailed(format!("seccomp udp rule: {e}")))?;
            socket_rules.push(rule);
        }
    }
    rules.insert(libc::SYS_socket, socket_rules);

    let filter = SeccompFilter::new(
        rules,
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        arch,
    )
    .map_err(|e| SandboxSysError::JailFailed(format!("seccomp filter build: {e}")))?;
    let bpf: BpfMap = BpfMap::from([(
        "srx_jail".to_owned(),
        filter
            .try_into()
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp compile: {e}")))?,
    )]);
    if let Some(program) = bpf.get("srx_jail") {
        apply_filter(program)
            .map_err(|e| SandboxSysError::JailFailed(format!("seccomp apply: {e}")))?;
    }
    Ok(())
}
