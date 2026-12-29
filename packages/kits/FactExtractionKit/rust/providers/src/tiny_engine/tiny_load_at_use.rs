use model_runtime_kit::compile_ahead::{self, host_error_for_captured, CompileAheadQueue, ModelUnitCompile};
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{runtime_failure_for_walk, ModelComputeUnit, ModelHostError, RuntimeFailure, WalkFailure};

use super::tiny_load_error::tiny_load_error;
use crate::extractor_model::EXTRACTOR_MODEL;

pub(crate) fn tiny_load_at_use<T>(
    queue: Option<&CompileAheadQueue>,
    rule: EngineRefusalRule,
    load: impl FnOnce() -> Result<T, WalkFailure<RuntimeFailure>>,
    compile: impl Fn(&str, ModelComputeUnit) -> Vec<ModelUnitCompile> + Send + Sync + 'static,
) -> Result<T, ModelHostError> {
    let Some(queue) = queue else { return load().map_err(|lost| tiny_load_error(lost, rule)) };
    let (loaded, captured) = compile_ahead::load_at_use(EXTRACTOR_MODEL, queue, load, compile);
    loaded.map_err(|lost| host_error_for_captured(EXTRACTOR_MODEL, captured, runtime_failure_for_walk(lost.clone(), |e| e),
        |_| tiny_load_error(lost, rule)))
}

#[cfg(test)]
#[path = "tiny_load_at_use_tests.rs"]
mod tests;
