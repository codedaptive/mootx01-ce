// codechi:test rit
use super::*;
use crate::community::transfer::{TransferFormat, TransferPlan};
use serde_json::{json, Value};

#[test]
fn planned_matches_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-import-plan-no-mutation").unwrap();
    let plan = TransferPlan { format: TransferFormat { name: "MOOT JSON".into(), recognized: true }, candidate_count: 10, conflict_count: 1, invalid_count: 1, policy_exclusion_count: 2, estimated_transfer_count: 6, execution_permitted: true, plan_token: "import-plan-001".into() };
    assert_eq!(TransferPlanOutcome::Planned { plan }.to_json()["structuredContent"], case["result"]);
}
#[test]
fn denied_matches_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-export-plan-destination-exists").unwrap();
    assert_eq!(TransferPlanOutcome::Denied { reason: "destination-exists".into() }.to_json()["structuredContent"], case["result"]);
}
#[test]
fn failed_keeps_reason() {
    assert_eq!(TransferPlanOutcome::Failed { reason: "unexpected-failure".into() }.to_json()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
}
