use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::RuntimeFailure;

pub(super) fn map_error(error:RuntimeFailure)->FactExtractionError {
    match error {
        RuntimeFailure::RequestLimitExceeded=>FactExtractionError::NeedsSubdivision("native request exceeded the model context or output budget".into()),
        RuntimeFailure::MalformedOutput=>FactExtractionError::MalformedResponse("native worker returned malformed output".into()),
        RuntimeFailure::DeadlineExceeded=>FactExtractionError::TimedOut("runtime deadline exceeded".into()),
        RuntimeFailure::Cancelled=>FactExtractionError::InferenceFailed("runtime request cancelled".into()),
        RuntimeFailure::ResourceDenied=>FactExtractionError::Unavailable("runtime capacity denied".into()),
        RuntimeFailure::ReservedMarker=>FactExtractionError::InvalidRequest("source or label text holds a reserved prompt marker".into()),
        // Every other reason (a backend not here yet, a package or asset refused at
        // load) keeps the work queued. Named by its wire name, as Swift's mapError.
        other=>FactExtractionError::Unavailable(format!("model runtime: {}",model_runtime_kit::protocol::runtime_failure_name(&other))),
    }
}
