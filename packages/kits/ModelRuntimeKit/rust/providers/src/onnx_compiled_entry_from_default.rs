use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit};
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

pub fn onnx_compiled_entry_from_default(unit: ModelComputeUnit, default: &Result<PathBuf, OnnxRuntimeError>, model: &Path)
    -> ModelCompiledEntry {
    crate::onnx_compiled_entry(unit, crate::unit_cache_dir_from_default(unit, default), model)
}
