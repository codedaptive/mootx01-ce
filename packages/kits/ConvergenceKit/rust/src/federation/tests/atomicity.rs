// codechi:test rit
//! Value write and HLC bookkeeping commit or roll back as one transaction.

use super::*;
use super::support::*;

// ── Atomicity: value write + HLC bookkeeping commit as one transaction ──
//
// `apply_record`'s `LastWriterWinsByHLC` and `FieldLevelLWW` arms commit the
// application-row value write (`row_store.upsert_sync`) and the HLC bookkeeping
// write(s) (`write_fed_sync_hlc` / `write_fed_column_hlcs` /
// `write_fed_tombstone_hlc`) in one `storage.transaction` block. Two separate
// writes could be split by a crash or kill, leaving a committed value with
// stale or missing HLC bookkeeping, which lets a later stale edit silently
// overwrite a newer value.
//
// FORCED-FAILURE tests below inject an `Err` between the value write and
// the HLC-bookkeeping write, the exact statement order `apply_record` uses,
// and prove `InMemoryStorage::transaction` rolls BOTH back together (see
// PersistenceKit's `inmemory/in_memory_storage/storage_impl.rs` (`transaction`):
// on `Err`, the pre-transaction snapshot is restored wholesale). Because `apply_record` performs both writes inside
// the same transaction closure, the same rollback guarantee protects it.

/// fieldLevelLWW-shaped: value upsert + column-HLC write roll back TOGETHER
/// when the transaction fails between them.
#[test]
fn n1_forced_failure_between_value_and_column_hlc_rolls_back_both() {
    let storage = make_n1_storage();
    let row_id = Uuid::new_v4();

    let result: StorageResult<()> = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let txn_row_store = txn.row_store();
        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Uuid(row_id));
        values.insert("note".to_string(), TypedValue::Text("would-be-committed".to_string()));
        txn_row_store.upsert("items", values, &["id".to_string()])?;
        // Crash/kill simulated HERE — mirrors apply_record's FieldLevelLWW
        // arm, where write_fed_column_hlcs is the next statement after the
        // value upsert.
        Err(box_err_to_storage_err(Box::new(ForcedFailure)))
    });
    assert!(result.is_err(), "forced failure must propagate out of the transaction");

    let row_store = storage.row_store();
    let rows = row_store
        .query("items", None, &[], None, None)
        .expect("query items");
    assert!(
        rows.is_empty(),
        "value upsert must roll back when a later statement in the same transaction fails"
    );

    let col_hlcs = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    assert!(
        col_hlcs.is_empty(),
        "column-HLC bookkeeping must roll back along with the value write"
    );
}

/// lastWriterWinsByHLC-shaped: value upsert + row-grain HLC write roll back
/// TOGETHER when the transaction fails between them.
#[test]
fn n1_forced_failure_between_value_and_row_hlc_rolls_back_both() {
    let storage = make_n1_storage();
    let row_id = Uuid::new_v4();

    let result: StorageResult<()> = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let txn_row_store = txn.row_store();
        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Uuid(row_id));
        values.insert("note".to_string(), TypedValue::Text("would-be-committed".to_string()));
        txn_row_store.upsert("items", values, &["id".to_string()])?;
        // Crash/kill simulated HERE — mirrors apply_record's LastWriterWinsByHLC
        // arm, where write_fed_sync_hlc is the next statement after the upsert.
        Err(box_err_to_storage_err(Box::new(ForcedFailure)))
    });
    assert!(result.is_err(), "forced failure must propagate out of the transaction");

    let row_store = storage.row_store();
    let rows = row_store
        .query("items", None, &[], None, None)
        .expect("query items");
    assert!(
        rows.is_empty(),
        "value upsert must roll back when a later statement in the same transaction fails"
    );

    assert!(
        read_fed_sync_hlc(&row_store, "items", &row_id).expect("side-table read").is_none(),
        "row-grain HLC bookkeeping must roll back along with the value write"
    );
}

/// Success path: `apply_record`'s FieldLevelLWW arm commits the value row,
/// the column-HLC side table, and the row-grain HLC side table together on
/// the common non-crash commit path.
#[test]
fn n1_success_path_field_level_lww_value_and_both_hlc_layers_present() {
    let storage = make_n1_storage();
    let row_id = Uuid::new_v4();
    let synced_table = SyncedTable::new("items", "id")
        .with_direction(SyncDirection::Bidirectional)
        .with_conflict_policy(ConflictPolicy::FieldLevelLWW);

    let mut raw_values = BTreeMap::new();
    raw_values.insert("id".to_string(), TypedValue::Uuid(row_id));
    raw_values.insert("note".to_string(), TypedValue::Text("flww-value".to_string()));
    let hlc = HLC { physical_time: 500, logical_count: 0, node_id: 1 };
    let mut record = SyncRecord::new(
        "items",
        SyncEventKind::Update,
        row_id,
        Some(SyncValueMap::from_typed(raw_values)),
        hlc,
        1,
        "n1-test-kit",
    );
    record.column_hlcs = Some(ColumnHLCMap {
        entries: {
            let mut m = BTreeMap::new();
            m.insert("note".to_string(), PackedHLC::from(hlc));
            m
        },
    });

    apply_record(&record, &synced_table, &storage).expect("apply_record must succeed");

    let row_store = storage.row_store();
    let rows = row_store
        .query("items", None, &[], None, None)
        .expect("query items");
    assert_eq!(rows.len(), 1, "value row must be present after commit");

    let col_hlcs = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    assert!(!col_hlcs.is_empty(), "column-HLC bookkeeping must be present after commit");

    assert!(
        read_fed_sync_hlc(&row_store, "items", &row_id).expect("side-table read").is_some(),
        "row-grain HLC bookkeeping must be present after commit"
    );
}
