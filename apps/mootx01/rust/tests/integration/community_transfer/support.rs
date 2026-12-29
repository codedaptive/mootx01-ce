//! The interrupted-job tests' setup: an export job record, a sidecar holding
//! it as running with progress, and the fixture's interrupted status result.

use std::fs;

use mootx01_cli::test_support::community::{root, transfer::Scratch};
use serde_json::{json, Value};

/// An export job record without `stateKind`, its destination `s`'s target.
pub fn base_job(s: &Scratch) -> Value {
    json!({
        "kind": "export",
        "planToken": "00000000-0000-4000-8000-000000000001:0123456789abcdef",
        "created": "2026-01-01T00:00:00Z",
        "destURL": format!("file://{}", s.target.path().display()),
        "destFileName": "community-export.json",
        "scopeToken": "eligible-all"
    })
}

/// Writes `s`'s sidecar with `export-job-001` running at 3 of 8.
pub fn write_running_job(s: &Scratch) {
    let mut job = base_job(s);
    job["stateKind"] = json!("running");
    job["processed"] = json!(3);
    job["total"] = json!(8);
    fs::write(s.layout.path().join("transfer-jobs.json"), json!({"jobs": {"export-job-001": job}}).to_string()).unwrap();
}

/// The `result` of fixture case `transfer-interrupted-waiting-stable-job`.
pub fn interrupted_fixture() -> Value {
    let document: Value = serde_json::from_slice(&fs::read(root().join("fixtures/transfer.json")).unwrap()).unwrap();
    document["cases"].as_array().unwrap().iter()
        .find(|case| case["id"] == "transfer-interrupted-waiting-stable-job")
        .unwrap()["result"].clone()
}
