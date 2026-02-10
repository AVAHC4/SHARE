//! Integration tests for the core library.

use swiftdrop_core::protocol::*;
use swiftdrop_core::transfer::hasher;
use swiftdrop_core::transfer::resume::*;
use swiftdrop_core::types::*;

#[test]
fn test_bundle_header_roundtrip() {
    let header = BundleHeaderData {
        version: 1,
        session_id: [1u8; 16],
        transfer_id: [2u8; 16],
        total_entries: 42,
        total_bytes: 1_000_000,
        flags: 0,
    };
    let encoded = header.encode();
    let decoded = BundleHeaderData::decode(&encoded).unwrap();
    assert_eq!(decoded.version, 1);
    assert_eq!(decoded.session_id, [1u8; 16]);
    assert_eq!(decoded.transfer_id, [2u8; 16]);
    assert_eq!(decoded.total_entries, 42);
    assert_eq!(decoded.total_bytes, 1_000_000);
}

#[test]
fn test_entry_header_roundtrip() {
    let entry = EntryHeaderData {
        file_index: 7,
        path: "some/deep/path/file.txt".to_string(),
        entry_type: 0,
        size: 65536,
        mtime_ms: 1700000000000,
        permissions: 0o644,
        chunk_size: 262144,
        chunk_count: 1,
    };
    let encoded = entry.encode();
    let decoded = EntryHeaderData::decode(&encoded).unwrap();
    assert_eq!(decoded.file_index, 7);
    assert_eq!(decoded.path, "some/deep/path/file.txt");
    assert_eq!(decoded.size, 65536);
    assert_eq!(decoded.chunk_size, 262144);
}

#[test]
fn test_chunk_data_roundtrip() {
    let data = vec![42u8; 1024];
    let hash = hasher::hash_chunk(&data);
    let chunk = ChunkDataFrame {
        file_index: 0,
        chunk_index: 5,
        data: data.clone(),
        blake3_hash: hash,
    };
    let encoded = chunk.encode();
    let decoded = ChunkDataFrame::decode(&encoded).unwrap();
    assert_eq!(decoded.file_index, 0);
    assert_eq!(decoded.chunk_index, 5);
    assert_eq!(decoded.data, data);
    assert_eq!(decoded.blake3_hash, hash);
}

#[test]
fn test_frame_type_roundtrip() {
    for ft in [
        FrameType::BundleHeader,
        FrameType::EntryHeader,
        FrameType::ChunkData,
        FrameType::EntryFooter,
        FrameType::BundleFooter,
    ] {
        let byte = ft as u8;
        let decoded = FrameType::from_u8(byte).unwrap();
        assert_eq!(decoded, ft);
    }
}

#[test]
fn test_chunk_size_selection() {
    // Small file
    assert_eq!(select_chunk_size(100, 0.0, 0.0), 100);

    // Medium file
    assert_eq!(select_chunk_size(1_000_000, 0.0, 0.0), 262_144);

    // Large file
    assert_eq!(select_chunk_size(100_000_000, 0.0, 0.0), 1_048_576);

    // Huge file
    assert_eq!(select_chunk_size(2_000_000_000, 0.0, 0.0), 4_194_304);

    // Bad network conditions — cap at 256KB
    assert_eq!(select_chunk_size(2_000_000_000, 100.0, 2.0), 262_144);
}

#[test]
fn test_resume_bitmap_roundtrip() {
    let bitmap = vec![true, false, true, true, false, false, true, false, true, true];
    let bytes = bitmap_to_bytes(&bitmap);
    let restored = bytes_to_bitmap(&bytes, bitmap.len());
    assert_eq!(bitmap, restored);
}

#[test]
fn test_resume_map_creation() {
    let map = create_resume_map(
        [0xAA; 16],
        [0xBB; 16],
        &[
            ("dir/file1.txt".into(), 500_000, 2),
            ("file2.bin".into(), 10_000_000, 10),
        ],
    );
    assert_eq!(map.entries.len(), 2);
    let f1 = map.entries.get("dir/file1.txt").unwrap();
    assert_eq!(f1.chunks_received.len(), 2);
    assert_eq!(f1.expected_size, 500_000);
    let f2 = map.entries.get("file2.bin").unwrap();
    assert_eq!(f2.chunks_received.len(), 10);
}

#[test]
fn test_control_message_encode_decode() {
    use swiftdrop_core::protocol::proto;
    use swiftdrop_core::protocol::proto::control_message::Payload;

    let ping = proto::Ping { timestamp: 123456789 };
    let msg = new_control_message(1, Payload::Ping(ping));

    let encoded = encode_control_message(&msg, None).unwrap();
    let decoded = decode_control_message(&encoded, None).unwrap();

    assert_eq!(decoded.sequence, 1);
    match decoded.payload {
        Some(Payload::Ping(p)) => assert_eq!(p.timestamp, 123456789),
        _ => panic!("Wrong payload type"),
    }
}

#[test]
fn test_control_message_hmac() {
    use swiftdrop_core::protocol::proto;
    use swiftdrop_core::protocol::proto::control_message::Payload;

    let key = [42u8; 32];
    let ping = proto::Ping { timestamp: 999 };
    let msg = new_control_message(1, Payload::Ping(ping));

    let encoded = encode_control_message(&msg, Some(&key)).unwrap();
    // Should verify OK with correct key
    let decoded = decode_control_message(&encoded, Some(&key)).unwrap();
    assert_eq!(decoded.sequence, 1);

    // Should fail with wrong key
    let wrong_key = [99u8; 32];
    let result = decode_control_message(&encoded, Some(&wrong_key));
    assert!(result.is_err());
}

#[test]
fn test_device_id_generation() {
    let id1 = DeviceId::generate();
    let id2 = DeviceId::generate();
    assert_ne!(id1, id2);
    assert_eq!(id1.0.len(), 8); // 4 bytes = 8 hex chars
}

#[test]
fn test_entry_footer_roundtrip() {
    let footer = EntryFooterData {
        file_index: 42,
        blake3_file_hash: [0xAB; 32],
    };
    let encoded = footer.encode();
    let decoded = EntryFooterData::decode(&encoded).unwrap();
    assert_eq!(decoded.file_index, 42);
    assert_eq!(decoded.blake3_file_hash, [0xAB; 32]);
}

#[test]
fn test_bundle_footer_roundtrip() {
    let footer = BundleFooterData {
        entry_count: 100,
        total_bytes: 50_000_000,
        blake3_bundle: [0xCD; 32],
    };
    let encoded = footer.encode();
    let decoded = BundleFooterData::decode(&encoded).unwrap();
    assert_eq!(decoded.entry_count, 100);
    assert_eq!(decoded.total_bytes, 50_000_000);
    assert_eq!(decoded.blake3_bundle, [0xCD; 32]);
}
