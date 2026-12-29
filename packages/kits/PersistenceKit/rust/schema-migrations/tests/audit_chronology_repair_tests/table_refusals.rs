// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use persistence_kit::StorageError;
use rusqlite::types::Value;
use super::observer_support::Observer;
use super::probe_support::{stored, stored_in};
use super::row_support::{at, insert_legacy, packed};
use super::support::{LEGACY_TABLE, REPAIR_NOW_MS, TempDb, add_components, raw, storage_at};

#[test]
fn view_named_audit_table_refused_before_any_write() {
    let db = TempDb::new("view");
    let conn = raw(&db.0);
    conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
    let (sentinel, _) = insert_legacy(&conn, Some(packed(at(1_000_000_000, 0, 1))));
    add_components(&conn, false);
    conn.execute_batch(
        r#"ALTER TABLE "_storagekit_audit" RENAME TO "_storagekit_audit_base";
           CREATE VIEW "_storagekit_audit" AS SELECT * FROM "_storagekit_audit_base""#,
    )
    .expect("a view named _storagekit_audit over the renamed table");
    drop(conn);

    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("a view named _storagekit_audit is refused");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::InvalidQuery { detail }) if detail == "missing audit table _storagekit_audit"),
        "exact view refusal: {err:?}");
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair connection changes no row");

    let conn = raw(&db.0);
    let kind: String = conn
        .query_row("SELECT type FROM sqlite_master WHERE name = '_storagekit_audit'", [], |r| r.get(0))
        .expect("the object named _storagekit_audit");
    assert_eq!(kind, "view", "the view is left in place");
    assert_eq!(
        stored_in(&conn, "_storagekit_audit_base", sentinel),
        (Value::Integer(packed(at(1_000_000_000, 0, 1))), Some(0), Some(0), Some(0)),
        "the eligible row is not written"
    );
    assert_eq!((observer.data_version(), observer.schema_version()), (data, schema), "no commit");
}

#[test]
fn missing_audit_table_refused_before_any_write() {
    let db = TempDb::new("no_table");
    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("no audit table");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::InvalidQuery { detail })
        if detail.contains("_storagekit_audit")), "missing table diagnostic: {err:?}");
    assert!(!observer.audit_table_present(), "the refusal creates no audit table");
    assert_eq!((observer.data_version(), observer.schema_version()), (data, schema), "no commit");
}

#[test]
fn missing_required_column_refused_before_any_write() {
    let db = TempDb::new("no_column");
    let conn = raw(&db.0);
    conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
    insert_legacy(&conn, Some(packed(at(1_000_000_000, 0, 1))));
    conn.execute_batch(
        r#"ALTER TABLE "_storagekit_audit" RENAME COLUMN "event_id" TO "event_id_gone";
           ALTER TABLE "_storagekit_audit" RENAME COLUMN "row_id" TO "row_id_gone""#,
    )
    .expect("the invariant columns are absent");
    drop(conn);

    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("the invariant columns are missing");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::InvalidQuery { detail })
        if detail == "_storagekit_audit missing required columns: event_id, row_id"),
        "every missing invariant column in one diagnostic, in required order: {err:?}");
    assert!(
        !observer.audit_columns().iter().any(|c| c == "physical_time"),
        "the refusal adds no column: {:?}",
        observer.audit_columns()
    );
    assert_eq!(observer.audit_rows(), 1, "the row is untouched");
    assert_eq!((observer.data_version(), observer.schema_version()), (data, schema), "no commit");
}
