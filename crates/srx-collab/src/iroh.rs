//! Authenticated `iroh 1.7.0` + `iroh-blobs 0.105.0` private team swarm transport (`ADR-0016`).

use crate::{CollabError, HaveBlobMessage, HaveBlobRateLimiter, MAX_HAVE_BLOB_PEERS};
use iroh::address_lookup::memory::MemoryLookup;
use iroh::endpoint::{Connection, RecvStream, SendStream, presets};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMap, RelayMode, SecretKey};
use iroh_blobs::store::fs::FsStore;
use iroh_blobs::{ALPN, BlobsProtocol, Hash};
use serde::Serialize;
use serde::de::DeserializeOwned;
use srx_proto::{
    EgressTier, HAVE_BLOB_ALPN, HAVE_BLOB_FRAME_MAGIC, HAVE_BLOB_FRAME_VERSION, HaveBlobQuery,
    HaveBlobReply, HaveBlobReplyStatus, MAX_HAVE_BLOB_CANDIDATE_PEERS, MAX_HAVE_BLOB_FRAME_BYTES,
    MESH_ALPN, TENSOR_ALPN,
};
use srx_sandbox_sys::{apply_nocache_hint, flush_and_drop_page_cache};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

/// Maximum distinct content roots advertised concurrently by one [`HaveBlobInventory`].
pub const MAX_HAVE_BLOB_INVENTORY: usize = 4_096;
const HAVE_BLOB_HEADER_LEN: usize = 9;
const HAVE_BLOB_READ_CHUNK_BYTES: usize = 4_096;
const MAX_HAVE_BLOB_STREAMS_PER_CONN: usize = 16;
const HAVE_BLOB_IO_TIMEOUT: Duration = Duration::from_secs(5);
const HAVE_BLOB_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const RATE_LIMIT_EPOCH_OFFSET_NS: i64 = 120 * 1_000_000_000;

/// Content root entry advertised over authenticated `sharbh/have-blob/1` room streams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HaveBlobAdvertisement {
    pub root_blake3: [u8; 32],
    pub total_bytes: u64,
    pub bundle_index_blake3: Option<[u8; 32]>,
    pub torrent_meta_blake3: Option<[u8; 32]>,
    pub file_count: Option<u32>,
}

impl HaveBlobAdvertisement {
    /// Converts a [`HaveBlobMessage`] into an inventory advertisement entry.
    pub fn from_message(msg: &HaveBlobMessage) -> Self {
        Self {
            root_blake3: msg.root_blake3,
            total_bytes: msg.total_bytes,
            bundle_index_blake3: None,
            torrent_meta_blake3: None,
            file_count: None,
        }
    }

    /// Converts this inventory entry into a [`HaveBlobMessage`] signed by connection identity.
    pub fn to_message(&self, sender_node_id: [u8; 32], sent_ns: i64) -> HaveBlobMessage {
        HaveBlobMessage {
            root_blake3: self.root_blake3,
            total_bytes: self.total_bytes,
            sender_node_id,
            sent_ns,
        }
    }
}

/// Bounded in-memory index of roots served by a local [`HaveBlobProtocolHandler`].
#[derive(Debug, Default)]
pub struct HaveBlobInventory {
    entries: Mutex<BTreeMap<[u8; 32], HaveBlobAdvertisement>>,
}

impl HaveBlobInventory {
    /// Creates an empty inventory.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or updates a root advertisement; rejects all-zero roots and entries past capacity.
    pub fn insert(&self, adv: HaveBlobAdvertisement) -> Result<(), CollabError> {
        if adv.root_blake3 == [0u8; 32] {
            return Err(CollabError::Io(
                "HaveBlob advertisement root_blake3 must not be all zeros".to_owned(),
            ));
        }
        let mut map = self
            .entries
            .lock()
            .map_err(|_| CollabError::Storage("have_blob inventory poisoned".to_owned()))?;
        if !map.contains_key(&adv.root_blake3) && map.len() >= MAX_HAVE_BLOB_INVENTORY {
            return Err(CollabError::Storage(format!(
                "HaveBlob inventory full ({MAX_HAVE_BLOB_INVENTORY})"
            )));
        }
        map.insert(adv.root_blake3, adv);
        Ok(())
    }

    /// Removes a root advertisement if present.
    pub fn remove(&self, root_blake3: &[u8; 32]) {
        if let Ok(mut map) = self.entries.lock() {
            let _ = map.remove(root_blake3);
        }
    }

    /// Looks up a root advertisement.
    pub fn get(&self, root_blake3: &[u8; 32]) -> Option<HaveBlobAdvertisement> {
        self.entries
            .lock()
            .ok()
            .and_then(|map| map.get(root_blake3).cloned())
    }

    /// Returns the number of advertised roots.
    pub fn len(&self) -> usize {
        self.entries.lock().map(|map| map.len()).unwrap_or(0)
    }

    /// Returns `true` when no roots are advertised.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

async fn write_have_blob_frame<T: Serialize>(
    send: &mut SendStream,
    msg: &T,
) -> Result<(), CollabError> {
    let payload = serde_json::to_vec(msg)
        .map_err(|e| CollabError::Transport(format!("encode have_blob frame: {e}")))?;
    if payload.is_empty() || payload.len() > MAX_HAVE_BLOB_FRAME_BYTES {
        return Err(CollabError::Transport(format!(
            "have_blob frame size {} out of bounds (1..={MAX_HAVE_BLOB_FRAME_BYTES})",
            payload.len()
        )));
    }
    let len_u32 = u32::try_from(payload.len())
        .map_err(|_| CollabError::Transport("have_blob frame length overflow".to_owned()))?;
    let mut frame = Vec::with_capacity(HAVE_BLOB_HEADER_LEN + payload.len());
    frame.extend_from_slice(&HAVE_BLOB_FRAME_MAGIC);
    frame.push(HAVE_BLOB_FRAME_VERSION);
    frame.extend_from_slice(&len_u32.to_be_bytes());
    frame.extend_from_slice(&payload);
    tokio::time::timeout(HAVE_BLOB_IO_TIMEOUT, send.write_all(&frame))
        .await
        .map_err(|_| CollabError::Transport("have_blob write timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("write have_blob frame: {e}")))
}

async fn read_have_blob_frame<T: DeserializeOwned>(
    recv: &mut RecvStream,
) -> Result<T, CollabError> {
    let mut header = [0u8; HAVE_BLOB_HEADER_LEN];
    tokio::time::timeout(HAVE_BLOB_IO_TIMEOUT, recv.read_exact(&mut header))
        .await
        .map_err(|_| CollabError::Transport("have_blob header read timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("read have_blob header: {e}")))?;
    if header[..4] != HAVE_BLOB_FRAME_MAGIC {
        return Err(CollabError::Transport(
            "invalid have_blob frame magic".to_owned(),
        ));
    }
    if header[4] != HAVE_BLOB_FRAME_VERSION {
        return Err(CollabError::Transport(format!(
            "unsupported have_blob frame version {}",
            header[4]
        )));
    }
    let payload_len = usize::try_from(u32::from_be_bytes([
        header[5], header[6], header[7], header[8],
    ]))
    .map_err(|_| CollabError::Transport("have_blob frame length conversion failed".to_owned()))?;
    if payload_len == 0 || payload_len > MAX_HAVE_BLOB_FRAME_BYTES {
        return Err(CollabError::Transport(format!(
            "have_blob frame size {payload_len} out of bounds (1..={MAX_HAVE_BLOB_FRAME_BYTES})"
        )));
    }
    let first_cap = payload_len.min(HAVE_BLOB_READ_CHUNK_BYTES);
    let mut payload = Vec::with_capacity(first_cap);
    let mut chunk = vec![0u8; first_cap];
    while payload.len() < payload_len {
        let need = (payload_len - payload.len()).min(chunk.len());
        tokio::time::timeout(HAVE_BLOB_IO_TIMEOUT, recv.read_exact(&mut chunk[..need]))
            .await
            .map_err(|_| CollabError::Transport("have_blob payload read timed out".to_owned()))?
            .map_err(|e| CollabError::Transport(format!("read have_blob payload: {e}")))?;
        payload.extend_from_slice(&chunk[..need]);
    }
    serde_json::from_slice(&payload)
        .map_err(|e| CollabError::Transport(format!("decode have_blob frame: {e}")))
}

fn empty_have_blob_reply(
    status: HaveBlobReplyStatus,
    root_blake3: [u8; 32],
    responder_node_id: [u8; 32],
) -> HaveBlobReply {
    HaveBlobReply {
        status,
        root_blake3,
        total_bytes: 0,
        responder_node_id,
        bundle_index_blake3: None,
        torrent_meta_blake3: None,
        file_count: None,
    }
}

/// Authenticated `iroh::protocol::ProtocolHandler` serving `sharbh/have-blob/1`.
///
/// Enforces optional peer allowlisting, anti-spoofing (`sender_node_id == conn.remote_id()`),
/// and sliding-window rate limiting (`4 req/min/peer`) keyed by QUIC-authenticated peer ID.
#[derive(Debug, Clone)]
pub struct HaveBlobProtocolHandler {
    local_node_id: [u8; 32],
    inventory: Arc<HaveBlobInventory>,
    limiter: Arc<HaveBlobRateLimiter>,
    allowed_peers: Arc<Mutex<Option<BTreeSet<[u8; 32]>>>>,
    started_at: Instant,
}

impl HaveBlobProtocolHandler {
    /// Creates a new `HaveBlobProtocolHandler`.
    ///
    /// Pass `Some(allowlist)` to restrict queries strictly to pre-paired room peers.
    pub fn new(
        local_node_id: [u8; 32],
        inventory: Arc<HaveBlobInventory>,
        allowed_peers: Option<BTreeSet<[u8; 32]>>,
    ) -> Self {
        Self::with_shared_allowlist(
            local_node_id,
            inventory,
            Arc::new(Mutex::new(allowed_peers)),
        )
    }

    fn with_shared_allowlist(
        local_node_id: [u8; 32],
        inventory: Arc<HaveBlobInventory>,
        allowed_peers: Arc<Mutex<Option<BTreeSet<[u8; 32]>>>>,
    ) -> Self {
        Self {
            local_node_id,
            inventory,
            limiter: Arc::new(HaveBlobRateLimiter::new()),
            allowed_peers,
            started_at: Instant::now(),
        }
    }

    /// Adds a paired peer Ed25519 public key to the allowlist (capped at `MAX_HAVE_BLOB_PEERS`).
    pub fn allow_peer(&self, peer_id: [u8; 32]) {
        if peer_id == [0u8; 32] {
            return;
        }
        if let Ok(mut guard) = self.allowed_peers.lock() {
            let set = guard.get_or_insert_with(BTreeSet::new);
            if set.len() < MAX_HAVE_BLOB_PEERS || set.contains(&peer_id) {
                set.insert(peer_id);
            }
        }
    }

    fn is_peer_allowed(&self, peer_id: &[u8; 32]) -> bool {
        match self.allowed_peers.lock() {
            Ok(guard) => match guard.as_ref() {
                Some(set) => set.contains(peer_id),
                None => true,
            },
            Err(_) => false,
        }
    }

    fn monotonic_ns(&self) -> i64 {
        let elapsed_ns = i64::try_from(self.started_at.elapsed().as_nanos()).unwrap_or(i64::MAX);
        RATE_LIMIT_EPOCH_OFFSET_NS.saturating_add(elapsed_ns)
    }
}

impl ProtocolHandler for HaveBlobProtocolHandler {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        let remote_id = *connection.remote_id().as_bytes();
        if !self.is_peer_allowed(&remote_id) {
            connection.close(1u32.into(), b"unauthorized_peer");
            return Ok(());
        }
        let mut handled = 0usize;
        while handled < MAX_HAVE_BLOB_STREAMS_PER_CONN {
            let (mut send, mut recv) =
                match tokio::time::timeout(HAVE_BLOB_IO_TIMEOUT, connection.accept_bi()).await {
                    Ok(Ok(streams)) => streams,
                    Ok(Err(_)) | Err(_) => break,
                };
            handled += 1;
            let query: HaveBlobQuery = match read_have_blob_frame(&mut recv).await {
                Ok(q) => q,
                Err(_) => {
                    let reply = empty_have_blob_reply(
                        HaveBlobReplyStatus::InvalidRequest,
                        [0u8; 32],
                        self.local_node_id,
                    );
                    let _ = write_have_blob_frame(&mut send, &reply).await;
                    let _ = send.finish();
                    break;
                }
            };
            let reply = if query.sender_node_id != remote_id || query.root_blake3 == [0u8; 32] {
                empty_have_blob_reply(
                    HaveBlobReplyStatus::InvalidRequest,
                    query.root_blake3,
                    self.local_node_id,
                )
            } else {
                let allowed = self
                    .limiter
                    .check_and_record(remote_id, self.monotonic_ns())
                    .unwrap_or(false);
                if !allowed {
                    empty_have_blob_reply(
                        HaveBlobReplyStatus::RateLimited,
                        query.root_blake3,
                        self.local_node_id,
                    )
                } else if let Some(adv) = self.inventory.get(&query.root_blake3) {
                    HaveBlobReply {
                        status: HaveBlobReplyStatus::Have,
                        root_blake3: query.root_blake3,
                        total_bytes: adv.total_bytes,
                        responder_node_id: self.local_node_id,
                        bundle_index_blake3: adv.bundle_index_blake3,
                        torrent_meta_blake3: adv.torrent_meta_blake3,
                        file_count: adv.file_count,
                    }
                } else {
                    empty_have_blob_reply(
                        HaveBlobReplyStatus::NotFound,
                        query.root_blake3,
                        self.local_node_id,
                    )
                }
            };
            let write_err = write_have_blob_frame(&mut send, &reply).await.is_err();
            let _ = send.finish();
            if write_err {
                break;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct AllowlistedBlobsHandler {
    inner: BlobsProtocol,
    allowed_peers: Arc<Mutex<Option<BTreeSet<[u8; 32]>>>>,
}

impl AllowlistedBlobsHandler {
    fn is_peer_allowed(&self, peer_id: &[u8; 32]) -> bool {
        match self.allowed_peers.lock() {
            Ok(guard) => guard.as_ref().is_none_or(|set| set.contains(peer_id)),
            Err(_) => false,
        }
    }
}

impl ProtocolHandler for AllowlistedBlobsHandler {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        let remote_id = *connection.remote_id().as_bytes();
        if !self.is_peer_allowed(&remote_id) {
            connection.close(1u32.into(), b"unauthorized_peer");
            return Ok(());
        }
        self.inner.accept(connection).await
    }

    async fn shutdown(&self) {
        self.inner.shutdown().await;
    }
}

fn validate_clean_path(path: &Path, label: &str) -> Result<(), CollabError> {
    if path.as_os_str().is_empty()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || path
            .to_string_lossy()
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(CollabError::Io(format!("invalid {label} path")));
    }
    Ok(())
}

fn ensure_non_symlink_dir(path: &Path, label: &str) -> Result<(), CollabError> {
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
    {
        return Err(CollabError::Io(format!(
            "{label} is a symlink or non-directory"
        )));
    }
    fs::create_dir_all(path).map_err(|e| CollabError::Io(format!("create {label} dir: {e}")))?;
    let post = fs::symlink_metadata(path)
        .map_err(|e| CollabError::Io(format!("stat {label} dir: {e}")))?;
    if post.file_type().is_symlink() || !post.file_type().is_dir() {
        return Err(CollabError::Io(format!(
            "{label} is a symlink or non-directory"
        )));
    }
    Ok(())
}

/// Selects the fail-closed `iroh::RelayMode` for the active [`EgressTier`].
///
/// Public n0 relays (`RelayMode::Default`) are never used.
pub fn relay_mode_for_egress(
    tier: EgressTier,
    custom_relay: Option<RelayMap>,
) -> Result<RelayMode, CollabError> {
    match tier {
        EgressTier::AirgapLocal => Err(CollabError::RelayDeniedByEgress { tier }),
        EgressTier::LanVpnMesh => Ok(RelayMode::Disabled),
        EgressTier::InternetRelay => Ok(custom_relay
            .map(RelayMode::Custom)
            .unwrap_or(RelayMode::Disabled)),
    }
}

/// Loads or creates a persistent `0o600` Ed25519 mesh node secret key in `store_dir`.
pub fn load_or_create_mesh_secret_key(store_dir: &Path) -> Result<SecretKey, CollabError> {
    validate_clean_path(store_dir, "store_dir")?;
    ensure_non_symlink_dir(store_dir, "iroh store_dir")?;
    let key_path = store_dir.join("mesh_node.key");
    match fs::symlink_metadata(&key_path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(CollabError::Io(
                    "mesh_node.key must be a regular non-symlink file".to_owned(),
                ));
            }
            if meta.len() != 32 {
                return Err(CollabError::Io(format!(
                    "mesh_node.key has invalid length {} (expected 32)",
                    meta.len()
                )));
            }
            let mut f = fs::File::open(&key_path)
                .map_err(|e| CollabError::Io(format!("open mesh_node.key: {e}")))?;
            let mut raw = Zeroizing::new([0u8; 32]);
            f.read_exact(raw.as_mut())
                .map_err(|e| CollabError::Io(format!("read mesh_node.key: {e}")))?;
            if *raw == [0u8; 32] {
                return Err(CollabError::Io(
                    "mesh_node.key must not be all zeros".to_owned(),
                ));
            }
            Ok(SecretKey::from_bytes(&raw))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let key = SecretKey::generate();
            let raw = Zeroizing::new(key.to_bytes());
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut f = opts
                .open(&key_path)
                .map_err(|err| CollabError::Io(format!("create mesh_node.key: {err}")))?;
            f.write_all(raw.as_ref())
                .map_err(|err| CollabError::Io(format!("write mesh_node.key: {err}")))?;
            f.sync_all()
                .map_err(|err| CollabError::Io(format!("sync mesh_node.key: {err}")))?;
            Ok(key)
        }
        Err(e) => Err(CollabError::Io(format!("stat mesh_node.key: {e}"))),
    }
}

/// Single host `iroh` endpoint and `FsStore` wrapper for `blob-iroh` private swarms.
pub struct IrohBlobNode {
    endpoint: Endpoint,
    mem_lookup: MemoryLookup,
    router: Router,
    store: FsStore,
}

impl IrohBlobNode {
    /// Starts an isolated `iroh` endpoint (`presets::Minimal`, zero public relay/DNS leak)
    /// backed by a persistent `FsStore` at `store_dir`.
    pub async fn start(store_dir: &Path) -> Result<Self, CollabError> {
        validate_clean_path(store_dir, "store_dir")?;
        ensure_non_symlink_dir(store_dir, "iroh store_dir")?;
        let store = FsStore::load(store_dir)
            .await
            .map_err(|e| CollabError::Storage(format!("load iroh FsStore: {e}")))?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .address_lookup(mem_lookup.clone())
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind iroh endpoint: {e}")))?;
        let blobs = BlobsProtocol::new(&store, None);
        let router = Router::builder(endpoint.clone())
            .accept(ALPN, blobs)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            store,
        })
    }

    /// Starts a single host `iroh` endpoint multiplexing `iroh_blobs::ALPN` and `sharbh/mesh/1`.
    pub async fn start_with_mesh<H>(
        store_dir: &Path,
        mesh_handler: H,
        relay_mode: RelayMode,
    ) -> Result<Self, CollabError>
    where
        H: ProtocolHandler,
    {
        validate_clean_path(store_dir, "store_dir")?;
        ensure_non_symlink_dir(store_dir, "iroh store_dir")?;
        let secret_key = load_or_create_mesh_secret_key(store_dir)?;
        let store = FsStore::load(store_dir)
            .await
            .map_err(|e| CollabError::Storage(format!("load iroh FsStore: {e}")))?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .secret_key(secret_key)
            .address_lookup(mem_lookup.clone())
            .relay_mode(relay_mode)
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind iroh mesh endpoint: {e}")))?;
        let blobs = BlobsProtocol::new(&store, None);
        let router = Router::builder(endpoint.clone())
            .accept(ALPN, blobs)
            .accept(MESH_ALPN, mesh_handler)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            store,
        })
    }

    /// Starts a single host `iroh` endpoint multiplexing `iroh_blobs::ALPN`, `sharbh/mesh/1`,
    /// and `sharbh/tensor/1`.
    pub async fn start_with_mesh_and_tensor<M, T>(
        store_dir: &Path,
        mesh_handler: M,
        tensor_handler: T,
        relay_mode: RelayMode,
    ) -> Result<Self, CollabError>
    where
        M: ProtocolHandler,
        T: ProtocolHandler,
    {
        validate_clean_path(store_dir, "store_dir")?;
        ensure_non_symlink_dir(store_dir, "iroh store_dir")?;
        if !matches!(relay_mode, RelayMode::Disabled) {
            return Err(CollabError::Transport(
                "sharbh/tensor/1 requires RelayMode::Disabled (wired lan-vpn-mesh only)".to_owned(),
            ));
        }
        let secret_key = load_or_create_mesh_secret_key(store_dir)?;
        let store = FsStore::load(store_dir)
            .await
            .map_err(|e| CollabError::Storage(format!("load iroh FsStore: {e}")))?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .secret_key(secret_key)
            .address_lookup(mem_lookup.clone())
            .relay_mode(relay_mode)
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind iroh tensor endpoint: {e}")))?;
        let blobs = BlobsProtocol::new(&store, None);
        let router = Router::builder(endpoint.clone())
            .accept(ALPN, blobs)
            .accept(MESH_ALPN, mesh_handler)
            .accept(TENSOR_ALPN, tensor_handler)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            store,
        })
    }

    /// Starts a single host `iroh` endpoint multiplexing `iroh_blobs::ALPN` and
    /// `sharbh/have-blob/1` for authenticated room discovery (`ADR-0016`).
    pub async fn start_with_have_blob(
        store_dir: &Path,
        inventory: Arc<HaveBlobInventory>,
        allowed_peers: Option<BTreeSet<[u8; 32]>>,
        relay_mode: RelayMode,
    ) -> Result<Self, CollabError> {
        validate_clean_path(store_dir, "store_dir")?;
        ensure_non_symlink_dir(store_dir, "iroh store_dir")?;
        let secret_key = load_or_create_mesh_secret_key(store_dir)?;
        let store = FsStore::load(store_dir)
            .await
            .map_err(|e| CollabError::Storage(format!("load iroh FsStore: {e}")))?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .secret_key(secret_key)
            .address_lookup(mem_lookup.clone())
            .relay_mode(relay_mode)
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind iroh have_blob endpoint: {e}")))?;
        let shared_allow = Arc::new(Mutex::new(allowed_peers));
        let have_blob_handler = HaveBlobProtocolHandler::with_shared_allowlist(
            *endpoint.id().as_bytes(),
            inventory,
            shared_allow.clone(),
        );
        let blobs = BlobsProtocol::new(&store, None);
        let blobs_handler = AllowlistedBlobsHandler {
            inner: blobs,
            allowed_peers: shared_allow,
        };
        let router = Router::builder(endpoint.clone())
            .accept(ALPN, blobs_handler)
            .accept(HAVE_BLOB_ALPN, have_blob_handler)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            store,
        })
    }

    /// Sends a caller-constructed [`HaveBlobQuery`] over authenticated `sharbh/have-blob/1`.
    pub async fn send_have_blob_query(
        &self,
        remote: EndpointAddr,
        query: &HaveBlobQuery,
    ) -> Result<HaveBlobReply, CollabError> {
        let remote_id = remote.id;
        self.mem_lookup.add_endpoint_info(remote);
        let conn = tokio::time::timeout(
            HAVE_BLOB_CONNECT_TIMEOUT,
            self.endpoint.connect(remote_id, HAVE_BLOB_ALPN),
        )
        .await
        .map_err(|_| CollabError::Transport("connect have_blob peer timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("connect have_blob peer: {e}")))?;
        let (mut send, mut recv) = tokio::time::timeout(HAVE_BLOB_IO_TIMEOUT, conn.open_bi())
            .await
            .map_err(|_| CollabError::Transport("open have_blob stream timed out".to_owned()))?
            .map_err(|e| CollabError::Transport(format!("open have_blob stream: {e}")))?;
        let res = async {
            write_have_blob_frame(&mut send, query).await?;
            let _ = send.finish();
            let reply: HaveBlobReply = read_have_blob_frame(&mut recv).await?;
            Ok::<HaveBlobReply, CollabError>(reply)
        }
        .await;
        conn.close(0u32.into(), b"done");
        let reply = res?;
        if reply.responder_node_id != *remote_id.as_bytes() {
            return Err(CollabError::Transport(
                "have_blob responder_node_id mismatch".to_owned(),
            ));
        }
        Ok(reply)
    }

    /// Queries a room peer for `root_blake3` over authenticated `sharbh/have-blob/1`.
    pub async fn query_have_blob(
        &self,
        remote: EndpointAddr,
        root_blake3: [u8; 32],
    ) -> Result<HaveBlobReply, CollabError> {
        if root_blake3 == [0u8; 32] {
            return Err(CollabError::Io(
                "blob root_blake3 must not be all zeros".to_owned(),
            ));
        }
        let sent_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_nanos()).ok())
            .unwrap_or(0);
        let query = HaveBlobQuery {
            root_blake3,
            sender_node_id: *self.endpoint.id().as_bytes(),
            sent_ns,
        };
        let reply = self.send_have_blob_query(remote, &query).await?;
        if reply.root_blake3 != root_blake3 {
            return Err(CollabError::Transport(
                "have_blob reply root_blake3 mismatch".to_owned(),
            ));
        }
        Ok(reply)
    }

    /// Queries candidate room peers sequentially and returns the first authenticated peer
    /// advertising `root_blake3`.
    pub async fn discover_blob_peer(
        &self,
        candidates: &[EndpointAddr],
        root_blake3: [u8; 32],
    ) -> Result<Option<(EndpointAddr, HaveBlobReply)>, CollabError> {
        if root_blake3 == [0u8; 32] {
            return Err(CollabError::Io(
                "blob root_blake3 must not be all zeros".to_owned(),
            ));
        }
        if candidates.len() > MAX_HAVE_BLOB_CANDIDATE_PEERS {
            return Err(CollabError::Io(format!(
                "have_blob candidate count {} exceeds {MAX_HAVE_BLOB_CANDIDATE_PEERS}",
                candidates.len()
            )));
        }
        let self_id = self.endpoint.id();
        let mut seen = BTreeSet::new();
        for candidate in candidates {
            if candidate.id == self_id || !seen.insert(candidate.id) {
                continue;
            }
            if let Ok(reply) = self.query_have_blob(candidate.clone(), root_blake3).await
                && reply.status == HaveBlobReplyStatus::Have
            {
                return Ok(Some((candidate.clone(), reply)));
            }
        }
        Ok(None)
    }

    /// Registers a pre-paired peer's addressing information in the local memory lookup.
    pub fn add_peer_addr(&self, remote: EndpointAddr) {
        self.mem_lookup.add_endpoint_info(remote);
    }

    /// Opens an authenticated `sharbh/mesh/1` QUIC connection to a pre-paired peer.
    pub async fn connect_mesh(&self, remote: EndpointAddr) -> Result<Connection, CollabError> {
        let remote_id = remote.id;
        self.mem_lookup.add_endpoint_info(remote);
        self.endpoint
            .connect(remote_id, MESH_ALPN)
            .await
            .map_err(|e| CollabError::Transport(format!("connect mesh peer: {e}")))
    }

    /// Opens an authenticated `sharbh/tensor/1` QUIC connection to a pre-paired peer.
    pub async fn connect_tensor(&self, remote: EndpointAddr) -> Result<Connection, CollabError> {
        let remote_id = remote.id;
        self.mem_lookup.add_endpoint_info(remote);
        self.endpoint
            .connect(remote_id, TENSOR_ALPN)
            .await
            .map_err(|e| CollabError::Transport(format!("connect tensor peer: {e}")))
    }

    /// Returns this node's authenticated Ed25519 `EndpointId`.
    pub fn endpoint_id(&self) -> EndpointId {
        self.endpoint.id()
    }

    /// Returns this node's reachable `EndpointAddr` for direct room `HaveBlob` exchange.
    pub fn endpoint_addr(&self) -> EndpointAddr {
        self.endpoint.addr()
    }

    /// Imports a local regular file into `FsStore` and returns its 32-byte `BLAKE3` hash.
    pub async fn import_file(&self, path: &Path) -> Result<[u8; 32], CollabError> {
        validate_clean_path(path, "import_file")?;
        let meta = fs::symlink_metadata(path)
            .map_err(|e| CollabError::Io(format!("stat import_file: {e}")))?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err(CollabError::Io(
                "import_file must be a non-symlink regular file".to_owned(),
            ));
        }
        let tag = self
            .store
            .blobs()
            .add_path(path)
            .await
            .map_err(|e| CollabError::Io(format!("iroh import_file: {e}")))?;
        Ok(*tag.hash.as_bytes())
    }

    /// Registers a room-authenticated peer address, downloads `hash` over QUIC, exports it
    /// to flat `staging_slot`, and applies OS page-cache bypass hints.
    pub async fn fetch_to_staging_slot(
        &self,
        hash: [u8; 32],
        remote: EndpointAddr,
        staging_slot: &Path,
    ) -> Result<u64, CollabError> {
        if hash == [0u8; 32] {
            return Err(CollabError::Io(
                "blob hash must not be all zeros".to_owned(),
            ));
        }
        validate_clean_path(staging_slot, "staging_slot")?;
        if let Ok(meta) = fs::symlink_metadata(staging_slot)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(CollabError::Io(
                "staging_slot is a symlink or non-regular file".to_owned(),
            ));
        }
        if let Some(parent) = staging_slot.parent()
            && !parent.as_os_str().is_empty()
        {
            ensure_non_symlink_dir(parent, "staging parent")?;
        }

        let remote_id = remote.id;
        self.mem_lookup.add_endpoint_info(remote);
        self.store
            .downloader(&self.endpoint)
            .download(Hash::from_bytes(hash), vec![remote_id])
            .await
            .map_err(|e| CollabError::Transport(format!("iroh download: {e}")))?;

        let bytes_written = self
            .store
            .blobs()
            .export(Hash::from_bytes(hash), staging_slot)
            .await
            .map_err(|e| CollabError::Io(format!("iroh export staging slot: {e}")))?;

        if let Ok(meta) = fs::symlink_metadata(staging_slot)
            && !meta.file_type().is_symlink()
            && meta.file_type().is_file()
            && let Ok(file) = OpenOptions::new().read(true).open(staging_slot)
        {
            let _ = apply_nocache_hint(&file);
            let _ = flush_and_drop_page_cache(&file, 0, bytes_written);
        }
        Ok(bytes_written)
    }

    /// Shuts down router, store, and endpoint cleanly.
    pub async fn shutdown(self) -> Result<(), CollabError> {
        let _ = self.router.shutdown().await;
        let _ = self.store.shutdown().await;
        self.endpoint.close().await;
        Ok(())
    }
}
