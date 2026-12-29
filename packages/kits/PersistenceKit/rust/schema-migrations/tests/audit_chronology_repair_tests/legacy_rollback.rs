// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use persistence_kit::storage::IsolationLevel;
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use persistence_kit::{Storage, StorageError};
use rusqlite::params;
use super::epoch_support::assert_epoch_now_refused;
use super::estate_support::healthy_estate;
use super::legacy_estate_support::{assert_no_notice, assert_repeat_writes_nothing, pre_push1_estate, repair_receivers};
use super::legacy_support::{BLOB_DDL, OUTER_KEY, applied_at, audit_index_names, packed_value};
use super::observer_support::Observer;
use super::row_support::at;
use super::support::{REPAIR_NOW_MS, TempDb, raw, storage_at};

#[test]
fn push1_failure_rolls_back_all_legacy_steps() {
    for (tag, table, message) in [
        ("abort_audit", "_storagekit_audit", "pk-push1 forced audit abort"),
        ("abort_ledger", "_storagekit_migrations", "pk-push1 forced ledger abort"),
    ] {
        let db = TempDb::new(tag);
        let sentinel = pre_push1_estate(&db.0, true);
        raw(&db.0)
            .execute_batch(&format!(
                r#"CREATE TRIGGER "pk_push1_forced_abort" BEFORE UPDATE ON "{table}" BEGIN SELECT RAISE(ABORT, '{message}'); END"#
            ))
            .expect("install the abort trigger");
        let storage = storage_at(&db.0);
        let observer = Observer::open(&db.0);
        let columns = observer.audit_columns();
        let (indexes, ledger, hlc) = {
            let conn = raw(&db.0);
            (audit_index_names(&conn), applied_at(&conn), packed_value(&conn, sentinel.event))
        };
        let versions = (observer.data_version(), observer.schema_version());
        let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("the forced abort fails the repair");
        assert!(
            matches!(&err, SchemaMigrationError::Storage(StorageError::BackendError { underlying }) if underlying.contains(message)),
            "the abort surfaces as BackendError ({tag}): {err:?}"
        );
        assert_eq!(observer.audit_columns(), columns, "the split and reason columns roll back ({tag})");
        let conn = raw(&db.0);
        assert_eq!(audit_index_names(&conn), indexes, "the packed-column index drops roll back ({tag})");
        assert_eq!(applied_at(&conn), ledger, "the ledger timestamp rolls back ({tag})");
        assert_eq!(packed_value(&conn, sentinel.event), hlc, "the sentinel row is unchanged ({tag})");
        assert_eq!(observer.audit_rows(), 1, "no row is added or removed ({tag})");
        assert_eq!((observer.data_version(), observer.schema_version()), versions, "no repair commit ({tag})");
    }
}

#[test]
fn push1_outer_rollback_restores_all_legacy_steps() {
    let db = TempDb::new("outer");
    let sentinel = pre_push1_estate(&db.0, true);
    raw(&db.0).execute_batch(BLOB_DDL).expect("the blob table the caller writes to");
    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let columns = observer.audit_columns();
    let versions = (observer.data_version(), observer.schema_version());
    let (indexes, ledger, hlc) = {
        let conn = raw(&db.0);
        (audit_index_names(&conn), applied_at(&conn), packed_value(&conn, sentinel.event))
    };

    let mut inside: Option<(Result<AuditChronologyRepairReport, SchemaMigrationError>, Vec<String>, (i64, i64))> = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.blob_store().put(OUTER_KEY, b"outer")?;
        let report = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS);
        inside = Some((report, observer.audit_columns(), (observer.data_version(), observer.schema_version())));
        Err(StorageError::BackendError { underlying: "pk-push1 caller rollback".into() })
    });
    assert!(outcome.is_err(), "the caller's block failed, so its transaction rolled back");
    let (report, seen, seen_versions) = inside.expect("the caller's block ran");
    assert!(
        matches!(&report, Ok(r) if r.rows_repaired == 1),
        "the repair inside the caller's transaction finds the packed-only row: {report:?}"
    );
    assert_eq!(seen, columns, "the repair commits nothing while the caller's transaction is open");
    assert_eq!(seen_versions, versions, "the observer sees no commit while the caller's transaction is open");

    let conn = raw(&db.0);
    let outer: i64 = conn
        .query_row(r#"SELECT COUNT(*) FROM "_storagekit_blobs" WHERE "key" = ?1"#, params![OUTER_KEY], |r| r.get(0))
        .expect("count the caller's write");
    assert_eq!(outer, 0, "the caller's write is absent after the rollback");
    assert_eq!(observer.audit_columns(), columns, "the split and reason columns roll back with the caller");
    assert_eq!(audit_index_names(&conn), indexes, "the packed-column index drops roll back with the caller");
    assert_eq!(applied_at(&conn), ledger, "the ledger timestamp rolls back with the caller");
    assert_eq!(packed_value(&conn, sentinel.event), hlc, "the packed-only row is unchanged");
    assert_eq!(
        (observer.data_version(), observer.schema_version()),
        versions,
        "the caller's rollback leaves no commit"
    );
}

#[test]
fn push1_repeat_and_healthy_write_nothing() {
    let healthy = TempDb::new("push1_healthy");
    let seeded = healthy_estate(&healthy.0);
    let storage = storage_at(&healthy.0);
    let notices = repair_receivers(&storage);
    assert_repeat_writes_nothing(&storage, &healthy.0, &seeded);
    assert_no_notice(&notices);

    let legacy = TempDb::new("push1_legacy");
    let sentinel = pre_push1_estate(&legacy.0, true);
    let storage = storage_at(&legacy.0);
    let notices = repair_receivers(&storage);
    let first = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS);
    assert!(
        matches!(&first, Ok(r) if r.rows_repaired == 1),
        "the first repair applies the legacy steps and recovers the packed-only row: {first:?}"
    );
    assert_no_notice(&notices);
    assert_repeat_writes_nothing(&storage, &legacy.0, std::slice::from_ref(&sentinel));
    assert_no_notice(&notices);
}

#[test]
fn now_canonical_epoch_refuses_before_mutation() {
    let damaged = TempDb::new("epoch_damaged");
    pre_push1_estate(&damaged.0, true);
    assert_epoch_now_refused(&damaged.0, "damaged");
    let healthy = TempDb::new("epoch_healthy");
    healthy_estate(&healthy.0);
    assert_epoch_now_refused(&healthy.0, "healthy");
}
