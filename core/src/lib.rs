//! SwiftDrop Core — High-performance local file transfer library.
//!
//! This crate provides the shared transfer engine used by both the Android
//! and macOS SwiftDrop applications. It handles:
//! - QUIC transport with TLS 1.3
//! - mDNS discovery
//! - Pairing & session security (X25519 ECDH + HKDF)
//! - Streaming bundle format with chunked transfer
//! - Resume support with per-chunk hashing (BLAKE3)
//! - Built-in benchmark mode

pub mod protocol;
pub mod transport;
pub mod discovery;
pub mod security;
pub mod transfer;
pub mod benchmark;
pub mod ffi;
pub mod jni_bridge;
pub mod error;
pub mod types;

pub use error::{SwiftDropError, Result};
pub use types::*;

/// Protocol version
pub const PROTOCOL_VERSION: u32 = 1;

/// Default QUIC port
pub const DEFAULT_QUIC_PORT: u16 = 42069;

/// Default TCP fallback port
pub const DEFAULT_TCP_PORT: u16 = 42070;

/// Bundle format magic bytes "SDXF"
pub const BUNDLE_MAGIC: [u8; 4] = [0x53, 0x44, 0x58, 0x46];

/// Maximum parallel data streams
pub const DEFAULT_PARALLEL_STREAMS: usize = 4;

/// Maximum control message size (1 MB)
pub const MAX_CONTROL_MSG_SIZE: usize = 1_048_576;
