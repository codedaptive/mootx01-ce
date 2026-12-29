//! Interrupted transfer jobs restored through the coordinator.
//!
//! Integration group: real temporary layout and target directories hold a real job sidecar.

use std::{fs, sync::Arc};

use mootx01_cli::test_support::community::transfer::{body, InlineRunner, Scratch};
use serde_json::json;

use super::support::{base_job, interrupted_fixture, write_running_job};

#[test]
fn running_job_restores_as_interrupted_waiting() {
    let s = Scratch::new();
    write_running_job(&s);
    let coordinator = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&coordinator.job_status("export-job-001")), &interrupted_fixture());
}

#[test]
fn interrupted_waiting_survives_another_restart() {
    let s = Scratch::new();
    write_running_job(&s);
    let first = s.coordinator(Arc::new(InlineRunner));
    let _ = first.job_status("export-job-001");
    let second = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&second.job_status("export-job-001")), &interrupted_fixture());
}

#[test]
fn saved_waiting_jobs_require_and_preserve_reason() {
    let s = Scratch::new();
    let mut reasonless = base_job(&s);
    reasonless["stateKind"] = json!("waiting");
    let mut saved = reasonless.clone();
    saved["waitingReason"] = json!("job-interrupted");
    let mut unknown = base_job(&s);
    unknown["stateKind"] = json!("unrecognized");
    fs::write(s.layout.path().join("transfer-jobs.json"),
        json!({"jobs": {"reasonless": reasonless, "saved": saved, "unknown": unknown}}).to_string()).unwrap();

    let coordinator = s.coordinator(Arc::new(InlineRunner));
    for (id, expected) in [
        ("reasonless", json!({"outcome":"status", "jobID":"reasonless", "jobState":{"state":"failed", "reason":"unexpected-failure"}})),
        ("unknown", json!({"outcome":"status", "jobID":"unknown", "jobState":{"state":"failed", "reason":"unexpected-failure"}})),
        ("saved", json!({"outcome":"status", "jobID":"saved", "jobState":{"state":"waiting", "reason":"job-interrupted"}})),
    ] {
        assert_eq!(body(&coordinator.job_status(id)), &expected, "job {id}");
    }
}
