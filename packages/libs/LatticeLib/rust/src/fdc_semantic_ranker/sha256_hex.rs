// fdc_semantic_ranker/sha256_hex.rs — sha256_hex, the lowercase hex SHA-256 of a byte slice.

use substrate_kernel::sha256;

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    sha256::hash(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
