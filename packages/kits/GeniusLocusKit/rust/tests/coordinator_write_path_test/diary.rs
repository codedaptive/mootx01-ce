// codechi:test zit
// add_diary_entry and diary_entries: fields, distinct ids, the empty model
// substitution, the wing convention, per-agent filtering, the last_n cap, and
// the unknown-handle refusals.

use genius_locus_kit::{EstateCoordinator, VerbDispatchError};

use super::support::{open_one, unregistered_handle, NOW};

// MARK: - add_diary_entry

/// A newly added diary entry is returned by diary_entries.
#[test]
fn add_diary_entry_appears_in_diary_entries() {
    let (coord, handle) = open_one();
    let entry = coord
        .add_diary_entry(&handle, "skippy", "session note", "s1", "model-v1", NOW)
        .expect("add");
    assert!(!entry.id.is_empty());
    assert_eq!(entry.agent_name, "skippy");
    assert_eq!(entry.entry, "session note");
    assert_eq!(entry.topic, "s1");
    assert_eq!(entry.wing, "wing_skippy");
    assert_eq!(entry.room, "diary");
    assert_eq!(entry.filed_at, NOW);
    assert_eq!(entry.embedding_model_id, "model-v1");

    let entries = coord
        .diary_entries(&handle, "skippy", 10)
        .expect("diary_entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, entry.id);
}

/// Each add_diary_entry call allocates a distinct UUID.
#[test]
fn add_diary_entry_ids_are_unique() {
    let (coord, handle) = open_one();
    let e1 = coord
        .add_diary_entry(&handle, "skippy", "note A", "gen", "m", NOW)
        .expect("add 1");
    let e2 = coord
        .add_diary_entry(&handle, "skippy", "note B", "gen", "m", NOW)
        .expect("add 2");
    assert_ne!(e1.id, e2.id);
}

/// add_diary_entry substitutes "no-embedding" when embedding_model_id is empty.
/// Mirrors Swift DreamingWrites.addDiaryEntry guard.
#[test]
fn add_diary_entry_empty_model_id_substituted() {
    let (coord, handle) = open_one();
    let entry = coord
        .add_diary_entry(&handle, "skippy", "note", "gen", "", NOW)
        .expect("add");
    assert_eq!(
        entry.embedding_model_id, "no-embedding",
        "empty embedding_model_id must be substituted with 'no-embedding'"
    );
}

/// wing convention: add_diary_entry sets wing = "wing_<agent_name>".
#[test]
fn add_diary_entry_wing_convention() {
    let (coord, handle) = open_one();
    let entry = coord
        .add_diary_entry(&handle, "bilby", "note", "gen", "m", NOW)
        .expect("add");
    assert_eq!(entry.wing, "wing_bilby");
    assert_eq!(entry.room, "diary");
}

/// add_diary_entry on an unknown handle returns EstateNotOpen.
#[test]
fn add_diary_entry_unknown_handle_returns_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord
        .add_diary_entry(&bad_handle, "skippy", "note", "", "", NOW)
        .unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "got {err:?}"
    );
}

// MARK: - diary_entries

/// diary_entries returns only entries for the requested agent.
#[test]
fn diary_entries_filtered_by_agent_name() {
    let (coord, handle) = open_one();
    coord
        .add_diary_entry(&handle, "skippy", "note A", "gen", "m", NOW)
        .expect("add skippy");
    coord
        .add_diary_entry(&handle, "bilby", "note B", "gen", "m", NOW)
        .expect("add bilby");

    let skippy_entries = coord.diary_entries(&handle, "skippy", 10).expect("skippy");
    let bilby_entries = coord.diary_entries(&handle, "bilby", 10).expect("bilby");
    assert_eq!(skippy_entries.len(), 1);
    assert_eq!(bilby_entries.len(), 1);
    assert_eq!(skippy_entries[0].agent_name, "skippy");
    assert_eq!(bilby_entries[0].agent_name, "bilby");
}

/// diary_entries respects last_n limit.
#[test]
fn diary_entries_last_n_limit() {
    let (coord, handle) = open_one();
    for i in 0..5 {
        coord
            .add_diary_entry(&handle, "skippy", &format!("note {i}"), "gen", "m", NOW + i as i64)
            .expect("add");
    }
    let entries = coord.diary_entries(&handle, "skippy", 3).expect("diary");
    assert_eq!(entries.len(), 3, "last_n = 3 must cap the result set");
}

/// diary_entries on an unknown handle returns EstateNotOpen.
#[test]
fn diary_entries_unknown_handle_returns_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord
        .diary_entries(&bad_handle, "skippy", 10)
        .unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "got {err:?}"
    );
}
