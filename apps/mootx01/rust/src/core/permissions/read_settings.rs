//! `read_settings`: the settings file as a JSON object, tolerating a BOM and an absent file.

use std::path::Path;

use crate::core::merge::MergeError;

pub(super) fn read_settings(path: &Path) -> Result<serde_json::Value, MergeError> {
    if !path.exists() {
        return Ok(serde_json::json!({}));
    }
    let bytes = std::fs::read(path)?;
    let lossy = String::from_utf8_lossy(&bytes);
    // Tolerate a leading UTF-8 BOM (e.g. a settings.json written by Windows
    // PowerShell 5.1's `Set-Content -Encoding UTF8`) — serde_json rejects it.
    let text = crate::core::merge::strip_bom(&lossy);
    if text.trim().is_empty() {
        return Ok(serde_json::json!({}));
    }
    match serde_json::from_str::<serde_json::Value>(text) {
        Ok(v) if v.is_object() => Ok(v),
        _ => Err(MergeError::MalformedConfig {
            path: path.to_path_buf(),
            detail: "existing settings file is not valid JSON; refusing to overwrite it.".into(),
        }),
    }
}
