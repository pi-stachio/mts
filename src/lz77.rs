use std::collections::HashMap;

pub const WINDOW_SIZE: usize = 32 * 1024; // 32 KiB, same as classic DEFLATE
pub const MIN_MATCH: usize = 3;
pub const MAX_MATCH: usize = 258;

const MAX_CHAIN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Literal(u8),
    Match { distance: u16, length: u16 },
}

pub fn compress(input: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut pos = 0;

    let mut chains: HashMap<[u8; 3], Vec<usize>> = HashMap::new();

    while pos < input.len() {
        let (best_len, best_dist) = find_longest_match(input, pos, &chains);

        if best_len >= MIN_MATCH {
            tokens.push(Token::Match {
                distance: best_dist as u16,
                length: best_len as u16,
            });
            let end = pos + best_len;
            while pos < end {
                insert_position(input, pos, &mut chains);
                pos += 1;
            }
        } else {
            tokens.push(Token::Literal(input[pos]));
            insert_position(input, pos, &mut chains);
            pos += 1;
        }
    }

    tokens
}

fn insert_position(input: &[u8], pos: usize, chains: &mut HashMap<[u8; 3], Vec<usize>>) {
    if pos + 3 > input.len() {
        return;
    }
    let key = [input[pos], input[pos + 1], input[pos + 2]];
    let chain = chains.entry(key).or_default();
    chain.push(pos);
    if chain.len() > MAX_CHAIN {
        chain.remove(0);
    }
}

fn find_longest_match(
    input: &[u8],
    pos: usize,
    chains: &HashMap<[u8; 3], Vec<usize>>,
) -> (usize, usize) {
    if pos + MIN_MATCH > input.len() {
        return (0, 0);
    }

    let key = [input[pos], input[pos + 1], input[pos + 2]];
    let Some(candidates) = chains.get(&key) else {
        return (0, 0);
    };

    let window_start = pos.saturating_sub(WINDOW_SIZE);
    let max_len = (input.len() - pos).min(MAX_MATCH);

    let mut best_len = 0;
    let mut best_dist = 0;

    for &cand in candidates.iter().rev() {
        if cand < window_start {
            break;
        }

        let mut len = 0;
        while len < max_len && input[cand + len] == input[pos + len] {
            len += 1;
        }

        if len > best_len {
            best_len = len;
            best_dist = pos - cand;
            if len == max_len {
                break;
            }
        }
    }

    (best_len, best_dist)
}

pub fn decompress(tokens: &[Token]) -> Vec<u8> {
    let mut out = Vec::new();
    for token in tokens {
        match *token {
            Token::Literal(b) => out.push(b),
            Token::Match { distance, length } => {
                let start = out.len() - distance as usize;
                for i in 0..length as usize {
                    let b = out[start + i];
                    out.push(b);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_empty() {
        let tokens = compress(b"");
        assert_eq!(decompress(&tokens), b"");
    }

    #[test]
    fn roundtrip_no_repeats() {
        let data = b"abcdefg";
        let tokens = compress(data);
        assert_eq!(decompress(&tokens), data);
    }

    #[test]
    fn roundtrip_simple_repeat() {
        let data = b"abcabcabcabc";
        let tokens = compress(data);
        assert_eq!(decompress(&tokens), data);
        assert!(tokens.iter().any(|t| matches!(t, Token::Match { .. })));
    }

    #[test]
    fn roundtrip_overlapping_match() {
        let data = b"aaaaaaaaaa";
        let tokens = compress(data);
        assert_eq!(decompress(&tokens), data);
    }

    #[test]
    fn roundtrip_short_tail() {
        let data = b"abcabcxy";
        let tokens = compress(data);
        assert_eq!(decompress(&tokens), data);
    }

    #[test]
    fn roundtrip_larger_pseudo_random() {
        let data: Vec<u8> = (0..5000).map(|i| ((i * 37 + 11) % 256) as u8).collect();
        let tokens = compress(&data);
        assert_eq!(decompress(&tokens), data);
    }

    #[test]
    fn roundtrip_highly_repetitive_large_input() {
        let data = vec![b'z'; 200_000];
        let tokens = compress(&data);
        assert_eq!(decompress(&tokens), data);
    }
}