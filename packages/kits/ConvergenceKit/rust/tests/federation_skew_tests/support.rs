use std::sync::Arc;
use convergence_kit::{
    ConflictPolicy, FederationSyncEngine, HyperplaneFamilySpec, SyncDirection, SyncEventKind,
    SyncManifest, SyncRecord, SyncedTable,
};
use persistence_kit::{
    inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage,
    TableDeclaration,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ─── shared helpers ────────────────────────────────────────────────────────────

/// Create a minimal in-memory storage with a single "drawers" table.
/// Must match the table used in SyncRecord so apply_record can upsert.
pub(super) fn make_storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![ColumnDeclaration::new("id", ColumnType::Uuid)],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open drawers schema");
    storage
}

/// Manifest at schema_version=1 with bidirectional RemoteWins on "drawers".
/// RemoteWins is used to keep tombstone tests simple (no HLC gate).
pub(super) fn manifest_v1() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("drawers", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::RemoteWins)],
    )
}

/// Manifest at schema_version=2; otherwise identical to manifest_v1.
pub(super) fn manifest_v2() -> SyncManifest {
    let mut m = manifest_v1();
    m.schema_version = 2;
    m
}

/// SyncRecord with schema_version=2 (simulates a sender at a higher schema).
pub(super) fn record_v2(row_key: Uuid) -> SyncRecord {
    SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        row_key,
        None,
        HLC { physical_time: 100, logical_count: 0, node_id: 1 },
        2, // future schema
        "test-kit",
    )
}

/// SyncRecord with schema_version=1 (sender and receiver on same version).
pub(super) fn record_v1_insert(row_key: Uuid, physical_time: i64) -> SyncRecord {
    SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        row_key,
        None,
        HLC { physical_time, logical_count: 0, node_id: 1 },
        1, // matches receiver schema
        "test-kit",
    )
}

/// Tombstone (Delete) at schema_version=1 with the given HLC.
pub(super) fn record_v1_delete(row_key: Uuid, physical_time: i64) -> SyncRecord {
    SyncRecord::new(
        "drawers",
        SyncEventKind::Delete,
        row_key,
        None,
        HLC { physical_time, logical_count: 0, node_id: 1 },
        1,
        "test-kit",
    )
}

/// Pair two engines symmetrically on a shared relay.
pub(super) fn pair_engines(
    a: &mut FederationSyncEngine,
    b: &mut FederationSyncEngine,
) {
    let family = HyperplaneFamilySpec::new(42);
    a.pair(b, family.clone()).unwrap();
    b.pair(a, family).unwrap();
}
