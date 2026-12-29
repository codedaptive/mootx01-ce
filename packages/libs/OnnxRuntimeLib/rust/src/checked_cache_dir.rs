use std::path::Path;

use crate::OnnxRuntimeError;

pub(crate) fn checked_cache_dir(cache_dir: &Path) -> Result<&str, OnnxRuntimeError> {
    cache_dir.to_str().ok_or_else(|| OnnxRuntimeError::CacheDirNotUtf8(cache_dir.to_path_buf()))
}

#[cfg(test)]
#[path = "checked_cache_dir_tests.rs"]
mod tests;
