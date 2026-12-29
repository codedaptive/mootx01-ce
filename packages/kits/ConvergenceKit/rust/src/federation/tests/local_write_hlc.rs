// codechi:test rit
//! Local writes record a column-HLC baseline that outranks stale remote edits.

use super::*;
use super::support::*;

// ── Local writes are HLC-gated into the column HLC store ───────────────
//
// `start_observers`'s worker computes a `ColumnHLCMap` (via `change_to_record`)
// for fieldLevelLWW tables and ships it on the wire. The same map is persisted
// locally into `_fed_sync_meta_cols`, atomically with the outbox append, so a
// device's own local write gains a column-HLC baseline. Without that baseline,
// a later stale remote edit would win through `field_lww_merge`'s "no local
// HLC recorded" fallback (first write wins unconditionally).
//
// These tests exercise the real local-write path end-to-end: `enable()`
// spawns the observer background thread that handles a plain
// (non-echo-suppressed) row write, as a host app's local edit reaches the
// engine in production.

#[test]
fn gap3_local_write_records_column_hlc() {
    let storage = gap3_make_storage();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let identity = Arc::new(LocalIdentity::generate());
    let mut engine = FederationSyncEngine::new(identity, relay);
    engine.enable(gap3_manifest(), storage.clone()).unwrap();

    let row_id = Uuid::new_v4();
    let before = gap3_outbox_count(&storage);
    gap3_write_row(&storage, row_id, "local-edit");

    let observed = gap3_poll_until(|| gap3_outbox_count(&storage) > before);
    assert!(observed, "outbox must reflect the local write (observer must have run)");

    let row_store = storage.row_store();
    let column_hlcs = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    assert!(
        !column_hlcs.is_empty(),
        "local write must record a column-HLC baseline in _fed_sync_meta_cols"
    );
    assert!(
        column_hlcs.entries.get("note").is_some(),
        "note column's HLC must be recorded"
    );

    engine.disable().unwrap();
}

#[test]
fn gap3_local_write_survives_stale_remote_edit() {
    let storage = gap3_make_storage();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let identity = Arc::new(LocalIdentity::generate());
    let mut engine = FederationSyncEngine::new(identity, relay);
    engine.enable(gap3_manifest(), storage.clone()).unwrap();

    let row_id = Uuid::new_v4();

    // 1. Local write at HLC_local, via the REAL engine (its own observer
    // thread, hlc_generator, and the outbox-worker code).
    let before = gap3_outbox_count(&storage);
    gap3_write_row(&storage, row_id, "local-fresh");
    let observed = gap3_poll_until(|| gap3_outbox_count(&storage) > before);
    assert!(observed, "outbox must reflect the local write before the stale remote edit arrives");

    let row_store = storage.row_store();
    let local_column_hlcs = read_fed_column_hlcs(&row_store, "items", &row_id).expect("side-table read");
    let local_packed = *local_column_hlcs.entries.get("note").expect(
        "local write must have stamped a column HLC for 'note' — \
         without it this test cannot construct a definitely-older remote HLC",
    );
    let local_hlc: HLC = local_packed.into();

    // 2. THEN a stale remote edit at HLC_remote < HLC_local arrives, applied
    // directly through `apply_record` (mirrors how the tests in `atomicity.rs` and
    // the FieldLWW conformance tests exercise it) against the SAME storage.
    let stale_hlc = HLC {
        physical_time: (local_hlc.physical_time - 1_000).max(0),
        logical_count: 0,
        node_id: 999,
    };
    assert!(
        stale_hlc < local_hlc,
        "test precondition: constructed remote HLC must be strictly older than the local HLC"
    );

    let synced_table = gap3_manifest().tables[0].clone();
    let mut stale_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    stale_values.insert("id".to_string(), TypedValue::Uuid(row_id));
    stale_values.insert(
        "note".to_string(),
        TypedValue::Text("STALE-REMOTE-MUST-NOT-WIN".to_string()),
    );
    let mut stale_record = SyncRecord::new(
        "items",
        SyncEventKind::Update,
        row_id,
        Some(SyncValueMap::from_typed(stale_values)),
        stale_hlc,
        1,
        "gap3-test-kit",
    );
    let mut col_entries = BTreeMap::new();
    col_entries.insert("note".to_string(), PackedHLC::from(stale_hlc));
    stale_record.column_hlcs = Some(ColumnHLCMap { entries: col_entries });

    apply_record(&stale_record, &synced_table, &storage).expect("apply_record must succeed");

    // 3. The local value must survive. Without a column-HLC baseline for
    // "note", the first-write-wins fallback in `field_lww_merge` would treat
    // the stale remote edit as a first-ever write.
    let pred = StoragePredicate::Eq(
        Column::new("items".to_string(), "id".to_string()),
        TypedValue::Uuid(row_id),
    );
    let rows = row_store
        .query("items", Some(&pred), &[], None, None)
        .expect("query items");
    let note = rows.into_iter().next().and_then(|r| r.get("note").cloned());
    assert_eq!(
        note,
        Some(TypedValue::Text("local-fresh".to_string())),
        "local write must survive a stale remote edit that arrives afterward (money test)"
    );

    engine.disable().unwrap();
}
