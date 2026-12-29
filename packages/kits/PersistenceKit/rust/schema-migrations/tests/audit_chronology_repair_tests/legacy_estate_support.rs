use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit_schema_migrations::AuditChronologyRepairReport;
use persistence_kit::{Storage, StorageEvent, TableChange};
use rusqlite::types::Value;
use std::collections::BTreeSet;
use std::sync::mpsc::{Receiver, TryRecvError};

use super::estate_support::{Seeded, assert_reads_back};
use super::legacy_support::{
    HLC_DDL, ROW_HLC_DDL, create_legacy_ledger, file_bytes, insert_ledger, legacy_without_reason,
};
use super::observer_support::Observer;
use super::row_support::{at, insert_legacy, packed};
use super::support::{REPAIR_NOW_MS, raw};

pub(super) fn pre_push1_estate(path: &str, with_ledger: bool) -> Seeded {
    let conn = raw(path);
    conn.execute_batch(&legacy_without_reason()).expect("legacy audit table without reason");
    let h = at(1_000_000_000, 0, 1);
    let (event, row) = insert_legacy(&conn, Some(packed(h)));
    conn.execute_batch(HLC_DDL).expect("the packed hlc index");
    conn.execute_batch(ROW_HLC_DDL).expect("the packed row index");
    if with_ledger {
        create_legacy_ledger(&conn);
        insert_ledger(&conn, "PkChronoRepair", Value::Integer(0));
    }
    Seeded { event, row, hlc: h }
}

pub(super) fn assert_repeat_writes_nothing(storage: &SqliteStorage, path: &str, seeded: &[Seeded]) {
    let observer = Observer::open(path);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let files = file_bytes(path);
    for _ in 0..2 {
        assert_eq!(
            repair_audit_chronology(storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repeat the repair"),
            AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: Vec::new() }
        );
    }
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repeated repair changes no row");
    assert_eq!(
        (observer.data_version(), observer.schema_version()),
        (data, schema),
        "the repeated repair commits nothing"
    );
    assert_eq!(file_bytes(path), files, "the repeated repair writes no file byte");
    assert_reads_back(storage, seeded);
}

pub(super) fn repair_receivers(storage: &SqliteStorage) -> Vec<Receiver<TableChange>> {
    let events = BTreeSet::from([StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]);
    let observer = storage.observer();
    ["_storagekit_audit", "_storagekit_migrations"]
        .into_iter()
        .map(|table| observer.observe(table, events.clone()).expect("register a repair observer"))
        .collect()
}

pub(super) fn assert_no_notice(receivers: &[Receiver<TableChange>]) {
    for receiver in receivers {
        let got = receiver.try_recv();
        assert!(matches!(got, Err(TryRecvError::Empty)), "the repair notifies no observer: {got:?}");
    }
}
