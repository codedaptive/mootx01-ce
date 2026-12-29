// Shared setup for the estate-preference-table tests: the fixture clock, the
// canned key, the in-memory and SQLite tables, scratch paths and the audit
// reader.

use std::sync::Arc;

use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, Storage};

pub(super) const NOW: i64 = 1_790_000_000_000;
/// A canned stand-in for a TypeSafe key: distinctive bytes to scan for.
pub(super) const CANNED_KEY: &str = "fixture-jev-key-NOT-REAL-7f3a9c";

pub(super) fn memory_table() -> (EstatePreferenceTable, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> =
        Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)));
    (EstatePreferenceTable::new(Arc::clone(&storage)), storage)
}

pub(super) fn sqlite_at(path: &std::path::Path, encryption: EstateEncryptionConfig) -> persistence_kit::StorageResult<SqliteStorage> {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    config.encryption_config = encryption;
    SqliteStorage::new(config)
}

/// A database path in a scratch directory; the directory goes when the
/// returned guard drops, pass or panic.
pub(super) fn fresh_path() -> (crate::scratch::ScratchDir, std::path::PathBuf) {
    let dir = crate::scratch::ScratchDir::new("estate-prefs");
    let path = dir.join("estate.db");
    (dir, path)
}

/// Every audit event in `storage`, oldest first.
pub(super) fn audit_events(storage: &Arc<dyn Storage>) -> Vec<persistence_kit::AuditEvent> {
    storage.audit_log().iterate(None, None, 1_000).unwrap()
}
