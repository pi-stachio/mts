use crate::error::CompressError;
use crate::lz77::{self, Token};
use crate::huffman;

const TAG_LITERAL: u8 = 0;
const TAG_MATCH: u8 = 1;

const MARKER_RAW: u8 = 0;
const MARKER_COMPRESSED: u8 = 1;

fn serialize_tokens(tokens: &[Token]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tokens.len() * 2);
    for token in tokens {
        match *token {
            Token::Literal(b) => {
                out.push(TAG_LITERAL);
                out.push(b);
            }
            Token::Match { distance, length } => {
                out.push(TAG_MATCH);
                out.extend_from_slice(&distance.to_le_bytes());
                out.extend_from_slice(&length.to_le_bytes());
            }
        }
    }
    out
}

fn deserialize_tokens(bytes: &[u8]) -> Result<Vec<Token>, CompressError> {
    let mut tokens = Vec::new();
    let mut pos = 0;

    while pos < bytes.len() {
        match bytes[pos] {
            TAG_LITERAL => {
                if pos + 2 > bytes.len() {
                    return Err(CompressError::CorruptData(
                        "truncated literal token".into(),
                    ));
                }
                tokens.push(Token::Literal(bytes[pos + 1]));
                pos += 2;
            }
            TAG_MATCH => {
                if pos + 5 > bytes.len() {
                    return Err(CompressError::CorruptData("truncated match token".into()));
                }
                let distance = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]);
                let length = u16::from_le_bytes([bytes[pos + 3], bytes[pos + 4]]);
                tokens.push(Token::Match { distance, length });
                pos += 5;
            }
            tag => {
                return Err(CompressError::CorruptData(format!(
                    "unknown token tag {tag}"
                )));
            }
        }
    }

    Ok(tokens)
}

pub fn compress(input: &[u8]) -> Result<Vec<u8>, CompressError> {
    let tokens = lz77::compress(input);
    let serialized = serialize_tokens(&tokens);
    let encoded = huffman::encode(&serialized)?;

    let mut out = Vec::with_capacity(encoded.len().min(input.len()) + 1);
    if encoded.len() < input.len() {
        out.push(MARKER_COMPRESSED);
        out.extend_from_slice(&encoded);
    } else {
        out.push(MARKER_RAW);
        out.extend_from_slice(input);
    }
    Ok(out)
}

pub fn decompress(input: &[u8]) -> Result<Vec<u8>, CompressError> {
    let (marker, rest) = input.split_first().ok_or(CompressError::UnexpectedEof)?;
    match *marker {
        MARKER_RAW => Ok(rest.to_vec()),
        MARKER_COMPRESSED => {
            let serialized = huffman::decode(rest)?;
            let tokens = deserialize_tokens(&serialized)?;
            Ok(lz77::decompress(&tokens))
        }
        tag => Err(CompressError::CorruptData(format!(
            "unknown pipeline marker {tag}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn roundtrip_empty() {
        let compressed = compress(b"").unwrap();
        assert_eq!(decompress(&compressed).unwrap(), b"");
    }

    #[test]
    fn roundtrip_text() {
        let data = b"the quick brown fox jumps over the lazy dog. the lazy dog barely noticed.";
        let compressed = compress(data).unwrap();
        assert_eq!(decompress(&compressed).unwrap(), data);
    }

    #[test]
    fn roundtrip_repetitive() {
        let data = vec![b'z'; 50_000];
        let compressed = compress(&data).unwrap();
        assert_eq!(decompress(&compressed).unwrap(), data);
    }

    #[test]
    fn decompress_rejects_garbage() {
        assert!(decompress(&[1, 2, 3]).is_err());
    }

    #[test]
    fn never_inflates_beyond_input_plus_one_byte() {
        for data in [
            &b""[..],
            b"x",
            b"hello world, hello world, hello world",
            b"abcdefghijklmnopqrstuvwxyz",
        ] {
            let compressed = compress(data).unwrap();
            assert!(compressed.len() <= data.len() + 1);
            assert_eq!(decompress(&compressed).unwrap(), data);
        }
    }

    proptest! {
        #[test]
        fn roundtrip_arbitrary_bytes(data: Vec<u8>) {
            let compressed = compress(&data).unwrap();
            prop_assert_eq!(decompress(&compressed).unwrap(), data);
        }

        #[test]
        fn never_inflates_beyond_input_plus_one_byte_arbitrary(data: Vec<u8>) {
            let compressed = compress(&data).unwrap();
            prop_assert!(compressed.len() <= data.len() + 1);
        }
    }
}
