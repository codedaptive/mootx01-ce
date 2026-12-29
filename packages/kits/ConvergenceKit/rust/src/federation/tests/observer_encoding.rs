// codechi:test rit
//! An observer change that fails to encode is withheld, not retracted, and the worker continues.

use super::*;
use super::support::*;

#[test]
fn observer_encoding_failure_withholds_without_retracting_and_continues() {
    const TABLE: &str = "observer_encoding_refusal_items";
    const SECRET: &str = "private-observer-value-must-not-be-logged";
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new(
        "observer-encoding-test-kit",
        1,
        vec![TableDeclaration::new(
            TABLE,
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("at", ColumnType::Timestamp),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    )).unwrap();
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()),
        Arc::new(FederationRelay::new()),
    );
    engine.enable(SyncManifest::new(
        "observer-encoding-test-kit",
        1,
        "observer-encoding-zone",
        vec![SyncedTable::new(TABLE, "id")
            .with_conflict_policy(ConflictPolicy::FieldLevelLWW)],
    ), storage.clone()).unwrap();
    let rows = storage.row_store();
    let write = |id: Uuid, timestamp: i64| {
        rows.upsert(TABLE, BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(id)),
            ("at".to_string(), TypedValue::Timestamp(timestamp)),
            ("note".to_string(), TypedValue::Text(SECRET.to_string())),
        ]), &["id".to_string()]).unwrap();
    };
    let queued = |id: Uuid| {
        fed_outbox_read_batch(&*rows, FED_OUTBOX_TABLE).unwrap().into_iter()
            .find(|entry| entry.table_name == TABLE && entry.row_key == id.to_string())
    };

    let good_key = Uuid::new_v4();
    write(good_key, 1_000);
    assert!(gap3_poll_until(|| queued(good_key).is_some()), "first valid change must queue");
    let good_entry = queued(good_key).unwrap();
    let good_sync_hlc = read_fed_sync_hlc(&rows, TABLE, &good_key).expect("side-table read");
    let good_column_hlcs = read_fed_column_hlcs(&rows, TABLE, &good_key).expect("side-table read");
    assert!(good_sync_hlc.is_some());
    assert!(!good_column_hlcs.is_empty());
    assert!(read_fed_tombstone_hlc(&rows, TABLE, &good_key).expect("side-table read").is_none());

    let invalid_key = Uuid::new_v4();
    write(invalid_key, i64::MAX);
    write(good_key, i64::MAX);
    let later_key = Uuid::new_v4();
    write(later_key, 2_000);
    // One table has one FIFO observer worker. Seeing this later valid entry
    // proves both invalid changes were processed, without a negative sleep.
    assert!(gap3_poll_until(|| queued(later_key).is_some()), "worker must continue after encoding refusals");
    engine.disable().unwrap();

    assert!(queued(invalid_key).is_none(), "fresh invalid change must not queue");
    assert!(read_fed_sync_hlc(&rows, TABLE, &invalid_key).expect("side-table read").is_none());
    assert!(read_fed_tombstone_hlc(&rows, TABLE, &invalid_key).expect("side-table read").is_none());
    assert!(read_fed_column_hlcs(&rows, TABLE, &invalid_key).expect("side-table read").is_empty());
    let preserved = queued(good_key).unwrap();
    assert_eq!(preserved.id, good_entry.id);
    assert_eq!(preserved.payload, good_entry.payload);
    assert_eq!(preserved.hlc_wire, good_entry.hlc_wire);
    assert_eq!(read_fed_sync_hlc(&rows, TABLE, &good_key).expect("side-table read"), good_sync_hlc);
    assert_eq!(read_fed_column_hlcs(&rows, TABLE, &good_key).expect("side-table read"), good_column_hlcs);
    assert!(read_fed_tombstone_hlc(&rows, TABLE, &good_key).expect("side-table read").is_none());
    assert!(queued(later_key).is_some());

    let lines: Vec<String> = OBSERVER_LOG_LINES.lock().unwrap().iter()
        .filter(|line| line.contains(TABLE)).cloned().collect();
    assert!(lines.iter().all(|line| !line.contains(SECRET)), "diagnostics must not expose row values");
    assert_eq!(lines.len(), 2, "each invalid observer change must report an encoding failure diagnostic");
    assert!(lines.iter().all(|line| line.contains("encoding failed")
        && line.contains("withheld, not retracted")));
}
