// codechi:test zit
use super::super::FactExtractionError;

#[test]
fn fact_extraction_error_reason_returns_the_payload_without_the_kind_prefix() {
    let rows = [
        (
            "Unavailable",
            FactExtractionError::Unavailable("model file missing: /tmp/m.onnx".to_string()),
            "model file missing: /tmp/m.onnx",
        ),
        (
            "InvalidRequest",
            FactExtractionError::InvalidRequest("chunk empty: index 3".to_string()),
            "chunk empty: index 3",
        ),
        (
            "InferenceFailed",
            FactExtractionError::InferenceFailed("session run: shape mismatch".to_string()),
            "session run: shape mismatch",
        ),
        (
            "MalformedResponse",
            FactExtractionError::MalformedResponse("json: expected array".to_string()),
            "json: expected array",
        ),
        (
            "NeedsSubdivision",
            FactExtractionError::NeedsSubdivision("tokens: 9000 over 4096".to_string()),
            "tokens: 9000 over 4096",
        ),
        (
            "TimedOut",
            FactExtractionError::TimedOut("deadline: 30s".to_string()),
            "deadline: 30s",
        ),
    ];
    for (variant, error, expected) in rows {
        assert_eq!(error.reason(), expected, "{variant}: reason is not the payload");
        assert_ne!(error.to_string(), error.reason(), "{variant}: Display lacks the kind prefix");
    }
}
