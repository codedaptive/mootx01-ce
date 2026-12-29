use model_runtime_kit::ModelComputeUnit;
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

pub fn unit_cache_dir_from_default(unit: ModelComputeUnit, default: &Result<PathBuf, OnnxRuntimeError>)
    -> Result<Option<&Path>, OnnxRuntimeError> {
    onnx_runtime_lib::rung_cache_dir_from_default(crate::rung_unit(unit), default)
}
