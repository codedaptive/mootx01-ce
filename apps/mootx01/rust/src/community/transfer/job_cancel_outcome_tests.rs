// codechi:test rit
use super::*;
use crate::community::transfer::CancellationStage;
use serde_json::{json, Value};

#[test]
fn cancelled_matches_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-cancel-before-commit").unwrap();
    assert_eq!(JobCancelOutcome::Cancelled { stage: CancellationStage::BeforeCommit }.to_json()["structuredContent"], case["result"]);
}
#[test]
fn remaining_outcomes_are_distinct() {
    assert_eq!(JobCancelOutcome::NotFound.to_json()["structuredContent"], json!({"outcome":"notFound"}));
    assert_eq!(JobCancelOutcome::AlreadyComplete.to_json()["structuredContent"], json!({"outcome":"alreadyComplete"}));
    assert_eq!(JobCancelOutcome::Failed { reason: "unexpected-failure".into() }.to_json()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
}
