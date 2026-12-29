use persistence_kit::{BackendConfiguration, EstateCacheConfig, EstateConfiguration, SqliteStorage, Storage};
use uuid::Uuid;

use super::items_schema::items_schema;
use super::raw_sqlite::raw_sqlite;
use super::rows::rows;
use super::{ScratchDir, Scratched};

pub fn sqlite_estate(raw_sql: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new("pk_undeclared_sqlite");
    let path = dir.file("estate.sqlite");
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    storage.open(&items_schema()).expect("open schema");
    for row in rows() {
        storage.row_store().insert("items", row).expect("insert");
    }
    raw_sqlite(&path).execute_batch(raw_sql).expect("fixture SQL");
    Scratched::new(storage, dir)
}
