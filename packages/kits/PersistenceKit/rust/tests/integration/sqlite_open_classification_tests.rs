use crate::common::ScratchDir;
use persistence_kit::{
    apply_install_encryption_to_conn_with_backup, attach_with_install_key, create_install_key,
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup,
    SqliteStorage,
};
use std::path::Path;

const CUSTODY_DETAIL: &str = "the key file is absent; the backup record is absent";

fn backup(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

fn config(path: &Path, backup: &InstallKeyBackup) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup.clone());
    config.encryption_config = EstateEncryptionConfig::plaintext();
    config
}

fn connection(path: &Path) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("initialization succeeds")
        .expect("fixture opens")
}

fn assert_custody(error: &str) {
    assert!(error.contains(CUSTODY_DETAIL), "missing custody refusal: {error}");
    assert!(error.contains("will not make a new key"), "missing fix-it: {error}");
}

#[test]
fn short_regular_files_refuse_without_install_key() {
    let scratch = ScratchDir::new("pk_classify_short");
    let backup = backup(&scratch);
    for length in 1..=15 {
        let path = scratch.path().join(format!("short-{length}.sqlite"));
        std::fs::write(&path, &b"SQLite format 3"[..length]).expect("write short file");
        let error = match SqliteStorage::new(config(&path, &backup)) {
            Ok(_) => panic!("{length}-byte file must not open"),
            Err(error) => error,
        };
        assert_custody(&error.to_string());
        assert_eq!(std::fs::metadata(&path).unwrap().len(), length as u64);
    }
}

#[test]
fn empty_main_with_nonempty_journal_refuses_without_install_key() {
    let scratch = ScratchDir::new("pk_classify_journal");
    let path = scratch.path().join("estate.sqlite");
    let journal = scratch.path().join("estate.sqlite-journal");
    std::fs::write(&path, b"").unwrap();
    std::fs::write(&journal, b"journal contents").unwrap();
    let error = match SqliteStorage::new(config(&path, &backup(&scratch))) {
        Ok(_) => panic!("a nonempty journal is not a new estate"),
        Err(error) => error,
    };
    assert_custody(&error.to_string());
    assert_eq!(std::fs::read(&path).unwrap(), b"");
    assert_eq!(std::fs::read(&journal).unwrap(), b"journal contents");
}

#[cfg(unix)]
fn ordinary_symlink_refusal(link: &Path, backup: &InstallKeyBackup) -> String {
    let error = match SqliteStorage::new(config(link, backup)) {
        Ok(_) => panic!("ordinary open must refuse a symbolic link"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("symbolic link"), "unexpected ordinary refusal: {error}");
    error
}

#[cfg(unix)]
fn assert_symlink_refusal(result: Result<(), rusqlite::Error>, expected: &str) {
    assert!(
        matches!(&result, Err(rusqlite::Error::SqliteFailure(code, Some(text)))
            if code.code == rusqlite::ErrorCode::CannotOpen && text == expected),
        "expected CANTOPEN with ordinary symlink refusal {expected:?}, got {result:?}"
    );
}

#[cfg(unix)]
fn assert_no_shard(conn: &rusqlite::Connection) {
    let count: i64 = conn.query_row(
        "SELECT count(*) FROM pragma_database_list WHERE name = 'shard'", [], |row| row.get(0),
    ).unwrap();
    assert_eq!(count, 0, "refused attach must not attach shard");
}

#[cfg(unix)]
#[test]
fn plaintext_symlink_apply_refuses_with_ordinary_symlink_refusal() {
    use std::os::unix::fs::symlink;
    let scratch = ScratchDir::new("pk_classify_apply_link");
    let path = scratch.path().join("estate.sqlite");
    let link = scratch.path().join("link.sqlite");
    let conn = connection(&path);
    conn.execute_batch("CREATE TABLE items (value TEXT); INSERT INTO items VALUES ('visible')").unwrap();
    symlink(&path, &link).unwrap();
    let backup = backup(&scratch);
    create_install_key(scratch.path(), &backup).unwrap();
    let expected = ordinary_symlink_refusal(&link, &backup);
    let result = apply_install_encryption_to_conn_with_backup(&conn, link.to_str().unwrap(), &backup);
    assert_symlink_refusal(result, &expected);
    let value: String = conn.query_row("SELECT value FROM items", [], |row| row.get(0)).unwrap();
    assert_eq!(value, "visible");
}

#[cfg(unix)]
#[test]
fn plaintext_symlink_attach_refuses_with_ordinary_symlink_refusal() {
    use std::os::unix::fs::symlink;
    let scratch = ScratchDir::new("pk_classify_attach_link");
    let path = scratch.path().join("estate.sqlite");
    let link = scratch.path().join("link.sqlite");
    let fixture = connection(&path);
    fixture.execute_batch("CREATE TABLE items (value TEXT); INSERT INTO items VALUES ('visible')").unwrap();
    drop(fixture);
    symlink(&path, &link).unwrap();
    let backup = backup(&scratch);
    create_install_key(scratch.path(), &backup).unwrap();
    let expected = ordinary_symlink_refusal(&link, &backup);
    let main = connection(Path::new(":memory:"));
    let result = attach_with_install_key(&main, link.to_str().unwrap(), "shard", &backup);
    assert_symlink_refusal(result, &expected);
    assert_no_shard(&main);
}

#[cfg(unix)]
#[test]
fn dangling_and_directory_symlinks_refuse_both_helpers_before_custody() {
    use std::os::unix::fs::symlink;
    let scratch = ScratchDir::new("pk_classify_bad_links");
    let dangling = scratch.path().join("dangling.sqlite");
    let directory = scratch.path().join("directory.sqlite");
    symlink(scratch.path().join("missing"), &dangling).unwrap();
    symlink(scratch.path(), &directory).unwrap();
    let conn = connection(Path::new(":memory:"));
    let backup = backup(&scratch);
    for link in [&dangling, &directory] {
        let expected = ordinary_symlink_refusal(link, &backup);
        let apply = apply_install_encryption_to_conn_with_backup(&conn, link.to_str().unwrap(), &backup);
        let attach = attach_with_install_key(&conn, link.to_str().unwrap(), "shard", &backup);
        assert!(!scratch.path().join("missing").exists());
        assert_symlink_refusal(apply, &expected);
        assert_symlink_refusal(attach, &expected);
        assert_no_shard(&conn);
    }
}

#[cfg(unix)]
#[test]
fn symlink_refusal_precedes_orphan_guard_for_both_helpers() {
    use std::os::unix::fs::symlink;
    let scratch = ScratchDir::new("pk_classify_link_orphan");
    let target = scratch.path().join("missing.sqlite");
    let link = scratch.path().join("link.sqlite");
    let aside = scratch.path().join("link.sqlite.pre-encryption");
    symlink(&target, &link).unwrap();
    std::fs::write(&aside, b"orphan").unwrap();
    let guard = persistence_kit::encryption::check_pre_encryption_orphan(&link).unwrap_err().to_string();
    assert!(guard.contains("link.sqlite.pre-encryption"));
    let backup = backup(&scratch);
    let expected = ordinary_symlink_refusal(&link, &backup);
    let conn = connection(Path::new(":memory:"));
    let apply = apply_install_encryption_to_conn_with_backup(&conn, link.to_str().unwrap(), &backup);
    let attach = attach_with_install_key(&conn, link.to_str().unwrap(), "shard", &backup);
    assert!(!target.exists());
    assert_eq!(std::fs::read(&aside).unwrap(), b"orphan");
    assert_symlink_refusal(apply, &expected);
    assert_symlink_refusal(attach, &expected);
    assert_no_shard(&conn);
}

#[cfg(feature = "test-support")]
#[test]
fn existing_plaintext_estate_reports_initialization_refusal() {
    use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
    use persistence_kit::StorageError;
    use std::sync::Arc;
    let scratch = ScratchDir::new("pk_classify_init_refusal");
    let path = scratch.path().join("estate.sqlite");
    let fixture = connection(&path);
    fixture.execute_batch("CREATE TABLE items (value TEXT)").unwrap();
    drop(fixture);
    let before = std::fs::read(&path).unwrap();
    let seam = Arc::new(SqliteInitializeOverride::new(|| 21));
    let error = with_sqlite_initialize_override(seam, || SqliteStorage::new(config(&path, &backup(&scratch))).err());
    assert_eq!(error, Some(StorageError::SqliteInitializeFailed { rc: 21 }));
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
