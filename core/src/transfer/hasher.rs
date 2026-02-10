//! BLAKE3 hashing utilities for chunks and files.
//!
//! Design: BLAKE3 is ~3-5x faster than SHA-256 on ARM (NEON) and x86 (AVX2).
//! We hash chunks as they're read (sender) or written (receiver), overlapping
//! with network/disk IO via the pipeline architecture.

use blake3::Hasher;
use crate::{Result, SwiftDropError};
use std::path::Path;
use tokio::io::AsyncReadExt;

/// Hash a single chunk of data.
#[inline]
pub fn hash_chunk(data: &[u8]) -> [u8; 32] {
    blake3::hash(data).into()
}

/// Verify a chunk's hash matches the expected value.
#[inline]
pub fn verify_chunk(data: &[u8], expected: &[u8; 32]) -> bool {
    let actual = hash_chunk(data);
    actual == *expected
}

/// Incremental file hasher — feeds chunks to produce a final file hash.
pub struct IncrementalHasher {
    hasher: Hasher,
    bytes_hashed: u64,
}

impl IncrementalHasher {
    pub fn new() -> Self {
        Self {
            hasher: Hasher::new(),
            bytes_hashed: 0,
        }
    }

    /// Feed a chunk into the hasher.
    pub fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
        self.bytes_hashed += data.len() as u64;
    }

    /// Finalize and return the file hash.
    pub fn finalize(self) -> [u8; 32] {
        self.hasher.finalize().into()
    }

    pub fn bytes_hashed(&self) -> u64 {
        self.bytes_hashed
    }
}

/// Hash an entire file from disk asynchronously.
pub async fn hash_file(path: &Path) -> Result<[u8; 32]> {
    let mut file = tokio::fs::File::open(path).await
        .map_err(|e| SwiftDropError::Io(e))?;

    let mut hasher = Hasher::new();
    let mut buf = vec![0u8; 1_048_576]; // 1 MB read buffer

    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }

    Ok(hasher.finalize().into())
}

/// Compute a bundle hash from a list of file hashes.
/// This is the BLAKE3 hash of all file hashes concatenated.
pub fn compute_bundle_hash(file_hashes: &[[u8; 32]]) -> [u8; 32] {
    let mut hasher = Hasher::new();
    for hash in file_hashes {
        hasher.update(hash);
    }
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_chunk_deterministic() {
        let data = b"hello world";
        let h1 = hash_chunk(data);
        let h2 = hash_chunk(data);
        assert_eq!(h1, h2);
    }

    #[test]
    fn test_verify_chunk() {
        let data = b"test data for hashing";
        let hash = hash_chunk(data);
        assert!(verify_chunk(data, &hash));
        assert!(!verify_chunk(b"wrong data", &hash));
    }

    #[test]
    fn test_incremental_hasher() {
        let data = b"hello world, this is a test of incremental hashing";
        let direct_hash = hash_chunk(data);

        let mut inc = IncrementalHasher::new();
        inc.update(&data[..5]);
        inc.update(&data[5..20]);
        inc.update(&data[20..]);
        let inc_hash = inc.finalize();

        assert_eq!(direct_hash, inc_hash);
    }

    #[test]
    fn test_bundle_hash() {
        let h1 = hash_chunk(b"file1");
        let h2 = hash_chunk(b"file2");
        let bundle = compute_bundle_hash(&[h1, h2]);
        // Should be deterministic
        let bundle2 = compute_bundle_hash(&[h1, h2]);
        assert_eq!(bundle, bundle2);
        // Order matters
        let bundle3 = compute_bundle_hash(&[h2, h1]);
        assert_ne!(bundle, bundle3);
    }
}
