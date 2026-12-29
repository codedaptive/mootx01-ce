// codechi:test zit
//! Unit tests: an observed SQLite update keeps the full path for a per-table
//! update subscriber and for an all-tables subscriber alike: one change per
//! updated row, carrying the row's values and the columns whose value changed
//! (PERSISTENCEKIT_SPEC B-11).

use super::*;
use crate::{
    BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, StorageEvent, StoragePredicate, TableChange, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::mpsc::Receiver;
use uuid::Uuid;

/// An uncached storage with three `things` rows named "a", "a", "b"; returns
/// the ids of the two "a" rows.
fn make_storage() -> (crate::test_scratch::Scratched<SqliteStorage>, [Uuid; 2]) {
    let scratch = crate::test_scratch::ScratchDir::new("update-observed-receivers");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0 },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite");
    storage.open(&SchemaDeclaration::new("update-observed-receivers", 1, vec![TableDeclaration::new(
        "things",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
        vec!["id".to_owned()],
    )])).expect("open schema");
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for (id, name) in ids.iter().zip(["a", "a", "b"]) {
        Storage::row_store(&storage).insert("things", BTreeMap::from([
            ("id".to_owned(), TypedValue::Uuid(*id)),
            ("name".to_owned(), TypedValue::Text(name.to_owned())),
        ])).expect("insert");
    }
    (crate::test_scratch::Scratched::new(storage, scratch), [ids[0], ids[1]])
}

/// Each case registers one receiver, renames the "a" rows to "z", and checks
/// what the receiver got for `things`.
#[test]
fn an_observed_update_notifies_with_values_and_changed_columns() {
    let per_table = |s: &SqliteStorage| -> Receiver<TableChange> {
        s.observers.observe("things", BTreeSet::from([StorageEvent::Update]))
    };
    let all_tables = |s: &SqliteStorage| -> Receiver<TableChange> { s.observers.observe_all().1 };
    let cases: [(&str, &dyn Fn(&SqliteStorage) -> Receiver<TableChange>); 2] =
        [("per-table update subscriber", &per_table), ("all-tables subscriber", &all_tables)];
    for (case, subscribe) in cases {
        let (storage, a_ids) = make_storage();
        let rx = subscribe(&storage);
        let updated = Storage::row_store(&*storage).update(
            "things",
            BTreeMap::from([("name".to_owned(), TypedValue::Text("z".to_owned()))]),
            &StoragePredicate::Eq(Column::new("things", "name"), TypedValue::Text("a".to_owned())),
        );
        assert_eq!(updated.expect("update"), 2, "{case}: count");
        let changes: Vec<TableChange> = rx.try_iter().filter(|c| c.table == "things").collect();
        assert_eq!(changes.len(), 2, "{case}: one change per updated row");
        assert_eq!(
            changes.iter().map(|c| c.row_key).collect::<HashSet<_>>(),
            HashSet::from([Some(a_ids[0]), Some(a_ids[1])]),
            "{case}: row keys",
        );
        for change in &changes {
            assert_eq!(change.event, StorageEvent::Update, "{case}: event");
            let name = change.values.as_ref().and_then(|v| v.get("name"));
            assert_eq!(name, Some(&TypedValue::Text("z".to_owned())), "{case}: values");
            assert_eq!(change.changed_columns, Some(HashSet::from(["name".to_owned()])), "{case}: changed columns");
        }
    }
}
