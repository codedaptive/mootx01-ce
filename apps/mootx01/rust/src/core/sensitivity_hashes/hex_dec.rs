//! Hex decoding.

/// Hex decode. Returns `None` on non-hex input or odd-length strings.
/// Non-ASCII input is rejected up front: slicing it in byte pairs would
/// split a multi-byte character and panic.
pub fn hex_dec(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for i in (0..s.len()).step_by(2) {
        let byte = u8::from_str_radix(&s[i..i + 2], 16).ok()?;
        out.push(byte);
    }
    Some(out)
}

#[cfg(test)]
#[path = "hex_dec_tests.rs"]
mod tests;
