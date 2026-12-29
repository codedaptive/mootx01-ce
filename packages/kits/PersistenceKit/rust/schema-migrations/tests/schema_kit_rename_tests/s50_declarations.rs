// codechi:test zit

use persistence_kit::{
    ColumnDeclaration, IndexDeclaration, InventorySnapshotLimits, IsolationLevel, Migration,
    SchemaDeclaration, SchemaKitRenameOutcome, SchemaOperation, Storage, TableDeclaration,
    TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;
use crate::common;
use common::uncached_sqlite_storage;

use super::support_layouts::*;


#[test]
fn sqlite_rolled_back_migrate_leaves_old_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open base");
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &layout_v2("OldKit")).expect("migration succeeds before deliberate rollback");
        Err(deliberate_rollback())
    });
    assert!(outcome.is_err());
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    assert_base_declarations(&*storage);

    super::assert_refused_then_seed_row(&storage, &layout_v1("OtherKit"));
    crate::admitted::sqlite(&storage, &layout_v1("OtherKit")).expect("register matching base layout");
    storage.row_store().delete("drawers", &persistence_kit::StoragePredicate::IsTrue)
        .expect("remove base drawer");
    crate::admitted::sqlite(&storage, &layout_v2("OldKit")).expect("owner migrates after rollback");
    let payload = Uuid::new_v4();
    assert_eq!(insert_and_read_payload(&*storage, payload),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))));
}

#[test]
fn sqlite_rename_then_migrate_under_new_id_then_rollback_leaves_old_layout_under_old_id() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open base");
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        assert_eq!(storage.rename_schema_kit("OldKit", "NewKit")?,
            SchemaKitRenameOutcome::Renamed { version: 1 });
        crate::admitted::sqlite(&storage, &layout_v2("NewKit")).expect("new owner migration succeeds before rollback");
        Err(deliberate_rollback())
    });
    assert!(outcome.is_err());
    assert_ledger_rolled_back(&*storage);
    assert_base_declarations(&*storage);
    storage.row_store().delete("drawers", &persistence_kit::StoragePredicate::IsTrue)
        .expect("remove base drawer");
    super::assert_refused_then_seed_row(&storage, &layout_v2("NewKit"));
    crate::admitted::sqlite(&storage, &layout_v2("NewKit")).expect("non-owner migration");
    let payload = Uuid::new_v4();
    let (queried, snapshotted) = insert_and_read_payload(&*storage, payload);
    assert_ne!(queried, Some(TypedValue::Uuid(payload)), "NewKit must not own drawers");
    assert_ne!(snapshotted, Some(TypedValue::Uuid(payload)), "NewKit must not own drawers");
}

#[test]
fn sqlite_rolled_back_inner_level_migrate_restores_only_inner_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open base");
    let inner_column = ColumnDeclaration::uuid("inner_id").nullable();
    let mut inner_layout = layout_v2("OldKit");
    inner_layout.version = 3;
    inner_layout.tables[0].columns.push(inner_column.clone());
    inner_layout.migrations.push(Migration {
        from_version: 2, to_version: 3,
        operations: vec![SchemaOperation::AddColumn { table: "drawers".into(), column: inner_column }],
    });
    storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &layout_v2("OldKit"))?;
        let inner = storage.transaction(IsolationLevel::Serializable, &mut |_| {
            crate::admitted::sqlite(&storage, &inner_layout).expect("inner migration succeeds before rollback");
            Err(deliberate_rollback())
        });
        assert!(inner.is_err());
        Ok(())
    }).expect("outer migration commits");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 2);
    let payload = Uuid::new_v4();
    storage.row_store().insert("drawers", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
        ("payload_id".into(), TypedValue::Uuid(payload)),
    ])).expect("outer column survives");
    let rows = storage.row_store().query("drawers", None, &[], None, None).unwrap();
    assert_eq!(rows[0].values.get("payload_id"), Some(&TypedValue::Uuid(payload)));
    let snapshot = storage.capture_inventory_snapshot(InventorySnapshotLimits::production());
    assert!(snapshot.is_ok(), "inner rollback must discard inner_id while retaining outer payload_id: {snapshot:?}");
    let snapshot = snapshot.unwrap();
    assert_eq!(snapshot.drawers[0].values.get("payload_id"), Some(&TypedValue::Uuid(payload)));
    assert!(!snapshot.drawers[0].values.contains_key("inner_id"));
}

#[test]
fn sqlite_committed_migrate_keeps_new_declarations() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open base");
    storage.transaction(IsolationLevel::Serializable, &mut |_| crate::admitted::sqlite(&storage, &layout_v2("OldKit")))
        .expect("commit migration");
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 2);
    super::assert_refused_then_seed_row(&storage, &layout_v1("OtherKit"));
    crate::admitted::sqlite(&storage, &layout_v1("OtherKit")).expect("Rust ignores other kit's declaration");
    let payload = Uuid::new_v4();
    assert_eq!(insert_and_read_payload(&*storage, payload),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))));
}

#[test]
fn sqlite_rolled_back_migrate_that_adds_a_table_leaves_it_unregistered() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open base");
    let added = TableDeclaration::new("extra", vec![
        ColumnDeclaration::uuid("id"), ColumnDeclaration::text("payload_id"),
    ], vec!["id".into()]);
    let mut tables = base_tables();
    tables.push(added.clone());
    let added_layout = SchemaDeclaration::new("OldKit", 2, tables)
        .with_indices(vec![IndexDeclaration::new("extra_payload", "extra", vec!["payload_id".into()])])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::CreateTable(added)],
        }]);
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &added_layout).expect("added table migration succeeds before rollback");
        Err(deliberate_rollback())
    });
    assert!(outcome.is_err());
    assert_eq!(storage.current_schema_version_for("OldKit").unwrap(), 1);
    let other_layout = SchemaDeclaration::new("OtherKit", 1, vec![TableDeclaration::new(
        "extra", vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::uuid("payload_id")], vec!["id".into()],
    )]);
    crate::admitted::sqlite(&storage, &other_layout).expect("other kit registers extra after rollback");
    assert_eq!(storage.current_schema_version_for("OtherKit").unwrap(), 1);
    let payload = Uuid::new_v4();
    storage.row_store().insert("extra", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
        ("payload_id".into(), TypedValue::Uuid(payload)),
    ])).expect("insert extra under new declaration");
    let rows = storage.row_store().query("extra", None, &[], None, None).unwrap();
    assert_eq!(rows[0].values.get("payload_id"), Some(&TypedValue::Uuid(payload)),
        "rolled-back extra must be unregistered so OtherKit's UUID declaration wins, not OldKit's text declaration");
}
