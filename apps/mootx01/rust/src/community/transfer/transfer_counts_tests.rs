// codechi:test rit
use super::*;
use serde_json::Value;

#[test]
fn counts_match_completed_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let result = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-exact-retry-same-completion").unwrap();
    assert_eq!(TransferCounts { transferred: 8, skipped: 0, conflicted: 0, excluded: 2, failed: 0 }.to_json(), result["result"]["jobState"]["counts"]);
}
