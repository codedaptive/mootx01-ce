use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::{
    Column, ColumnDeclaration, SchemaDeclaration, Storage, StorageEvent, StoragePredicate,
    TableDeclaration, TypedValue,
};
use uuid::Uuid;

#[test]
fn sqlite_integer_primary_key_derives_shared_vector_on_insert_update_delete() {
    let vectors = [
        (0, "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
        (1, "24645161-17d4-5be8-bc7b-3721c9a75bc5"),
        (-1, "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        (42, "052187c2-1ba7-5b50-95dd-f38323c2229a"),
        (i64::MIN, "4a919fb4-3264-59f9-b57d-5c9439bb7213"),
        (i64::MAX, "689af5fc-c45f-595b-965c-ae839ec6010d"),
    ];
    let mut failures = Vec::new();
    for (id, vector) in vectors {
        let expected = Uuid::parse_str(vector).expect("valid contract vector");
        let schema = SchemaDeclaration::new("integer-row-key", 1, vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::int("id"), ColumnDeclaration::text("note")],
            vec!["id".into()],
        )]);
        let first = crate::common::uncached_sqlite_storage!();
        let second = crate::common::uncached_sqlite_storage!();
        first.open(&schema).expect("open first schema");
        second.open(&schema).expect("open second schema");
        let changes = first.observer().observe("items", BTreeSet::from([
            StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete,
        ])).expect("observe first store");
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Int(id)),
            ("note".into(), TypedValue::Text("before".into())),
        ]);
        let first_key = first.row_store().insert("items", values.clone()).expect("first insert").key;
        let insert = changes.try_recv().ok().map(|change| (change.event, change.row_key));
        let second_key = second.row_store().insert("items", values).expect("second insert").key;
        let predicate = StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Int(id));
        first.row_store().update("items", BTreeMap::from([
            ("note".into(), TypedValue::Text("after".into())),
        ]), &predicate).expect("update");
        let update = changes.try_recv().ok().map(|change| (change.event, change.row_key));
        first.row_store().delete("items", &predicate).expect("delete");
        let delete = changes.try_recv().ok().map(|change| (change.event, change.row_key));
        for (label, actual, wanted) in [
            ("first insert handle", Some((StorageEvent::Insert, Some(first_key))), Some((StorageEvent::Insert, Some(expected)))),
            ("insert change", insert, Some((StorageEvent::Insert, Some(expected)))),
            ("second insert handle", Some((StorageEvent::Insert, Some(second_key))), Some((StorageEvent::Insert, Some(expected)))),
            ("update change", update, Some((StorageEvent::Update, Some(expected)))),
            ("delete change", delete, Some((StorageEvent::Delete, Some(expected)))),
        ] {
            if actual != wanted {
                failures.push(format!("{id}: {label}: expected {wanted:?}, got {actual:?}"));
            }
        }
        first.close().expect("close first store");
        second.close().expect("close second store");
    }
    assert!(failures.is_empty(), "integer row-key failures:\n{}", failures.join("\n"));
}
