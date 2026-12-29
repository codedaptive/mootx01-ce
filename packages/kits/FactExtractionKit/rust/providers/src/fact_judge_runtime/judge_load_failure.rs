use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{runtime_failure_for_walk, RuntimeFailure, WalkFailure};

pub(crate) fn judge_load_failure(failure: WalkFailure<FactExtractionError>) -> RuntimeFailure {
    runtime_failure_for_walk(failure, |_| RuntimeFailure::UnsupportedPackage)
}

#[cfg(test)]
#[path = "judge_load_failure_tests.rs"]
mod tests;
