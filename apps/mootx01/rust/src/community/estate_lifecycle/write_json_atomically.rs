//! `write_json_atomically`: writes one community JSON sidecar in place.

use std::fs;
use std::path::Path;

use serde::Serialize;
use uuid::Uuid;

/// Writes through a temp file and a rename, so a reader sees the old file or
/// the new one. Best effort: a failed write is dropped, as Swift's `try?` does.
pub fn write_json_atomically<T: Serialize>(path: &Path, value: &T) {
    let Ok(bytes) = serde_json::to_vec(value) else { return };
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else { return };
    let temp = path.with_file_name(format!(".{file_name}.{}.tmp", Uuid::new_v4()));
    if fs::write(&temp, bytes).is_err() || fs::rename(&temp, path).is_err() {
        let _ = fs::remove_file(&temp);
    }
}
