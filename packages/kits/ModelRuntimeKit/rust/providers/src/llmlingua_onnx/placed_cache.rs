use crate::unit_cache_dir_from_default;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{OnnxRuntimeError, RungError};
use std::path::{Path, PathBuf};

pub(crate) fn placed_cache(unit: ModelComputeUnit, default: &Result<PathBuf, OnnxRuntimeError>)
    -> Result<Option<&Path>, RungFailure<String>> {
    unit_cache_dir_from_default(unit, default)
        .map_err(|e| crate::rung_failure_on::rung_failure_on(unit, RungError::Providers(e), cfg!(target_os = "macos")))
}
