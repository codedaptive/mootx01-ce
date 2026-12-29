//! `CommunityTransferCoordinator::job_status`, and the ordering of refusals
//! the export and import plans and executes check before any job exists.
//!
//! Integration group: the coordinator keeps its job sidecar, transfer-jobs.json, in a temporary layout directory and
//! its export targets in a temporary directory.

use std::sync::Arc;
use serde_json::json;
use vault_kit::DrawerMapping;
use mootx01_cli::test_support::community::transfer::{body, exported_plan, no_commit, token, Scratch};
use mootx01_cli::test_support::community::transfer::{EstateCall, InlineRunner};

#[test]
fn unknown_job_status_and_cancel_are_not_found() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&c.job_status("missing")),&json!({"outcome":"notFound"}));
    assert_eq!(body(&c.job_cancel("missing")),&json!({"outcome":"notFound"}));
}
#[test]
fn export_policy_refusal_precedes_occupied_error() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Ok(vec![]);
    let t = token(&c.export_plan(&s.bookmark(),"out.json","eligible-all"));
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(body(&c.export_execute(&t)),&json!({"outcome":"denied","reason":"policy-refused"}));
    assert_eq!(s.calls().iter().filter(|x| matches!(x,EstateCall::Occupied)).count(),1);
}
#[test]
fn export_occupied_error_precedes_fingerprint_mismatch() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = exported_plan(&s,&c);
    let id = t.split(':').next().unwrap();
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(body(&c.export_execute(&format!("{id}:wrong"))),&json!({"outcome":"failed","reason":"unexpected-failure"})); no_commit(&s);
}
#[test]
fn export_changed_fingerprint_is_plan_stale() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = exported_plan(&s,&c);
    s.estate.occupied.lock().unwrap().push_back(Ok([DrawerMapping::lineage_id("new")].into_iter().collect()));
    assert_eq!(body(&c.export_execute(&t)),&json!({"outcome":"denied","reason":"plan-stale"})); no_commit(&s);
}
#[test]
fn import_plan_occupied_error_precedes_missing_source_file() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    let missing = format!("file://{}",s.target.path().join("missing").display()).into_bytes();
    assert_eq!(body(&c.import_plan(&missing)),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(s.calls(),vec![EstateCall::Occupied]);
}
