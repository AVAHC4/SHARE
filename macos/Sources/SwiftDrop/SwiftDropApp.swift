import SwiftUI

@main
struct SwiftDropApp: App {
    @StateObject private var viewModel = AppViewModel()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(viewModel)
                .frame(minWidth: 480, minHeight: 560)
        }
        .windowStyle(.titleBar)
        .defaultSize(width: 520, height: 640)
    }
}
