use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::estate_preference_table::EstatePreferenceTable;
use genius_locus_kit::{EstateBackend, EstateRecord, EstateRecordKind};
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;

fn sqlite_storage(path: &std::path::Path) -> Arc<dyn Storage> {
    Arc::new(persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    )).unwrap())
}

pub(super) fn sqlite_table(path: &std::path::Path) -> EstatePreferenceTable {
    EstatePreferenceTable::new(sqlite_storage(path))
}

pub(super) fn stamp(path: &std::path::Path, version: EstateFormatVersion) {
    EstateFormatStore::new(sqlite_storage(path)).stamp(version, 1_700_000_000_123).unwrap();
}

pub(super) fn registered(root: &std::path::Path, name: &str, with_database: bool) -> EstateRecord {
    let record = EstateRecord::with(name, &root.join(name), EstateRecordKind::Registered, EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    if with_database {
        sqlite_table(&record.database_path()).ensure().unwrap();
        stamp(&record.database_path(), EstateFormatVersion::CURRENT);
    }
    record
}
