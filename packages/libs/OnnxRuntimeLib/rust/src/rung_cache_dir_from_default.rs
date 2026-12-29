use std::path::{Path, PathBuf};

use crate::rung_cache_dir::rung_cache_dir;
use crate::{ComputeUnit, OnnxRuntimeError};

pub fn rung_cache_dir_from_default(
    unit: ComputeUnit,
    cache: &Result<PathBuf, OnnxRuntimeError>,
) -> Result<Option<&Path>, OnnxRuntimeError> {
    match cache {
        Err(e) if unit != ComputeUnit::Cpu => Err(e.clone()),
        _ => rung_cache_dir(unit, cache.as_ref().ok().map(PathBuf::as_path)).map(|d| d.map(Path::new)),
    }
}

#[cfg(test)]
#[path = "rung_cache_dir_from_default_tests.rs"]
mod tests;
