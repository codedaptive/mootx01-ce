//! Classifies the key path with `lstat`, links not followed.

use crate::KeyPathEntry;
use std::path::Path;

pub(crate) fn classify_key_path(path: &Path) -> std::io::Result<KeyPathEntry> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            let ft = meta.file_type();
            Ok(if ft.is_symlink() {
                KeyPathEntry::Occupied("symbolic link")
            } else if ft.is_dir() {
                KeyPathEntry::Occupied("directory")
            } else if ft.is_file() {
                KeyPathEntry::Regular
            } else {
                KeyPathEntry::Occupied("other")
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(KeyPathEntry::Absent),
        Err(e) => Err(e),
    }
}
