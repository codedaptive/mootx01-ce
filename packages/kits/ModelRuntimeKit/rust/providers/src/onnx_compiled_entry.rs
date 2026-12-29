use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit};
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::Path;

#[cfg(target_os = "macos")]
pub fn onnx_compiled_entry(unit: ModelComputeUnit, cache: Result<Option<&Path>, OnnxRuntimeError>, model: &Path)
    -> ModelCompiledEntry {
    match (unit, cache) {
        (ModelComputeUnit::Cpu, _) => ModelCompiledEntry::None,
        (_, Err(_)) => ModelCompiledEntry::Unreadable,
        (_, Ok(None)) => ModelCompiledEntry::Missing,
        (_, Ok(Some(cache))) => crate::coreml_entry(cache, model),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn onnx_compiled_entry(_unit: ModelComputeUnit, _cache: Result<Option<&Path>, OnnxRuntimeError>, _model: &Path)
    -> ModelCompiledEntry {
    ModelCompiledEntry::None
}
