//! commands/drain/wal_sidecars.rs — `wal_sidecars`, the SQLite write-ahead-log
//! sidecars in a directory.

use std::path::Path;

/// The SQLite write-ahead-log sidecars (`*-wal`, `*-shm`) directly in
/// `directory`, sorted by name.
pub(crate) fn wal_sidecars(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with("-wal") || n.ends_with("-shm"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}
