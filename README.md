# SwiftDrop

**High-performance local file transfer for Android ↔ macOS.**

Faster than NearDrop and LocalSend — built on QUIC/TLS 1.3 with a shared Rust core.

---

## Architecture

```
┌─────────────────────────────────────────┐
│             Platform Apps               │
│  ┌──────────────┐  ┌──────────────────┐ │
│  │  Android      │  │  macOS (SwiftUI) │ │
│  │  (Compose)    │  │  Network.fwk     │ │
│  │  ML Kit QR    │  │  CoreImage QR    │ │
│  └──────┬───────┘  └────────┬─────────┘ │
│         │        FFI        │           │
├─────────┴───────────────────┴───────────┤
│           swiftdrop-core (Rust)         │
│  ┌─────────┐ ┌──────────┐ ┌──────────┐ │
│  │Transport│ │ Security │ │ Transfer │ │
│  │QUIC/TCP │ │ECDH/TLS  │ │Bundle/   │ │
│  │         │ │HMAC/HKDF │ │Resume    │ │
│  └─────────┘ └──────────┘ └──────────┘ │
│  ┌─────────┐ ┌──────────┐ ┌──────────┐ │
│  │Discovery│ │Benchmark │ │ Protocol │ │
│  │ mDNS    │ │Raw/File  │ │Protobuf  │ │
│  └─────────┘ └──────────┘ └──────────┘ │
└─────────────────────────────────────────┘
```

## Key Features

- **QUIC transport** with TLS 1.3 — 0-RTT capable, multiplexed streams
- **TCP fallback** for restrictive networks
- **mDNS discovery** — zero-config device finding
- **X25519 ECDH pairing** via QR code scan
- **Streaming SDXF bundle format** — no whole-file buffering
- **BLAKE3 integrity** — per-chunk and per-file hash verification
- **Resume support** — chunk-level bitmap persistence
- **Built-in benchmark mode** — raw throughput & realistic file tests
- **Pipeline architecture** — hasher → sender → network stages with backpressure

## Performance Targets

| Scenario | Target |
|----------|--------|
| Raw throughput | ≥ 80% of iperf3 |
| Large files (50MB+) | ≥ 70% of raw throughput |
| 10,000 small files (4KB) | ≥ 3× LocalSend speed |
| Mixed workload | ≥ 60% of raw throughput |

## Repository Structure

```
├── core/               # Rust shared library (swiftdrop-core)
│   ├── src/
│   │   ├── transport/  # QUIC + TCP
│   │   ├── security/   # TLS, ECDH pairing, session keys
│   │   ├── transfer/   # Bundler, sender, receiver, hasher, resume
│   │   ├── discovery.rs
│   │   ├── benchmark.rs
│   │   ├── ffi.rs
│   │   └── ...
│   ├── proto/          # Protobuf definitions
│   ├── tests/
│   └── benches/
├── android/            # Kotlin + Jetpack Compose app
├── macos/              # Swift Package + SwiftUI app
└── docs/
    ├── ARCHITECTURE.md
    ├── PROTOCOL.md
    └── TESTPLAN.md
```

## Quick Start

### Build the Rust Core

```bash
cd core
cargo build --release
cargo test
```

### Android

See [android/README.md](android/README.md) for cross-compilation and build instructions.

### macOS

```bash
cd macos
LIBRARY_SEARCH_PATHS="../target/release" swift build
swift run SwiftDrop
```

See [macos/README.md](macos/README.md) for full setup.

### Run Benchmarks

```bash
cd core
cargo bench                    # Criterion microbenchmarks
cargo run --example benchmark  # Built-in throughput test
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — Components, threading, data format, performance decisions
- [Protocol Specification](docs/PROTOCOL.md) — Wire format, pairing flow, protobuf schema, error codes
- [Test Plan](docs/TESTPLAN.md) — Unit, integration, platform, performance, and resilience tests

## License

MIT
