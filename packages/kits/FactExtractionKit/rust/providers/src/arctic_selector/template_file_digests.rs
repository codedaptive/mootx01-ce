//! The SHA-256 of every template file of a directory.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// SHA-256 of every `*.json` file in `directory`, by file name.
pub(crate) fn template_file_digests(directory: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut identities = BTreeMap::new();
    for entry in std::fs::read_dir(directory).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|v| v.to_str()) != Some("json") {
            continue;
        }
        if !path.is_file() {
            return Err("template entry is not a file".into());
        }
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("invalid template filename")?
            .to_owned();
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        identities.insert(name, format!("{:x}", Sha256::digest(bytes)));
    }
    Ok(identities)
}
