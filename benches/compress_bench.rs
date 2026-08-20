use compression_lib::{huffman, lz77};
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_lz77_compress(c: &mut Criterion) {
    let data = sample_data();
    c.bench_function("lz77_compress", |b| {
        b.iter(|| lz77::compress(black_box(&data)))
    });
}

fn bench_lz77_roundtrip(c: &mut Criterion) {
    let data = sample_data();
    c.bench_function("lz77_roundtrip", |b| {
        b.iter(|| {
            let tokens = lz77::compress(black_box(&data));
            lz77::decompress(black_box(&tokens))
        })
    });
}

fn bench_huffman_encode(c: &mut Criterion) {
    let data = sample_data();
    c.bench_function("huffman_encode", |b| {
        b.iter(|| huffman::encode(black_box(&data)).unwrap())
    });
}

fn bench_huffman_roundtrip(c: &mut Criterion) {
    let data = sample_data();
    c.bench_function("huffman_roundtrip", |b| {
        b.iter(|| {
            let encoded = huffman::encode(black_box(&data)).unwrap();
            huffman::decode(black_box(&encoded)).unwrap()
        })
    });
}

fn sample_data() -> Vec<u8> {
    let paragraph = b"the quick brown fox jumps over the lazy dog. \
                       the lazy dog barely noticed the quick brown fox. ";
    paragraph.iter().cycle().take(64 * 1024).copied().collect()
}

criterion_group!(
    benches,
    bench_lz77_compress,
    bench_lz77_roundtrip,
    bench_huffman_encode,
    bench_huffman_roundtrip,
);
criterion_main!(benches);