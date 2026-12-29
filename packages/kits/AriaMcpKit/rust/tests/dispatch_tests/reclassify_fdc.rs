// codechi:test rit
//! moot_reclassify_fdc modes (all, suspect-only, limited and conservative apply) and
//! estate_status FDC-floor reporting.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, seed_memory_with_anchor, selected_data, session_fdc_floor, session_stored_drawer, session_stored_fdc_code, FDC_FLOOR_KEY};
use super::support::seed_code_memory_with_anchor;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// 1c. FDC maintenance repair/reset tool
// ---------------------------------------------------------------------------

#[test]
fn moot_reclassify_fdc_all_mode_uses_content_kind_and_adds_language_qid() {
    let registry = EstateRegistry::new_inmemory_bare();
    let short_id = seed_code_memory_with_anchor(&registry, "x += 1", "362.4");
    let swift_id = seed_code_memory_with_anchor(
        &registry,
        "import Foundation\npublic struct User { public let name: String }",
        "005",
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true, "mode" => "all"],
    ).expect("moot_reclassify_fdc must dispatch");
    assert_eq!(selected_data(&result)["updated"], 2);

    let short = session_stored_drawer(&session, &short_id);
    assert_eq!(short.udc_code, "005");
    assert_eq!(short.wikidata_qid, None);
    let swift = session_stored_drawer(&session, &swift_id);
    assert_eq!(swift.udc_code, "005");
    assert_eq!(swift.wikidata_qid.as_deref(), Some("Q17118377"));
}

#[test]
fn moot_reclassify_fdc_suspect_only_adds_qid_when_code_is_unchanged() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = seed_code_memory_with_anchor(
        &registry,
        "import Foundation\npublic struct User { public let name: String }",
        "005",
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true],
    ).expect("moot_reclassify_fdc must dispatch");
    let data = selected_data(&result);
    assert_eq!(data["mode"], "suspectOnly");
    assert_eq!(data["updated"], 1);
    assert_eq!(
        session_stored_drawer(&session, &id).wikidata_qid.as_deref(),
        Some("Q17118377")
    );
    assert_eq!(session_fdc_floor(&session), None);
}

#[test]
fn moot_reclassify_fdc_apply_repairs_false_positive_to_unclassified() {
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
        &args!["apply" => true, "mode" => "all"],
    )
    .expect("moot_reclassify_fdc apply must dispatch");

    assert!(is_success(&result), "apply should succeed; got: {result:?}");
    let data = selected_data(&result);
    assert!(data.get("applied").is_none());
    assert!(data["fdc_data_version"].as_str().is_some_and(|version| !version.is_empty()));
    assert_eq!(data["floor_stamp"], "stamped");
    assert_eq!(data["updated"], 1);
    assert_eq!(session_stored_fdc_code(&session, &id), "000");
    assert_eq!(
        session_fdc_floor(&session),
        Some(lattice_lib::Fdc::recalculation_version()),
        "full apply must stamp the composite estate FDC floor"
    );
    let status = session.call(
        "moot_estate_status",
        &args![],
    )
    .expect("estate status must dispatch");
    assert_eq!(selected_data(&status)["fdc_recalculation"], "current");
}

#[test]
fn moot_reclassify_fdc_suspect_only_skips_broad_code_change_until_all_mode() {
    let registry = EstateRegistry::new_inmemory_bare();
    seed_memory_with_anchor(
        &registry,
        "Biology is the scientific study of life and living organisms \
         including their physical structure chemical processes molecular \
         interactions physiological mechanisms and evolution",
        "362.4",
        None,
    );
    let session = SelectedV2Session::new(registry);

    let conservative = session.call(
        "moot_reclassify_fdc",
        &args![],
    )
    .expect("moot_reclassify_fdc conservative dry-run must dispatch");
    let conservative_data = selected_data(&conservative);
    assert_eq!(conservative_data["candidates"], 0);
    assert_eq!(conservative_data["skipped_non_candidate_changes"], 1);
    assert_eq!(conservative_data["mode"], "suspectOnly");

    let all_mode = session.call(
        "moot_reclassify_fdc",
        &args!["mode" => "all"],
    )
    .expect("moot_reclassify_fdc all-mode dry-run must dispatch");
    let all_data = selected_data(&all_mode);
    assert!(all_data.get("mode").is_none());
    assert_eq!(all_data["candidates"], 1);
    assert_eq!(all_data["would_update"], 1);
    assert_eq!(session_fdc_floor(&session), None, "dry-run mode=all must not stamp");
}

#[test]
fn moot_reclassify_fdc_apply_limited_run_does_not_stamp_floor() {
    let registry = EstateRegistry::new_inmemory_bare();
    seed_memory_with_anchor(
        &registry,
        "git update-index --refresh && rm .git/index.lock",
        "362.4",
        Some("Q12131"),
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true, "mode" => "all", "limit" => 1],
    )
    .expect("moot_reclassify_fdc limited apply must dispatch");

    assert!(is_success(&result), "apply should succeed; got: {result:?}");
    assert_eq!(
        selected_data(&result)["floor_stamp"],
        "skipped: limited run cannot update estate-wide floor"
    );
    assert_eq!(session_fdc_floor(&session), None, "limited apply must not stamp estate FDC floor");
}

#[test]
fn moot_reclassify_fdc_conservative_apply_does_not_stamp_floor() {
    let registry = EstateRegistry::new_inmemory_bare();
    seed_memory_with_anchor(
        &registry,
        "Biology is the scientific study of life and living organisms including evolution",
        "362.4",
        None,
    );
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_reclassify_fdc",
        &args!["apply" => true],
    )
    .expect("moot_reclassify_fdc conservative apply must dispatch");

    assert!(is_success(&result), "apply should succeed; got: {result:?}");
    let data = selected_data(&result);
    assert_eq!(data["skipped_non_candidate_changes"], 1);
    assert_eq!(
        data["floor_stamp"],
        "skipped: mode=all is required for an estate-wide floor"
    );
    assert_eq!(session_fdc_floor(&session), None, "conservative apply must not stamp the floor");
}

#[test]
fn estate_status_distinguishes_missing_and_stale_fdc_floors() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let missing = session.call(
        "moot_estate_status",
        &args![],
    )
    .expect("estate status must dispatch");
    assert_eq!(selected_data(&missing)["fdc_recalculation"], "missing");

    session
        .default
        .store
        .set_meta(FDC_FLOOR_KEY, "classifier:old|frame:old|lexicon:old|signatures:old")
        .expect("stale FDC floor write must succeed");
    let stale = session.call(
        "moot_estate_status",
        &args![],
    )
    .expect("estate status must dispatch");
    assert_eq!(selected_data(&stale)["fdc_recalculation"], "stale");
}
