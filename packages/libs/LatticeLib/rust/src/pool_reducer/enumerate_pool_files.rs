// pool_reducer/enumerate_pool_files.rs — enumerate_pool_files, the top-level pool files of a directory.

use super::PoolReducerError;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns all `pool_*.json` files in `dir` (non-recursive, top level only).
/// Returns an empty `Vec` if the directory does not exist (pool never written).
pub(super) fn enumerate_pool_files(dir: &Path) -> Result<Vec<PathBuf>, PoolReducerError> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let read_dir = fs::read_dir(dir).map_err(|e| {
        PoolReducerError::PoolDirectoryUnreadable(format!("{}: {}", dir.display(), e))
    })?;
    let mut files = Vec::new();
    for entry in read_dir.filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if name.starts_with("pool_") && name.ends_with(".json") {
                files.push(path);
            }
        }
    }
    Ok(files)
}
