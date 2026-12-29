// codechi:test rit
use super::*;
use FactExtractionError::{InferenceFailed, InvalidRequest, MalformedResponse, NeedsSubdivision, TimedOut, Unavailable};

#[test]
fn selector_failure_reports_each_runtime_failure_by_kind() {
    let rows = [
        (RuntimeFailure::RequestLimitExceeded, NeedsSubdivision("arctic selector: requestLimitExceeded".into())),
        (RuntimeFailure::ResourceDenied, Unavailable("arctic selector: resourceDenied".into())),
        (RuntimeFailure::UnavailableBackend, Unavailable("arctic selector: unavailableBackend".into())),
        (RuntimeFailure::UnsupportedPackage, Unavailable("arctic selector: unsupportedPackage".into())),
        (RuntimeFailure::AssetMismatch, Unavailable("arctic selector: assetMismatch".into())),
        (RuntimeFailure::DeadlineExceeded, TimedOut("arctic selector: deadlineExceeded".into())),
        (RuntimeFailure::MalformedOutput, MalformedResponse("arctic selector: malformedOutput".into())),
        (RuntimeFailure::ReservedMarker, InvalidRequest("arctic selector: reservedMarker".into())),
        (RuntimeFailure::Cancelled, InferenceFailed("arctic selector: cancelled".into())),
        (RuntimeFailure::InferenceFailed, InferenceFailed("arctic selector: inferenceFailed".into())),
    ];
    for (failure, expected) in rows {
        let case = format!("{failure:?}");
        assert_eq!(selector_failure(failure), expected, "{case}");
    }
}
