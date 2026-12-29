//! `write_settings`: write the settings object back, pretty-printed, creating parents.

use std::path::Path;

use crate::core::merge::MergeError;

pub(super) fn write_settings(path: &Path, root: &serde_json::Value) -> Result<(), MergeError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut out = serde_json::to_string_pretty(root)?;
    out.push('\n');
    std::fs::write(path, out)?;
    Ok(())
}
