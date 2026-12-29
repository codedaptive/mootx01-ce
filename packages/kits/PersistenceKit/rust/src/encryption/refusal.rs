//! `refusal`: a refused key decision as the raw-connection helpers' rusqlite error.

use crate::StorageError;

/// A key decision that refused, as the rusqlite error the raw-connection
/// helpers return: `SQLITE_CANTOPEN` with the refusal text.
pub(super) fn refusal(e: StorageError) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CANTOPEN),
        Some(e.to_string()),
    )
}
