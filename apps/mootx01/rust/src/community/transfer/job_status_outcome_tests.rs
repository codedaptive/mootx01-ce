// codechi:test rit
use super::*;
use crate::community::transfer::TransferJobState;
use serde_json::{json, Value};

#[test]
fn status_matches_fixture_and_echoes_job_id() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-running-stable-job").unwrap();
    let result = JobStatusOutcome::Status { job_id: "export-job-001".into(), job_state: TransferJobState::Running { processed: Some(3), total: Some(8) } }.to_json();
    assert_eq!(result["structuredContent"], case["result"]);
}
#[test]
fn not_found_and_failed_are_distinct() {
    assert_eq!(JobStatusOutcome::NotFound.to_json()["structuredContent"], json!({"outcome":"notFound"}));
    assert_eq!(JobStatusOutcome::Failed { reason: "unexpected-failure".into() }.to_json()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
}
