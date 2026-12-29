// hkdf/derive_key.rs: RFC 5869 HKDF-SHA256 entry point (extract, then expand).

use super::derive_key_with_byte_salt;

pub fn derive_key(ikm: &[u8], salt: &str, info: &[u8], output_byte_count: usize) -> Vec<u8> {
    derive_key_with_byte_salt(ikm, salt.as_bytes(), info, output_byte_count)
}
