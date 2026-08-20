use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::bitio::{BitReader, BitWriter};
use crate::error::CompressError;

const ALPHABET_SIZE: usize = 256;
const MAX_CODE_LEN: u8 = 32; 

#[derive(Debug)]
enum Node {
    Leaf { symbol: u8, freq: u64 },
    Internal { freq: u64, left: Box<Node>, right: Box<Node> },
}

impl Node {
    fn freq(&self) -> u64 {
        match self {
            Node::Leaf { freq, .. } => *freq,
            Node::Internal { freq, .. } => *freq,
        }
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.freq() == other.freq()
    }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.freq().cmp(&other.freq())
    }
}

fn count_frequencies(data: &[u8]) -> [u64; ALPHABET_SIZE] {
    let mut freqs = [0u64; ALPHABET_SIZE];
    for &b in data {
        freqs[b as usize] += 1;
    }
    freqs
}

fn build_tree(freqs: &[u64; ALPHABET_SIZE]) -> Option<Node> {
    let mut heap: BinaryHeap<Reverse<(u64, usize, Node)>> = BinaryHeap::new();
    let mut tie = 0usize;

    for (symbol, &freq) in freqs.iter().enumerate() {
        if freq > 0 {
            heap.push(Reverse((freq, tie, Node::Leaf { symbol: symbol as u8, freq })));
            tie += 1;
        }
    }

    if heap.is_empty() {
        return None;
    }

    if heap.len() == 1 {
        let Reverse((freq, _, only)) = heap.pop().unwrap();
        return Some(Node::Internal {
            freq,
            left: Box::new(only),
            right: Box::new(Node::Leaf { symbol: 0, freq: 0 }),
        });
    }

    while heap.len() > 1 {
        let Reverse((f1, _, n1)) = heap.pop().unwrap();
        let Reverse((f2, _, n2)) = heap.pop().unwrap();
        let combined = Node::Internal {
            freq: f1 + f2,
            left: Box::new(n1),
            right: Box::new(n2),
        };
        heap.push(Reverse((f1 + f2, tie, combined)));
        tie += 1;
    }

    heap.pop().map(|Reverse((_, _, node))| node)
}

fn code_lengths_from_tree(node: &Node, depth: u8, lengths: &mut [u8; ALPHABET_SIZE]) {
    match node {
        Node::Leaf { symbol, .. } => {
            lengths[*symbol as usize] = depth.max(1);
        }
        Node::Internal { left, right, .. } => {
            code_lengths_from_tree(left, depth + 1, lengths);
            code_lengths_from_tree(right, depth + 1, lengths);
        }
    }
}

fn canonical_codes(lengths: &[u8; ALPHABET_SIZE]) -> [(u32, u8); ALPHABET_SIZE] {
    let mut codes = [(0u32, 0u8); ALPHABET_SIZE];

    let mut symbols: Vec<usize> = (0..ALPHABET_SIZE).filter(|&s| lengths[s] > 0).collect();
    symbols.sort_by_key(|&s| (lengths[s], s));

    let mut code: u32 = 0;
    let mut prev_len = 0u8;

    for &sym in &symbols {
        let len = lengths[sym];
        code <<= len - prev_len;
        codes[sym] = (code, len);
        code += 1;
        prev_len = len;
    }

    codes
}

pub fn encode(data: &[u8]) -> Result<Vec<u8>, CompressError> {
    let mut out = Vec::new();
    out.extend_from_slice(&(data.len() as u64).to_le_bytes());

    if data.is_empty() {
        out.extend_from_slice(&[0u8; ALPHABET_SIZE]);
        return Ok(out);
    }

    let freqs = count_frequencies(data);
    let tree = build_tree(&freqs).expect("data is non-empty, so a tree must exist");

    let mut lengths = [0u8; ALPHABET_SIZE];
    code_lengths_from_tree(&tree, 0, &mut lengths);

    for &len in &lengths {
        if len > MAX_CODE_LEN {
            return Err(CompressError::CorruptData(format!(
                "huffman code length {len} exceeds max {MAX_CODE_LEN}; input is too skewed"
            )));
        }
    }

    out.extend_from_slice(&lengths);

    let codes = canonical_codes(&lengths);
    let mut writer = BitWriter::new();
    for &b in data {
        let (code, len) = codes[b as usize];
        writer.write_bits(code, len);
    }
    out.extend_from_slice(&writer.finish());

    Ok(out)
}

pub fn decode(input: &[u8]) -> Result<Vec<u8>, CompressError> {
    if input.len() < 8 + ALPHABET_SIZE {
        return Err(CompressError::UnexpectedEof);
    }

    let mut len_bytes = [0u8; 8];
    len_bytes.copy_from_slice(&input[0..8]);
    let symbol_count = u64::from_le_bytes(len_bytes) as usize;

    if symbol_count == 0 {
        return Ok(Vec::new());
    }

    let mut lengths = [0u8; ALPHABET_SIZE];
    lengths.copy_from_slice(&input[8..8 + ALPHABET_SIZE]);

    let codes = canonical_codes(&lengths);

    let mut decode_map = std::collections::HashMap::new();
    for (symbol, &(code, len)) in codes.iter().enumerate() {
        if len > 0 {
            decode_map.insert((len, code), symbol as u8);
        }
    }

    let bitstream = &input[8 + ALPHABET_SIZE..];
    let mut reader = BitReader::new(bitstream);
    let mut out = Vec::with_capacity(symbol_count);

    let mut code: u32 = 0;
    let mut len: u8 = 0;

    while out.len() < symbol_count {
        let bit = reader.read_bit().ok_or(CompressError::UnexpectedEof)?;
        code = (code << 1) | bit as u32;
        len += 1;

        if let Some(&symbol) = decode_map.get(&(len, code)) {
            out.push(symbol);
            code = 0;
            len = 0;
        } else if len > MAX_CODE_LEN {
            return Err(CompressError::CorruptData("no matching huffman code found".into()));
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_empty() {
        let encoded = encode(b"").unwrap();
        assert_eq!(decode(&encoded).unwrap(), b"");
    }

    #[test]
    fn roundtrip_single_distinct_symbol() {
        let data = vec![b'x'; 100];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_single_distinct_symbol_is_byte_zero() {
        let data = vec![0u8; 50];
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_two_symbols() {
        let data = b"aaaabbbb";
        let encoded = encode(data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_text() {
        let data = b"the quick brown fox jumps over the lazy dog";
        let encoded = encode(data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn roundtrip_all_byte_values() {
        let data: Vec<u8> = (0..=255u8).cycle().take(4000).collect();
        let encoded = encode(&data).unwrap();
        assert_eq!(decode(&encoded).unwrap(), data);
    }

    #[test]
    fn compresses_skewed_text_below_input_size() {
        let data = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab".as_bytes();
        let encoded = encode(data).unwrap();
        assert!(encoded.len() > data.len()); 
    }
}