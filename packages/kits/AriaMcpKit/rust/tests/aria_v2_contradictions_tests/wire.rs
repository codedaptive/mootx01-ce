// codechi:test rit
use aria_mcp::v2::contradictions::{
    V2ContradictionHuntRequest, V2ContradictionProposalRequest, V2ContradictionProposalStatus,
    MAX_CANDIDATES_PER_ANALYSIS,
};
use serving_lib::JsonValue;
use std::collections::BTreeMap;

fn object(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> JsonValue {
    JsonValue::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<BTreeMap<_, _>>(),
    )
}

#[test]
fn proposal_request_is_strict_and_accepts_opaque_non_uuid_candidate_ids() {
    let request = V2ContradictionProposalRequest::decode(&object([
        ("analysis_ref", JsonValue::String("analysis:opaque".to_owned())),
        (
            "candidate_ids",
            JsonValue::Array(vec![JsonValue::String("candidate:opaque".to_owned())]),
        ),
    ]))
    .unwrap();
    assert_eq!(request.candidate_ids, ["candidate:opaque"]);

    let duplicate = V2ContradictionProposalRequest::decode(&object([
        ("analysis_ref", JsonValue::String("analysis".to_owned())),
        (
            "candidate_ids",
            JsonValue::Array(vec![
                JsonValue::String("same".to_owned()),
                JsonValue::String("same".to_owned()),
            ]),
        ),
    ]))
    .unwrap_err();
    // A repeat is refused at the array, after every entry is read.
    assert_eq!(duplicate.path, "$.candidate_ids");
    assert_eq!(duplicate.message, "candidate_ids must be unique.");

    let unknown = V2ContradictionProposalRequest::decode(&object([
        ("analysis_ref", JsonValue::String("analysis".to_owned())),
        ("candidate_ids", JsonValue::Array(vec![JsonValue::String("one".to_owned())])),
        ("tunnel_id", JsonValue::String("must-not-be-accepted".to_owned())),
    ]))
    .unwrap_err();
    assert_eq!(unknown.path, "$.tunnel_id");
}

#[test]
fn hunt_request_has_a_bounded_optional_limit() {
    let request = V2ContradictionHuntRequest::decode(&object([(
        "limit", JsonValue::Integer(7),
    )])).unwrap();
    assert_eq!(request.limit, Some(7));
    assert_eq!(request.estate_id, None);

    let rejected = V2ContradictionHuntRequest::decode(&object([(
        "limit", JsonValue::Integer(MAX_CANDIDATES_PER_ANALYSIS as i64 + 1),
    )])).unwrap_err();
    assert_eq!(rejected.path, "$.limit");
}

#[test]
fn proposal_status_serialization_keeps_created_existing_and_settled_distinct() {
    assert_eq!(
        serde_json::to_value(V2ContradictionProposalStatus::Created {
            tunnel_id: "tunnel-1".to_owned(),
            lifecycle: "proposed".to_owned(),
        })
        .unwrap(),
        serde_json::json!({
            "status": "created",
            "tunnel_id": "tunnel-1",
            "lifecycle": "proposed",
        })
    );
    assert_eq!(
        serde_json::to_value(V2ContradictionProposalStatus::Settled).unwrap(),
        serde_json::json!({ "status": "settled" })
    );
}
