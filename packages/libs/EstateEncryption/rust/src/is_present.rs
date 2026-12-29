//! Whether anything is at a path, links not followed.

use crate::{MigrationResult, sqlite_error};
use std::path::Path;

/// True when anything is at `path`, checked without following a symlink, so a
/// dangling symlink counts as present. `NotFound` means absent. `InvalidInput`
/// means absent only for a path containing a NUL, which names no file. Every
/// other error, including `ENOTDIR` for a path under a regular file, is refused
/// as `the destination could not be checked`, so an unreadable path is never
/// treated as free.
pub(crate) fn is_present(path: &Path) -> MigrationResult<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e)
            if e.kind() == std::io::ErrorKind::InvalidInput
                && path.as_os_str().as_encoded_bytes().contains(&0) =>
        {
            Ok(false)
        }
        Err(_) => Err(sqlite_error("attach", "the destination could not be checked")),
    }
}
