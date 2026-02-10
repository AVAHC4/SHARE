import Foundation
import Network

/// Bonjour / NWBrowser based discovery for macOS using Network.framework.
@MainActor
final class BonjourDiscovery: ObservableObject {

    struct DiscoveredDevice: Identifiable, Hashable {
        let id: String
        let name: String
        let host: String
        let port: UInt16
        let platform: String
        let protocolVersion: Int
    }

    @Published var devices: [DiscoveredDevice] = []

    private let serviceType = "_swiftdrop._tcp"
    private var browser: NWBrowser?
    private var listener: NWListener?
    private var resolvers: [NWConnection] = []
    private var ownDeviceId: String = ""

    // MARK: - Advertise this device

    func advertise(port: UInt16, deviceName: String, deviceId: String) {
        self.ownDeviceId = deviceId
        let params = NWParameters.tcp
        let listener: NWListener
        do {
            listener = try NWListener(using: params, on: NWEndpoint.Port(rawValue: port)!)
        } catch {
            print("[Discovery] Failed to create listener: \(error)")
            return
        }

        let txtRecord = NWTXTRecord([
            "id": deviceId,
            "v": "1",
            "platform": "macos",
            "name": deviceName,
        ])

        listener.service = NWListener.Service(
            name: deviceName,
            type: serviceType,
            txtRecord: txtRecord
        )
        listener.stateUpdateHandler = { state in
            print("[Discovery] Listener state: \(state)")
        }
        listener.newConnectionHandler = { conn in
            conn.cancel()  // We only use this for mDNS advertisement
        }
        listener.start(queue: .main)
        self.listener = listener
    }

    // MARK: - Browse for peers

    func startBrowsing() {
        let params = NWParameters.tcp
        params.includePeerToPeer = true

        let browser = NWBrowser(
            for: .bonjour(type: serviceType, domain: nil),
            using: params
        )

        browser.browseResultsChangedHandler = { results, changes in
            Task { @MainActor in
                self.handleBrowseResults(results)
            }
        }

        browser.stateUpdateHandler = { state in
            print("[Discovery] Browser state: \(state)")
        }

        browser.start(queue: .main)
        self.browser = browser
    }

    func stopBrowsing() {
        browser?.cancel()
        browser = nil
        resolvers.forEach { $0.cancel() }
        resolvers.removeAll()
    }

    func stopAdvertising() {
        listener?.cancel()
        listener = nil
    }

    // MARK: - Private

    private func handleBrowseResults(_ results: Set<NWBrowser.Result>) {
        var newDevices: [DiscoveredDevice] = []

        for result in results {
            guard case .service(let name, _, _, _) = result.endpoint else { continue }

            let metadata = result.metadata
            if case .bonjour(let txt) = metadata {
                let id = txt["id"] ?? name

                // Skip our own service
                if id == ownDeviceId {
                    continue
                }

                let platform = txt["platform"] ?? "unknown"
                let version = Int(txt["v"] ?? "0") ?? 0
                let displayName = txt["name"] ?? name

                // We'll resolve the endpoint for host/port via NWConnection
                let device = DiscoveredDevice(
                    id: id,
                    name: displayName,
                    host: name, // Placeholder — resolved on connect
                    port: 0,
                    platform: platform,
                    protocolVersion: version
                )
                newDevices.append(device)
            }
        }

        self.devices = newDevices
    }

    /// Resolve a discovered device endpoint to get actual host/port.
    func resolve(_ device: DiscoveredDevice) async -> (String, UInt16)? {
        return await withCheckedContinuation { continuation in
            let endpoint = NWEndpoint.service(
                name: device.name,
                type: serviceType,
                domain: "local.",
                interface: nil
            )
            let connection = NWConnection(to: endpoint, using: .tcp)
            connection.stateUpdateHandler = { state in
                switch state {
                case .ready:
                    if let innerEndpoint = connection.currentPath?.remoteEndpoint,
                       case .hostPort(let host, let port) = innerEndpoint {
                        let hostStr: String
                        switch host {
                        case .ipv4(let addr):
                            hostStr = "\(addr)"
                        case .ipv6(let addr):
                            hostStr = "\(addr)"
                        case .name(let name, _):
                            hostStr = name
                        @unknown default:
                            hostStr = "unknown"
                        }
                        continuation.resume(returning: (hostStr, port.rawValue))
                    } else {
                        continuation.resume(returning: nil)
                    }
                    connection.cancel()
                case .failed(_), .cancelled:
                    continuation.resume(returning: nil)
                default:
                    break
                }
            }
            connection.start(queue: .main)
            self.resolvers.append(connection)
        }
    }
}

// Extension to make NWTXTRecord subscriptable
extension NWTXTRecord {
    subscript(key: String) -> String? {
        guard let entry = self.getEntry(for: key) else { return nil }
        if case .string(let value) = entry {
            return value
        }
        return nil
    }
}
