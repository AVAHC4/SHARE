use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use swiftdrop_core::transfer::hasher;

fn bench_blake3_hash(c: &mut Criterion) {
    let mut group = c.benchmark_group("blake3");

    for size in [1024, 65536, 262144, 1_048_576, 4_194_304] {
        let data = vec![42u8; size];
        group.throughput(Throughput::Bytes(size as u64));
        group.bench_with_input(
            format!("hash_chunk_{}", size),
            &data,
            |b, data| {
                b.iter(|| hasher::hash_chunk(data));
            },
        );
    }

    group.finish();
}

fn bench_chunk_verify(c: &mut Criterion) {
    let data = vec![42u8; 262_144]; // 256 KB
    let hash = hasher::hash_chunk(&data);

    c.bench_function("verify_chunk_256kb", |b| {
        b.iter(|| hasher::verify_chunk(&data, &hash));
    });
}

fn bench_incremental_hasher(c: &mut Criterion) {
    let data = vec![42u8; 1_048_576]; // 1 MB in 256KB chunks

    c.bench_function("incremental_hash_1mb", |b| {
        b.iter(|| {
            let mut h = hasher::IncrementalHasher::new();
            for chunk in data.chunks(262_144) {
                h.update(chunk);
            }
            h.finalize()
        });
    });
}

fn bench_bundle_hash(c: &mut Criterion) {
    let hashes: Vec<[u8; 32]> = (0..1000).map(|i| {
        hasher::hash_chunk(&[i as u8; 32])
    }).collect();

    c.bench_function("bundle_hash_1000_files", |b| {
        b.iter(|| hasher::compute_bundle_hash(&hashes));
    });
}

criterion_group!(benches, bench_blake3_hash, bench_chunk_verify, bench_incremental_hasher, bench_bundle_hash);
criterion_main!(benches);
