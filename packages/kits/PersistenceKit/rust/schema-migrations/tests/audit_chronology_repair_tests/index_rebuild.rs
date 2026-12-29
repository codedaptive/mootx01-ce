// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use super::estate_support::{Seeded, assert_chronology_healthy, assert_cursor_pages, assert_reads_back, fixture_seeded, historical_estate};
use super::observer_support::Observer;
use super::probe_support::{covering, integrity, literal_entries, stored};
use super::row_support::{Stored, at, expected_stored, insert_stored, packed};
use super::support::{CHRONO, CHRONO_DDL, INDEXES, LEGACY_TABLE, REPAIR_NOW_MS, ROW_CHRONO, ROW_CHRONO_DDL, TempDb, add_components, copy_historical_fixture, raw, storage_at};

#[test]
fn historical_partial_backfill_repairs_zero_sentinel_rows_and_rebuilds_chrono_indexes() {
    let db = TempDb::new("historical");
    let seeded = historical_estate(&db.0);

    {
        let conn = raw(&db.0);
        assert_ne!(integrity(&conn), "ok", "literal index entries must fail integrity_check");
        for (index, columns) in INDEXES {
            assert!(covering(&conn, index, columns), "{index} must be read as a covering projection");
            assert_eq!(literal_entries(&conn, index), 3, "{index} holds the literal entries of the three missed rows");
        }
    }

    let storage = storage_at(&db.0);
    let report = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair the historical estate");
    assert_eq!(
        report,
        AuditChronologyRepairReport {
            rows_repaired: 3,
            rebuilt_indexes: vec![CHRONO.to_owned(), ROW_CHRONO.to_owned()],
        }
    );
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
    assert_cursor_pages(&storage, &seeded);

    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let again = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("second repair");
    assert_eq!(again, AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() });
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repeated repair changes no row");
    assert_eq!(
        (observer.data_version(), observer.schema_version()),
        (data, schema),
        "a repeated repair commits nothing"
    );
}

#[test]
fn real_sql_null_components_recover_the_whole_tuple() {
    let db = TempDb::new("nulls");
    let conn = raw(&db.0);
    conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
    add_components(&conn, true);
    conn.execute_batch(CHRONO_DDL).expect("chrono index");
    conn.execute_batch(ROW_CHRONO_DDL).expect("row chrono index");
    let cases = [
        (Stored { hlc: Some(packed(at(1_000_000_000, 3, 2))), physical: None, logical: Some(3), node: Some(2) }, at(1_000_000_000, 3, 2)),
        (Stored { hlc: Some(packed(at(5, 9, 4))), physical: Some(5), logical: None, node: Some(4) }, at(5, 9, 4)),
        (Stored { hlc: Some(packed(at(6, 1, -3))), physical: Some(6), logical: Some(1), node: None }, at(6, 1, -3)),
        (Stored { hlc: Some(0), physical: None, logical: Some(0), node: Some(0) }, at(0, 0, 0)),
        (Stored { hlc: Some(0), physical: Some(0), logical: None, node: Some(0) }, at(0, 0, 0)),
        (Stored { hlc: Some(0), physical: Some(0), logical: Some(0), node: None }, at(0, 0, 0)),
    ];
    let seeded: Vec<Seeded> = cases
        .iter()
        .map(|&(s, expect)| {
            let (event, row) = insert_stored(&conn, s);
            Seeded { event, row, hlc: expect }
        })
        .collect();
    drop(conn);

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair the NULL components"),
        AuditChronologyRepairReport { rows_repaired: 6, rebuilt_indexes: Vec::new() }
    );
    let conn = raw(&db.0);
    for s in &seeded {
        assert_eq!(stored(&conn, s.event), expected_stored(s.hlc), "whole tuple restored for {}", s.event);
    }
    drop(conn);
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}

#[test]
fn complete_full_width_and_physical_zero_tuples_are_preserved() {
    let db = TempDb::new("intact");
    let conn = copy_historical_fixture(&db.0, "SENTINEL_RUST");
    let mut seeded = fixture_seeded("SENTINEL_RUST", &[at(1_000_000_000, 0, 1)]);
    for h in [at(1_790_000_000_000, 65_535, 127), at(0, 65_535, 127), at(0, 0, 0)] {
        let (event, row) = insert_stored(&conn, Stored::of(h));
        seeded.push(Seeded { event, row, hlc: h });
    }
    drop(conn);

    let storage = storage_at(&db.0);
    assert_eq!(
        repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair"),
        AuditChronologyRepairReport {
            rows_repaired: 1,
            rebuilt_indexes: vec![CHRONO.to_owned(), ROW_CHRONO.to_owned()],
        }
    );
    let conn = raw(&db.0);
    for s in &seeded[1..] {
        assert_eq!(stored(&conn, s.event), expected_stored(s.hlc), "intact tuple unchanged for {}", s.event);
    }
    drop(conn);
    assert_chronology_healthy(&db.0);
    assert_reads_back(&storage, &seeded);
}
