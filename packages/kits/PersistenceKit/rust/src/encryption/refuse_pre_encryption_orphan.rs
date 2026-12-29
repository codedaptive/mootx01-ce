//! `refuse_pre_encryption_orphan`: the R-93 guard every open and create runs first.

use std::path::Path;

use super::estate_encryption_error;
use crate::StorageResult;

/// Refuse to open or create an estate or shard at `path` while `<path>.pre-encryption`
/// holds an estate whose canonical file is gone or is zero bytes (R-93, R-123,
/// ESTATEENCRYPTION § 4.1). The published guard decides; its text is carried
/// unchanged, as `estate_encryption_error` carries custody text. A non-empty file
/// at `path` passes at once. Callers run it before a key is applied or any byte is
/// written at `path`: the `Absent`, `Empty` and `Ciphertext` arms of `decide_file_key`, the
/// row-encryption open in `SqliteStorage::new`, `SqliteShard::create`, and
/// `SqliteStorage::merge_shard`.
pub(crate) fn refuse_pre_encryption_orphan(path: &Path) -> StorageResult<()> {
    estate_encryption::check_pre_encryption_orphan(path).map_err(estate_encryption_error)
}
