use std::path::{Path, PathBuf};

use model_runtime_kit::{ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::{rung_error_to_rung_failure, rung_unit, unit_cache_dir_from_default};
use onnx_runtime_lib::{ComputeUnit, OnnxRuntimeError, RungError};

use crate::lattice_rung_error::LatticeRungError;
use crate::lattice_rung_failure::lattice_rung_failure;

pub(crate) fn open_lattice_rung<S>(
    unit: ModelComputeUnit,
    model: &Path,
    cache_dir: &Result<PathBuf, OnnxRuntimeError>,
    open: impl FnOnce(ComputeUnit, Option<&Path>) -> Result<S, RungError>,
) -> Result<S, RungFailure<LatticeRungError>> {
    let compute = rung_unit(unit);
    let cache_dir = unit_cache_dir_from_default(unit, cache_dir).map_err(|error| {
        lattice_rung_failure(rung_error_to_rung_failure(unit, RungError::Providers(error), None, model))
    })?;
    open(compute, cache_dir).map_err(|error| lattice_rung_failure(rung_error_to_rung_failure(unit, error, cache_dir, model)))
}

#[cfg(test)]
#[path = "open_lattice_rung_tests.rs"]
mod tests;
