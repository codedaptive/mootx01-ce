//! Row checks shared by both backends: the post-update row, no-match, failure, rollback, changed columns.

use persistence_kit::{
    IsolationLevel, Storage, StorageEvent, StorageResult, StorageTransaction, TypedValue,
};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use super::support::*;
use super::support_tables::*;

// ── Checks shared by both backends ───────────────────────────────────────

/// A multi-row update emits one change per matched row, keyed by that row, whose
/// `values` equal that row as the backend reads it after the update.
pub(super) fn check_update_carries_post_update_row_per_row(storage: &dyn Storage, path: Path) {
    let ids = seed_notes(storage);
    let rx = observe(storage, NOTES);
    let count = in_path(storage, path, |rows| {
        rows.update(NOTES, set_body(text("new")), &eq(NOTES, "grp", text("g")))
    })
    .expect("update group g");
    assert_eq!(count, 3, "the update matches the three rows of group g");

    let changes = changes_after(&rx, 3);
    assert_eq!(changes.len(), 3, "one change per matched row, got {changes:?}");
    let after = read_notes_by_id(storage);
    let mut keys = Vec::new();
    for change in &changes {
        assert_eq!(change.event, StorageEvent::Update, "each change is an update");
        let key = change.row_key.expect("an update names its row");
        assert_eq!(
            change.values.as_ref(),
            after.get(&key),
            "the change keyed {key} carries that row's post-update values"
        );
        keys.push(key);
    }
    keys.sort();
    let mut expected = ids;
    expected.sort();
    assert_eq!(keys, expected, "the changes are keyed by the matched rows");
}

pub(super) fn check_update_matching_no_row_emits_no_change(storage: &dyn Storage) {
    seed_notes(storage);
    let rx = observe(storage, NOTES);
    let count = storage
        .row_store()
        .update(NOTES, set_body(text("new")), &eq(NOTES, "grp", text("nobody")))
        .expect("an update matching nothing succeeds");
    assert_eq!(count, 0, "no row matches");
    assert!(changes_after(&rx, 0).is_empty(), "an update matching no row emits no change");
}

/// A NOT NULL violation fails the write, and the failed write emits nothing.
pub(super) fn check_failed_update_emits_no_change(storage: &dyn Storage) {
    seed_notes(storage);
    let rx = observe(storage, NOTES);
    let outcome =
        storage.row_store().update(NOTES, set_body(TypedValue::Null), &eq(NOTES, "grp", text("g")));
    assert!(outcome.is_err(), "writing NULL into NOT NULL body fails, got {outcome:?}");
    assert!(changes_after(&rx, 0).is_empty(), "a failed update emits no change");
}

pub(super) fn check_rolled_back_update_emits_no_change(storage: &dyn Storage) {
    seed_notes(storage);
    let rx = observe(storage, NOTES);
    let outcome = storage.transaction(
        IsolationLevel::ReadCommitted,
        &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
            tx.row_store().update(NOTES, set_body(text("new")), &eq(NOTES, "grp", text("g")))?;
            Err(forced_rollback())
        },
    );
    assert!(outcome.is_err(), "the block error rolls the transaction back");
    assert!(changes_after(&rx, 0).is_empty(), "a rolled-back update emits no change");
}

/// A same-value SET column; `expected` is the change's `changed_columns`.
pub(super) fn check_update_changed_columns(storage: &dyn Storage, expected: Option<HashSet<String>>) {
    open_with(storage, vec![notes_table()]);
    let id = Uuid::new_v4();
    storage.row_store().insert(NOTES, note(id, "g", "a", "old", 1)).expect("seed the row");
    let rx = observe(storage, NOTES);
    let by_id = eq(NOTES, "id", TypedValue::Uuid(id));
    let set = BTreeMap::from([
        ("body".to_string(), text("new")),
        ("tag".to_string(), text("a")),
    ]);
    storage.row_store().update(NOTES, set, &by_id).expect("update the row");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    let row = read_one(storage, NOTES, &by_id);
    assert_eq!(changes[0].values.as_ref(), Some(&row), "the change carries the post-update row");
    assert_eq!(changes[0].changed_columns, expected, "changed_columns");
}
