//! Lazy persistent supervisor for the out-of-process `srx-index serve` graph worker.
//!
//! Starts dormant (zero spawned child processes at daemon cold start). Spawns on first
//! graph or query demand, communicates over framed `SocketPlane::Worker` stdio pipes,
//! and exits or is evicted after idle TTL expiration.

use crate::DaemonError;
use srx_proto::{
    FRAME_HEADER_LEN, FrameFlags, ProtoVersion, RpcEnvelope, RpcErrorPayload, StreamSeqTracker,
    decode_worker_frame, decode_worker_frame_header, encode_worker_frame,
};
use srx_sandbox::{
    ChildProcessHandle, JailPlan, scrub_child_env, spawn_confined_process, terminate_process_group,
};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{ChildStdin, ChildStdout};
use std::time::{Duration, Instant};

/// Default idle TTL before terminating a quiet `srx-index serve` child (`300 s`).
pub(crate) const DEFAULT_INDEX_IDLE_TTL: Duration = Duration::from_secs(300);
/// Graceful shutdown timeout used when reaping `srx-index serve`.
const REAP_TIMEOUT: Duration = Duration::from_secs(2);

struct ActiveIndexChild {
    handle: ChildProcessHandle,
    stdin: ChildStdin,
    stdout: ChildStdout,
    next_tx_seq: u64,
    rx_tracker: StreamSeqTracker,
    last_active: Instant,
}

impl ActiveIndexChild {
    fn round_trip(&mut self, kind: u16, req_json: &[u8]) -> Result<(FrameFlags, Vec<u8>), String> {
        let env = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind,
            ext_bytes: Vec::new(),
            body_bytes: req_json.to_vec(),
        };
        let wire = encode_worker_frame(FrameFlags::empty(), self.next_tx_seq, &env)
            .map_err(|e| format!("encode_worker_frame: {e}"))?;
        self.next_tx_seq = self.next_tx_seq.saturating_add(1);

        self.stdin
            .write_all(&wire)
            .and_then(|()| self.stdin.flush())
            .map_err(|e| format!("write srx-index pipe: {e}"))?;

        let mut hdr_buf = [0u8; FRAME_HEADER_LEN];
        let mut filled = 0usize;
        while filled < FRAME_HEADER_LEN {
            match self.stdout.read(&mut hdr_buf[filled..]) {
                Ok(0) => return Err("srx-index worker closed pipe".to_owned()),
                Ok(n) => filled += n,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("read srx-index header: {e}")),
            }
        }
        let hdr = decode_worker_frame_header(&hdr_buf)
            .map_err(|e| format!("decode_worker_frame_header: {e}"))?;
        let total_len = FRAME_HEADER_LEN
            .checked_add(hdr.payload_len as usize)
            .ok_or_else(|| "srx-index frame length overflow".to_owned())?;
        let mut frame_buf = vec![0u8; total_len];
        frame_buf[..FRAME_HEADER_LEN].copy_from_slice(&hdr_buf);
        if hdr.payload_len > 0 {
            self.stdout
                .read_exact(&mut frame_buf[FRAME_HEADER_LEN..])
                .map_err(|e| format!("read srx-index body: {e}"))?;
        }
        let (decoded_hdr, resp_env) = decode_worker_frame(&frame_buf, &mut self.rx_tracker)
            .map_err(|e| format!("decode_worker_frame: {e}"))?;
        self.last_active = Instant::now();
        Ok((decoded_hdr.flags, resp_env.body_bytes))
    }

    fn terminate(mut self) {
        drop(self.stdin);
        drop(self.stdout);
        let _ = terminate_process_group(&mut self.handle, REAP_TIMEOUT);
    }
}

/// Lazily spawned `srx-index serve` child supervisor held inside [`crate::DaemonRuntime`].
pub(crate) struct LazyIndexWorker {
    db_path: PathBuf,
    idle_ttl: Duration,
    child: Option<ActiveIndexChild>,
}

impl LazyIndexWorker {
    /// Creates a dormant supervisor that spawns no child process until first graph demand.
    pub(crate) fn new(db_path: PathBuf) -> Self {
        Self {
            db_path,
            idle_ttl: DEFAULT_INDEX_IDLE_TTL,
            child: None,
        }
    }

    /// Returns `true` when an `srx-index serve` child process is currently attached.
    pub(crate) fn is_active(&self) -> bool {
        self.child.is_some()
    }

    /// Terminates and reaps the child if it has been idle longer than `idle_ttl`.
    #[allow(dead_code)]
    pub(crate) fn evict_if_idle(&mut self) {
        let should_evict = self
            .child
            .as_ref()
            .is_some_and(|c| c.last_active.elapsed() >= self.idle_ttl);
        if should_evict {
            self.shutdown();
        }
    }

    /// Terminates and reaps any running `srx-index serve` child cleanly.
    pub(crate) fn shutdown(&mut self) {
        if let Some(child) = self.child.take() {
            child.terminate();
        }
    }

    fn spawn(&mut self) -> Result<(), DaemonError> {
        let Some(index_bin) = crate::sup::locate_sibling_or_path("srx-index") else {
            return Err(DaemonError::Io("srx-index binary unavailable".to_owned()));
        };
        let parent_dir = self
            .db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        let idle_secs = self.idle_ttl.as_secs().max(1);
        let plan = JailPlan {
            worktree_root: parent_dir.to_string_lossy().into_owned(),
            read_only_mounts: Vec::new(),
            writable_dirs: vec![parent_dir.to_string_lossy().into_owned()],
            command: vec![
                index_bin.to_string_lossy().into_owned(),
                "serve".to_owned(),
                "--db".to_owned(),
                self.db_path.to_string_lossy().into_owned(),
                "--idle-secs".to_owned(),
                idle_secs.to_string(),
            ],
            clean_env: scrub_child_env(&BTreeMap::new()),
            deny_network: true,
            allow_loopback_port: None,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: None,
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: false,
            stdio_piped: true,
            use_seatbelt_if_available: false,
            inherit_handles: Vec::new(),
        };
        let mut handle = spawn_confined_process(&plan)
            .map_err(|e| DaemonError::Io(format!("spawn srx-index serve failed: {e}")))?;
        let Some(stdin) = handle.take_stdin() else {
            let _ = terminate_process_group(&mut handle, REAP_TIMEOUT);
            return Err(DaemonError::Io(
                "srx-index serve missing stdin pipe".to_owned(),
            ));
        };
        let Some(stdout) = handle.take_stdout() else {
            drop(stdin);
            let _ = terminate_process_group(&mut handle, REAP_TIMEOUT);
            return Err(DaemonError::Io(
                "srx-index serve missing stdout pipe".to_owned(),
            ));
        };
        // Drain stderr so the child cannot block on a full stderr pipe.
        if let Some(mut stderr) = handle.take_stderr() {
            std::thread::spawn(move || {
                let mut sink = [0u8; 4096];
                while let Ok(n) = stderr.read(&mut sink) {
                    if n == 0 {
                        break;
                    }
                }
            });
        }
        self.child = Some(ActiveIndexChild {
            handle,
            stdin,
            stdout,
            next_tx_seq: 0,
            rx_tracker: StreamSeqTracker::new(),
            last_active: Instant::now(),
        });
        Ok(())
    }

    /// Sends one framed graph RPC request to `srx-index serve`, spawning lazily on demand.
    ///
    /// Retries once with a fresh worker if the previous worker exited due to idle timeout.
    pub(crate) fn call(&mut self, kind: u16, req_json: &[u8]) -> Result<Vec<u8>, DaemonError> {
        self.evict_if_idle();
        for attempt in 0..2u8 {
            if self.child.is_none() {
                self.spawn()?;
            }
            let result = match self.child.as_mut() {
                Some(child) => child.round_trip(kind, req_json),
                None => Err("srx-index child unavailable".to_owned()),
            };
            match result {
                Ok((flags, body)) => {
                    if flags.contains(FrameFlags::ERROR) {
                        if let Ok(err) = serde_json::from_slice::<RpcErrorPayload>(&body) {
                            return Err(DaemonError::BadRequest(format!(
                                "{}: {}",
                                err.code, err.message
                            )));
                        }
                        return Err(DaemonError::Io("srx-index returned error frame".to_owned()));
                    }
                    return Ok(body);
                }
                Err(err) => {
                    self.shutdown();
                    if attempt == 1 {
                        return Err(DaemonError::Io(err));
                    }
                }
            }
        }
        Err(DaemonError::Io("srx-index retry exhausted".to_owned()))
    }
}

impl Drop for LazyIndexWorker {
    fn drop(&mut self) {
        self.shutdown();
    }
}
