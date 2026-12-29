// codechi:test zit
use crate::common::uncached_sqlite_storage;
use persistence_kit::{ColumnDeclaration, IsolationLevel, Migration, SchemaDeclaration, SchemaOperation, Storage, StorageError, TableDeclaration};

#[test]
fn current_schema_version_in_transaction() {
    let storage = uncached_sqlite_storage!();
    let v1 = SchemaDeclaration::new("VersionKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )]);
    let v2 = SchemaDeclaration::new("VersionKit", 2, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("extra").nullable()], vec!["id".into()],
    )]).with_migrations(vec![Migration { from_version: 1, to_version: 2, operations: vec![
        SchemaOperation::AddColumn { table: "items".into(), column: ColumnDeclaration::text("extra").nullable() },
    ] }]);
    storage.open(&v1).unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &v2)?;
        assert_eq!(storage.current_schema_version_for("VersionKit")?, 2);
        Err(StorageError::BackendError { underlying: "rollback".into() })
    });
    assert_eq!(result, Err(StorageError::BackendError { underlying: "rollback".into() }));
    assert_eq!(storage.current_schema_version_for("VersionKit").unwrap(), 1);
}
