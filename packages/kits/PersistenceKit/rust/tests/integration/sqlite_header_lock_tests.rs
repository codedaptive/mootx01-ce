//! The ordinary-open test twins Swift's secondOrdinaryOpenKeepsTheLiveConnectionsLock.
//! The install-encryption and attach helpers are Rust-only and have no Swift twins.

#![cfg(unix)]

use crate::common::ScratchDir;
use persistence_kit::{
    apply_install_encryption_to_conn_with_backup, attach_with_install_key, sqlite_open_v2,
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup,
    IsolationLevel, SchemaDeclaration, SqliteStorage, Storage,
};
use rusqlite::{Connection, ErrorCode, OpenFlags};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use uuid::Uuid;

const CHILD_PATH: &str = "PK_HEADER_LOCK_CHILD_PATH";
const CHILD_LOCKED: &str = "PK_HEADER_LOCK_CHILD_EXPECT_LOCKED";

fn raw_open(path: &str) -> Connection {
    sqlite_open_v2(path, OpenFlags::default()).unwrap().unwrap()
}

fn child_probe() -> bool {
    let Some(path) = std::env::var_os(CHILD_PATH) else {
        return false;
    };
    let conn = sqlite_open_v2(path, OpenFlags::default()).unwrap().unwrap();
    conn.busy_timeout(Duration::ZERO).unwrap();
    // Exclusive WAL mode requests the main database-file lock, not just the WAL lock.
    let result = conn.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE");
    if std::env::var_os(CHILD_LOCKED).is_some() {
        let error = result.expect_err("the live connection must retain its database-file lock");
        assert!(matches!(
            error.sqlite_error_code(),
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
        ), "expected SQLite busy or locked, got {error:?}");
    } else {
        result.expect("the exclusive lock must be available after all connections are released");
    }
    true
}

fn probe(path: &Path, test: &str, locked: bool, phase: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap());
    child.args(["--exact", test, "--nocapture"]);
    child.env(CHILD_PATH, path);
    child.env_remove(CHILD_LOCKED);
    if locked {
        child.env(CHILD_LOCKED, "1");
    }
    let output = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{phase}: child stdout: {stdout}; stderr: {}",
        String::from_utf8_lossy(&output.stderr));
    assert!(stdout.contains("1 passed"), "the exact child test must run: {stdout}");
}

fn config(path: &str, backup: &InstallKeyBackup) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.to_owned(), busy_timeout_secs: 0.0,
    }).with_install_key_backup(backup.clone());
    config.encryption_config = EstateEncryptionConfig::plaintext();
    config
}

fn create_plaintext(path: &str, backup: &InstallKeyBackup) {
    let storage = SqliteStorage::new(config(path, backup)).unwrap();
    storage.open(&SchemaDeclaration::new("LockProbe", 1, vec![])).unwrap();
    storage.close().unwrap();
    drop(storage);
}

#[test]
fn second_ordinary_open_keeps_the_live_connections_lock() {
    if child_probe() { return; }
    const TEST: &str = "sqlite_header_lock_tests::second_ordinary_open_keeps_the_live_connections_lock";
    let scratch = ScratchDir::new("pk-header-ordinary");
    let path = scratch.file("estate.sqlite");
    let backup = InstallKeyBackup::Directory(scratch.path().join("backup"));
    create_plaintext(&path, &backup);
    let first = SqliteStorage::new(config(&path, &backup)).unwrap();
    let mut second = None;
    first.transaction(IsolationLevel::Serializable, &mut |_| {
        probe(Path::new(&path), TEST, true, "before second ordinary open");
        second = Some(SqliteStorage::new(config(&path, &backup))
            .expect("second ordinary open must succeed"));
        probe(Path::new(&path), TEST, true, "still locked after second ordinary open");
        Ok(())
    }).unwrap();
    second.expect("second ordinary open ran").close().unwrap();
    first.close().unwrap();
    drop(first);
    probe(Path::new(&path), TEST, false, "after releasing both connections");
}

#[test]
fn apply_install_encryption_keeps_the_live_connections_lock() {
    if child_probe() { return; }
    const TEST: &str = "sqlite_header_lock_tests::apply_install_encryption_keeps_the_live_connections_lock";
    let scratch = ScratchDir::new("pk-header-apply");
    let path = scratch.file("estate.sqlite");
    let backup = InstallKeyBackup::Directory(scratch.path().join("backup"));
    create_plaintext(&path, &backup);
    let first = raw_open(&path);
    first.execute_batch("BEGIN; SELECT * FROM sqlite_master;").unwrap();
    probe(Path::new(&path), TEST, true, "before applying install encryption");
    let second = raw_open(&path);
    apply_install_encryption_to_conn_with_backup(&second, &path, &backup).unwrap();
    probe(Path::new(&path), TEST, true, "still locked after applying install encryption");
    first.execute_batch("ROLLBACK").unwrap();
    drop(second);
    drop(first);
    probe(Path::new(&path), TEST, false, "after releasing both connections");
}

#[test]
fn attach_with_install_key_keeps_the_live_connections_lock() {
    if child_probe() { return; }
    const TEST: &str = "sqlite_header_lock_tests::attach_with_install_key_keeps_the_live_connections_lock";
    let scratch = ScratchDir::new("pk-header-attach");
    let path = scratch.file("shard.sqlite");
    let backup = InstallKeyBackup::Directory(scratch.path().join("backup"));
    create_plaintext(&path, &backup);
    let first = raw_open(&path);
    first.execute_batch("BEGIN; SELECT * FROM sqlite_master;").unwrap();
    probe(Path::new(&path), TEST, true, "before attaching shard");
    let second = raw_open(":memory:");
    attach_with_install_key(&second, &path, "shard", &backup).unwrap();
    probe(Path::new(&path), TEST, true, "still locked after attaching shard");
    first.execute_batch("ROLLBACK").unwrap();
    drop(second);
    drop(first);
    probe(Path::new(&path), TEST, false, "after releasing both connections");
}
