// codechi:test zit
// row_key_determinism_inmemory_tests.rs
//
// Primary-key resolution: InMemoryRowStore::resolve_key for a single-column text
// key, and the announced key (`change_key`) for composite and Int keys.
//
// THE MONEY TEST: two
// INDEPENDENT storage instances (the direct model of two federation spokes)
// writing a row with the SAME single-column `.text` primary-key VALUE must
// resolve to the SAME internal `RowKey`.

use persistence_kit::{
    inmemory::InMemoryStorage, Column, ColumnDeclaration, SchemaDeclaration, Storage, StorageEvent,
    StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

fn make_widgets_storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "widgets",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("note"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open widgets schema");
    storage
}

#[test]
fn same_uuid_shaped_text_pk_resolves_same_key_across_instances() {
    let storage_a = make_widgets_storage();
    let storage_b = make_widgets_storage();
    let id_value = Uuid::new_v4().to_string();

    let mut values_a: BTreeMap<String, TypedValue> = BTreeMap::new();
    values_a.insert("id".to_string(), TypedValue::Text(id_value.clone()));
    values_a.insert("note".to_string(), TypedValue::Text("from A".to_string()));
    let handle_a = storage_a
        .row_store()
        .upsert("widgets", values_a, &["id".to_string()])
        .expect("upsert A");

    let mut values_b: BTreeMap<String, TypedValue> = BTreeMap::new();
    values_b.insert("id".to_string(), TypedValue::Text(id_value));
    values_b.insert("note".to_string(), TypedValue::Text("from B".to_string()));
    let handle_b = storage_b
        .row_store()
        .upsert("widgets", values_b, &["id".to_string()])
        .expect("upsert B");

    assert_eq!(
        handle_a.key, handle_b.key,
        "two independent storage instances must resolve the SAME RowKey for the same .text PK value"
    );
}

/// THE MONEY TEST: a genuinely non-UUID id must resolve to the same RowKey on every store.
#[test]
fn same_non_uuid_text_pk_resolves_same_key_across_instances() {
    let storage_a = make_widgets_storage();
    let storage_b = make_widgets_storage();
    let id_value = "widget-alpha";

    let mut values_a: BTreeMap<String, TypedValue> = BTreeMap::new();
    values_a.insert("id".to_string(), TypedValue::Text(id_value.to_string()));
    values_a.insert("note".to_string(), TypedValue::Text("from A".to_string()));
    let handle_a = storage_a
        .row_store()
        .upsert("widgets", values_a, &["id".to_string()])
        .expect("upsert A");

    let mut values_b: BTreeMap<String, TypedValue> = BTreeMap::new();
    values_b.insert("id".to_string(), TypedValue::Text(id_value.to_string()));
    values_b.insert("note".to_string(), TypedValue::Text("from B".to_string()));
    let handle_b = storage_b
        .row_store()
        .upsert("widgets", values_b, &["id".to_string()])
        .expect("upsert B");

    assert_eq!(
        handle_a.key, handle_b.key,
        "two independent storage instances must resolve the SAME RowKey for the same non-UUID .text PK value"
    );
    // Cross-check against the shared vector (row_key_derivation/tests.rs,
    // RowKeyDerivationConformanceTests.swift, MerkleRollupTests+DeterministicUUID.swift).
    assert_eq!(
        handle_a.key.to_string(),
        "5653f1d5-d5de-5b4f-a820-e6ba150a14e2"
    );
}

#[test]
fn uuid_typed_pk_is_unaffected() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("note"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open items schema");

    let id = Uuid::new_v4();
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("note".to_string(), TypedValue::Text("x".to_string()));
    let handle = storage
        .row_store()
        .upsert("items", values, &["id".to_string()])
        .expect("upsert");

    assert_eq!(handle.key, id, "a .uuid PK's value IS the RowKey");
}

/// A composite primary key announces `composite_row_key` of its columns, the
/// same key on every store (shared vectors V1 and V2 from `row_key_derivation`).
#[test]
fn composite_pk_resolves_shared_vector_key_across_instances() {
    let make_storage = || {
        let storage = InMemoryStorage::with_estate(Uuid::new_v4());
        let columns = vec![ColumnDeclaration::text("a"), ColumnDeclaration::text("b")];
        let pk = vec!["a".to_string(), "b".to_string()];
        let table = TableDeclaration::new("pairs", columns, pk);
        storage.open(&SchemaDeclaration::new("test-kit", 1, vec![table])).expect("open pairs schema");
        storage
    };
    let insert = |storage: &InMemoryStorage, a: &str, b: &str| {
        let values = BTreeMap::from([
            ("a".to_string(), TypedValue::Text(a.to_string())),
            ("b".to_string(), TypedValue::Text(b.to_string())),
        ]);
        storage.row_store().insert("pairs", values).expect("insert").key.to_string()
    };
    let storage = make_storage();
    for (a, b, expected) in [
        ("a:b", "c", "f034aecf-4a88-53b0-ab87-312a99011d76"),
        ("a", "b:c", "7d3c3c19-8765-56ba-a329-ae829c64183d"),
    ] {
        assert_eq!(insert(&storage, a, b), expected, "({a:?}, {b:?})");
    }
    assert_eq!(insert(&make_storage(), "a:b", "c"), "f034aecf-4a88-53b0-ab87-312a99011d76", "a second store");
}

/// An Int primary key announces `integer_row_key` of its value on insert,
/// update and delete, the same key on every store (shared vectors from
/// `row_key_derivation::integer_row_key`).
#[test]
fn integer_pk_resolves_shared_vector_key_across_instances() {
    let make_storage = || {
        let storage = InMemoryStorage::with_estate(Uuid::new_v4());
        let columns = vec![ColumnDeclaration::int("id"), ColumnDeclaration::text("note")];
        let table = TableDeclaration::new("items", columns, vec!["id".to_string()]);
        storage.open(&SchemaDeclaration::new("test-kit", 1, vec![table])).expect("open items schema");
        storage
    };
    let note = |text: &str| ("note".to_string(), TypedValue::Text(text.to_string()));
    let (first, second) = (make_storage(), make_storage());
    let events = BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]);
    let changes = first.observer().observe("items", events).expect("observe items");
    for (id, vector) in [
        (0, "5ed36dbb-cb13-5a7f-9d8c-995fc7a882ea"),
        (-1, "2506ca0c-6230-5fc6-bab0-735ca1f709a4"),
        (i64::MAX, "689af5fc-c45f-595b-965c-ae839ec6010d"),
    ] {
        let expected = Uuid::parse_str(vector).expect("contract vector");
        let values = BTreeMap::from([("id".to_string(), TypedValue::Int(id)), note("before")]);
        let first_key = first.row_store().insert("items", values.clone()).expect("insert").key;
        let second_key = second.row_store().insert("items", values).expect("second insert").key;
        let predicate = StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Int(id));
        first.row_store().update("items", BTreeMap::from([note("after")]), &predicate).expect("update");
        first.row_store().delete("items", &predicate).expect("delete");
        let announced: Vec<_> = changes.try_iter().map(|change| (change.event, change.row_key)).collect();
        assert_eq!((first_key, second_key), (expected, expected), "{id}: insert handles on both stores");
        assert_eq!(
            announced,
            vec![
                (StorageEvent::Insert, Some(expected)),
                (StorageEvent::Update, Some(expected)),
                (StorageEvent::Delete, Some(expected)),
            ],
            "{id}: announced keys"
        );
    }
}
