use std::path::Path;

use super::TrashPath;

pub(crate) fn trash_mgr_store(configuration: &Path, trash: &TrashPath) -> Result<(), String> {
    let mgr = configuration.join("moot-mgr");
    if mgr.exists() {
        trash(&mgr).map_err(|e| format!("cannot trash {}: {e}", mgr.display()))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "trash_mgr_store_tests.rs"]
mod tests;
