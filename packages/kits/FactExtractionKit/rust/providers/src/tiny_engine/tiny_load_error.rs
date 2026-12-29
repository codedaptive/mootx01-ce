use crate::extractor_model::EXTRACTOR_MODEL;
use model_runtime_kit::mootai_wire::LOAD_STOPPED_BY_REFUSAL_RULE;
use model_runtime_kit::process_policy::EngineRefusalRule;
use model_runtime_kit::{host_error_for_walk, ModelHostError, RuntimeFailure, WalkFailure};

pub(crate) fn tiny_load_error(failure: WalkFailure<RuntimeFailure>, rule: EngineRefusalRule) -> ModelHostError {
    host_error_for_walk(failure, |reason| match rule {
        EngineRefusalRule::Wait => ModelHostError::EngineRefused {
            model: EXTRACTOR_MODEL.into(),
            reason: LOAD_STOPPED_BY_REFUSAL_RULE.into(),
        },
        EngineRefusalRule::FallBack => ModelHostError::Failed(reason),
    })
}

#[cfg(test)]
#[path = "tiny_load_error_tests.rs"]
mod tests;
