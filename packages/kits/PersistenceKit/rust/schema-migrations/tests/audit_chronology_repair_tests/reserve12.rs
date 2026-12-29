// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use uuid::Uuid;
use crate::support::ScratchDir;
use crate::historical_fixtures;

use super::estate_support::{Seeded, assert_chronology_healthy, assert_reads_back};
use super::legacy_estate_support::assert_repeat_writes_nothing;
use super::reserve12_probe_support::{assert_reserve12_historical, assert_reserve12_restored};
use super::reserve12_support::{
    RESERVE12_EVENT_1, RESERVE12_EVENT_2, RESERVE12_ROW_1, RESERVE12_ROW_2,
};
use super::row_support::at;
use super::support::{CHRONO, REPAIR_NOW_MS, ROW_CHRONO, raw, storage_at};

#[test]
fn historical_reserve12_fixture_repairs_exactly() {
    let source = historical_fixtures::fixture_path("RESERVE12");
    assert!(
        source.exists(),
        "NEW VECTOR missing: {} is not checked in (pk-reserve12-fixture)",
        source.display()
    );
    let source_bytes = std::fs::read(&source).expect("read the checked-in RESERVE12 bytes");
    assert!(source_bytes.starts_with(b"SQLite format 3\0"), "the fixture is plaintext SQLite");
    assert_eq!(source_bytes.get(20).copied(), Some(12), "header byte 20 reserves 12 bytes per page");

    let scratch = ScratchDir::new("pk_reserve12");
    let scratch_dir = scratch.path().to_path_buf();
    let path = scratch.file();
    std::fs::copy(&source, &path).expect("copy the RESERVE12 bytes into scratch");
    assert!(
        std::fs::read(&path).expect("read the scratch copy") == source_bytes,
        "the scratch copy is byte-identical to the source"
    );

    let conn = raw(&path);
    historical_fixtures::assert_dqs(&conn, false, "the routed reopen of the RESERVE12 copy");
    assert_reserve12_historical(&conn);
    drop(conn);

    let storage = storage_at(&path);
    assert!(!storage.repair_connection_accepts_double_quoted_strings(), "DQS is off before the repair");
    let report = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("the explicit repair of the RESERVE12 estate");
    assert_eq!(
        report,
        AuditChronologyRepairReport {
            rows_repaired: 2,
            rebuilt_indexes: vec![CHRONO.to_owned(), ROW_CHRONO.to_owned()],
        }
    );
    assert!(!storage.repair_connection_accepts_double_quoted_strings(), "DQS is off after the repair");

    let conn = raw(&path);
    assert_reserve12_restored(&conn);
    drop(conn);
    assert_chronology_healthy(&path);

    let seeded = vec![
        Seeded {
            event: Uuid::parse_str(RESERVE12_EVENT_1).expect("a RESERVE12 event id"),
            row: Uuid::parse_str(RESERVE12_ROW_1).expect("a RESERVE12 row id"),
            hlc: at(1_000_000_000_000, 3, 7),
        },
        Seeded {
            event: Uuid::parse_str(RESERVE12_EVENT_2).expect("a RESERVE12 event id"),
            row: Uuid::parse_str(RESERVE12_ROW_2).expect("a RESERVE12 row id"),
            hlc: at(42, 1, 2),
        },
    ];
    assert_reads_back(&storage, &seeded);
    assert_repeat_writes_nothing(&storage, &path, &seeded);

    assert!(std::fs::read(&source).expect("reread the checked-in source") == source_bytes, "the source bytes are unchanged");
    drop(storage);
    drop(scratch);
    assert!(!scratch_dir.exists(), "the scratch directory is removed once the estate is closed");
}
