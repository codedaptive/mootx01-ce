// codechi:test zit
use super::*;
use serde_json::{json, Value};

fn job(fields: Value) -> PersistedJob {
    let mut data = json!({"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z"});
    data.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
    serde_json::from_value(data).unwrap()
}

#[test]
fn swift_sidecar_fields_round_trip_with_exact_keys() {
    let data = json!({"kind":"export","planToken":"p:f","stateKind":"cancelled","created":"2023-11-14T22:13:20Z","sourceURL":"file:///source","destURL":"file:///dest","destFileName":"out.json","scopeToken":"eligible-all","processed":1,"total":2,"countsTransferred":3,"countsSkipped":4,"countsConflicted":5,"countsExcluded":6,"countsFailed":7,"receipt":"r","failedReason":"error","cancelStage":"duringCommit","cancelTransferred":8,"cancelSkipped":9,"cancelConflicted":10,"cancelExcluded":11,"cancelFailed":12,"waitingReason":"job-interrupted"});
    let parsed: PersistedJob = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap(), data);
}
#[test]
fn absent_optional_fields_are_omitted_and_required_fields_are_required() {
    let required = json!({"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z"});
    assert_eq!(serde_json::to_value(job(json!({}))).unwrap(), required);
    for key in ["kind", "planToken", "stateKind", "created"] {
        let mut missing = required.clone();
        missing.as_object_mut().unwrap().remove(key);
        assert!(serde_json::from_value::<PersistedJob>(missing).is_err(), "{key}");
    }
}
#[test]
fn completed_defaults_all_counts_and_receipt() {
    assert_eq!(job(json!({"stateKind":"completed"})).job_state().to_json(), json!({"state":"completed","counts":{"transferred":0,"skipped":0,"conflicted":0,"excluded":0,"failed":0},"receipt":""}));
}
#[test]
fn failed_defaults_reason_and_requires_transferred_for_partial() {
    assert_eq!(job(json!({"stateKind":"failed","countsSkipped":4})).job_state().to_json(), json!({"state":"failed","reason":"unexpected-failure"}));
    assert_eq!(job(json!({"stateKind":"failed","countsTransferred":0,"countsSkipped":4})).job_state().to_json(), json!({"state":"failed","reason":"unexpected-failure","partial":{"transferred":0,"skipped":4,"conflicted":0,"excluded":0,"failed":0}}));
}
#[test]
fn unknown_state_defaults_to_failed_without_partial() {
    assert_eq!(job(json!({"stateKind":"unknown","countsTransferred":1})).job_state().to_json(), json!({"state":"failed","reason":"unexpected-failure"}));
}
#[test]
fn cancellation_defaults_stage_and_each_count() {
    assert_eq!(job(json!({"stateKind":"cancelled","cancelStage":"unknown"})).job_state().to_json(), json!({"state":"cancelled","stage":{"stage":"beforeCommit"}}));
    assert_eq!(job(json!({"stateKind":"cancelled","cancelStage":"duringCommit","cancelTransferred":2})).job_state().to_json(), json!({"state":"cancelled","stage":{"stage":"duringCommit","counts":{"transferred":2,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}));
    assert_eq!(job(json!({"stateKind":"cancelled","cancelStage":"afterCommit"})).job_state().to_json(), json!({"state":"cancelled","stage":{"stage":"afterCommit","counts":{"transferred":0,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}));
}
#[test]
fn queued_and_running_preserve_state_and_progress() {
    assert_eq!(job(json!({})).job_state().to_json(), json!({"state":"queued"}));
    assert_eq!(job(json!({"stateKind":"running","total":8})).job_state().to_json(), json!({"state":"running","total":8}));
}
