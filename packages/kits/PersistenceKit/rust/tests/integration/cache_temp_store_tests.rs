//! Connection-local SQLite cache and temporary-store settings.

use persistence_kit::{
    sqlite_open_v2, BackendConfiguration, EstateConfiguration, InstallKeyBackup, SqliteShard,
    SqliteStorage, SqliteTempStore, Storage,
};
use uuid::Uuid;

use crate::common::ScratchDir;

fn configuration(scratch: &ScratchDir) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(scratch.path().join("backup")))
}

fn pragmas(storage: &SqliteStorage) -> (i64, i64) {
    (storage.pragma_i64("cache_size").unwrap(), storage.pragma_i64("temp_store").unwrap())
}

fn shard_pragmas(shard: &SqliteShard) -> (i64, i64) {
    (shard.pragma_i64("cache_size").unwrap(), shard.pragma_i64("temp_store").unwrap())
}

#[test]
fn new_with_negative_cache_size_and_memory_temp_store() {
    let scratch = ScratchDir::new("pk_cache_negative");
    let config = configuration(&scratch)
        .with_sqlite_cache_size(-8192)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    let storage = SqliteStorage::new(config).unwrap();
    assert_eq!(pragmas(&storage), (-8192, 2));
}

#[test]
fn new_with_positive_cache_size_and_memory_temp_store() {
    let scratch = ScratchDir::new("pk_cache_positive");
    let config = configuration(&scratch)
        .with_sqlite_cache_size(1234)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    let storage = SqliteStorage::new(config).unwrap();
    assert_eq!(pragmas(&storage), (1234, 2));
}

#[test]
fn new_with_unset_options_uses_sqlite_defaults() {
    let scratch = ScratchDir::new("pk_cache_defaults");
    let config = configuration(&scratch);
    assert_eq!(config.sqlite_cache_size, None);
    assert_eq!(config.sqlite_temp_store, SqliteTempStore::SqliteDefault);
    assert_eq!(SqliteTempStore::default(), SqliteTempStore::SqliteDefault);
    let storage = SqliteStorage::new(config).unwrap();
    assert_eq!(pragmas(&storage), (-2000, 0));
}

#[test]
fn admit_defers_options_until_activate() {
    let scratch = ScratchDir::new("pk_cache_admit");
    let conn = sqlite_open_v2(scratch.file("estate.sqlite"), rusqlite::OpenFlags::default())
        .unwrap()
        .unwrap();
    conn.execute_batch("CREATE TABLE fixture (id INTEGER PRIMARY KEY)").unwrap();
    drop(conn);
    let config = configuration(&scratch)
        .with_sqlite_cache_size(-8192)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    let storage = SqliteStorage::admit(config).unwrap().unwrap();
    assert_eq!(pragmas(&storage), (-2000, 0));
    storage.activate().unwrap();
    assert_eq!(pragmas(&storage), (-8192, 2));
}

#[test]
fn maintenance_keeps_options_on_the_connection() {
    let scratch = ScratchDir::new("pk_cache_maintenance");
    let config = configuration(&scratch)
        .with_sqlite_cache_size(-8192)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    let storage = SqliteStorage::new(config).unwrap();
    assert_eq!(pragmas(&storage), (-8192, 2));
    storage.perform_maintenance(None, None).unwrap();
    assert_eq!(pragmas(&storage), (-8192, 2));
}

#[test]
fn shard_create_applies_options() {
    let scratch = ScratchDir::new("pk_cache_shard");
    let config = configuration(&scratch)
        .with_sqlite_cache_size(-8192)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    let shard = SqliteShard::create(&scratch.file("shard.sqlite"), &config).unwrap();
    assert_eq!(shard_pragmas(&shard), (-8192, 2));
}

#[test]
fn cache_size_alone_leaves_temp_store_default() {
    let scratch = ScratchDir::new("pk_cache_only");
    let storage = SqliteStorage::new(configuration(&scratch).with_sqlite_cache_size(-8192)).unwrap();
    assert_eq!(pragmas(&storage), (-8192, 0));
}

#[test]
fn memory_temp_store_alone_leaves_cache_size_default() {
    let scratch = ScratchDir::new("pk_temp_only");
    let storage = SqliteStorage::new(
        configuration(&scratch).with_sqlite_temp_store(SqliteTempStore::Memory),
    ).unwrap();
    assert_eq!(pragmas(&storage), (-2000, 2));
}
