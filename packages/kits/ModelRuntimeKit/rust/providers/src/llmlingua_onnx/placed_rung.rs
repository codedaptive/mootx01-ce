use crate::engine_rung_is_coreml::engine_rung_is_coreml;
use crate::refusal_cleared::refusal_cleared;
use crate::rung_refusal_cleared::rung_refusal_cleared;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{OnnxRuntimeError, RungError};
use std::path::Path;

pub(crate) fn placed_rung<S>(
    unit: ModelComputeUnit,
    on_macos: bool,
    cache: Option<&Path>,
    graph: &Path,
    open: impl FnOnce(Option<&Path>) -> Result<S, RungError>,
    engine_check: impl FnOnce(&Path) -> Option<String>,
    clear: impl Fn(&Path, &Path) -> Result<usize, OnnxRuntimeError>,
) -> Result<S, RungFailure<String>> {
    let session = open(cache).map_err(|error| rung_refusal_cleared(unit, error, on_macos, cache, graph, &clear))?;
    let Some(c) = cache.filter(|_| engine_rung_is_coreml(unit, on_macos)) else { return Ok(session) };
    match engine_check(c) {
        Some(evidence) => {
            drop(session);
            Err(refusal_cleared(RungFailure::Refused(evidence), Some(c), graph, &clear))
        }
        None => Ok(session),
    }
}
