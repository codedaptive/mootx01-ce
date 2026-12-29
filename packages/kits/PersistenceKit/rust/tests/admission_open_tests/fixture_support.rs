//! Setup for the admission tests: rows and reads, raw connections, and the rollback-journal, crashed-writer WAL, install-key and shard estates.

use super::*;

/// One row in `items`.
pub(super) fn row(id: &str, val: &str) -> BTreeMap<String, TypedValue> {
    let mut row = BTreeMap::new();
    row.insert("id".to_string(), TypedValue::Text(id.into()));
    row.insert("val".to_string(), TypedValue::Text(val.into()));
    row
}

/// The `val` of the `items` row `id`, if any.
pub(super) fn val(storage: &SqliteStorage, id: &str) -> Option<String> {
    let rows = storage
        .row_store()
        .query(
            ITEMS,
            Some(&StoragePredicate::Eq(Column::new(ITEMS, "id"), TypedValue::Text(id.into()))),
            &[],
            Some(1),
            None,
        )
        .expect("query items");
    match rows.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Build an estate at `path` through the ordinary constructor: kit
/// `admission` at `KIT_VERSION` and one seed row. The storage is closed and
/// dropped, so the file is checkpointed and has no sidecar.
pub(super) fn build_estate(path: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) {
    let storage = SqliteStorage::new(config(path, backup, encryption)).expect("ordinary open builds the fixture");
    storage.open(&schema()).expect("fixture schema");
    storage.row_store().insert(ITEMS, row("seed", "seeded")).expect("fixture seed row");
    storage.close().expect("close fixture");
}

/// A raw read-write connection (no CREATE) to `path`, keyed with `key` when
/// given, as the first statement.
pub(super) fn raw_conn(path: &Path, key: Option<&[u8]>) -> rusqlite::Connection {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("raw open")
        .expect("raw connection");
    if let Some(key) = key {
        conn.execute_batch(&key_pragma(key)).expect("raw PRAGMA key");
    }
    conn
}

/// Switch the estate at `path` to rollback-journal mode with a raw
/// connection, so the file is a rollback-journal fixture (the K-746 shape).
/// The raw connection closes before return, removing its sidecars.
pub(super) fn to_rollback_journal(path: &Path, key: Option<&[u8]>) {
    let conn = raw_conn(path, key);
    let mode: String = conn
        .query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))
        .expect("switch the fixture to rollback journal");
    assert_eq!(mode, "delete", "precondition: the fixture is in rollback-journal mode");
}

/// A plaintext rollback-journal estate at `<dir>/estate.sqlite` (bytes 18-19
/// `01 01`, no sidecar), built in `scratch`.
pub(super) fn plaintext_rollback_fixture(scratch: &ScratchDir) -> (PathBuf, InstallKeyBackup) {
    let backup = backup_in(scratch);
    let path = estates_in(scratch).join("estate.sqlite");
    build_estate(&path, &backup, EstateEncryptionConfig::plaintext());
    to_rollback_journal(&path, None);
    assert_eq!(header_18_19(&path), ROLLBACK_HEADER, "precondition: header bytes 18-19 are 01 01");
    assert_no_sidecars(&path);
    (path, backup)
}

/// A plaintext WAL estate at `<dir>/estate.sqlite` whose last writer committed
/// two rows (`wal-1`, `wal-2`) and closed without a checkpoint
/// (`SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`), so the `-wal` holds frames the main
/// file lacks.
pub(super) fn crashed_writer_wal_fixture(scratch: &ScratchDir) -> (PathBuf, InstallKeyBackup) {
    let backup = backup_in(scratch);
    let path = estates_in(scratch).join("estate.sqlite");
    build_estate(&path, &backup, EstateEncryptionConfig::plaintext());
    {
        let conn = raw_conn(&path, None);
        conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
            .expect("the crashed writer closes without a checkpoint");
        conn.execute_batch(
            r#"INSERT INTO "items" ("id", "val") VALUES ('wal-1', 'in the wal');
               INSERT INTO "items" ("id", "val") VALUES ('wal-2', 'in the wal')"#,
        )
        .expect("commit rows into the -wal");
    }
    assert!(
        bytes(&sidecar(&path, "-wal")).len() > 32,
        "precondition: the -wal holds frames, not only its header"
    );
    (path, backup)
}

/// An estate under the install key, in rollback-journal mode, in `scratch`.
/// Returns the estate directory, the file and the backup location.
pub(super) fn install_key_rollback_fixture(scratch: &ScratchDir) -> (PathBuf, PathBuf, InstallKeyBackup) {
    let backup = backup_in(scratch);
    let dir = estates_in(scratch);
    let path = dir.join("estate.sqlite");
    let key = create_install_key(&dir, &backup).expect("create install key");
    build_estate(&path, &backup, EstateEncryptionConfig::plaintext());
    assert_ne!(&bytes(&path)[..16], PLAINTEXT_MAGIC, "precondition: the estate is keyed by the install key");
    to_rollback_journal(&path, Some(&key));
    assert_no_sidecars(&path);
    (dir, path, backup)
}

/// An existing plaintext shard at `path` holding `items` row `s`; the raw
/// connection closes before return.
pub(super) fn existing_shard(path: &Path) {
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE | rusqlite::OpenFlags::SQLITE_OPEN_CREATE;
    persistence_kit::sqlite_open_v2(path, flags)
        .expect("raw shard open")
        .expect("raw shard connection")
        .execute_batch(
            r#"CREATE TABLE "items" ("id" TEXT PRIMARY KEY, "val" TEXT);
               INSERT INTO "items" ("id", "val") VALUES ('s', 'in the shard')"#,
        )
        .expect("build the shard");
}
