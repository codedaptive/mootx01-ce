//! `decode_base64`: the bookmark argument's base64 decode.

/// Strict standard base64, as Swift's `Data(base64Encoded:)` with no options
/// reads it: the standard alphabet, a length that is a multiple of 4, at most
/// two `=` and only at the end, no whitespace. Anything else is `None`.
pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let padding = bytes.iter().rev().take_while(|&&byte| byte == b'=').count();
    if padding > 2 {
        return None;
    }
    let body = &bytes[..bytes.len() - padding];
    let mut decoded = Vec::with_capacity(body.len() / 4 * 3 + 2);
    for chunk in body.chunks(4) {
        let mut group: u32 = 0;
        for &byte in chunk {
            group = (group << 6) | u32::from(sextet(byte)?);
        }
        group <<= 6 * (4 - chunk.len());
        decoded.extend_from_slice(&group.to_be_bytes()[1..chunk.len()]);
    }
    Some(decoded)
}

fn sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)] #[path = "decode_base64_tests.rs"] mod tests;
