// Shared setup for estate_setting_tests: the fixed clock values, the
// in-memory table, the row-stamp reader and the SQLite storage opener.

use std::sync::Arc;

use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, Storage, StoragePredicate, TypedValue};

pub(super) const NOW: i64 = 1_790_000_000_000;
pub(super) const LATER: i64 = 1_790_000_600_000;

pub(super) fn memory_table() -> EstatePreferenceTable {
    EstatePreferenceTable::new(Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ))))
}

/// The `updated_at` of `key`'s table row, `None` when absent.
pub(super) fn stamp(storage: &dyn Storage, key: &str) -> Option<String> {
    let predicate = StoragePredicate::Eq(Column::new(EstatePreferenceTable::TABLE_NAME, "key"), TypedValue::Text(key.into()));
    let rows = storage.row_store().query(EstatePreferenceTable::TABLE_NAME, Some(&predicate), &[], None, None).unwrap();
    match rows.first().and_then(|row| row.get("updated_at")) {
        Some(TypedValue::Text(value)) => Some(value.clone()),
        _ => None,
    }
}

pub(super) fn sqlite_storage(path: &std::path::Path) -> Arc<dyn Storage> {
    Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
        ))
        .unwrap(),
    )
}
