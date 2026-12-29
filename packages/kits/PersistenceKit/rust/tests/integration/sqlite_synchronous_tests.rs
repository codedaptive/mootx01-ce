#![cfg(feature = "test-support")]

use crate::bulk_write_unwind_support::report_rows;
use crate::common::ScratchDir;
use persistence_kit::{
    sqlite_open_v2, BackendConfiguration, BulkWriteOptions, EstateConfiguration, InstallKeyBackup,
    SqliteShard, SqliteStorage, SqliteSynchronous, Storage,
};
use uuid::Uuid;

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

#[test]
fn new_sets_synchronous() {
    report_rows(&[("default", (false, 1)), ("full", (true, 2))], |name, (full, expected)| {
        let scratch = ScratchDir::new("pk_sync_new");
        let config = configuration(&scratch);
        let config = if full { config.with_sqlite_synchronous(SqliteSynchronous::Full) } else { config };
        let storage = SqliteStorage::new(config).unwrap();
        assert_eq!(storage.pragma_i64("synchronous").unwrap(), expected, "{name}");
        #[cfg(target_vendor = "apple")]
        if full {
            assert_eq!(storage.pragma_i64("fullfsync").unwrap(), 1, "{name}");
        }
    });
}

#[test]
fn activate_sets_full_synchronous() {
    let scratch = ScratchDir::new("pk_sync_activate");
    let conn = sqlite_open_v2(scratch.file("estate.sqlite"), rusqlite::OpenFlags::default())
        .unwrap().unwrap();
    conn.execute_batch("CREATE TABLE fixture (id INTEGER PRIMARY KEY)").unwrap();
    drop(conn);
    let config = configuration(&scratch).with_sqlite_synchronous(SqliteSynchronous::Full);
    let storage = SqliteStorage::admit(config).unwrap().unwrap();
    storage.activate().unwrap();
    assert_eq!(storage.pragma_i64("synchronous").unwrap(), 2);
    #[cfg(target_vendor = "apple")]
    assert_eq!(storage.pragma_i64("fullfsync").unwrap(), 1);
}

#[test]
fn shard_create_sets_full_synchronous() {
    let scratch = ScratchDir::new("pk_sync_shard");
    let config = configuration(&scratch).with_sqlite_synchronous(SqliteSynchronous::Full);
    let shard = SqliteShard::create(&scratch.file("shard.sqlite"), &config).unwrap();
    assert_eq!(shard.pragma_i64("synchronous").unwrap(), 2);
}

#[test]
fn relaxed_bulk_writes_restore_full_synchronous() {
    let scratch = ScratchDir::new("pk_sync_bulk");
    let config = configuration(&scratch).with_sqlite_synchronous(SqliteSynchronous::Full);
    let storage = SqliteStorage::new(config).unwrap();
    assert_eq!(storage.synchronous_level().unwrap(), 2);
    storage.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || {
        assert_eq!(storage.synchronous_level()?, 0);
        Ok(())
    }).unwrap();
    assert_eq!(storage.synchronous_level().unwrap(), 2);
}
