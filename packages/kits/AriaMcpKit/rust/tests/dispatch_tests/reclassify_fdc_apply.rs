// codechi:test rit
//! moot_reclassify_fdc apply: facet retention, audit reason, and parallel classify determinism.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, seed_memory_with_anchor, selected_data, session_stored_drawer, session_stored_fdc_code};
use super::support::{content_text, seed_memory_with_full_anchor};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// Apply repairs only the primary udc_code/wikidata_qid and carries udc_facets
// and wikidata_qids_secondary forward unchanged: the replacement anchor must
// keep them, or enrichment metadata is wiped.
#[test]
fn moot_reclassify_fdc_apply_retains_facets_and_secondary_qids() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_memory_with_full_anchor(
        &registry,
        "git update-index --refresh && rm .git/index.lock",
        "362.4",
        Some("Q12131"),
        Some("004, 621"),
        Some("Q999, Q1000"),
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true],
    )
    .expect("moot_reclassify_fdc apply must dispatch");

    assert!(is_success(&result), "apply should succeed; got: {result:?}");
    let text = content_text(&result);
    assert!(text.starts_with("fdc_reclassify complete.\n"), "got: {text}");
    assert!(text.contains("updated: 1"), "got: {text}");

    let drawer = session_stored_drawer(&session, &id);
    assert_eq!(drawer.udc_code, "000", "primary udc_code must be repaired");
    assert_eq!(
        drawer.udc_facets.as_deref(),
        Some("004, 621"),
        "udc_facets must be carried forward unchanged"
    );
    assert_eq!(
        drawer.wikidata_qids_secondary.as_deref(),
        Some("Q999, Q1000"),
        "wikidata_qids_secondary must be carried forward unchanged"
    );
}

// Apply attributes the audit event to the running server identity with the
// tool's own reason string. The generic `coord.reanchor` attribution
// ("reanchored via Estate.reanchor", stamped with the estate owner) cannot
// carry a caller-supplied changed_by/reason, so it is not used here.
#[test]
fn moot_reclassify_fdc_apply_audit_event_carries_tool_reason() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_memory_with_anchor(
        &registry,
        "git update-index --refresh && rm .git/index.lock",
        "362.4",
        Some("Q12131"),
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true],
    )
    .expect("moot_reclassify_fdc apply must dispatch");
    assert!(is_success(&result), "apply should succeed; got: {result:?}");

    let events = session
        .default
        .store
        .audit_events_for_row(&id)
        .expect("audit_events_for_row must succeed");
    let reanchor_event = events
        .iter()
        .find(|e| e.reason.as_deref() == Some("FDC reclassified via moot_reclassify_fdc"))
        .expect("reclassify apply must append an audit event with the tool reason");
    assert_eq!(
        reanchor_event.actor, "mootx01",
        "audit event must attribute the repair to the running server identity, got: {}",
        reanchor_event.actor
    );
    assert!(
        events
            .iter()
            .all(|e| e.reason.as_deref() != Some("reanchored via Estate.reanchor")),
        "reclassify apply must not fall back to the generic reanchor reason"
    );
}

// The classify pass runs across all cores while the audited write stays serial
// and in scan order. Byte-identical proof for
// "parallelize a deterministic pure classify + apply in a fixed order":
//
//  (1) Invariance — repeated dry-runs over the same estate must produce
//      byte-identical output. The batch is heterogeneous (two distinct
//      classify outcomes) and large enough to OVERFLOW the 25-entry change
//      list, so the ORDER of the emitted list is observable; a racing write or
//      an order-dependent classify would perturb the list order or the counters
//      across runs. Dry-run does not mutate, so identical inputs must give
//      identical output every time.
//
//  (2) Golden values — a fresh estate applied through the parallel path must
//      store the same anchor each content classifies to serially: the
//      git-command drawers resolve to the `000` sentinel and the biology-prose
//      drawers resolve to a real subject code (neither the sentinel nor the
//      stale `362.4`).
#[test]
fn moot_reclassify_fdc_parallel_classify_is_deterministic_and_matches_serial_anchors() {
    let registry = EstateRegistry::new_inmemory_bare();

    // 20 drawers that classify to the `000` sentinel and 10 that classify to a
    // real subject code — a heterogeneous classify workload that saturates the
    // worker pool. All carry a stale `362.4` anchor, so mode=all makes every one
    // a candidate change (30 candidates > the 25-example cap ⇒ list order is
    // exercised).
    let mut sentinel_ids = Vec::new();
    let mut subject_ids = Vec::new();
    for _ in 0..20 {
        sentinel_ids.push(seed_memory_with_anchor(
            &registry,
            "git update-index --refresh && rm .git/index.lock",
            "362.4",
            Some("Q12131"),
        ));
    }
    for _ in 0..10 {
        subject_ids.push(seed_memory_with_anchor(
            &registry,
            "Biology is the scientific study of life and living organisms \
             including their physical structure chemical processes molecular \
             interactions physiological mechanisms and evolution",
            "362.4",
            None,
        ));
    }
    let session = SelectedV2Session::new(registry);

    let dry_run_all = || {
        let result = session.call(
            "moot_reclassify_fdc",
            &args!["mode" => "all"],
        )
        .expect("moot_reclassify_fdc dry-run must dispatch");
        assert!(is_success(&result), "dry-run should succeed; got: {result:?}");
        selected_data(&result).clone()
    };

    // (1) Invariance across repeated parallel runs.
    let first = dry_run_all();
    assert_eq!(first["scanned"], 30);
    assert_eq!(first["candidates"], 30);
    assert_eq!(first["would_update"], 30);
    assert_eq!(first["changes"].as_array().map(Vec::len), Some(25));
    assert_eq!(first["changes_omitted"], 5); // 30 − 25 examples
    for _ in 0..4 {
        assert_eq!(dry_run_all(), first, "repeated parallel dry-runs must be byte-identical");
    }

    // (2) Golden values — apply through the parallel path, then read back.
    let applied = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true, "mode" => "all"],
    )
    .expect("moot_reclassify_fdc apply must dispatch");
    assert_eq!(selected_data(&applied)["updated"], 30);
    for id in &sentinel_ids {
        assert_eq!(session_stored_fdc_code(&session, id), "000");
    }
    for id in &subject_ids {
        let code = session_stored_fdc_code(&session, id);
        assert_ne!(code, "000", "biology prose must classify to a real subject code");
        assert_ne!(code, "362.4", "the stale anchor must have been replaced");
    }
}
