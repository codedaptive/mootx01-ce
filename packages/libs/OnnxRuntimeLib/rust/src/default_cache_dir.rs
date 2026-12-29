use std::path::PathBuf;

use crate::checked_cache_dir::checked_cache_dir;
use crate::default_cache_dir_path::default_cache_dir_path;
use crate::OnnxRuntimeError;

pub fn default_cache_dir() -> Result<PathBuf, OnnxRuntimeError> {
    created(default_cache_dir_path(
        cfg!(target_os = "macos"),
        std::env::var_os("HOME").as_deref(),
        &std::env::temp_dir(),
    ))
}

fn created(path: PathBuf) -> Result<PathBuf, OnnxRuntimeError> {
    checked_cache_dir(&path)?;
    std::fs::create_dir_all(&path)
        .map_err(|e| OnnxRuntimeError::CacheDirNotCreated { path: path.clone(), message: e.to_string() })?;
    Ok(path)
}

#[cfg(test)]
#[path = "default_cache_dir_tests.rs"]
mod tests;
