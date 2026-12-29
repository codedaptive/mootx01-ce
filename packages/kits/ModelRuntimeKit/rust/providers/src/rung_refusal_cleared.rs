use crate::refusal_cleared::refusal_cleared;
use crate::rung_failure_on::rung_failure_on;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{OnnxRuntimeError, RungError};
use std::path::Path;

pub(crate) fn rung_refusal_cleared(unit: ModelComputeUnit, error: RungError, on_macos: bool, cache_dir: Option<&Path>,
    graph: &Path, clear: impl Fn(&Path, &Path) -> Result<usize, OnnxRuntimeError>) -> RungFailure<String> {
    refusal_cleared(rung_failure_on(unit, error, on_macos), cache_dir, graph, clear)
}
