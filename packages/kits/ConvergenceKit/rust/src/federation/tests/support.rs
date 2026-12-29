//! Setup for the test groups of `federation::tests`: the helpers shared by
//! more than one group, then each group's own fixtures, so every group file
//! holds tests only; under the 300-line limit for test files.

use super::*;

pub(super) fn hlc(physical_time: i64, logical: i32, node: i32) -> PackedHLC {
    PackedHLC { physical_time, logical_count: logical, node_id: node }
}

pub(super) fn col_map(pairs: &[(&str, PackedHLC)]) -> ColumnHLCMap {
    let mut entries = BTreeMap::new();
    for (col, h) in pairs {
        entries.insert(col.to_string(), *h);
    }
    ColumnHLCMap { entries }
}

pub(super) fn make_n1_storage() -> Arc<dyn Storage> {
    use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "n1-test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open items schema");
    ensure_fed_sync_meta_table(&*storage).expect("ensure_fed_sync_meta_table");
    storage
}

/// Poll (bounded, no busy-spin) until `condition` is true or the deadline
/// passes. The observer worker runs on a background thread, so the write
/// and the resulting outbox/column-HLC persistence are not synchronous
/// with the test's main thread.
pub(super) fn gap3_poll_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    loop {
        if condition() { return true; }
        if std::time::Instant::now() >= deadline { return false; }
        std::thread::sleep(Duration::from_millis(10));
    }
}

// ── atomicity ────────────────────────────────────────────────────────────

#[derive(Debug)]
pub(super) struct ForcedFailure;
impl std::fmt::Display for ForcedFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "forced failure (atomicity test)")
    }
}
impl std::error::Error for ForcedFailure {}

// ── tombstone GC test helpers ────────────────────────────────────────────

/// Fresh storage with `_fed_sync_meta` (and `_fed_sync_meta_cols`) initialised.
pub(super) fn make_gc_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table");
    s
}

/// Count rows in `_fed_sync_meta` matching a predicate.
fn count_meta_rows(row_store: &Arc<dyn RowStore>, predicate: Option<&StoragePredicate>) -> usize {
    row_store
        .query(FED_SYNC_META_TABLE, predicate, &[], None, None)
        .map(|r| r.len())
        .expect("query _fed_sync_meta")
}

/// Count tombstone rows (`is_deleted = 1`) in `_fed_sync_meta`.
pub(super) fn count_tombstones(row_store: &Arc<dyn RowStore>) -> usize {
    let pred = StoragePredicate::Eq(
        Column::new(FED_SYNC_META_TABLE.to_string(), "is_deleted".to_string()),
        TypedValue::Int(1),
    );
    count_meta_rows(row_store, Some(&pred))
}

// ── local write HLC (gap3) ───────────────────────────────────────────────

pub(super) fn gap3_make_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "gap3-test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    );
    s.open(&schema).expect("open items schema");
    s
}

pub(super) fn gap3_manifest() -> SyncManifest {
    SyncManifest::new(
        "gap3-test-kit",
        1,
        "gap3-zone",
        vec![SyncedTable::new("items", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::FieldLevelLWW)],
    )
}

pub(super) fn gap3_write_row(storage: &Arc<dyn Storage>, row_id: Uuid, note: &str) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(row_id));
    values.insert("note".to_string(), TypedValue::Text(note.to_string()));
    storage
        .row_store()
        .upsert("items", values, &["id".to_string()])
        .expect("upsert row");
}

pub(super) fn gap3_outbox_count(storage: &Arc<dyn Storage>) -> usize {
    storage
        .row_store()
        .query(FED_OUTBOX_TABLE, None, &[], None, None)
        .map(|r| r.len())
        .expect("query _fed_outbox")
}

// ── merge ────────────────────────────────────────────────────────────────

pub(super) fn merge_value() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("title".into(), TypedValue::Text("incoming".into()))])
}

// ── payload predicate ────────────────────────────────────────────────────

pub(super) fn assert_payload_predicate(key: Uuid, payload: TypedValue, extra: Option<TypedValue>) {
    let StoragePredicate::In(column, values) = payload_row_predicate("items", "id", key, &payload) else {
        panic!("expected IN predicate");
    };
    assert_eq!(column, Column::new("items", "id"));
    let mut expected = vec![TypedValue::Uuid(key), TypedValue::Text(key.to_string()),
        TypedValue::Text(key.to_string().to_uppercase())];
    if let Some(value) = extra { expected.push(value); }
    assert_eq!(values, expected);
}

// ── _fed_pending_skew ────────────────────────────────────────────────────

/// 2026-01-01T00:00:00Z in milliseconds: the `now_ms` the received_at vectors pass in.
pub(super) const SKEW_NOW_MS: i64 = 1_767_225_600_000;

/// Fresh storage with the federation schema, including `_fed_pending_skew`.
pub(super) fn make_skew_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table");
    s
}

/// A tombstone on `items` at physical 1000, logical 0, the given node. The entry id
/// reads only the table, the row key and the HLC, so the payload does not matter.
pub(super) fn skew_record(row_key: Uuid, node_id: i32) -> SyncRecord {
    SyncRecord::new_tombstone("items", row_key,
        HLC { physical_time: 1000, logical_count: 0, node_id }, 1, "skew-id-kit")
}

/// Every row of `_fed_pending_skew`, unfiltered.
pub(super) fn skew_rows(row_store: &Arc<dyn RowStore>) -> Vec<persistence_kit::StorageRow> {
    row_store.query(FED_PENDING_SKEW_TABLE, None, &[], None, None).expect("query _fed_pending_skew")
}

/// The text value of `column` in a row, or a panic that names the column.
pub(super) fn text_of(row: &persistence_kit::StorageRow, column: &str) -> String {
    match row.get(column) {
        Some(TypedValue::Text(t)) => t.clone(),
        _ => panic!("column {column} is not text"),
    }
}

// ── resurrection guard (gap2) ────────────────────────────────────────────

pub(super) fn gap2_make_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "gap2-test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    );
    s.open(&schema).expect("open items schema");
    ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table");
    s
}

pub(super) fn gap2_synced_table() -> SyncedTable {
    SyncedTable::new("items", "id")
        .with_direction(SyncDirection::Bidirectional)
        .with_conflict_policy(ConflictPolicy::FieldLevelLWW)
}

pub(super) fn gap2_make_upsert(row_id: Uuid, note: &str, hlc_time: i64) -> SyncRecord {
    let hlc = HLC { physical_time: hlc_time, logical_count: 0, node_id: 1 };
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(row_id));
    values.insert("note".to_string(), TypedValue::Text(note.to_string()));
    let mut record = SyncRecord::new(
        "items",
        SyncEventKind::Update,
        row_id,
        Some(SyncValueMap::from_typed(values)),
        hlc,
        1,
        "gap2-test-kit",
    );
    let mut col_entries = BTreeMap::new();
    col_entries.insert("note".to_string(), PackedHLC::from(hlc));
    record.column_hlcs = Some(ColumnHLCMap { entries: col_entries });
    record
}

pub(super) fn gap2_make_tombstone(row_id: Uuid, hlc_time: i64) -> SyncRecord {
    let hlc = HLC { physical_time: hlc_time, logical_count: 0, node_id: 1 };
    SyncRecord::new_tombstone("items", row_id, hlc, 1, "gap2-test-kit")
}

pub(super) fn gap2_row_exists(storage: &Arc<dyn Storage>, row_id: Uuid) -> bool {
    let pred = StoragePredicate::Eq(
        Column::new("items".to_string(), "id".to_string()),
        TypedValue::Uuid(row_id),
    );
    storage.row_store().count("items", Some(&pred)).expect("count items") > 0
}

/// The row's `note`, or `None` when the row is absent. A read error fails
/// the test rather than reading as absence.
pub(super) fn gap2_row_note(storage: &Arc<dyn Storage>, row_id: Uuid) -> Option<String> {
    let pred = StoragePredicate::Eq(
        Column::new("items".to_string(), "id".to_string()),
        TypedValue::Uuid(row_id),
    );
    let rows = storage
        .row_store()
        .query("items", Some(&pred), &[], None, None)
        .expect("query items");
    match rows.into_iter().next()?.get("note")? {
        TypedValue::Text(s) => Some(s.clone()),
        _ => None,
    }
}

// ── timestamp unit ───────────────────────────────────────────────────────

/// Build an actual inbound record with seconds, without passing through the
/// outbound milliseconds conversion that could hide an inbound unit error.
pub(super) fn timestamp_unit_apply_fixture(policy: ConflictPolicy) -> (Arc<dyn Storage>, SyncedTable, SyncRecord) {
    use crate::SyncValueBox;
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new("timestamp-test", 1, vec![
        TableDeclaration::new("items", vec![
            ColumnDeclaration::new("id", ColumnType::Uuid),
            ColumnDeclaration::new("at", ColumnType::Timestamp),
        ], vec!["id".to_string()]),
    ])).expect("open timestamp schema");
    ensure_fed_sync_meta_table(&*storage).expect("open metadata schema");
    let table = SyncedTable::new("items", "id").with_conflict_policy(policy);
    let row_id = Uuid::new_v4();
    let hlc = HLC { physical_time: 500, logical_count: 0, node_id: 1 };
    let mut record = SyncRecord::new("items", SyncEventKind::Update, row_id,
        Some(SyncValueMap { entries: BTreeMap::from([
            ("id".to_string(), SyncValueBox::Uuid(row_id)),
            ("at".to_string(), SyncValueBox::Timestamp(1)),
        ]) }), hlc, 1, "timestamp-test");
    record.column_hlcs = Some(ColumnHLCMap {
        entries: BTreeMap::from([("at".to_string(), PackedHLC::from(hlc))]),
    });
    (storage, table, record)
}
