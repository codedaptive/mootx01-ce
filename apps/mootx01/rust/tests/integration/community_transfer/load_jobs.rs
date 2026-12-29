//! `load_jobs`: a missing, undecodable and Swift-written job sidecar,
//! and a running record restored as waiting.
//!
//! Integration group: it writes transfer-jobs.json in a temporary directory
//! and loads it from there.

use mootx01_cli::test_support::community::transfer::load_jobs;
use std::fs;

#[test]
fn missing_or_undecodable_sidecar_loads_empty() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load_jobs(dir.path()).is_empty());
    fs::write(dir.path().join("transfer-jobs.json"), b"{not json").unwrap();
    assert!(load_jobs(dir.path()).is_empty());
}
#[test]
fn swift_sidecar_loads_job() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("transfer-jobs.json"), br#"{"jobs":{"job-1":{"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z"}}}"#).unwrap();
    let jobs = load_jobs(dir.path());
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs["job-1"].job_state().to_json(), serde_json::json!({"state":"queued"}));
}
#[test]
fn running_job_loads_as_interrupted_waiting_without_progress() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("transfer-jobs.json"), br#"{"jobs":{"job-1":{"kind":"import","planToken":"p:f","stateKind":"running","created":"2023-11-14T22:13:20Z","processed":3,"total":8}}}"#).unwrap();
    let jobs = load_jobs(dir.path());
    assert_eq!(serde_json::to_value(&jobs["job-1"]).unwrap(), serde_json::json!({"kind":"import","planToken":"p:f","stateKind":"waiting","created":"2023-11-14T22:13:20Z","waitingReason":"job-interrupted"}));
}
