//! `transfer_dispatch` with a coordinator: each tool's route reaches the
//! coordinator and answers its own outcome.
//!
//! Integration group: it writes seed and plain files in a temporary directory
//! and the job sidecar, transfer-jobs.json, in a temporary layout directory.

use mootx01_cli::test_support::community::transfer::transfer_dispatch;
use mootx01_cli::test_support::community::transfer::{record, Scratch};
use mootx01_cli::test_support::community::transfer::{encode_base64, EstateCall, HeldRunner, InlineRunner};
use mootx01_cli::community::transfer::CommunityTransferCoordinator;
use locus_kit::provenance::Sensitivity;
use serde_json::{json, Value};
use std::sync::Arc;
use vault_kit::VaultExportScope;

/// The structured result of `moot_community_transfer_<tool>` on `c`.
fn call(c: &CommunityTransferCoordinator, tool: &str, arguments: Value) -> Value {
    transfer_dispatch(Some(c), &format!("moot_community_transfer_{tool}"), &arguments).unwrap()["structuredContent"].clone()
}

/// The base64 bookmark argument naming `path` as a `file://` URL.
fn bookmark_of(path: &std::path::Path) -> String {
    encode_base64(format!("file://{}", path.display()).as_bytes())
}

#[test]
fn import_source_with_coordinator_answers_the_decoded_file_format() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let notes = s.target.path().join("notes.txt");
    std::fs::write(&notes, "plain text, not MOOT JSON").unwrap();
    assert_eq!(call(&c, "import_source", json!({"bookmark":bookmark_of(&notes), "displayName":"notes"})),
        json!({"outcome":"selected","format":{"name":"Unknown","recognized":false}}));
    let seed = encode_base64(&s.seed(json!([record("one")])));
    assert_eq!(call(&c, "import_source", json!({"bookmark":seed, "displayName":"seed"})),
        json!({"outcome":"selected","format":{"name":"MOOT JSON","recognized":true}}));
}

#[test]
fn import_plan_with_coordinator_answers_planned_for_the_decoded_seed() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let result = call(&c, "import_plan", json!({"bookmark":encode_base64(&s.seed(json!([record("one"), record("two")])))}));
    assert_eq!((&result["outcome"], &result["plan"]["candidateCount"], &result["plan"]["estimatedTransferCount"]), (&json!("planned"), &json!(2), &json!(2)));
}

#[test]
fn export_destination_with_coordinator_selects_only_the_decoded_directory() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(call(&c, "export_destination", json!({"bookmark":bookmark_of(s.target.path()), "fileName":"out.json"})), json!({"outcome":"selected"}));
    let file = s.target.path().join("file.txt");
    std::fs::write(&file, "x").unwrap();
    assert_eq!(call(&c, "export_destination", json!({"bookmark":bookmark_of(&file), "fileName":"out.json"})),
        json!({"outcome":"denied","reason":"permission-revoked"}));
}

#[test]
fn export_scopes_with_coordinator_answers_the_estate_count() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Ok(vec![Sensitivity::Normal, Sensitivity::Normal, Sensitivity::Secret]);
    assert_eq!(call(&c, "export_scopes", json!({})),
        json!({"scopes":[{"scopeToken":"eligible-all","candidateCount":3,"description":"All currently export-eligible records"}]}));
}

#[test]
fn export_plan_and_execute_with_coordinator_reach_the_estate_unswapped() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let plan = call(&c, "export_plan", json!({"bookmark":bookmark_of(s.target.path()), "fileName":"dispatched.json", "scopeToken":"eligible-all"}));
    assert_eq!((&plan["outcome"], &plan["plan"]["candidateCount"]), (&json!("planned"), &json!(1)));
    let submitted = call(&c, "export_execute", json!({"planToken":plan["plan"]["planToken"]}));
    assert_eq!(submitted["outcome"], "submitted");
    assert!(submitted["jobID"].as_str().is_some_and(|id| !id.is_empty()));
    assert!(s.estate.calls.lock().unwrap().contains(&EstateCall::Export(s.target.path().join("dispatched.json"), VaultExportScope::Exportable, 1_700_000_000_000)));
}

#[test]
fn import_execute_status_and_cancel_with_coordinator_answer_their_own_outcomes() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let seed = encode_base64(&s.seed(json!([record("one")])));
    let token = call(&c, "import_plan", json!({"bookmark":seed}))["plan"]["planToken"].clone();
    let submitted = call(&c, "import_execute", json!({"planToken":token}));
    assert_eq!(submitted["outcome"], "submitted");
    let id = submitted["jobID"].as_str().unwrap().to_owned();
    assert!(s.estate.calls.lock().unwrap().contains(&EstateCall::Import(s.target.path().join("seed.json"), 1_700_000_000_000)));
    assert_eq!(call(&c, "job_status", json!({"jobID":id})), json!({"outcome":"status","jobID":id,"jobState":{
        "state":"completed","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0},"receipt":format!("import-{id}-1")}}));
    assert_eq!(call(&c, "job_cancel", json!({"jobID":id})), json!({"outcome":"alreadyComplete"}));
}

#[test]
fn job_cancel_then_status_with_coordinator_on_a_queued_job() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let token = call(&c, "import_plan", json!({"bookmark":encode_base64(&s.seed(json!([record("one")])))}))["plan"]["planToken"].clone();
    let id = call(&c, "import_execute", json!({"planToken":token}))["jobID"].as_str().unwrap().to_owned();
    assert_eq!(call(&c, "job_status", json!({"jobID":id})), json!({"outcome":"status","jobID":id,"jobState":{"state":"queued"}}));
    assert_eq!(call(&c, "job_cancel", json!({"jobID":id})), json!({"outcome":"cancelled","stage":{"stage":"beforeCommit"}}));
    runner.release_all();
    assert_eq!(call(&c, "job_status", json!({"jobID":id})), json!({"outcome":"status","jobID":id,"jobState":{"state":"cancelled","stage":{"stage":"beforeCommit"}}}));
    assert!(!s.estate.calls.lock().unwrap().iter().any(|call| matches!(call, EstateCall::Import(..))));
}

#[test]
fn unknown_job_id_with_coordinator_is_not_found() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    for tool in ["job_status", "job_cancel"] {
        assert_eq!(call(&c, tool, json!({"jobID":"no-such-job"})), json!({"outcome":"notFound"}), "{tool}");
    }
}
