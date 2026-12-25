#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Audited platform leaf for OS peer credentials, socket directory checks, and FD passing.

use std::fmt;
use std::io;

/// Maximum number of ancillary file descriptors per IPC frame.
pub const MAX_ANCILLARY_FDS: usize = 4;
/// Maximum byte length of a socket directory path accepted by verification.
pub const MAX_SOCKET_DIR_PATH_BYTES: usize = 4096;

pub(crate) fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

pub(crate) fn sanitize_display_path(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !c.is_control() && !is_bidi_control(c))
        .collect()
}

/// Platform-specific peer authentication evidence returned by the OS kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsPeerCred {
    /// Linux `SO_PEERCRED` evidence.
    Linux { pid: u32, uid: u32, gid: u32 },
    /// macOS `LOCAL_PEERCRED`, `LOCAL_PEERPID`, and `LOCAL_PEERTOKEN` evidence.
    MacOs {
        pid: u32,
        uid: u32,
        gid: u32,
        audit_token: [u32; 8],
    },
    /// Windows Named Pipe client PID and token user SID bytes.
    Windows { pid: u32, user_sid: Vec<u8> },
}

/// Cross-platform socket or pipe ownership probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsSocketProbe {
    /// Unix directory device and inode pair.
    UnixDir { dev: u64, ino: u64 },
    /// Windows pipe instance identifier and hashed owner SID.
    WindowsPipe {
        instance_id: u64,
        owner_sid_sha256: [u8; 32],
    },
}

/// Typed error returned by platform IPC leaf operations.
#[derive(Debug)]
pub enum SysIpcError {
    /// Rejected a symlink in a private socket directory path.
    SymlinkRejected(String),
    /// Rejected a directory with group or world access bits.
    InsecurePermissions { path: String, mode: u32 },
    /// Rejected a directory owned by a different effective UID.
    WrongOwner {
        path: String,
        expected_uid: u32,
        actual_uid: u32,
    },
    /// Rejected a Windows file or directory whose owner SID or DACL allows non-admin mutation.
    InsecureWindowsAcl(String),
    /// Ancillary descriptor count exceeded [`MAX_ANCILLARY_FDS`].
    TooManyFds { count: usize, limit: usize },
    /// Operating system I/O error.
    Io(io::Error),
    /// Capability is not available on this platform.
    Unsupported(&'static str),
}

impl fmt::Display for SysIpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SymlinkRejected(path) => {
                write!(f, "symlink rejected: {}", sanitize_display_path(path))
            }
            Self::InsecurePermissions { path, mode } => {
                write!(
                    f,
                    "insecure directory mode {mode:#o}: {}",
                    sanitize_display_path(path)
                )
            }
            Self::WrongOwner {
                path,
                expected_uid,
                actual_uid,
            } => write!(
                f,
                "directory owned by uid {actual_uid}, expected {expected_uid}: {}",
                sanitize_display_path(path)
            ),
            Self::InsecureWindowsAcl(msg) => {
                write!(f, "insecure windows acl: {}", sanitize_display_path(msg))
            }
            Self::TooManyFds { count, limit } => {
                write!(f, "descriptor count {count} exceeds limit {limit}")
            }
            Self::Io(err) => write!(f, "os ipc error: {err}"),
            Self::Unsupported(msg) => write!(f, "unsupported platform capability: {msg}"),
        }
    }
}

impl std::error::Error for SysIpcError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for SysIpcError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

pub mod mdm_acl;
pub use mdm_acl::{
    MAX_WINDOWS_ACL_ENTRIES, MAX_WINDOWS_SID_BYTES, WINDOWS_SID_BUILTIN_ADMINS,
    WINDOWS_SID_LOCAL_SYSTEM, WINDOWS_WRITE_ACCESS_MASK, WindowsAceEntry, WindowsAclSnapshot,
    is_trusted_windows_admin_sid, validate_windows_admin_acl,
};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::{
    adopt_inherited_worker_fd, query_unix_peer_cred, recv_with_fds, send_with_fds,
    socketpair_cloexec, verify_private_socket_dir,
};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{
    adopt_inherited_worker_handle, probe_windows_pipe_owner, query_windows_pipe_peer,
    verify_windows_admin_owned_handle,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_display_path_and_error_display_strip_control_and_bidi() {
        assert!(is_bidi_control('\u{202E}'));
        assert!(is_bidi_control('\u{2066}'));
        assert!(is_bidi_control('\u{061C}'));
        assert!(!is_bidi_control('a'));

        let dirty = "/tmp/a\x1b[31m\u{202E}b\u{0007}c";
        assert_eq!(sanitize_display_path(dirty), "/tmp/a[31mbc");

        let sym = SysIpcError::SymlinkRejected(dirty.to_owned()).to_string();
        assert_eq!(sym, "symlink rejected: /tmp/a[31mbc");

        let perm = SysIpcError::InsecurePermissions {
            path: dirty.to_owned(),
            mode: 0o755,
        }
        .to_string();
        assert_eq!(perm, "insecure directory mode 0o755: /tmp/a[31mbc");

        let owner = SysIpcError::WrongOwner {
            path: dirty.to_owned(),
            expected_uid: 1000,
            actual_uid: 0,
        }
        .to_string();
        assert_eq!(
            owner,
            "directory owned by uid 0, expected 1000: /tmp/a[31mbc"
        );

        let fds = SysIpcError::TooManyFds { count: 5, limit: 4 }.to_string();
        assert_eq!(fds, "descriptor count 5 exceeds limit 4");

        let unsup = SysIpcError::Unsupported("pipe").to_string();
        assert_eq!(unsup, "unsupported platform capability: pipe");
    }

    #[cfg(unix)]
    #[test]
    fn verify_private_socket_dir_rejects_invalid_paths_before_syscall() {
        use std::path::Path;

        let overlong = "a".repeat(MAX_SOCKET_DIR_PATH_BYTES + 1);
        for raw in [
            "",
            overlong.as_str(),
            "/tmp/bad\x1bdir",
            "/tmp/bad\u{202E}dir",
            "/tmp/../etc",
            "/tmp/./sock",
        ] {
            match verify_private_socket_dir(Path::new(raw)) {
                Err(SysIpcError::Io(err)) => {
                    assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "path={raw:?}");
                }
                other => panic!("expected InvalidInput for {raw:?}, got {other:?}"),
            }
        }
    }
}
