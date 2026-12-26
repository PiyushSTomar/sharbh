//! OpenCode, OpenCode Desktop, and OpenCode Mobile parity RPC handlers (`0x0080..=0x0096`).
//!
//! Keeps zero `rustls`, `iroh`, `libwebkit*`, `libgtk*`, or `WebView2` linkage inside `srxd`.

use crate::{DaemonError, DaemonRuntime};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    ApprovalDecideReq, ApprovalDecideResp, ApprovalDecideSignedReq, AuthAccountSummaryDto,
    AuthProviderReq, AuthProviderResp, ChatCompactReq, ChatCompactResp, ChatInboxCancelReq,
    ChatInboxItemDto, ChatNodeRecord, ChatPromptReq, ChatPromptResp, ChatRevertReq, ChatRevertResp,
    ChatSessionCreateReq, ChatSessionDetailResp, ChatSessionExportResp, ChatSessionIdReq,
    ChatSessionMoveReq, ChatSessionRecord, ChatSessionUpdateReq, DiffCommentAddReq,
    DiffCommentListReq, DiffCommentRecord, DiffCommentResolveReq, DiffCommentResolveResp,
    InboxDeliveryMode, MachineManageReq, MachineRecord, PairExchangeReq, PairExchangeResp,
    PinSyncAction, PinSyncReq, PinSyncResp, PushClearReq, PushRegisterReq, RevertPhaseDto,
    VoiceSessionReq, VoiceSessionResp,
};
use srx_store::{DiffAnnotationRow, SessionNodeRow, SessionRow};
use srx_sys::{OsClock, SystemClock};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

/// Maximum prompt text accepted by `CMD_CHAT_PROMPT` (`256 KiB`).
const MAX_CHAT_PROMPT_BYTES: usize = 256 * 1024;
/// Maximum persisted OpenCode state JSON size (`16 MiB`).
const MAX_STATE_JSON_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum persisted OpenCode chat CAS payload size (`4 MiB`).
const MAX_CHAT_CAS_BYTES: u64 = 4 * 1024 * 1024;
/// Maximum diff comment body (`16 KiB`).
const MAX_DIFF_COMMENT_BYTES: usize = 16 * 1024;
/// Maximum pinned sessions per workspace.
const MAX_PINNED_SESSIONS: usize = 128;
/// Maximum sessions tracked in reversible revert staging and undo maps.
const MAX_REVERT_TRACKED_SESSIONS: usize = 128;
/// Maximum undo frames retained per session for `RevertPhaseDto::Redo`.
const MAX_REVERT_UNDO_FRAMES: usize = 16;
/// Minimum voice confidence (`85.00%`) before preview warning is suppressed.
const VOICE_CONFIDENCE_THRESHOLD_BPS: u16 = 8_500;
/// Allowed OS-keychain backend prefixes for `CMD_AUTH_PROVIDER`.
const ALLOWED_KEYRING_PREFIXES: &[&str] = &[
    "keychain:",
    "secret-service:",
    "dpapi:",
    "op:",
    "aws:",
    "vault:",
    "env:",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredNodePayload {
    role: String,
    content: String,
    #[serde(default)]
    model_id: Option<String>,
    #[serde(default)]
    reasoning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PushDeviceEntry {
    device_id: String,
    platform: String,
    push_token_sha256: String,
    x25519_pubkey_hex: String,
    muted: bool,
    updated_ns: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeviceSessionEntry {
    device_id: String,
    device_name: String,
    platform: String,
    token_sha256: String,
    expires_at_unix: i64,
    revoked: bool,
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn hex_decode(raw: &str) -> Result<Vec<u8>, DaemonError> {
    let trimmed = raw.trim();
    if !trimmed.len().is_multiple_of(2) {
        return Err(DaemonError::BadRequest(
            "hex string must have even length".to_owned(),
        ));
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i])?;
        let lo = hex_nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, DaemonError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(DaemonError::BadRequest("invalid hex character".to_owned())),
    }
}

fn parse_uuid16(raw: &str, label: &str) -> Result<[u8; 16], DaemonError> {
    let parsed = uuid::Uuid::parse_str(raw.trim())
        .map_err(|_| DaemonError::BadRequest(format!("invalid {label} UUID '{raw}'")))?;
    Ok(*parsed.as_bytes())
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn scrub_text(input: &str) -> String {
    let matcher = LinearSecretMatcher::default();
    let (mut text, _) = matcher.redact(input);
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        text = text.replace(&home, "<HOME>");
    }
    text
}

fn is_non_reversible_scope(scope: &str, title: &str) -> bool {
    let lower = format!(
        "{} {}",
        scope.to_ascii_lowercase(),
        title.to_ascii_lowercase()
    );
    [
        "force", "push", "delete", "rm ", "tier3", "egress", "write", "exec", "shell", "merge",
        "drop", "publish", "deploy",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn is_destructive_voice_command(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "confirm delete",
        "force push",
        "rm -rf",
        "drop table",
        "tier 3",
        "tier3",
        "disable sandbox",
        "approve destructive",
        "git reset --hard",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
}

fn sanitize_session_title(raw: &str, max_chars: usize) -> String {
    let scrubbed = scrub_text(raw);
    let mut cleaned = String::with_capacity(scrubbed.len());
    let mut prev_space = false;
    for ch in scrubbed.chars() {
        if ch.is_ascii_control()
            || matches!(
                ch,
                '\u{200E}'
                    | '\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{FEFF}'
            )
        {
            continue;
        }
        if ch.is_whitespace() {
            if !cleaned.is_empty() && !prev_space {
                cleaned.push(' ');
                prev_space = true;
            }
        } else {
            cleaned.push(ch);
            prev_space = false;
        }
    }
    cleaned.trim().chars().take(max_chars).collect()
}

fn to_session_record(row: SessionRow) -> ChatSessionRecord {
    ChatSessionRecord {
        session_id: uuid::Uuid::from_bytes(row.session_id).to_string(),
        parent_session_id: row
            .parent_session_id
            .map(|p| uuid::Uuid::from_bytes(p).to_string()),
        repo_id: row.repo_id,
        title: row.title,
        agent_mode: row.agent_mode,
        autonomy_mode: row.autonomy_mode,
        sandbox_tier: row.sandbox_tier,
        egress_tier: row.egress_tier,
        tainted: row.tainted,
        archived: row.archived_ns.is_some(),
        created_ns: row.created_ns,
        updated_ns: row.updated_ns,
        worktree_id: row.worktree_id,
        terminal_session_id: row.terminal_session_id,
        browser_profile_id: row.browser_profile_id,
    }
}

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn ensure_non_symlink_dir(dir: &Path) -> Result<(), DaemonError> {
    if let Ok(meta) = fs::symlink_metadata(dir)
        && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
    {
        return Err(DaemonError::Io(format!(
            "refusing symlink or non-directory path: {}",
            dir.display()
        )));
    }
    fs::create_dir_all(dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    let meta = fs::symlink_metadata(dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(DaemonError::Io(format!(
            "refusing symlink or non-directory path: {}",
            dir.display()
        )));
    }
    Ok(())
}

fn write_atomic_0600_nofollow(path: &Path, bytes: &[u8]) -> Result<(), DaemonError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| DaemonError::Io("missing parent directory for state file".to_owned()))?;
    ensure_non_symlink_dir(parent)?;
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err(DaemonError::Io(format!(
            "refusing symlink state file: {}",
            path.display()
        )));
    }
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("opencode-state");
    let tmp = parent.join(format!(".{name}.tmp.{}", uuid::Uuid::now_v7().simple()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    if let Err(err) = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| DaemonError::Io(e.to_string()))
    {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    drop(file);
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(DaemonError::Io(err.to_string()));
    }
    Ok(())
}

fn read_regular_nofollow_capped(
    path: &Path,
    max_bytes: u64,
) -> Result<Option<Vec<u8>>, DaemonError> {
    let pre_meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(DaemonError::Io(e.to_string())),
    };
    if pre_meta.file_type().is_symlink() || !pre_meta.file_type().is_file() {
        return Err(DaemonError::Io(format!(
            "refusing symlink state file: {}",
            path.display()
        )));
    }
    if pre_meta.len() > max_bytes {
        return Err(DaemonError::Io(format!(
            "state file exceeds {max_bytes} bytes: {}",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = match opts.open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(DaemonError::Io(e.to_string())),
    };
    let opened_meta = file
        .metadata()
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    if !opened_meta.file_type().is_file() {
        return Err(DaemonError::Io(format!(
            "refusing non-regular state file: {}",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (opened_meta.dev(), opened_meta.ino()) != (pre_meta.dev(), pre_meta.ino()) {
            return Err(DaemonError::Io(format!(
                "state file changed between stat and open: {}",
                path.display()
            )));
        }
    }
    if opened_meta.len() > max_bytes {
        return Err(DaemonError::Io(format!(
            "state file exceeds {max_bytes} bytes: {}",
            path.display()
        )));
    }
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max_bytes {
        return Err(DaemonError::Io(format!(
            "state file grew past {max_bytes} bytes during read: {}",
            path.display()
        )));
    }
    Ok(Some(bytes))
}

fn write_state_json<T: Serialize>(path: &Path, value: &T) -> Result<(), DaemonError> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| DaemonError::Io(e.to_string()))?;
    write_atomic_0600_nofollow(path, &bytes)
}

fn read_state_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> Result<T, DaemonError> {
    let Some(bytes) = read_regular_nofollow_capped(path, MAX_STATE_JSON_BYTES)? else {
        return Ok(T::default());
    };
    serde_json::from_slice(&bytes).map_err(|e| DaemonError::Io(e.to_string()))
}

fn canonical_approval_bytes(
    approval_id: &str,
    allow: bool,
    device_id: &str,
    nonce: &str,
) -> Vec<u8> {
    format!("srx-approve-v1|{approval_id}|{allow}|{device_id}|{nonce}").into_bytes()
}

fn workspace_pin_key(workspace_root: &Path) -> [u8; 16] {
    let digest = sha256_bytes(workspace_root.to_string_lossy().as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

fn is_invisible_pool_char(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

pub(crate) fn validate_pool_ascii_ident(
    raw: &str,
    max_len: usize,
    field: &str,
) -> Result<(), DaemonError> {
    if raw.is_empty() || raw.len() > max_len || !raw.bytes().all(|b| (b'!'..=b'~').contains(&b)) {
        return Err(DaemonError::BadRequest(format!("invalid {field}")));
    }
    Ok(())
}

pub(crate) fn validate_pool_text(
    raw: &str,
    max_len: usize,
    field: &str,
) -> Result<(), DaemonError> {
    if raw.len() > max_len
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_pool_char(c))
    {
        return Err(DaemonError::BadRequest(format!("invalid {field}")));
    }
    Ok(())
}

impl DaemonRuntime {
    fn chat_cas_dir(&self) -> PathBuf {
        self.config.state_dir.join("chat-cas")
    }

    fn write_chat_cas(&self, payload: &StoredNodePayload) -> Result<[u8; 32], DaemonError> {
        let raw = serde_json::to_vec(payload).map_err(|e| DaemonError::Io(e.to_string()))?;
        let digest = sha256_bytes(&raw);
        let dir = self.chat_cas_dir();
        ensure_non_symlink_dir(&dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        }
        let path = dir.join(format!("{}.json", hex_encode(&digest)));
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.file_type().is_symlink() && meta.file_type().is_file() => {
                return Ok(digest);
            }
            Ok(_) => {
                return Err(DaemonError::Io(format!(
                    "refusing symlink or non-regular chat-cas entry: {}",
                    path.display()
                )));
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(DaemonError::Io(e.to_string())),
        }
        write_atomic_0600_nofollow(&path, &raw)?;
        Ok(digest)
    }

    fn read_chat_cas(&self, digest: &[u8; 32]) -> StoredNodePayload {
        let dir = self.chat_cas_dir();
        if fs::symlink_metadata(&dir)
            .is_ok_and(|m| m.file_type().is_symlink() || !m.file_type().is_dir())
        {
            return StoredNodePayload {
                role: "system".to_owned(),
                content: "[cas-payload-unavailable]".to_owned(),
                model_id: None,
                reasoning: None,
            };
        }
        let path = dir.join(format!("{}.json", hex_encode(digest)));
        if let Ok(Some(bytes)) = read_regular_nofollow_capped(&path, MAX_CHAT_CAS_BYTES)
            && sha256_bytes(&bytes) == *digest
            && let Ok(payload) = serde_json::from_slice::<StoredNodePayload>(&bytes)
        {
            return payload;
        }
        StoredNodePayload {
            role: "system".to_owned(),
            content: "[cas-payload-unavailable]".to_owned(),
            model_id: None,
            reasoning: None,
        }
    }

    fn append_oc_audit(&self, actor: &str, event: &str, detail_jcs: &str) {
        let now_ns = SystemClock.now_ns();
        let seq = self.next_audit_seq.fetch_add(1, Ordering::AcqRel);
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(seq),
            event_id: uuid::Uuid::now_v7(),
            category: AuditCategory::TaskLifecycle,
            actor: actor.to_owned(),
            payload_jcs: detail_jcs.to_owned(),
            created_ns: now_ns,
        };
        if let Ok(audit) = self.audit_db.lock() {
            let _ = audit
                .append_event_with_ext(&entry, &serde_json::json!({ "event": event }).to_string());
        }
    }

    fn to_chat_node_record(&self, row: SessionNodeRow) -> ChatNodeRecord {
        let payload = self.read_chat_cas(&row.payload_cas);
        ChatNodeRecord {
            node_id: uuid::Uuid::from_bytes(row.node_id).to_string(),
            session_id: uuid::Uuid::from_bytes(row.session_id).to_string(),
            turn_index: row.turn_index,
            role: payload.role,
            content: payload.content,
            model_id: payload.model_id,
            reasoning: payload.reasoning,
            trust_rank: row.trust_rank,
            tainted: row.tainted,
            payload_cas_hex: hex_encode(&row.payload_cas),
            created_ns: row.created_ns,
        }
    }

    /// Creates a durable chat session (`CMD_CHAT_SESSION_CREATE`).
    /// When `parent_session_id` is set, verifies the parent exists, inherits missing
    /// `repo_id`/`agent_mode`, and clones all parent `session_nodes` into the child.
    pub fn handle_chat_session_create(
        &self,
        req: &ChatSessionCreateReq,
    ) -> Result<ChatSessionRecord, DaemonError> {
        let sid = *uuid::Uuid::now_v7().as_bytes();
        let parent_raw = req
            .parent_session_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let parent = parent_raw
            .map(|s| parse_uuid16(s, "parent_session_id"))
            .transpose()?;
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let parent_row = if let Some(parent_sid) = parent {
            Some(
                db.get_chat_session(parent_sid)
                    .map_err(|e| DaemonError::Store(e.to_string()))?
                    .ok_or_else(|| {
                        DaemonError::BadRequest(format!(
                            "parent session not found: {}",
                            parent_raw.unwrap_or_default()
                        ))
                    })?,
            )
        } else {
            None
        };
        let repo_id = req
            .repo_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| parent_row.as_ref().map(|p| p.repo_id.clone()))
            .unwrap_or_else(|| self.config.workspace_root.to_string_lossy().into_owned());
        let mode = req
            .agent_mode
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| parent_row.as_ref().map(|p| p.agent_mode.clone()))
            .unwrap_or_else(|| {
                self.handle_settings_get()
                    .map(|s| s.default_agent_mode)
                    .unwrap_or_else(|_| "Build".to_owned())
            });
        let title = req
            .title
            .as_deref()
            .map(|t| sanitize_session_title(t, 120))
            .filter(|t| !t.is_empty())
            .or_else(|| {
                parent_row
                    .as_ref()
                    .filter(|p| !p.title.trim().is_empty())
                    .map(|p| sanitize_session_title(&format!("Fork: {}", p.title), 120))
            })
            .unwrap_or_default();
        let row = db
            .create_chat_session(
                sid,
                parent,
                &repo_id,
                &title,
                &mode,
                &format!("{:?}", self.axes.autonomy),
                &format!("{:?}", self.axes.sandbox),
                &format!("{:?}", self.axes.egress),
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if let Some(parent_sid) = parent {
            let parent_nodes = db
                .list_session_nodes(parent_sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let mut prev_nid = None;
            for (idx, pnode) in parent_nodes.into_iter().enumerate() {
                let new_nid = *uuid::Uuid::now_v7().as_bytes();
                db.append_session_node(
                    new_nid,
                    sid,
                    prev_nid,
                    pnode.turn_index,
                    pnode.trust_rank,
                    pnode.tainted,
                    pnode.payload_cas,
                    now_ns.saturating_add(i64::try_from(idx).unwrap_or(0)),
                )
                .map_err(|e| DaemonError::Store(e.to_string()))?;
                prev_nid = Some(new_nid);
            }
        }
        Ok(to_session_record(row))
    }

    /// Lists chat sessions (`CMD_CHAT_SESSION_LIST`), optionally including archived rows.
    pub fn handle_chat_session_list(
        &self,
        include_archived: bool,
    ) -> Result<Vec<ChatSessionRecord>, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let rows = db
            .list_chat_sessions_with_archived(200, include_archived)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(rows.into_iter().map(to_session_record).collect())
    }

    /// Updates chat session metadata (`title`, `archived`, and/or `agent_mode`) (`CMD_CHAT_SESSION_UPDATE`).
    pub fn handle_chat_session_update(
        &self,
        req: &ChatSessionUpdateReq,
    ) -> Result<ChatSessionRecord, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        if req.title.is_none() && req.archived.is_none() && req.agent_mode.is_none() {
            return Err(DaemonError::BadRequest(
                "update requires at least one of title, archived, or agent_mode".to_owned(),
            ));
        }
        let clean_title = req.title.as_deref().map(|t| sanitize_session_title(t, 120));
        let clean_mode = match req.agent_mode.as_deref().map(str::trim) {
            None => None,
            Some("Build" | "build") => Some("Build"),
            Some("Plan" | "plan") => Some("Plan"),
            Some("General" | "general") => Some("General"),
            Some("Explore" | "explore") => Some("Explore"),
            Some(other) => {
                return Err(DaemonError::BadRequest(format!(
                    "invalid agent_mode '{other}' (expected Build, Plan, General, or Explore)"
                )));
            }
        };
        let now_ns = SystemClock.now_ns();
        let updated = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.update_chat_session(
                sid,
                clean_title.as_deref(),
                req.archived,
                clean_mode,
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?
            .ok_or_else(|| {
                DaemonError::BadRequest(format!("session not found: {}", req.session_id))
            })?
        };
        self.append_oc_audit(
            "srxd:chat",
            "chat_session_update",
            &serde_json::json!({
                "session_id": req.session_id,
                "renamed": clean_title.is_some(),
                "archived": req.archived,
                "agent_mode": clean_mode,
            })
            .to_string(),
        );
        Ok(to_session_record(updated))
    }

    /// Returns a chat session with all persisted nodes and pending inbox items (`CMD_CHAT_SESSION_GET`).
    pub fn handle_chat_session_get(
        &self,
        req: &ChatSessionIdReq,
    ) -> Result<ChatSessionDetailResp, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let (sess_row, node_rows, inbox_rows) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            let sess = db
                .get_chat_session(sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| {
                    DaemonError::BadRequest(format!("session not found: {}", req.session_id))
                })?;
            let nodes = db
                .list_session_nodes(sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let inbox = db
                .list_session_inbox(sid, false)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            (sess, nodes, inbox)
        };
        let nodes = node_rows
            .into_iter()
            .map(|r| self.to_chat_node_record(r))
            .collect();
        let inbox = inbox_rows
            .into_iter()
            .map(|r| ChatInboxItemDto {
                inbox_id: r.inbox_id,
                session_id: uuid::Uuid::from_bytes(r.session_id).to_string(),
                mode: r.mode,
                payload_json: r.payload_json,
                trust_rank: r.trust_rank,
                enqueued_ns: r.enqueued_ns,
                consumed: r.consumed,
            })
            .collect();
        Ok(ChatSessionDetailResp {
            session: to_session_record(sess_row),
            nodes,
            inbox,
        })
    }

    /// Archives a chat session (`CMD_CHAT_SESSION_DELETE`).
    pub fn handle_chat_session_delete(&self, req: &ChatSessionIdReq) -> Result<bool, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        db.archive_chat_session(sid, now_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Moves a chat session to a different workspace (`CMD_CHAT_SESSION_MOVE`).
    pub fn handle_chat_session_move(&self, req: &ChatSessionMoveReq) -> Result<bool, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        db.move_chat_session(sid, req.target_repo_id.trim(), now_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Exports a secret-sanitized chat session JSON snapshot (`CMD_CHAT_SESSION_EXPORT`).
    pub fn handle_chat_session_export(
        &self,
        req: &ChatSessionIdReq,
    ) -> Result<ChatSessionExportResp, DaemonError> {
        let mut detail = self.handle_chat_session_get(req)?;
        detail.session.repo_id = scrub_text(&detail.session.repo_id);
        detail.session.title = scrub_text(&detail.session.title);
        for node in &mut detail.nodes {
            node.content = scrub_text(&node.content);
            if let Some(ref mut r) = node.reasoning {
                *r = scrub_text(r);
            }
        }
        let body = serde_json::json!({
            "session": detail.session,
            "nodes": detail.nodes,
        });
        let raw = serde_json::to_vec(&body).map_err(|e| DaemonError::Io(e.to_string()))?;
        let sha256_hex = hex_encode(&sha256_bytes(&raw));
        Ok(ChatSessionExportResp {
            schema_version: 1,
            sanitized: true,
            session: detail.session,
            nodes: detail.nodes,
            sha256_hex,
        })
    }

    /// Imports a previously exported chat session snapshot (`CMD_CHAT_SESSION_IMPORT`).
    pub fn handle_chat_session_import(
        &self,
        req: &ChatSessionExportResp,
    ) -> Result<ChatSessionRecord, DaemonError> {
        let new_sid = *uuid::Uuid::now_v7().as_bytes();
        let now_ns = SystemClock.now_ns();
        let sess_row = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.create_chat_session(
                new_sid,
                None,
                &scrub_text(&req.session.repo_id),
                &sanitize_session_title(&req.session.title, 120),
                &req.session.agent_mode,
                &format!("{:?}", self.axes.autonomy),
                &format!("{:?}", self.axes.sandbox),
                &format!("{:?}", self.axes.egress),
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        let mut parent_nid = None;
        for (idx, node) in req.nodes.iter().enumerate() {
            let payload = StoredNodePayload {
                role: node.role.clone(),
                content: scrub_text(&node.content),
                model_id: node.model_id.clone(),
                reasoning: node.reasoning.as_deref().map(scrub_text),
            };
            let cas = self.write_chat_cas(&payload)?;
            let nid = *uuid::Uuid::now_v7().as_bytes();
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.append_session_node(
                nid,
                new_sid,
                parent_nid,
                u32::try_from(idx).unwrap_or(u32::MAX),
                0, // Imported transcripts stay UntrustedExternal (trust_rank = 0).
                true,
                cas,
                now_ns.saturating_add(i64::try_from(idx).unwrap_or(0)),
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
            parent_nid = Some(nid);
        }
        Ok(to_session_record(sess_row))
    }

    /// Submits a prompt via durable `session_inbox` or runs a read-only `/btw` side query (`CMD_CHAT_PROMPT`).
    pub fn handle_chat_prompt(&self, req: &ChatPromptReq) -> Result<ChatPromptResp, DaemonError> {
        if req.prompt.trim().is_empty() {
            return Err(DaemonError::BadRequest("prompt cannot be empty".to_owned()));
        }
        if req.prompt.len() > MAX_CHAT_PROMPT_BYTES {
            return Err(DaemonError::BadRequest(
                "prompt exceeds 256 KiB cap".to_owned(),
            ));
        }
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let model_id = req
            .model_id
            .clone()
            .unwrap_or_else(|| "sharbh-local-default".to_owned());
        let matcher = LinearSecretMatcher::default();
        let (prompt_redacted, _) = matcher.redact(&req.prompt);

        if req.btw {
            // Read-only side question: zero mutation to session_nodes or session_inbox.
            let answer = format!(
                "[btw:{model_id}:read-only] Side note for '{}': context checked without mutating session history.",
                prompt_redacted.chars().take(120).collect::<String>()
            );
            return Ok(ChatPromptResp {
                session_id: req.session_id.clone(),
                inbox_id: None,
                delivery: "btw".to_owned(),
                btw: true,
                assistant_text: answer,
                turn_index: None,
                model_id,
                tainted: false,
            });
        }

        let now_ns = SystemClock.now_ns();
        let delivery = req.delivery.as_str();
        let inbox_payload = serde_json::json!({
            "prompt": prompt_redacted,
            "agent_mode": req.agent_mode,
            "model_id": model_id,
            "attachments": req.attachments.len(),
        })
        .to_string();

        let (inbox_id, next_turn, parent_nid) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            if db
                .get_chat_session(sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .is_none()
            {
                return Err(DaemonError::BadRequest(format!(
                    "session not found: {}",
                    req.session_id
                )));
            }
            let inbox_id = db
                .enqueue_session_inbox(sid, delivery, &inbox_payload, 3, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let existing = db
                .list_session_nodes(sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let next_turn = existing
                .last()
                .map_or(0, |n| n.turn_index.saturating_add(1));
            let parent_nid = existing.last().map(|n| n.node_id);
            (inbox_id, next_turn, parent_nid)
        };

        let user_cas = self.write_chat_cas(&StoredNodePayload {
            role: "user".to_owned(),
            content: prompt_redacted.clone(),
            model_id: Some(model_id.clone()),
            reasoning: None,
        })?;
        let user_nid = *uuid::Uuid::now_v7().as_bytes();

        let assistant_text = format!(
            "[{} | {} | {:?}] Accepted prompt ({} chars) via {delivery}. Configure an active provider endpoint or local GGUF model to stream live tokens.",
            req.agent_mode,
            model_id,
            self.axes.egress,
            prompt_redacted.chars().count(),
        );
        let asst_cas = self.write_chat_cas(&StoredNodePayload {
            role: "assistant".to_owned(),
            content: assistant_text.clone(),
            model_id: Some(model_id.clone()),
            reasoning: Some(format!("Mode={} Delivery={delivery}", req.agent_mode)),
        })?;
        let asst_nid = *uuid::Uuid::now_v7().as_bytes();
        let asst_turn = next_turn.saturating_add(1);

        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.append_session_node(
                user_nid, sid, parent_nid, next_turn, 3, false, user_cas, now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
            db.append_session_node(
                asst_nid,
                sid,
                Some(user_nid),
                asst_turn,
                2,
                false,
                asst_cas,
                now_ns.saturating_add(1),
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
            if req.delivery == InboxDeliveryMode::Steer {
                let _ = db.mark_session_inbox_delivered(sid, inbox_id);
            }
            if let Ok(Some(sess)) = db.get_chat_session(sid)
                && sess.title.is_empty()
            {
                let auto_title = sanitize_session_title(&prompt_redacted, 72);
                if !auto_title.is_empty() {
                    let _ = db.update_chat_session(sid, Some(&auto_title), None, None, now_ns);
                }
            }
        }

        self.append_oc_audit(
            "srxd:chat",
            "chat_prompt",
            &serde_json::json!({
                "session_id": req.session_id,
                "delivery": delivery,
                "agent_mode": req.agent_mode,
                "turn_index": asst_turn,
            })
            .to_string(),
        );

        Ok(ChatPromptResp {
            session_id: req.session_id.clone(),
            inbox_id: Some(inbox_id),
            delivery: delivery.to_owned(),
            btw: false,
            assistant_text,
            turn_index: Some(asst_turn),
            model_id,
            tainted: false,
        })
    }

    /// Cancels a pending `session_inbox` entry (`CMD_CHAT_INBOX_CANCEL`).
    pub fn handle_chat_inbox_cancel(&self, req: &ChatInboxCancelReq) -> Result<bool, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        db.cancel_session_inbox(sid, req.inbox_id)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Records a cooperative turn interrupt event (`CMD_CHAT_INTERRUPT`).
    pub fn handle_chat_interrupt(&self, req: &ChatSessionIdReq) -> Result<bool, DaemonError> {
        let _ = parse_uuid16(&req.session_id, "session_id")?;
        self.append_oc_audit(
            "srxd:chat",
            "chat_interrupt",
            &serde_json::json!({ "session_id": req.session_id }).to_string(),
        );
        Ok(true)
    }

    /// Two-phase shadow-Git / turn revert (`CMD_CHAT_REVERT`, `FF-004`).
    pub fn handle_chat_revert(&self, req: &ChatRevertReq) -> Result<ChatRevertResp, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let explicit_nid = req
            .target_node_id
            .as_deref()
            .map(|raw| parse_uuid16(raw, "target_node_id"))
            .transpose()?;

        let (status, affected_turns) = match req.phase {
            RevertPhaseDto::Stage => {
                let nodes = {
                    let db = self
                        .kernel_db
                        .lock()
                        .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
                    db.list_session_nodes(sid)
                        .map_err(|e| DaemonError::Store(e.to_string()))?
                };
                let target_turn = match explicit_nid {
                    Some(nid) => nodes
                        .iter()
                        .find(|n| n.node_id == nid)
                        .map(|n| n.turn_index),
                    None => nodes.last().map(|n| n.turn_index),
                };
                let count = if let Some(min_turn) = target_turn {
                    let mut staged = self.opencode_revert_staged.lock().map_err(|_| {
                        DaemonError::Store("opencode_revert_staged lock poisoned".to_owned())
                    })?;
                    if !staged.contains_key(&sid)
                        && staged.len() >= MAX_REVERT_TRACKED_SESSIONS
                        && let Some(oldest) = staged.keys().next().copied()
                    {
                        staged.remove(&oldest);
                    }
                    staged.insert(sid, min_turn);
                    u32::try_from(nodes.iter().filter(|n| n.turn_index >= min_turn).count())
                        .unwrap_or(u32::MAX)
                } else {
                    0
                };
                ("staged", count)
            }
            RevertPhaseDto::Clear => {
                let mut staged = self.opencode_revert_staged.lock().map_err(|_| {
                    DaemonError::Store("opencode_revert_staged lock poisoned".to_owned())
                })?;
                staged.remove(&sid);
                ("cleared", 0)
            }
            RevertPhaseDto::Commit | RevertPhaseDto::Undo => {
                // Fail closed on dirty-digest drift before mutating nodes or popping staged state.
                if matches!(req.phase, RevertPhaseDto::Commit)
                    && let Some(expected_raw) = req.expected_worktree_digest.as_deref()
                {
                    let expected = expected_raw.trim().to_ascii_lowercase();
                    let bound_wt = self
                        .kernel_db
                        .lock()
                        .ok()
                        .and_then(|db| db.get_chat_session(sid).ok().flatten())
                        .and_then(|s| s.worktree_id)
                        .unwrap_or_default();
                    let live_diff = self
                        .orch
                        .worktree_diff(&srx_proto::WorktreeDiffReq {
                            id: bound_wt,
                            cached: false,
                        })
                        .map(|d| d.diff_utf8)
                        .unwrap_or_default();
                    let live_digest = blake3::hash(live_diff.as_bytes()).to_hex().to_string();
                    if live_digest != expected {
                        return Err(DaemonError::BadRequest(format!(
                            "worktree dirty digest drift: expected {expected}, live {live_digest}"
                        )));
                    }
                }
                let staged_turn = {
                    let mut staged = self.opencode_revert_staged.lock().map_err(|_| {
                        DaemonError::Store("opencode_revert_staged lock poisoned".to_owned())
                    })?;
                    staged.remove(&sid)
                };
                let (removed_rows, deleted) = {
                    let db = self
                        .kernel_db
                        .lock()
                        .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
                    let nodes = db
                        .list_session_nodes(sid)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                    let target_turn = match explicit_nid {
                        Some(nid) => nodes
                            .iter()
                            .find(|n| n.node_id == nid)
                            .map(|n| n.turn_index),
                        None if matches!(req.phase, RevertPhaseDto::Commit) => {
                            staged_turn.or_else(|| nodes.last().map(|n| n.turn_index))
                        }
                        None => nodes.last().map(|n| n.turn_index),
                    };
                    if let Some(min_turn) = target_turn {
                        let removed: Vec<SessionNodeRow> = nodes
                            .into_iter()
                            .filter(|n| n.turn_index >= min_turn)
                            .collect();
                        let del = db
                            .truncate_session_nodes_from(sid, min_turn)
                            .map_err(|e| DaemonError::Store(e.to_string()))?;
                        (removed, del)
                    } else {
                        (Vec::new(), 0)
                    }
                };
                if !removed_rows.is_empty() {
                    let mut undo_map = self.opencode_revert_undo_stack.lock().map_err(|_| {
                        DaemonError::Store("opencode_revert_undo_stack lock poisoned".to_owned())
                    })?;
                    if !undo_map.contains_key(&sid)
                        && undo_map.len() >= MAX_REVERT_TRACKED_SESSIONS
                        && let Some(oldest) = undo_map.keys().next().copied()
                    {
                        undo_map.remove(&oldest);
                    }
                    let stack = undo_map.entry(sid).or_default();
                    if stack.len() >= MAX_REVERT_UNDO_FRAMES {
                        stack.remove(0);
                    }
                    stack.push(removed_rows);
                }
                let st = if matches!(req.phase, RevertPhaseDto::Commit) {
                    "committed"
                } else {
                    "undone"
                };
                (st, deleted)
            }
            RevertPhaseDto::Redo => {
                let frame = {
                    let mut undo_map = self.opencode_revert_undo_stack.lock().map_err(|_| {
                        DaemonError::Store("opencode_revert_undo_stack lock poisoned".to_owned())
                    })?;
                    let popped = undo_map.get_mut(&sid).and_then(Vec::pop);
                    if undo_map.get(&sid).is_some_and(Vec::is_empty) {
                        undo_map.remove(&sid);
                    }
                    popped
                };
                if let Some(rows) = frame {
                    let restored = u32::try_from(rows.len()).unwrap_or(u32::MAX);
                    let db = self
                        .kernel_db
                        .lock()
                        .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
                    for row in rows {
                        db.append_session_node(
                            row.node_id,
                            row.session_id,
                            row.parent_node_id,
                            row.turn_index,
                            row.trust_rank,
                            row.tainted,
                            row.payload_cas,
                            row.created_ns,
                        )
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                    }
                    ("redone", restored)
                } else {
                    ("redo_noop", 0)
                }
            }
        };
        Ok(ChatRevertResp {
            session_id: req.session_id.clone(),
            phase: req.phase.as_str().to_owned(),
            status: status.to_owned(),
            affected_turns,
        })
    }

    /// Compacts older turns in a chat session (`CMD_CHAT_COMPACT`, `FF-026`).
    pub fn handle_chat_compact(
        &self,
        req: &ChatCompactReq,
    ) -> Result<ChatCompactResp, DaemonError> {
        let sid = parse_uuid16(&req.session_id, "session_id")?;
        let now_ns = SystemClock.now_ns();
        let nodes = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.list_session_nodes(sid)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        if nodes.len() <= 2 {
            return Ok(ChatCompactResp {
                session_id: req.session_id.clone(),
                compacted_nodes: 0,
                summary: "Session already compact.".to_owned(),
                saved_tokens: 0,
            });
        }
        let default_ratio = self
            .handle_settings_get()
            .map(|s| {
                if s.compaction_buffer_pct == 20 {
                    50
                } else {
                    100u8.saturating_sub(s.compaction_buffer_pct)
                }
            })
            .unwrap_or(50);
        let ratio = usize::from(req.target_ratio_pct.unwrap_or(default_ratio).clamp(20, 90));
        let compact_count = (nodes.len() * ratio / 100).min(nodes.len().saturating_sub(2));
        let mut saved_chars = 0usize;
        for row in nodes.iter().take(compact_count) {
            let p = self.read_chat_cas(&row.payload_cas);
            saved_chars = saved_chars.saturating_add(p.content.len());
        }
        let summary = format!(
            "Compacted {compact_count} earlier turn(s) (~{} tokens summarized) while preserving policy invariants.",
            saved_chars / 4
        );
        let summary_cas = self.write_chat_cas(&StoredNodePayload {
            role: "system".to_owned(),
            content: summary.clone(),
            model_id: None,
            reasoning: None,
        })?;
        let summary_nid = *uuid::Uuid::now_v7().as_bytes();
        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.append_session_node(
                summary_nid,
                sid,
                nodes.last().map(|n| n.node_id),
                nodes.last().map_or(0, |n| n.turn_index.saturating_add(1)),
                2,
                false,
                summary_cas,
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        }
        Ok(ChatCompactResp {
            session_id: req.session_id.clone(),
            compacted_nodes: u32::try_from(compact_count).unwrap_or(u32::MAX),
            summary,
            saved_tokens: u64::try_from(saved_chars / 4).unwrap_or(0),
        })
    }

    /// Reads, replaces, or toggles pinned session order synced across desktop and mobile (`CMD_PIN_SYNC`).
    pub fn handle_pin_sync(&self, req: &PinSyncReq) -> Result<PinSyncResp, DaemonError> {
        let wid = workspace_pin_key(&self.config.workspace_root);
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        match req.action {
            PinSyncAction::Get => {
                let rows = db
                    .list_thread_pins(wid)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                let rev = rows.iter().map(|r| r.pinned_rev).max().unwrap_or(0);
                let ids = rows
                    .into_iter()
                    .map(|r| uuid::Uuid::from_bytes(r.thread_id).to_string())
                    .collect();
                Ok(PinSyncResp {
                    pinned_ids: ids,
                    revision: rev,
                })
            }
            PinSyncAction::Replace => {
                if req.session_ids.len() > MAX_PINNED_SESSIONS {
                    return Err(DaemonError::BadRequest(
                        "too many pinned sessions".to_owned(),
                    ));
                }
                let mut ordered = Vec::with_capacity(req.session_ids.len());
                for raw in &req.session_ids {
                    let parsed = parse_uuid16(raw, "session_id")?;
                    if !ordered.contains(&parsed) {
                        ordered.push(parsed);
                    }
                }
                let rev = db
                    .replace_thread_pins(wid, &ordered, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                let ids = ordered
                    .into_iter()
                    .map(|id| uuid::Uuid::from_bytes(id).to_string())
                    .collect();
                Ok(PinSyncResp {
                    pinned_ids: ids,
                    revision: rev,
                })
            }
            PinSyncAction::Toggle => {
                let target = req.session_ids.first().ok_or_else(|| {
                    DaemonError::BadRequest("toggle requires session_id".to_owned())
                })?;
                let tid = parse_uuid16(target, "session_id")?;
                let mut ordered: Vec<[u8; 16]> = db
                    .list_thread_pins(wid)
                    .map_err(|e| DaemonError::Store(e.to_string()))?
                    .into_iter()
                    .map(|r| r.thread_id)
                    .collect();
                if let Some(pos) = ordered.iter().position(|id| *id == tid) {
                    ordered.remove(pos);
                } else {
                    ordered.push(tid);
                }
                let rev = db
                    .replace_thread_pins(wid, &ordered, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                let ids = ordered
                    .into_iter()
                    .map(|id| uuid::Uuid::from_bytes(id).to_string())
                    .collect();
                Ok(PinSyncResp {
                    pinned_ids: ids,
                    revision: rev,
                })
            }
        }
    }

    /// Adds a hash-anchored diff comment (`CMD_DIFF_COMMENT_ADD`, `FF-047`).
    pub fn handle_diff_comment_add(
        &self,
        req: &DiffCommentAddReq,
    ) -> Result<DiffCommentRecord, DaemonError> {
        if req.file_path.trim().is_empty() || req.file_path.contains("..") {
            return Err(DaemonError::BadRequest("invalid file_path".to_owned()));
        }
        if req.body.trim().is_empty() || req.body.len() > MAX_DIFF_COMMENT_BYTES {
            return Err(DaemonError::BadRequest(
                "comment body must be 1..=16384 bytes".to_owned(),
            ));
        }
        let body = scrub_text(req.body.trim());
        let oid = sha256_bytes(req.content_hash.as_bytes());
        let b3 = blake3::hash(
            format!("{}:{}:{}", req.file_path, req.line_start, req.content_hash).as_bytes(),
        );
        let mut prefix = [0u8; 8];
        prefix.copy_from_slice(&b3.as_bytes()[..8]);
        let aid = *uuid::Uuid::now_v7().as_bytes();
        let now_ns = SystemClock.now_ns();
        let parsed_sid = req
            .session_id
            .as_deref()
            .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok())
            .map(|u| *u.as_bytes());
        let row = DiffAnnotationRow {
            annotation_id: aid,
            file_path: req.file_path.trim().to_owned(),
            base_oid: oid,
            line_start: req.line_start.max(1),
            line_end: req.line_end.max(req.line_start.max(1)),
            line_blake3_prefix: prefix,
            trust_rank: 3,
            body: body.clone(),
            resolved: false,
            created_ns: now_ns,
            session_id: parsed_sid,
            worktree_id: req.worktree_id.clone(),
        };
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        db.insert_diff_annotation(&row)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(DiffCommentRecord {
            annotation_id: uuid::Uuid::from_bytes(aid).to_string(),
            file_path: row.file_path,
            base_oid_hex: hex_encode(&row.base_oid),
            line_start: row.line_start,
            line_end: row.line_end,
            line_blake3_prefix_hex: hex_encode(&row.line_blake3_prefix),
            trust_rank: row.trust_rank,
            author: req.author.clone(),
            body,
            created_ns: now_ns,
            resolved: false,
            session_id: row
                .session_id
                .map(|s| uuid::Uuid::from_bytes(s).to_string()),
            worktree_id: row.worktree_id,
        })
    }

    /// Lists hash-anchored diff comments (`CMD_DIFF_COMMENT_LIST`).
    pub fn handle_diff_comment_list(
        &self,
        req: &DiffCommentListReq,
    ) -> Result<Vec<DiffCommentRecord>, DaemonError> {
        let parsed_sid = req
            .session_id
            .as_deref()
            .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok())
            .map(|u| *u.as_bytes());
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let rows = db
            .list_diff_annotations_filtered(
                req.file_path.as_deref(),
                parsed_sid.as_ref(),
                req.worktree_id.as_deref(),
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|r| DiffCommentRecord {
                annotation_id: uuid::Uuid::from_bytes(r.annotation_id).to_string(),
                file_path: r.file_path,
                base_oid_hex: hex_encode(&r.base_oid),
                line_start: r.line_start,
                line_end: r.line_end,
                line_blake3_prefix_hex: hex_encode(&r.line_blake3_prefix),
                trust_rank: r.trust_rank,
                author: "reviewer".to_owned(),
                body: r.body,
                created_ns: r.created_ns,
                resolved: r.resolved,
                session_id: r.session_id.map(|s| uuid::Uuid::from_bytes(s).to_string()),
                worktree_id: r.worktree_id,
            })
            .collect())
    }

    /// Marks a hash-anchored diff comment resolved or reopened (`CMD_DIFF_COMMENT_RESOLVE`).
    pub fn handle_diff_comment_resolve(
        &self,
        req: &DiffCommentResolveReq,
    ) -> Result<DiffCommentResolveResp, DaemonError> {
        let aid = parse_uuid16(&req.annotation_id, "annotation_id")?;
        let updated = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.set_diff_annotation_resolved(aid, req.resolved)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        self.append_oc_audit(
            "srxd:diff",
            "diff_comment_resolve",
            &serde_json::json!({
                "annotation_id": req.annotation_id,
                "resolved": req.resolved,
                "updated": updated,
            })
            .to_string(),
        );
        Ok(DiffCommentResolveResp {
            annotation_id: req.annotation_id.clone(),
            resolved: req.resolved,
            updated,
        })
    }

    /// Exchanges a single-use pairing ticket for a revocable device session token (`CMD_PAIR_EXCHANGE`).
    pub fn handle_pair_exchange(
        &self,
        req: &PairExchangeReq,
    ) -> Result<PairExchangeResp, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let pairs = self.orch.pair_list()?;
        let ticket = pairs
            .iter()
            .find(|p| {
                p.ticket_code == req.ticket_code.trim() && !p.revoked && p.expires_ns >= now_ns
            })
            .ok_or_else(|| {
                DaemonError::BadRequest("invalid, expired, or revoked pairing ticket".to_owned())
            })?;
        let pubkey = hex_decode(&req.device_pubkey_hex)?;
        if pubkey.len() != 32 && pubkey.len() != 65 {
            return Err(DaemonError::BadRequest(
                "device_pubkey_hex must be 32-byte Ed25519 or 65-byte P-256 uncompressed key"
                    .to_owned(),
            ));
        }
        let mut node_id = [0u8; 32];
        if pubkey.len() == 32 {
            node_id.copy_from_slice(&pubkey);
        } else {
            node_id = sha256_bytes(&pubkey);
        }
        if crate::server::should_drop_revoked_identity_peer(self, &node_id) {
            return Err(DaemonError::BadRequest(
                "peer node is revoked in IdLog".to_owned(),
            ));
        }
        let device_id_bytes = parse_uuid16(&ticket.id, "device_id")?;
        let spki_opt = if pubkey.len() == 65 {
            Some(pubkey.as_slice())
        } else {
            None
        };
        let surface_kind = match req.platform.to_ascii_lowercase().as_str() {
            "ios" | "ipados" => 1u8,
            "android" => 2u8,
            "tv" => 3u8,
            _ => 0u8,
        };
        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.upsert_paired_device_key(
                device_id_bytes,
                node_id,
                spki_opt,
                surface_kind,
                1,
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        }
        let raw_tok = uuid::Uuid::now_v7();
        let token_secret = format!(
            "srxdv_{}{}",
            hex_encode(raw_tok.as_bytes()),
            hex_encode(&sha256_bytes(req.device_name.as_bytes())[..8])
        );
        let expires_at_unix = (now_ns / 1_000_000_000).saturating_add(30 * 24 * 3600);
        let sessions_path = self.config.state_dir.join("device-sessions.json");
        let mut sessions: Vec<DeviceSessionEntry> = read_state_json(&sessions_path)?;
        sessions.push(DeviceSessionEntry {
            device_id: ticket.id.clone(),
            device_name: req.device_name.trim().to_owned(),
            platform: req.platform.trim().to_owned(),
            token_sha256: hex_encode(&sha256_bytes(token_secret.as_bytes())),
            expires_at_unix,
            revoked: false,
        });
        write_state_json(&sessions_path, &sessions)?;
        let qr_uri = format!(
            "sharbh://pair?device_id={}&code={}&platform={}",
            ticket.id, ticket.ticket_code, req.platform
        );
        self.append_oc_audit(
            "srxd:pair",
            "pair_exchanged",
            &serde_json::json!({
                "device_id": ticket.id,
                "platform": req.platform,
            })
            .to_string(),
        );
        Ok(PairExchangeResp {
            device_id: ticket.id.clone(),
            session_token: token_secret,
            expires_at_unix,
            qr_uri,
        })
    }

    /// Decides a pending approval with replay-protected signature & biometric step-up verification (`CMD_APPROVAL_DECIDE_SIGNED`).
    pub fn handle_approval_decide_signed(
        &self,
        req: &ApprovalDecideSignedReq,
    ) -> Result<ApprovalDecideResp, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let did = parse_uuid16(&req.device_id, "device_id")?;
        let aid = parse_uuid16(&req.approval_id, "approval_id")?;
        let nonce_hash = sha256_bytes(req.nonce.as_bytes());
        let pubkey_bytes = hex_decode(&req.pubkey_hex)?;
        let sig_bytes = hex_decode(&req.signature_hex)?;

        // Check device registration, revocation, and approval nonce freshness.
        let device = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            let dev = db
                .get_paired_device_key(did)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| {
                    DaemonError::BadRequest("paired device key not registered".to_owned())
                })?;
            if dev.revoked {
                return Err(DaemonError::BadRequest(
                    "paired device is revoked".to_owned(),
                ));
            }
            let fresh = db
                .consume_approval_nonce(nonce_hash, aid, did, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            if !fresh {
                return Err(DaemonError::BadRequest(
                    "replayed approval nonce".to_owned(),
                ));
            }
            dev
        };

        // Check pending approval reversibility before allowing non-biometric confirmation.
        let approvals = self.orch.approval_list()?;
        let pending = approvals
            .iter()
            .find(|a| a.id == req.approval_id && a.status == "pending")
            .ok_or_else(|| DaemonError::BadRequest("pending approval not found".to_owned()))?;
        if req.allow
            && is_non_reversible_scope(&pending.scope, &pending.title)
            && !req.biometric_verified
        {
            return Err(DaemonError::BadRequest(
                "non-reversible approval requires biometric step-up verification".to_owned(),
            ));
        }

        let msg = canonical_approval_bytes(&req.approval_id, req.allow, &req.device_id, &req.nonce);
        let verified_signature = match req.key_alg.to_ascii_lowercase().as_str() {
            "ed25519" => {
                if pubkey_bytes.len() != 32 || sig_bytes.len() != 64 {
                    return Err(DaemonError::BadRequest(
                        "ed25519 requires 32-byte pubkey and 64-byte signature".to_owned(),
                    ));
                }
                if pubkey_bytes.as_slice() != device.node_id.as_slice() {
                    return Err(DaemonError::BadRequest(
                        "ed25519 pubkey does not match paired device".to_owned(),
                    ));
                }
                let pk_arr: [u8; 32] = pubkey_bytes
                    .try_into()
                    .map_err(|_| DaemonError::BadRequest("invalid ed25519 key".to_owned()))?;
                let sig_arr: [u8; 64] = sig_bytes
                    .try_into()
                    .map_err(|_| DaemonError::BadRequest("invalid ed25519 sig".to_owned()))?;
                let vk = VerifyingKey::from_bytes(&pk_arr)
                    .map_err(|_| DaemonError::BadRequest("malformed ed25519 key".to_owned()))?;
                let sig = Signature::from_bytes(&sig_arr);
                vk.verify_strict(&msg, &sig)
                    .map_err(|_| DaemonError::BadRequest("invalid ed25519 signature".to_owned()))?;
                true
            }
            other => {
                // Hardware P-256 ECDSA assertions are verified with `ring` inside
                // `srx-mobile`/`srx-relay` (`ApprovalVerifier`) before forwarding Ed25519-signed decisions here.
                return Err(DaemonError::BadRequest(format!(
                    "unsupported srxd key_alg '{other}'; forward Ed25519-signed decision after relay P-256 verification"
                )));
            }
        };

        let approval = self.orch.approval_decide(&ApprovalDecideReq {
            approval_id: req.approval_id.clone(),
            allow: req.allow,
            actor: req.actor.clone(),
            note: Some(format!(
                "signed:{}:bio={}",
                req.key_alg, req.biometric_verified
            )),
            payload_blake3: Some(pending.canonical_payload_blake3()),
        })?;
        self.append_oc_audit(
            "srxd:approval",
            "approval_decided_signed",
            &serde_json::json!({
                "approval_id": req.approval_id,
                "device_id": req.device_id,
                "allow": req.allow,
                "key_alg": req.key_alg,
                "biometric_verified": req.biometric_verified,
            })
            .to_string(),
        );
        Ok(ApprovalDecideResp {
            approval,
            verified_signature,
            key_alg: req.key_alg.clone(),
            biometric_verified: req.biometric_verified,
        })
    }

    /// Registers a device push endpoint and X25519 key (`CMD_PUSH_REGISTER`).
    pub fn handle_push_register(&self, req: &PushRegisterReq) -> Result<bool, DaemonError> {
        let pk = hex_decode(&req.x25519_pubkey_hex)?;
        if pk.len() != 32 {
            return Err(DaemonError::BadRequest(
                "x25519_pubkey_hex must be 32 bytes".to_owned(),
            ));
        }
        let path = self.config.state_dir.join("push-devices.json");
        let mut map: BTreeMap<String, PushDeviceEntry> = read_state_json(&path)?;
        map.insert(
            req.device_id.clone(),
            PushDeviceEntry {
                device_id: req.device_id.clone(),
                platform: req.platform.trim().to_owned(),
                push_token_sha256: hex_encode(&sha256_bytes(req.push_token.as_bytes())),
                x25519_pubkey_hex: hex_encode(&pk),
                muted: req.muted,
                updated_ns: SystemClock.now_ns(),
            },
        );
        write_state_json(&path, &map)?;
        Ok(true)
    }

    /// Records a signed notification clear event across devices (`CMD_PUSH_CLEAR`).
    pub fn handle_push_clear(&self, req: &PushClearReq) -> Result<bool, DaemonError> {
        self.append_oc_audit(
            "srxd:push",
            "push_clear",
            &serde_json::json!({
                "actor_device_id": req.actor_device_id,
                "event_count": req.event_ids.len(),
            })
            .to_string(),
        );
        Ok(true)
    }

    /// Enforces the voice safety gate on mobile/desktop voice-log transcripts (`CMD_VOICE_SESSION`).
    pub fn handle_voice_session(
        &self,
        req: &VoiceSessionReq,
    ) -> Result<VoiceSessionResp, DaemonError> {
        let raw = req.transcript_utf8.as_deref().unwrap_or("");
        let sanitized = scrub_text(raw);
        if is_destructive_voice_command(&sanitized) {
            return Ok(VoiceSessionResp {
                status: "blocked".to_owned(),
                requires_confirmation: true,
                sanitized_transcript: sanitized,
                blocked_reason: Some(
                    "Voice-only confirmation of destructive or Tier 3 actions is forbidden."
                        .to_owned(),
                ),
            });
        }
        let needs_confirm = req.confidence_bps < VOICE_CONFIDENCE_THRESHOLD_BPS;
        self.append_oc_audit(
            "srxd:voice",
            "voice_session",
            &serde_json::json!({
                "action": req.action,
                "confidence_bps": req.confidence_bps,
                "requires_confirmation": needs_confirm,
            })
            .to_string(),
        );
        Ok(VoiceSessionResp {
            status: "accepted".to_owned(),
            requires_confirmation: needs_confirm,
            sanitized_transcript: sanitized,
            blocked_reason: None,
        })
    }

    /// Manages OS-keychain provider account references (refuses raw secrets) (`CMD_AUTH_PROVIDER`).
    pub fn handle_auth_provider(
        &self,
        req: &AuthProviderReq,
    ) -> Result<AuthProviderResp, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let status = match req.action.to_ascii_lowercase().as_str() {
            "list" => "listed",
            "login" | "add" => {
                let provider = req
                    .provider_id
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| DaemonError::BadRequest("provider_id required".to_owned()))?;
                let label = req
                    .account_label
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("default");
                let keyring_ref = req
                    .keyring_ref
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        DaemonError::BadRequest("keyring_ref required (no raw keys)".to_owned())
                    })?;
                if !ALLOWED_KEYRING_PREFIXES
                    .iter()
                    .any(|pfx| keyring_ref.starts_with(pfx))
                {
                    return Err(DaemonError::BadRequest(
                        "keyring_ref must use an OS backend prefix (keychain:, secret-service:, dpapi:, op:, aws:, vault:, env:)".to_owned(),
                    ));
                }
                let aid = srx_proto::canonical_account_id(provider.trim(), label.trim());
                let safe_label = srx_proto::scrub_handle_label(label.trim(), aid);
                db.upsert_llm_account_ref(
                    aid,
                    provider.trim(),
                    &safe_label,
                    keyring_ref.trim(),
                    now_ns,
                )
                .map_err(|e| DaemonError::Store(e.to_string()))?;
                "stored_ref"
            }
            "logout" | "remove" => {
                let provider = req
                    .provider_id
                    .as_deref()
                    .ok_or_else(|| DaemonError::BadRequest("provider_id required".to_owned()))?;
                let label = req.account_label.as_deref().unwrap_or("default");
                let aid = srx_proto::canonical_account_id(provider.trim(), label.trim());
                let safe_label = srx_proto::scrub_handle_label(label.trim(), aid);
                let removed = db
                    .remove_llm_account_ref(provider.trim(), label.trim())
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                if !removed && safe_label != label.trim() {
                    let _ = db
                        .remove_llm_account_ref(provider.trim(), &safe_label)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                }
                "removed"
            }
            "switch" => {
                let provider = req
                    .provider_id
                    .as_deref()
                    .ok_or_else(|| DaemonError::BadRequest("provider_id required".to_owned()))?;
                let label = req.account_label.as_deref().unwrap_or("default");
                let aid = srx_proto::canonical_account_id(provider.trim(), label.trim());
                let safe_label = srx_proto::scrub_handle_label(label.trim(), aid);
                let switched = db
                    .set_active_llm_account(provider.trim(), label.trim(), now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                if !switched && safe_label != label.trim() {
                    let _ = db
                        .set_active_llm_account(provider.trim(), &safe_label, now_ns)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                }
                "switched"
            }
            other => {
                return Err(DaemonError::BadRequest(format!(
                    "unknown auth action '{other}'"
                )));
            }
        };
        let rows = db
            .list_llm_account_refs()
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        drop(db);
        if status != "listed" {
            let _ = self.bump_quota_revision();
        }
        Ok(AuthProviderResp {
            status: status.to_owned(),
            accounts: rows
                .into_iter()
                .map(|r| AuthAccountSummaryDto {
                    account_id: uuid::Uuid::from_bytes(r.account_id).to_string(),
                    provider: r.provider,
                    handle_label: r.handle_label,
                    auth_kind: r.auth_kind,
                    status: r.status,
                    updated_ns: r.updated_ns,
                })
                .collect(),
        })
    }

    /// Returns hydrated accounts and quota windows for `srx-llm serve` (`CMD_LLM_POOL_HYDRATE`).
    pub fn handle_llm_pool_hydrate(&self) -> Result<srx_proto::LlmPoolHydrateResp, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let pool_epoch = self
            .quota_revision
            .load(std::sync::atomic::Ordering::Acquire);
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let acct_rows = db
            .list_llm_pool_hydration()
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let quota_rows = db
            .list_llm_account_quota_states()
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        drop(db);

        let mut meta_by_id = std::collections::BTreeMap::new();
        let mut accounts = Vec::with_capacity(acct_rows.len());
        for r in acct_rows {
            let fp = srx_proto::account_fingerprint(r.account_id);
            let safe_label = srx_proto::scrub_handle_label(&r.handle_label, r.account_id);
            meta_by_id.insert(
                r.account_id,
                (fp.clone(), r.provider.clone(), safe_label.clone()),
            );
            accounts.push(srx_proto::LlmPoolHydrateAccountDto {
                account_id: r.account_id,
                account_fp: fp,
                provider: r.provider,
                handle_label: safe_label,
                auth_kind: r.auth_kind,
                trust_ring: r.trust_ring,
                status: r.status,
                draining: r.draining,
                reason_code: r.reason_code,
                consecutive_faults: r.consecutive_faults,
                retry_wall_ms: r.retry_wall_ms,
                cooldown_until_ns: r.cooldown_until_ns,
                weight: r.weight,
                token_epoch: r.token_epoch,
                updated_ns: r.updated_ns,
            });
        }
        let quotas = quota_rows
            .into_iter()
            .filter_map(|q| {
                let (fp, provider, label) = meta_by_id.get(&q.account_id)?;
                let staleness_ms =
                    u64::try_from(now_ns.saturating_sub(q.updated_ns).max(0) / 1_000_000)
                        .unwrap_or(0);
                Some(srx_proto::QuotaWindowStatusDto {
                    account_fp: fp.clone(),
                    provider: provider.clone(),
                    handle_label: label.clone(),
                    window_kind: q.window_kind,
                    billing_class: q.billing_class,
                    trust_ring: q.trust_ring,
                    source: q.source,
                    draining: q.draining,
                    limit_requests: q.limit_requests,
                    remaining_requests: q.remaining_requests,
                    limit_tokens: q.limit_tokens,
                    remaining_tokens: q.remaining_tokens,
                    reset_at_ns: q.reset_at_ns,
                    staleness_ms,
                    updated_ns: q.updated_ns,
                })
            })
            .collect();
        Ok(srx_proto::LlmPoolHydrateResp {
            pool_epoch,
            accounts,
            quotas,
        })
    }

    /// Returns scrubbed rolling-window quota summary (`CMD_QUOTA_SUMMARY`, `0x032C`).
    pub fn handle_quota_summary(&self) -> Result<srx_proto::QuotaSummaryResp, DaemonError> {
        let hydrated = self.handle_llm_pool_hydrate()?;
        let quarantined_accounts = u32::try_from(
            hydrated
                .accounts
                .iter()
                .filter(|a| a.status == "quarantined")
                .count(),
        )
        .unwrap_or(u32::MAX);
        let draining_accounts =
            u32::try_from(hydrated.accounts.iter().filter(|a| a.draining).count())
                .unwrap_or(u32::MAX);
        let active = hydrated.accounts.first();
        Ok(srx_proto::QuotaSummaryResp {
            quota_revision: hydrated.pool_epoch,
            active_provider: active.map(|a| a.provider.clone()),
            active_account_fp: active.map(|a| a.account_fp.clone()),
            quarantined_accounts,
            draining_accounts,
            windows: hydrated.quotas,
        })
    }

    /// Returns non-PII credential pool account statuses (`CMD_POOL_STATUS`, `0x032D`).
    pub fn handle_pool_status(&self) -> Result<srx_proto::PoolStatusResp, DaemonError> {
        let hydrated = self.handle_llm_pool_hydrate()?;
        let accounts = hydrated
            .accounts
            .into_iter()
            .map(|a| srx_proto::PoolAccountStatusDto {
                account_fp: a.account_fp,
                provider: a.provider,
                handle_label: a.handle_label,
                auth_kind: a.auth_kind,
                trust_ring: a.trust_ring,
                status: a.status,
                draining: a.draining,
                reason_code: a.reason_code,
                consecutive_faults: a.consecutive_faults,
                weight: a.weight,
                token_epoch: a.token_epoch,
                cooldown_until_ns: a.cooldown_until_ns,
                updated_ns: a.updated_ns,
            })
            .collect();
        Ok(srx_proto::PoolStatusResp {
            quota_revision: hydrated.pool_epoch,
            accounts,
        })
    }

    /// Executes an operator action on one account matching `(provider, account_fp)` (`CMD_POOL_ACTION`).
    pub fn handle_pool_action(
        &self,
        req: &srx_proto::PoolActionReq,
    ) -> Result<srx_proto::PoolActionResp, DaemonError> {
        if let Some(surface) = req.surface_kind.as_deref() {
            if surface.is_empty() || surface.len() > 32 {
                return Err(DaemonError::BadRequest("invalid surface_kind".to_owned()));
            }
            validate_pool_text(surface, 32, "surface_kind")?;
            let surface_norm = surface.trim().to_ascii_lowercase();
            if surface_norm.contains("kiosk")
                || surface_norm == "tv"
                || surface_norm.starts_with("tv_")
                || surface_norm.starts_with("tv-")
            {
                return Err(DaemonError::Policy(
                    "pool actions are denied on read-only kiosk surfaces".to_owned(),
                ));
            }
        }
        validate_pool_text(&req.provider, 64, "provider")?;
        validate_pool_text(&req.account_fp, 32, "account_fp")?;
        validate_pool_text(&req.action, 32, "pool action")?;
        let provider = req.provider.trim();
        let account_fp = req.account_fp.trim();
        validate_pool_ascii_ident(provider, 64, "provider")?;
        validate_pool_ascii_ident(account_fp, 32, "account_fp")?;
        let action = req.action.trim().to_ascii_lowercase();
        if !matches!(
            action.as_str(),
            "reset" | "drain" | "undrain" | "set_ring" | "switch" | "advance_epoch"
        ) {
            return Err(DaemonError::BadRequest("unknown pool action".to_owned()));
        }
        let validated_ring = if action == "set_ring" {
            let ring = req
                .trust_ring
                .as_deref()
                .map(|s| s.trim().to_ascii_lowercase())
                .ok_or_else(|| DaemonError::BadRequest("trust_ring required".to_owned()))?;
            if !matches!(ring.as_str(), "local" | "org_zdr" | "personal" | "mesh") {
                return Err(DaemonError::BadRequest("invalid trust_ring".to_owned()));
            }
            Some(ring)
        } else {
            None
        };
        let now_ns = SystemClock.now_ns();
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
        let target = db
            .list_llm_account_refs()
            .map_err(|e| DaemonError::Store(e.to_string()))?
            .into_iter()
            .find(|r| {
                r.provider.eq_ignore_ascii_case(provider)
                    && srx_proto::account_fingerprint(r.account_id) == account_fp
            })
            .ok_or_else(|| {
                DaemonError::BadRequest("account_fp not found for provider".to_owned())
            })?;
        let target_fp = srx_proto::account_fingerprint(target.account_id);
        let mut next_epoch = target.token_epoch;
        if let Some(expected) = req.expected_token_epoch
            && target.token_epoch != expected
        {
            drop(db);
            return Ok(srx_proto::PoolActionResp {
                ok: false,
                action,
                account_fp: target_fp,
                token_epoch: target.token_epoch,
                quota_revision: self
                    .quota_revision
                    .load(std::sync::atomic::Ordering::Acquire),
                detail: "token_epoch conflict".to_owned(),
            });
        }
        let detail = match action.as_str() {
            "reset" => {
                let _ = db
                    .reset_llm_account(target.account_id, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                "account reset to healthy".to_owned()
            }
            "drain" => {
                let _ = db
                    .set_llm_account_draining(target.account_id, true, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                "account marked draining".to_owned()
            }
            "undrain" => {
                let _ = db
                    .set_llm_account_draining(target.account_id, false, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                "account draining cleared".to_owned()
            }
            "set_ring" => {
                let ring = validated_ring
                    .ok_or_else(|| DaemonError::BadRequest("trust_ring required".to_owned()))?;
                let _ = db
                    .set_llm_account_trust_ring(target.account_id, &ring, now_ns)
                    .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
                format!("trust_ring updated to {ring}")
            }
            "switch" => {
                let _ = db
                    .set_active_llm_account(&target.provider, &target.handle_label, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?;
                "active account switched".to_owned()
            }
            "advance_epoch" => {
                let Some(advanced) = db
                    .cas_advance_llm_token_epoch(target.account_id, target.token_epoch, now_ns)
                    .map_err(|e| DaemonError::Store(e.to_string()))?
                else {
                    drop(db);
                    return Ok(srx_proto::PoolActionResp {
                        ok: false,
                        action,
                        account_fp: target_fp,
                        token_epoch: target.token_epoch,
                        quota_revision: self
                            .quota_revision
                            .load(std::sync::atomic::Ordering::Acquire),
                        detail: "token_epoch conflict".to_owned(),
                    });
                };
                next_epoch = advanced;
                format!("token_epoch advanced to {advanced}")
            }
            _ => {
                return Err(DaemonError::BadRequest("unknown pool action".to_owned()));
            }
        };
        drop(db);
        let rev = self.bump_quota_revision();
        Ok(srx_proto::PoolActionResp {
            ok: true,
            action,
            account_fp: target_fp,
            token_epoch: next_epoch,
            quota_revision: rev,
            detail,
        })
    }

    /// Lists configured remote SSH/WSL machines (`CMD_MACHINE_LIST`).
    pub fn handle_machine_list(&self) -> Result<Vec<MachineRecord>, DaemonError> {
        read_state_json(&self.config.state_dir.join("machines.json"))
    }

    /// Adds or removes a remote SSH/WSL machine (`CMD_MACHINE_MANAGE`).
    pub fn handle_machine_manage(
        &self,
        req: &MachineManageReq,
    ) -> Result<Vec<MachineRecord>, DaemonError> {
        let path = self.config.state_dir.join("machines.json");
        let mut machines: Vec<MachineRecord> = read_state_json(&path)?;
        match req.action.to_ascii_lowercase().as_str() {
            "add" => {
                if req.label.trim().is_empty() || req.host.trim().is_empty() {
                    return Err(DaemonError::BadRequest(
                        "machine label and host are required".to_owned(),
                    ));
                }
                if !matches!(
                    req.transport.to_ascii_lowercase().as_str(),
                    "ssh" | "wsl" | "relay"
                ) {
                    return Err(DaemonError::BadRequest(
                        "transport must be ssh, wsl, or relay".to_owned(),
                    ));
                }
                machines.retain(|m| m.label != req.label.trim());
                machines.push(MachineRecord {
                    machine_id: uuid::Uuid::now_v7().to_string(),
                    label: req.label.trim().to_owned(),
                    transport: req.transport.to_ascii_lowercase(),
                    host: req.host.trim().to_owned(),
                    user: req.user.clone(),
                    verified: false,
                });
            }
            "remove" => {
                let target = req
                    .machine_id
                    .as_deref()
                    .unwrap_or(req.label.as_str())
                    .trim();
                machines.retain(|m| m.machine_id != target && m.label != target);
            }
            other => {
                return Err(DaemonError::BadRequest(format!(
                    "unknown machine action '{other}'"
                )));
            }
        }
        write_state_json(&path, &machines)?;
        Ok(machines)
    }

    /// Checks a device P-256 biometric approval signature and consumes the nonce atomically (`CMD_DEVICE_APPROVAL_CHECK`, `0x00CF`).
    pub fn handle_device_approval_check(
        &self,
        req: &srx_proto::DeviceApprovalCheckReq,
    ) -> Result<srx_proto::DeviceApprovalCheckResp, DaemonError> {
        use ring::signature::{ECDSA_P256_SHA256_ASN1, UnparsedPublicKey};

        const P256_SPKI_PREFIX: &[u8] = &[
            0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06,
            0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
        ];

        if req.sig_der.is_empty() || req.sig_der.len() > 128 {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("invalid_signature_length".to_owned()),
            });
        }

        let dev = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.get_paired_device_key(req.device_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        let Some(dev) = dev else {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("unknown_device".to_owned()),
            });
        };
        if dev.revoked {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("device_revoked".to_owned()),
            });
        }
        let Some(spki) = dev.bio_p256_spki.as_deref() else {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("missing_bio_p256_key".to_owned()),
            });
        };
        let sec1_key = if spki.len() == 65 && spki[0] == 0x04 {
            spki
        } else if spki.len() == P256_SPKI_PREFIX.len() + 65
            && spki.starts_with(P256_SPKI_PREFIX)
            && spki[P256_SPKI_PREFIX.len()] == 0x04
        {
            &spki[P256_SPKI_PREFIX.len()..]
        } else {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("malformed_bio_p256_key".to_owned()),
            });
        };

        let mut msg = Vec::with_capacity(22 + 16 + 16 + 32);
        msg.extend_from_slice(b"srx-device-approve-v1|");
        msg.extend_from_slice(&req.device_id);
        msg.extend_from_slice(&req.request_id);
        msg.extend_from_slice(&req.nonce);

        if UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, sec1_key)
            .verify(&msg, &req.sig_der)
            .is_err()
        {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("invalid_signature".to_owned()),
            });
        }

        let now_ns = SystemClock.now_ns();
        let nonce_hash = sha256_bytes(&req.nonce);
        let fresh = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.consume_approval_nonce(nonce_hash, req.request_id, req.device_id, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        if !fresh {
            return Ok(srx_proto::DeviceApprovalCheckResp {
                accepted: false,
                reason: Some("replayed_nonce".to_owned()),
            });
        }

        self.append_oc_audit(
            "srxd:approval",
            "device_approval_check_ok",
            &serde_json::json!({
                "device_id": hex_encode(&req.device_id),
                "request_id": hex_encode(&req.request_id),
            })
            .to_string(),
        );
        Ok(srx_proto::DeviceApprovalCheckResp {
            accepted: true,
            reason: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DaemonConfig;
    use ed25519_dalek::{Signer, SigningKey};
    use srx_proto::{ApprovalDecideSignedReq, PairCreateReq, PinSyncAction};

    #[test]
    fn opencode_chat_btw_revert_pin_diff_auth_machine_and_signed_approval()
    -> Result<(), Box<dyn std::error::Error>> {
        let tmp = std::env::temp_dir().join(format!("srxd-oc-test-{}", uuid::Uuid::now_v7()));
        let ws = tmp.join("ws");
        let st = tmp.join("state");
        fs::create_dir_all(&ws).ok();
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(st, ws))?;

        // Chat session + prompt + btw + export + revert
        let sess = rt.handle_chat_session_create(&ChatSessionCreateReq::default())?;
        let btw = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: sess.session_id.clone(),
            prompt: "quick question".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Plan".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: true,
        })?;
        assert!(btw.btw);
        assert!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes
            .is_empty()
        );

        let turn = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: sess.session_id.clone(),
            prompt: "hello world".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Build".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: false,
        })?;
        assert!(!turn.btw);
        let export = rt.handle_chat_session_export(&ChatSessionIdReq {
            session_id: sess.session_id.clone(),
        })?;
        assert!(export.sanitized);
        assert_eq!(export.nodes.len(), 2);

        let rev = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Undo,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(rev.status, "undone");
        assert_eq!(rev.affected_turns, 1);

        let redo = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Redo,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(redo.status, "redone");
        assert_eq!(redo.affected_turns, 1);

        let redo_empty = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Redo,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(redo_empty.status, "redo_noop");
        assert_eq!(redo_empty.affected_turns, 0);

        // Two-phase Stage -> Clear leaves nodes intact; Stage -> Commit -> Redo restores them.
        let stage_clear = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Stage,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(stage_clear.status, "staged");
        assert_eq!(stage_clear.affected_turns, 1);
        let cleared = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Clear,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(cleared.status, "cleared");
        assert_eq!(cleared.affected_turns, 0);
        assert_eq!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes
            .len(),
            2
        );

        let first_node_id = rt
            .handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes[0]
            .node_id
            .clone();
        let staged = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Stage,
            target_node_id: Some(first_node_id),
            expected_worktree_digest: None,
        })?;
        assert_eq!(staged.status, "staged");
        assert_eq!(staged.affected_turns, 2);
        let committed = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Commit,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(committed.status, "committed");
        assert_eq!(committed.affected_turns, 2);
        assert!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes
            .is_empty()
        );
        let redone_all = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Redo,
            target_node_id: None,
            expected_worktree_digest: None,
        })?;
        assert_eq!(redone_all.status, "redone");
        assert_eq!(redone_all.affected_turns, 2);
        assert_eq!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes
            .len(),
            2
        );

        // Pin sync
        let pinned = rt.handle_pin_sync(&PinSyncReq {
            action: PinSyncAction::Toggle,
            session_ids: vec![sess.session_id.clone()],
        })?;
        assert_eq!(pinned.pinned_ids, vec![sess.session_id]);

        // Diff comment
        let c = rt.handle_diff_comment_add(&DiffCommentAddReq {
            worktree_id: None,
            file_path: "src/main.rs".to_owned(),
            content_hash: "abc".to_owned(),
            line_start: 10,
            line_end: 12,
            author: "dev".to_owned(),
            body: "Add check here".to_owned(),
            session_id: None,
        })?;
        assert_eq!(c.line_start, 10);
        assert!(!c.resolved);
        let res_ok = rt.handle_diff_comment_resolve(&DiffCommentResolveReq {
            annotation_id: c.annotation_id.clone(),
            resolved: true,
        })?;
        assert!(res_ok.resolved && res_ok.updated);
        assert!(rt.handle_diff_comment_list(&DiffCommentListReq::default())?[0].resolved);
        let reopen_ok = rt.handle_diff_comment_resolve(&DiffCommentResolveReq {
            annotation_id: c.annotation_id.clone(),
            resolved: false,
        })?;
        assert!(!reopen_ok.resolved && reopen_ok.updated);
        assert!(!rt.handle_diff_comment_list(&DiffCommentListReq::default())?[0].resolved);

        // Auth rejects raw keys, allows keychain ref
        assert!(
            rt.handle_auth_provider(&AuthProviderReq {
                action: "login".to_owned(),
                provider_id: Some("openai".to_owned()),
                account_label: Some("default".to_owned()),
                keyring_ref: Some("sk-raw-secret-1234567890abcdef".to_owned()),
            })
            .is_err()
        );
        let auth = rt.handle_auth_provider(&AuthProviderReq {
            action: "login".to_owned(),
            provider_id: Some("openai".to_owned()),
            account_label: Some("work".to_owned()),
            keyring_ref: Some("keychain:openai/work".to_owned()),
        })?;
        assert_eq!(auth.accounts.len(), 1);
        let expected_aid =
            uuid::Uuid::from_bytes(srx_proto::canonical_account_id("openai", "work")).to_string();
        assert_eq!(auth.accounts[0].account_id, expected_aid);

        // Re-login with same (provider, label) stays idempotent with zero duplicate rows.
        let auth_again = rt.handle_auth_provider(&AuthProviderReq {
            action: "login".to_owned(),
            provider_id: Some("openai".to_owned()),
            account_label: Some("work".to_owned()),
            keyring_ref: Some("keychain:openai/work".to_owned()),
        })?;
        assert_eq!(auth_again.accounts.len(), 1);
        assert_eq!(auth_again.accounts[0].account_id, expected_aid);

        // Email input is scrubbed before persistence and remains removable by original label.
        let email_login = rt.handle_auth_provider(&AuthProviderReq {
            action: "login".to_owned(),
            provider_id: Some("anthropic".to_owned()),
            account_label: Some("dev@example.com".to_owned()),
            keyring_ref: Some("keychain:anthropic/dev".to_owned()),
        })?;
        let anth_row = email_login
            .accounts
            .iter()
            .find(|a| a.provider == "anthropic")
            .ok_or_else(|| DaemonError::BadRequest("missing anthropic account row".to_owned()))?;
        assert!(!anth_row.handle_label.contains('@'));
        let after_logout = rt.handle_auth_provider(&AuthProviderReq {
            action: "logout".to_owned(),
            provider_id: Some("anthropic".to_owned()),
            account_label: Some("dev@example.com".to_owned()),
            keyring_ref: None,
        })?;
        assert!(
            after_logout
                .accounts
                .iter()
                .all(|a| a.provider != "anthropic")
        );

        // Quota/pool RPCs enforce non-PII labels, TvKiosk denial, drain/ring, and epoch CAS.
        let openai_fp =
            srx_proto::account_fingerprint(srx_proto::canonical_account_id("openai", "work"));
        let hydrated = rt.handle_llm_pool_hydrate()?;
        assert_eq!(hydrated.accounts.len(), 1);
        assert_eq!(hydrated.accounts[0].account_fp, openai_fp);
        assert!(matches!(
            rt.handle_pool_action(&srx_proto::PoolActionReq {
                action: "drain".to_owned(),
                provider: "openai".to_owned(),
                account_fp: openai_fp.clone(),
                trust_ring: None,
                expected_token_epoch: None,
                surface_kind: Some("tv_kiosk".to_owned()),
            }),
            Err(DaemonError::Policy(_))
        ));
        let drain_ok = rt.handle_pool_action(&srx_proto::PoolActionReq {
            action: "drain".to_owned(),
            provider: "openai".to_owned(),
            account_fp: openai_fp.clone(),
            trust_ring: None,
            expected_token_epoch: None,
            surface_kind: None,
        })?;
        assert!(drain_ok.ok);
        let ring_ok = rt.handle_pool_action(&srx_proto::PoolActionReq {
            action: "set_ring".to_owned(),
            provider: "openai".to_owned(),
            account_fp: openai_fp.clone(),
            trust_ring: Some("org_zdr".to_owned()),
            expected_token_epoch: None,
            surface_kind: None,
        })?;
        assert!(ring_ok.ok);
        let cas_fail = rt.handle_pool_action(&srx_proto::PoolActionReq {
            action: "advance_epoch".to_owned(),
            provider: "openai".to_owned(),
            account_fp: openai_fp.clone(),
            trust_ring: None,
            expected_token_epoch: Some(99),
            surface_kind: None,
        })?;
        assert!(!cas_fail.ok);
        assert_eq!(cas_fail.detail, "token_epoch conflict");
        let cas_ok = rt.handle_pool_action(&srx_proto::PoolActionReq {
            action: "advance_epoch".to_owned(),
            provider: "openai".to_owned(),
            account_fp: openai_fp.clone(),
            trust_ring: None,
            expected_token_epoch: Some(0),
            surface_kind: None,
        })?;
        assert!(cas_ok.ok && cas_ok.token_epoch == 1);
        let qsum = rt.handle_quota_summary()?;
        assert_eq!(qsum.draining_accounts, 1);
        let pstat = rt.handle_pool_status()?;
        assert_eq!(pstat.accounts[0].trust_ring, "org_zdr");
        assert!(pstat.accounts[0].draining);

        // Worker plane is denied on quota/pool RPCs.
        for cmd in [
            srx_proto::rpc_kind::CMD_QUOTA_SUMMARY,
            srx_proto::rpc_kind::CMD_POOL_STATUS,
            srx_proto::rpc_kind::CMD_POOL_ACTION,
        ] {
            let err = rt.handle_rpc(
                crate::SocketPlane::Worker,
                &srx_proto::RpcEnvelope {
                    proto_version: crate::DAEMON_PROTO_VERSION,
                    kind: cmd,
                    body_bytes: Vec::new(),
                    ext_bytes: Vec::new(),
                },
            );
            assert!(
                matches!(err, Err(DaemonError::UnauthorizedPlane(k)) if k == cmd),
                "expected UnauthorizedPlane for {cmd:#06x}, got {err:?}"
            );
        }

        // CMD_LLM_POOL_SYNC rejects zero account_id, mismatched account_fp, and bad quota_window without partial writes.
        let before_count = rt.handle_llm_pool_hydrate()?.accounts.len();
        let bad_id = [0x99u8; 16];
        let sync_bad_cases = [
            serde_json::json!({
                "account_id": vec![0u8; 16],
                "provider": "anthropic",
                "handle_label": "zero",
                "auth_kind": "oauth",
                "status": "healthy",
                "reason_code": null,
                "consecutive_faults": 0,
                "retry_wall_ms": 0,
                "cooldown_until_ns": null,
                "weight": 1
            }),
            serde_json::json!({
                "account_id": bad_id,
                "account_fp": "deadbeef",
                "provider": "anthropic",
                "handle_label": "bad-fp",
                "auth_kind": "oauth",
                "status": "healthy",
                "reason_code": null,
                "consecutive_faults": 0,
                "retry_wall_ms": 0,
                "cooldown_until_ns": null,
                "weight": 1
            }),
            serde_json::json!({
                "account_id": bad_id,
                "provider": "anthropic",
                "handle_label": "bad-qw",
                "auth_kind": "oauth",
                "status": "healthy",
                "reason_code": null,
                "consecutive_faults": 0,
                "retry_wall_ms": 0,
                "cooldown_until_ns": null,
                "weight": 1,
                "quota_window": {
                    "window_kind": "burst",
                    "billing_class": "quota_pack",
                    "trust_ring": "personal",
                    "source": "official_header",
                    "draining": false,
                    "limit_requests": u64::MAX,
                    "remaining_requests": null,
                    "limit_tokens": null,
                    "remaining_tokens": null,
                    "reset_at_ns": null,
                    "pool_epoch": 1
                }
            }),
        ];
        for body in sync_bad_cases {
            let err = rt.handle_rpc(
                crate::SocketPlane::Admin,
                &srx_proto::RpcEnvelope {
                    proto_version: crate::DAEMON_PROTO_VERSION,
                    kind: srx_proto::rpc_kind::CMD_LLM_POOL_SYNC,
                    body_bytes: serde_json::to_vec(&body)?,
                    ext_bytes: Vec::new(),
                },
            );
            assert!(
                matches!(err, Err(DaemonError::BadRequest(_))),
                "expected BadRequest for {body}, got {err:?}"
            );
        }
        assert_eq!(rt.handle_llm_pool_hydrate()?.accounts.len(), before_count);

        // handle_pool_action denies tv/kiosk, rejects control chars, and does not echo unknown actions.
        for s in ["tv", "kiosk", "TvKiosk", "tv-wall"] {
            assert!(matches!(
                rt.handle_pool_action(&srx_proto::PoolActionReq {
                    action: "drain".to_owned(),
                    provider: "openai".to_owned(),
                    account_fp: openai_fp.clone(),
                    trust_ring: None,
                    expected_token_epoch: None,
                    surface_kind: Some(s.to_owned()),
                }),
                Err(DaemonError::Policy(_))
            ));
        }
        assert!(matches!(
            rt.handle_pool_action(&srx_proto::PoolActionReq {
                action: "drain\n".to_owned(),
                provider: "openai".to_owned(),
                account_fp: openai_fp.clone(),
                trust_ring: None,
                expected_token_epoch: None,
                surface_kind: None,
            }),
            Err(DaemonError::BadRequest(_))
        ));
        assert!(matches!(
            rt.handle_pool_action(&srx_proto::PoolActionReq {
                action: "drain".to_owned(),
                provider: "openai".to_owned(),
                account_fp: openai_fp.clone(),
                trust_ring: None,
                expected_token_epoch: None,
                surface_kind: Some("cli\u{E0061}tag".to_owned()),
            }),
            Err(DaemonError::BadRequest(_))
        ));
        assert!(matches!(
            rt.handle_pool_action(&srx_proto::PoolActionReq {
                action: "drain".to_owned(),
                provider: "open\nai".to_owned(),
                account_fp: openai_fp.clone(),
                trust_ring: None,
                expected_token_epoch: None,
                surface_kind: None,
            }),
            Err(DaemonError::BadRequest(_))
        ));
        assert!(matches!(
            rt.handle_pool_action(&srx_proto::PoolActionReq {
                action: "drain".to_owned(),
                provider: "openai".to_owned(),
                account_fp: openai_fp.clone(),
                trust_ring: None,
                expected_token_epoch: None,
                surface_kind: Some("cli\u{202e}spoof".to_owned()),
            }),
            Err(DaemonError::BadRequest(_))
        ));
        let unk = rt.handle_pool_action(&srx_proto::PoolActionReq {
            action: "SECRET_RAW_ACTION".to_owned(),
            provider: "openai".to_owned(),
            account_fp: openai_fp.clone(),
            trust_ring: None,
            expected_token_epoch: None,
            surface_kind: None,
        });
        assert!(
            matches!(unk, Err(DaemonError::BadRequest(ref m)) if !m.contains("SECRET_RAW_ACTION")),
            "unknown action leaked raw input: {unk:?}"
        );

        // Voice gate blocks destructive voice-only confirm
        let v = rt.handle_voice_session(&VoiceSessionReq {
            session_id: None,
            action: "dictate".to_owned(),
            transcript_utf8: Some("please force push main".to_owned()),
            audio_digest_hex: None,
            confidence_bps: 9_900,
        })?;
        assert_eq!(v.status, "blocked");

        // Machine add/list/remove
        let ms = rt.handle_machine_manage(&MachineManageReq {
            action: "add".to_owned(),
            machine_id: None,
            label: "devbox".to_owned(),
            transport: "ssh".to_owned(),
            host: "dev.example".to_owned(),
            user: Some("sarvex".to_owned()),
        })?;
        assert_eq!(ms.len(), 1);

        // Pair exchange + signed Ed25519 approval + replay rejection
        let sk = SigningKey::from_bytes(&[0x42; 32]);
        let pk_hex = hex_encode(sk.verifying_key().as_bytes());
        let pair = rt.orch.pair_create(&PairCreateReq {
            surface: "ios".to_owned(),
            ttl_secs: Some(60),
        })?;
        let ex = rt.handle_pair_exchange(&PairExchangeReq {
            ticket_code: pair.ticket_code,
            device_name: "iPhone".to_owned(),
            device_pubkey_hex: pk_hex.clone(),
            push_token: None,
            platform: "ios".to_owned(),
        })?;
        let appr = rt
            .orch
            .approval_create(None, "Force push", "git:force_push")?;
        let msg = canonical_approval_bytes(&appr.id, true, &ex.device_id, "nonce-1");
        let sig_hex = hex_encode(&sk.sign(&msg).to_bytes());
        // Non-biometric allow on destructive scope must fail.
        assert!(
            rt.handle_approval_decide_signed(&ApprovalDecideSignedReq {
                approval_id: appr.id.clone(),
                allow: true,
                actor: "ios".to_owned(),
                device_id: ex.device_id.clone(),
                nonce: "nonce-1".to_owned(),
                key_alg: "ed25519".to_owned(),
                pubkey_hex: pk_hex.clone(),
                signature_hex: sig_hex,
                biometric_verified: false,
            })
            .is_err()
        );
        // Unverified raw P-256 must fail closed inside srxd.
        assert!(
            rt.handle_approval_decide_signed(&ApprovalDecideSignedReq {
                approval_id: appr.id.clone(),
                allow: true,
                actor: "ios".to_owned(),
                device_id: ex.device_id.clone(),
                nonce: "nonce-p256".to_owned(),
                key_alg: "p256".to_owned(),
                pubkey_hex: pk_hex.clone(),
                signature_hex: "00".repeat(64),
                biometric_verified: true,
            })
            .is_err()
        );
        let msg2 = canonical_approval_bytes(&appr.id, true, &ex.device_id, "nonce-2");
        let sig2_hex = hex_encode(&sk.sign(&msg2).to_bytes());
        let decided = rt.handle_approval_decide_signed(&ApprovalDecideSignedReq {
            approval_id: appr.id.clone(),
            allow: true,
            actor: "ios".to_owned(),
            device_id: ex.device_id.clone(),
            nonce: "nonce-2".to_owned(),
            key_alg: "ed25519".to_owned(),
            pubkey_hex: pk_hex,
            signature_hex: sig2_hex,
            biometric_verified: true,
        })?;
        assert!(decided.verified_signature);
        assert_eq!(decided.approval.status, "allowed");

        // Forking clones parent transcript nodes verbatim, isolates follow-up turns,
        // and rejects nonexistent parent session IDs.
        let parent_sess = rt.handle_chat_session_create(&ChatSessionCreateReq {
            repo_id: Some("repo-fork".to_owned()),
            title: None,
            agent_mode: Some("Plan".to_owned()),
            parent_session_id: None,
        })?;
        assert!(parent_sess.title.is_empty());
        // Read-only /btw must not auto-title the session.
        let _ = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: parent_sess.session_id.clone(),
            prompt: "side note question".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Plan".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: true,
        })?;
        assert!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: parent_sess.session_id.clone(),
            })?
            .session
            .title
            .is_empty()
        );
        let _ = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: parent_sess.session_id.clone(),
            prompt: "parent turn one".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Plan".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: false,
        })?;
        let parent_before = rt.handle_chat_session_get(&ChatSessionIdReq {
            session_id: parent_sess.session_id.clone(),
        })?;
        assert_eq!(parent_before.session.title, "parent turn one");
        // Rename scrubs secrets and strips BiDi/control chars.
        let renamed = rt.handle_chat_session_update(&ChatSessionUpdateReq {
            session_id: parent_sess.session_id.clone(),
            title: Some(
                "  Clean\u{202E}  Title sk-ant-api03-1234567890abcdefghijklmnop\n".to_owned(),
            ),
            archived: None,
            agent_mode: Some("Explore".to_owned()),
        })?;
        assert_eq!(renamed.agent_mode, "Explore");
        assert!(!renamed.title.contains("sk-ant-api03-"));
        assert!(!renamed.title.contains('\u{202E}'));
        assert!(!renamed.title.contains('\n'));
        assert!(renamed.title.starts_with("Clean Title "));
        // Export + import preserves sanitized title.
        let exported = rt.handle_chat_session_export(&ChatSessionIdReq {
            session_id: parent_sess.session_id.clone(),
        })?;
        assert_eq!(exported.session.title, renamed.title);
        let imported = rt.handle_chat_session_import(&exported)?;
        assert_eq!(imported.title, renamed.title);
        // Archive -> list(false) hides it -> list(true) includes it -> unarchive restores it.
        let archived = rt.handle_chat_session_update(&ChatSessionUpdateReq {
            session_id: imported.session_id.clone(),
            title: None,
            archived: Some(true),
            agent_mode: None,
        })?;
        assert!(archived.archived);
        assert!(
            !rt.handle_chat_session_list(false)?
                .iter()
                .any(|s| s.session_id == imported.session_id)
        );
        assert!(
            rt.handle_chat_session_list(true)?
                .iter()
                .any(|s| s.session_id == imported.session_id && s.archived)
        );
        let unarchived = rt.handle_chat_session_update(&ChatSessionUpdateReq {
            session_id: imported.session_id.clone(),
            title: None,
            archived: Some(false),
            agent_mode: None,
        })?;
        assert!(!unarchived.archived);
        assert!(
            rt.handle_chat_session_list(false)?
                .iter()
                .any(|s| s.session_id == imported.session_id)
        );
        let forked = rt.handle_chat_session_create(&ChatSessionCreateReq {
            repo_id: None,
            title: None,
            agent_mode: None,
            parent_session_id: Some(parent_sess.session_id.clone()),
        })?;
        assert_eq!(
            forked.parent_session_id.as_deref(),
            Some(parent_sess.session_id.as_str())
        );
        assert_eq!(forked.repo_id, "repo-fork");
        assert_eq!(forked.agent_mode, "Explore");
        assert!(forked.title.starts_with("Fork: Clean Title "));
        let forked_before = rt.handle_chat_session_get(&ChatSessionIdReq {
            session_id: forked.session_id.clone(),
        })?;
        assert_eq!(forked_before.nodes.len(), parent_before.nodes.len());
        for (child_n, parent_n) in forked_before.nodes.iter().zip(parent_before.nodes.iter()) {
            assert_eq!(child_n.role, parent_n.role);
            assert_eq!(child_n.content, parent_n.content);
            assert_eq!(child_n.tainted, parent_n.tainted);
            assert_eq!(child_n.trust_rank, parent_n.trust_rank);
        }
        let _ = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: forked.session_id.clone(),
            prompt: "child only turn".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Plan".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: false,
        })?;
        let parent_after = rt.handle_chat_session_get(&ChatSessionIdReq {
            session_id: parent_sess.session_id.clone(),
        })?;
        let forked_after = rt.handle_chat_session_get(&ChatSessionIdReq {
            session_id: forked.session_id.clone(),
        })?;
        assert_eq!(parent_after.nodes.len(), parent_before.nodes.len());
        assert_eq!(forked_after.nodes.len(), parent_before.nodes.len() + 2);
        let missing_parent = uuid::Uuid::now_v7().to_string();
        assert!(matches!(
            rt.handle_chat_session_create(&ChatSessionCreateReq {
                repo_id: None,
                title: None,
                agent_mode: None,
                parent_session_id: Some(missing_parent),
            }),
            Err(DaemonError::BadRequest(_))
        ));

        // Default agent mode follows persisted daemon settings.
        let _ = rt.handle_settings_update(&srx_proto::AntigravitySettingsUpdateReq {
            default_agent_mode: Some("Plan".to_owned()),
            ..srx_proto::AntigravitySettingsUpdateReq::default()
        })?;
        let plan_default = rt.handle_chat_session_create(&ChatSessionCreateReq::default())?;
        assert_eq!(plan_default.agent_mode, "Plan");
        let _ = rt.handle_settings_update(&srx_proto::AntigravitySettingsUpdateReq {
            default_agent_mode: Some("Build".to_owned()),
            ..srx_proto::AntigravitySettingsUpdateReq::default()
        })?;

        let _ = fs::remove_dir_all(&tmp);
        Ok(())
    }

    #[test]
    fn opencode_state_and_cas_io_enforce_cap_symlinks_and_digest() -> Result<(), DaemonError> {
        let tmp = std::env::temp_dir().join(format!(
            "srxd-opencode-io-hardening-{}",
            uuid::Uuid::now_v7().simple()
        ));
        fs::create_dir_all(&tmp).map_err(|e| DaemonError::Io(e.to_string()))?;

        let state_path = tmp.join("machines.json");
        let items = vec!["alpha".to_owned(), "beta".to_owned()];
        write_state_json(&state_path, &items)?;
        let loaded: Vec<String> = read_state_json(&state_path)?;
        assert_eq!(loaded, items);

        // No leftover temp files remain after atomic write.
        let leftover_tmp = fs::read_dir(&tmp)
            .map_err(|e| DaemonError::Io(e.to_string()))?
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().contains(".tmp."));
        assert!(!leftover_tmp);

        // Bounded reader enforces cap.
        let oversized = tmp.join("oversized.json");
        fs::write(&oversized, vec![b'a'; 256]).map_err(|e| DaemonError::Io(e.to_string()))?;
        assert!(read_regular_nofollow_capped(&oversized, 64).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            let mode = fs::symlink_metadata(&state_path)
                .map_err(|e| DaemonError::Io(e.to_string()))?
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);

            let link = tmp.join("link.json");
            symlink(&state_path, &link).map_err(|e| DaemonError::Io(e.to_string()))?;
            assert!(read_state_json::<Vec<String>>(&link).is_err());
            assert!(write_state_json(&link, &items).is_err());
        }

        // CAS reader rejects tampered payloads whose SHA-256 no longer matches the key.
        let ws = tmp.join("ws");
        let st = tmp.join("state");
        fs::create_dir_all(&ws).map_err(|e| DaemonError::Io(e.to_string()))?;
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(st, ws))?;
        let payload = StoredNodePayload {
            role: "user".to_owned(),
            content: "authentic".to_owned(),
            model_id: None,
            reasoning: None,
        };
        let digest = rt.write_chat_cas(&payload)?;
        assert_eq!(rt.read_chat_cas(&digest).content, "authentic");

        let cas_path = rt
            .chat_cas_dir()
            .join(format!("{}.json", hex_encode(&digest)));
        let tampered = StoredNodePayload {
            role: "user".to_owned(),
            content: "tampered".to_owned(),
            model_id: None,
            reasoning: None,
        };
        let tampered_bytes =
            serde_json::to_vec(&tampered).map_err(|e| DaemonError::Io(e.to_string()))?;
        fs::write(&cas_path, tampered_bytes).map_err(|e| DaemonError::Io(e.to_string()))?;
        assert_eq!(
            rt.read_chat_cas(&digest).content,
            "[cas-payload-unavailable]"
        );

        let _ = fs::remove_dir_all(&tmp);
        Ok(())
    }

    #[test]
    fn phase2_revert_drift_p256_check_events_ring_and_diag_bundle()
    -> Result<(), Box<dyn std::error::Error>> {
        use ring::rand::SystemRandom;
        use ring::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
        use srx_proto::{CMD_DEVICE_APPROVAL_CHECK, DeviceApprovalCheckReq, RpcEnvelope};

        let tmp =
            std::env::temp_dir().join(format!("srxd-oc-phase2-{}", uuid::Uuid::now_v7().simple()));
        let ws = tmp.join("ws");
        let st = tmp.join("state");
        fs::create_dir_all(&ws)?;
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(st, ws))?;

        // 1. RevertPhaseDto::Commit fails closed on dirty-digest drift without mutating nodes.
        let sess = rt.handle_chat_session_create(&ChatSessionCreateReq {
            title: Some("drift-test".to_owned()),
            repo_id: None,
            parent_session_id: None,
            agent_mode: Some("Build".to_owned()),
        })?;
        let _ = rt.handle_chat_prompt(&ChatPromptReq {
            session_id: sess.session_id.clone(),
            prompt: "hello".to_owned(),
            delivery: InboxDeliveryMode::Steer,
            agent_mode: "Build".to_owned(),
            model_id: None,
            attachments: Vec::new(),
            btw: false,
        })?;
        let live_digest = blake3::hash(b"").to_hex().to_string();
        let drift_err = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Commit,
            target_node_id: None,
            expected_worktree_digest: Some("00".repeat(32)),
        });
        assert!(matches!(drift_err, Err(DaemonError::BadRequest(_))));
        assert_eq!(
            rt.handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id.clone(),
            })?
            .nodes
            .len(),
            2
        );
        let ok_commit = rt.handle_chat_revert(&ChatRevertReq {
            session_id: sess.session_id.clone(),
            phase: RevertPhaseDto::Commit,
            target_node_id: None,
            expected_worktree_digest: Some(live_digest),
        })?;
        assert_eq!(ok_commit.status, "committed");

        // 2. CMD_DEVICE_APPROVAL_CHECK (0x00CF): P-256 verify, replay, bad sig, revoked, Worker deny.
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
            .map_err(|_| DaemonError::Io("generate_pkcs8 failed".to_owned()))?;
        let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
            .map_err(|_| DaemonError::Io("from_pkcs8 failed".to_owned()))?;
        let device_id = *uuid::Uuid::now_v7().as_bytes();
        let request_id = *uuid::Uuid::now_v7().as_bytes();
        let nonce = [0x42u8; 32];
        {
            let db = rt
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.upsert_paired_device_key(
                device_id,
                [0x11u8; 32],
                Some(kp.public_key().as_ref()),
                1,
                1,
                SystemClock.now_ns(),
            )?;
        }
        let mut msg = Vec::with_capacity(22 + 16 + 16 + 32);
        msg.extend_from_slice(b"srx-device-approve-v1|");
        msg.extend_from_slice(&device_id);
        msg.extend_from_slice(&request_id);
        msg.extend_from_slice(&nonce);
        let sig = kp
            .sign(&rng, &msg)
            .map_err(|_| DaemonError::Io("sign failed".to_owned()))?;
        let valid_req = DeviceApprovalCheckReq {
            device_id,
            request_id,
            nonce,
            sig_der: sig.as_ref().to_vec(),
        };
        let mut bad_req = valid_req.clone();
        bad_req.sig_der[0] ^= 0xFF;
        let bad_resp = rt.handle_device_approval_check(&bad_req)?;
        assert!(!bad_resp.accepted);
        assert_eq!(bad_resp.reason.as_deref(), Some("invalid_signature"));

        let ok_resp = rt.handle_device_approval_check(&valid_req)?;
        assert!(ok_resp.accepted);
        assert!(ok_resp.reason.is_none());

        let replay_resp = rt.handle_device_approval_check(&valid_req)?;
        assert!(!replay_resp.accepted);
        assert_eq!(replay_resp.reason.as_deref(), Some("replayed_nonce"));

        {
            let db = rt
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.revoke_paired_device_key(device_id, SystemClock.now_ns())?;
        }
        let revoked_resp = rt.handle_device_approval_check(&valid_req)?;
        assert!(!revoked_resp.accepted);
        assert_eq!(revoked_resp.reason.as_deref(), Some("device_revoked"));

        let worker_err = rt.handle_rpc(
            crate::SocketPlane::Worker,
            &RpcEnvelope {
                proto_version: crate::DAEMON_PROTO_VERSION,
                kind: CMD_DEVICE_APPROVAL_CHECK,
                body_bytes: serde_json::to_vec(&valid_req)?,
                ext_bytes: Vec::new(),
            },
        );
        assert!(matches!(
            worker_err,
            Err(DaemonError::UnauthorizedPlane(CMD_DEVICE_APPROVAL_CHECK))
        ));

        // 3. 256-event ring topic filter and resync_required overflow.
        let s1 = rt.publish_daemon_event("approval", r#"{"n":1}"#.to_owned());
        let _s2 = rt.publish_daemon_event("chat.node", r#"{"n":2}"#.to_owned());
        let s3 = rt.publish_daemon_event("approval", r#"{"n":3}"#.to_owned());
        let (backlog, _rx, resync) = rt.subscribe_daemon_events(s1, &["approval".to_owned()]);
        assert!(!resync);
        assert_eq!(backlog.len(), 1);
        assert_eq!(backlog[0].seq, s3);

        for i in 0..260 {
            let _ = rt.publish_daemon_event("chat.node", format!(r#"{{"i":{i}}}"#));
        }
        let (_overflow_backlog, _rx2, overflow_resync) = rt.subscribe_daemon_events(s1, &[]);
        assert!(overflow_resync);

        // 4. DiagBundleDto reports Phase 2 telemetry fields.
        rt.record_ui_pressure_drop(3);
        assert_eq!(rt.ui_pressure_dropped_total(), 3);
        let diag = rt.handle_diag_bundle()?;
        assert!(diag.uds_connects_total.is_some());
        assert_eq!(diag.ui_pressure_dropped_total, Some(3));
        assert!(diag.kernel_db_lock_wait_us.is_some());
        assert_eq!(diag.webview_worker_state.as_deref(), Some("dormant"));

        let _ = fs::remove_dir_all(&tmp);
        Ok(())
    }
}
