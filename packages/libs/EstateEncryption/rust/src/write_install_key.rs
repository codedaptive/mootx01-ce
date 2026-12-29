//! The harness write of the install key, with no backup.

use crate::{
    classify_key_path, create_key_file, install_key_path, path_occupied, KeyPathEntry,
    MigrationError, MigrationResult, INSTALL_KEY_BYTE_COUNT,
};
use std::path::Path;

/// Write `key` as the install key for `directory` when the key path is ABSENT.
/// Nothing is ever deleted first (K-2): a regular file already there is
/// `InstallKeyExists` and keeps its bytes; a link, directory or other entry is
/// `InstallKeyPathOccupied`. Creation is at mode 0600 (`create_key_file`: a
/// staged temp published by a hard link that never replaces an entry), and
/// always atomic (SPEC § 8.2). A key directory that cannot hold a hard link has
/// no fallback: the write refuses with `InstallKeyUnavailable` and the
/// `key_links_unsupported` phrase, and nothing is written at `db.key`. No
/// backup is kept.
#[cfg(feature = "harness-keyfile")]
pub fn write_install_key(key: &[u8], directory: &Path) -> MigrationResult<()> {
    let path = install_key_path(directory);
    if key.len() != INSTALL_KEY_BYTE_COUNT {
        return Err(MigrationError::InstallKeyMalformed {
            path: path.display().to_string(),
            count: key.len(),
        });
    }
    match classify_key_path(&path) {
        Ok(KeyPathEntry::Absent) => create_key_file(directory, key),
        Ok(KeyPathEntry::Regular) => {
            Err(MigrationError::InstallKeyExists { path: path.display().to_string() })
        }
        Ok(KeyPathEntry::Occupied(kind)) => Err(path_occupied(&path, kind)),
        Err(e) => Err(MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: format!("inspect: {e}"),
        }),
    }
}
