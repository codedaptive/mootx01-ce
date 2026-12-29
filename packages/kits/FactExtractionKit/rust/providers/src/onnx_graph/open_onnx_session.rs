use super::onnx_element_type;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::{rung_error_to_rung_failure, rung_unit};
use onnx_runtime_lib::{open_rung_session, OnnxRuntimeError, RungError};
use ort::session::Session;
use ort::tensor::TensorElementType;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) type OnnxSignature<'a> = [(&'a str, Option<TensorElementType>)];

pub(crate) fn open_onnx_session<E>(
    unit: ModelComputeUnit,
    model: &Path,
    cache_dir: Result<Option<&Path>, OnnxRuntimeError>,
    vitisai_options: &BTreeMap<String, String>,
    error: impl Fn(String) -> E,
    check: impl FnOnce(&Session, &OnnxSignature<'_>, &OnnxSignature<'_>) -> Result<(), E>,
) -> Result<Session, RungFailure<E>> {
    let cache_dir = cache_dir
        .map_err(|e| with_error(rung_error_to_rung_failure(unit, RungError::Providers(e), None, model), &error))?;
    let session = open_rung_session(rung_unit(unit), model, cache_dir, vitisai_options, Ok)
        .map(|opened| opened.session)
        .map_err(|e| with_error(rung_error_to_rung_failure(unit, e, cache_dir, model), &error))?;
    let inputs: Vec<_> = session.inputs.iter().map(|i| (i.name.as_str(), onnx_element_type(&i.input_type))).collect();
    let outputs: Vec<_> = session.outputs.iter().map(|o| (o.name.as_str(), onnx_element_type(&o.output_type))).collect();
    check(&session, &inputs, &outputs).map_err(RungFailure::Failed)?;
    Ok(session)
}

fn with_error<E>(failure: RungFailure<String>, error: impl Fn(String) -> E) -> RungFailure<E> {
    match failure {
        RungFailure::Absent(reason) => RungFailure::Absent(error(reason)),
        RungFailure::Refused(reason) => RungFailure::Refused(error(reason)),
        RungFailure::Failed(reason) => RungFailure::Failed(error(reason)),
        RungFailure::Asset(reason) => RungFailure::Asset(error(reason)),
    }
}

#[cfg(test)]
#[path = "open_onnx_session_tests.rs"]
mod tests;
