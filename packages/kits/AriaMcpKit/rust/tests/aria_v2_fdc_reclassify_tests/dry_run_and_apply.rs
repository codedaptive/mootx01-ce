// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};

use super::support::{call, data, is_success, seed_stale_drawer};

#[test]
fn apply_true_is_accepted_and_writes_anchor() {
    let registry = EstateRegistry::new_inmemory();
    let _id = seed_stale_drawer(&registry);
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"apply": true}));
    assert!(is_success(&result), "apply:true must be accepted, got: {result}");
    assert!(data(&result).get("applied").is_none());
    assert!(data(&result)["updated"].as_u64().unwrap_or(0) > 0,
        "updated must be > 0 after apply on a stale estate, got: {result}");
}

/// A dry run discovers the stale drawer as a candidate, reports it in the
/// change list, and writes nothing to the store.
#[test]
fn dry_run_reports_suspect_but_does_not_mutate() {
    // bare: only the seeded drawer exists; pre-seeded drawers would add noise to candidate count.
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_stale_drawer(&registry);
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({}));
    assert!(is_success(&result), "dry run must succeed, got: {result}");

    let d = data(&result);
    assert!(d.get("applied").is_none());
    assert_eq!(d["candidates"], serde_json::json!(1), "expect 1 candidate, got: {d}");
    assert_eq!(d["would_update"], serde_json::json!(1), "expect would_update:1, got: {d}");
    assert_eq!(d["updated"], serde_json::json!(0), "must not write on dry run, got: {d}");
    assert_eq!(d["floor_stamp"], serde_json::json!("dry-run"));

    let changes = d["changes"].as_array().expect("changes must be array");
    assert_eq!(changes.len(), 1, "expect 1 change entry, got: {d}");
    assert_eq!(changes[0]["id"], serde_json::json!(id));
    assert_eq!(changes[0]["old_code"], serde_json::json!("362.4"));
    assert_eq!(changes[0]["new_code"], serde_json::json!("000"));

    use locus_kit::drawer_store::DrawerStore;
    let row = store.get_drawer(&id).expect("get_drawer must succeed")
        .expect("drawer must exist");
    assert_eq!(row.udc_code, "362.4", "dry run must not mutate the stored code");
}

/// mode=all apply updates the stale drawer and stamps the floor.
#[test]
fn all_mode_apply_reclassifies_stored_code() {
    // bare: only the seeded drawer exists; pre-seeded drawers would inflate updated count.
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_stale_drawer(&registry);
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({
        "apply": true, "mode": "all"
    }));
    assert!(is_success(&result), "apply mode=all must succeed, got: {result}");

    let d = data(&result);
    assert!(d.get("applied").is_none());
    assert!(d.get("mode").is_none());
    assert_eq!(d["updated"], serde_json::json!(1), "expect updated:1, got: {d}");
    assert_eq!(d["floor_stamp"], serde_json::json!("stamped"));

    use locus_kit::drawer_store::DrawerStore;
    let row = store.get_drawer(&id).expect("get_drawer must succeed")
        .expect("drawer must exist");
    assert_eq!(row.udc_code, "000", "apply must update the stored code to sentinel");
}

/// The omitted mode resolves to suspectOnly and does not stamp the floor.
#[test]
fn suspect_only_apply_reports_correct_mode_and_skips_non_floor_stamp() {
    let registry = EstateRegistry::new_inmemory();
    let _id = seed_stale_drawer(&registry);
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"apply": true}));
    assert!(is_success(&result), "suspect-only apply must succeed, got: {result}");

    let d = data(&result);
    assert!(d.get("applied").is_none());
    assert_eq!(d["mode"], serde_json::json!("suspectOnly"), "default mode is suspectOnly");
    assert_eq!(
        d["floor_stamp"],
        serde_json::json!("skipped: mode=all is required for an estate-wide floor"),
        "suspectOnly must not stamp floor, got: {d}"
    );
}

/// suspectOnly skips broad code changes; mode=all admits them.
#[test]
fn suspect_only_skips_broad_code_change_mode_all_counts_it() {
    // bare: only the Biology drawer exists; pre-seeded suspect drawers would corrupt candidate count.
    let registry = EstateRegistry::new_inmemory_bare();
    let frame = CaptureFrame::new(
        "Biology is the scientific study of life and living organisms",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::new("362.4", None, None, None),
        "fdc-reclassify-tests",
        "minilm-v6",
    );
    let handle = registry.default.handle.clone();
    registry.default.coord.lock().unwrap()
        .capture(&handle, frame, 1_700_000_000_000)
        .expect("capture must succeed");
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    // suspectOnly dry run: skips broad change (both codes non-sentinel).
    let conservative = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({}));
    assert!(is_success(&conservative), "conservative must succeed, got: {conservative}");
    let c = data(&conservative);
    assert_eq!(c["candidates"], serde_json::json!(0),
        "suspectOnly must find 0 candidates for broad change, got: {c}");
    assert_eq!(c["skipped_non_candidate_changes"], serde_json::json!(1),
        "must count 1 skipped change, got: {c}");

    // mode=all dry run: admits it.
    let all_mode = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"mode": "all"}));
    assert!(is_success(&all_mode), "mode=all must succeed, got: {all_mode}");
    let a = data(&all_mode);
    assert_eq!(a["candidates"], serde_json::json!(1),
        "mode=all must see 1 candidate, got: {a}");
    assert_eq!(a["floor_stamp"], serde_json::json!("dry-run"));
}

// THE CRITICAL TEST — most likely to be broken by a naive implementation.
/// Apply repairs primary code and QID, but carries udc_facets and
/// wikidata_qids_secondary forward unchanged. Section 6 of the data contract.
#[test]
fn apply_repairs_primary_code_but_retains_facets_and_secondary_qids() {
    // bare: only the seeded drawer exists; pre-seeded suspect drawers would inflate updated count.
    let registry = EstateRegistry::new_inmemory_bare();
    let frame = CaptureFrame::new(
        "git update-index --refresh && rm .git/index.lock",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::new(
            "362.4",
            Some("004, 621".to_owned()),     // udc_facets — must carry forward
            Some("Q12131".to_owned()),        // wikidata_qid — reclassified by FDC
            Some("Q999, Q1000".to_owned()),   // secondary QIDs — must carry forward
        ),
        "fdc-reclassify-tests",
        "minilm-v6",
    );
    let handle = registry.default.handle.clone();
    let drawer = registry.default.coord.lock().unwrap()
        .capture(&handle, frame, 1_700_000_000_000)
        .expect("capture must succeed");
    let drawer_id = drawer.id.clone();
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"apply": true}));
    assert!(is_success(&result), "apply must succeed, got: {result}");
    assert!(data(&result).get("applied").is_none());
    assert_eq!(data(&result)["updated"], serde_json::json!(1));

    use locus_kit::drawer_store::DrawerStore;
    let row = store.get_drawer(&drawer_id)
        .expect("get_drawer must succeed")
        .expect("drawer must exist");
    assert_eq!(row.udc_code, "000",
        "primary code must be reclassified to sentinel");
    assert_eq!(row.udc_facets.as_deref(), Some("004, 621"),
        "udc_facets must be carried forward, got: {:?}", row.udc_facets);
    assert_eq!(row.wikidata_qids_secondary.as_deref(), Some("Q999, Q1000"),
        "wikidata_qids_secondary must be carried forward, got: {:?}",
        row.wikidata_qids_secondary);
}
