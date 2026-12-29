//! Writes the moot-mgr control token file.

use std::path::PathBuf;

use super::mgr_control_token_file::mgr_control_token_file;

#[cfg(target_os = "windows")]
pub fn write_mgr_control_token(token: &str) -> Result<PathBuf, String> {
    let path = mgr_control_token_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    std::fs::write(&path, format!("{token}\n")).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}
