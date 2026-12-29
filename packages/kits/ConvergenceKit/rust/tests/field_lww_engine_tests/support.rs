use std::collections::BTreeMap;
use std::sync::Arc;
use persistence_kit::{
    inmemory::InMemoryStorage, Column, ColumnDeclaration, ColumnType, SchemaDeclaration,
    Storage, StoragePredicate, TableDeclaration, TypedValue,
};
use substrate_types::hlc::HLC;
use convergence_kit::{
    ColumnHLCMap, ConflictPolicy, FederationRelay, FederationSyncEngine, LocalIdentity,
    PackedHLC, SyncDirection, SyncEngine, SyncEventKind, SyncManifest, SyncRecord,
    SyncValueMap, SyncedTable,
};
use uuid::Uuid;

// ----- helpers ---------------------------------------------------------------

pub(super) fn make_storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    // Schema for the "notes" table: id (UUID PK), title (TEXT), body (TEXT).
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "notes",
            vec![
                ColumnDeclaration::new("id",    ColumnType::Uuid),
                ColumnDeclaration::new("title", ColumnType::Text),
                ColumnDeclaration::new("body",  ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open notes schema");
    storage
}

pub(super) fn flww_manifest() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("notes", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::FieldLevelLWW)],
    )
}

/// Pair two engines sharing the same relay; each with its own storage.
pub(super) fn make_pair(
    storage_a: Arc<dyn Storage>,
    storage_b: Arc<dyn Storage>,
) -> (FederationSyncEngine, FederationSyncEngine) {
    let relay = Arc::new(FederationRelay::new());
    let id_a  = Arc::new(LocalIdentity::generate());
    let id_b  = Arc::new(LocalIdentity::generate());
    let mut eng_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut eng_b = FederationSyncEngine::new(id_b, relay);
    eng_a.enable(flww_manifest(), storage_a).unwrap();
    eng_b.enable(flww_manifest(), storage_b).unwrap();
    let family = convergence_kit::HyperplaneFamilySpec::new(7);
    eng_a.pair(&eng_b, family).unwrap();
    eng_b.pair(&eng_a, family).unwrap();
    (eng_a, eng_b)
}

/// Build a fieldLevelLWW SyncRecord that carries per-column HLCs.
///
/// `values` is a slice of (column_name, TypedValue) pairs.
/// `col_hlc_time` is the physical time to stamp all columns with;
/// `row_hlc_time` is the row-grain HLC physical time.
pub(super) fn make_flww_record(
    row_id: Uuid,
    values: &[(&str, TypedValue)],
    col_hlc_time: i64,
    row_hlc_time: i64,
) -> SyncRecord {
    let mut btree: BTreeMap<String, TypedValue> = BTreeMap::new();
    btree.insert("id".to_string(), TypedValue::Uuid(row_id));
    let mut hlc_entries = BTreeMap::new();
    for (col, val) in values {
        btree.insert(col.to_string(), val.clone());
        hlc_entries.insert(
            col.to_string(),
            PackedHLC { physical_time: col_hlc_time, logical_count: 0, node_id: 1 },
        );
    }
    let mut record = SyncRecord::new(
        "notes",
        SyncEventKind::Update,
        row_id,
        Some(SyncValueMap::from_typed(btree)),
        HLC::new(row_hlc_time, 0, 1),
        1,
        "test-kit",
    );
    record.column_hlcs = Some(ColumnHLCMap { entries: hlc_entries });
    record
}

pub(super) fn make_delete_record(row_id: Uuid, hlc_time: i64) -> SyncRecord {
    let mut record = SyncRecord::new(
        "notes",
        SyncEventKind::Delete,
        row_id,
        None,
        HLC::new(hlc_time, 0, 1),
        1,
        "test-kit",
    );
    record.sync_deleted = Some(true);
    record
}

/// Read a text column value from a row in `notes`: `None` when the row or the
/// column is absent. A read error fails the test rather than reading as absence.
pub(super) fn read_col(storage: &Arc<dyn Storage>, row_id: Uuid, col: &str) -> Option<String> {
    let pred = StoragePredicate::Eq(
        Column::new("notes", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = storage.row_store().query("notes", Some(&pred), &[], None, None).expect("query notes");
    let row = rows.into_iter().next()?;
    match row.get(col)? {
        TypedValue::Text(s) => Some(s.clone()),
        _ => None,
    }
}

pub(super) fn row_exists(storage: &Arc<dyn Storage>, row_id: Uuid) -> bool {
    let pred = StoragePredicate::Eq(
        Column::new("notes", "id"),
        TypedValue::Uuid(row_id),
    );
    storage.row_store().count("notes", Some(&pred)).expect("count notes") > 0
}
