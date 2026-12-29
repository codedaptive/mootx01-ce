// codechi:test zit
use super::*;
use crate::{FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionResponse, FactTemplatePayload};

#[test]
fn the_floor_is_exactly_a_finite_value_in_the_unit_interval() {
    for good in [0.0, 0.5, 1.0] {
        assert_eq!(validated_confidence_floor(good).unwrap(), good);
    }
    for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(validated_confidence_floor(bad), Err(FactExtractionError::InvalidRequest(_))));
    }
    assert_eq!(DEFAULT_CONFIDENCE_FLOOR, 0.0);
}

#[test]
fn an_untyped_response_keeps_candidates_at_and_above_the_floor() {
    let candidate = |confidence: f64| FactCandidate {
        source_attribution_proof: None, subject: "s".into(), predicate: "p".into(), object: "o".into(),
        evidence_quote: "q".into(), confidence, assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
    };
    let response = FactExtractionResponse {
        source_digest: "d".into(), provider_id: "p".into(), model_id: "m".into(), model_version: "1".into(),
        schema_version: "1".into(), candidates: vec![candidate(0.2), candidate(0.5), candidate(f64::NAN), candidate(0.8)],
    };
    let (kept, rejected) = apply_confidence_floor_to_response(0.5, &response);
    assert_eq!(kept.candidates.iter().map(|c| c.confidence).collect::<Vec<_>>(), [0.5, 0.8]);
    assert_eq!(rejected, ["below_floor", "below_floor"]);
}

#[test]
fn the_payload_carries_both_confidences_under_their_wire_keys() {
    let payload = FactTemplatePayload {
        template: "age".into(), variant: None, parent: "P".into(), fields: Default::default(),
        conversation_date: None, speaker: None, source_row_id: "r#0".into(), library_digest: "d".into(),
        bit: None, confidence: Some(0.5), finder_confidence: Some(0.75),
    };
    let json = serde_json::to_value(&payload).unwrap();
    assert_eq!(json["confidence"], 0.5);
    assert_eq!(json["finder_confidence"], 0.75);
    assert!(json.get("finderConfidence").is_none());
    let unscored = FactTemplatePayload { confidence: None, finder_confidence: None, ..payload };
    let json = serde_json::to_value(&unscored).unwrap();
    assert!(json.get("confidence").is_none() && json.get("finder_confidence").is_none());
}
