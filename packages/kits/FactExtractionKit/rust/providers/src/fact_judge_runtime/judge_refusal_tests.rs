// codechi:test rit
use super::*;

#[test]
fn judge_refusal_maps_unavailable_to_resource_denied_and_invalid_or_inference_to_none() {
    let rows = [
        ("unavailable", FactExtractionError::Unavailable("cross-encoder judge: refused".into()), Some(RuntimeFailure::ResourceDenied)),
        ("invalid", FactExtractionError::InvalidRequest("cross-encoder judge: bad".into()), None),
        ("inference", FactExtractionError::InferenceFailed("tensor".into()), None),
    ];
    for (name, error, expected) in rows {
        assert_eq!(judge_refusal(&error), expected, "{name}");
    }
}
