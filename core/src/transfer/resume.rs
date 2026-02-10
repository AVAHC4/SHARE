//! Resume map management: track which chunks have been received per file.

use crate::types::{FileResumeState, ResumeMap};
use crate::{Result, SwiftDropError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{info, warn, debug};

/// Resume manager persists and loads resume maps.
pub struct ResumeManager {
    storage_dir: PathBuf,
}

impl ResumeManager {
    /// Create a resume manager with the given storage directory.
    pub fn new(storage_dir: PathBuf) -> Self {
        Self { storage_dir }
    }

    /// Save a resume map to disk.
    pub async fn save(&self, map: &ResumeMap) -> Result<()> {
        fs::create_dir_all(&self.storage_dir).await?;
        let filename = format!(
            "{}_{}.json",
            hex_encode(&map.session_id),
            hex_encode(&map.transfer_id),
        );
        let path = self.storage_dir.join(filename);
        let data = serde_json::to_vec_pretty(map)
            .map_err(|e| SwiftDropError::Serialization(format!("Resume map serialize: {}", e)))?;
        fs::write(&path, data).await?;
        debug!("Saved resume map to {}", path.display());
        Ok(())
    }

    /// Load a resume map by session and transfer ID.
    pub async fn load(
        &self,
        session_id: &[u8; 16],
        transfer_id: &[u8; 16],
    ) -> Result<Option<ResumeMap>> {
        let filename = format!(
            "{}_{}.json",
            hex_encode(session_id),
            hex_encode(transfer_id),
        );
        let path = self.storage_dir.join(filename);

        if !path.exists() {
            return Ok(None);
        }

        let data = fs::read(&path).await?;
        let map: ResumeMap = serde_json::from_slice(&data)
            .map_err(|e| SwiftDropError::Serialization(format!("Resume map deserialize: {}", e)))?;

        // Check age: pruned after 24 hours
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        if now - map.created_at > 24 * 60 * 60 * 1000 {
            info!("Resume map expired, removing");
            let _ = fs::remove_file(&path).await;
            return Ok(None);
        }

        debug!("Loaded resume map from {}", path.display());
        Ok(Some(map))
    }

    /// Delete a resume map (called on successful completion).
    pub async fn delete(
        &self,
        session_id: &[u8; 16],
        transfer_id: &[u8; 16],
    ) -> Result<()> {
        let filename = format!(
            "{}_{}.json",
            hex_encode(session_id),
            hex_encode(transfer_id),
        );
        let path = self.storage_dir.join(filename);
        if path.exists() {
            fs::remove_file(&path).await?;
            debug!("Deleted resume map {}", path.display());
        }
        Ok(())
    }

    /// Prune expired resume maps (older than 24 hours).
    pub async fn prune(&self) -> Result<usize> {
        let mut pruned = 0;
        if let Ok(mut entries) = fs::read_dir(&self.storage_dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                if let Ok(metadata) = entry.metadata().await {
                    if let Ok(modified) = metadata.modified() {
                        let age = std::time::SystemTime::now()
                            .duration_since(modified)
                            .unwrap_or_default();
                        if age > std::time::Duration::from_secs(24 * 60 * 60) {
                            let _ = fs::remove_file(entry.path()).await;
                            pruned += 1;
                        }
                    }
                }
            }
        }
        if pruned > 0 {
            info!("Pruned {} expired resume maps", pruned);
        }
        Ok(pruned)
    }
}

/// Create a new resume map for a transfer.
pub fn create_resume_map(
    session_id: [u8; 16],
    transfer_id: [u8; 16],
    files: &[(String, u64, u32)], // (path, size, chunk_count)
) -> ResumeMap {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let mut entries = HashMap::new();
    for (path, size, chunk_count) in files {
        entries.insert(
            path.clone(),
            FileResumeState {
                path: path.clone(),
                expected_size: *size,
                expected_file_hash: None,
                chunks_received: vec![false; *chunk_count as usize],
                chunk_hashes: vec![None; *chunk_count as usize],
                bytes_written: 0,
            },
        );
    }

    ResumeMap {
        session_id,
        transfer_id,
        entries,
        created_at: now,
    }
}

/// Convert a chunks_received bitmap to a compact byte vector.
pub fn bitmap_to_bytes(bitmap: &[bool]) -> Vec<u8> {
    let byte_count = (bitmap.len() + 7) / 8;
    let mut bytes = vec![0u8; byte_count];
    for (i, &received) in bitmap.iter().enumerate() {
        if received {
            bytes[i / 8] |= 1 << (i % 8);
        }
    }
    bytes
}

/// Convert a compact byte vector back to a chunks_received bitmap.
pub fn bytes_to_bitmap(bytes: &[u8], total_chunks: usize) -> Vec<bool> {
    let mut bitmap = vec![false; total_chunks];
    for i in 0..total_chunks {
        if i / 8 < bytes.len() {
            bitmap[i] = (bytes[i / 8] >> (i % 8)) & 1 == 1;
        }
    }
    bitmap
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitmap_roundtrip() {
        let bitmap = vec![true, false, true, true, false, false, true, false, true];
        let bytes = bitmap_to_bytes(&bitmap);
        let restored = bytes_to_bitmap(&bytes, bitmap.len());
        assert_eq!(bitmap, restored);
    }

    #[test]
    fn test_bitmap_empty() {
        let bitmap: Vec<bool> = vec![];
        let bytes = bitmap_to_bytes(&bitmap);
        assert!(bytes.is_empty());
    }

    #[test]
    fn test_bitmap_all_true() {
        let bitmap = vec![true; 16];
        let bytes = bitmap_to_bytes(&bitmap);
        assert_eq!(bytes, vec![0xFF, 0xFF]);
        let restored = bytes_to_bitmap(&bytes, 16);
        assert_eq!(bitmap, restored);
    }

    #[test]
    fn test_create_resume_map() {
        let map = create_resume_map(
            [0u8; 16],
            [1u8; 16],
            &[("file.txt".into(), 1000, 4)],
        );
        assert_eq!(map.entries.len(), 1);
        let state = map.entries.get("file.txt").unwrap();
        assert_eq!(state.chunks_received.len(), 4);
        assert!(!state.chunks_received[0]);
    }
}
