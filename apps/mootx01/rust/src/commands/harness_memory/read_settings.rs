use super::*;

pub fn read_settings(settings_path: &Path) -> Result<Value, String> {
    if !settings_path.exists() {
        return Ok(json!({}));
    }
    let bytes = fs::read(settings_path).map_err(|e| format!("read settings: {e}"))?;
    parse_settings(&bytes).map_err(|e| format!("parse settings.json: {e}"))
}
