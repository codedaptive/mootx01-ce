use crate::RuntimeFailure;

/// The failure a wire name stands for; none for a name no case has. Swift
/// twin: `runtimeFailure(named:)`.
pub fn runtime_failure_named(name: &str) -> Option<RuntimeFailure> {
    Some(match name {
        "unsupportedPackage" => RuntimeFailure::UnsupportedPackage,
        "assetMismatch" => RuntimeFailure::AssetMismatch,
        "unavailableBackend" => RuntimeFailure::UnavailableBackend,
        "resourceDenied" => RuntimeFailure::ResourceDenied,
        "cancelled" => RuntimeFailure::Cancelled,
        "deadlineExceeded" => RuntimeFailure::DeadlineExceeded,
        "inferenceFailed" => RuntimeFailure::InferenceFailed,
        "requestLimitExceeded" => RuntimeFailure::RequestLimitExceeded,
        "malformedOutput" => RuntimeFailure::MalformedOutput,
        "reservedMarker" => RuntimeFailure::ReservedMarker,
        _ => return None,
    })
}
