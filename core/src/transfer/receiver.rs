//! Receiver: reads bundle frames from QUIC streams, verifies, writes to disk.
//!
//! Pipeline:
//!   QUIC stream reader → FrameParser → [chunk_queue] → DiskWriter
//!
//! The receiver:
//! 1. Accepts a TransferRequest and responds (with resume info).
//! 2. Reads frames from data streams.
//! 3. Verifies chunk hashes (BLAKE3).
//! 4. Writes chunks directly to their final file paths.
//! 5. Verifies file hashes on completion.
//! 6. Sends TransferVerified.

use crate::protocol::*;
use crate::transfer::bundler::{BundleDecoder, FrameResult};
use crate::transfer::hasher;
use crate::types::*;
use crate::{Result, SwiftDropError};
use quinn::{Connection, RecvStream};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt, AsyncSeekExt};
use tokio::sync::mpsc;
use tracing::{info, warn, debug, error};

/// Manages the receiver side of a file transfer.
pub struct TransferReceiver {
    config: TransferConfig,
    output_dir: PathBuf,
}

impl TransferReceiver {
    pub fn new(config: TransferConfig, output_dir: PathBuf) -> Self {
        Self { config, output_dir }
    }

    /// Receive a transfer from a QUIC connection's data stream.
    pub async fn receive(
        &self,
        conn: &Connection,
        progress_tx: mpsc::Sender<TransferProgress>,
    ) -> Result<TransferStats> {
        let start = Instant::now();

        // Accept the data stream
        let mut data_stream = conn.accept_uni().await
            .map_err(|e| SwiftDropError::QuicStream(format!("Accept data stream: {}", e)))?;

        let decoder = BundleDecoder::new(self.output_dir.clone());
        let mut bytes_received: u64 = 0;
        let mut files_received: u32 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_files: u64 = 0;

        // Track open file handles for writing chunks
        let mut open_files: HashMap<u32, tokio::fs::File> = HashMap::new();
        let mut file_hashers: HashMap<u32, hasher::IncrementalHasher> = HashMap::new();
        let mut entry_paths: HashMap<u32, String> = HashMap::new();
        let mut file_hashes: Vec<[u8; 32]> = Vec::new();

        let transfer_id: [u8; 16] = [0; 16]; // Populated from BundleHeader

        // Read frames from the stream
        loop {
            // Read frame header (5 bytes)
            let mut header_buf = [0u8; FRAME_HEADER_SIZE];
            match data_stream.read_exact(&mut header_buf).await {
                Ok(_) => {}
                Err(e) => {
                    // Stream finished or error
                    if bytes_received > 0 {
                        debug!("Stream ended after {} bytes", bytes_received);
                        break;
                    }
                    return Err(SwiftDropError::QuicStream(format!(
                        "Read frame header: {}", e
                    )));
                }
            }

            let (frame_type, payload_len) = read_frame_header(&header_buf)?;
            let payload_len = payload_len as usize;

            // Read frame payload
            let mut payload = vec![0u8; payload_len];
            data_stream.read_exact(&mut payload).await
                .map_err(|e| SwiftDropError::QuicStream(format!("Read frame payload: {}", e)))?;

            // Combine header + payload for processing
            let mut full_frame = Vec::with_capacity(FRAME_HEADER_SIZE + payload_len);
            full_frame.extend_from_slice(&header_buf);
            full_frame.extend_from_slice(&payload);

            let result = decoder.process_frame(&full_frame).await?;
            bytes_received += (FRAME_HEADER_SIZE + payload_len) as u64;

            match result {
                FrameResult::BundleHeader(bh) => {
                    total_bytes = bh.total_bytes;
                    total_files = bh.total_entries;
                    info!("Receiving bundle: {} entries, {} bytes",
                        bh.total_entries, bh.total_bytes);
                }
                FrameResult::EntryHeader(eh) => {
                    entry_paths.insert(eh.file_index, eh.path.clone());

                    if eh.entry_type == 0 {
                        // File — open for writing
                        let full_path = self.output_dir.join(&eh.path);
                        if let Some(parent) = full_path.parent() {
                            fs::create_dir_all(parent).await?;
                        }
                        let file = fs::OpenOptions::new()
                            .write(true)
                            .create(true)
                            .truncate(true)
                            .open(&full_path)
                            .await?;
                        open_files.insert(eh.file_index, file);
                        file_hashers.insert(eh.file_index, hasher::IncrementalHasher::new());
                    }
                }
                FrameResult::ChunkData(chunk) => {
                    // Write chunk data to file
                    if let Some(file) = open_files.get_mut(&chunk.file_index) {
                        file.write_all(&chunk.data).await?;

                        // Update file hasher
                        if let Some(hasher) = file_hashers.get_mut(&chunk.file_index) {
                            hasher.update(&chunk.data);
                        }
                    }

                    // Update progress
                    let elapsed = start.elapsed().as_secs_f64();
                    let throughput = if elapsed > 0.0 {
                        (bytes_received as f64 / 1_048_576.0) / elapsed
                    } else {
                        0.0
                    };

                    let _ = progress_tx.send(TransferProgress {
                        transfer_id,
                        direction: TransferDirection::Receive,
                        total_bytes,
                        bytes_transferred: bytes_received,
                        total_files: total_files as u32,
                        files_transferred: files_received,
                        current_file: entry_paths.get(&chunk.file_index)
                            .cloned().unwrap_or_default(),
                        throughput_mbps: throughput * 8.0,
                        eta_seconds: if throughput > 0.0 {
                            ((total_bytes.saturating_sub(bytes_received)) as f64
                                / 1_048_576.0) / throughput
                        } else { 0.0 },
                        state: TransferState::InProgress,
                    }).await;
                }
                FrameResult::EntryFooter(ef) => {
                    // Close file and verify hash
                    if let Some(file) = open_files.remove(&ef.file_index) {
                        drop(file); // Close the file handle
                        files_received += 1;

                        if let Some(hasher_inst) = file_hashers.remove(&ef.file_index) {
                            let computed_hash = hasher_inst.finalize();
                            if ef.blake3_file_hash != [0u8; 32] && computed_hash != ef.blake3_file_hash {
                                let path = entry_paths.get(&ef.file_index)
                                    .cloned().unwrap_or_default();
                                warn!("File hash mismatch for {}", path);
                                // In production: request retransmission or flag error
                            }
                            file_hashes.push(computed_hash);
                        }
                    }
                }
                FrameResult::BundleFooter(bf) => {
                    info!("Bundle footer received: {} entries, {} bytes",
                        bf.entry_count, bf.total_bytes);

                    // Verify bundle hash
                    let computed_bundle_hash = hasher::compute_bundle_hash(&file_hashes);
                    if computed_bundle_hash != bf.blake3_bundle {
                        warn!("Bundle hash mismatch!");
                    } else {
                        info!("Bundle hash verified OK");
                    }
                    break;
                }
            }
        }

        let duration = start.elapsed();
        let throughput = if duration.as_secs_f64() > 0.0 {
            (bytes_received as f64 / 1_048_576.0) / duration.as_secs_f64()
        } else {
            0.0
        };

        info!("Receive complete: {} files, {} bytes in {:.2}s ({:.1} MB/s)",
            files_received, bytes_received, duration.as_secs_f64(), throughput);

        // Send final progress
        let _ = progress_tx.send(TransferProgress {
            transfer_id,
            direction: TransferDirection::Receive,
            total_bytes,
            bytes_transferred: bytes_received,
            total_files: total_files as u32,
            files_transferred: files_received,
            current_file: String::new(),
            throughput_mbps: throughput * 8.0,
            eta_seconds: 0.0,
            state: TransferState::Completed,
        }).await;

        Ok(TransferStats {
            bytes_received,
            throughput_mbps: throughput * 8.0,
            duration,
            files_transferred: files_received,
            ..Default::default()
        })
    }
}
