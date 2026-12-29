//! `encode_base64` and `encode_base64url`: base64 encoders (RFC 4648).
//!
//! Two public functions in one file: they are the two alphabets of one
//! encoder, and encode_base64_tests.rs pins both.

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Standard base64 with `=` padding (RFC 4648 § 4), the form
/// `decode_base64` reads and Swift's `base64EncodedString()` writes.
pub fn encode_base64(bytes: &[u8]) -> String {
    encode(bytes, STANDARD, true)
}

/// Base64url without padding (RFC 4648 § 5).
pub(crate) fn encode_base64url(bytes: &[u8]) -> String {
    encode(bytes, URL, false)
}

fn encode(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0u32, |group, (index, &byte)| group | u32::from(byte) << (16 - 8 * index));
        for position in 0..4 {
            if position <= chunk.len() {
                text.push(char::from(alphabet[(group >> (18 - 6 * position) & 63) as usize]));
            } else if pad {
                text.push('=');
            }
        }
    }
    text
}

#[cfg(test)] #[path = "encode_base64_tests.rs"] mod tests;
