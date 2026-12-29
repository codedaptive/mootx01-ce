use sha2::{Digest, Sha256};

/// Lowercase hex SHA-256 digest of raw bytes. The vault hashes
/// (`hash_all_notes`, `vault_export_stamps`) and the process-model receipts
/// (`process_model_runtime`) share it so their hashes agree.
pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}
