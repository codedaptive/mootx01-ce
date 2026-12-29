//! `open_refusal`, the typed wrapper for a SQLite initialization refusal.

use crate::error::VaultKitError;

/// Preserves the original SQLite initialization refusal in a typed error.
/// Its display text passes through verbatim, without a database or open-failure prefix.
pub(crate) fn open_refusal(
    refusal: persistence_kit::StorageError,
) -> VaultKitError {
    VaultKitError::SqliteInitializeRefused(refusal)
}
