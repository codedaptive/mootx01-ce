use std::path::Path;

use super::wal_holds_nothing::wal_holds_nothing;
use crate::StorageError;

/// Whether `file` is a zero-length regular file, by `lstat`, beside a `-wal`
/// that is not absent or a zero-length regular file with one link. Such a
/// `-wal` can hold committed transactions the main file lacks, and SQLite
/// deletes the `-wal` of a zero-page database on the first read
/// (`pagerOpenWalIfPresent`). The admission refuses such a file before its
/// open and again just before its first SQL, on every pass.
pub(super) fn zero_length_main_beside_wal_data(file: &Path) -> bool {
    match file.symlink_metadata() {
        Ok(meta) => meta.file_type().is_file() && meta.len() == 0 && !wal_holds_nothing(file),
        Err(_) => false,
    }
}

/// The admission's refusal of a zero-length main file beside a `-wal` that
/// is not empty (`zero_length_main_beside_wal_data`).
pub(super) fn zero_length_main_beside_wal_refusal(path: &str) -> StorageError {
    StorageError::BackendUnavailable {
        reason: format!(
            "estate at {path} has a zero-length main file beside a -wal that is not empty: the -wal can hold \
             committed transactions the main file lacks, and SQLite deletes the -wal of a zero-page database \
             on its first read. The admission open does not open it; nothing was changed."
        ),
    }
}
