//! `sha256_hex`: SHA-256 of a string, lowercase hex.

use substrate_kernel::sha256;

pub fn sha256_hex(input: &str) -> String {
    sha256::hash(input.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
