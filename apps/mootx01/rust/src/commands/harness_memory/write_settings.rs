use super::*;

/// Write a pretty-printed settings object to disk (serde_json's default pretty
/// format).
pub fn write_settings(settings_path: &Path, value: &Value) -> Result<(), String> {
    if let Some(dir) = settings_path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("create settings dir: {e}"))?;
    }
    let pretty = serde_json::to_string_pretty(value).map_err(|e| format!("serialize: {e}"))?;
    fs::write(settings_path, pretty.as_bytes()).map_err(|e| format!("write settings: {e}"))
}
