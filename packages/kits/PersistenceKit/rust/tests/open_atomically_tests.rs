// codechi:test zit
use crate::common::{uncached_sqlite_storage, ScratchDir};
use persistence_kit::{BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel, Migration, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

#[test]
fn open_atomically() {
    let table = TableDeclaration::new("items", vec![ColumnDeclaration::text("id")], vec!["id".into()]);
    let v1 = SchemaDeclaration::new("AtomicKit", 1, vec![table.clone()]);
    let fresh = uncached_sqlite_storage!();
    fresh.open_atomically(&v1).unwrap();
    assert_eq!(fresh.current_schema_version_for("AtomicKit").unwrap(), 1);
    assert!(fresh.table_exists("items").unwrap());

    let newer = uncached_sqlite_storage!();
    newer.open(&SchemaDeclaration::new("AtomicKit", 3, vec![table.clone()])).unwrap();
    let v2_table = TableDeclaration::new("v2_only", vec![ColumnDeclaration::text("id")], vec!["id".into()]);
    let v2 = SchemaDeclaration::new("AtomicKit", 2, vec![table.clone(), v2_table]);
    assert!(matches!(newer.open_atomically(&v2), Err(StorageError::SchemaMismatch { expected: 2, actual: 3 })));
    assert_eq!(newer.current_schema_version_for("AtomicKit").unwrap(), 3);
    assert!(!newer.table_exists("v2_only").unwrap());

    let nested = uncached_sqlite_storage!();
    nested.open(&v1).unwrap();
    let result = nested.transaction(IsolationLevel::Serializable, &mut |_| {
        nested.open_atomically(&SchemaDeclaration::new("NestedKit", 1, vec![]))?;
        Err(StorageError::BackendError { underlying: "rollback".into() })
    });
    assert!(matches!(result, Err(StorageError::BackendError { .. })));
    assert_eq!(nested.current_schema_version_for("NestedKit").unwrap(), 0);
}

#[test]
fn open_atomically_before_activation_leaves_file_unchanged() {
    let dir = ScratchDir::new("atomic-admission");
    let path = dir.file("estate.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 });
    let schema = SchemaDeclaration::new("AtomicKit", 1, vec![]);
    let storage = SqliteStorage::new(config.clone()).unwrap();
    storage.open(&schema).unwrap();
    storage.close().unwrap();
    drop(storage);
    let before = std::fs::read(&path).unwrap();
    let admitted = SqliteStorage::admit(config).unwrap().unwrap();
    assert!(matches!(admitted.open_atomically(&schema), Err(StorageError::BackendError { .. })));
    drop(admitted);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
