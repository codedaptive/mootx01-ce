// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn submitted_matches_fixture_and_sorted_envelope() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-import-submitted").unwrap();
    let result = TransferExecutionOutcome::Submitted { job_id: "import-job-001".into() }.to_json();
    assert_eq!(result["structuredContent"], case["result"]);
    assert_eq!(result["content"], json!([{"type":"text","text":"{\"jobID\":\"import-job-001\",\"outcome\":\"submitted\"}"}]));
}
#[test]
fn denied_and_failed_retain_reason() {
    assert_eq!(TransferExecutionOutcome::Denied { reason: "plan-stale".into() }.to_json()["structuredContent"], json!({"outcome":"denied","reason":"plan-stale"}));
    assert_eq!(TransferExecutionOutcome::Failed { reason: "unexpected-failure".into() }.to_json()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
}
