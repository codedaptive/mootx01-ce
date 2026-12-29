// codechi:test rit
//! The `moot_reclassify_fdc` dry run, and the refusals of an invalid learned-scorer
//! dry run or apply (selections on a dry run, an over-limit review, empty,
//! over-long, hidden or duplicate-source selections), and the stale-handle
//! refusal on a closed bare in-memory estate.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;

use crate::dispatch_support::{
    args, is_success, seed_memory_with_anchor, selected_data, session_fdc_floor, session_stored_drawer, session_stored_fdc_code,
};
use crate::test_support::SelectedV2Session;

#[test]
fn moot_reclassify_fdc_dry_run_reports_suspect_without_mutating() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_memory_with_anchor(
        &registry,
        "```bash\nread_signal && git status --short\n```",
        "362.4",
        Some("Q12131"),
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args![],
    )
    .expect("moot_reclassify_fdc dry-run must dispatch");

    assert!(is_success(&result), "dry-run should succeed; got: {result:?}");
    let data = selected_data(&result);
    assert!(data.get("applied").is_none());
    assert_eq!(data["mode"], "suspectOnly");
    assert_eq!(data["candidates"], 1);
    assert_eq!(data["would_update"], 1);
    assert_eq!(data["changes"][0]["id"], id);
    assert_eq!(data["changes"][0]["old_code"], "362.4");
    assert_eq!(data["changes"][0]["old_qid"], "Q12131");
    assert_eq!(data["changes"][0]["new_code"], "000");
    assert_eq!(session_stored_fdc_code(&session, &id), "362.4");
    assert_eq!(session_fdc_floor(&session), None, "dry-run must not stamp estate FDC floor");
}

#[test]
fn scorer_dry_run_refuses_invalid_requests() {
    let mut failed = Vec::new();
    for label in ["scorer_dry_run_selections", "scorer_dry_run_limit"] {
        if std::panic::catch_unwind(|| assert_scorer_refusal(label)).is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "scorer refusal rows failed: {failed:?}");
}

#[test]
fn scorer_apply_refuses_invalid_selections() {
    let mut failed = Vec::new();
    for label in ["scorer_apply_empty", "scorer_apply_26", "scorer_apply_hidden"] {
        if std::panic::catch_unwind(|| assert_scorer_refusal(label)).is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "scorer refusal rows failed: {failed:?}");
}

fn assert_scorer_refusal(label: &str) {
    use locus_kit::{adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel,
        estate_types::LatticeAnchor, frames::CaptureFrame};
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../Tests/Conformance/aria_v2_refusal_meta_parity.json"))).unwrap();
    let row = fixture["scorer_cases"].as_array().unwrap().iter()
        .find(|row| row["label"] == label).unwrap();
    let registry = EstateRegistry::new_inmemory_bare();
    let mut arguments = row["arguments"].clone();
    if let Some(selections) = arguments.get_mut("selections") {
        for selection in selections.as_array_mut().unwrap() {
            let source = selection["source_id"].as_str().unwrap();
            let mut frame = CaptureFrame::new(format!("scorer selection {source}"), CaptureChannel::Typed,
                "scorer-refusal", LatticeAnchor::udc("004"), "test", "test");
            if source == "$hidden" { frame.sensitivity = AdjectiveSensitivity::Secret; }
            let drawer = registry.coord.lock().unwrap().capture(&registry.default.handle, frame,
                aria_mcp::dispatch::wall_now()).unwrap();
            selection["source_id"] = serde_json::json!(drawer.id);
        }
    }
    let session = SelectedV2Session::new(registry);
    let snapshot = || {
        let mut drawers = session.coord.lock().unwrap().all_drawers(&session.default.handle).unwrap();
        drawers.sort_by(|a, b| a.id.cmp(&b.id));
        drawers
    };
    let before = snapshot();
    let result = session.call("moot_reclassify_fdc", &serving_lib::JsonValue::try_from(arguments).unwrap().as_object().unwrap().clone());
    assert_eq!(snapshot(), before, "{label}: refused selections must not change drawers");
    if let Some(code) = row["error"]["code"].as_i64() {
        let error = result.expect_err("expected JSON-RPC decode refusal");
        assert_eq!(error.code, code, "{label}");
        assert_eq!(error.message, row["error"]["message"].as_str().unwrap(), "{label}");
    } else {
        let result = result.unwrap_or_else(|error| panic!("{label}: expected tool refusal envelope, got {error:?}"));
        assert_eq!(result["isError"], true, "{label}: {result}");
        assert_eq!(result["structuredContent"]["error"], row["error"], "{label}: {result}");
    }
}

#[test]
fn scorer_on_a_stale_handle_is_mobility_unavailable() {
    let mut failed = Vec::new();
    for (label, apply) in [("dry run", false), ("apply", true)] {
        if std::panic::catch_unwind(|| {
            let registry = EstateRegistry::new_inmemory_bare();
            let id = seed_memory_with_anchor(&registry, "stale handle scorer selection", "004", None);
            registry.default.coord.lock().expect("coordinator")
                .close(&registry.default.handle).expect("close disposable estate");
            let session = SelectedV2Session::new(registry);
            let arguments = if apply {
                serde_json::json!({"mode": "scorer", "apply": true, "selections": [{
                    "source_id": id, "result_id": "r370-result-9c1e",
                    "source_revision_digest": "r370-digest-4b7d"
                }]})
            } else {
                serde_json::json!({"mode": "scorer"})
            };
            let result = session.call("moot_reclassify_fdc", &serving_lib::JsonValue::try_from(arguments).unwrap().as_object().unwrap().clone())
                .unwrap_or_else(|error| panic!("{label}: expected tool result, got {error:?}"));
            assert_eq!(result["isError"], true, "{label}: {result}");
            let error = &result["structuredContent"]["error"];
            assert_eq!(error["code"], "mobility_unavailable", "{label}: {result}");
            assert_eq!(error["message"], "The requested data-mobility operation is unavailable in the selected estate.", "{label}: {result}");
            assert_eq!(error["retryable"], false, "{label}: {result}");
        }).is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "stale-handle scorer rows failed: {failed:?}");
}

#[test]
fn scorer_apply_rejects_duplicate_source_selections() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_memory_with_anchor(&registry, "duplicate scorer selection", "004", None);
    let session = SelectedV2Session::new(registry);
    let before = session_stored_drawer(&session, &id);
    let arguments = serde_json::json!({
        "mode": "scorer", "apply": true,
        "selections": [
            {"source_id": id, "result_id": "r370-result-9c1e", "source_revision_digest": "r370-digest-4b7d"},
            {"source_id": id, "result_id": "r370-result-9c1f", "source_revision_digest": "r370-digest-4b7d"}
        ]
    });
    let result = session.call("moot_reclassify_fdc", &serving_lib::JsonValue::try_from(arguments).unwrap().as_object().unwrap().clone())
        .expect("duplicate selection returns a tool result");
    assert_eq!(result["isError"], true, "{result}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_scored_selection", "{result}");
    assert_eq!(error["retryable"], false, "{result}");
    assert_eq!(error["message"], "Apply may select each source once; a source was named under two results.", "{result}");
    let after = session_stored_drawer(&session, &id);
    assert_eq!(after.udc_code, before.udc_code);
    assert_eq!(after.wikidata_qid, before.wikidata_qid);
    assert_eq!(after.udc_facets, before.udc_facets);
}
