// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn selected_matches_fixture_and_envelope() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-export-destination-authorized").unwrap();
    let result = ExportDestinationOutcome::Selected.to_json();
    assert_eq!(result["structuredContent"], case["result"]);
    assert_eq!(result["content"], json!([{"type":"text","text":"{\"outcome\":\"selected\"}"}]));
}
#[test]
fn denied_has_reason() {
    assert_eq!(ExportDestinationOutcome::Denied { reason: "permission-revoked".into() }.to_json()["structuredContent"], json!({"outcome":"denied","reason":"permission-revoked"}));
}
