//! Lowercase hex encoding.

/// Lowercase hex encode.
pub fn hex_enc(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
#[path = "hex_enc_tests.rs"]
mod tests;
