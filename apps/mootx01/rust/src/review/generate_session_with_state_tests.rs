// codechi:test rit
use std::collections::BTreeSet;

use crate::review::{generate_session, generate_session_with_state, DrawerInput, ReviewKind};
use serde_json::json;

const NOW: &str = "2026-08-23T09:00:00.000Z";
const ACTION_ID: &str = "0b8e8a53-20a9-550c-91fd-93c21f300c34";

fn vector_drawer() -> DrawerInput {
    DrawerInput {
        id: "d1000000-0000-0000-0000-000000000001".into(),
        subject: Some("Community release".into()),
        content: "Confirm the community daemon contract lane before the release cut.".into(),
        filed_at: "2026-08-23T08:00:00.000Z".into(),
        tombstoned_at: None,
        added_by: None,
    }
}

fn duplicate_drawer(id: &str, filed_at: &str) -> DrawerInput {
    DrawerInput {
        id: id.into(),
        subject: Some("Shared subject".into()),
        content: "Record content".into(),
        filed_at: filed_at.into(),
        tombstoned_at: None,
        added_by: None,
    }
}

#[test]
fn b1_r6_reversal_available_true_after_apply_false_at_generation() {
    let drawers = [vector_drawer()];
    let empty = BTreeSet::new();
    let applied = BTreeSet::from([ACTION_ID.to_string()]);
    let unrelated = BTreeSet::from(["ffffffff-ffff-5fff-bfff-ffffffffffff".to_string()]);

    for (applied_ids, reversed_ids, available) in [
        (&empty, &empty, false),
        (&applied, &empty, true),
        (&applied, &applied, false),
        (&empty, &applied, false),
        (&unrelated, &empty, false),
    ] {
        let session = generate_session_with_state(
            ReviewKind::Morning,
            &drawers,
            NOW,
            applied_ids,
            reversed_ids,
            json!({"state": "inProgress"}),
        );
        assert_eq!(session["actions"].as_array().unwrap().len(), 1);
        assert_eq!(session["actions"][0]["id"], ACTION_ID);
        assert_eq!(session["actions"][0]["reversalAvailable"], available);
    }
}

#[test]
fn completion_status_passes_through_with_state() {
    let drawers = [vector_drawer()];
    let empty = BTreeSet::new();
    for status in [
        json!({"state": "notStarted"}),
        json!({"state": "inProgress"}),
        json!({"state": "completed", "receipt": {"id": "receipt-1", "count": 2}}),
    ] {
        let session = generate_session_with_state(
            ReviewKind::Morning,
            &drawers,
            NOW,
            &empty,
            &empty,
            status.clone(),
        );
        assert_eq!(session["completionStatus"], status);
    }
}

#[test]
fn with_state_and_plain_generation_agree_when_empty() {
    let drawers = [
        vector_drawer(),
        duplicate_drawer("d2000000-0000-0000-0000-000000000002", "2026-08-23T08:30:00.000Z"),
        duplicate_drawer("d3000000-0000-0000-0000-000000000003", "2026-08-23T08:30:00.000Z"),
    ];
    let empty = BTreeSet::new();
    for kind in [ReviewKind::Morning, ReviewKind::EndOfDay, ReviewKind::Weekly] {
        assert_eq!(
            generate_session(kind, &drawers, NOW),
            generate_session_with_state(kind, &drawers, NOW, &empty, &empty, json!({"state": "inProgress"})),
        );
    }
}

#[test]
fn duplicate_record_ids_are_lowercased_uuids() {
    let drawers = [
        duplicate_drawer("BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB", "2026-08-23T08:00:00.000Z"),
        duplicate_drawer("AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA", "2026-08-23T08:00:00.000Z"),
    ];
    let session = generate_session(ReviewKind::Morning, &drawers, NOW);
    assert_eq!(session["duplicateGroups"].as_array().unwrap().len(), 1);
    assert_eq!(session["duplicateGroups"][0]["recordIDs"], json!([
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
        "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"
    ]));
}

#[test]
fn duplicate_record_ids_drop_non_uuid_ids() {
    let drawers = [
        duplicate_drawer("AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA", "2026-08-23T07:00:00.000Z"),
        duplicate_drawer("not-a-uuid", "2026-08-23T09:00:00.000Z"),
        duplicate_drawer("BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB", "2026-08-23T08:00:00.000Z"),
    ];
    let session = generate_session(ReviewKind::Morning, &drawers, NOW);
    assert_eq!(session["duplicateGroups"].as_array().unwrap().len(), 1);
    assert_eq!(session["duplicateGroups"][0]["recordIDs"], json!([
        "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
        "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"
    ]));
}

fn content_drawer(id: &str, subject: &str, content: &str) -> DrawerInput {
    DrawerInput {
        id: id.into(),
        subject: Some(subject.into()),
        content: content.into(),
        filed_at: "2026-08-23T08:00:00.000Z".into(),
        tombstoned_at: None,
        added_by: None,
    }
}

/// Swift keys content groups on `trimmingCharacters(in: .whitespaces)`, which
/// trims spaces and tabs but keeps newlines.
#[test]
fn content_group_trims_spaces_but_not_newlines() {
    let groups = |tail: &str| {
        let drawers = [
            content_drawer("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa", "Alpha", "Same body"),
            content_drawer("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb", "Beta", &format!("Same body{tail}")),
        ];
        generate_session(ReviewKind::Morning, &drawers, NOW)["duplicateGroups"].as_array().unwrap().len()
    };
    assert_eq!(groups("\n"), 0);
    assert_eq!(groups(" "), 1);
}
