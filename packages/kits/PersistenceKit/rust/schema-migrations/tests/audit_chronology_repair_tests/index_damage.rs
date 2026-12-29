// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use persistence_kit::Storage;
use super::estate_support::{Seeded, assert_chronology_healthy, assert_reads_back, fixture_seeded, healthy_estate};
use super::observer_support::Observer;
use super::probe_support::{covering, literal_entries, stored};
use super::row_support::{Stored, at, event_at, insert_stored, packed};
use super::support::{CHRONO, CHRONO_DDL, LEGACY_TABLE, REPAIR_NOW_MS, ROW_CHRONO, ROW_CHRONO_COLUMNS, ROW_CHRONO_DDL, TempDb, add_components, audit_schema, copy_historical_fixture, dqs_off, raw, storage_at};

#[test]
fn healthy_repair_is_no_op_with_no_writes() {
    let db = TempDb::new("healthy");
    let storage = storage_at(&db.0);
    storage.open(&audit_schema()).expect("ordinary open of a fresh estate");
    storage
        .audit_log()
        .append_batch(vec![
            event_at(at(1_790_000_000_000, 65_535, 127)),
            event_at(at(0, 9, 3)),
            event_at(at(0, 0, 0)),
        ])
        .expect("append");
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    for _ in 0..2 {
        assert_eq!(
            repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair a healthy estate"),
            AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() }
        );
    }
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair changes no row");
    assert_eq!(
        (observer.data_version(), observer.schema_version()),
        (data, schema),
        "the repair commits nothing"
    );
}

#[test]
fn one_stale_index_reports_only_that_index() {
    let db = TempDb::new("one_stale");
    let conn = copy_historical_fixture(&db.0, "STALE_ROW_RUST");
    let seeded = fixture_seeded("STALE_ROW_RUST", &[
        at(0, 0, 0), at(0, 0, 0), at(1_790_000_000_000, 7, 1),
    ]);
    assert_eq!(literal_entries(&conn, ROW_CHRONO), 2, "the row index holds the literal entries");
    assert_eq!(literal_entries(&conn, CHRONO), 0, "the chronological index is correct");
    drop(conn);

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair"),
        AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: vec![ROW_CHRONO.to_owned()] }
    );
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}

#[test]
fn row_only_damage_leaves_indexes_untouched_and_counts_rows() {
    let db = TempDb::new("row_only");
    let conn = raw(&db.0);
    conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
    add_components(&conn, false);
    conn.execute_batch(CHRONO_DDL).expect("chrono index");
    conn.execute_batch(ROW_CHRONO_DDL).expect("row chrono index");
    dqs_off(&conn);
    let mut seeded = Vec::new();
    for h in [at(1_000_000_000, 0, 1), at(0, 4, 0)] {
        let (event, row) = insert_stored(&conn, Stored { hlc: Some(packed(h)), physical: Some(0), logical: Some(0), node: Some(0) });
        seeded.push(Seeded { event, row, hlc: h });
    }
    let intact = at(1_790_000_000_000, 7, 1);
    let (event, row) = insert_stored(&conn, Stored::of(intact));
    seeded.push(Seeded { event, row, hlc: intact });
    drop(conn);

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair"),
        AuditChronologyRepairReport { rows_repaired: 2, rebuilt_indexes: Vec::new() }
    );
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}

#[test]
fn missing_chrono_index_is_recreated_and_reported() {
    let db = TempDb::new("missing");
    let seeded = healthy_estate(&db.0);
    raw(&db.0)
        .execute_batch(r#"DROP INDEX "_storagekit_audit_chrono""#)
        .expect("drop the chronological index");

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair"),
        AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: vec![CHRONO.to_owned()] }
    );
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}

#[test]
fn structurally_wrong_index_is_rebuilt() {
    let db = TempDb::new("wrong_shape");
    let seeded = healthy_estate(&db.0);
    let conn = raw(&db.0);
    conn.execute_batch(
        r#"DROP INDEX "_storagekit_audit_row_chrono";
           CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time")"#,
    )
    .expect("recreate the row index with the wrong columns");
    assert!(!covering(&conn, ROW_CHRONO, ROW_CHRONO_COLUMNS), "the wrong index is not a covering scan");
    drop(conn);

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair"),
        AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: vec![ROW_CHRONO.to_owned()] }
    );
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}
