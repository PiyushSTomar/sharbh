#![deny(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Clean-room OS PTY, `flock` socket claim, and process-group supervision leaf crate.

mod batch;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use batch::validate_windows_batch_args;
use std::collections::BTreeMap;
#[cfg(unix)]
pub use unix::{
    MAX_MACOS_SUN_PATH_BYTES, PtyPair, SocketClaimGuard, SpawnedPty, claim_socket_lock,
    foreground_pgid, format_socket_path, instant_cancel_200ms, is_echo_enabled,
    open_pipe_log_nofollow, open_pty, resize_pty, spawn_pty, terminate_group,
};
#[cfg(windows)]
pub use windows::{
    SpawnedPty, create_conpty_handle, create_nested_kill_on_close_job, format_socket_path,
    spawn_pty,
};

/// Parameters to launch one interactive PTY child process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnPtyRequest {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: BTreeMap<String, String>,
    pub cols: u16,
    pub rows: u16,
    pub cell_width_px: u16,
    pub cell_height_px: u16,
}

pub(crate) const MAX_PTY_ARGS: usize = 4_096;
pub(crate) const MAX_PTY_ENV: usize = 4_096;

/// Returns `true` for Unicode BiDi overrides and invisible format/separator/tag characters.
pub(crate) const fn is_bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200E}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200D}'
            | '\u{2028}'..='\u{2029}'
            | '\u{2060}'..='\u{2064}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Error returned by `srx-pty-sys` OS primitives.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PtySysError {
    #[error("unsafe Windows batch argument rejected: {0}")]
    UnsafeBatchArgument(String),
    #[error("socket claim lock already held: {0}")]
    SocketClaimHeld(String),
    #[error("socket path exceeds OS limit: {0}")]
    SocketPathTooLong(String),
    #[error("symlink or non-regular file rejected: {0}")]
    SymlinkRejected(String),
    #[error("PTY system error: {0}")]
    Io(String),
}
