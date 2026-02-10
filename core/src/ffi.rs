//! FFI layer — exposes the Rust core to Kotlin (Android) and Swift (macOS).
//!
//! Uses a C-compatible API that can be wrapped by platform-specific bindings.
//! For a production system, uniffi would generate the bindings automatically.
//! This skeleton provides the API surface that both platforms consume.

use crate::types::*;
use crate::transport::quic::{QuicServer, QuicClient};
use crate::transfer::{TransferSender, TransferReceiver};
use crate::{Result, TransferConfig};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

/// Opaque handle to the SwiftDrop engine.
pub struct SwiftDropEngine {
    runtime: Runtime,
    config: TransferConfig,
}

impl SwiftDropEngine {
    /// Create a new SwiftDrop engine with default configuration.
    pub fn new(device_name: String) -> Result<Self> {
        let runtime = Runtime::new()
            .map_err(|e| crate::SwiftDropError::Io(e))?;

        let config = TransferConfig {
            device_name,
            ..Default::default()
        };

        Ok(Self { runtime, config })
    }

    /// Create with custom configuration.
    pub fn with_config(config: TransferConfig) -> Result<Self> {
        let runtime = Runtime::new()
            .map_err(|e| crate::SwiftDropError::Io(e))?;
        Ok(Self { runtime, config })
    }

    /// Start as a server (receiver), listening for incoming connections.
    pub fn start_server(&self) -> Result<ServerHandle> {
        let config = self.config.clone();
        let handle = self.runtime.block_on(async {
            let server = QuicServer::bind(&config).await?;
            Ok::<_, crate::SwiftDropError>(ServerHandle {
                port: server.local_addr().port(),
            })
        })?;
        Ok(handle)
    }

    /// Send a file to a connected peer.
    pub fn send_file(
        &self,
        peer_addr: &str,
        file_path: &str,
        progress_callback: Box<dyn Fn(TransferProgressFFI) + Send + Sync>,
    ) -> Result<TransferStatsFFI> {
        let config = self.config.clone();
        let peer = peer_addr.to_string();
        let path = file_path.to_string();

        self.runtime.block_on(async {
            let client = QuicClient::new()?;
            let addr = peer.parse()
                .map_err(|e| crate::SwiftDropError::QuicConnection(format!("Bad addr: {}", e)))?;

            let conn = client.connect(addr, 5).await?;
            let sender = TransferSender::new(config);

            let (progress_tx, mut progress_rx) = mpsc::channel(32);

            // Spawn progress forwarder
            let cb = Arc::new(progress_callback);
            let cb_clone = cb.clone();
            tokio::spawn(async move {
                while let Some(progress) = progress_rx.recv().await {
                    cb_clone(TransferProgressFFI::from(progress));
                }
            });

            let stats = sender.send_file(&conn, &PathBuf::from(&path), progress_tx).await?;
            Ok(TransferStatsFFI::from(stats))
        })
    }

    /// Send a directory to a connected peer.
    pub fn send_directory(
        &self,
        peer_addr: &str,
        dir_path: &str,
        progress_callback: Box<dyn Fn(TransferProgressFFI) + Send + Sync>,
    ) -> Result<TransferStatsFFI> {
        let config = self.config.clone();
        let peer = peer_addr.to_string();
        let path = dir_path.to_string();

        self.runtime.block_on(async {
            let client = QuicClient::new()?;
            let addr = peer.parse()
                .map_err(|e| crate::SwiftDropError::QuicConnection(format!("Bad addr: {}", e)))?;

            let conn = client.connect(addr, 5).await?;
            let sender = TransferSender::new(config);

            let (progress_tx, mut progress_rx) = mpsc::channel(32);

            let cb = Arc::new(progress_callback);
            let cb_clone = cb.clone();
            tokio::spawn(async move {
                while let Some(progress) = progress_rx.recv().await {
                    cb_clone(TransferProgressFFI::from(progress));
                }
            });

            let stats = sender.send_directory(&conn, &PathBuf::from(&path), progress_tx).await?;
            Ok(TransferStatsFFI::from(stats))
        })
    }

    /// Get QR code data for pairing.
    pub fn generate_qr_data(
        &self,
        local_ip: &str,
    ) -> Result<String> {
        let pairing = crate::security::PairingManager::new(
            self.config.device_id.0.clone(),
            self.config.device_name.clone(),
        );

        let (qr_data, _secret) = pairing.generate_qr_pairing(
            local_ip,
            None,
            self.config.quic_port,
            self.config.tcp_port,
        );

        serde_json::to_string(&qr_data)
            .map_err(|e| crate::SwiftDropError::Serialization(e.to_string()))
    }

    /// Run raw throughput benchmark.
    pub fn run_benchmark_raw(
        &self,
        peer_addr: &str,
        size_bytes: u64,
    ) -> Result<BenchmarkResultFFI> {
        let peer = peer_addr.to_string();
        self.runtime.block_on(async {
            let client = QuicClient::new()?;
            let addr = peer.parse()
                .map_err(|e| crate::SwiftDropError::QuicConnection(format!("Bad addr: {}", e)))?;
            let conn = client.connect(addr, 5).await?;
            let result = crate::benchmark::run_raw_benchmark(&conn, size_bytes).await?;
            Ok(BenchmarkResultFFI::from(result))
        })
    }

    /// Get device ID.
    pub fn device_id(&self) -> String {
        self.config.device_id.0.clone()
    }

    /// Get device name.
    pub fn device_name(&self) -> String {
        self.config.device_name.clone()
    }
}

/// Handle returned when server starts.
pub struct ServerHandle {
    pub port: u16,
}

/// FFI-safe transfer progress.
#[derive(Debug, Clone)]
pub struct TransferProgressFFI {
    pub total_bytes: u64,
    pub bytes_transferred: u64,
    pub total_files: u32,
    pub files_transferred: u32,
    pub current_file: String,
    pub throughput_mbps: f64,
    pub eta_seconds: f64,
    pub state: String,
}

impl From<TransferProgress> for TransferProgressFFI {
    fn from(p: TransferProgress) -> Self {
        Self {
            total_bytes: p.total_bytes,
            bytes_transferred: p.bytes_transferred,
            total_files: p.total_files,
            files_transferred: p.files_transferred,
            current_file: p.current_file,
            throughput_mbps: p.throughput_mbps,
            eta_seconds: p.eta_seconds,
            state: format!("{:?}", p.state),
        }
    }
}

/// FFI-safe transfer stats.
#[derive(Debug, Clone)]
pub struct TransferStatsFFI {
    pub bytes_transferred: u64,
    pub throughput_mbps: f64,
    pub duration_secs: f64,
    pub files_transferred: u32,
}

impl From<TransferStats> for TransferStatsFFI {
    fn from(s: TransferStats) -> Self {
        Self {
            bytes_transferred: s.bytes_sent + s.bytes_received,
            throughput_mbps: s.throughput_mbps,
            duration_secs: s.duration.as_secs_f64(),
            files_transferred: s.files_transferred,
        }
    }
}

/// FFI-safe benchmark result.
#[derive(Debug, Clone)]
pub struct BenchmarkResultFFI {
    pub throughput_mbps: f64,
    pub throughput_mbs: f64,
    pub rtt_p50_ms: f64,
    pub rtt_p99_ms: f64,
    pub loss_percent: f64,
    pub duration_secs: f64,
    pub data_size_bytes: u64,
}

impl From<crate::benchmark::BenchmarkResult> for BenchmarkResultFFI {
    fn from(r: crate::benchmark::BenchmarkResult) -> Self {
        Self {
            throughput_mbps: r.throughput_mbps,
            throughput_mbs: r.throughput_mbs,
            rtt_p50_ms: r.rtt_p50_ms,
            rtt_p99_ms: r.rtt_p99_ms,
            loss_percent: r.loss_percent,
            duration_secs: r.duration.as_secs_f64(),
            data_size_bytes: r.data_size_bytes,
        }
    }
}

// ── C FFI exports for direct JNI/Swift interop ──────────────────────────

/// Create a new engine. Returns an opaque pointer.
/// Caller must free with `swiftdrop_engine_free`.
#[no_mangle]
pub extern "C" fn swiftdrop_engine_new() -> *mut SwiftDropEngine {
    let name = "SwiftDrop Device".to_string();

    match SwiftDropEngine::new(name) {
        Ok(engine) => Box::into_raw(Box::new(engine)),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Free the engine.
#[no_mangle]
pub extern "C" fn swiftdrop_engine_free(engine: *mut SwiftDropEngine) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine)); }
    }
}

/// Get the device ID as a C string. Caller must free with `swiftdrop_string_free`.
#[no_mangle]
pub extern "C" fn swiftdrop_device_id(engine: *const SwiftDropEngine) -> *mut c_char {
    let engine = unsafe { &*engine };
    CString::new(engine.device_id()).unwrap().into_raw()
}

/// Free a string returned by the library.
#[no_mangle]
pub extern "C" fn swiftdrop_string_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)); }
    }
}

// ── Discovery (stub — actual mDNS done in platform layer) ──────────────

/// Start mDNS discovery (stub — iOS/macOS use NWBrowser, Android uses NSD).
/// Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_start_discovery(
    _engine: *mut SwiftDropEngine,
    _port: u16,
) -> i32 {
    // Discovery is handled natively on each platform.
    // This is a no-op stub so the symbol exists.
    0
}

/// Stop mDNS discovery (stub).
/// Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_stop_discovery(
    _engine: *mut SwiftDropEngine,
) -> i32 {
    0
}

// ── Server ──────────────────────────────────────────────────────────────

/// Start the QUIC server on the specified port. Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_start_server(
    engine: *mut SwiftDropEngine,
    port: u16,
) -> i32 {
    if engine.is_null() { return -1; }
    let engine = unsafe { &*engine };
    match engine.start_server() {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// Stop the QUIC server. Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_stop_server(
    _engine: *mut SwiftDropEngine,
) -> i32 {
    0
}

// ── Transfer ────────────────────────────────────────────────────────────

/// C-compatible progress callback type.
pub type ProgressCallbackC = extern "C" fn(progress: TransferProgressC, context: *mut std::ffi::c_void);

/// C-compatible transfer progress (matches the C header struct).
#[repr(C)]
pub struct TransferProgressC {
    pub bytes_transferred: u64,
    pub total_bytes: u64,
    pub files_transferred: u32,
    pub total_files: u32,
    pub throughput_mbps: f64,
    pub elapsed_secs: f64,
}

/// Send a file to host:port. Progress reported via callback. Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_send_file(
    engine: *mut SwiftDropEngine,
    host: *const c_char,
    port: u16,
    file_path: *const c_char,
    callback: Option<ProgressCallbackC>,
    callback_context: *mut std::ffi::c_void,
) -> i32 {
    if engine.is_null() || host.is_null() || file_path.is_null() { return -1; }

    let engine = unsafe { &*engine };
    let host_str = unsafe { CStr::from_ptr(host).to_string_lossy().to_string() };
    let path_str = unsafe { CStr::from_ptr(file_path).to_string_lossy().to_string() };
    let addr = format!("{}:{}", host_str, port);

    let progress_fn: Box<dyn Fn(TransferProgressFFI) + Send + Sync> = if let Some(cb) = callback {
        let ctx = callback_context as usize; // Make it sendable
        Box::new(move |p: TransferProgressFFI| {
            let c_progress = TransferProgressC {
                bytes_transferred: p.bytes_transferred,
                total_bytes: p.total_bytes,
                files_transferred: p.files_transferred,
                total_files: p.total_files,
                throughput_mbps: p.throughput_mbps,
                elapsed_secs: p.eta_seconds,
            };
            cb(c_progress, ctx as *mut std::ffi::c_void);
        })
    } else {
        Box::new(|_| {})
    };

    match engine.send_file(&addr, &path_str, progress_fn) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// Send a directory to host:port. Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_send_directory(
    engine: *mut SwiftDropEngine,
    host: *const c_char,
    port: u16,
    dir_path: *const c_char,
    callback: Option<ProgressCallbackC>,
    callback_context: *mut std::ffi::c_void,
) -> i32 {
    if engine.is_null() || host.is_null() || dir_path.is_null() { return -1; }

    let engine = unsafe { &*engine };
    let host_str = unsafe { CStr::from_ptr(host).to_string_lossy().to_string() };
    let path_str = unsafe { CStr::from_ptr(dir_path).to_string_lossy().to_string() };
    let addr = format!("{}:{}", host_str, port);

    let progress_fn: Box<dyn Fn(TransferProgressFFI) + Send + Sync> = if let Some(cb) = callback {
        let ctx = callback_context as usize;
        Box::new(move |p: TransferProgressFFI| {
            let c_progress = TransferProgressC {
                bytes_transferred: p.bytes_transferred,
                total_bytes: p.total_bytes,
                files_transferred: p.files_transferred,
                total_files: p.total_files,
                throughput_mbps: p.throughput_mbps,
                elapsed_secs: p.eta_seconds,
            };
            cb(c_progress, ctx as *mut std::ffi::c_void);
        })
    } else {
        Box::new(|_| {})
    };

    match engine.send_directory(&addr, &path_str, progress_fn) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

// ── Pairing ─────────────────────────────────────────────────────────────

/// Generate QR pairing payload string. Caller must free with swiftdrop_string_free().
#[no_mangle]
pub extern "C" fn swiftdrop_generate_qr_data(
    engine: *mut SwiftDropEngine,
    port: u16,
) -> *mut c_char {
    if engine.is_null() { return std::ptr::null_mut(); }
    let engine = unsafe { &*engine };
    // Use a placeholder local IP — real discovery provides the actual IP
    match engine.generate_qr_data("0.0.0.0") {
        Ok(data) => match CString::new(data) {
            Ok(cs) => cs.into_raw(),
            Err(_) => std::ptr::null_mut(),
        },
        Err(_) => std::ptr::null_mut(),
    }
}

// ── Benchmark ───────────────────────────────────────────────────────────

/// C-compatible benchmark result (matches the C header struct).
#[repr(C)]
pub struct BenchmarkResultC {
    pub throughput_mbps: f64,
    pub elapsed_secs: f64,
    pub bytes_transferred: u64,
    pub goodput_ratio: f64,
}

/// Run a raw throughput benchmark. Returns 0 on success.
#[no_mangle]
pub extern "C" fn swiftdrop_benchmark_raw(
    engine: *mut SwiftDropEngine,
    host: *const c_char,
    port: u16,
    megabytes: u64,
    out_result: *mut BenchmarkResultC,
) -> i32 {
    if engine.is_null() || host.is_null() || out_result.is_null() { return -1; }

    let engine = unsafe { &*engine };
    let host_str = unsafe { CStr::from_ptr(host).to_string_lossy().to_string() };
    let addr = format!("{}:{}", host_str, port);
    let size_bytes = megabytes * 1024 * 1024;

    match engine.run_benchmark_raw(&addr, size_bytes) {
        Ok(ffi_result) => {
            unsafe {
                (*out_result).throughput_mbps = ffi_result.throughput_mbps;
                (*out_result).elapsed_secs = ffi_result.duration_secs;
                (*out_result).bytes_transferred = ffi_result.data_size_bytes;
                (*out_result).goodput_ratio = ffi_result.throughput_mbs / ffi_result.throughput_mbps.max(0.001);
            }
            0
        }
        Err(_) => -1,
    }
}
