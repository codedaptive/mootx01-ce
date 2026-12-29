use crate::common::ScratchDir;
use persistence_kit::{
    sqlite_open_v2, EstateEncryptionConfig, SqliteShard, SqliteStorage, Storage, StorageError,
};
use std::path::Path;

#[path = "../preencryption_orphan_guard_tests/support.rs"]
mod support;

const GARBAGE_KEY: &[u8; 7] = b"garbage";
const MAGIC: &[u8; 16] = b"SQLite format 3\0";
const KEY: [u8; 32] = [42; 32];

fn plaintext_fixture(path: &Path) {
    let conn = sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    conn.execute_batch("CREATE TABLE fixture (id INTEGER PRIMARY KEY); INSERT INTO fixture VALUES (1)").unwrap();
}

fn plaintext_estate(scratch: &ScratchDir, path: &Path) {
    let storage = SqliteStorage::new(support::config(
        path, &support::backup_in(scratch), EstateEncryptionConfig::plaintext(),
    )).unwrap();
    storage.open(&support::schema()).unwrap();
    storage.close().unwrap();
    assert_eq!(&std::fs::read(path).unwrap()[..16], MAGIC);
}

fn encrypted_fixture(scratch: &ScratchDir, path: &Path) {
    let storage = SqliteStorage::new(support::config(
        path, &support::backup_in(scratch), EstateEncryptionConfig::full_database_with_key(KEY.to_vec()),
    )).unwrap();
    storage.open(&support::schema()).unwrap();
    storage.close().unwrap();
    assert_ne!(&std::fs::read(path).unwrap()[..16], MAGIC);
}

fn assert_key_and_backup(scratch: &ScratchDir, key: &[u8]) {
    assert_eq!(std::fs::read(scratch.path().join("estates/db.key")).unwrap(), key);
    let backup = scratch.path().join("backup");
    assert!(!backup.exists() || std::fs::read_dir(backup).unwrap().next().is_none());
}

fn assert_plaintext_open(scratch: &ScratchDir, path: &Path) {
    let storage = SqliteStorage::new(support::config(
        path, &support::backup_in(scratch), EstateEncryptionConfig::off(),
    )).unwrap();
    assert!(!storage.encryption_pending());
    storage.open(&support::schema()).unwrap();
    storage.close().unwrap();
    assert_eq!(&std::fs::read(path).unwrap()[..16], MAGIC);
    assert_key_and_backup(scratch, GARBAGE_KEY);
}

fn assert_estate_refusal(error: StorageError, path: &Path) {
    match error {
        StorageError::BackendUnavailable { reason } => {
            assert!(reason.contains(path.to_str().unwrap()), "{reason}");
            assert!(!reason.contains("db.key"), "{reason}");
        }
        other => panic!("expected BackendUnavailable, got {other:?}"),
    }
}

fn assert_orphan_refusal(scratch: &ScratchDir, empty: bool) {
    let dir = support::estates_in(scratch);
    let path = dir.join("estate.sqlite");
    let aside = dir.join("estate.sqlite.pre-encryption");
    plaintext_fixture(&aside);
    if empty { std::fs::write(&path, b"").unwrap(); }
    std::fs::write(dir.join("db.key"), GARBAGE_KEY).unwrap();
    let error = match SqliteStorage::new(support::config(
        &path, &support::backup_in(scratch), EstateEncryptionConfig::off(),
    )) {
        Ok(_) => panic!("orphaned estate was opened"),
        Err(error) => error,
    };
    match error {
        StorageError::BackendError { underlying } => assert!(underlying.contains(aside.to_str().unwrap()), "{underlying}"),
        other => panic!("expected orphan guard BackendError, got {other:?}"),
    }
    if empty { assert_eq!(std::fs::read(&path).unwrap(), b""); } else { assert!(!path.exists()); }
    assert_eq!(&std::fs::read(aside).unwrap()[..16], MAGIC);
    assert_key_and_backup(scratch, GARBAGE_KEY);
}

#[test]
fn off_new_file_is_created_plaintext() {
    let scratch = ScratchDir::new("pk_off_new");
    let dir = support::estates_in(&scratch);
    std::fs::write(dir.join("db.key"), GARBAGE_KEY).unwrap();
    assert_plaintext_open(&scratch, &dir.join("estate.sqlite"));
}

#[test]
fn off_empty_file_opens_plaintext() {
    let scratch = ScratchDir::new("pk_off_empty");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    std::fs::write(&path, b"").unwrap();
    std::fs::write(dir.join("db.key"), GARBAGE_KEY).unwrap();
    assert_plaintext_open(&scratch, &path);
}

#[test]
fn off_plaintext_file_opens_plaintext() {
    let scratch = ScratchDir::new("pk_off_plaintext");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    plaintext_estate(&scratch, &path);
    std::fs::write(dir.join("db.key"), GARBAGE_KEY).unwrap();
    assert_plaintext_open(&scratch, &path);
}

#[test]
fn off_ciphertext_file_is_refused_naming_estate_path() {
    let scratch = ScratchDir::new("pk_off_ciphertext");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    encrypted_fixture(&scratch, &path);
    std::fs::write(dir.join("db.key"), KEY).unwrap();
    let error = match SqliteStorage::new(support::config(
        &path, &support::backup_in(&scratch), EstateEncryptionConfig::off(),
    )) {
        Ok(_) => panic!("ciphertext estate was opened"),
        Err(error) => error,
    };
    assert_estate_refusal(error, &path);
    assert_key_and_backup(&scratch, &KEY);
}

#[test]
fn off_absent_file_beside_aside_is_refused() {
    assert_orphan_refusal(&ScratchDir::new("pk_off_orphan_absent"), false);
}

#[test]
fn off_empty_file_beside_aside_is_refused() {
    assert_orphan_refusal(&ScratchDir::new("pk_off_orphan_empty"), true);
}

#[cfg(feature = "test-support")]
#[test]
fn off_admission_reads_no_key() {
    use persistence_kit::SqliteOpenStep;
    let scratch = ScratchDir::new("pk_off_admit_plain");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    plaintext_fixture(&path);
    let key_path = dir.join("db.key");
    let storage = SqliteStorage::with_open_step_hook(
        move |step, _| {
            assert_eq!(step, SqliteOpenStep::AdmissionBeforeFirstSql);
            std::fs::write(&key_path, GARBAGE_KEY).unwrap();
        },
        || SqliteStorage::admit(support::config(
            &path, &support::backup_in(&scratch), EstateEncryptionConfig::off(),
        )),
    ).unwrap().expect("existing plaintext estate is admitted");
    assert!(!storage.encryption_pending());
    assert!(storage.table_exists("fixture").unwrap());
    assert_key_and_backup(&scratch, GARBAGE_KEY);
}

#[test]
fn off_admission_refuses_ciphertext_naming_estate_path() {
    let scratch = ScratchDir::new("pk_off_admit_cipher");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    encrypted_fixture(&scratch, &path);
    std::fs::write(dir.join("db.key"), KEY).unwrap();
    let error = match SqliteStorage::admit(support::config(
        &path, &support::backup_in(&scratch), EstateEncryptionConfig::off(),
    )) {
        Ok(_) => panic!("ciphertext estate was admitted"),
        Err(error) => error,
    };
    assert_estate_refusal(error, &path);
    assert_key_and_backup(&scratch, &KEY);
}

#[test]
fn off_shard_stays_plaintext() {
    let scratch = ScratchDir::new("pk_off_shard");
    let dir = support::estates_in(&scratch);
    let estate = dir.join("estate.sqlite");
    let shard_path = dir.join("shard.sqlite");
    std::fs::write(dir.join("db.key"), GARBAGE_KEY).unwrap();
    let config = support::config(&estate, &support::backup_in(&scratch), EstateEncryptionConfig::off());
    let storage = SqliteStorage::new(config).unwrap();
    assert!(!storage.encryption_pending());
    let shard = SqliteShard::create(shard_path.to_str().unwrap(), storage.configuration()).unwrap();
    shard.exec("CREATE TABLE items (id INTEGER); INSERT INTO items VALUES (1)").unwrap();
    shard.close().unwrap();
    assert_eq!(&std::fs::read(shard_path).unwrap()[..16], MAGIC);
    assert_key_and_backup(&scratch, GARBAGE_KEY);
}
