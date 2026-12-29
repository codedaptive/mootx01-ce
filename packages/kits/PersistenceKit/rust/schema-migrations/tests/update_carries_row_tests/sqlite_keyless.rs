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
fn sqlite_rowid_alias_write_carries_nil_values() {
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    let creates_t = SchemaDeclaration::new(KIT, 1, vec![]).with_migrations(vec![Migration {
        from_version: 0,
        to_version: 1,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some("CREATE TABLE t(id INTEGER PRIMARY KEY, row_id TEXT, v TEXT)".to_string()),
            postgresql: None,
        }],
    }]);
    storage.open(&SchemaDeclaration::new(KIT, 0, vec![])).unwrap();
    crate::admitted::sqlite(&scratched, &creates_t).expect("the custom hop creates t");
    let row_id = Uuid::new_v4();
    storage
        .row_store()
        .insert("t", BTreeMap::from([("row_id".to_string(), text(&row_id.to_string())), ("v".to_string(), text("x"))]))
        .expect("seed the row");
    let rx = observe(storage, "t");
    let by_v = eq("t", "v", text("x"));
    let count = storage
        .row_store()
        .update("t", BTreeMap::from([("rowid".to_string(), TypedValue::Int(9))]), &by_v)
        .expect("SET rowid applies");
    assert_eq!(count, 1, "the update matches the one row");
    assert_eq!(read_one(storage, "t", &by_v).get("id"), Some(&TypedValue::Int(9)), "rowid wrote id");

    let changes = changes_after(&rx, 1);
    assert_eq!(changes.len(), 1, "one change, got {changes:?}");
    assert_eq!(changes[0].row_key, Some(row_id), "the change is keyed by row_id");
    assert_eq!(changes[0].values, None, "an uncertain pairing carries no values");
}

#[test]
fn sqlite_update_suppressed_by_trigger_still_emits_with_nil_values() {
    let scratched = uncached_sqlite_storage!();
    let storage: &dyn Storage = &*scratched;
    open_with(storage, vec![notes_table()]);
    let suppress = SchemaDeclaration::new(KIT, 2, vec![notes_table()]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(
                "CREATE TRIGGER notes_suppress BEFORE UPDATE ON notes BEGIN SELECT RAISE(IGNORE); END"
                    .to_string(),
            ),
            postgresql: None,
        }],
    }]);
    crate::admitted::sqlite(&scratched, &suppress).expect("the custom hop installs the trigger");
    let ids = [Uuid::new_v4(), Uuid::new_v4()];
    for (id, tag) in ids.iter().zip(["a", "b"]) {
        storage.row_store().insert(NOTES, note(*id, "g", tag, "old", 1)).expect("seed a row");
    }
    let rx = observe(storage, NOTES);
    let count = storage
        .row_store()
        .update(NOTES, set_body(text("new")), &eq(NOTES, "grp", text("g")))
        .expect("the suppressed update succeeds");
    assert_eq!(count, 0, "the trigger suppresses both rows");

    let changes = changes_after(&rx, 2);
    assert_eq!(changes.len(), 2, "one change per pre-read row, got {changes:?}");
    let mut keys = Vec::new();
    for change in &changes {
        assert_eq!(change.event, StorageEvent::Update, "each change is an update");
        assert_eq!(change.values, None, "a suppressed row carries no values");
        assert_eq!(
            change.changed_columns,
            Some(HashSet::from(["body".to_string()])),
            "changed_columns is the SET column"
        );
        keys.push(change.row_key.expect("an update names its row"));
    }
    keys.sort();
    let mut expected = ids.to_vec();
    expected.sort();
    assert_eq!(keys, expected, "the changes are keyed by the two rows");
}
