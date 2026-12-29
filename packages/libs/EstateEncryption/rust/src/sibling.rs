//! A path with a suffix appended to its file name.

use std::path::{Path, PathBuf};

/// `path` with `suffix` appended to the file name (`estate.sqlite-wal`).
pub(crate) fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}
