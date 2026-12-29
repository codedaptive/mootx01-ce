use model_runtime_kit::compile_ahead::{compile_by_model, ModelUnitCompile};
use model_runtime_kit::{ModelComputeUnit, ModelHostError};

use crate::onnx_tiny::OnnxTinyEngine;

pub(crate) fn tiny_compile(load: impl Fn() -> Result<OnnxTinyEngine, ModelHostError> + Send + Sync + 'static)
    -> impl Fn(&str, ModelComputeUnit) -> Vec<ModelUnitCompile> + Send + Sync + 'static {
    move |model, unit| compile_by_model(model, &[unit], |_, _| {}, |_| load().map(drop))
}

#[cfg(test)]
#[path = "tiny_compile_tests.rs"]
mod tests;
