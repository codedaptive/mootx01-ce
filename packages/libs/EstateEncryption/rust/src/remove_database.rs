//! Removes a database file and its siblings, best-effort.

use crate::sibling;
use std::path::Path;

/// Remove a database file and its `-wal`, `-shm` and `-journal` siblings,
/// best-effort. Every caller removes a database copy the code owns (the
/// `.encrypting` copy, a copy under verification, a copy being swapped), so the
/// journal belongs with it. `export_encrypted_copy` refuses a destination that
/// has any of these siblings, so a stale one left by an earlier run must go
/// before the next export.
///
/// Only entries that are not directories are removed. A regular file or a
/// symlink is unlinked; a symlink is never followed, so its target directory and
/// that directory's contents are untouched. A directory at any of the four names
/// is left in place with its contents: `remove_file` cannot delete a directory,
/// and nothing here recurses.
pub fn remove_database(path: &Path) {
    let _ = std::fs::remove_file(path);
    for suffix in ["-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(sibling(path, suffix));
    }
}
