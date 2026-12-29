//! Reads a TOML config, refusing JSON content; shared by the TOML merges and removal.

use std::path::Path;

use super::merge_error::MergeError;
use super::strip_bom::strip_bom;

pub(super) fn read_toml_text(path: &Path) -> Result<String, MergeError> {
    if !path.exists() {
        return Ok(String::new());
    }
    let bytes = std::fs::read(path)?;
    let text = strip_bom(&String::from_utf8_lossy(&bytes)).to_owned();
    // A config.toml whose content is a JSON object is the fingerprint of a
    // prior broken install (JSON written into the TOML file). Refuse and tell
    // the user how to recover rather than compounding the corruption.
    let trimmed = text.trim();
    if trimmed.starts_with('{')
        && serde_json::from_str::<serde_json::Value>(trimmed).is_ok()
    {
        return Err(MergeError::MalformedConfig {
            path: path.to_path_buf(),
            detail: "file contains JSON, not TOML (likely a prior broken install). \
                     Restore from the .bak- backup beside it or remove it, then re-run."
                .into(),
        });
    }
    Ok(text)
}
