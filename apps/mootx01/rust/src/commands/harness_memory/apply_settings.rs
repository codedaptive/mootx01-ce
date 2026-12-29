use super::*;

pub(super) fn apply_settings(path: &Path, current: &Value, updated: &Value) -> Result<bool, String> {
    if updated == current {
        return Ok(false);
    }
    if path.exists() {
        backup_settings(path)?;
    }
    write_settings(path, updated)?;
    Ok(true)
}
