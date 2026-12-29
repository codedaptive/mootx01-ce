// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};

use super::support::{call, data, is_success};

/// Repeated dry runs over a HETEROGENEOUS estate produce identical output.
/// Parallel classify is deterministic — same input → same output every run.
///
///  - 20 git-command drawers → classify to the "000" sentinel
///  - 10 biology-prose drawers → classify to a real subject code (≠ "000", ≠ "362.4")
///  - 30 total candidates with mode=all, saturating the 25-example cap so the
///    order of the emitted change list is observable: a racing write or
///    order-dependent classify would perturb counters across repeated runs.
///
/// Asserts the 25-example cap and changes_omitted=5, both contract fields.
#[test]
fn parallel_classify_is_deterministic_over_large_estate() {
    // bare: only the seeded drawers exist; pre-seeded suspects would inflate candidates.
    let registry = EstateRegistry::new_inmemory_bare();
    let mut sentinel_ids = Vec::new();
    let mut subject_ids = Vec::new();
    {
        let coord = registry.default.coord.lock().unwrap();
        let handle = &registry.default.handle;

        // 20 git-command drawers — FDC classifier maps git content to the "000" sentinel.
        for i in 0_i64..20 {
            let frame = CaptureFrame::new(
                format!("git update-index --refresh && rm .git/index.lock iteration {i}"),
                CaptureChannel::Typed,
                "test-room",
                LatticeAnchor::new("362.4", None, Some("Q12131".to_owned()), None),
                "fdc-reclassify-tests",
                "minilm-v6",
            );
            let d = coord.capture(handle, frame, 1_700_000_000_000 + i)
                .expect("capture must succeed");
            sentinel_ids.push(d.id.clone());
        }

        // 10 biology-prose drawers — FDC classifier maps biology content to a real
        // subject code that is neither "000" nor the stale "362.4", exercising a
        // second distinct classify outcome so the heterogeneous batch proves order
        // independence.
        for i in 0_i64..10 {
            let frame = CaptureFrame::new(
                "Biology is the scientific study of life and living organisms \
                 including their physical structure chemical processes molecular \
                 interactions physiological mechanisms and evolution",
                CaptureChannel::Typed,
                "test-room",
                LatticeAnchor::new("362.4", None, None, None),
                "fdc-reclassify-tests",
                "minilm-v6",
            );
            let d = coord.capture(handle, frame, 1_700_000_000_100 + i)
                .expect("capture must succeed");
            subject_ids.push(d.id.clone());
        }
    }
    let store = registry.default.store.clone();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    // (1) Invariance — repeated dry runs with mode=all must produce identical
    //     structured data, including the capped 25-entry change list order.
    let first = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"mode": "all"}));
    assert!(is_success(&first), "first dry run must succeed, got: {first}");
    let first_d = data(&first).clone();
    assert_eq!(first_d["scanned"], serde_json::json!(30), "scanned must be 30, got: {first_d}");
    assert_eq!(first_d["candidates"], serde_json::json!(30),
        "all 30 drawers must be candidates with mode=all, got: {first_d}");
    assert_eq!(first_d["would_update"], serde_json::json!(30),
        "would_update must equal candidates on dry run, got: {first_d}");
    // 30 candidates with a 25-example cap: changes list must be capped, omitted must be 5.
    assert_eq!(
        first_d["changes"].as_array().map(|a| a.len()).unwrap_or(0),
        25,
        "changes must be capped at 25 entries, got: {first_d}"
    );
    assert_eq!(first_d["changes_omitted"], serde_json::json!(5),
        "changes_omitted must be 5 (30 candidates − 25 examples), got: {first_d}");

    for _ in 0..4 {
        let repeat = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"mode": "all"}));
        assert!(is_success(&repeat), "repeat dry run must succeed");
        let repeat_d = data(&repeat);
        assert_eq!(repeat_d["candidates"], first_d["candidates"],
            "candidate count must be deterministic across runs");
        assert_eq!(repeat_d["changes"], first_d["changes"],
            "changes list must be deterministic and stable across parallel runs");
        assert_eq!(repeat_d["changes_omitted"], first_d["changes_omitted"],
            "changes_omitted must be stable across runs");
    }

    // (2) Golden values — apply through the parallel path, then read back anchors.
    let applied = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({
        "apply": true, "mode": "all"
    }));
    assert!(is_success(&applied), "apply must succeed, got: {applied}");
    assert_eq!(data(&applied)["updated"], serde_json::json!(30),
        "all 30 must be updated on apply, got: {}", data(&applied));

    use locus_kit::drawer_store::DrawerStore;
    // Git-content drawers must have been reclassified to the "000" sentinel.
    for id in &sentinel_ids {
        let row = store.get_drawer(id).expect("get_drawer must succeed")
            .expect("drawer must exist");
        assert_eq!(row.udc_code, "000",
            "git-content drawer {id} must be reclassified to sentinel 000, got {}", row.udc_code);
    }
    // Biology-prose drawers must have been reclassified to a real subject code —
    // neither the sentinel "000" nor the stale seed code "362.4".
    for id in &subject_ids {
        let row = store.get_drawer(id).expect("get_drawer must succeed")
            .expect("drawer must exist");
        assert_ne!(row.udc_code, "000",
            "biology drawer {id} must NOT be reclassified to sentinel 000, got {}", row.udc_code);
        assert_ne!(row.udc_code, "362.4",
            "biology drawer {id} must NOT retain the stale seed code 362.4, got {}", row.udc_code);
    }
}
