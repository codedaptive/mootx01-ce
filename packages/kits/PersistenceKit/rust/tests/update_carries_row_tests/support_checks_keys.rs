//! Key checks shared by both backends: primary-key rewrite, text primary-key update and rewrite.

use persistence_kit::{deterministic_row_key, Storage, StorageEvent, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::*;
use super::support_tables::*;

/// An update that rewrites the primary key announces the post-update key and
/// carries the post-update row.
pub(super) fn check_update_rewriting_primary_key(storage: &dyn Storage, path: Path) {
    open_with(storage, vec![notes_table()]);
    let before = Uuid::new_v4();
    let after = Uuid::new_v4();
    storage.row_store().insert(NOTES, note(before, "g", "a", "body", 1)).expect("seed the row");
    let rx = observe(storage, NOTES);
    let count = in_path(storage, path, |rows| {
        rows.update(
            NOTES,
            BTreeMap::from([("id".to_string(), TypedValue::Uuid(after))]),
            &eq(NOTES, "id", TypedValue::Uuid(before)),
        )
    })
    .expect("rewrite the key");
    assert_eq!(count, 1, "the update matches the one row");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(after), "the change names the post-update key");
    let row = read_one(storage, NOTES, &eq(NOTES, "id", TypedValue::Uuid(after)));
    assert_eq!(changes[0].values.as_ref(), Some(&row), "the change carries the post-update row");
}

/// A TEXT primary key: insert, update and delete of one row share one key, the
/// update's change carries the post-update row.
pub(super) fn check_text_primary_key_update(storage: &dyn Storage) {
    open_with(storage, vec![slugs_table()]);
    let rx = observe(storage, SLUGS);
    let handle = storage.row_store().insert(SLUGS, slug_row("alpha", "old")).expect("insert");
    let by_slug = eq(SLUGS, "slug", text("alpha"));
    let count = storage
        .row_store()
        .update(SLUGS, set_body(text("new")), &by_slug)
        .expect("update the row");
    assert_eq!(count, 1, "the update matches the one row");
    let row = read_one(storage, SLUGS, &by_slug);
    storage.row_store().delete(SLUGS, &by_slug).expect("delete the row");

    let changes = changes_after(&rx, 3);
    let events: Vec<(StorageEvent, Option<Uuid>)> =
        changes.iter().map(|change| (change.event, change.row_key)).collect();
    assert_eq!(
        events,
        vec![
            (StorageEvent::Insert, Some(handle.key)),
            (StorageEvent::Update, Some(handle.key)),
            (StorageEvent::Delete, Some(handle.key)),
        ],
        "insert, update and delete of one TEXT-keyed row share the insert's key"
    );
    assert_eq!(changes[1].values.as_ref(), Some(&row), "the update carries the post-update row");
}

pub(super) fn check_text_primary_key_rewrite(storage: &dyn Storage) {
    open_with(storage, vec![slugs_table()]);
    let rx = observe(storage, SLUGS);
    let handle = storage.row_store().insert(SLUGS, slug_row("alpha", "old")).expect("insert");
    let count = storage
        .row_store()
        .update(
            SLUGS,
            BTreeMap::from([("slug".to_string(), text("beta"))]),
            &eq(SLUGS, "slug", text("alpha")),
        )
        .expect("rewrite the key");
    assert_eq!(count, 1, "the update matches the one row");
    let by_beta = eq(SLUGS, "slug", text("beta"));
    let row = read_one(storage, SLUGS, &by_beta);
    storage.row_store().delete(SLUGS, &by_beta).expect("delete the row");

    let changes = changes_after(&rx, 3);
    let events: Vec<(StorageEvent, Option<Uuid>)> =
        changes.iter().map(|change| (change.event, change.row_key)).collect();
    let rewritten = deterministic_row_key("beta");
    assert_eq!(handle.key, deterministic_row_key("alpha"), "the insert keys by its text");
    assert_eq!(
        events,
        vec![
            (StorageEvent::Insert, Some(handle.key)),
            (StorageEvent::Update, Some(rewritten)),
            (StorageEvent::Delete, Some(rewritten)),
        ],
        "the rewrite announces the post-update key the delete announces"
    );
    assert_eq!(changes[1].values.as_ref(), Some(&row), "the update carries the post-update row");
}
