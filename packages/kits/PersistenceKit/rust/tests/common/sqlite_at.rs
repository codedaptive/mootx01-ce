use persistence_kit::{BackendConfiguration, EstateCacheConfig, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

pub fn sqlite_at(path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    SqliteStorage::new(config).expect("sqlite storage")
}
