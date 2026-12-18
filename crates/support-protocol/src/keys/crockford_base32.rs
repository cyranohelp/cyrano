//! Crockford's base32 (https://www.crockford.com/base32.html), without padding
//! or check symbol: the most significant bits first, the last symbol's unused
//! bits zero.

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buffer: u16 = 0;
    let mut buffered_bits = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u16::from(byte);
        buffered_bits += 8;
        while buffered_bits >= 5 {
            buffered_bits -= 5;
            text.push(char::from(ALPHABET[usize::from((buffer >> buffered_bits) & 0x1f)]));
        }
    }
    if buffered_bits > 0 {
        text.push(char::from(ALPHABET[usize::from((buffer << (5 - buffered_bits)) & 0x1f)]));
    }
    text
}

/// Decodes as Crockford's decoding does: in either case, reading `I` and `L`
/// as `1` and `O` as `0`, and skipping hyphens. `None` for any other symbol,
/// or for unused bits that are not zero.
pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 5 / 8);
    let mut buffer: u16 = 0;
    let mut buffered_bits = 0;
    for character in text.chars().filter(|&character| character != '-') {
        buffer = (buffer << 5) | u16::from(symbol_value(character)?);
        buffered_bits += 5;
        if buffered_bits >= 8 {
            buffered_bits -= 8;
            bytes.push((buffer >> buffered_bits) as u8);
        }
    }
    // A whole symbol of padding, or unused bits set, would give a second text
    // form of the same bytes.
    let unused_bits = buffer & ((1 << buffered_bits) - 1);
    (buffered_bits < 5 && unused_bits == 0).then_some(bytes)
}

fn symbol_value(character: char) -> Option<u8> {
    let normalized = match character.to_ascii_uppercase() {
        'I' | 'L' => '1',
        'O' => '0',
        other => other,
    };
    ALPHABET.iter().position(|&symbol| char::from(symbol) == normalized).map(|position| position as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoding_reads_the_most_significant_bits_first() {
        // Exercise and verify
        assert_eq!(encode(&[0xff, 0x00]), "ZW00");
    }

    #[test]
    fn decoding_reverses_encoding() {
        // Setup SUT
        let bytes: Vec<u8> = (0..32).map(|index| index * 7 + 3).collect();

        // Exercise
        let decoded = decode(&encode(&bytes));

        // Verify
        assert_eq!(decoded, Some(bytes));
    }

    #[test]
    fn decoding_reads_lowercase_and_ambiguous_letters_as_crockford_does() {
        // Exercise
        let decoded = decode("zwil-oO00");

        // Verify
        assert_eq!(decoded.map(|bytes| encode(&bytes)), Some("ZW110000".to_owned()));
    }

    #[test]
    fn decoding_rejects_a_symbol_outside_the_alphabet() {
        // Exercise and verify
        assert_eq!(decode("ZU00"), None);
    }

    #[test]
    fn decoding_rejects_unused_bits_that_are_set() {
        // Exercise and verify
        assert_eq!(decode("ZW01"), None);
    }
}
