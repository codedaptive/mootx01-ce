//! `assert_integrity`: `PRAGMA integrity_check` on a database.

use std::path::Path;

use super::ee_assert_integrity;
use crate::StorageResult;

/// `PRAGMA integrity_check` on the database at `path`.
pub fn assert_integrity(path: &Path, key: Option<&[u8]>) -> StorageResult<()> {
    ee_assert_integrity(path, key).map_err(crate::encryption::estate_encryption_error)
}
