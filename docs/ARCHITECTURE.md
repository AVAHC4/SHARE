# SwiftDrop — Architecture Document

## 1. Overview

SwiftDrop is a high-performance local file transfer system for Android ↔ macOS.
It uses a shared Rust core library ("transfer core") consumed via FFI by both
a Kotlin Android app and a Swift macOS app. The protocol runs over QUIC (UDP)
with a TCP+TLS 1.3 fallback, discovered via mDNS, and secured with mutual
authentication derived from a short-lived pairing secret.

### Why Rust core?

| Criterion | Decision |
|-----------|----------|
| Identical protocol on both platforms | Single implementation, no drift |
| Zero-copy / minimal-copy IO | Rust async + mmap / `sendfile` |
| QUIC library maturity | `quinn` is production-grade |
| FFI story | `uniffi` generates Kotlin + Swift bindings |
| Hash performance | BLAKE3 SIMD in Rust is fastest on ARM & x86 |

---

## 2. Component Diagram

```
┌─────────────────────────────────────────────────────┐
│                  Platform UI                         │
│   ┌──────────────┐         ┌──────────────────┐     │
│   │ Android (Kt) │         │  macOS (Swift)    │     │
│   │  Jetpack      │         │  SwiftUI          │     │
│   │  Compose      │         │                   │     │
│   └──────┬───────┘         └────────┬──────────┘     │
│          │ uniffi FFI               │ uniffi FFI     │
├──────────┴──────────────────────────┴────────────────┤
│                  swiftdrop-core (Rust)                │
│                                                       │
│  ┌────────────┐ ┌──────────┐ ┌───────────────────┐   │
│  │ Discovery   │ │ Security │ │  Transfer Engine  │   │
│  │ (mDNS)      │ │ (TLS/    │ │  ┌─────────────┐ │   │
│  │             │ │  ECDH)   │ │  │ Control Plane│ │   │
│  └────────────┘ └──────────┘ │  │ (protobuf)   │ │   │
│                               │  ├─────────────┤ │   │
│  ┌────────────┐ ┌──────────┐ │  │ Data Plane   │ │   │
│  │ Transport   │ │ Benchmark│ │  │ (streaming   │ │   │
│  │ (QUIC/TCP) │ │ Engine   │ │  │  bundle)     │ │   │
│  └────────────┘ └──────────┘ │  └─────────────┘ │   │
│                               └───────────────────┘   │
└───────────────────────────────────────────────────────┘
```

---

## 3. Threading Model

### 3.1 Rust Core Threads

| Thread / Task | Role | Bound to |
|--------------|------|----------|
| **tokio runtime** (multi-thread, 4 workers default) | All async IO: QUIC, TCP, mDNS, control plane | CPU cores |
| **Hasher pool** (rayon, N = num_cpus) | BLAKE3 hashing of chunks | CPU cores |
| **Disk writer** (dedicated bounded channel) | Sequential disk writes per file to avoid random IO | 1 thread per active receive |
| **Disk reader** (async file IO via tokio::fs) | Reads chunks for sending | tokio pool |

### 3.2 Platform Threads

| Platform | UI thread interaction |
|----------|----------------------|
| Android | Main thread for Compose UI; Rust calls dispatched to IO dispatcher via coroutines |
| macOS | Main actor for SwiftUI; Rust calls on background DispatchQueue, callbacks forwarded to MainActor |

### 3.3 Queue Architecture

```
Sender side:
  FileWalker → [file_entry_queue: bounded(256)] → ChunkReader
  ChunkReader → [chunk_queue: bounded(64)] → QUIC stream writer

Receiver side:
  QUIC stream reader → [chunk_queue: bounded(64)] → DiskWriter
  Control messages → [control_queue: unbounded] → State machine
```

All queues are bounded except control (which is small messages only) to provide
natural backpressure. If the sender's chunk_queue is full, the reader pauses,
which back-pressures the file walker.

---

## 4. Transport Layer

### 4.1 Primary: QUIC over UDP

- Library: **quinn** (Rust) with **rustls** for TLS 1.3.
- Configuration:
  - Max idle timeout: 30 seconds (adjustable).
  - Initial window: 256 KB, max window: 16 MB.
  - Keep-alive interval: 5 seconds.
  - 0-RTT disabled (security stance: no replay).
  - Multiple parallel unidirectional streams for data.
  - One bidirectional stream for control plane.

### 4.2 Fallback: TCP + TLS 1.3

- Detected when: UDP handshake fails after 3 seconds.
- Implementation: tokio TCP + rustls.
- Multiplexing: yamux or length-prefixed framing over single TLS connection.
- Performance: still uses chunked streaming and parallelism via yamux streams.

### 4.3 Stream Allocation

| Stream | Direction | Purpose |
|--------|-----------|---------|
| Control (bi) | Both | Handshake, file manifest, ack, cancel, resume negotiation |
| Data 0..N (uni) | Sender → Receiver | Chunk data; one stream per parallel transfer slot |
| Stats (uni) | Both | Periodic throughput/RTT reports for UI |

Default parallel data streams: 4 (tunable).

---

## 5. Discovery

### 5.1 mDNS / Bonjour

- Service type: `_swiftdrop._udp.local.`
- TXT records:
  - `v=1` (protocol version)
  - `id=<device_id>` (stable hex, 8 chars)
  - `name=<display_name>`
  - `port=<quic_port>`
  - `tcp=<tcp_fallback_port>`
  - `cap=quic,tcp` (capabilities)

### 5.2 Implementation

- **Android**: `NsdManager` for registration and discovery.
- **macOS**: `NetService` / `NWBrowser` (Network.framework).
- Rust core provides the record content; platform code handles the OS API.

### 5.3 Hotspot-First Flow

If Android hotspot is active:
1. Android advertises on `192.168.43.x` subnet via mDNS.
2. Mac joins hotspot Wi-Fi, discovers device.
3. UI labels connection as "Direct — Best Speed".
4. Transfers skip router, get full link bandwidth.

---

## 6. Security & Threat Model

### 6.1 Pairing Flow

```
Mac                                          Android
 │                                              │
 │  1. Generate ephemeral X25519 keypair        │
 │  2. Generate 6-digit PIN                     │
 │  3. Encode {pubkey, pin, ip, port} → QR      │
 │────── QR displayed on screen ────────────────│
 │                                              │
 │  4. Android scans QR                         │
 │  5. Generate ephemeral X25519 keypair        │
 │  6. ECDH → shared_secret                    │
 │  7. Derive session_key = HKDF-SHA256(       │
 │       shared_secret, pin, "swiftdrop-v1")   │
 │                                              │
 │◄──── QUIC connect (TLS with session cert) ──│
 │                                              │
 │  8. Mutual auth: both sides prove knowledge  │
 │     of session_key via HMAC challenge        │
 │                                              │
 │  9. Session established                      │
```

### 6.2 What We Protect Against

| Threat | Mitigation |
|--------|-----------|
| Eavesdropping | TLS 1.3 encryption (QUIC/TCP) |
| MITM | Pairing PIN binds QR exchange; ECDH with authenticated pubkeys |
| Replay | Nonces in control messages; no 0-RTT; session IDs |
| Unauthorized access | Explicit pairing required; no auto-accept |
| Malicious file paths | Path sanitization; no `..` traversal; receiver chooses root |
| Resource exhaustion | Bounded queues; max file count limits; disk space checks |

### 6.3 What We Do NOT Protect Against

| Non-threat | Reason |
|------------|--------|
| Compromised device OS | Out of scope; we trust the platform |
| Physical device access | If attacker has your phone, game over |
| Traffic analysis (metadata) | Local network; attacker would need LAN access |
| Persistent device identity | Sessions are ephemeral by design |
| Key storage across sessions | We don't persist keys; re-pair each session |

### 6.4 Cryptographic Primitives

| Purpose | Algorithm |
|---------|-----------|
| Key exchange | X25519 ECDH |
| Key derivation | HKDF-SHA256 |
| Transport encryption | TLS 1.3 (AES-256-GCM or ChaCha20-Poly1305) |
| Chunk/file integrity | BLAKE3 |
| Control message auth | HMAC-SHA256 with session key |

---

## 7. Data Format Specification

### 7.1 Bundle Stream Format

Transfers use a streaming bundle format (conceptually like tar, but binary and
optimized for parallel hashing).

```
BundleStream ::= BundleHeader Entry* BundleFooter

BundleHeader {
  magic: [u8; 4] = "SDXF"
  version: u8 = 1
  session_id: [u8; 16]
  total_entries: u64    // 0 if unknown (streaming)
  total_bytes: u64      // 0 if unknown
  compression: u8       // 0=none, 1=zstd (future)
}

Entry {
  EntryHeader {
    path_len: u16
    path: [u8; path_len]       // UTF-8 relative path
    entry_type: u8             // 0=file, 1=directory, 2=symlink
    size: u64                  // file size in bytes
    mtime: i64                 // Unix timestamp millis
    permissions: u32           // POSIX mode bits (advisory)
    chunk_size: u32            // bytes per chunk for this file
    chunk_count: u32           // ceil(size / chunk_size)
  }
  Chunk* {
    chunk_index: u32
    data_len: u32
    data: [u8; data_len]
    blake3_hash: [u8; 32]      // BLAKE3 of this chunk's data
  }
  EntryFooter {
    blake3_file_hash: [u8; 32] // BLAKE3 of entire file
  }
}

BundleFooter {
  entry_count: u64
  total_bytes_transferred: u64
  bundle_blake3: [u8; 32]     // BLAKE3 of all file hashes concatenated
}
```

### 7.2 Chunk Sizing

| File size | Default chunk size |
|-----------|--------------------|
| < 64 KB | File size (single chunk) |
| 64 KB – 10 MB | 256 KB |
| 10 MB – 1 GB | 1 MB |
| > 1 GB | 4 MB |

Dynamic adjustment: if measured RTT > 50ms or loss > 1%, reduce chunk size
to 256 KB max to improve retransmit granularity.

### 7.3 Control Messages (Protobuf)

See `PROTOCOL.md` for full schema.

---

## 8. Resume Logic

### 8.1 Resume Map

Each receiver maintains a persistent resume map per transfer session:

```
ResumeMap {
  session_id: [u8; 16],
  entries: HashMap<String, FileResumeState>,
}

FileResumeState {
  path: String,
  expected_size: u64,
  expected_file_hash: [u8; 32],  // from manifest, if available
  chunks_received: BitVec,        // one bit per chunk
  chunk_hashes: Vec<[u8; 32]>,    // verified chunk hashes
  bytes_written: u64,
}
```

### 8.2 Resume Flow

1. Sender opens new session, sends manifest.
2. Receiver checks for existing ResumeMap with matching session_id.
3. If found, receiver sends `ResumeResponse` with bitmap of completed chunks.
4. Sender skips completed chunks, sends only missing ones.
5. On completion, receiver verifies final file hash.

---

## 9. Performance Design Decisions

| Decision | Rationale |
|----------|-----------|
| QUIC multi-stream | Avoids head-of-line blocking; parallel chunk delivery |
| Streaming bundle | Eliminates per-file HTTP overhead (LocalSend's bottleneck) |
| BLAKE3 | 3-5x faster than SHA-256 on ARM; SIMD-accelerated |
| Bounded queues | Backpressure prevents OOM; keeps memory < 128 MB |
| Direct-to-disk writes | No temp files; write chunks in order to final path |
| Pre-opened file handles | Batch open files during manifest processing |
| Chunk pipelining | Hash verification overlaps with next chunk's network read |
| mmap for large files (send side) | Avoids user-space copy on read |

### 9.1 Acceptance Targets

| Scenario | Target |
|----------|--------|
| Single large file (1 GB), 5 GHz Wi-Fi | ≥ 80% of iperf throughput |
| 10,000 small files (1-100 KB each) | ≥ 3x faster than LocalSend |
| Unstable Wi-Fi (2.4 GHz, interference) | Complete without user retry |
| Resume after Wi-Fi drop | Resume within 5 seconds, no re-transfer of completed chunks |

---

## 10. Libraries & Dependencies

### Rust Core

| Crate | Purpose |
|-------|---------|
| `quinn` | QUIC implementation |
| `rustls` | TLS 1.3 |
| `tokio` | Async runtime |
| `prost` | Protobuf encoding/decoding |
| `blake3` | Hashing |
| `x25519-dalek` | ECDH key exchange |
| `hkdf` + `sha2` | Key derivation |
| `uniffi` | FFI bindings generation |
| `bitvec` | Resume bitmaps |
| `tracing` | Structured logging |
| `bytes` | Zero-copy byte buffers |

### Android

| Library | Purpose |
|---------|---------|
| Jetpack Compose | UI |
| ML Kit Barcode | QR scanning |
| `uniffi-bindgen` | Kotlin bindings |
| Kotlin Coroutines | Async bridging |

### macOS

| Library | Purpose |
|---------|---------|
| SwiftUI | UI |
| CoreImage | QR generation |
| Network.framework | mDNS (optional) |
| `uniffi-bindgen` | Swift bindings |

---

## 11. Monorepo Layout

```
/
├── core/                     # Rust shared library
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── transport/        # QUIC + TCP
│   │   ├── discovery/        # mDNS helpers
│   │   ├── security/         # Pairing, ECDH, session keys
│   │   ├── transfer/         # Bundle format, chunking, resume
│   │   ├── protocol/         # Protobuf messages
│   │   ├── benchmark/        # iperf-like mode
│   │   └── ffi/              # uniffi bindings
│   ├── proto/                # .proto files
│   ├── build.rs
│   └── tests/
├── android/                  # Android app
│   ├── app/
│   ├── build.gradle.kts
│   └── ...
├── macos/                    # macOS app
│   ├── SwiftDrop/
│   ├── SwiftDrop.xcodeproj
│   └── ...
├── docs/
│   ├── ARCHITECTURE.md
│   ├── PROTOCOL.md
│   └── TESTPLAN.md
└── README.md
```
