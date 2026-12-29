use super::{check_onnx_signature, onnx_ladder_session, ARCTIC_INPUTS};
use model_runtime_kit::{runtime_failure_for_walk, ModelComputeUnit, RuntimeFailure};
use ort::session::Session;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn arctic_onnx_session(
    directory: &Path,
    model: &str,
    preferred: ModelComputeUnit,
    output: &str,
    width: Option<usize>,
) -> Result<Session, RuntimeFailure> {
    onnx_runtime_lib::initialize(None).map_err(|_| RuntimeFailure::UnavailableBackend)?;
    onnx_ladder_session(model, preferred, &directory.join("model.onnx"), |_| Ok(BTreeMap::new()),
        |_| RuntimeFailure::AssetMismatch,
        |session, inputs, outputs| {
            if check_onnx_signature(inputs, outputs, &ARCTIC_INPUTS, output)
                && width.is_none_or(|width| shaped(session, output, width))
            {
                Ok(())
            } else {
                Err(RuntimeFailure::AssetMismatch)
            }
        })
        .map_err(|failure| runtime_failure_for_walk(failure, |error| error))
}

fn shaped(session: &Session, output: &str, width: usize) -> bool {
    i64::try_from(width).is_ok_and(|width| {
        session.outputs.iter().any(|candidate| {
            candidate.name == output && candidate.output_type.tensor_shape().is_some_and(|shape| **shape == [1, width])
        })
    })
}
