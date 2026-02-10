use thiserror::Error;

#[derive(Error, Debug)]
pub enum SwiftDropError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("QUIC connection error: {0}")]
    QuicConnection(String),

    #[error("QUIC stream error: {0}")]
    QuicStream(String),

    #[error("TLS error: {0}")]
    Tls(String),

    #[error("Protocol error: {0}")]
    Protocol(String),

    #[error("Authentication failed: {0}")]
    AuthFailed(String),

    #[error("Pairing failed: {0}")]
    PairingFailed(String),

    #[error("Transfer error: {0}")]
    Transfer(String),

    #[error("Hash mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },

    #[error("Resume error: {0}")]
    Resume(String),

    #[error("Discovery error: {0}")]
    Discovery(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Timeout: {0}")]
    Timeout(String),

    #[error("Cancelled: {0}")]
    Cancelled(String),

    #[error("Disk full")]
    DiskFull,

    #[error("Path traversal attempt: {0}")]
    PathTraversal(String),

    #[error("Capacity exceeded: {0}")]
    CapacityExceeded(String),

    #[error("Version mismatch: local={local}, remote={remote}")]
    VersionMismatch { local: u32, remote: u32 },
}

pub type Result<T> = std::result::Result<T, SwiftDropError>;

/// Error codes matching the protocol spec
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ErrorCode {
    Unknown = 1000,
    VersionMismatch = 1001,
    AuthFailed = 1002,
    TransferRejected = 1003,
    DiskFull = 1004,
    FileNotFound = 1005,
    HashMismatch = 1006,
    Timeout = 1007,
    Cancelled = 1008,
}

impl ErrorCode {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1001 => Self::VersionMismatch,
            1002 => Self::AuthFailed,
            1003 => Self::TransferRejected,
            1004 => Self::DiskFull,
            1005 => Self::FileNotFound,
            1006 => Self::HashMismatch,
            1007 => Self::Timeout,
            1008 => Self::Cancelled,
            _ => Self::Unknown,
        }
    }
}
