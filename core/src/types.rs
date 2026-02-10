use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Unique device identifier (8 hex chars)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceId(pub String);

impl DeviceId {
    pub fn generate() -> Self {
        let bytes: [u8; 4] = rand::random();
        Self(hex::encode(&bytes))
    }
}

// Simple hex encoding since we don't want to add another dep just for this
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

/// Information about a discovered device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_id: DeviceId,
    pub device_name: String,
    pub addresses: Vec<String>,
    pub quic_port: u16,
    pub tcp_port: u16,
    pub capabilities: Vec<String>,
    pub status: DeviceStatus,
    pub is_hotspot: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceStatus {
    Idle,
    Busy,
    Receiving,
}

impl DeviceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Idle => "idle",
            Self::Busy => "busy",
            Self::Receiving => "receiving",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "busy" => Self::Busy,
            "receiving" => Self::Receiving,
            _ => Self::Idle,
        }
    }
}

/// QR code pairing payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrPairingData {
    pub v: u32,
    pub pk: String, // base64url X25519 public key
    pub pin: String,
    pub ip4: String,
    pub ip6: Option<String>,
    pub qp: u16, // QUIC port
    pub tp: u16, // TCP port
    pub id: String,
    pub name: String,
}

/// Session state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Disconnected,
    Discovering,
    Pairing,
    Connected,
    Transferring,
    Completed,
    Error,
}

/// Transfer direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferDirection {
    Send,
    Receive,
}

/// File entry metadata for the transfer manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntryMeta {
    pub relative_path: String,
    pub file_type: FileTypeMeta,
    pub size: u64,
    pub mtime_ms: i64,
    pub permissions: u32,
    pub chunk_size: u32,
    pub chunk_count: u32,
    pub blake3_hash: Option<[u8; 32]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileTypeMeta {
    File,
    Directory,
    Symlink,
}

/// Transfer progress reported to UI
#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub transfer_id: [u8; 16],
    pub direction: TransferDirection,
    pub total_bytes: u64,
    pub bytes_transferred: u64,
    pub total_files: u32,
    pub files_transferred: u32,
    pub current_file: String,
    pub throughput_mbps: f64,
    pub eta_seconds: f64,
    pub state: TransferState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferState {
    Preparing,
    InProgress,
    Paused,
    Resuming,
    Verifying,
    Completed,
    Failed,
    Cancelled,
}

/// Network quality indicator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkQuality {
    Excellent, // 5/6 GHz, strong signal
    Good,      // 5 GHz, moderate signal
    Fair,      // 2.4 GHz or weak 5 GHz
    Poor,      // Very weak signal, high loss
}

/// Statistics for a transfer or benchmark
#[derive(Debug, Clone, Default)]
pub struct TransferStats {
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub throughput_mbps: f64,
    pub rtt_ms: f64,
    pub rtt_p50_ms: f64,
    pub rtt_p99_ms: f64,
    pub loss_percent: f64,
    pub cpu_percent: f64,
    pub disk_write_mbps: f64,
    pub active_streams: u32,
    pub duration: Duration,
    pub files_transferred: u32,
    pub files_per_sec: f64,
}

/// Configuration for the transfer engine
#[derive(Debug, Clone)]
pub struct TransferConfig {
    pub quic_port: u16,
    pub tcp_port: u16,
    pub parallel_streams: usize,
    pub chunk_queue_size: usize,
    pub file_queue_size: usize,
    pub max_memory_mb: usize,
    pub enable_resume: bool,
    pub dynamic_chunk_sizing: bool,
    pub device_name: String,
    pub device_id: DeviceId,
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            quic_port: crate::DEFAULT_QUIC_PORT,
            tcp_port: crate::DEFAULT_TCP_PORT,
            parallel_streams: crate::DEFAULT_PARALLEL_STREAMS,
            chunk_queue_size: 64,
            file_queue_size: 256,
            max_memory_mb: 128,
            enable_resume: true,
            dynamic_chunk_sizing: true,
            device_name: hostname(),
            device_id: DeviceId::generate(),
        }
    }
}

fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .unwrap_or_else(|_| "SwiftDrop Device".to_string())
}

/// Chunk size selection based on file size and network conditions
pub fn select_chunk_size(file_size: u64, rtt_ms: f64, loss_pct: f64) -> u32 {
    let base = match file_size {
        0..=65535 => file_size.max(1) as u32,
        65536..=10_485_760 => 262_144,       // 256 KB
        10_485_761..=1_073_741_824 => 1_048_576, // 1 MB
        _ => 4_194_304,                       // 4 MB
    };

    if rtt_ms > 50.0 || loss_pct > 1.0 {
        base.min(262_144)
    } else {
        base
    }
}

/// Resume map for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileResumeState {
    pub path: String,
    pub expected_size: u64,
    pub expected_file_hash: Option<[u8; 32]>,
    pub chunks_received: Vec<bool>, // bitmap
    pub chunk_hashes: Vec<Option<[u8; 32]>>,
    pub bytes_written: u64,
}

/// Resume map for a transfer session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeMap {
    pub session_id: [u8; 16],
    pub transfer_id: [u8; 16],
    pub entries: HashMap<String, FileResumeState>,
    pub created_at: i64,
}
