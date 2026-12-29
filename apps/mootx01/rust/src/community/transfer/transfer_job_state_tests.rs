// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn running_and_waiting_match_status_fixtures() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let running = cases.iter().find(|c| c["id"] == "transfer-running-stable-job").unwrap();
    let waiting = cases.iter().find(|c| c["id"] == "transfer-interrupted-waiting-stable-job").unwrap();
    assert_eq!(TransferJobState::Running { processed: Some(3), total: Some(8) }.to_json(), running["result"]["jobState"]);
    assert_eq!(TransferJobState::Waiting { reason: "job-interrupted".into() }.to_json(), waiting["result"]["jobState"]);
}
#[test]
fn optional_running_and_failed_fields_are_omitted() {
    assert_eq!(TransferJobState::Queued.to_json(), json!({"state":"queued"}));
    assert_eq!(TransferJobState::Running { processed: None, total: None }.to_json(), json!({"state":"running"}));
    assert_eq!(TransferJobState::Failed { reason: "unexpected-failure".into(), partial: None }.to_json(), json!({"state":"failed","reason":"unexpected-failure"}));
}
