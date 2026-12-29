use std::path::Path;

use model_runtime_kit::{ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::{rung_error_to_rung_failure, rung_unit};
use onnx_runtime_lib::RungError;

use crate::onnx_session_maker::OnnxSessionMaker;

pub(super) fn rung_failure_of(maker: &OnnxSessionMaker, unit: ModelComputeUnit, error: RungError, graph: &Path)
    -> RungFailure<String> {
    match (maker.rung_cache_dir(rung_unit(unit)), error) {
        (Ok(cache_dir), error) => rung_error_to_rung_failure(unit, error, cache_dir, graph),
        (Err(cause), RungError::Providers(_)) => rung_error_to_rung_failure(unit, RungError::Providers(cause), None, graph),
        (Err(_), error) => rung_error_to_rung_failure(unit, error, None, graph),
    }
}

#[cfg(test)]
#[path = "rung_failure_of_tests.rs"]
mod tests;
