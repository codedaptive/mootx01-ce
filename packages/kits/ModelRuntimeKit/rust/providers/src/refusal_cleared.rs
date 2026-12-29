use crate::refusal_clear_ending::refusal_clear_ending;
use model_runtime_kit::RungFailure;
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::Path;

pub(crate) fn refusal_cleared(failure: RungFailure<String>, cache_dir: Option<&Path>, graph: &Path,
    clear: impl Fn(&Path, &Path) -> Result<usize, OnnxRuntimeError>) -> RungFailure<String> {
    match (failure, cache_dir) {
        (RungFailure::Refused(reason), Some(cache_dir)) => {
            RungFailure::Refused(format!("{reason}{}", refusal_clear_ending(&clear(cache_dir, graph))))
        }
        (failure, _) => failure,
    }
}
