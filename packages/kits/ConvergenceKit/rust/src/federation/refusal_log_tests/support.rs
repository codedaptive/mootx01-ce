//! Setup for `refusal_log_tests`: the refused-line capture that
//! `log_refused_record` writes to under test, the storage and the manifest.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{ColumnDeclaration, ColumnType, SchemaDeclaration, TableDeclaration};
use std::cell::RefCell;

thread_local! { pub(in crate::federation) static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }

pub(super) fn storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new("test-kit", 1, vec![TableDeclaration::new(
        "drawers", vec![ColumnDeclaration::new("id", ColumnType::Uuid)], vec!["id".to_string()])])).unwrap();
    storage
}
pub(super) fn manifest(kit: &str) -> SyncManifest {
    SyncManifest::new(kit, 1, "zone-test", vec![SyncedTable::new("drawers", "id")
        .with_direction(SyncDirection::Bidirectional).with_conflict_policy(ConflictPolicy::AppendOnly)])
}
