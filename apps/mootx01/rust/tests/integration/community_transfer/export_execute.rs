//! `CommunityTransferCoordinator::export_execute`: export job failure,
//! receipts, cancels before and after the commit, and a retried plan.
//!
//! Integration group: it reads and writes the job sidecar, transfer-jobs.json,
//! in a temporary layout directory.

use std::sync::{Arc, Mutex};
use serde_json::{json, Value};
use mootx01_cli::community::transfer::ExportFailure;
use mootx01_cli::test_support::community::transfer::{body, exported_plan, job, no_commit, Scratch};
use mootx01_cli::test_support::community::transfer::{HeldRunner, InlineRunner};

#[test]
fn export_job_failure_and_terminal_cancel() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.exported.lock().unwrap() = Err(ExportFailure::Estate);
    let id = job(&c.export_execute(&exported_plan(&s,&c)));
    assert_eq!(body(&c.job_status(&id))["jobState"],json!({"state":"failed","reason":"unexpected-failure"}));
    assert_eq!(s.sidecar(&id)["stateKind"],"failed");
    assert_eq!(body(&c.job_cancel(&id))["outcome"],"alreadyComplete");
}
#[test]
fn export_job_fails_when_write_meets_existing_target() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.exported.lock().unwrap() = Err(ExportFailure::TargetExists);
    let id = job(&c.export_execute(&exported_plan(&s,&c)));
    assert_eq!(body(&c.job_status(&id))["jobState"],json!({"state":"failed","reason":"destination-exists"}));
    assert_eq!(s.sidecar(&id)["failedReason"],"destination-exists");
}
#[test]
fn completed_export_receipt_and_exclusion_counts() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.exported.lock().unwrap() = Ok((3,2,4));
    let id = job(&c.export_execute(&exported_plan(&s,&c))); let saved = s.sidecar(&id);
    assert_eq!(saved["receipt"],format!("export-{id}-3")); assert_eq!(saved["countsTransferred"],3);
    assert_eq!(saved["countsExcluded"],6); assert_eq!(saved["stateKind"],"completed");
}
#[test]
fn queued_export_cancel_prevents_export() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let id = job(&c.export_execute(&exported_plan(&s,&c)));
    assert_eq!(s.sidecar(&id)["stateKind"],"queued");
    assert_eq!(body(&c.job_cancel(&id))["stage"],json!({"stage":"beforeCommit"}));
    runner.release_all(); assert_eq!(s.sidecar(&id)["cancelStage"],"beforeCommit"); no_commit(&s);
}
#[test]
fn cancel_running_export_is_optimistic_then_after_commit() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    *s.estate.exported.lock().unwrap() = Ok((2,1,2));
    let id = job(&c.export_execute(&exported_plan(&s,&c)));
    let observed = Arc::new(Mutex::new(None)); let capture = observed.clone(); let coordinator = c.clone(); let job_id = id.clone();
    let sidecar = s.layout.path().join("transfer-jobs.json"); let running_id = id.clone();
    *s.estate.on_commit.lock().unwrap() = Some(Arc::new(move || {
        let persisted: Value = serde_json::from_slice(&std::fs::read(&sidecar).unwrap()).unwrap();
        assert_eq!(persisted["jobs"][&running_id]["stateKind"],"running");
        assert!(persisted["jobs"][&running_id].get("total").is_none());
        *capture.lock().unwrap() = Some(coordinator.job_cancel(&job_id));
    }));
    runner.release_all();
    assert_eq!(body(observed.lock().unwrap().as_ref().unwrap())["stage"],json!({"stage":"beforeCommit"}));
    let result = c.job_status(&id); let state = &body(&result)["jobState"];
    assert_eq!(state["stage"]["stage"],"afterCommit"); assert_eq!(state["stage"]["counts"]["excluded"],3);
    assert_eq!(s.sidecar(&id)["cancelStage"],"afterCommit");
}
#[test]
fn export_retry_survives_restart_before_other_checks() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let t = exported_plan(&s,&c); let id = job(&c.export_execute(&t));
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(job(&c.export_execute(&t)),id);
    let next = s.coordinator(runner); assert_eq!(job(&next.export_execute(&t)),id); no_commit(&s);
}
