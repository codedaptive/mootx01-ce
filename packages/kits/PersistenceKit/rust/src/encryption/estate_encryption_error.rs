//! The two maps from EstateEncryption's `MigrationError` onto `StorageError`.

use crate::StorageError;

/// Preserve a process-wide SQLite initialization refusal as a typed error.
/// Every other EstateEncryption error retains its fix-it text in `BackendError`.
pub(crate) fn estate_encryption_error(e: estate_encryption::MigrationError) -> StorageError {
    match e {
        estate_encryption::MigrationError::SqliteInitializeFailed { rc } => {
            StorageError::SqliteInitializeFailed { rc }
        }
        other => StorageError::BackendError { underlying: other.to_string() },
    }
}

/// Preserve the typed initialization refusal through the shared mapper; all
/// other pre-mint scan failures stay `BackendUnavailable`, not `BackendError`.
/// An unreadable directory is a refusal to mint a key, never an empty directory.
pub(crate) fn install_key_scan_error(e: estate_encryption::MigrationError) -> StorageError {
    match e {
        init @ estate_encryption::MigrationError::SqliteInitializeFailed { .. } => {
            estate_encryption_error(init)
        }
        other => StorageError::BackendUnavailable { reason: other.to_string() },
    }
}
