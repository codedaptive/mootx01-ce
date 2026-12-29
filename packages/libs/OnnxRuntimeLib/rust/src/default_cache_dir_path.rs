use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(crate) fn default_cache_dir_path(is_macos: bool, home: Option<&OsStr>, temp_dir: &Path) -> PathBuf {
    match home {
        Some(home) if is_macos && !home.is_empty() => PathBuf::from(home).join("Library/Caches/mootx01/onnx-coreml"),
        _ => temp_dir.join("mootx01-onnx-coreml"),
    }
}

#[cfg(test)]
#[path = "default_cache_dir_path_tests.rs"]
mod tests;
