use crate::common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, InstallKeyBackup,
    SchemaDeclaration, SqliteStorage, Storage, TableDeclaration,
};
#[cfg(feature = "test-support")]
use persistence_kit::StorageError;
use uuid::Uuid;

fn config(scratch: &ScratchDir) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(scratch.path().join("backup")))
}

pub(crate) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "audit_exists",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::text("id")],
            vec!["id".into()],
        )],
    )
}

#[test]
fn audit_table_exists_is_true_on_a_sqlite_estate_opened_the_normal_way() {
    let scratch = ScratchDir::new("audit_exists_normal");
    let storage = SqliteStorage::new(config(&scratch)).expect("construct storage");
    storage.open(&schema()).expect("open schema");
    assert_eq!(storage.audit_table_exists(), Ok(true));
}

#[test]
fn audit_table_exists_is_false_on_an_admitted_sqlite_file_without_the_table() {
    let scratch = ScratchDir::new("audit_exists_absent");
    let path = scratch.file("estate.sqlite");
    {
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().expect("create plain SQLite file");
        conn.execute_batch("CREATE TABLE items (id TEXT PRIMARY KEY)").expect("create user table");
    }
    let storage = SqliteStorage::admit(config(&scratch)).expect("admit file").expect("file exists");
    let before = std::fs::read(&path).expect("read main file before probe");
    assert_eq!(storage.audit_table_exists(), Ok(false));
    assert_eq!(std::fs::read(&path).expect("read main file after probe"), before);
}

#[test]
fn audit_table_exists_writes_nothing_to_the_sqlite_file() {
    let scratch = ScratchDir::new("audit_exists_no_write");
    let path = scratch.file("estate.sqlite");
    {
        let storage = SqliteStorage::new(config(&scratch)).expect("construct storage");
        storage.open(&schema()).expect("open schema");
    }
    {
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().expect("open checkpointed file");
        let mode: String = conn.query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
            .expect("switch to rollback journal");
        assert_eq!(mode, "delete");
    }
    let storage = SqliteStorage::admit(config(&scratch)).expect("admit file").expect("file exists");
    let before = std::fs::read(&path).expect("read main file before probe");
    assert_eq!(storage.audit_table_exists(), Ok(true));
    assert_eq!(std::fs::read(&path).expect("read main file after probe"), before);
}

#[test]
fn audit_table_exists_is_false_for_a_view_named_storagekit_audit() {
    let scratch = ScratchDir::new("audit_exists_view");
    {
        let conn = persistence_kit::sqlite_open_v2(scratch.file("estate.sqlite"), rusqlite::OpenFlags::default()).unwrap()
            .expect("create plain SQLite file");
        conn.execute_batch(
            "CREATE TABLE items (id TEXT PRIMARY KEY); CREATE VIEW \"_storagekit_audit\" AS SELECT 1 AS x",
        ).expect("create user table and audit-named view");
    }
    let storage = SqliteStorage::admit(config(&scratch)).expect("admit file").expect("file exists");
    assert_eq!(storage.audit_table_exists(), Ok(false));
}

/// A failed catalog read is an error, never `false`. The failure comes from the
/// seam `SqliteStorage::fail_next_catalog_read_for_test`, which fails one read,
/// so the call after it answers normally.
#[cfg(feature = "test-support")]
#[test]
fn audit_table_exists_reports_a_failed_catalog_read_as_an_error() {
    let scratch = ScratchDir::new("audit_exists_catalog_fail");
    let storage = SqliteStorage::new(config(&scratch)).expect("construct storage");
    storage.open(&schema()).expect("open schema");
    storage.fail_next_catalog_read_for_test();
    assert_eq!(
        storage.audit_table_exists(),
        Err(StorageError::BackendError {
            underlying: "audit_table_exists: injected catalog read failure".into()
        })
    );
    assert_eq!(storage.audit_table_exists(), Ok(true), "the seam fails one read; the next read answers");
}
