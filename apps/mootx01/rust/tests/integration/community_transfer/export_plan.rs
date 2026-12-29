//! `CommunityTransferCoordinator::export_plan`, with the source and
//! destination selections and the scope list it plans over.
//!
//! Integration group: it writes a seed file and plans exports into a temporary target directory, beside a temporary
//! layout directory.

use std::sync::Arc;
use locus_kit::provenance::Sensitivity;
use serde_json::json;
use mootx01_cli::test_support::community::transfer::{body, Scratch};
use mootx01_cli::test_support::community::transfer::{EstateCall, InlineRunner};
use vault_kit::VaultExportScope;

#[test]
fn selection_ignores_display_name_and_file_name() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    let source = s.seed(json!([mootx01_cli::test_support::community::transfer::record("one")]));
    assert_eq!(c.import_source(&source,""),c.import_source(&source,"different"));
    assert_eq!(body(&c.export_destination(&s.bookmark(),"../bad")),&json!({"outcome":"selected"}));
    assert_eq!(body(&c.export_destination(&s.bookmark(),"")),&json!({"outcome":"selected"}));
    assert_eq!(body(&c.export_destination(b"http://bad","x"))["reason"],"permission-revoked");
    assert_eq!(body(&c.export_destination(&source,"x"))["reason"],"permission-revoked");
}
#[test]
fn source_and_plan_resolve_failures_are_distinct() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    assert_eq!(body(&c.import_source(b"bad","x")),&json!({"outcome":"denied","reason":"permission-revoked"}));
    assert_eq!(body(&c.import_plan(b"bad")),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(body(&c.export_plan(b"bad","x","eligible-all")),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert!(s.calls().is_empty());
}
#[test]
fn export_scopes_error_returns_empty_list() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Err("recall failed".into());
    assert_eq!(body(&c.export_scopes())["scopes"],json!([]));
}
#[test]
fn export_plan_counts_restricted_but_not_secret_as_excluded() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Ok(vec![Sensitivity::Normal,Sensitivity::Restricted,Sensitivity::Secret]);
    let result = c.export_plan(&s.bookmark(),"out.json","eligible-all"); let p = &body(&result)["plan"];
    assert_eq!(p["candidateCount"],3); assert_eq!(p["policyExclusionCount"],1); assert_eq!(p["estimatedTransferCount"],2);
}
#[test]
fn export_plan_recall_failure_stops_before_occupied() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    *s.estate.sensitivities.lock().unwrap() = Err("recall failed".into());
    assert_eq!(body(&c.export_plan(&s.bookmark(),"out.json","eligible-all")),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(s.calls(),vec![EstateCall::Scope(VaultExportScope::Exportable)]);
}
#[test]
fn export_plan_occupied_failure_is_failed() {
    let s = Scratch::new(); let c = s.coordinator(Arc::new(InlineRunner));
    s.estate.occupied.lock().unwrap().push_back(Err("occupied failed".into()));
    assert_eq!(body(&c.export_plan(&s.bookmark(),"out.json","eligible-all")),&json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(s.calls(),vec![EstateCall::Scope(VaultExportScope::Exportable),EstateCall::Occupied]);
}
