// CSwiftDropCore – C header wrapping the Rust FFI exports.
// This allows Swift to call into libswiftdrop_core.

#ifndef CSWIFTDROP_CORE_H
#define CSWIFTDROP_CORE_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

// ── Opaque engine handle ────────────────────────────────────────────

typedef struct SwiftDropEngine SwiftDropEngine;

// ── FFI result types ────────────────────────────────────────────────

typedef struct {
    uint64_t bytes_transferred;
    uint64_t total_bytes;
    uint32_t files_transferred;
    uint32_t total_files;
    double   throughput_mbps;
    double   elapsed_secs;
} TransferProgressFFI;

typedef struct {
    uint64_t total_bytes;
    double   elapsed_secs;
    double   throughput_mbps;
    uint32_t files_transferred;
    uint32_t total_files;
    uint32_t files_verified;
    double   avg_chunk_ms;
} TransferStatsFFI;

typedef struct {
    double   throughput_mbps;
    double   elapsed_secs;
    uint64_t bytes_transferred;
    double   goodput_ratio;
} BenchmarkResultFFI;

// ── Callback types ──────────────────────────────────────────────────

typedef void (*ProgressCallback)(TransferProgressFFI progress, void* context);

// ── Engine lifecycle ────────────────────────────────────────────────

/// Create a new SwiftDropEngine. Returns NULL on failure.
SwiftDropEngine* swiftdrop_engine_new(void);

/// Free the engine.
void swiftdrop_engine_free(SwiftDropEngine* engine);

// ── Device identity ─────────────────────────────────────────────────

/// Get device ID as string. Caller must free with swiftdrop_string_free().
char* swiftdrop_device_id(const SwiftDropEngine* engine);

/// Free a string returned by swiftdrop_*.
void swiftdrop_string_free(char* s);

// ── Discovery ───────────────────────────────────────────────────────

/// Start mDNS service registration and browsing.
int32_t swiftdrop_start_discovery(SwiftDropEngine* engine, uint16_t port);

/// Stop discovery.
int32_t swiftdrop_stop_discovery(SwiftDropEngine* engine);

// ── Server ──────────────────────────────────────────────────────────

/// Start the QUIC server on the specified port.
int32_t swiftdrop_start_server(SwiftDropEngine* engine, uint16_t port);

/// Stop the server.
int32_t swiftdrop_stop_server(SwiftDropEngine* engine);

// ── Transfer ────────────────────────────────────────────────────────

/// Send a file to host:port. Progress reported via callback.
int32_t swiftdrop_send_file(
    SwiftDropEngine* engine,
    const char* host,
    uint16_t port,
    const char* file_path,
    ProgressCallback callback,
    void* callback_context
);

/// Send a directory to host:port.
int32_t swiftdrop_send_directory(
    SwiftDropEngine* engine,
    const char* host,
    uint16_t port,
    const char* dir_path,
    ProgressCallback callback,
    void* callback_context
);

// ── Pairing ─────────────────────────────────────────────────────────

/// Generate QR pairing payload string. Caller must free with swiftdrop_string_free().
char* swiftdrop_generate_qr_data(SwiftDropEngine* engine, uint16_t port);

// ── Benchmark ───────────────────────────────────────────────────────

/// Run a raw throughput benchmark. Returns 0 on success.
int32_t swiftdrop_benchmark_raw(
    SwiftDropEngine* engine,
    const char* host,
    uint16_t port,
    uint64_t megabytes,
    BenchmarkResultFFI* out_result
);

#ifdef __cplusplus
}
#endif

#endif // CSWIFTDROP_CORE_H
