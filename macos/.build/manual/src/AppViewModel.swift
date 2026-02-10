import SwiftUI
import Combine
// import SwiftDropCore (compiled together)

/// Main view model coordinating discovery, connection, transfers, and benchmarks.
@MainActor
final class AppViewModel: ObservableObject {

    // MARK: - Published State

    enum AppState: Equatable {
        case idle
        case discovering
        case connecting
        case connected(deviceName: String)
        case transferring
        case error(String)
    }

    @Published var appState: AppState = .idle
    @Published var discoveredDevices: [BonjourDiscovery.DiscoveredDevice] = []
    @Published var transferProgress: TransferProgress?
    @Published var benchmarkResult: BenchmarkResult?
    @Published var receivedFiles: [URL] = []

    // MARK: - Private

    private let engine: SwiftDropEngine?
    private let discovery = BonjourDiscovery()
    private var connectedHost: String = ""
    private var connectedPort: UInt16 = 0
    private var deviceName: String
    private var cancellables = Set<AnyCancellable>()

    let defaultPort: UInt16 = 42069
    let downloadDir: URL

    // MARK: - Init

    init() {
        self.engine = SwiftDropEngine()
        self.deviceName = Host.current().localizedName ?? "Mac"
        self.downloadDir = FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask).first!
            .appendingPathComponent("SwiftDrop", isDirectory: true)

        try? FileManager.default.createDirectory(at: downloadDir, withIntermediateDirectories: true)

        // Observe discovery
        discovery.$devices
            .receive(on: RunLoop.main)
            .assign(to: &$discoveredDevices)
    }

    // MARK: - Discovery

    func startDiscovery() {
        guard let engine else { return }
        appState = .discovering
        let deviceId = engine.deviceId
        discovery.advertise(port: defaultPort, deviceName: deviceName, deviceId: deviceId)
        discovery.startBrowsing()
    }

    func stopDiscovery() {
        discovery.stopBrowsing()
        discovery.stopAdvertising()
        appState = .idle
    }

    // MARK: - Connection

    func connect(to device: BonjourDiscovery.DiscoveredDevice) {
        appState = .connecting

        Task {
            guard let resolved = await discovery.resolve(device) else {
                appState = .error("Could not resolve device address")
                return
            }
            connectedHost = resolved.0
            connectedPort = resolved.1
            appState = .connected(deviceName: device.name)
        }
    }

    func disconnect() {
        connectedHost = ""
        connectedPort = 0
        stopDiscovery()
        appState = .idle
    }

    // MARK: - Transfer

    func sendFile(url: URL) {
        guard let engine, !connectedHost.isEmpty else { return }
        appState = .transferring

        Task.detached { [weak self, host = connectedHost, port = connectedPort] in
            do {
                try engine.sendFile(host: host, port: port, path: url.path) { progress in
                    Task { @MainActor in
                        self?.transferProgress = progress
                    }
                }
                await MainActor.run {
                    self?.appState = .connected(deviceName: "")
                    self?.transferProgress = nil
                }
            } catch {
                await MainActor.run {
                    self?.appState = .error(error.localizedDescription)
                }
            }
        }
    }

    func sendDirectory(url: URL) {
        guard let engine, !connectedHost.isEmpty else { return }
        appState = .transferring

        Task.detached { [weak self, host = connectedHost, port = connectedPort] in
            do {
                try engine.sendDirectory(host: host, port: port, path: url.path) { progress in
                    Task { @MainActor in
                        self?.transferProgress = progress
                    }
                }
                await MainActor.run {
                    self?.appState = .connected(deviceName: "")
                    self?.transferProgress = nil
                }
            } catch {
                await MainActor.run {
                    self?.appState = .error(error.localizedDescription)
                }
            }
        }
    }

    // MARK: - Benchmark

    func runBenchmark() {
        guard let engine, !connectedHost.isEmpty else { return }
        benchmarkResult = nil

        Task.detached { [weak self, host = connectedHost, port = connectedPort] in
            do {
                let result = try engine.runRawBenchmark(host: host, port: port, megabytes: 256)
                await MainActor.run {
                    self?.benchmarkResult = result
                }
            } catch {
                await MainActor.run {
                    self?.appState = .error("Benchmark failed: \(error.localizedDescription)")
                }
            }
        }
    }

    // MARK: - QR Pairing

    func qrPayload() -> String? {
        engine?.generateQrData(port: defaultPort)
    }
}
