//! `derive_id`: a deterministic UUID string from review id components.

use sha2::{Digest, Sha256};

use super::review_namespace::REVIEW_NAMESPACE;

/// Derive a deterministic UUID string from a slice of components.
///
/// Algorithm: SHA-256(REVIEW_NAMESPACE + components.join("\0")), first 16 bytes.
/// Then set UUID version marker (byte 6 high nibble = 0x5) and RFC 4122 variant
/// (byte 8 high two bits = 0b10). Output is lowercase hyphenated string.
pub fn derive_id(components: &[&str]) -> String {
    let input = components.join("\0");
    let mut hasher = Sha256::new();
    hasher.update(REVIEW_NAMESPACE);
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();

    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);

    // UUID version 5 marker: high nibble of byte 6 = 0x5 → byte[6] = 0x5X
    bytes[6] = (bytes[6] & 0x0F) | 0x50;
    // RFC 4122 variant: high two bits of byte 8 = 0b10 → byte[8] = 0b10xxxxxx
    bytes[8] = (bytes[8] & 0x3F) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5],
        bytes[6], bytes[7],
        bytes[8], bytes[9],
        bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
    )
}

#[cfg(test)]
#[path = "derive_id_tests.rs"]
mod tests;
