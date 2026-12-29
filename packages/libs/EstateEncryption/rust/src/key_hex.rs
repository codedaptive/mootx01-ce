//! Lowercase hex of a raw estate key.

/// Lowercase hex of the raw 32-byte estate key. Never log or embed the result
/// in errors.
pub fn key_hex(key: &[u8]) -> String {
    let mut s = String::with_capacity(key.len() * 2);
    for b in key {
        s.push_str(&format!("{b:02x}"));
    }
    s
}
