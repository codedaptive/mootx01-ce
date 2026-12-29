use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::mootai_child::MootAIFailure;
use model_runtime_kit::protocol::runtime_failure_name;
use model_runtime_kit::RuntimeFailure;

/// A failure of the child as the extractor reports it: the child's error
/// answer by its wire code (`FactExtractionError::from_wire`); a cancellation
/// as `InferenceFailed` naming it (the runtime backend maps that back to
/// `Cancelled`); any other `RuntimeFailure`, and a start refused while the
/// previous child is unreaped, as `Unavailable`, so the work stays queued, as
/// Swift's Tiny client maps them; the child's own failures by their kind.
pub fn into_extraction_error(failure: MootAIFailure) -> FactExtractionError {
    match failure {
        MootAIFailure::Answered { code, message } => FactExtractionError::from_wire(code.as_deref(), message),
        MootAIFailure::Runtime(RuntimeFailure::Cancelled) =>
            FactExtractionError::InferenceFailed("mootai request cancelled".into()),
        MootAIFailure::Runtime(failure) =>
            FactExtractionError::Unavailable(format!("mootai: {}", runtime_failure_name(&failure))),
        failure @ MootAIFailure::PreviousChildNotExited { .. } => FactExtractionError::Unavailable(failure.to_string()),
        MootAIFailure::Unavailable(message) => FactExtractionError::Unavailable(message),
        MootAIFailure::InferenceFailed(message) => FactExtractionError::InferenceFailed(message),
        MootAIFailure::MalformedResponse(message) => FactExtractionError::MalformedResponse(message),
        MootAIFailure::TimedOut(message) => FactExtractionError::TimedOut(message),
    }
}
