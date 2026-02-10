# SwiftDrop macOS

## Prerequisites

- macOS 12.0+
- Xcode 15+ or Swift 5.9+
- Rust toolchain

## Building the Rust Core

```bash
# From repo root
cd core
cargo build --release

# The dylib/staticlib is at target/release/libswiftdrop_core.{dylib,a}
```

## Building the App

```bash
cd macos

# Set library search path to find the compiled Rust lib
export LIBRARY_SEARCH_PATHS="$(pwd)/../target/release"

swift build
swift run SwiftDrop
```

## Project Structure

```
macos/
├── Package.swift
├── Sources/
│   ├── CSwiftDropCore/          # C bridge to Rust FFI
│   │   ├── include/
│   │   │   └── swiftdrop_core.h
│   │   └── module.modulemap
│   ├── SwiftDropCore/           # Swift wrapper
│   │   └── SwiftDropEngine.swift
│   └── SwiftDrop/               # SwiftUI app
│       ├── SwiftDropApp.swift   # @main entry point
│       ├── Discovery/
│       │   └── BonjourDiscovery.swift   # Network.framework
│       ├── ViewModel/
│       │   └── AppViewModel.swift
│       └── Views/
│           ├── ContentView.swift        # NavigationSplitView
│           ├── QRCodeView.swift         # CoreImage QR generation
│           └── DropTargetView.swift     # Drag-and-drop target
├── Tests/
│   └── SwiftDropTests/
│       └── SwiftDropCoreTests.swift
└── README.md
```

## Features

- **Network.framework** Bonjour discovery (NWBrowser, NWListener)
- **CoreImage** QR code generation for pairing
- **NavigationSplitView** sidebar + detail layout
- **Drag and drop** file sending from Finder
- **NSOpenPanel** file/folder picker
- Benchmark mode with formatted results
