//! Built-in benchmark mode (iperf-like).
//!
//! Two modes:
//! 1. Raw throughput: send random bytes over QUIC, no disk IO.
//! 2. File realism: generate test files, send via full pipeline.

use crate::transport::quic::{self, ConnectionStats};
use crate::types::TransferStats;
use crate::{Result, SwiftDropError, TransferConfig};
use quinn::Connection;
use rand::RngCore;
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tracing::{info, debug};

/// Benchmark mode selection
#[derive(Debug, Clone, Copy)]
pub enum BenchmarkMode {
    RawThroughput,
    FileRealism,
}

/// Benchmark profile for file realism tests
#[derive(Debug, Clone, Copy)]
pub enum BenchmarkProfile {
    /// 10,000 files, 1-100 KB each
    Small,
    /// Mixed: 100 files 1-10 MB + 5,000 files 1-100 KB + 10 files 100 MB-1 GB
    Mixed,
    /// 5 files, 1-5 GB each
    Large,
}

/// Run a raw throughput benchmark over an existing QUIC connection.
pub async fn run_raw_benchmark(
    conn: &Connection,
    data_size_bytes: u64,
) -> Result<BenchmarkResult> {
    info!("Starting raw throughput benchmark: {} bytes", data_size_bytes);
    let start = Instant::now();

    // Open a unidirectional stream
    let mut stream = conn.open_uni().await
        .map_err(|e| SwiftDropError::QuicStream(format!("Open benchmark stream: {}", e)))?;

    // Generate and send random data in 1 MB chunks
    let chunk_size = 1_048_576usize; // 1 MB
    let mut remaining = data_size_bytes;
    let mut rng = rand::thread_rng();
    let mut buf = vec![0u8; chunk_size];
    let mut bytes_sent: u64 = 0;
    let mut rtt_samples = Vec::new();

    while remaining > 0 {
        let this_chunk = remaining.min(chunk_size as u64) as usize;
        rng.fill_bytes(&mut buf[..this_chunk]);

        stream.write_all(&buf[..this_chunk]).await
            .map_err(|e| SwiftDropError::QuicStream(format!("Write benchmark data: {}", e)))?;

        bytes_sent += this_chunk as u64;
        remaining -= this_chunk as u64;

        // Sample RTT
        let rtt = conn.rtt();
        rtt_samples.push(rtt.as_secs_f64() * 1000.0);
    }

    stream.finish()
        .map_err(|e| SwiftDropError::QuicStream(format!("Finish benchmark stream: {}", e)))?;

    let duration = start.elapsed();
    let stats = quic::connection_stats(conn);

    // Compute RTT percentiles
    rtt_samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let rtt_p50 = percentile(&rtt_samples, 50);
    let rtt_p99 = percentile(&rtt_samples, 99);

    let throughput_mbps = if duration.as_secs_f64() > 0.0 {
        (bytes_sent as f64 * 8.0) / (duration.as_secs_f64() * 1_000_000.0)
    } else {
        0.0
    };
    let throughput_mbs = throughput_mbps / 8.0;

    let result = BenchmarkResult {
        mode: BenchmarkMode::RawThroughput,
        data_size_bytes: bytes_sent,
        duration,
        throughput_mbps,
        throughput_mbs,
        rtt_p50_ms: rtt_p50,
        rtt_p99_ms: rtt_p99,
        loss_percent: stats.loss_percent(),
        files_transferred: 0,
        files_per_sec: 0.0,
    };

    print_benchmark_result(&result);
    Ok(result)
}

/// Receive side of raw throughput benchmark.
pub async fn receive_raw_benchmark(conn: &Connection) -> Result<BenchmarkResult> {
    info!("Receiving raw throughput benchmark data...");
    let start = Instant::now();

    let mut stream = conn.accept_uni().await
        .map_err(|e| SwiftDropError::QuicStream(format!("Accept benchmark stream: {}", e)))?;

    let mut buf = vec![0u8; 1_048_576]; // 1 MB read buffer
    let mut bytes_received: u64 = 0;
    let mut rtt_samples = Vec::new();

    loop {
        use tokio::io::AsyncReadExt;
        match stream.read(&mut buf).await {
            Ok(Some(n)) if n > 0 => {
                bytes_received += n as u64;
                rtt_samples.push(conn.rtt().as_secs_f64() * 1000.0);
            }
            Ok(_) => break,
            Err(e) => {
                if bytes_received > 0 {
                    break; // Stream finished
                }
                return Err(SwiftDropError::QuicStream(format!(
                    "Read benchmark data: {}", e
                )));
            }
        }
    }

    let duration = start.elapsed();
    let stats = quic::connection_stats(conn);

    rtt_samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let rtt_p50 = percentile(&rtt_samples, 50);
    let rtt_p99 = percentile(&rtt_samples, 99);

    let throughput_mbps = if duration.as_secs_f64() > 0.0 {
        (bytes_received as f64 * 8.0) / (duration.as_secs_f64() * 1_000_000.0)
    } else {
        0.0
    };

    let result = BenchmarkResult {
        mode: BenchmarkMode::RawThroughput,
        data_size_bytes: bytes_received,
        duration,
        throughput_mbps,
        throughput_mbs: throughput_mbps / 8.0,
        rtt_p50_ms: rtt_p50,
        rtt_p99_ms: rtt_p99,
        loss_percent: stats.loss_percent(),
        files_transferred: 0,
        files_per_sec: 0.0,
    };

    print_benchmark_result(&result);
    Ok(result)
}

/// Generate test files for file realism benchmark.
pub async fn generate_test_files(
    output_dir: &std::path::Path,
    profile: BenchmarkProfile,
) -> Result<Vec<std::path::PathBuf>> {
    tokio::fs::create_dir_all(output_dir).await?;
    let mut paths = Vec::new();
    let mut rng = rand::thread_rng();

    let specs: Vec<(usize, u64, u64)> = match profile {
        BenchmarkProfile::Small => vec![(10_000, 1024, 102_400)],
        BenchmarkProfile::Mixed => vec![
            (5_000, 1024, 102_400),
            (100, 1_048_576, 10_485_760),
            (10, 104_857_600, 1_073_741_824),
        ],
        BenchmarkProfile::Large => vec![(5, 1_073_741_824, 5_368_709_120)],
    };

    let mut file_idx = 0;
    for (count, min_size, max_size) in specs {
        for _ in 0..count {
            let size = if min_size == max_size {
                min_size
            } else {
                min_size + (rand::random::<u64>() % (max_size - min_size))
            };

            let filename = format!("bench_{:06}.dat", file_idx);
            let path = output_dir.join(&filename);

            // Write random data in chunks to avoid huge allocations
            let mut file = tokio::fs::File::create(&path).await?;
            let mut remaining = size;
            let mut chunk = vec![0u8; 65536.min(size as usize)];
            while remaining > 0 {
                let n = remaining.min(chunk.len() as u64) as usize;
                rng.fill_bytes(&mut chunk[..n]);
                file.write_all(&chunk[..n]).await?;
                remaining -= n as u64;
            }

            paths.push(path);
            file_idx += 1;
        }
    }

    info!("Generated {} test files in {}", paths.len(), output_dir.display());
    Ok(paths)
}

/// Benchmark result
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub mode: BenchmarkMode,
    pub data_size_bytes: u64,
    pub duration: Duration,
    pub throughput_mbps: f64,
    pub throughput_mbs: f64,
    pub rtt_p50_ms: f64,
    pub rtt_p99_ms: f64,
    pub loss_percent: f64,
    pub files_transferred: u32,
    pub files_per_sec: f64,
}

/// Print formatted benchmark results.
pub fn print_benchmark_result(result: &BenchmarkResult) {
    let mode_str = match result.mode {
        BenchmarkMode::RawThroughput => "Raw Throughput",
        BenchmarkMode::FileRealism => "File Realism",
    };

    let data_str = if result.data_size_bytes >= 1_073_741_824 {
        format!("{:.2} GB", result.data_size_bytes as f64 / 1_073_741_824.0)
    } else {
        format!("{:.2} MB", result.data_size_bytes as f64 / 1_048_576.0)
    };

    println!();
    println!("═══════════════════════════════════════════");
    println!("  SwiftDrop Benchmark Results");
    println!("═══════════════════════════════════════════");
    println!("  Mode:            {}", mode_str);
    println!("  Data:            {}", data_str);
    println!("  Duration:        {:.2} s", result.duration.as_secs_f64());
    println!("  Throughput:      {:.1} MB/s", result.throughput_mbs);
    println!("  Throughput:      {:.1} Mbps", result.throughput_mbps);
    println!("  RTT (p50):       {:.1} ms", result.rtt_p50_ms);
    println!("  RTT (p99):       {:.1} ms", result.rtt_p99_ms);
    println!("  Packet Loss:     {:.2}%", result.loss_percent);
    if result.files_transferred > 0 {
        println!("  Files:           {}", result.files_transferred);
        println!("  Files/sec:       {:.1}", result.files_per_sec);
    }
    println!("═══════════════════════════════════════════");
    println!();
}

/// Compute a percentile from a sorted slice.
fn percentile(sorted: &[f64], p: usize) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = (p as f64 / 100.0 * (sorted.len() - 1) as f64) as usize;
    sorted[idx.min(sorted.len() - 1)]
}
