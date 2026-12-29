// codechi:test rit
use super::*;
use serde_json::{json, Value};

fn fixture(id: &str) -> Value {
    let data: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/lan.json"))).unwrap();
    data["cases"].as_array().unwrap().iter().find(|case| case["id"] == id).unwrap()["result"].clone()
}

#[test]
fn updated_json() {
    let result = LanEligibilityOutcome::Updated { eligible_count: 2, ineligible_count: 8 }.to_json();
    assert_eq!(result, json!({"outcome":"updated", "eligibleCount":2, "ineligibleCount":8}));
    assert_eq!(result, fixture("lan-eligibility-refresh-confirmed"));
}

#[test]
fn refused_json() {
    let result = LanEligibilityOutcome::Refused { reason: "lan-policy-forbidden".into() }.to_json();
    assert_eq!(result, json!({"outcome":"refused", "reason":"lan-policy-forbidden"}));
    assert_eq!(result, fixture("lan-eligibility-refresh-refused"));
}

#[test]
fn failed_json() {
    assert_eq!(LanEligibilityOutcome::Failed { reason: "unexpected-failure".into() }.to_json(), json!({"outcome":"failed", "reason":"unexpected-failure"}));
}
