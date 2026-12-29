//! `sqlite_open_v2`: the kit's SQLite open through EstateEncryption's R-261 gate.

use std::path::Path;

use super::estate_encryption_error;
use crate::StorageResult;

// EstateEncryption owns the R-261 gate; PK maps its outer error to the storage
// layer's error type before exposing it to callers (R-272).
/// Open through the R-261 recorded-initialization gate.
///
/// A process-wide initialization refusal becomes
/// `StorageError::SqliteInitializeFailed { rc }` before anything is opened (R-272).
/// The inner result is rusqlite's open result, unchanged for the caller to map.
pub fn sqlite_open_v2<P: AsRef<Path>>(
    path: P,
    flags: rusqlite::OpenFlags,
) -> StorageResult<rusqlite::Result<rusqlite::Connection>> {
    estate_encryption::sqlite_open_v2(path, flags).map_err(estate_encryption_error)
}
