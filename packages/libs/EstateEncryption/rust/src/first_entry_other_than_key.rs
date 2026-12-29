//! The lowest entry other than `db.key` in a key directory.

use crate::{MigrationError, MigrationResult, INSTALL_KEY_FILE_NAME};
use std::path::Path;

/// The lowest name by raw name bytes, other than `db.key`, in `directory` (R-45).
/// A directory that does not exist holds nothing. A listing that fails for any
/// other reason is `InstallKeyUnavailable` naming the directory, so a removal
/// never proceeds on a directory it could not read. Names are compared as the
/// raw bytes the listing returned, so a name that is not valid UTF-8 is ordered
/// by those bytes; only the reported text is converted lossily.
pub(crate) fn first_entry_other_than_key(directory: &Path) -> MigrationResult<Option<String>> {
    let unavailable = |e: std::io::Error| MigrationError::InstallKeyUnavailable {
        path: directory.display().to_string(),
        detail: format!("list the key directory: {e}"),
    };
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(unavailable(e)),
    };
    let mut lowest: Option<std::ffi::OsString> = None;
    for entry in entries {
        let name = entry.map_err(unavailable)?.file_name();
        // `as_encoded_bytes` is the raw name on unix; on Windows it is WTF-8,
        // which equals UTF-8 for every name that is valid Unicode.
        let bytes = name.as_encoded_bytes();
        if bytes == INSTALL_KEY_FILE_NAME.as_bytes() {
            continue;
        }
        if lowest.as_ref().map_or(true, |l| bytes < l.as_encoded_bytes()) {
            lowest = Some(name);
        }
    }
    Ok(lowest.map(|name| name.to_string_lossy().into_owned()))
}
