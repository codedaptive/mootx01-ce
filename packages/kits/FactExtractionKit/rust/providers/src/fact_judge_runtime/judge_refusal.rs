use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::RuntimeFailure;

pub(crate) fn judge_refusal(error: &FactExtractionError) -> Option<RuntimeFailure> {
    match error {
        FactExtractionError::Unavailable(_) => Some(RuntimeFailure::ResourceDenied),
        _ => None,
    }
}

#[cfg(test)]
#[path = "judge_refusal_tests.rs"]
mod tests;
