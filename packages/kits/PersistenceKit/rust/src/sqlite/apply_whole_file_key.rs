//! Key a connection with the whole-file key, if there is one.

use super::*;

/// Whole-database at-rest encryption (Mode 3 / FullDatabase): supply the
/// estate key before any other access so SQLCipher can decrypt page 1 (the
/// schema) and every content page. This MUST be the first statement on the
/// connection. Modes 1/2 pass no key, leaving a normal unencrypted SQLite file,
/// so existing plaintext / row-encryption estates are unchanged.
/// `PRAGMA key = "x'<hex>'"` uses the 32 raw bytes directly as the cipher key
/// (no passphrase KDF — the key is already full-entropy). An inactive or
/// unreadable cipher status on `main` afterwards is `BackendError` carrying the
/// cipher-check text.
pub(super) fn apply_whole_file_key(conn: &Connection, key_literal: Option<&str>) -> StorageResult<()> {
    if let Some(key_literal) = key_literal {
        conn.execute_batch(&format!("PRAGMA key = {key_literal};"))
            .map_err(|e| StorageError::BackendError {
                underlying: crate::encryption::key_pragma_failure("", &e),
            })?;
        estate_encryption::require_cipher_active(conn, "main")
            .map_err(|e| StorageError::BackendError { underlying: e.to_string() })?;
    }
    Ok(())
}
