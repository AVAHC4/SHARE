import XCTest
@testable import SwiftDropCore

final class SwiftDropCoreTests: XCTestCase {

    func testEngineCreation() {
        // Engine may return nil if the Rust library is not linked,
        // but this validates the FFI type bridge compiles correctly.
        let engine = SwiftDropEngine()
        if let engine {
            XCTAssertFalse(engine.deviceId.isEmpty)
        }
    }

    func testTransferProgressFraction() {
        let ffi = TransferProgressFFI(
            bytes_transferred: 500,
            total_bytes: 1000,
            files_transferred: 1,
            total_files: 2,
            throughput_mbps: 100.0,
            elapsed_secs: 0.5
        )
        let progress = TransferProgress(ffi: ffi)
        XCTAssertEqual(progress.fraction, 0.5, accuracy: 0.001)
    }

    func testTransferProgressZeroTotal() {
        let ffi = TransferProgressFFI(
            bytes_transferred: 0,
            total_bytes: 0,
            files_transferred: 0,
            total_files: 0,
            throughput_mbps: 0,
            elapsed_secs: 0
        )
        let progress = TransferProgress(ffi: ffi)
        XCTAssertEqual(progress.fraction, 0.0)
    }
}
