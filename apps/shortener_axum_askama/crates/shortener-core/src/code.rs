//! Short code generation.
use crate::random;

const ALPHABET: &[u8; 62] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Generate a random base-62 code of `len` characters.
///
/// Use rejection sampling (`byte < 248`, since `248 = 4 * 62`) so every
/// character is exactly equally likely: no modulo bias
pub fn generate(len: usize) -> String {
    let mut out = String::with_capacity(len);
    let mut buf = [0u8; 32];
    while out.len() < len {
        random::fill(&mut buf);
        for &b in &buf {
            if b < 248 {
                out.push(ALPHABET[(b % 62) as usize] as char);
                if out.len() == len {
                    break;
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
    fn has_requested_length_and_alphabet() {
        for len in [1, 7, 40] {
            let code = generate(len);
            assert_eq!(code.len(), len);
            assert!(code.bytes().all(|b| ALPHABET.contains(&b)));
        }
    }

    #[test]
    fn codes_differ() {
        assert_ne!(generate(12), generate(12));
    }
}
