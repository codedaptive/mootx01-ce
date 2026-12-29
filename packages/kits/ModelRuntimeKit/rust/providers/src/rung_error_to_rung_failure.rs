use crate::rung_refusal_cleared::rung_refusal_cleared;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::RungError;
use std::path::Path;

pub fn rung_error_to_rung_failure(unit: ModelComputeUnit, error: RungError, cache_dir: Option<&Path>, graph: &Path)
    -> RungFailure<String> {
    rung_refusal_cleared(unit, error, cfg!(target_os = "macos"), cache_dir, graph, onnx_runtime_lib::remove_cached_graph)
}
