// codechi:test rit
use super::*;

#[test]
fn a_judge_load_failure_maps_to_its_runtime_failure() {
    let rows = [
        ("refused", WalkFailure::Refused("cpu: memory budget".into()), RuntimeFailure::ResourceDenied),
        ("no rung", WalkFailure::NoRung("no rung for the model".into()), RuntimeFailure::UnavailableBackend),
        ("invalid", WalkFailure::Failed(FactExtractionError::InvalidRequest("cross-encoder judge: bad".into())),
            RuntimeFailure::UnsupportedPackage),
        ("unavailable", WalkFailure::Failed(FactExtractionError::Unavailable("cross-encoder judge: refused".into())),
            RuntimeFailure::UnsupportedPackage),
    ];
    for (name, failure, expected) in rows {
        assert_eq!(judge_load_failure(failure), expected, "{name}");
    }
}
