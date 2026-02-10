import Foundation
// import CSwiftDropCore (bridging header)

/// Swift wrapper around the Rust SwiftDrop FFI engine.
final class SwiftDropEngine: @unchecked Sendable {

    private let handle: OpaquePointer

    init?() {
        guard let ptr = swiftdrop_engine_new() else { return nil }
        self.handle = ptr
    }

    deinit {
        swiftdrop_engine_free(handle)
    }

    // MARK: - Device Identity

    var deviceId: String {
        guard let cStr = swiftdrop_device_id(handle) else { return "" }
        let str = String(cString: cStr)
        swiftdrop_string_free(cStr)
        return str
    }

    // MARK: - Discovery

    func startDiscovery(port: UInt16) throws {
        let rc = swiftdrop_start_discovery(handle, port)
        guard rc == 0 else { throw SwiftDropError.ffi(code: rc) }
    }

    func stopDiscovery() {
        swiftdrop_stop_discovery(handle)
    }

    // MARK: - Server

    func startServer(port: UInt16) throws {
        let rc = swiftdrop_start_server(handle, port)
        guard rc == 0 else { throw SwiftDropError.ffi(code: rc) }
    }

    func stopServer() {
        swiftdrop_stop_server(handle)
    }

    // MARK: - Transfer

    func sendFile(
        host: String,
        port: UInt16,
        path: String,
        progress: @escaping (TransferProgress) -> Void
    ) throws {
        let context = Unmanaged.passRetained(ProgressBox(progress)).toOpaque()
        let rc = swiftdrop_send_file(
            handle,
            host.cString(using: .utf8),
            port,
            path.cString(using: .utf8),
            progressTrampoline,
            context
        )
        guard rc == 0 else { throw SwiftDropError.ffi(code: rc) }
    }

    func sendDirectory(
        host: String,
        port: UInt16,
        path: String,
        progress: @escaping (TransferProgress) -> Void
    ) throws {
        let context = Unmanaged.passRetained(ProgressBox(progress)).toOpaque()
        let rc = swiftdrop_send_directory(
            handle,
            host.cString(using: .utf8),
            port,
            path.cString(using: .utf8),
            progressTrampoline,
            context
        )
        guard rc == 0 else { throw SwiftDropError.ffi(code: rc) }
    }

    // MARK: - Pairing

    func generateQrData(port: UInt16) -> String? {
        guard let cStr = swiftdrop_generate_qr_data(handle, port) else { return nil }
        let str = String(cString: cStr)
        swiftdrop_string_free(cStr)
        return str
    }

    // MARK: - Benchmark

    func runRawBenchmark(host: String, port: UInt16, megabytes: UInt64) throws -> BenchmarkResult {
        var ffiResult = BenchmarkResultFFI()
        let rc = swiftdrop_benchmark_raw(handle, host.cString(using: .utf8), port, megabytes, &ffiResult)
        guard rc == 0 else { throw SwiftDropError.ffi(code: rc) }
        return BenchmarkResult(ffi: ffiResult)
    }
}

// MARK: - Progress Callback Trampoline

private class ProgressBox {
    let handler: (TransferProgress) -> Void
    init(_ handler: @escaping (TransferProgress) -> Void) { self.handler = handler }
}

private func progressTrampoline(progress: TransferProgressFFI, context: UnsafeMutableRawPointer?) {
    guard let ctx = context else { return }
    let box = Unmanaged<ProgressBox>.fromOpaque(ctx).takeUnretainedValue()
    box.handler(TransferProgress(ffi: progress))
}

// MARK: - Swift Types

struct TransferProgress {
    let bytesTransferred: UInt64
    let totalBytes: UInt64
    let filesTransferred: UInt32
    let totalFiles: UInt32
    let throughputMbps: Double
    let elapsedSecs: Double

    var fraction: Double {
        totalBytes > 0 ? Double(bytesTransferred) / Double(totalBytes) : 0
    }

    init(ffi: TransferProgressFFI) {
        self.bytesTransferred = ffi.bytes_transferred
        self.totalBytes = ffi.total_bytes
        self.filesTransferred = ffi.files_transferred
        self.totalFiles = ffi.total_files
        self.throughputMbps = ffi.throughput_mbps
        self.elapsedSecs = ffi.elapsed_secs
    }
}

struct BenchmarkResult {
    let throughputMbps: Double
    let elapsedSecs: Double
    let bytesTransferred: UInt64
    let goodputRatio: Double

    init(ffi: BenchmarkResultFFI) {
        self.throughputMbps = ffi.throughput_mbps
        self.elapsedSecs = ffi.elapsed_secs
        self.bytesTransferred = ffi.bytes_transferred
        self.goodputRatio = ffi.goodput_ratio
    }
}

enum SwiftDropError: Error, LocalizedError {
    case ffi(code: Int32)

    var errorDescription: String? {
        switch self {
        case .ffi(let code): return "SwiftDrop FFI error \(code)"
        }
    }
}
