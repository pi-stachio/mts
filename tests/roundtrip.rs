use compression_lib::{huffman, lz77};
use proptest::prelude::*;


#[test]
fn lz77_roundtrip_empty() {
    let tokens = lz77::compress(b"");
    assert_eq!(lz77::decompress(&tokens), b"");
}

#[test]
fn lz77_roundtrip_single_byte() {
    let data = b"x";
    let tokens = lz77::compress(data);
    assert_eq!(lz77::decompress(&tokens), data);
}

#[test]
fn lz77_roundtrip_all_same_byte() {
    let data = vec![b'a'; 10_000];
    let tokens = lz77::compress(&data);
    assert_eq!(lz77::decompress(&tokens), data);
}

#[test]
fn huffman_roundtrip_empty() {
    let encoded = huffman::encode(b"").unwrap();
    assert_eq!(huffman::decode(&encoded).unwrap(), b"");
}

#[test]
fn huffman_roundtrip_single_byte() {
    let data = b"x";
    let encoded = huffman::encode(data).unwrap();
    assert_eq!(huffman::decode(&encoded).unwrap(), data);
}

#[test]
fn huffman_roundtrip_all_same_byte() {
    let data = vec![b'a'; 10_000];
    let encoded = huffman::encode(&data).unwrap();
    assert_eq!(huffman::decode(&encoded).unwrap(), data);
}

#[test]
fn huffman_decode_rejects_truncated_input() {
    let encoded = huffman::encode(b"hello world").unwrap();
    let truncated = &encoded[..encoded.len() - 1];
    assert!(huffman::decode(truncated).is_err());
}

#[test]
fn huffman_decode_rejects_empty_input() {
    assert!(huffman::decode(&[]).is_err());
}

proptest! {
    #[test]
    fn lz77_roundtrip_arbitrary_bytes(data: Vec<u8>) {
        let tokens = lz77::compress(&data);
        prop_assert_eq!(lz77::decompress(&tokens), data);
    }

    #[test]
    fn huffman_roundtrip_arbitrary_bytes(data: Vec<u8>) {
        let encoded = huffman::encode(&data).unwrap();
        let decoded = huffman::decode(&encoded).unwrap();
        prop_assert_eq!(decoded, data);
    }

    #[test]
    fn lz77_roundtrip_repetitive_bytes(
        pattern in prop::collection::vec(any::<u8>(), 1..20),
        repeats in 1usize..500,
    ) {
        let data: Vec<u8> = pattern.iter().cycle().take(pattern.len() * repeats).copied().collect();
        let tokens = lz77::compress(&data);
        prop_assert_eq!(lz77::decompress(&tokens), data);
    }

    #[test]
    fn huffman_roundtrip_skewed_distribution(
        common_byte: u8,
        rare_bytes in prop::collection::vec(any::<u8>(), 0..50),
        common_count in 1usize..2000,
    ) {
        let mut data = vec![common_byte; common_count];
        data.extend(rare_bytes);
        let encoded = huffman::encode(&data).unwrap();
        prop_assert_eq!(huffman::decode(&encoded).unwrap(), data);
    }
}