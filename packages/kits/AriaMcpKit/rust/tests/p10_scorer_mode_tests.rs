// codechi:test rit
use aria_mcp::v2::data_mobility::{V2FdcReclassifyMode, V2ReclassifyFdcRequest};
use serving_lib::JsonValue;
use std::collections::BTreeMap;

fn object(entries: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect::<BTreeMap<_, _>>())
}

#[test]
fn scorer_is_review_only_until_exact_selection_is_named() {
    let review = V2ReclassifyFdcRequest::decode(&object(vec![
        ("mode", JsonValue::String("scorer".into()))])).unwrap();
    assert_eq!(review.mode, V2FdcReclassifyMode::Scorer);
    assert!(!review.apply);
    assert!(review.selections.is_empty());
    assert!(V2ReclassifyFdcRequest::decode(&object(vec![
        ("mode", JsonValue::String("scorer".into())),
        ("apply", JsonValue::Bool(true))])).is_err());
    let selection = object(vec![
        ("source_id", JsonValue::String("source-1".into())),
        ("result_id", JsonValue::String("result-1".into())),
        ("source_revision_digest", JsonValue::String("a".repeat(64))),
    ]);
    let apply = V2ReclassifyFdcRequest::decode(&object(vec![
        ("mode", JsonValue::String("scorer".into())),
        ("apply", JsonValue::Bool(true)),
        ("selections", JsonValue::Array(vec![selection]))])).unwrap();
    assert!(apply.apply);
    assert_eq!(apply.selections.len(), 1);
}
