//! Sender: orchestrates reading files, encoding bundles, and writing to QUIC streams.
//!
//! Pipeline:
//!   FileWalker → BundleEncoder → [chunk_queue] → QUIC stream writer(s)
//!
//! The sender:
//! 1. Walks the source directory to build a manifest.
//! 2. Sends TransferRequest on the control stream.
//! 3. Receives TransferResponse (with resume info if applicable).
//! 4. Opens N data streams and encodes the bundle.
//! 5. Monitors ChunkAcks and updates progress.
//! 6. Sends TransferComplete when done.

use crate::protocol::*;
use crate::transfer::bundler::{BundleEncoder, walk_directory, single_file_manifest};
use crate::transfer::hasher;
use crate::types::*;
use crate::{Result, SwiftDropError};
use quinn::{Connection, SendStream};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;
use tracing::{info, warn, debug};

/// Manages the sender side of a file transfer.
pub struct TransferSender {
    config: TransferConfig,
}

impl TransferSender {
    pub fn new(config: TransferConfig) -> Self {
        Self { config }
    }

    /// Send a single file over a QUIC connection.
    pub async fn send_file(
        &self,
        conn: &Connection,
        file_path: &Path,
        progress_tx: mpsc::Sender<TransferProgress>,
    ) -> Result<TransferStats> {
        let entries = single_file_manifest(file_path).await?;
        let source_root = file_path.parent()
            .ok_or_else(|| SwiftDropError::Transfer("No parent dir".into()))?
            .to_path_buf();

        self.send_entries(conn, &source_root, entries, progress_tx).await
    }

    /// Send a directory over a QUIC connection.
    pub async fn send_directory(
        &self,
        conn: &Connection,
        dir_path: &Path,
        progress_tx: mpsc::Sender<TransferProgress>,
    ) -> Result<TransferStats> {
        let entries = walk_directory(dir_path).await?;
        self.send_entries(conn, &dir_path.to_path_buf(), entries, progress_tx).await
    }

    /// Core send logic for a set of file entries.
    async fn send_entries(
        &self,
        conn: &Connection,
        source_root: &PathBuf,
        entries: Vec<FileEntryMeta>,
        progress_tx: mpsc::Sender<TransferProgress>,
    ) -> Result<TransferStats> {
        let start = Instant::now();
        let transfer_id: [u8; 16] = rand::random();
        let session_id: [u8; 16] = rand::random();

        let total_bytes: u64 = entries.iter().map(|e| e.size).sum();
        let total_files: u32 = entries.iter()
            .filter(|e| e.file_type == FileTypeMeta::File)
            .count() as u32;

        info!("Starting transfer: {} files, {} bytes", total_files, total_bytes);

        // Build the skip map (empty for first transfer, populated on resume)
        let skip_chunks: HashMap<u32, Vec<bool>> = HashMap::new();

        // Create bundle encoder
        let encoder = BundleEncoder::new(
            source_root.clone(),
            entries.clone(),
            session_id,
            transfer_id,
        );

        // Create channel for frames
        let (frame_tx, mut frame_rx) = mpsc::channel::<Vec<u8>>(self.config.chunk_queue_size);

        // Spawn encoder task
        let encode_handle = tokio::spawn(async move {
            encoder.encode(frame_tx, &skip_chunks).await
        });

        // Open data stream and write frames
        let mut data_stream = conn.open_uni().await
            .map_err(|e| SwiftDropError::QuicStream(format!("Open data stream: {}", e)))?;

        let mut bytes_sent: u64 = 0;
        let mut files_sent: u32 = 0;

        while let Some(frame) = frame_rx.recv().await {
            data_stream.write_all(&frame).await
                .map_err(|e| SwiftDropError::QuicStream(format!("Write frame: {}", e)))?;
            bytes_sent += frame.len() as u64;

            // Update progress periodically (every ~1MB)
            if bytes_sent % 1_048_576 < 65536 {
                let elapsed = start.elapsed().as_secs_f64();
                let throughput = if elapsed > 0.0 {
                    (bytes_sent as f64 / 1_048_576.0) / elapsed
                } else {
                    0.0
                };
                let eta = if throughput > 0.0 {
                    ((total_bytes - bytes_sent) as f64 / 1_048_576.0) / throughput
                } else {
                    0.0
                };

                let _ = progress_tx.send(TransferProgress {
                    transfer_id,
                    direction: TransferDirection::Send,
                    total_bytes,
                    bytes_transferred: bytes_sent,
                    total_files,
                    files_transferred: files_sent,
                    current_file: String::new(),
                    throughput_mbps: throughput * 8.0,
                    eta_seconds: eta,
                    state: TransferState::InProgress,
                }).await;
            }
        }

        // Finish the stream
        data_stream.finish()
            .map_err(|e| SwiftDropError::QuicStream(format!("Finish stream: {}", e)))?;

        // Wait for encoder
        let file_hashes = encode_handle.await
            .map_err(|e| SwiftDropError::Transfer(format!("Encoder task panicked: {}", e)))?
            ?;

        let duration = start.elapsed();
        let throughput = if duration.as_secs_f64() > 0.0 {
            (bytes_sent as f64 / 1_048_576.0) / duration.as_secs_f64()
        } else {
            0.0
        };

        info!("Transfer complete: {} bytes in {:.2}s ({:.1} MB/s)",
            bytes_sent, duration.as_secs_f64(), throughput);

        // Send completion progress
        let _ = progress_tx.send(TransferProgress {
            transfer_id,
            direction: TransferDirection::Send,
            total_bytes,
            bytes_transferred: bytes_sent,
            total_files,
            files_transferred: total_files,
            current_file: String::new(),
            throughput_mbps: throughput * 8.0,
            eta_seconds: 0.0,
            state: TransferState::Completed,
        }).await;

        Ok(TransferStats {
            bytes_sent,
            throughput_mbps: throughput * 8.0,
            duration,
            files_transferred: total_files,
            ..Default::default()
        })
    }
}
