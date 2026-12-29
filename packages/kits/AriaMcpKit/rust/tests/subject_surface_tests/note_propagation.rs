// codechi:test rit
//! Note propagation: `moot_update_memory` forwards the caller's note to the
//! audit row for every mutation, and `set_subject` keeps its custody actor.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{capture_without_subject, is_success};

// ---------------------------------------------------------------------------
// 4. Note propagation: the boundary must not discard the caller's audit
//    annotation. Both `coord.mutate` call sites forward it as the payload, and
//    the note reaches the audit row.
// ---------------------------------------------------------------------------

#[test]
fn update_memory_note_is_generic_not_set_subject_special_cased() {
    // Every mutation must forward its annotation, not only set_subject.
    // `contest` consumes the payload as its audit reason, so it proves an
    // ordinary bitmap mutation forwards the note too.
    //
    // (The other boundary call site, moot_confirm_memory, also forwards the
    // note, but BOTH ports' Confirm ARMS hardcode their reason and drop the
    // forwarded payload, so end-to-end confirm note delivery is not asserted
    // here.)
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "Row contested with a note.", "subject-tests");

    let contested = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(),
               "mutation" => "contest",
               "note" => "disputed by a later meeting recording"],
    )
    .expect("contest with note must succeed");
    assert!(is_success(&contested), "got: {contested:?}");

    let coord = session.coord.lock().unwrap();
    let estate = coord
        .estate_for(&session.default.handle)
        .expect("estate_for");
    let trail = estate.audit_trail(&id).expect("audit trail");
    assert!(
        trail
            .iter()
            .any(|e| e.reason.as_deref() == Some("disputed by a later meeting recording")),
        "the note must reach the contest audit row's reason; trail reasons: {:?}",
        trail.iter().map(|e| e.reason.clone()).collect::<Vec<_>>()
    );
}

#[test]
fn set_subject_preserves_custody_actor_verb_note_and_absent_note_reason() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let noted_id = capture_without_subject(&session, "Noted subject backfill.", "subject-tests");
    let plain_id = capture_without_subject(&session, "Plain subject backfill.", "subject-tests");

    for (id, subject, note) in [
        (noted_id.as_str(), "Noted subject.", Some("backfilled during custody verification")),
        (plain_id.as_str(), "Plain subject.", None),
    ] {
        let mut request = args![
            "memory_id" => id,
            "mutation" => "set_subject",
            "subject" => subject,
        ];
        if let Some(note) = note {
            request.insert("note".to_owned(), JsonValue::try_from(serde_json::json!(note)).unwrap());
        }
        let result = session.call("moot_update_memory", &request)
            .expect("selected-v2 set_subject must return a result");
        assert!(is_success(&result), "set_subject must succeed: {result:?}");
    }

    let coord = session.coord.lock().unwrap();
    let estate = coord.estate_for(&session.default.handle).unwrap();
    let noted: Vec<_> = estate.audit_trail(&noted_id).unwrap().into_iter()
        .filter(|event| event.verb == "setSubject").collect();
    assert_eq!(noted.len(), 1, "exactly one setSubject custody event is required");
    assert_eq!(noted[0].actor, "estate", "selected-v2 custody actor must remain stable");
    assert_eq!(noted[0].reason.as_deref(), Some("backfilled during custody verification"));

    let plain: Vec<_> = estate.audit_trail(&plain_id).unwrap().into_iter()
        .filter(|event| event.verb == "setSubject").collect();
    assert_eq!(plain.len(), 1, "an absent note still seals exactly one custody event");
    assert_eq!(plain[0].actor, "estate", "selected-v2 custody actor must remain stable");
    assert_eq!(plain[0].reason, None, "an omitted note must remain an absent audit reason");
}
