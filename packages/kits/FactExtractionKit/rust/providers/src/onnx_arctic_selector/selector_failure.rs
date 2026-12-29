use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::RuntimeFailure;

pub(crate) fn selector_failure(failure: RuntimeFailure) -> FactExtractionError {
    let text = format!("arctic selector: {failure}");
    match failure {
        RuntimeFailure::RequestLimitExceeded => FactExtractionError::NeedsSubdivision(text),
        RuntimeFailure::ResourceDenied
        | RuntimeFailure::UnavailableBackend
        | RuntimeFailure::UnsupportedPackage
        | RuntimeFailure::AssetMismatch => FactExtractionError::Unavailable(text),
        RuntimeFailure::DeadlineExceeded => FactExtractionError::TimedOut(text),
        RuntimeFailure::MalformedOutput => FactExtractionError::MalformedResponse(text),
        RuntimeFailure::ReservedMarker => FactExtractionError::InvalidRequest(text),
        RuntimeFailure::Cancelled | RuntimeFailure::InferenceFailed => FactExtractionError::InferenceFailed(text),
    }
}

#[cfg(test)]
#[path = "selector_failure_tests.rs"]
mod tests;
