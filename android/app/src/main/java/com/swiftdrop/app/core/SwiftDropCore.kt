package com.swiftdrop.app.core

/**
 * Kotlin bridge to the Rust core library via JNI.
 *
 * This class wraps the C FFI functions exported by swiftdrop-core.
 * In production, uniffi would generate these bindings automatically.
 * This skeleton shows the API surface consumed by the Android app.
 */
object SwiftDropCore {

    init {
        System.loadLibrary("swiftdrop_core")
    }

    // ── Engine lifecycle ───────────────────────────────────────────────

    /**
     * Create a new SwiftDrop engine. Returns an opaque handle.
     */
    external fun engineNew(deviceName: String): Long

    /**
     * Free the engine.
     */
    external fun engineFree(handle: Long)

    /**
     * Get the device ID.
     */
    external fun deviceId(handle: Long): String

    // ── Discovery ──────────────────────────────────────────────────────

    /**
     * Generate QR pairing data as a JSON string.
     */
    external fun generateQrData(handle: Long, localIp: String): String

    // ── Transfer ───────────────────────────────────────────────────────

    /**
     * Send a file to a peer.
     * @param peerAddr "ip:port" of the receiver
     * @param filePath absolute path to the file
     * @param callback progress callback
     * @return transfer stats JSON
     */
    external fun sendFile(
        handle: Long,
        peerAddr: String,
        filePath: String,
        callback: TransferProgressCallback
    ): String

    /**
     * Send a directory to a peer.
     */
    external fun sendDirectory(
        handle: Long,
        peerAddr: String,
        dirPath: String,
        callback: TransferProgressCallback
    ): String

    // ── Benchmark ──────────────────────────────────────────────────────

    /**
     * Run raw throughput benchmark.
     */
    external fun benchmarkRaw(
        handle: Long,
        peerAddr: String,
        sizeBytes: Long
    ): String

    /**
     * Progress callback interface for JNI.
     */
    interface TransferProgressCallback {
        fun onProgress(
            totalBytes: Long,
            bytesTransferred: Long,
            totalFiles: Int,
            filesTransferred: Int,
            currentFile: String,
            throughputMbps: Double,
            etaSeconds: Double,
            state: String
        )
    }
}
