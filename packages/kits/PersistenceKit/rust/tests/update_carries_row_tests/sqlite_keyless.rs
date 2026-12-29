// codechi:test zit

use crate::common::uncached_sqlite_storage;
use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, StorageEvent,
    TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use super::support::*;
use super::support_tables::*;

#[test]
fn sqlite_keyless_row_id_update_carries_full_row() {
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    open_with(storage, vec![keyless_table()]);
    let row_id = Uuid::new_v4();
    storage.row_store().insert(KEYLESS, keyless_row(row_id, "a", "x")).expect("seed the row");
    let rx = observe(storage, KEYLESS);
    let by_name = eq(KEYLESS, "name", text("a"));
    storage.row_store().update(KEYLESS, set_v("y"), &by_name).expect("update the row");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(row_id), "the change is keyed by row_id");
    let row = read_one(storage, KEYLESS, &by_name);
    assert_eq!(changes[0].values.as_ref(), Some(&row), "the change carries the full row");
}

#[test]
fn sqlite_shared_row_id_rows_carry_the_same_post_update_row() {
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    open_with(storage, vec![keyless_table()]);
    let row_id = Uuid::new_v4();
    for _ in 0..2 {
        storage.row_store().insert(KEYLESS, keyless_row(row_id, "a", "x")).expect("seed a row");
    }
    let rx = observe(storage, KEYLESS);
    let count = storage
        .row_store()
        .update(KEYLESS, set_v("y"), &eq(KEYLESS, "name", text("a")))
        .expect("update both rows");
    assert_eq!(count, 2, "the update matches both rows");

    let rows = read_all(storage, KEYLESS);
    assert_eq!(rows.len(), 2, "both rows remain");
    assert_eq!(rows[0], rows[1], "the two rows read back identical");
    let changes = changes_after(&rx, 2);
    assert_eq!(changes.len(), 2, "one change per row, got {changes:?}");
    for change in &changes {
        assert_eq!(change.row_key, Some(row_id), "each change is keyed by the shared row_id");
        assert_eq!(change.values.as_ref(), Some(&rows[0]), "each change carries the post-update row");
    }
}

#[test]
fn sqlite_differently_cased_set_name_carries_row() {
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    open_with(storage, vec![notes_table()]);
    let id = Uuid::new_v4();
    storage.row_store().insert(NOTES, note(id, "g", "a", "old", 1)).expect("seed the row");
    let rx = observe(storage, NOTES);
    let by_id = eq(NOTES, "id", TypedValue::Uuid(id));
    let count = storage
        .row_store()
        .update(NOTES, BTreeMap::from([("BODY".to_string(), text("new"))]), &by_id)
        .expect("update through the upper-case name");
    assert_eq!(count, 1, "the update matches the one row");

    let row = read_one(storage, NOTES, &by_id);
    assert_eq!(row.get("body"), Some(&text("new")), "SQLite wrote the physical body column");
    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(id), "the change names the row");
    assert_eq!(changes[0].values.as_ref(), Some(&row), "the change carries the post-update row");
}

#[test]
fn sqlite_undecodable_written_value_carries_nil_values() {
    const REFS: &str = "refs";
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    let table = TableDeclaration::new(
        REFS,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::uuid("ref_id")],
        vec!["id".to_string()],
    );
    open_with(storage, vec![table]);
    let id = Uuid::new_v4();
    let seed = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("ref_id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
    ]);
    storage.row_store().insert(REFS, seed).expect("seed the row");
    let rx = observe(storage, REFS);
    let count = storage
        .row_store()
        .update(
            REFS,
            BTreeMap::from([("ref_id".to_string(), text("not-a-uuid"))]),
            &eq(REFS, "id", TypedValue::Uuid(id)),
        )
        .expect("the write applies and succeeds");
    assert_eq!(count, 1, "the update counts its row");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(id), "the change names the row");
    assert_eq!(changes[0].values, None, "an undecodable post-update row carries no values");
}
