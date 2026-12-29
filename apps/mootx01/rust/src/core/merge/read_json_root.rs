//! Reads a JSON config's root object, shared by the JSON merge and removal.

use std::path::Path;

use super::merge_error::MergeError;
use super::strip_bom::strip_bom;

pub(super) fn read_json_root(path: &Path) -> Result<serde_json::Value, MergeError> {
    if !path.exists() {
        return Ok(serde_json::json!({}));
    }
    let bytes = std::fs::read(path)?;
    let lossy = String::from_utf8_lossy(&bytes);
    let text = strip_bom(&lossy);
    if text.trim().is_empty() {
        return Ok(serde_json::json!({}));
    }
    match serde_json::from_str::<serde_json::Value>(text) {
        Ok(v) if v.is_object() => Ok(v),
        _ => Err(MergeError::MalformedConfig {
            path: path.to_path_buf(),
            detail: "existing file is not valid JSON; refusing to overwrite it. \
                     Inspect or remove the file, then re-run."
                .into(),
        }),
    }
}
