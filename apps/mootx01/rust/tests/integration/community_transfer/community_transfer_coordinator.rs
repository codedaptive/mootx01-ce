// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! `CommunityTransferCoordinator`'s nine endpoints over a scripted estate:
//! plans, executes, job status and cancel, restarts and stale plans.
//!
//! Integration group: it writes seed files and export targets in a temporary
//! directory and the job sidecar, transfer-jobs.json, in a temporary layout
//! directory.

use std::sync::Arc;
use locus_kit::provenance::Sensitivity;
use serde_json::json;
use vault_kit::{DrawerMapping, VaultExportScope};

use mootx01_cli::test_support::community::transfer::{body, exported_plan, imported_plan, job, no_commit, record, token, EstateCall, HeldRunner, InlineRunner, Scratch};

#[test]
fn import_source_recognized() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let result = c.import_source(&s.seed(json!([record("one")])), "display");
    assert_eq!(body(&result), &json!({"outcome":"selected","format":{"name":"MOOT JSON","recognized":true}}));
    assert!(s.calls().is_empty());
}
#[test]
fn import_plan_classifies_mixed_file() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    s.estate.occupied.lock().unwrap().push_back(Ok([DrawerMapping::lineage_id("dup"), DrawerMapping::lineage_id("dup2")].into_iter().collect()));
    let result = c.import_plan(&s.seed(json!([record("one"),record("two"),record("three"),record("dup"),record("dup2"),{"id":"bad"}])));
    let p = &body(&result)["plan"];
    assert_eq!(p["candidateCount"], 6); assert_eq!(p["invalidCount"], 1);
    assert_eq!(p["estimatedTransferCount"], 3); assert_eq!(p["executionPermitted"], false);
    no_commit(&s);
}
#[test]
fn import_plan_invariant_holds() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let result = c.import_plan(&s.seed(json!([record("1"),record("2"),record("3"),record("4"),record("5")])));
    let p = &body(&result)["plan"];
    assert_eq!(p["candidateCount"],5); assert_eq!(p["estimatedTransferCount"],5);
    assert_eq!(p["policyExclusionCount"],0); assert_eq!(p["executionPermitted"],true);
}
#[test]
fn import_execute_commits_exact_count() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.imported.lock().unwrap() = Ok((4,0));
    let bookmark = s.seed(json!([record("1"),record("2"),record("3"),record("4")]));
    let t = token(&c.import_plan(&bookmark)); let id = job(&c.import_execute(&t));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({
        "state":"completed",
        "counts":{"transferred":4,"skipped":0,"conflicted":0,"excluded":0,"failed":0},
        "receipt":format!("import-{id}-4")
    }));
    assert!(s.calls().contains(&EstateCall::Import(s.target.path().join("seed.json"),1_700_000_000_000)));
}
#[test]
fn export_scopes_returns_real_counts() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Ok(vec![Sensitivity::Normal,Sensitivity::Secret]);
    let result = c.export_scopes();
    assert_eq!(body(&result)["scopes"], json!([{"scopeToken":"eligible-all","candidateCount":2,"description":"All currently export-eligible records"}]));
    assert_eq!(s.calls(), vec![EstateCall::Scope(VaultExportScope::Exportable)]);
}
#[test]
fn hidden_export_scopes_are_refused() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    for scope in ["believed","confirmed","unconfirmed","unknown"] {
        assert_eq!(body(&c.export_plan(&s.bookmark(),"x.json",scope)), &json!({"outcome":"failed","reason":"policy-refused"}));
    }
    assert!(s.calls().is_empty());
}
#[test]
fn export_plan_is_read_only() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let result = c.export_plan(&s.bookmark(),"out.json","eligible-all");
    assert_eq!(body(&result)["plan"]["candidateCount"], 1);
    assert_eq!(body(&result)["plan"]["estimatedTransferCount"], 1);
    no_commit(&s);
}
#[test]
fn export_execute_hands_the_target_path_to_the_estate() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let id = job(&c.export_execute(&exported_plan(&s,&c)));
    assert_eq!(body(&c.job_status(&id))["jobState"], json!({
        "state":"completed",
        "counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0},
        "receipt":format!("export-{id}-1")
    }));
    assert!(s.calls().contains(&EstateCall::Export(s.target.path().join("out.json"),VaultExportScope::Exportable,1_700_000_000_000)));
}
#[test]
fn stale_plan_rejected() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = imported_plan(&s,&c);
    s.estate.occupied.lock().unwrap().push_back(Ok([DrawerMapping::lineage_id("new")].into_iter().collect()));
    assert_eq!(body(&c.import_execute(&t)), &json!({"outcome":"denied","reason":"plan-stale"})); no_commit(&s);
}
#[test]
fn job_status_survives_restart() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let id = job(&c.import_execute(&imported_plan(&s,&c)));
    let next = s.coordinator(Arc::new(InlineRunner));
    let status = c.job_status(&id); assert_eq!(next.job_status(&id),status);
    assert_eq!(body(&status)["jobID"],id); assert_eq!(body(&status)["jobState"]["state"],"completed");
}
#[test]
fn cancel_before_commit() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let id = job(&c.import_execute(&imported_plan(&s,&c)));
    assert_eq!(body(&c.job_cancel(&id))["outcome"],"cancelled");
    runner.release_all(); assert_eq!(body(&c.job_status(&id))["jobState"]["state"],"cancelled"); no_commit(&s);
}
#[test]
fn exact_plan_token_resubmit_idempotent() {
    let s = Scratch::new(); let runner = Arc::new(HeldRunner::default()); let c = s.coordinator(runner.clone());
    let t = imported_plan(&s,&c); let first = job(&c.import_execute(&t));
    s.estate.occupied.lock().unwrap().push_back(Err("unavailable".into()));
    assert_eq!(job(&c.import_execute(&t)),first);
    let restarted = s.coordinator(runner); assert_eq!(job(&restarted.import_execute(&t)),first);
    no_commit(&s);
}
#[test]
fn export_plan_rejects_hostile_file_names() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    for name in ["../../../etc/passwd","../evil.json","subdir/export.json","a/b","..",".","","foo\\bar.json"] {
        assert_eq!(body(&c.export_plan(&s.bookmark(),name,"eligible-all")), &json!({"outcome":"denied","reason":"input-malformed"}));
    }
    assert!(s.calls().is_empty());
}
#[test]
fn export_plan_accepts_valid_file_name() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    for name in ["export.json","my-export-2026.json","abc_def.json"] {
        assert_eq!(body(&c.export_plan(&s.bookmark(),name,"eligible-all"))["outcome"],"planned");
    }
}
#[test]
fn plan_token_from_dead_coordinator_denied() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = imported_plan(&s,&c);
    let next = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&next.import_execute(&t)), &json!({"outcome":"denied","reason":"plan-stale"})); no_commit(&s);
}
#[test]
fn export_plan_token_from_dead_coordinator_denied() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner)); let t = exported_plan(&s,&c);
    let next = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&next.export_execute(&t)), &json!({"outcome":"denied","reason":"plan-stale"})); no_commit(&s);
}
#[test]
fn export_excludes_private_drawers() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let result = c.export_plan(&s.bookmark(),"out.json","eligible-all");
    assert_eq!(body(&result)["plan"]["candidateCount"],1); assert_eq!(body(&result)["plan"]["estimatedTransferCount"],1);
    assert!(s.calls().contains(&EstateCall::Scope(VaultExportScope::Exportable)));
}
