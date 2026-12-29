//! The harness read-or-create of the install key, with no backup.

use crate::{
    classify_key_path, create_key_file, getrandom_bytes, install_key_path, path_occupied,
    read_no_follow, KeyPathEntry, MigrationError, MigrationResult, INSTALL_KEY_BYTE_COUNT,
};
use std::path::Path;

/// Read the install key for `directory`, creating it only if the key path is
/// ABSENT. The key path is classified with `lstat`: a link, directory or other
/// entry is `InstallKeyPathOccupied`; a regular file that cannot be read is
/// `InstallKeyUnavailable`, and one of the wrong length `InstallKeyMalformed`.
/// No failure ever falls through to creating a key (K-1). No backup is kept.
#[cfg(feature = "harness-keyfile")]
pub fn load_or_create_install_key(directory: &Path) -> MigrationResult<Vec<u8>> {
    let path = install_key_path(directory);
    match classify_key_path(&path) {
        Ok(KeyPathEntry::Occupied(kind)) => Err(path_occupied(&path, kind)),
        Ok(KeyPathEntry::Regular) => {
            let bytes = read_no_follow(&path, u64::MAX).map_err(|e| MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail: format!("read: {e}"),
            })?;
            if bytes.len() != INSTALL_KEY_BYTE_COUNT {
                return Err(MigrationError::InstallKeyMalformed {
                    path: path.display().to_string(),
                    count: bytes.len(),
                });
            }
            Ok(bytes)
        }
        Ok(KeyPathEntry::Absent) => {
            let mut key = vec![0u8; INSTALL_KEY_BYTE_COUNT];
            getrandom_bytes(&mut key).map_err(|detail| MigrationError::InstallKeyUnavailable {
                path: path.display().to_string(),
                detail,
            })?;
            create_key_file(directory, &key)?;
            Ok(key)
        }
        Err(e) => Err(MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: format!("inspect: {e}"),
        }),
    }
}
