//! `CommunityTransferCoordinator::import_execute`: the refusal order, import
//! job failure, the sidecar's transitions and counts, and a cancel after the
//! commit.
//!
//! Integration group: it writes a seed file in a temporary directory and
//! reads and writes the job sidecar, transfer-jobs.json, in a temporary
//! layout directory.

use std::sync::Arc;
use serde_json::{json, Value};
use mootx01_cli::test_support::community::transfer::{body, imported_plan, job, no_commit, token, Scratch};
use mootx01_cli::test_support::community::transfer::{EstateCall, HeldRunner, InlineRunner};
use mootx01_cli::community::transfer::CommunityTransferCoordinator;

#[test]
fn execute_rejects_malformed_and_missing_plans_before_asking_estate() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    for execute in [CommunityTransferCoordinator::import_execute,CommunityTransferCoordinator::export_execute] {
        assert_eq!(body(&execute(&c,"bad")),&json!({"outcome":"failed","reason":"unexpected-failure"}));
        assert_eq!(body(&execute(&c,"00000000-0000-0000-0000-000000000001:hash")),&json!({"outcome":"denied","reason":"plan-stale"}));
    }
    assert!(s.calls().is_empty());
}
#[test]
fn execute_policy_refusal_precedes_occupied_error() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let t = token(&c.import_plan(&s.seed(json!([]))));
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(body(&c.import_execute(&t)),&json!({"outcome":"denied","reason":"policy-refused"}));
    assert_eq!(s.calls(),vec![EstateCall::Occupied]);
}
#[test]
fn execute_occupied_failure_precedes_fingerprint_mismatch() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = imported_plan(&s,&c);
    let id = t.split(':').next().unwrap();
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(body(&c.import_execute(&format!("{id}:wrong"))),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    no_commit(&s);
}
#[test]
fn import_job_failure_and_terminal_cancel() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.imported.lock().unwrap() = Err("failed".into());
    let id = job(&c.import_execute(&imported_plan(&s,&c)));
    assert_eq!(body(&c.job_status(&id))["jobState"],json!({"state":"failed","reason":"unexpected-failure"}));
    assert_eq!(s.sidecar(&id)["stateKind"],"failed");
    assert_eq!(body(&c.job_cancel(&id))["outcome"],"alreadyComplete");
}
#[test]
fn sidecar_tracks_queued_and_cancelled_transitions() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let t = imported_plan(&s,&c); let id = job(&c.import_execute(&t));
    let queued = s.sidecar(&id); assert_eq!(queued["kind"],"import"); assert_eq!(queued["planToken"],t);
    assert_eq!(queued["stateKind"],"queued"); assert_eq!(queued["created"],"2023-11-14T22:13:20Z");
    assert_eq!(queued["sourceURL"],String::from_utf8(s.seed(json!([mootx01_cli::test_support::community::transfer::record("one")]))).unwrap());
    c.job_cancel(&id); let cancelled = s.sidecar(&id);
    assert_eq!(cancelled["stateKind"],"cancelled"); assert_eq!(cancelled["cancelStage"],"beforeCommit");
    runner.release_all(); assert_eq!(s.sidecar(&id)["stateKind"],"cancelled");
    assert_eq!(body(&c.job_cancel(&id))["outcome"],"cancelled"); no_commit(&s);
}
#[test]
fn completed_import_receipt_and_sidecar_counts() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.imported.lock().unwrap() = Ok((3,2));
    let id = job(&c.import_execute(&imported_plan(&s,&c)));
    let saved = s.sidecar(&id);
    assert_eq!(saved["stateKind"],"completed"); assert_eq!(saved["receipt"],format!("import-{id}-3"));
    assert_eq!(saved["countsTransferred"],3); assert_eq!(saved["countsSkipped"],2);
    assert_eq!(body(&c.job_cancel(&id))["outcome"],"alreadyComplete");
}
#[test]
fn cancel_running_import_is_optimistic_then_after_commit() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    *s.estate.imported.lock().unwrap() = Ok((2,1));
    let id = job(&c.import_execute(&imported_plan(&s,&c)));
    let observed = Arc::new(std::sync::Mutex::new(None)); let capture = observed.clone(); let coordinator = c.clone(); let job_id = id.clone();
    let sidecar = s.layout.path().join("transfer-jobs.json"); let running_id = id.clone();
    *s.estate.on_commit.lock().unwrap() = Some(Arc::new(move || {
        let persisted: Value = serde_json::from_slice(&std::fs::read(&sidecar).unwrap()).unwrap();
        assert_eq!(persisted["jobs"][&running_id]["stateKind"],"running");
        assert_eq!(persisted["jobs"][&running_id]["total"],1);
        *capture.lock().unwrap() = Some(coordinator.job_cancel(&job_id));
    }));
    runner.release_all();
    assert_eq!(body(observed.lock().unwrap().as_ref().unwrap())["stage"],json!({"stage":"beforeCommit"}));
    let result = c.job_status(&id); let state = &body(&result)["jobState"];
    assert_eq!(state["stage"]["stage"],"afterCommit"); assert_eq!(state["stage"]["counts"]["transferred"],2);
    assert_eq!(s.sidecar(&id)["cancelStage"],"afterCommit");
}
