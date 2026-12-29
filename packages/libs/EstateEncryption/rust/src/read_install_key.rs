//! Reads `db.key` without writing anything.

use crate::{
    classify_key_path, install_key_path, install_key_phrase, path_occupied, read_no_follow,
    KeyPathEntry, MigrationError, MigrationResult, INSTALL_KEY_BYTE_COUNT,
};
use std::path::Path;

/// Read `db.key` for `directory` without writing anything. Never creates or
/// mints a key, never recreates one from a backup, and never creates a directory.
/// Takes no backup and never reads or writes a backup folder or record.
/// The key path is classified with `lstat` and never followed (K-2, K-3).
///
/// | key path                      | result                                      |
/// |-------------------------------|---------------------------------------------|
/// | link / directory / other      | `InstallKeyPathOccupied`                    |
/// | cannot be inspected           | `InstallKeyUnavailable`, `inspect: <os>`     |
/// | absent, or directory absent   | `InstallKeyUnavailable`, `the key file is absent` |
/// | regular, unreadable           | `InstallKeyUnavailable`, `the key file cannot be read: <os>` |
/// | regular, readable, not 32 bytes | `InstallKeyMalformed`, with the byte count |
/// | regular, readable, 32 bytes   | the key bytes                               |
///
/// A good key returns its bytes whatever the backup holds: the backup is not
/// consulted, and no backup record or folder is created.
/// For callers that must not write, including PersistenceKit Rust's admission open
/// (ruling R-266).
pub fn read_install_key(directory: &Path) -> MigrationResult<Vec<u8>> {
    let path = install_key_path(directory);
    match classify_key_path(&path) {
        Ok(KeyPathEntry::Occupied(kind)) => Err(path_occupied(&path, kind)),
        Ok(KeyPathEntry::Regular) => {
            let bytes = read_no_follow(&path, u64::MAX).map_err(|e| {
                MigrationError::InstallKeyUnavailable {
                    path: path.display().to_string(),
                    detail: install_key_phrase::key_file_unreadable(e),
                }
            })?;
            if bytes.len() != INSTALL_KEY_BYTE_COUNT {
                return Err(MigrationError::InstallKeyMalformed {
                    path: path.display().to_string(),
                    count: bytes.len(),
                });
            }
            Ok(bytes)
        }
        Ok(KeyPathEntry::Absent) => Err(MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: install_key_phrase::KEY_FILE_ABSENT.to_string(),
        }),
        Err(e) => Err(MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: format!("inspect: {e}"),
        }),
    }
}
