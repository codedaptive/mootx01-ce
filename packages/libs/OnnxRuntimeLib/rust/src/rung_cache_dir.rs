use std::path::Path;

use crate::checked_cache_dir::checked_cache_dir;
use crate::{ComputeUnit, OnnxRuntimeError};

pub(crate) fn rung_cache_dir(unit: ComputeUnit, cache_dir: Option<&Path>) -> Result<Option<&str>, OnnxRuntimeError> {
    match (unit, cache_dir) {
        (ComputeUnit::Cpu, _) | (_, None) => Ok(None),
        (_, Some(dir)) => checked_cache_dir(dir).map(Some),
    }
}

#[cfg(test)]
#[path = "rung_cache_dir_tests.rs"]
mod tests;
