//! `CommunityTransferCoordinator::start_job`: a queued job cancelled before it
//! starts is recorded cancelled before commit, and a started job is recorded
//! running with its total.
//!
//! Integration group: the coordinator writes the job sidecar, transfer-jobs.json, in a temporary layout directory,
//! and the tests read it back.

use std::sync::Arc;
use serde_json::json;
use mootx01_cli::test_support::community::transfer::{body, exported_plan, imported_plan, job, no_commit, Scratch};
use mootx01_cli::test_support::community::transfer::{CommunityTransferCoordinatorTestAccess, HeldRunner};

#[test]
fn queued_import_cancel_leaves_cancelled_before_commit_with_total() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let id = job(&c.import_execute(&imported_plan(&s, &c)));
    c.job_cancel(&id);
    runner.release_all();
    let saved = s.sidecar(&id);
    assert_eq!((&saved["stateKind"], &saved["cancelStage"], &saved["total"]), (&json!("cancelled"), &json!("beforeCommit"), &json!(1)));
    assert!(saved.get("processed").is_none() && saved.get("cancelTransferred").is_none());
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"cancelled","stage":{"stage":"beforeCommit"}}));
    no_commit(&s);
}

#[test]
fn queued_export_cancel_leaves_cancelled_before_commit_without_total() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let id = job(&c.export_execute(&exported_plan(&s, &c)));
    c.job_cancel(&id);
    runner.release_all();
    let saved = s.sidecar(&id);
    assert_eq!((&saved["stateKind"], &saved["cancelStage"]), (&json!("cancelled"), &json!("beforeCommit")));
    assert!(saved.get("total").is_none() && saved.get("processed").is_none());
    no_commit(&s);
}

#[test]
fn cancel_flag_set_before_start_is_recorded_cancelled_never_running() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(HeldRunner::default()));
    let id = job(&c.import_execute(&imported_plan(&s, &c)));
    c.with_state(|state| state.cancel_requested.insert(id.clone()));
    assert_eq!(s.sidecar(&id)["stateKind"], "queued");
    assert!(!c.start_job(&id, Some(7)));
    let saved = s.sidecar(&id);
    assert_eq!((&saved["stateKind"], &saved["cancelStage"], &saved["total"]), (&json!("cancelled"), &json!("beforeCommit"), &json!(7)));
}

#[test]
fn start_without_cancel_is_recorded_running_with_total() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(HeldRunner::default()));
    let id = job(&c.import_execute(&imported_plan(&s, &c)));
    assert!(c.start_job(&id, Some(7)));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({"state":"running","total":7}));
    assert!(s.sidecar(&id).get("cancelStage").is_none());
}
