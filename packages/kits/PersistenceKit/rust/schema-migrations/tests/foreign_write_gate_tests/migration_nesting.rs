// codechi:test zit
use super::*;


#[test]
fn owner_migration_hop_nests() {
    let storage = crate::common::uncached_sqlite_storage!();
    storage.open(&schema()).unwrap();
    storage.open(&hop_v1()).unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &hop_v2(false))?;
        Err(injected())
    });
    assert!(result.is_err());
    assert_eq!(storage.current_schema_version_for("foreign-write-gate-hop").unwrap(), 1);
    assert!(!has_extra_column(&*storage), "the hop's column must roll back with the bracket");
}

#[test]
fn failing_migration_hop_is_undone_whole() {
    let storage = crate::common::uncached_sqlite_storage!();
    storage.open(&schema()).unwrap();
    storage.open(&hop_v1()).unwrap();
    assert!(crate::admitted::sqlite(&storage, &hop_v2(true)).is_err());
    assert_eq!(storage.current_schema_version_for("foreign-write-gate-hop").unwrap(), 1);
    assert!(!has_extra_column(&*storage), "a failed top-level hop must leave no column");
    let outer = Uuid::new_v4();
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", row(outer, "outer"))?;
            let failed = crate::admitted::sqlite(&storage, &hop_v2(true));
            assert!(matches!(failed, Err(StorageError::MigrationFailed { version: 2, .. })), "the failing hop: {failed:?}");
            Ok(())
        })
        .unwrap();
    assert_eq!(val(&storage, outer).as_deref(), Some("outer"), "the bracket's own row commits");
    assert_eq!(storage.current_schema_version_for("foreign-write-gate-hop").unwrap(), 1);
    assert!(!has_extra_column(&*storage), "a failed hop inside a bracket must leave no column");
}
