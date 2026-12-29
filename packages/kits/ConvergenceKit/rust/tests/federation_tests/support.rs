use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use substrate_types::hlc::HLC;
use convergence_kit::{
    ConflictPolicy, SyncDirection, SyncEventKind, SyncManifest, SyncRecord, SyncedTable,
};
use uuid::Uuid;

pub(super) fn make_storage() -> Arc<dyn Storage> {
    use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    // Open a minimal schema so apply_record can upsert into "drawers".
    // InMemory requires tables to be declared before row operations.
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

pub(super) fn sample_manifest() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("drawers", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::AppendOnly)],
    )
}

pub(super) fn sample_record() -> SyncRecord {
    SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        Uuid::new_v4(),
        None,
        HLC { physical_time: 1, logical_count: 0, node_id: 1 },
        1,
        "test-kit",
    )
}
