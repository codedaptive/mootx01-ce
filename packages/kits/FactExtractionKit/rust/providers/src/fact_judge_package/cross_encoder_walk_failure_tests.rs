// codechi:test rit
use super::*;

#[test]
fn cross_encoder_walk_failure_maps_each_walk_failure_to_the_judges_error() {
    let rows = [
        ("refused", WalkFailure::Refused("the Neural Engine refused it".to_string()),
            FactExtractionError::Unavailable("cross-encoder judge: the Neural Engine refused it".to_string())),
        ("no rung", WalkFailure::NoRung("neural-engine: no neural-engine provider in this library; gpu: no gpu provider in this library; cpu: no cpu provider in this library".to_string()),
            FactExtractionError::Unavailable("cross-encoder judge: neural-engine: no neural-engine provider in this library; gpu: no gpu provider in this library; cpu: no cpu provider in this library".to_string())),
        ("failed", WalkFailure::Failed(FactExtractionError::InvalidRequest("cross-encoder judge: cpu failed".to_string())),
            FactExtractionError::InvalidRequest("cross-encoder judge: cpu failed".to_string())),
    ];
    for (case, failure, expected) in rows {
        assert_eq!(cross_encoder_walk_failure(failure), expected, "{case}");
    }
}
