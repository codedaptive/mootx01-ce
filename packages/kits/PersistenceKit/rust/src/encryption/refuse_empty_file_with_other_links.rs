//! `refuse_empty_file_with_other_links`: the R-55 refusal of a zero-length file with other hard links.

use std::path::Path;

use crate::{StorageError, StorageResult};

/// Refuse a zero-length regular file with more than one hard link (R-55,
/// EstateEncryption Caller duty 9). `detect_estate_file_state` reports it as
/// `Ciphertext` and carries no reason, so the wording is the opener's. Unix
/// only: Rust on Windows has no stable link count (R-55 documents it there).
/// A symbolic link at the path classifies as `Ciphertext`, never `Empty`
/// (R-46); `SqliteStorage::new` refuses it before this runs.
pub(crate) fn refuse_empty_file_with_other_links(db_path: &Path) -> StorageResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if let Ok(meta) = std::fs::symlink_metadata(db_path) {
            if meta.file_type().is_file() && meta.len() == 0 && meta.nlink() > 1 {
                return Err(StorageError::BackendError {
                    underlying: format!(
                        "estate at {} is an empty file that has other links ({} names reach it); \
                         refusing to create an estate in it, because the key would be written into \
                         a file another path also reaches. Remove the other links, or the file, \
                         and open again.",
                        db_path.display(),
                        meta.nlink()
                    ),
                });
            }
        }
    }
    #[cfg(not(unix))]
    let _ = db_path;
    Ok(())
}
