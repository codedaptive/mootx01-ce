use std::path::{Path, PathBuf};

use super::{trash_mgr_store, TrashPath};

pub(crate) fn apply_replace(estate_files: &[PathBuf], configuration: &Path, trash: &TrashPath) -> Result<(), String> {
    for p in estate_files.iter().filter(|p| p.exists()) {
        trash(p).map_err(|e| format!("cannot trash {}: {e}", p.display()))?;
    }
    trash_mgr_store(configuration, trash)
}

#[cfg(test)]
#[path = "apply_replace_tests.rs"]
mod tests;
