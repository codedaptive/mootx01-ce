//! Key-hex decoding for the `convert` and `digest` examples.
//!
//! Both examples include this file as their own `key_hex` module, so each binary
//! compiles its own copy. Only `digest` runs tests (`test = true` in
//! `rust/Cargo.toml`), so the `#[cfg(test)]` vectors below run in its test
//! harness.

/// An estate key is 32 raw bytes (ESTATEENCRYPTION_SPEC E-2).
const KEY_BYTES: usize = 32;

/// Decodes the key argument: exactly 64 ASCII hex digits, either case, which is
/// the 32 raw key bytes of ESTATEENCRYPTION_SPEC E-2. Anything else, the empty
/// string and any other even length included, is None, with no panic. A
/// byte-index slice of the argument would panic on a multi-byte character, and
/// the panic text would repeat the whole key on stderr; this reads the bytes and
/// never slices text.
pub fn parse_key_hex(h: &str) -> Option<Vec<u8>> {
    let bytes = h.as_bytes();
    if bytes.len() != 2 * KEY_BYTES {
        return None;
    }
    // char::to_digit(16) accepts only 0-9, a-f and A-F. A byte at or above 0x80
    // becomes a char above U+007F, which is not a digit, so non-ASCII fails here.
    bytes
        .chunks(2)
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16)?;
            let low = (pair[1] as char).to_digit(16)?;
            Some((high * 16 + low) as u8)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_key_hex;

    /// 32 raw key bytes (SPEC E-2) as 64 hex digits.
    const KEY_64: &str = "00ff0A1b2C3d4E5f00ff0A1b2C3d4E5f00ff0A1b2C3d4E5f00ff0A1b2C3d4E5f";

    #[test]
    fn parse_key_hex_accepts_exactly_64_ascii_hex_digits_in_either_case() {
        let key = parse_key_hex(KEY_64).expect("64 hex digits are a key");
        assert_eq!(key.len(), 32);
        assert_eq!(&key[..8], [0x00, 0xff, 0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f]);
        assert_eq!(parse_key_hex(&KEY_64.to_uppercase()), Some(key.clone()));
        assert_eq!(parse_key_hex(&KEY_64.to_lowercase()), Some(key));
    }

    #[test]
    fn parse_key_hex_rejects_any_other_length_non_hex_and_non_ascii_without_panicking() {
        // Even lengths other than 64 (the empty key included) and odd lengths.
        for len in [0usize, 2, 4, 62, 66, 128] {
            assert_eq!(parse_key_hex(&"a".repeat(len)), None, "{len} digits must be rejected");
        }
        for len in [1usize, 63, 65] {
            assert_eq!(parse_key_hex(&"a".repeat(len)), None, "{len} digits must be rejected");
        }
        // 64 characters that are not all hex digits.
        for bad in ["z", "g", "+", "-", " "] {
            let key = format!("{}{}", &KEY_64[..63], bad);
            assert_eq!(parse_key_hex(&key), None, "{bad:?} in a 64-character key must be rejected");
        }
        // Multi-byte characters: 32 of them are 64 bytes, and 31 plus 2 hex digits
        // are 64 bytes too. Neither may panic or decode.
        assert_eq!(parse_key_hex(&"\u{e9}".repeat(32)), None);
        assert_eq!(parse_key_hex(&format!("{}00", "\u{e9}".repeat(31))), None);
    }
}
