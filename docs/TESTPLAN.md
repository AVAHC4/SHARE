# SwiftDrop Test Plan

This document defines the full test strategy for SwiftDrop, covering unit tests, integration tests, platform acceptance tests, performance benchmarks, and failure/resilience tests.

---

## 1. Unit Tests (Rust Core)

All located in `core/tests/` and inline `#[cfg(test)]` modules.

### 1.1 Protocol & Types

| Test | Description |
|------|-------------|
| `test_frame_type_roundtrip` | Encode each `FrameType` to u8 and back |
| `test_bundle_header_encode_decode` | Serialize/deserialize `BundleHeaderData` |
| `test_entry_header_encode_decode` | Serialize/deserialize `EntryHeaderData` with long paths |
| `test_chunk_data_encode_decode` | Chunk frame roundtrip with boundary offsets |
| `test_entry_footer_encode_decode` | Footer with BLAKE3 hash roundtrip |
| `test_bundle_footer_encode_decode` | Bundle-level hash footer roundtrip |
| `test_control_message_protobuf` | Encode/decode `ControlMessage` (each variant) |
| `test_control_message_hmac` | Sign, verify, tamper — HMAC rejects modified bytes |
| `test_chunk_size_selection` | `select_chunk_size()` returns correct tier per file size |

### 1.2 Security

| Test | Description |
|------|-------------|
| `test_self_signed_cert` | Generated cert has correct subject + validity period |
| `test_ecdh_key_exchange` | Two `PairingManager` instances derive identical session key |
| `test_qr_data_generation` | QR payload encodes as valid base64url JSON |
| `test_hmac_sign_verify` | `SessionKeys::sign()` → `verify()` passes |
| `test_hmac_tamper_reject` | Modified payload fails `verify()` |
| `test_session_subkey_derive` | `derive_subkey()` produces unique keys per label |
| `test_constant_time_eq` | Correct/incorrect comparisons behave properly |
| `test_pin_generation` | `generate_pin()` returns 6-digit numeric string |

### 1.3 Transfer — Hashing

| Test | Description |
|------|-------------|
| `test_hash_chunk` | Known input → expected BLAKE3 hash |
| `test_verify_chunk_valid` | Correct hash passes verification |
| `test_verify_chunk_tampered` | Wrong data fails verification |
| `test_incremental_hasher` | Streamed chunks match whole-buffer hash |
| `test_hash_file` | Async file hash matches manual hash |
| `test_bundle_hash` | `compute_bundle_hash()` over entry hashes is deterministic |

### 1.4 Transfer — Resume

| Test | Description |
|------|-------------|
| `test_bitmap_roundtrip` | `bitmap_to_bytes` → `bytes_to_bitmap` identity |
| `test_resume_map_create` | `create_resume_map()` initializes all chunks to false |
| `test_resume_manager_save_load` | Save → load → verify resume state |
| `test_resume_manager_prune` | Old entries (>24h) are removed |
| `test_resume_partial` | Skip already-received chunks during send |

### 1.5 Transfer — Bundler

| Test | Description |
|------|-------------|
| `test_walk_directory` | Recursive walk returns correct relative paths |
| `test_single_file_manifest` | Single file produces correct `FileEntryMeta` |
| `test_bundle_encode_single_file` | Encoding produces valid SDXF frame sequence |
| `test_bundle_decode_roundtrip` | Encode → decode → verify file contents match |
| `test_bundle_large_entry` | File > chunk size is correctly split |
| `test_bundle_empty_file` | Zero-byte file handled correctly |

---

## 2. Integration Tests (Rust Core)

Located in `core/tests/integration_tests.rs`.

### 2.1 Transport

| Test | Description |
|------|-------------|
| `test_quic_server_client_connect` | Start QUIC server, connect client, exchange data |
| `test_tcp_server_client_connect` | Start TCP server, connect client, exchange frames |
| `test_quic_bidirectional_streams` | Open control + data streams, send in both directions |
| `test_quic_connection_stats` | Verify `ConnectionStats` reports non-zero values |
| `test_tcp_large_frame` | Send frame > 1MB over TCP framing |

### 2.2 Discovery

| Test | Description |
|------|-------------|
| `test_mdns_register_discover` | Register service → browse → find self |
| `test_mdns_device_info_roundtrip` | Registered TXT records match browsed values |
| `test_mdns_status_update` | Update status → browser sees new TXT |

### 2.3 End-to-End Transfer

| Test | Description |
|------|-------------|
| `test_e2e_single_file` | Send one file Sender→Receiver, verify hash |
| `test_e2e_directory` | Send nested directory, verify all files + structure |
| `test_e2e_large_file` | Send 100MB random file, verify integrity + throughput |
| `test_e2e_many_small_files` | Send 1000 × 4KB files, verify all received |
| `test_e2e_resume` | Start transfer, kill midway, resume, verify completed |
| `test_e2e_concurrent_transfers` | Two transfers running simultaneously |

### 2.4 Full Handshake

| Test | Description |
|------|-------------|
| `test_pairing_handshake` | QR scan → ECDH → session established → authenticated message exchange |
| `test_session_rejection` | Mismatched PINs → handshake fails with correct error code |

---

## 3. Performance Benchmarks

Located in `core/benches/transfer_bench.rs` (Criterion).

| Benchmark | Description | Target |
|-----------|-------------|--------|
| `bench_blake3_hash_1mb` | Hash 1MB buffer | Baseline |
| `bench_blake3_hash_16mb` | Hash 16MB buffer | Baseline |
| `bench_chunk_verify_256kb` | Verify 256KB chunk | < 0.5ms |
| `bench_incremental_hash` | Stream 10 × 1MB chunks | Linear scaling |
| `bench_bundle_encode_1mb` | Encode 1MB file to SDXF | < 5ms |
| `bench_bundle_decode_1mb` | Decode 1MB SDXF bundle | < 5ms |
| `bench_protobuf_encode` | Encode TransferRequest | < 50μs |
| `bench_protobuf_decode` | Decode TransferRequest | < 50μs |
| `bench_ecdh_key_exchange` | Full X25519 + HKDF | < 1ms |
| `bench_hmac_sign_verify` | Sign + verify 1KB message | < 10μs |

### Built-in Benchmark Mode

| Test | Description | Target |
|------|-------------|--------|
| Raw throughput | 256MB random data over QUIC | ≥ 80% of iperf3 |
| File realism (large) | 5 × 50MB files via transfer engine | ≥ 70% of raw |
| File realism (small) | 10,000 × 4KB files | ≥ 3× LocalSend |
| File realism (mixed) | Realistic mix (photos, docs, videos) | ≥ 60% of raw |

---

## 4. Platform Acceptance Tests

### 4.1 Android

| Test | Scenario | Validation |
|------|----------|------------|
| `android_discovery` | Start app → devices appear | NsdManager finds macOS peer |
| `android_qr_pair` | Scan QR from macOS → session | CameraX + ML Kit decode, connection established |
| `android_send_photo` | Select photo → send | File received, hash matches, thumbnail preserved |
| `android_send_folder` | Select folder → send | All files + structure correct on macOS |
| `android_receive_file` | Receive from macOS | File saved to Downloads/SwiftDrop |
| `android_resume` | Kill app during transfer → reopen | Transfer resumes from last chunk |
| `android_notification` | Transfer in progress | Foreground service notification shows progress |
| `android_background` | Switch to another app during transfer | Transfer continues via foreground service |
| `android_large_file` | Send 1GB video | Completes without OOM, progress accurate |
| `android_hotspot` | Wi-Fi Direct / hotspot mode | Discovery + transfer works without router |

### 4.2 macOS

| Test | Scenario | Validation |
|------|----------|------------|
| `macos_discovery` | Launch app → Bonjour browse | Android peer appears in sidebar |
| `macos_qr_generate` | Show QR code | Valid QR with pairing payload |
| `macos_drag_drop` | Drag file from Finder → drop zone | Transfer initiates |
| `macos_send_folder` | NSOpenPanel folder → send | Full directory tree transferred |
| `macos_receive_file` | Receive from Android | File lands in ~/Downloads/SwiftDrop |
| `macos_resume` | Quit app during transfer → relaunch | Resume picks up from saved state |
| `macos_benchmark` | Run benchmark | Results displayed with Mbps, duration |
| `macos_large_file` | 1GB file transfer | Streaming — no excessive memory usage |
| `macos_reveal_in_finder` | Click "Reveal" on received file | Finder activates with file selected |

---

## 5. Failure & Resilience Tests

| Test | Scenario | Expected Behavior |
|------|----------|-------------------|
| `test_wifi_disconnect` | Disconnect Wi-Fi mid-transfer | Transfer pauses, auto-resumes when reconnected |
| `test_app_kill_sender` | Force-kill sending app | Receiver detects timeout, saves partial state |
| `test_app_kill_receiver` | Force-kill receiving app | Sender detects broken pipe, saves resume state |
| `test_low_disk_space` | Receiving device < 50MB free | Transfer rejects with clear error before starting |
| `test_concurrent_discovery` | 5 devices advertising simultaneously | All visible, no discovery storm |
| `test_packet_loss_5pct` | Introduce 5% packet loss (tc netem) | QUIC congestion control adapts, transfer completes |
| `test_packet_loss_15pct` | 15% packet loss | Falls back to TCP or completes slower |
| `test_wrong_pin` | Enter incorrect pairing PIN | Auth failure, session rejected, error shown to user |
| `test_version_mismatch` | v1 client connects to v2 server | Clean error "protocol version mismatch" |
| `test_corrupted_chunk` | Flip random bit in chunk data | BLAKE3 verification fails, chunk re-requested |
| `test_timeout` | Server stops responding | Client times out after 30s idle, cleans up |
| `test_permissions_denied` | Receive directory with restricted permissions | Skip + log, transfer continues for accessible files |
| `test_duplicate_file` | Send same file twice | No overwrite — appends (1), (2) suffix |
| `test_unicode_filenames` | File with emoji/CJK/RTL name | Name preserved exactly through SDXF → filesystem |
| `test_symlink_handling` | Directory contains symlinks | Symlinks followed (files included), loops detected + skipped |
| `test_very_deep_path` | 50 nested directories | Path encoded correctly, created on receiver |
| `test_empty_directory` | Send empty folder | Folder created on receiver (no files) |

---

## 6. Test Infrastructure

### Running Tests

```bash
# Unit + integration tests
cd core
cargo test

# Benchmarks
cargo bench

# Built-in benchmark mode (between two physical devices)
# Device A (server):
cargo run --example benchmark_server

# Device B (client):
cargo run --example benchmark_client -- --host <device-a-ip> --megabytes 256
```

### CI Configuration

```yaml
# Suggested GitHub Actions matrix
test:
  strategy:
    matrix:
      os: [ubuntu-latest, macos-14]
      rust: [stable, nightly]
  steps:
    - cargo test --all-features
    - cargo bench --no-run  # Compile-check benchmarks
    - cargo clippy -- -D warnings
    - cargo fmt --check
```

### Test Data Generation

The `benchmark.rs` module provides `generate_test_files()` with three profiles:
- **Small**: 10,000 × 4KB files (40MB total)
- **Mixed**: 100 × 100KB + 10 × 10MB + 1 × 100MB (211MB total)
- **Large**: 5 × 200MB files (1GB total)

### Coverage Targets

| Module | Target |
|--------|--------|
| `protocol` | ≥ 95% |
| `security` | ≥ 95% |
| `transfer/hasher` | ≥ 98% |
| `transfer/resume` | ≥ 95% |
| `transfer/bundler` | ≥ 90% |
| `transfer/sender` | ≥ 80% |
| `transfer/receiver` | ≥ 80% |
| `transport` | ≥ 75% |
| `discovery` | ≥ 70% |
| `ffi` | ≥ 60% |
| **Overall** | **≥ 85%** |

---

## 7. Test Matrix (Platform × Transport)

| Scenario | QUIC (LAN) | QUIC (Hotspot) | TCP Fallback |
|----------|:----------:|:--------------:|:------------:|
| Android → macOS file | ✓ | ✓ | ✓ |
| macOS → Android file | ✓ | ✓ | ✓ |
| Android → macOS dir | ✓ | ✓ | ✓ |
| macOS → Android dir | ✓ | ✓ | ✓ |
| Resume after kill | ✓ | ✓ | ✓ |
| Large file (1GB) | ✓ | — | ✓ |
| Many small files (10k) | ✓ | — | ✓ |
| Benchmark raw | ✓ | ✓ | — |
