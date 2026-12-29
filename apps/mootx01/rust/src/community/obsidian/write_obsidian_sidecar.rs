//! `write_obsidian_sidecar`: writes one Obsidian sidecar in place.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Writes pretty-printed JSON to `<path>.tmp`, then renames it over `path`, so
/// a reader sees the old file or the new one. When that fails, writes `path`
/// directly and removes the temp file, as Swift's `atomicWrite` falls back.
/// Best effort: a write that fails both ways is dropped. Unlike
/// `write_json_atomically`, it keeps Swift's fixed temp name and the direct
/// fallback.
pub fn write_obsidian_sidecar<T: Serialize>(path: &Path, value: &T) {
    let Ok(bytes) = serde_json::to_vec_pretty(value) else { return };
    let mut temp = OsString::from(path.as_os_str());
    temp.push(".tmp");
    let temp = PathBuf::from(temp);
    if fs::write(&temp, &bytes).and_then(|()| fs::rename(&temp, path)).is_err() && fs::write(path, &bytes).is_ok() {
        let _ = fs::remove_file(&temp);
    }
}
