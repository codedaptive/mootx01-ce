// codechi:test rit
use super::*;
use crate::community::transfer::TransferCounts;
use serde_json::{json, Value};

#[test]
fn stages_match_cancel_fixtures() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let before = cases.iter().find(|c| c["id"] == "transfer-cancel-before-commit").unwrap();
    let during = cases.iter().find(|c| c["id"] == "transfer-cancel-during-commit").unwrap();
    let counts = TransferCounts { transferred: 2, skipped: 0, conflicted: 0, excluded: 0, failed: 0 };
    assert_eq!(CancellationStage::BeforeCommit.to_json(), before["result"]["stage"]);
    assert_eq!(CancellationStage::DuringCommit { counts: counts.clone() }.to_json(), during["result"]["stage"]);
    assert_eq!(CancellationStage::AfterCommit { counts }.to_json(), json!({"stage":"afterCommit","counts":{"transferred":2,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}));
}
