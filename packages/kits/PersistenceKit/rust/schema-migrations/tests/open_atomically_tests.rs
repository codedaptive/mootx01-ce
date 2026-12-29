// codechi:test zit
use crate::common::{uncached_sqlite_storage, ScratchDir};
use persistence_kit::{BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel, Migration, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

#[test]
fn atomic_ladder_rollback() {
    let table = TableDeclaration::new("items", vec![ColumnDeclaration::text("id")], vec!["id".into()]);
    let v1 = SchemaDeclaration::new("AtomicKit", 1, vec![table.clone()]);
    let ladder = SchemaDeclaration::new("AtomicKit", 3, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("extra").nullable()], vec!["id".into()],
    )]).with_migrations(vec![
        Migration { from_version: 1, to_version: 2, operations: vec![
            SchemaOperation::AddColumn { table: "items".into(), column: ColumnDeclaration::text("extra").nullable() },
            SchemaOperation::Custom { sqlite: Some("CREATE TABLE hop_two (id TEXT)".into()), postgresql: None },
        ] },
        Migration { from_version: 2, to_version: 3, operations: vec![
            SchemaOperation::Custom { sqlite: Some("INSERT INTO no_such_table VALUES (1)".into()), postgresql: None },
        ] },
    ]);
    for atomic in [true, false] {
        let storage = uncached_sqlite_storage!();
        storage.open(&v1).unwrap();
        let result = if atomic { storage.transaction(IsolationLevel::ReadCommitted, &mut |_| crate::admitted::sqlite(&storage, &ladder)) } else { crate::admitted::sqlite(&storage, &ladder) };
        assert!(matches!(result, Err(StorageError::MigrationFailed { version: 3, .. })), "{result:?}");
        assert_eq!(storage.current_schema_version_for("AtomicKit").unwrap(), if atomic { 1 } else { 2 });
        assert_eq!(storage.table_exists("hop_two").unwrap(), !atomic);
        if atomic {
            let row = BTreeMap::from([("id".into(), TypedValue::Text("x".into())), ("extra".into(), TypedValue::Text("x".into()))]);
            assert!(storage.row_store().insert("items", row).is_err());
        }
    }

}
