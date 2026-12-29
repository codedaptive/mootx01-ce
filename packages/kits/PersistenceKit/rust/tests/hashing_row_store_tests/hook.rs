// codechi:test zit
//! The hash-on-write hook: emission on hashable writes, none otherwise, and read pass-through.

use super::*;

// MARK: - Hash-on-write hook behavior

#[test]
fn insert_to_hashable_table_emits_dirty_chain() {
    let storage = make_storage();
    open_hashable_schema(&storage);

    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();

    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["hashable_items".to_string()]),
        hash_provider: Box::new(test_hash),
        parent_chain_provider: Box::new(test_parent_chain),
    };

    let hashing_store = HashingRowStore::new(
        storage.row_store(),
        config,
        Some(hub),
    );

    let id = uuid::Uuid::new_v4();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("content".to_string(), TypedValue::Text("hello".to_string()));

    let handle = hashing_store.insert("hashable_items", values).unwrap();
    assert_eq!(handle.key, id);

    let event = rx.recv().unwrap();
    assert_eq!(event.changed_row_id, id);
    assert_eq!(event.table, "hashable_items");
    let (expected_parent, expected_grandparent) = fixed_parent_ids();
    assert_eq!(event.parent_node_id, expected_parent);
    assert_eq!(event.grandparent_node_id, expected_grandparent);

    // Verify content_hash was persisted on the row.
    let rows = hashing_store.query("hashable_items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    match rows[0].get("content_hash") {
        Some(TypedValue::Blob(bytes)) => assert_eq!(bytes.len(), 32, "ContentHash should be 32 bytes"),
        other => panic!("content_hash column missing or wrong type: {:?}", other),
    }
}

#[test]
fn insert_to_non_hashable_table_does_not_emit() {
    let storage = make_storage();
    open_hashable_schema(&storage);

    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();

    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["hashable_items".to_string()]),
        hash_provider: Box::new(test_hash),
        parent_chain_provider: Box::new(test_parent_chain),
    };

    let hashing_store = HashingRowStore::new(
        storage.row_store(),
        config,
        Some(hub),
    );

    let id = uuid::Uuid::new_v4();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("content".to_string(), TypedValue::Text("world".to_string()));

    hashing_store.insert("plain_items", values).unwrap();

    // Channel should be empty — no event emitted.
    assert!(rx.try_recv().is_err(), "Non-hashable table should not fire the hook");
}

#[test]
fn upsert_to_hashable_table_emits_dirty_chain() {
    let storage = make_storage();
    let schema = SchemaDeclaration::new(
        "HashTest",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::blob("content_hash").nullable(),
            ],
            vec!["id".to_string()],
        ).hashable()],
    );
    storage.open(&schema).unwrap();

    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();

    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["items".to_string()]),
        hash_provider: Box::new(test_hash),
        parent_chain_provider: Box::new(test_parent_chain),
    };

    let hashing_store = HashingRowStore::new(
        storage.row_store(),
        config,
        Some(hub),
    );

    let id = uuid::Uuid::new_v4();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("name".to_string(), TypedValue::Text("original".to_string()));

    hashing_store.upsert("items", values, &["id".to_string()]).unwrap();
    let event = rx.recv().unwrap();
    assert_eq!(event.changed_row_id, id);

    // Upsert again (update path).
    let mut values2 = BTreeMap::new();
    values2.insert("id".to_string(), TypedValue::Uuid(id));
    values2.insert("name".to_string(), TypedValue::Text("updated".to_string()));
    hashing_store.upsert("items", values2, &["id".to_string()]).unwrap();
    let event2 = rx.recv().unwrap();
    assert_eq!(event2.changed_row_id, id);
}

#[test]
fn no_parent_chain_skips_emission_but_stores_hash() {
    let storage = make_storage();
    let schema = SchemaDeclaration::new(
        "HashTest",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::blob("content_hash").nullable(),
            ],
            vec!["id".to_string()],
        ).hashable()],
    );
    storage.open(&schema).unwrap();

    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();

    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["items".to_string()]),
        hash_provider: Box::new(test_hash),
        parent_chain_provider: Box::new(no_parent_chain),
    };

    let hashing_store = HashingRowStore::new(
        storage.row_store(),
        config,
        Some(hub),
    );

    let id = uuid::Uuid::new_v4();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("name".to_string(), TypedValue::Text("orphan".to_string()));

    hashing_store.insert("items", values).unwrap();

    assert!(rx.try_recv().is_err(), "No parent chain should skip dirty-chain emission");

    // Hash should still be stored on the row even without parent chain.
    let rows = hashing_store.query("items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    match rows[0].get("content_hash") {
        Some(TypedValue::Blob(bytes)) => assert_eq!(bytes.len(), 32, "ContentHash should be 32 bytes even without parent chain"),
        other => panic!("content_hash column missing — hash should be stored regardless of parent chain: {:?}", other),
    }
}

#[test]
fn hashable_field_defaults_false() {
    let table = TableDeclaration::new(
        "test",
        vec![ColumnDeclaration::uuid("id")],
        vec!["id".to_string()],
    );
    assert!(!table.hashable);

    let hashable_table = TableDeclaration::new(
        "test",
        vec![ColumnDeclaration::uuid("id")],
        vec!["id".to_string()],
    ).hashable();
    assert!(hashable_table.hashable);
}

#[test]
fn read_operations_pass_through() {
    let storage = make_storage();
    let schema = SchemaDeclaration::new(
        "HashTest",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::blob("content_hash").nullable(),
            ],
            vec!["id".to_string()],
        ).hashable()],
    );
    storage.open(&schema).unwrap();

    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["items".to_string()]),
        hash_provider: Box::new(test_hash),
        parent_chain_provider: Box::new(test_parent_chain),
    };

    let hashing_store = HashingRowStore::new(
        storage.row_store(),
        config,
        None,
    );

    let id = uuid::Uuid::new_v4();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("name".to_string(), TypedValue::Text("hello".to_string()));

    hashing_store.insert("items", values).unwrap();

    let rows = hashing_store.query("items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name"), Some(&TypedValue::Text("hello".to_string())));

    let count = hashing_store.count("items", None).unwrap();
    assert_eq!(count, 1);
}

#[test]
fn hashing_count_grouped_forwards_to_backing() {
    use persistence_kit::{GroupKey, RowGroupCount};

    let storage = make_storage();
    open_hashable_schema(&storage);
    let backing = storage.row_store();
    for content in ["A", "a"] {
        backing.insert(
            "plain_items",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(uuid::Uuid::new_v4())),
                ("content".to_string(), TypedValue::Text(content.to_string())),
            ]),
        ).unwrap();
    }
    let hashing_store = HashingRowStore::new(
        backing.clone(),
        HashOnWriteConfig {
            hashable_tables: HashSet::from(["hashable_items".to_string()]),
            hash_provider: Box::new(test_hash),
            parent_chain_provider: Box::new(test_parent_chain),
        },
        None,
    );
    let group_by = GroupKey::AsciiLowercased("content".to_string());
    let expected = vec![RowGroupCount { key: Some("a".to_string()), count: 2 }];
    assert_eq!(backing.count_grouped("plain_items", &group_by, None).unwrap(), expected);
    assert_eq!(hashing_store.count_grouped("plain_items", &group_by, None).unwrap(), expected);
}
