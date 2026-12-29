//! Writes a JSON config, shared by the JSON merge and removal.

use std::path::Path;

use super::merge_error::MergeError;

pub(super) fn write_json(path: &Path, root: &serde_json::Value) -> Result<(), MergeError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // serde_json without preserve_order keeps object keys sorted (BTreeMap),
    // matching Swift's .sortedKeys; pretty output is 2-space indented.
    let mut out = serde_json::to_string_pretty(root)?;
    out.push('\n');
    std::fs::write(path, out)?;
    Ok(())
}
