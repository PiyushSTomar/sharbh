#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Sandbox facade, SSRF guard, `PreviewProxy`, and feature-gated `srx-proxy` / `srx-jail`.

pub mod broker;
#[cfg(feature = "proxy")]
pub mod hub_download;
#[cfg(feature = "proxy")]
pub mod kdf;
#[cfg(feature = "oci-fetch")]
pub mod oci;
#[cfg(feature = "pqc-tls")]
pub mod pqc_tls;
mod preview;
mod provider;
#[cfg(feature = "proxy")]
pub mod proxy_server;
mod scrub;
mod ssrf;
mod types;
pub mod updater;

pub use broker::{
    BrokerSecretRef, BrokerSecretResolver, InMemoryBrokerResolver, MAX_BROKER_REF_BYTES,
    MAX_BROKER_SECRET_BYTES, parse_broker_secret_ref,
};
#[cfg(feature = "proxy")]
pub use hub_download::{
    BEP52_BLOCK_BYTES, HubDownloadPolicy, HubDownloadResult, HubDownloadTarget, HubFetchResult,
    HubFetchTarget, MAX_MIRROR_CHUNK_BYTES, MAX_MIRROR_REDIRECTS, MAX_MIRROR_RESPONSE_HEADER_BYTES,
    WebSeedBep52Target, compute_bep52_merkle_root_from_pieces, compute_bep52_piece_hash,
    download_hub_artifact, download_verified_webseed, download_verified_weight,
};

#[cfg(feature = "oci-fetch")]
pub use oci::{
    MAX_OCI_ARTIFACT_BYTES, MAX_OCI_MANIFEST_BYTES, MAX_OCI_REDIRECTS, MAX_OCI_REF_BYTES,
    OciFetchPolicy, OciPinnedReference, OciPulledBlob, ensure_ring_rustls_provider,
    parse_digest_pinned_oci_reference, pull_verified_oci_blob,
};
#[cfg(feature = "pqc-tls")]
pub use pqc_tls::{
    X25519MLKEM768, build_pqc_strict_webpki_client_config, build_pqc_tls13_client_config,
    pqc_ring_provider,
};
pub use preview::{LoopbackPreviewProxy, MAX_PREVIEW_ROUTES, PREVIEW_COOKIE_NAME};
pub use provider::{
    LocalSandboxProvider, MAX_SANDBOX_HANDLES, MIN_KDF_MEMORY_KIB, run_doctor_probes,
};
pub use scrub::StreamingSecretScrubber;
pub use srx_sandbox_sys::{
    ChildProcessHandle, HostRadioProbe, HostSandboxProbe, JailPlan, MappedWeightFile,
    available_memory_bytes, current_euid, has_active_network_route_or_iface, listener_pid_for_port,
    probe_host_radio_advisory, probe_host_sandbox, proc_pidpath, scrub_child_env,
    spawn_confined_process, terminate_process_group, total_memory_bytes,
};
pub use ssrf::{
    DEFAULT_MAX_BODY_BYTES, DEFAULT_MAX_REDIRECTS, IpCidr, RedirectDecision, SsrfPolicy,
    check_ip_allowed, check_ip_with_policy, check_redirect, check_redirect_with_targets,
    check_thunderbolt_mesh_peer_ip, match_pinned_allowlist, parse_and_check_host_ip,
    parse_and_check_host_with_policy, strip_anti_spoof_headers,
};
pub use types::*;
pub use updater::{
    DeltaDecompressor, DeltaOp, IdentityDecompressor, MAX_OCPATCH_OPS, MAX_OCPATCH_TARGET_BYTES,
    MAX_PINNED_UPDATER_KEYS, OCPATCH_SIGNING_DOMAIN, OCPATCH_V1_MAGIC, OcpatchCompression,
    OcpatchError, OcpatchManifest, UpdaterPolicy, ZSTD_FRAME_MAGIC, apply_ocpatch_v1,
    encode_ocpatch_v1, ocpatch_manifest_signing_bytes, sha256_bytes, sign_ocpatch_manifest,
    verify_ocpatch_manifest,
};
