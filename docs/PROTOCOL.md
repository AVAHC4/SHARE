# SwiftDrop — Protocol Specification v1

## 1. Service Discovery

### 1.1 mDNS Advertisement

```
Service Type: _swiftdrop._udp.local.
Port: <QUIC listen port>
TXT Records:
  v      = "1"                    # Protocol version
  id     = "a1b2c3d4"            # 8-char hex device identifier
  name   = "Akhil's MacBook"     # Display name (UTF-8, max 64 bytes)
  port   = "42069"               # QUIC port
  tcp    = "42070"               # TCP fallback port
  cap    = "quic,tcp"            # Comma-separated capabilities
  status = "idle"                # idle | busy | receiving
```

### 1.2 Discovery Flow

```
Device A                              Device B
  │ Register mDNS service               │
  │◄─────── mDNS query ─────────────────│
  │──────── mDNS response ──────────────►│
  │                                      │
  │  Both devices now see each other     │
```

Devices MUST re-register their mDNS service when:
- Network interface changes.
- Status changes (idle ↔ busy).
- Every 60 seconds (re-announce for reliability).

---

## 2. Pairing Flow

### 2.1 QR Code Pairing

The initiator (typically macOS) generates a QR code containing:

```json
{
  "v": 1,
  "pk": "<base64url X25519 public key, 32 bytes>",
  "pin": "482917",
  "ip4": "192.168.1.42",
  "ip6": "fe80::1%en0",
  "qp": 42069,
  "tp": 42070,
  "id": "a1b2c3d4",
  "name": "MacBook Pro"
}
```

Encoded as a compact JSON string in the QR code (QR version auto-selected,
error correction level M).

### 2.2 Pairing Handshake

After QR scan, the connecting device (Android):

```
Step 1: Android generates ephemeral X25519 keypair (pk_a, sk_a)
Step 2: Android computes shared_secret = X25519(sk_a, pk_mac)
Step 3: Android derives session_key:
          session_key = HKDF-SHA256(
            ikm = shared_secret,
            salt = UTF8(pin),
            info = "swiftdrop-session-v1",
            len = 32
          )
Step 4: Android connects via QUIC to Mac's ip:port
Step 5: Over the QUIC control stream, exchange PairingRequest:

  PairingRequest {
    version: 1,
    device_id: "e5f6g7h8",
    device_name: "Pixel 8",
    public_key: pk_a (32 bytes),
    auth_proof: HMAC-SHA256(session_key, "client-auth" || pk_a || pk_mac),
    nonce: random 16 bytes,
    timestamp: unix_millis
  }

Step 6: Mac verifies:
  - Computes same shared_secret from pk_a
  - Derives same session_key
  - Validates auth_proof
  - Checks timestamp within ±30 seconds
  - Checks nonce not seen before

Step 7: Mac responds:

  PairingResponse {
    version: 1,
    device_id: "a1b2c3d4",
    device_name: "MacBook Pro",
    auth_proof: HMAC-SHA256(session_key, "server-auth" || pk_mac || pk_a),
    nonce: random 16 bytes,
    session_id: random 16 bytes,
    accepted: true
  }

Step 8: Android verifies Mac's auth_proof.
Step 9: Session established. Both sides use session_key for HMAC on control messages.
```

### 2.3 Auto-Discovery Pairing (Same Network)

For convenience, devices can also pair without QR:

1. Both devices visible via mDNS.
2. User selects device from list on either side.
3. A 6-digit code is displayed on the sender.
4. Receiver confirms the same code.
5. Under the hood, same ECDH + HKDF flow, but PIN is displayed and confirmed
   visually instead of via QR.

---

## 3. Session Handshake

After pairing, a session is established:

```
┌─────────────────────────────────────────────────┐
│  QUIC Connection                                 │
│                                                   │
│  Stream 0 (bidirectional): Control Plane          │
│    - Length-prefixed protobuf messages             │
│    - Each message has HMAC-SHA256 trailer          │
│                                                   │
│  Stream 1..N (unidirectional): Data Plane          │
│    - Raw bundle stream bytes                       │
│    - One stream per parallel transfer slot          │
│                                                   │
│  Stream N+1 (unidirectional): Stats                │
│    - Periodic StatsReport messages                  │
└─────────────────────────────────────────────────┘
```

### 3.1 Stream Lifecycle

```
Sender                                  Receiver
  │                                        │
  │──── SessionStart ─────────────────────►│
  │◄──── SessionAccept ──────────────────── │
  │                                         │
  │──── TransferRequest (manifest) ────────►│
  │◄──── TransferResponse (accept/resume) ──│
  │                                         │
  │════ Data streams (bundle chunks) ══════►│
  │◄──── ChunkAck (periodic, batched) ──────│
  │                                         │
  │──── TransferComplete ──────────────────►│
  │◄──── TransferVerified ──────────────────│
  │                                         │
  │──── SessionEnd ────────────────────────►│
```

---

## 4. Control Messages (Protobuf)

```protobuf
syntax = "proto3";
package swiftdrop;

// Wrapper for all control messages
message ControlMessage {
  uint64 sequence = 1;        // Monotonic sequence number
  uint64 timestamp = 2;       // Unix millis
  bytes nonce = 3;            // 16 bytes
  bytes hmac = 4;             // HMAC-SHA256 of serialized inner message

  oneof payload {
    PairingRequest pairing_request = 10;
    PairingResponse pairing_response = 11;
    SessionStart session_start = 12;
    SessionAccept session_accept = 13;
    TransferRequest transfer_request = 14;
    TransferResponse transfer_response = 15;
    ChunkAck chunk_ack = 16;
    TransferComplete transfer_complete = 17;
    TransferVerified transfer_verified = 18;
    CancelTransfer cancel_transfer = 19;
    SessionEnd session_end = 20;
    StatsReport stats_report = 21;
    ErrorMessage error = 22;
    Ping ping = 30;
    Pong pong = 31;
  }
}

message PairingRequest {
  uint32 version = 1;
  string device_id = 2;
  string device_name = 3;
  bytes public_key = 4;        // 32 bytes X25519
  bytes auth_proof = 5;        // 32 bytes HMAC
  bytes nonce = 6;             // 16 bytes
  uint64 timestamp = 7;
}

message PairingResponse {
  uint32 version = 1;
  string device_id = 2;
  string device_name = 3;
  bytes auth_proof = 4;
  bytes nonce = 5;
  bytes session_id = 6;       // 16 bytes
  bool accepted = 7;
  string reject_reason = 8;
}

message SessionStart {
  bytes session_id = 1;
  string device_name = 2;
  uint32 protocol_version = 3;
  repeated string capabilities = 4;  // "quic", "tcp", "resume", "zstd"
}

message SessionAccept {
  bytes session_id = 1;
  repeated string capabilities = 2;
}

// --- Transfer ---

message FileEntry {
  string relative_path = 1;
  FileType file_type = 2;
  uint64 size = 3;
  int64 mtime_ms = 4;
  uint32 permissions = 5;      // POSIX mode bits
  uint32 chunk_size = 6;
  uint32 chunk_count = 7;
  bytes blake3_hash = 8;       // Pre-computed if available, empty otherwise
}

enum FileType {
  FILE = 0;
  DIRECTORY = 1;
  SYMLINK = 2;
}

message TransferRequest {
  bytes transfer_id = 1;       // 16 bytes
  uint64 total_size = 2;
  uint32 total_files = 3;
  uint32 total_dirs = 4;
  repeated FileEntry entries = 5;
  bool resume_supported = 6;
}

message TransferResponse {
  bytes transfer_id = 1;
  bool accepted = 2;
  string reject_reason = 3;

  // Resume data: bitmap of already-received chunks per file
  repeated FileResumeInfo resume_info = 4;
}

message FileResumeInfo {
  string relative_path = 1;
  bytes chunks_bitmap = 2;     // Bit vector: 1 = chunk received & verified
  uint64 bytes_received = 3;
}

message ChunkAck {
  bytes transfer_id = 1;
  repeated ChunkRef chunks = 2;
}

message ChunkRef {
  uint32 file_index = 1;
  uint32 chunk_index = 2;
  bool valid = 3;              // Hash verified OK
}

message TransferComplete {
  bytes transfer_id = 1;
  uint64 total_bytes = 2;
  uint64 duration_ms = 3;
  bytes bundle_hash = 4;       // Overall BLAKE3
}

message TransferVerified {
  bytes transfer_id = 1;
  bool all_valid = 2;
  repeated string failed_files = 3;
}

message CancelTransfer {
  bytes transfer_id = 1;
  string reason = 2;
}

message SessionEnd {
  bytes session_id = 1;
  string reason = 2;
}

// --- Stats ---

message StatsReport {
  uint64 bytes_sent = 1;
  uint64 bytes_received = 2;
  double throughput_mbps = 3;
  double rtt_ms = 4;
  double loss_percent = 5;
  double cpu_percent = 6;
  double disk_write_mbps = 7;
  uint32 active_streams = 8;
}

message ErrorMessage {
  uint32 code = 1;
  string message = 2;
  bool fatal = 3;
}

message Ping {
  uint64 timestamp = 1;
}

message Pong {
  uint64 echo_timestamp = 1;
  uint64 server_timestamp = 2;
}
```

---

## 5. Data Plane — Bundle Wire Format

The data plane uses raw binary framing, NOT protobuf, for maximum throughput.

### 5.1 Frame Types

```
All multi-byte integers are little-endian.

┌──────────────────────────────────────────────────┐
│ Frame Header (5 bytes)                            │
│   type: u8                                        │
│   length: u32  (payload length, excl. header)     │
├──────────────────────────────────────────────────┤
│ Payload (variable)                                │
└──────────────────────────────────────────────────┘

Frame Types:
  0x01 = BundleHeader
  0x02 = EntryHeader
  0x03 = ChunkData
  0x04 = EntryFooter
  0x05 = BundleFooter
  0xFF = Abort
```

### 5.2 BundleHeader Payload

```
magic: [u8; 4] = [0x53, 0x44, 0x58, 0x46]  // "SDXF"
version: u8
session_id: [u8; 16]
transfer_id: [u8; 16]
total_entries: u64
total_bytes: u64
flags: u8    // bit 0: compressed, bit 1: encrypted
```

### 5.3 EntryHeader Payload

```
file_index: u32
path_len: u16
path: [u8; path_len]
entry_type: u8       // 0=file, 1=dir, 2=symlink
size: u64
mtime_ms: i64
permissions: u32
chunk_size: u32
chunk_count: u32
```

### 5.4 ChunkData Payload

```
file_index: u32
chunk_index: u32
data_len: u32
data: [u8; data_len]
blake3: [u8; 32]
```

### 5.5 EntryFooter Payload

```
file_index: u32
blake3_file: [u8; 32]
```

### 5.6 BundleFooter Payload

```
entry_count: u64
total_bytes: u64
blake3_bundle: [u8; 32]
```

---

## 6. Chunking and Resume Logic

### 6.1 Chunk Size Selection

```rust
fn select_chunk_size(file_size: u64, rtt_ms: f64, loss_pct: f64) -> u32 {
    let base = match file_size {
        0..=65535 => file_size as u32,        // Single chunk
        65536..=10_485_760 => 262_144,         // 256 KB
        10_485_761..=1_073_741_824 => 1_048_576, // 1 MB
        _ => 4_194_304,                         // 4 MB
    };

    // Reduce under bad conditions
    if rtt_ms > 50.0 || loss_pct > 1.0 {
        base.min(262_144)
    } else {
        base
    }
}
```

### 6.2 Resume Protocol

```
Sender                                  Receiver
  │                                        │
  │── TransferRequest (with manifest) ────►│
  │                                        │ Check local resume map
  │◄── TransferResponse                  ──│
  │    resume_info: [                      │
  │      { path: "a.txt",                  │
  │        chunks_bitmap: 0b11110000 }     │
  │    ]                                   │
  │                                        │
  │  Sender reads bitmap, skips            │
  │  chunks 0-3, sends chunks 4-7         │
  │                                        │
  │══ ChunkData (chunk 4) ════════════════►│
  │══ ChunkData (chunk 5) ════════════════►│
  │  ...                                   │
  │                                        │
  │── TransferComplete ───────────────────►│
  │◄── TransferVerified ──────────────────│
```

### 6.3 Resume Map Persistence

- Stored in app-local storage as a CBOR file.
- Keyed by `(session_id, transfer_id)`.
- Pruned after 24 hours or on successful completion.
- On Android: `getExternalFilesDir()/.swiftdrop/resume/`
- On macOS: `~/Library/Application Support/SwiftDrop/resume/`

---

## 7. Error Handling and Retries

### 7.1 Error Codes

| Code | Meaning | Action |
|------|---------|--------|
| 1000 | Unknown error | Log and retry |
| 1001 | Version mismatch | Show upgrade prompt |
| 1002 | Auth failed | Re-pair |
| 1003 | Transfer rejected | Show to user |
| 1004 | Disk full | Pause and notify |
| 1005 | File not found | Skip file, continue |
| 1006 | Hash mismatch | Re-send chunk |
| 1007 | Timeout | Retry with backoff |
| 1008 | Cancelled | Clean up |

### 7.2 Retry Logic

- **Chunk hash mismatch**: Re-request specific chunk, max 3 retries.
- **Connection lost**: Attempt reconnect with exponential backoff
  (1s, 2s, 4s, 8s, max 30s), then resume transfer.
- **Stream reset**: Re-open stream and continue from last acked chunk.
- **Total retries per session**: 10 before giving up.

### 7.3 Backpressure

If receiver's disk write speed < network throughput:
1. Receiver stops reading from QUIC stream (QUIC flow control kicks in).
2. Sender's write buffer fills → QUIC signals backpressure → sender pauses reads.
3. Natural flow control, no explicit messages needed.

If receiver is out of disk space:
1. Receiver sends `ErrorMessage { code: 1004, fatal: false }`.
2. Transfer pauses.
3. User can free space, then sender resumes.

---

## 8. Benchmark Mode

### 8.1 Raw Throughput Test

```
Command: swiftdrop benchmark raw --size 1G

Flow:
  1. Sender generates random bytes (not /dev/urandom, use ChaCha8Rng for speed).
  2. Sends via QUIC data stream with no disk IO on either side.
  3. Receiver counts bytes and measures time.
  4. Reports: MB/s, RTT (p50/p95/p99), loss %, duration.
```

### 8.2 File Realism Test

```
Command: swiftdrop benchmark files --profile mixed

Profiles:
  - "small": 10,000 files, 1-100 KB each (simulates source code)
  - "mixed": 100 files 1-10 MB + 5,000 files 1-100 KB + 10 files 100 MB-1 GB
  - "large": 5 files, 1-5 GB each

Flow:
  1. Sender generates test files in temp directory.
  2. Transfers via full bundle pipeline including disk IO.
  3. Reports: total time, MB/s, files/s, per-file overhead.
```

### 8.3 Stats Output

```
═══════════════════════════════════════════
  SwiftDrop Benchmark Results
═══════════════════════════════════════════
  Mode:            Raw Throughput
  Data:            1.00 GB
  Duration:        9.82 s
  Throughput:      104.2 MB/s
  RTT (p50):       1.2 ms
  RTT (p99):       4.8 ms
  Packet Loss:     0.02%
  CPU (sender):    34%
  CPU (receiver):  28%
  QUIC streams:    4
  iperf baseline:  118.5 MB/s
  Efficiency:      87.9% of iperf
═══════════════════════════════════════════
```
