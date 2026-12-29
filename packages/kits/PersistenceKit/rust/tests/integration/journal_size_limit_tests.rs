//! The SQLite `journal_size_limit` set on a storage's and a shard's own
//! connection. It opens real SQLite files, so it is an integration test.

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, InstallKeyBackup,
    SchemaDeclaration, SqliteEstateFileState, SqliteJournalFormat, SqliteShard, SqliteStorage,
    Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common::{ScratchDir, Scratched};

fn config(dir: &ScratchDir) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: dir.file("estate.sqlite"),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(dir.path().join("key-backup")))
}

fn fresh_storage(tag: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new(tag);
    let storage = SqliteStorage::new(config(&dir)).expect("open storage");
    Scratched::new(storage, dir)
}

fn fixture_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "JournalSizeLimitTestKit",
        1,
        vec![TableDeclaration::new("fixture", vec![ColumnDeclaration::int("id")], vec!["id".to_string()])],
    )
}

fn journal_size_limit(storage: &SqliteStorage) -> i64 {
    storage.pragma_i64("journal_size_limit").unwrap()
}

#[test]
fn a_new_storage_sets_the_journal_size_limit() {
    let storage = fresh_storage("pk_journal_limit_new");
    assert_eq!(journal_size_limit(&storage), 67_108_864);
}

#[test]
fn an_admitted_storage_runs_no_setup_until_activate() {
    let dir = ScratchDir::new("pk_journal_limit_admit");
    let config = config(&dir);
    {
        let storage = SqliteStorage::new(config.clone()).expect("create WAL estate");
        storage.open(&fixture_schema()).expect("write fixture");
        storage.close().expect("close fixture");
    }
    let storage = SqliteStorage::admit(config).expect("admit estate").expect("estate exists");
    assert_eq!(storage.admitted_file_state(), Some(SqliteEstateFileState::Plaintext { journal: SqliteJournalFormat::Wal }));
    assert_eq!(journal_size_limit(&storage), -1, "admission does not run setup");
    storage.activate().expect("activate estate");
    assert_eq!(journal_size_limit(&storage), 67_108_864, "activation runs setup");
}

#[test]
fn the_limit_survives_a_bulk_write_bracket() {
    let storage = fresh_storage("pk_journal_limit_bulk");
    storage.open(&fixture_schema()).expect("create fixture");
    storage.with_bulk_writes(&mut || {
        storage.row_store()
            .insert("fixture", BTreeMap::from([("id".to_string(), TypedValue::Int(1))]))
            .expect("commit write");
        Ok(())
    }).expect("close bulk bracket");
    assert_eq!(journal_size_limit(&storage), 67_108_864);
}

#[test]
fn the_limit_survives_a_deferred_checkpoint_bracket() {
    let storage = fresh_storage("pk_journal_limit_deferred");
    storage.with_deferred_checkpoints(10_000, &mut || Ok(()))
        .expect("close deferred checkpoint bracket");
    assert_eq!(journal_size_limit(&storage), 67_108_864);
}

#[test]
fn the_limit_is_set_again_after_maintenance_reopens() {
    let storage = fresh_storage("pk_journal_limit_maintenance");
    // Rust maintenance does not reopen the connection, so this pins that it leaves the limit set.
    storage.perform_maintenance(None, None).expect("perform maintenance");
    assert_eq!(journal_size_limit(&storage), 67_108_864);
}

#[test]
fn a_merge_shard_sets_the_journal_size_limit() {
    let dir = ScratchDir::new("pk_journal_limit_shard");
    let shard = SqliteShard::create(&dir.file("shard.sqlite"), &config(&dir)).expect("create shard");
    assert_eq!(
        shard.pragma_i64("journal_size_limit").expect("read shard journal_size_limit"),
        67_108_864
    );
}
