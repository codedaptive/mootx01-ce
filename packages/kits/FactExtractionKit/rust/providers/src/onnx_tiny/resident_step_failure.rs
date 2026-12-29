use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{LoraRefusal, RuntimeFailure};
use std::error::Error;

pub(super) fn resident_step_failure(error: Box<dyn Error + Send + Sync>) -> FactExtractionError {
    if matches!(error.downcast_ref::<RuntimeFailure>(), Some(RuntimeFailure::DeadlineExceeded)) {
        return FactExtractionError::TimedOut("shaped generation deadline elapsed".into());
    }
    if error.is::<LoraRefusal>() {
        return FactExtractionError::Unavailable(error.to_string());
    }
    FactExtractionError::InferenceFailed(error.to_string())
}

#[cfg(test)]
#[path = "resident_step_failure_tests.rs"]
mod tests;
