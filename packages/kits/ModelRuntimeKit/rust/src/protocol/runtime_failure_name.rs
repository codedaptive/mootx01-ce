use crate::RuntimeFailure;

/// The wire name of `failure`: the Swift case name. A match, so a new case
/// cannot compile without one. Swift twin: `runtimeFailureName`.
pub fn runtime_failure_name(failure: &RuntimeFailure) -> &'static str {
    match failure {
        RuntimeFailure::UnsupportedPackage => "unsupportedPackage",
        RuntimeFailure::AssetMismatch => "assetMismatch",
        RuntimeFailure::UnavailableBackend => "unavailableBackend",
        RuntimeFailure::ResourceDenied => "resourceDenied",
        RuntimeFailure::Cancelled => "cancelled",
        RuntimeFailure::DeadlineExceeded => "deadlineExceeded",
        RuntimeFailure::InferenceFailed => "inferenceFailed",
        RuntimeFailure::RequestLimitExceeded => "requestLimitExceeded",
        RuntimeFailure::MalformedOutput => "malformedOutput",
        RuntimeFailure::ReservedMarker => "reservedMarker",
    }
}
