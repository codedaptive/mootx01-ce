use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::WalkFailure;

pub(crate) fn cross_encoder_walk_failure(failure: WalkFailure<FactExtractionError>) -> FactExtractionError {
    match failure {
        WalkFailure::Failed(error) => error,
        WalkFailure::Refused(reason) | WalkFailure::NoRung(reason) =>
            FactExtractionError::Unavailable(format!("cross-encoder judge: {reason}")),
    }
}

#[cfg(test)]
#[path = "cross_encoder_walk_failure_tests.rs"]
mod tests;
