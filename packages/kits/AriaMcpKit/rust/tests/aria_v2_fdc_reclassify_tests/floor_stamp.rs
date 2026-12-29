// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};

use super::support::{call, data, is_success, seed_stale_drawer};

/// A full apply stamps the estate floor; estate_status then reports "current".
#[test]
fn apply_stamps_floor_and_estate_status_is_current() {
    let registry = EstateRegistry::new_inmemory();
    let _id = seed_stale_drawer(&registry);
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let apply_result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({
        "apply": true, "mode": "all"
    }));
    assert!(is_success(&apply_result), "apply must succeed, got: {apply_result}");
    assert_eq!(data(&apply_result)["floor_stamp"], serde_json::json!("stamped"));

    let floor = store.get_meta("aria.fdc.recalced_data_version")
        .expect("get_meta must not error");
    assert!(floor.is_some(), "floor must be stored after apply mode=all");

    let status = call(&dispatcher, "moot_estate_status", serde_json::json!({}));
    assert!(is_success(&status), "estate_status must succeed, got: {status}");
    assert_eq!(
        data(&status)["fdc_recalculation"],
        serde_json::json!("current"),
        "fdc_recalculation must be current after floor is stamped, got: {}",
        data(&status)
    );
}

/// A limited apply writes anchors but does not stamp the estate floor.
#[test]
fn apply_does_not_stamp_floor_when_limited() {
    let registry = EstateRegistry::new_inmemory();
    let _id = seed_stale_drawer(&registry);
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({
        "apply": true, "mode": "all", "limit": 1
    }));
    assert!(is_success(&result), "limited apply must succeed, got: {result}");

    let d = data(&result);
    assert!(d.get("applied").is_none());
    assert_eq!(
        d["floor_stamp"],
        serde_json::json!("skipped: limited run cannot update estate-wide floor"),
        "limited apply must not stamp floor, got: {d}"
    );
    let floor = store.get_meta("aria.fdc.recalced_data_version")
        .expect("get_meta must not error");
    assert!(floor.is_none(), "floor must not be stored for limited apply, got: {floor:?}");
}

/// suspectOnly apply does not stamp the floor when non-suspect changes remain.
#[test]
fn conservative_apply_does_not_stamp_estate_floor() {
    // bare: only the Biology drawer exists; pre-seeded suspect drawers would inflate skipped count.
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
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"apply": true}));
    assert!(is_success(&result), "conservative apply must succeed, got: {result}");

    let d = data(&result);
    assert!(d.get("applied").is_none());
    assert_eq!(d["skipped_non_candidate_changes"], serde_json::json!(1),
        "must count 1 skipped change, got: {d}");
    assert_eq!(
        d["floor_stamp"],
        serde_json::json!("skipped: mode=all is required for an estate-wide floor"),
        "suspectOnly must not stamp floor when non-suspect changes remain, got: {d}"
    );
    let floor = store.get_meta("aria.fdc.recalced_data_version")
        .expect("get_meta must not error");
    assert!(floor.is_none(), "floor must not be stored for suspectOnly apply");
}

/// estate_status reports missing, stale, and current correctly.
#[test]
fn estate_status_distinguishes_missing_and_stale_fdc_floors() {
    let registry = EstateRegistry::new_inmemory();
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    // No floor yet — missing.
    let missing = call(&dispatcher, "moot_estate_status", serde_json::json!({}));
    assert!(is_success(&missing), "estate_status must succeed, got: {missing}");
    assert_eq!(
        data(&missing)["fdc_recalculation"],
        serde_json::json!("missing"),
        "fdc_recalculation must be missing initially, got: {}",
        data(&missing)
    );

    // Write a floor that differs from the current recalculation version.
    store.set_meta("aria.fdc.recalced_data_version", "classifier:old-version-from-2024")
        .expect("set_meta must succeed");

    let stale = call(&dispatcher, "moot_estate_status", serde_json::json!({}));
    assert!(is_success(&stale), "estate_status must succeed, got: {stale}");
    assert_eq!(
        data(&stale)["fdc_recalculation"],
        serde_json::json!("stale"),
        "fdc_recalculation must be stale when floor differs, got: {}",
        data(&stale)
    );
}
