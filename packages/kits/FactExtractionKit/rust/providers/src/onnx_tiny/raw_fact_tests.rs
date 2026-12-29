// codechi:test rit
use crate::onnx_tiny::parse_first_json_object::parse_first_json_object;
use crate::onnx_tiny::raw_batch::RawBatch;
use fact_extraction_kit::FactAssertionKind;

#[test]
fn partial_fact_reaches_grounding_with_missing_fields() {
    let batch: RawBatch = parse_first_json_object(r#"{"facts":[{"subject":"Jack"}]}"#).unwrap();
    assert!(batch
        .facts
        .unwrap()
        .remove(0)
        .into_candidate("Jack's birthday is June 20th.")
        .predicate.is_empty());
}

#[test]
fn pure_extraction_output_receives_host_owned_trust_metadata() {
    let batch: RawBatch = parse_first_json_object(
        r#"{"facts":[{"subject":"Jack","predicate":"birthday","object":"June 20th","evidence":"jack's birthday is june 20th."}]}"#,
    )
    .unwrap();
    let candidate = batch
        .facts
        .unwrap()
        .remove(0)
        .into_candidate("Jack's birthday is June 20th.");
    assert_eq!(candidate.confidence, 0.8);
    assert_eq!(candidate.assertion_kind, FactAssertionKind::Asserted);
    assert!(candidate.search_aliases.is_empty());
}
