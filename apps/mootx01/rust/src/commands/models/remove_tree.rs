//! commands/models/remove_tree.rs — remove a temporary file or tree if it exists.

use std::path::Path;

use super::normalize_modes;

/// Remove a temporary file or tree if it exists, after `normalize_modes` so a
/// read-only directory in it cannot block the removal. A path that does not
/// exist is not an error.
pub fn remove_tree(path: &Path) -> Result<(), String> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    if metadata.is_dir() {
        normalize_modes(path)?;
        std::fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}
