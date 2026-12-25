#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust wire contracts, framed RPC codecs, and IPC traits for Sharbh.

extern crate alloc;

pub mod auth;
pub mod blob;
pub mod codec;
pub mod daemon_rpc;
pub mod gateway;
pub mod hub;
pub mod identity;
pub mod ids;
#[cfg(feature = "std")]
pub mod ipc;
pub mod llm;
pub mod mesh;
pub mod offsets;
pub mod osc;
pub mod plan;
pub mod policy;
pub mod ptc;
pub mod report;
pub mod secret;
pub mod surfaces;
pub mod verify;
pub mod version;

pub use auth::*;
pub use blob::*;
pub use codec::{
    EXT_TAG_CAMPAIGN_ID, EXT_TAG_PARENT_SPAN_ID, EXT_TAG_RUN_ID, EXT_TAG_TRACE_ID,
    EXT_TLV_MUST_UNDERSTAND, ExtTlvEntry, FRAME_HEADER_LEN, FRAME_HEADER_VERSION, FrameFlags,
    FrameHeader, MAX_EXT_TLV_ENTRIES, SWARM_TRACE_KNOWN_TAGS, StreamSeqTracker, SwarmTraceExt,
    crc32c_pure, decode_ext_tlv, decode_frame, decode_frame_header, decode_worker_frame,
    decode_worker_frame_header, encode_ext_tlv, encode_frame, encode_worker_frame,
};
pub use daemon_rpc::*;
pub use gateway::*;
pub use hub::*;
pub use identity::*;
pub use ids::*;
#[cfg(feature = "std")]
pub use ipc::{
    KIND_CLIENT_HELLO, KIND_READY, KIND_SERVER_HELLO, LocalIpcTransport, OwnedIpcHandle,
    adopt_inherited_worker_fd, read_wire_frame, write_wire_frame,
};
#[cfg(all(feature = "std", unix))]
pub use ipc::{LocalRpcClient, UnixUdsTransport};
#[cfg(all(feature = "std", windows))]
pub use ipc::{WindowsPipeTransport, verify_windows_admin_owned_handle};
pub use llm::*;
pub use mesh::*;
pub use offsets::*;
pub use osc::{MAX_OSC_BYTES, Osc133Marker, Osc7501State, OscEvent, parse_osc_sequence};
pub use plan::*;
pub use policy::*;
pub use ptc::*;
pub use report::*;
pub use secret::SecretDigest;
pub use surfaces::*;
pub use verify::*;
pub use version::*;
