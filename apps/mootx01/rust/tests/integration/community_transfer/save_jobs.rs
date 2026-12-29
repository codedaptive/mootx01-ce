//! `save_jobs`: the sidecar it writes, in Swift's Codable form.
//!
//! Integration group: it writes transfer-jobs.json in a temporary directory
//! and reads the file back.

use mootx01_cli::test_support::community::transfer::save_jobs;
use serde_json::{json, Value};
use std::collections::HashMap;

#[test]
fn writes_swift_compatible_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let job = serde_json::from_value(json!({"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z","sourceURL":"file:///tmp/input.json"})).unwrap();
    save_jobs(dir.path(), &HashMap::from([("job-1".into(), job)]));
    let saved: Value = serde_json::from_slice(&std::fs::read(dir.path().join("transfer-jobs.json")).unwrap()).unwrap();
    assert_eq!(saved, json!({"jobs":{"job-1":{"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z","sourceURL":"file:///tmp/input.json"}}}));
}
