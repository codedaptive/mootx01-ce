// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn format_matches_import_source_fixture() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Contracts/community-1.1/fixtures/transfer.json"))).unwrap();
    let result = fixture["cases"].as_array().unwrap().iter().find(|c| c["id"] == "transfer-import-source-recognized").unwrap();
    assert_eq!(TransferFormat { name: "MOOT JSON".into(), recognized: true }.to_json(), result["result"]["format"]);
    assert_eq!(TransferFormat { name: "Unknown".into(), recognized: false }.to_json(), json!({"name":"Unknown","recognized":false}));
}
