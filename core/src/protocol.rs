//! Generated protobuf types and message handling.

/// Include generated protobuf code
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/swiftdrop.rs"));
}

use crate::{Result, SwiftDropError, MAX_CONTROL_MSG_SIZE};
use bytes::{Buf, BufMut, BytesMut};
use hmac::{Hmac, Mac};
use prost::Message;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Encode a control message with length prefix and HMAC
pub fn encode_control_message(
    msg: &proto::ControlMessage,
    session_key: Option<&[u8; 32]>,
) -> Result<Vec<u8>> {
    let mut payload = msg.encode_to_vec();

    // If we have a session key, compute HMAC over the payload (excluding the hmac field itself)
    if let Some(key) = session_key {
        let mut mac = HmacSha256::new_from_slice(key)
            .map_err(|e| SwiftDropError::Protocol(format!("HMAC init failed: {}", e)))?;
        mac.update(&payload);
        let hmac_bytes = mac.finalize().into_bytes();

        // Re-encode with HMAC set
        let mut msg_with_hmac = msg.clone();
        msg_with_hmac.hmac = hmac_bytes.to_vec();
        payload = msg_with_hmac.encode_to_vec();
    }

    // Length-prefix: 4-byte LE length + payload
    let mut buf = Vec::with_capacity(4 + payload.len());
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(&payload);
    Ok(buf)
}

/// Decode a length-prefixed control message, optionally verifying HMAC
pub fn decode_control_message(
    data: &[u8],
    session_key: Option<&[u8; 32]>,
) -> Result<proto::ControlMessage> {
    if data.len() < 4 {
        return Err(SwiftDropError::Protocol("Message too short".into()));
    }

    let len = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    if len > MAX_CONTROL_MSG_SIZE {
        return Err(SwiftDropError::Protocol(format!(
            "Message too large: {} bytes",
            len
        )));
    }
    if data.len() < 4 + len {
        return Err(SwiftDropError::Protocol("Incomplete message".into()));
    }

    let msg = proto::ControlMessage::decode(&data[4..4 + len])
        .map_err(|e| SwiftDropError::Serialization(format!("Protobuf decode error: {}", e)))?;

    // Verify HMAC if session key provided and HMAC present
    if let Some(key) = session_key {
        if !msg.hmac.is_empty() {
            let received_hmac = msg.hmac.clone();
            let mut msg_no_hmac = msg.clone();
            msg_no_hmac.hmac = Vec::new();
            let payload = msg_no_hmac.encode_to_vec();

            let mut mac = HmacSha256::new_from_slice(key)
                .map_err(|e| SwiftDropError::Protocol(format!("HMAC init failed: {}", e)))?;
            mac.update(&payload);
            mac.verify_slice(&received_hmac)
                .map_err(|_| SwiftDropError::AuthFailed("HMAC verification failed".into()))?;
        }
    }

    Ok(msg)
}

/// Create a new control message with sequence and timestamp
pub fn new_control_message(
    sequence: u64,
    payload: proto::control_message::Payload,
) -> proto::ControlMessage {
    let nonce: [u8; 16] = rand::random();
    proto::ControlMessage {
        sequence,
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64,
        nonce: nonce.to_vec(),
        hmac: Vec::new(),
        payload: Some(payload),
    }
}

// ── Bundle wire format ──────────────────────────────────────────────────

/// Frame types for the binary data plane
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FrameType {
    BundleHeader = 0x01,
    EntryHeader = 0x02,
    ChunkData = 0x03,
    EntryFooter = 0x04,
    BundleFooter = 0x05,
    Abort = 0xFF,
}

impl FrameType {
    pub fn from_u8(v: u8) -> Result<Self> {
        match v {
            0x01 => Ok(Self::BundleHeader),
            0x02 => Ok(Self::EntryHeader),
            0x03 => Ok(Self::ChunkData),
            0x04 => Ok(Self::EntryFooter),
            0x05 => Ok(Self::BundleFooter),
            0xFF => Ok(Self::Abort),
            _ => Err(SwiftDropError::Protocol(format!(
                "Unknown frame type: 0x{:02x}",
                v
            ))),
        }
    }
}

/// Frame header: type (1 byte) + payload length (4 bytes LE)
pub const FRAME_HEADER_SIZE: usize = 5;

/// Write a frame header
pub fn write_frame_header(buf: &mut Vec<u8>, frame_type: FrameType, payload_len: u32) {
    buf.push(frame_type as u8);
    buf.extend_from_slice(&payload_len.to_le_bytes());
}

/// Read a frame header from a buffer
pub fn read_frame_header(data: &[u8]) -> Result<(FrameType, u32)> {
    if data.len() < FRAME_HEADER_SIZE {
        return Err(SwiftDropError::Protocol("Incomplete frame header".into()));
    }
    let frame_type = FrameType::from_u8(data[0])?;
    let len = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
    Ok((frame_type, len))
}

/// Bundle header payload
#[derive(Debug, Clone)]
pub struct BundleHeaderData {
    pub version: u8,
    pub session_id: [u8; 16],
    pub transfer_id: [u8; 16],
    pub total_entries: u64,
    pub total_bytes: u64,
    pub flags: u8,
}

impl BundleHeaderData {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(4 + 1 + 16 + 16 + 8 + 8 + 1);
        buf.extend_from_slice(&crate::BUNDLE_MAGIC);
        buf.push(self.version);
        buf.extend_from_slice(&self.session_id);
        buf.extend_from_slice(&self.transfer_id);
        buf.extend_from_slice(&self.total_entries.to_le_bytes());
        buf.extend_from_slice(&self.total_bytes.to_le_bytes());
        buf.push(self.flags);
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 54 {
            return Err(SwiftDropError::Protocol("BundleHeader too short".into()));
        }
        if &data[0..4] != &crate::BUNDLE_MAGIC {
            return Err(SwiftDropError::Protocol("Invalid bundle magic".into()));
        }
        let mut session_id = [0u8; 16];
        let mut transfer_id = [0u8; 16];
        session_id.copy_from_slice(&data[5..21]);
        transfer_id.copy_from_slice(&data[21..37]);
        Ok(Self {
            version: data[4],
            session_id,
            transfer_id,
            total_entries: u64::from_le_bytes(data[37..45].try_into().unwrap()),
            total_bytes: u64::from_le_bytes(data[45..53].try_into().unwrap()),
            flags: data[53],
        })
    }
}

/// Entry header payload
#[derive(Debug, Clone)]
pub struct EntryHeaderData {
    pub file_index: u32,
    pub path: String,
    pub entry_type: u8,
    pub size: u64,
    pub mtime_ms: i64,
    pub permissions: u32,
    pub chunk_size: u32,
    pub chunk_count: u32,
}

impl EntryHeaderData {
    pub fn encode(&self) -> Vec<u8> {
        let path_bytes = self.path.as_bytes();
        let mut buf = Vec::with_capacity(4 + 2 + path_bytes.len() + 1 + 8 + 8 + 4 + 4 + 4);
        buf.extend_from_slice(&self.file_index.to_le_bytes());
        buf.extend_from_slice(&(path_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(path_bytes);
        buf.push(self.entry_type);
        buf.extend_from_slice(&self.size.to_le_bytes());
        buf.extend_from_slice(&self.mtime_ms.to_le_bytes());
        buf.extend_from_slice(&self.permissions.to_le_bytes());
        buf.extend_from_slice(&self.chunk_size.to_le_bytes());
        buf.extend_from_slice(&self.chunk_count.to_le_bytes());
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 6 {
            return Err(SwiftDropError::Protocol("EntryHeader too short".into()));
        }
        let file_index = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let path_len = u16::from_le_bytes(data[4..6].try_into().unwrap()) as usize;
        let min_len = 6 + path_len + 1 + 8 + 8 + 4 + 4 + 4;
        if data.len() < min_len {
            return Err(SwiftDropError::Protocol("EntryHeader incomplete".into()));
        }
        let path = String::from_utf8(data[6..6 + path_len].to_vec())
            .map_err(|e| SwiftDropError::Protocol(format!("Invalid path UTF-8: {}", e)))?;
        let offset = 6 + path_len;
        Ok(Self {
            file_index,
            path,
            entry_type: data[offset],
            size: u64::from_le_bytes(data[offset + 1..offset + 9].try_into().unwrap()),
            mtime_ms: i64::from_le_bytes(data[offset + 9..offset + 17].try_into().unwrap()),
            permissions: u32::from_le_bytes(data[offset + 17..offset + 21].try_into().unwrap()),
            chunk_size: u32::from_le_bytes(data[offset + 21..offset + 25].try_into().unwrap()),
            chunk_count: u32::from_le_bytes(data[offset + 25..offset + 29].try_into().unwrap()),
        })
    }
}

/// Chunk data payload
#[derive(Debug, Clone)]
pub struct ChunkDataFrame {
    pub file_index: u32,
    pub chunk_index: u32,
    pub data: Vec<u8>,
    pub blake3_hash: [u8; 32],
}

impl ChunkDataFrame {
    pub fn header_size() -> usize {
        4 + 4 + 4 // file_index + chunk_index + data_len
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(4 + 4 + 4 + self.data.len() + 32);
        buf.extend_from_slice(&self.file_index.to_le_bytes());
        buf.extend_from_slice(&self.chunk_index.to_le_bytes());
        buf.extend_from_slice(&(self.data.len() as u32).to_le_bytes());
        buf.extend_from_slice(&self.data);
        buf.extend_from_slice(&self.blake3_hash);
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 12 {
            return Err(SwiftDropError::Protocol("ChunkData too short".into()));
        }
        let file_index = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let chunk_index = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let data_len = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if data.len() < 12 + data_len + 32 {
            return Err(SwiftDropError::Protocol("ChunkData incomplete".into()));
        }
        let chunk_data = data[12..12 + data_len].to_vec();
        let mut blake3_hash = [0u8; 32];
        blake3_hash.copy_from_slice(&data[12 + data_len..12 + data_len + 32]);
        Ok(Self {
            file_index,
            chunk_index,
            data: chunk_data,
            blake3_hash,
        })
    }
}

/// Entry footer payload
#[derive(Debug, Clone)]
pub struct EntryFooterData {
    pub file_index: u32,
    pub blake3_file_hash: [u8; 32],
}

impl EntryFooterData {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(36);
        buf.extend_from_slice(&self.file_index.to_le_bytes());
        buf.extend_from_slice(&self.blake3_file_hash);
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 36 {
            return Err(SwiftDropError::Protocol("EntryFooter too short".into()));
        }
        let file_index = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&data[4..36]);
        Ok(Self {
            file_index,
            blake3_file_hash: hash,
        })
    }
}

/// Bundle footer payload
#[derive(Debug, Clone)]
pub struct BundleFooterData {
    pub entry_count: u64,
    pub total_bytes: u64,
    pub blake3_bundle: [u8; 32],
}

impl BundleFooterData {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(48);
        buf.extend_from_slice(&self.entry_count.to_le_bytes());
        buf.extend_from_slice(&self.total_bytes.to_le_bytes());
        buf.extend_from_slice(&self.blake3_bundle);
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 48 {
            return Err(SwiftDropError::Protocol("BundleFooter too short".into()));
        }
        let entry_count = u64::from_le_bytes(data[0..8].try_into().unwrap());
        let total_bytes = u64::from_le_bytes(data[8..16].try_into().unwrap());
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&data[16..48]);
        Ok(Self {
            entry_count,
            total_bytes,
            blake3_bundle: hash,
        })
    }
}
