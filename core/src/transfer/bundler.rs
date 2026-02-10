//! Bundle stream encoder/decoder for the data plane.
//!
//! The bundler converts a list of files/folders into a streaming binary
//! format. Each file is split into chunks, hashed with BLAKE3, and
//! framed for efficient network transmission.
//!
//! Key design: no buffering of whole files. Chunks are read from disk,
//! hashed, and written to the stream in a pipelined fashion.

use crate::protocol::*;
use crate::transfer::hasher;
use crate::types::*;
use crate::{Result, SwiftDropError, BUNDLE_MAGIC};
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

/// Walks a directory tree and yields file entries for the manifest.
pub async fn walk_directory(root: &Path) -> Result<Vec<FileEntryMeta>> {
    let mut entries = Vec::new();
    let root = root.canonicalize()
        .map_err(|e| SwiftDropError::Io(e))?;
    walk_recursive(&root, &root, &mut entries).await?;
    Ok(entries)
}

fn walk_recursive<'a>(
    root: &'a Path,
    current: &'a Path,
    entries: &'a mut Vec<FileEntryMeta>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
    Box::pin(async move {
    // We avoid the async_recursion dep by using a stack-based approach
    // but for clarity in the skeleton, we'll use a simple recursive async
    let mut read_dir = fs::read_dir(current).await?;
    while let Some(entry) = read_dir.next_entry().await? {
        let path = entry.path();
        let relative = path.strip_prefix(root)
            .map_err(|e| SwiftDropError::Transfer(format!("Path strip failed: {}", e)))?
            .to_string_lossy()
            .replace('\\', "/");

        // Path sanitization: prevent traversal
        if relative.contains("..") {
            return Err(SwiftDropError::PathTraversal(relative));
        }

        let metadata = entry.metadata().await?;

        if metadata.is_dir() {
            entries.push(FileEntryMeta {
                relative_path: relative.clone(),
                file_type: FileTypeMeta::Directory,
                size: 0,
                mtime_ms: metadata.modified()
                    .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64)
                    .unwrap_or(0),
                permissions: 0o755,
                chunk_size: 0,
                chunk_count: 0,
                blake3_hash: None,
            });
            // Recurse
            walk_recursive(root, &path, entries).await?;
        } else if metadata.is_file() {
            let size = metadata.len();
            let chunk_size = select_chunk_size(size, 0.0, 0.0);
            let chunk_count = if size == 0 { 0 } else { ((size + chunk_size as u64 - 1) / chunk_size as u64) as u32 };

            entries.push(FileEntryMeta {
                relative_path: relative,
                file_type: FileTypeMeta::File,
                size,
                mtime_ms: metadata.modified()
                    .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64)
                    .unwrap_or(0),
                permissions: 0o644,
                chunk_size,
                chunk_count,
                blake3_hash: None,
            });
        }
        // Skip symlinks and special files for now
    }
    Ok(())
    }) // close Box::pin(async move {
}

/// Create a manifest for a single file.
pub async fn single_file_manifest(path: &Path) -> Result<Vec<FileEntryMeta>> {
    let metadata = fs::metadata(path).await?;
    if !metadata.is_file() {
        return Err(SwiftDropError::Transfer("Not a regular file".into()));
    }

    let name = path.file_name()
        .ok_or_else(|| SwiftDropError::Transfer("No filename".into()))?
        .to_string_lossy()
        .to_string();

    let size = metadata.len();
    let chunk_size = select_chunk_size(size, 0.0, 0.0);
    let chunk_count = if size == 0 { 0 } else { ((size + chunk_size as u64 - 1) / chunk_size as u64) as u32 };

    Ok(vec![FileEntryMeta {
        relative_path: name,
        file_type: FileTypeMeta::File,
        size,
        mtime_ms: metadata.modified()
            .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64)
            .unwrap_or(0),
        permissions: 0o644,
        chunk_size,
        chunk_count,
        blake3_hash: None,
    }])
}

/// Encode bundle frames for a set of file entries and send chunks through a channel.
/// This is the "reader" side of the sender pipeline.
pub struct BundleEncoder {
    source_root: PathBuf,
    entries: Vec<FileEntryMeta>,
    session_id: [u8; 16],
    transfer_id: [u8; 16],
}

impl BundleEncoder {
    pub fn new(
        source_root: PathBuf,
        entries: Vec<FileEntryMeta>,
        session_id: [u8; 16],
        transfer_id: [u8; 16],
    ) -> Self {
        Self { source_root, entries, session_id, transfer_id }
    }

    /// Encode the bundle and send frames through the channel.
    /// Respects skip_chunks for resume support.
    pub async fn encode(
        &self,
        tx: mpsc::Sender<Vec<u8>>,
        skip_chunks: &std::collections::HashMap<u32, Vec<bool>>,
    ) -> Result<Vec<[u8; 32]>> {
        // Send BundleHeader
        let total_bytes: u64 = self.entries.iter().map(|e| e.size).sum();
        let header = BundleHeaderData {
            version: 1,
            session_id: self.session_id,
            transfer_id: self.transfer_id,
            total_entries: self.entries.len() as u64,
            total_bytes,
            flags: 0,
        };
        let header_payload = header.encode();
        let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + header_payload.len());
        write_frame_header(&mut frame, FrameType::BundleHeader, header_payload.len() as u32);
        frame.extend_from_slice(&header_payload);
        tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;

        let mut file_hashes = Vec::new();

        // Process each entry
        for (file_idx, entry) in self.entries.iter().enumerate() {
            let file_idx = file_idx as u32;

            // Send EntryHeader
            let entry_header = EntryHeaderData {
                file_index: file_idx,
                path: entry.relative_path.clone(),
                entry_type: match entry.file_type {
                    FileTypeMeta::File => 0,
                    FileTypeMeta::Directory => 1,
                    FileTypeMeta::Symlink => 2,
                },
                size: entry.size,
                mtime_ms: entry.mtime_ms,
                permissions: entry.permissions,
                chunk_size: entry.chunk_size,
                chunk_count: entry.chunk_count,
            };
            let eh_payload = entry_header.encode();
            let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + eh_payload.len());
            write_frame_header(&mut frame, FrameType::EntryHeader, eh_payload.len() as u32);
            frame.extend_from_slice(&eh_payload);
            tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;

            if entry.file_type == FileTypeMeta::Directory {
                // Directories have no data; emit footer with zero hash
                let footer = EntryFooterData {
                    file_index: file_idx,
                    blake3_file_hash: [0u8; 32],
                };
                let fp = footer.encode();
                let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + fp.len());
                write_frame_header(&mut frame, FrameType::EntryFooter, fp.len() as u32);
                frame.extend_from_slice(&fp);
                tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;
                file_hashes.push([0u8; 32]);
                continue;
            }

            // Read and chunk the file
            let file_path = self.source_root.join(&entry.relative_path);
            let mut file = tokio::fs::File::open(&file_path).await
                .map_err(|e| SwiftDropError::Io(e))?;

            let mut file_hasher = hasher::IncrementalHasher::new();
            let skip_for_file = skip_chunks.get(&file_idx);

            for chunk_idx in 0..entry.chunk_count {
                let remaining = entry.size - (chunk_idx as u64 * entry.chunk_size as u64);
                let this_chunk_size = remaining.min(entry.chunk_size as u64) as usize;

                let mut chunk_data = vec![0u8; this_chunk_size];
                file.read_exact(&mut chunk_data).await
                    .map_err(|e| SwiftDropError::Io(e))?;

                file_hasher.update(&chunk_data);

                // Check if this chunk should be skipped (already received by peer)
                let should_skip = skip_for_file
                    .map(|bm| bm.get(chunk_idx as usize).copied().unwrap_or(false))
                    .unwrap_or(false);

                if !should_skip {
                    let chunk_hash = hasher::hash_chunk(&chunk_data);
                    let chunk_frame = ChunkDataFrame {
                        file_index: file_idx,
                        chunk_index: chunk_idx,
                        data: chunk_data,
                        blake3_hash: chunk_hash,
                    };
                    let cp = chunk_frame.encode();
                    let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + cp.len());
                    write_frame_header(&mut frame, FrameType::ChunkData, cp.len() as u32);
                    frame.extend_from_slice(&cp);
                    tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;
                }
            }

            // Send EntryFooter with file hash
            let file_hash = file_hasher.finalize();
            file_hashes.push(file_hash);

            let footer = EntryFooterData {
                file_index: file_idx,
                blake3_file_hash: file_hash,
            };
            let fp = footer.encode();
            let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + fp.len());
            write_frame_header(&mut frame, FrameType::EntryFooter, fp.len() as u32);
            frame.extend_from_slice(&fp);
            tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;
        }

        // Send BundleFooter
        let bundle_hash = hasher::compute_bundle_hash(&file_hashes);
        let footer = BundleFooterData {
            entry_count: self.entries.len() as u64,
            total_bytes,
            blake3_bundle: bundle_hash,
        };
        let fp = footer.encode();
        let mut frame = Vec::with_capacity(FRAME_HEADER_SIZE + fp.len());
        write_frame_header(&mut frame, FrameType::BundleFooter, fp.len() as u32);
        frame.extend_from_slice(&fp);
        tx.send(frame).await.map_err(|_| SwiftDropError::Transfer("Channel closed".into()))?;

        Ok(file_hashes)
    }
}

/// Decode bundle frames from a stream of bytes, writing files to disk.
pub struct BundleDecoder {
    output_root: PathBuf,
}

impl BundleDecoder {
    pub fn new(output_root: PathBuf) -> Self {
        Self { output_root }
    }

    /// Process a single frame, writing data to disk as needed.
    /// Returns the frame type and any metadata extracted.
    pub async fn process_frame(&self, frame_data: &[u8]) -> Result<FrameResult> {
        if frame_data.len() < FRAME_HEADER_SIZE {
            return Err(SwiftDropError::Protocol("Frame too short".into()));
        }

        let (frame_type, payload_len) = read_frame_header(frame_data)?;
        let payload = &frame_data[FRAME_HEADER_SIZE..FRAME_HEADER_SIZE + payload_len as usize];

        match frame_type {
            FrameType::BundleHeader => {
                let header = BundleHeaderData::decode(payload)?;
                info!("Bundle: {} entries, {} bytes total",
                    header.total_entries, header.total_bytes);
                Ok(FrameResult::BundleHeader(header))
            }
            FrameType::EntryHeader => {
                let entry = EntryHeaderData::decode(payload)?;
                debug!("Entry {}: {} ({} bytes, {} chunks)",
                    entry.file_index, entry.path, entry.size, entry.chunk_count);

                // Create directory structure
                let full_path = self.output_root.join(&entry.path);
                if entry.entry_type == 1 {
                    // Directory
                    fs::create_dir_all(&full_path).await?;
                } else {
                    // File — ensure parent dirs exist
                    if let Some(parent) = full_path.parent() {
                        fs::create_dir_all(parent).await?;
                    }
                }

                Ok(FrameResult::EntryHeader(entry))
            }
            FrameType::ChunkData => {
                let chunk = ChunkDataFrame::decode(payload)?;
                // Verify chunk hash
                if !hasher::verify_chunk(&chunk.data, &chunk.blake3_hash) {
                    return Err(SwiftDropError::HashMismatch {
                        expected: format!("{:?}", chunk.blake3_hash),
                        actual: "mismatch".into(),
                    });
                }
                Ok(FrameResult::ChunkData(chunk))
            }
            FrameType::EntryFooter => {
                let footer = EntryFooterData::decode(payload)?;
                Ok(FrameResult::EntryFooter(footer))
            }
            FrameType::BundleFooter => {
                let footer = BundleFooterData::decode(payload)?;
                info!("Bundle complete: {} entries, {} bytes",
                    footer.entry_count, footer.total_bytes);
                Ok(FrameResult::BundleFooter(footer))
            }
            FrameType::Abort => {
                Err(SwiftDropError::Cancelled("Transfer aborted by sender".into()))
            }
        }
    }
}

/// Result of processing a single frame.
#[derive(Debug)]
pub enum FrameResult {
    BundleHeader(BundleHeaderData),
    EntryHeader(EntryHeaderData),
    ChunkData(ChunkDataFrame),
    EntryFooter(EntryFooterData),
    BundleFooter(BundleFooterData),
}

// We don't actually use async_recursion crate; the Box::pin in walk_recursive handles it.
// Remove the attribute macro if the compiler complains.
mod async_recursion {
    // placeholder — we use Box::pin instead
}
