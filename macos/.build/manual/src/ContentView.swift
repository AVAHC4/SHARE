import SwiftUI

struct ContentView: View {
    @EnvironmentObject var vm: AppViewModel

    var body: some View {
        NavigationSplitView {
            sidebar
        } detail: {
            detailView
        }
        .navigationTitle("SwiftDrop")
    }

    // MARK: - Sidebar

    @ViewBuilder
    private var sidebar: some View {
        List {
            Section("Connection") {
                switch vm.appState {
                case .idle:
                    Button { vm.startDiscovery() } label: {
                        Label("Find Devices", systemImage: "antenna.radiowaves.left.and.right")
                    }

                case .discovering:
                    HStack {
                        ProgressView().controlSize(.small)
                        Text("Searching...")
                    }
                    Button("Stop") { vm.stopDiscovery() }

                case .connecting:
                    HStack {
                        ProgressView().controlSize(.small)
                        Text("Connecting...")
                    }

                case .connected(let name):
                    Label(name.isEmpty ? "Connected" : name, systemImage: "checkmark.circle.fill")
                        .foregroundStyle(.green)
                    Button("Disconnect") { vm.disconnect() }

                case .transferring:
                    Label("Transferring...", systemImage: "arrow.up.arrow.down")

                case .error(let msg):
                    Label(msg, systemImage: "exclamationmark.triangle.fill")
                        .foregroundStyle(.red)
                    Button("Retry") { vm.startDiscovery() }
                }
            }

            if !vm.discoveredDevices.isEmpty {
                Section("Nearby Devices") {
                    ForEach(vm.discoveredDevices) { device in
                        Button {
                            vm.connect(to: device)
                        } label: {
                            HStack {
                                Image(systemName: platformIcon(device.platform))
                                VStack(alignment: .leading) {
                                    Text(device.name).fontWeight(.medium)
                                    Text(device.platform)
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
        }
        .listStyle(.sidebar)
        .frame(minWidth: 200)
    }

    // MARK: - Detail

    @ViewBuilder
    private var detailView: some View {
        VStack(spacing: 20) {
            switch vm.appState {
            case .idle, .discovering:
                emptyState

            case .connecting:
                ProgressView("Connecting...")

            case .connected(_):
                connectedView

            case .transferring:
                transferView

            case .error(let msg):
                VStack {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .font(.system(size: 48))
                        .foregroundStyle(.red)
                    Text(msg)
                }
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    // MARK: - Sub-views

    private var emptyState: some View {
        VStack(spacing: 12) {
            Image(systemName: "arrow.triangle.swap")
                .font(.system(size: 48))
                .foregroundStyle(.secondary)
            Text("SwiftDrop")
                .font(.largeTitle.bold())
            Text("Find a device to start transferring files")
                .foregroundStyle(.secondary)
        }
    }

    private var connectedView: some View {
        VStack(spacing: 16) {
            // Send file
            Button {
                let panel = NSOpenPanel()
                panel.allowsMultipleSelection = false
                panel.canChooseFiles = true
                panel.canChooseDirectories = false
                if panel.runModal() == .OK, let url = panel.url {
                    vm.sendFile(url: url)
                }
            } label: {
                Label("Send File", systemImage: "doc.fill")
                    .frame(maxWidth: 260)
            }
            .controlSize(.large)
            .buttonStyle(.borderedProminent)

            // Send directory
            Button {
                let panel = NSOpenPanel()
                panel.allowsMultipleSelection = false
                panel.canChooseFiles = false
                panel.canChooseDirectories = true
                if panel.runModal() == .OK, let url = panel.url {
                    vm.sendDirectory(url: url)
                }
            } label: {
                Label("Send Folder", systemImage: "folder.fill")
                    .frame(maxWidth: 260)
            }
            .controlSize(.large)

            Divider()

            // Benchmark
            Button {
                vm.runBenchmark()
            } label: {
                Label("Run Benchmark", systemImage: "speedometer")
                    .frame(maxWidth: 260)
            }

            // Benchmark result
            if let result = vm.benchmarkResult {
                GroupBox("Benchmark Result") {
                    VStack(alignment: .leading, spacing: 4) {
                        Text(String(format: "Throughput: %.1f Mbps", result.throughputMbps))
                        Text(String(format: "Duration: %.2f s", result.elapsedSecs))
                        Text(String(format: "Data: %@ transferred", formatBytes(result.bytesTransferred)))
                        Text(String(format: "Goodput: %.1f%%", result.goodputRatio * 100))
                    }
                    .font(.system(.body, design: .monospaced))
                }
                .frame(maxWidth: 300)
            }

            // QR Code
            if let payload = vm.qrPayload() {
                GroupBox("QR Pairing Code") {
                    QRCodeView(data: payload)
                        .frame(width: 200, height: 200)
                }
            }

            // Received files
            if !vm.receivedFiles.isEmpty {
                GroupBox("Received Files") {
                    ScrollView {
                        VStack(alignment: .leading) {
                            ForEach(vm.receivedFiles, id: \.self) { url in
                                HStack {
                                    Image(systemName: "doc")
                                    Text(url.lastPathComponent)
                                        .lineLimit(1)
                                    Spacer()
                                    Button("Reveal") {
                                        NSWorkspace.shared.activateFileViewerSelecting([url])
                                    }
                                    .controlSize(.small)
                                }
                            }
                        }
                    }
                    .frame(maxHeight: 200)
                }
                .frame(maxWidth: 400)
            }
        }
    }

    private var transferView: some View {
        VStack(spacing: 12) {
            if let p = vm.transferProgress {
                ProgressView(value: p.fraction) {
                    Text("Transferring...")
                } currentValueLabel: {
                    HStack {
                        Text(formatBytes(p.bytesTransferred) + " / " + formatBytes(p.totalBytes))
                        Spacer()
                        Text(String(format: "%.1f Mbps", p.throughputMbps))
                    }
                    .font(.caption)
                }
                .frame(maxWidth: 400)

                if p.totalFiles > 1 {
                    Text("Files: \(p.filesTransferred)/\(p.totalFiles)")
                        .font(.caption)
                }
            } else {
                ProgressView()
                Text("Preparing transfer...")
            }
        }
    }

    // MARK: - Helpers

    private func platformIcon(_ platform: String) -> String {
        switch platform.lowercased() {
        case "macos": return "desktopcomputer"
        case "android": return "apps.iphone"
        default: return "questionmark.circle"
        }
    }

    private func formatBytes(_ bytes: UInt64) -> String {
        let formatter = ByteCountFormatter()
        formatter.countStyle = .file
        return formatter.string(fromByteCount: Int64(bytes))
    }
}
