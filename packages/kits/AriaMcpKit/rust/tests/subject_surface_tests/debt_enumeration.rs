//! Subject debt: `filter=missing_subject` lists exactly the subject-less rows,
//! id-only, and `set_subject` clears them.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{capture_without_subject, error_detail, error_path, is_success};

fn content_text(result: &serde_json::Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or("")
}

// ---------------------------------------------------------------------------
// 2 + 3. Debt enumeration and set_subject round-trip
// ---------------------------------------------------------------------------

#[test]
fn missing_subject_filter_lists_exactly_the_debt_rows_and_set_subject_clears_them() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // One drawer WITH a subject (through the boundary) …
    let filed = session.call(
        "moot_file_memory",
        &args!["content" => "Filed with a subject.",
               "subject" => "Row filed with a subject at capture.",
               "location" => "subject-tests"],
    )
    .expect("file_memory must succeed");
    assert!(is_success(&filed));

    // … and one WITHOUT (direct seam — the intake shape).
    let debt_id = capture_without_subject(&session, "Imported without a subject.", "subject-tests");
    session
        .coord
        .lock()
        .unwrap()
        .await_encode_drain(&session.default.handle)
        .expect("await_encode_drain must succeed");

    // The debt enumerator lists exactly the subject-less row, id-only.
    let listed = session.call(
        "moot_memory_list",
        &args!["wing" => locus_kit::default_wings::DEFAULT_WING_NAME,
               "filter" => "missing_subject"],
    )
    .expect("memory_list must succeed");
    let list_text = content_text(&listed);
    let listed_rows = listed["structuredContent"]["data"]["memories"]
        .as_array().expect("v2 list must return structured memories");
    assert_eq!(listed_rows.len(), 1, "exactly one debt row expected: {listed:?}");
    assert!(listed_rows.iter().any(|row| row["memory_id"] == debt_id));
    assert!(
        !list_text.contains("Imported without a subject"),
        "debt rows are id-only — no content preview: {list_text}"
    );

    // set_subject round-trip: backfill the debt row …
    let updated = session.call(
        "moot_update_memory",
        &args!["memory_id" => debt_id.as_str(),
               "mutation" => "set_subject",
               "subject" => "Imported row: subject backfilled interactively."],
    )
    .expect("setSubject must succeed");
    assert!(is_success(&updated), "got: {updated:?}");

    // … and the debt list is now empty.
    let relisted = session.call(
        "moot_memory_list",
        &args!["wing" => locus_kit::default_wings::DEFAULT_WING_NAME,
               "filter" => "missing_subject"],
    )
    .expect("memory_list must succeed");
    assert!(
        relisted["structuredContent"]["data"]["memories"]
            .as_array().is_some_and(Vec::is_empty),
        "debt must be cleared after set_subject: {relisted:?}"
    );
}

#[test]
fn set_subject_without_subject_arg_is_rejected() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "set_subject"],
    )
    .expect_err("setSubject without subject arg must be rejected");
    // The wording for a payload mutation without its field.
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
    assert_eq!(error_detail(&err), "mutation 'set_subject' requires 'subject'.", "got: {err:?}");
}
