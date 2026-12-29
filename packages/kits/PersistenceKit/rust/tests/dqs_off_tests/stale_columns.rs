// codechi:test zit
//! Reads, updates and deletes over a declared column or table the file lacks fail instead of reading names as text.

use super::*;

/// Both a projected read and the inventory snapshot must fail when the schema
/// declares `b` after its physical column is dropped, not read its name as text.
#[test]
fn stale_declaration_read_fails_no_such_column_sqlite() {
    let dir = ScratchDir::new("pk_dqs_stale");
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(sqlite_config(&path)).expect("open sqlite storage");
    // Inventory snapshots read drawers and nodes, so both must be declared and
    // present for the stale-column assertion to reach the drawer preflight.
    let schema = SchemaDeclaration::new("pk-dqs-stale", 1, vec![
        TableDeclaration::new("drawers", vec![
            ColumnDeclaration::text("id"),
            ColumnDeclaration::text("a"),
            ColumnDeclaration::text("b"),
        ], vec!["id".to_owned()]),
        TableDeclaration::new("nodes", vec![ColumnDeclaration::text("id")], vec!["id".to_owned()]),
    ]);
    storage.open(&schema).expect("open schema");
    let values = BTreeMap::from([
        ("id".to_owned(), TypedValue::Text("r1".to_owned())),
        ("a".to_owned(), TypedValue::Text("alpha".to_owned())),
        ("b".to_owned(), TypedValue::Text("bravo".to_owned())),
    ]);
    Storage::row_store(&storage).insert("drawers", values).expect("insert");
    storage.capture_inventory_snapshot(InventorySnapshotLimits::production())
        .expect("the intact inventory fixture must be readable");

    let conn = raw_connection(&path);
    conn.execute_batch(r#"ALTER TABLE "drawers" DROP COLUMN "b""#).expect("drop column b");
    drop(conn);

    match Storage::row_store(&storage).query_projected("drawers", &["id", "a", "b"], None, &[], None, None) {
        Ok(rows) => panic!(
            "a read of a declared column the table lacks succeeded with {} row(s) instead of failing",
            rows.len()
        ),
        Err(StorageError::BackendError { underlying }) => {
            assert!(underlying.contains("no such column"), "{underlying}")
        }
        Err(other) => panic!("expected BackendError, got {other:?}"),
    }
    match storage.capture_inventory_snapshot(InventorySnapshotLimits::production()) {
        Err(InventorySnapshotError::Storage(StorageError::BackendError { underlying })) => {
            assert!(underlying.contains("no such column"), "{underlying}")
        }
        other => panic!("expected inventory snapshot BackendError naming no such column, got {other:?}"),
    }
}

/// The changed-columns pre-read decodes every stored value before UPDATE.
/// An invalid UUID in a non-key column fails the write as corrupt data even
/// though the predicate and SET clause do not touch that column.
#[test]
fn update_preread_decode_failure_leaves_row_unchanged_sqlite() {
    let dir = ScratchDir::new("pk_dqs_update_decode");
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(sqlite_config(&path)).expect("open sqlite storage");
    let schema = SchemaDeclaration::new("DQSOffUpdateDecode", 1, vec![
        TableDeclaration::new("things", vec![
            ColumnDeclaration::uuid("id"),
            ColumnDeclaration::uuid("owner_id"),
            ColumnDeclaration::text("name"),
        ], vec!["id".to_owned()]),
    ]);
    storage.open(&schema).expect("open schema");
    let conn = raw_connection(&path);
    // Bypass typed writes while keeping the primary key decodable: the failing
    // UUID is unrelated to both the predicate and the changed column.
    conn.execute_batch(r#"
        INSERT INTO "things" ("id", "owner_id", "name")
        VALUES ('11111111-1111-4111-8111-111111111111', 'not-a-uuid', 'before')
    "#).expect("insert corrupt UUID through raw SQL");
    // Only an observed update pre-reads the row (B-11).
    let _rx = Storage::observer(&storage)
        .observe("things", std::collections::BTreeSet::from([persistence_kit::StorageEvent::Update]))
        .expect("observe updates");

    let result = Storage::row_store(&storage).update(
        "things",
        BTreeMap::from([("name".to_owned(), TypedValue::Text("after".to_owned()))]),
        &StoragePredicate::Eq(Column::new("things", "name"), TypedValue::Text("before".to_owned())),
    );
    assert!(matches!(result,
        Err(StorageError::CorruptStoredValue { ref table, ref column, ref stored_text })
            if table == "things" && column == "owner_id" && stored_text == "not-a-uuid"
    ), "expected CorruptStoredValue from the pre-read, got {result:?}");

    // Read raw text because the typed reader must refuse the corrupt UUID.
    let stored: Vec<(String, String, String)> = conn
        .prepare(r#"SELECT "id", "owner_id", "name" FROM "things""#).expect("prepare raw row read")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).expect("read raw row")
        .collect::<Result<_, _>>().expect("decode raw text");
    assert_eq!(stored, vec![(
        "11111111-1111-4111-8111-111111111111".to_owned(),
        "not-a-uuid".to_owned(),
        "before".to_owned(),
    )], "a failed pre-read must leave the stored row unchanged");
}

/// A dropped table makes the key pre-read fail to prepare. The public delete
/// must report BackendError rather than treat that failure as an empty key list.
#[test]
fn delete_key_preread_raises_on_prepare_failure() {
    let dir = ScratchDir::new("pk_dqs_preread_prepare");
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(sqlite_config(&path)).expect("open sqlite storage");
    storage.open(&things_schema("pk-dqs-preread-prepare")).expect("open schema");
    let rows = Storage::row_store(&storage);
    rows.insert("things", BTreeMap::from([
        ("id".to_owned(), TypedValue::Uuid(Uuid::new_v4())),
        ("name".to_owned(), TypedValue::Text("a".to_owned())),
    ])).expect("insert");
    raw_connection(&path).execute_batch(r#"DROP TABLE "things""#).expect("drop table");

    let predicate = StoragePredicate::Eq(Column::new("things", "name"), TypedValue::Text("a".to_owned()));
    match rows.delete("things", &predicate) {
        Err(StorageError::BackendError { underlying }) => {
            assert!(underlying.contains("no such table"), "{underlying}");
        }
        other => panic!("a delete over a dropped table must fail with BackendError: {other:?}"),
    }
}

/// The declared key is absent physically. Refuse the key pre-read instead of
/// deleting a row without its key notification, and leave both stored rows.
#[test]
fn stale_key_column_delete_fails_instead_of_deleting_sqlite() {
    let dir = ScratchDir::new("pk_dqs_stale_key");
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(sqlite_config(&path)).expect("open sqlite storage");
    storage.open(&things_schema("pk-dqs-stale-key")).expect("open schema");
    let rows = Storage::row_store(&storage);
    for name in ["a", "b"] {
        rows.insert("things", BTreeMap::from([
            ("id".to_owned(), TypedValue::Uuid(Uuid::new_v4())),
            ("name".to_owned(), TypedValue::Text(name.to_owned())),
        ])).expect("insert");
    }
    raw_connection(&path)
        .execute_batch(r#"ALTER TABLE "things" RENAME COLUMN "id" TO "id_old""#)
        .expect("rename physical key column");

    let predicate = StoragePredicate::Eq(Column::new("things", "name"), TypedValue::Text("a".to_owned()));
    let deletion = rows.delete("things", &predicate);
    let remaining = rows.query_projected("things", &["name"], None, &[], None, None)
        .expect("read remaining rows without the stale key");
    assert_eq!(remaining.len(), 2, "a refused delete must leave both rows; got {deletion:?}");
    match deletion {
        Err(StorageError::BackendError { underlying }) => {
            assert!(underlying.contains("no such column"), "{underlying}");
        }
        other => panic!("a delete whose declared key is absent must fail with BackendError: {other:?}"),
    }
}
