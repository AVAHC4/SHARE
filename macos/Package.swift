// swift-tools-version: 6.1
import PackageDescription

let package = Package(
    name: "SwiftDrop",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(name: "SwiftDrop", targets: ["SwiftDrop"]),
    ],
    targets: [
        .executableTarget(
            name: "SwiftDrop",
            dependencies: ["SwiftDropCore"],
            path: "Sources/SwiftDrop"
        ),
        .target(
            name: "SwiftDropCore",
            dependencies: ["CSwiftDropCore"],
            path: "Sources/SwiftDropCore"
        ),
        .systemLibrary(
            name: "CSwiftDropCore",
            path: "Sources/CSwiftDropCore"
        ),
        .testTarget(
            name: "SwiftDropTests",
            dependencies: ["SwiftDropCore"],
            path: "Tests/SwiftDropTests"
        ),
    ]
)
