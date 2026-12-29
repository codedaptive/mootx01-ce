use super::*;
use crate::core::backup_beside::backup_beside;
use crate::core::unix_now_secs::unix_now_secs;

pub fn backup_settings(path: &Path) -> Result<PathBuf, String> {
    backup_beside(path, "mootx01-bak", unix_now_secs())
        .map_err(|e| format!("backup settings: {e}"))?
        .ok_or_else(|| format!("backup settings: {} does not exist", path.display()))
}
