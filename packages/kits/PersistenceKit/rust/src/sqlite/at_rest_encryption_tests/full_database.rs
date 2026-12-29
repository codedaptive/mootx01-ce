// codechi:test rit
//! Unit tests: whole-file (SQLCipher) encryption on the SQLite backend.

use super::*;

// ─── Test 5: Full-database (whole-file SQLCipher) round-trips ──────────

/// Mode 3 (FullDatabase) stores content as plaintext within a
/// whole-file-encrypted database (SQLCipher), so a keyed round-trip returns
/// the original text. The on-disk protection of the schema and content is
/// proven by `full_database_file_unreadable_without_key` below.
#[test]
fn full_database_mode_round_trip() {
    let enc = EstateEncryptionConfig::full_database();
    let storage = make_storage_with_encryption(enc);
    let rs = Storage::row_store(&*storage);

    let mut v = BTreeMap::new();
    v.insert("id".into(), TypedValue::Text("d1".into()));
    v.insert("content".into(), TypedValue::Text("full-db note".into()));
    rs.insert("drawers", v).expect("insert");

    let rows = rs.query("drawers", None, &[], None, None).expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].get("content"),
        Some(&TypedValue::Text("full-db note".into())),
        "full-database mode must round-trip the plaintext"
    );
}

// ─── Test 5b: Whole-file lockdown — schema is ciphertext on disk ───────

/// A FullDatabase estate's file is encrypted in full: a plain SQLite handle
/// with no key cannot read even `sqlite_master` (page 1, the schema). This
/// is the lockdown guarantee — an external process cannot inspect or ALTER
/// the structure. The correct whole-file key reopens and round-trips.
#[test]
fn full_database_file_unreadable_without_key() {
    let scratch = crate::test_scratch::ScratchDir::new("fulldb_lock");
    let path = scratch.file("estate.sqlite");
    let enc = EstateEncryptionConfig::full_database();

    // Create + write under the whole-file key.
    {
        let writer = make_storage_at_path(&path, enc.clone());
        let rs = Storage::row_store(&writer);
        let mut v = BTreeMap::new();
        v.insert("id".into(), TypedValue::Text("d1".into()));
        v.insert("content".into(), TypedValue::Text("locked note".into()));
        rs.insert("drawers", v).expect("insert");
    }

    // No key → page 1 is ciphertext → the schema cannot be read.
    let raw = crate::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("file handle opens");
    let schema_read: rusqlite::Result<i64> =
        raw.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0));
    assert!(
        schema_read.is_err(),
        "plain SQLite must not read the schema of a FullDatabase estate"
    );

    // The correct whole-file key reopens and round-trips the content.
    let reader = make_storage_at_path(&path, enc.clone());
    let rs = Storage::row_store(&reader);
    let rows = rs.query("drawers", None, &[], None, None).expect("query with key");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].get("content"),
        Some(&TypedValue::Text("locked note".into())),
        "the keyed reader must round-trip the content"
    );
}

/// The production FullDatabase open path runs against SQLCipher: a keyed
/// connection reports a non-empty `cipher_version`. A plain (non-SQLCipher)
/// SQLite build returns no rows for this pragma, so this also guards the
/// build-feature wiring.
#[test]
fn full_database_uses_sqlcipher() {
    let storage = make_storage_with_encryption(EstateEncryptionConfig::full_database());
    let guard = storage.inner.lock().expect("lock inner");
    let version: String = guard
        .conn
        .query_row("PRAGMA cipher_version", [], |r| r.get(0))
        .expect("cipher_version returns when SQLCipher is the linked library");
    assert!(!version.is_empty(), "SQLCipher must report a cipher version");
}

/// A different whole-file key cannot open the database — fail-closed. Wrong
/// key yields an open error, never a readable database.
#[test]
fn full_database_wrong_key_cannot_open() {
    let scratch = crate::test_scratch::ScratchDir::new("fulldb_wrongkey");
    let path = scratch.file("estate.sqlite");
    // Create under one whole-file key.
    {
        let _writer = make_storage_at_path(&path, EstateEncryptionConfig::full_database());
    }
    // A fresh FullDatabase config mints a different key; opening the existing
    // file with it must fail (at the first header access).
    let mut estate = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    estate.encryption_config = EstateEncryptionConfig::full_database();
    let result = SqliteStorage::new(estate).and_then(|s| s.open(&drawers_schema()));
    assert!(
        result.is_err(),
        "a wrong whole-file key must fail to open the database"
    );
}

/// The shared-key convention: once a resident service writes the sibling
/// `db.key` (via `ensure_install_key`), a plaintext-config estate opened in
/// that directory is transparently whole-file encrypted. This is the single
/// activation point for production estates — no per-call-site wiring. An
/// estate created before the key is present stays a normal SQLite file.
#[test]
fn sibling_db_key_activates_whole_file_encryption() {
    let scratch = crate::test_scratch::ScratchDir::new("estatedir");
    let dir = scratch.path().to_path_buf();

    // No key yet: a plaintext-config estate is a normal, readable SQLite file.
    let plain_path = dir.join("plain.sqlite").to_string_lossy().into_owned();
    {
        let s = make_storage_at_path(&plain_path, EstateEncryptionConfig::plaintext());
        let rs = Storage::row_store(&s);
        let mut v = BTreeMap::new();
        v.insert("id".into(), TypedValue::Text("d1".into()));
        v.insert("content".into(), TypedValue::Text("clear".into()));
        rs.insert("drawers", v).expect("insert");
    }
    let raw = crate::sqlite_open_v2(&plain_path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("file handle opens");
    let n: rusqlite::Result<i64> =
        raw.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0));
    assert!(n.is_ok(), "without a sibling key the estate is a normal SQLite file");

    crate::ensure_install_key(&dir, &crate::InstallKeyBackup::Directory(dir.join("key-backup")))
        .expect("ensure install key");
    let enc_path = dir.join("locked.sqlite").to_string_lossy().into_owned();
    {
        let s = make_storage_at_path(&enc_path, EstateEncryptionConfig::plaintext());
        let rs = Storage::row_store(&s);
        let mut v = BTreeMap::new();
        v.insert("id".into(), TypedValue::Text("d1".into()));
        v.insert("content".into(), TypedValue::Text("secret".into()));
        rs.insert("drawers", v).expect("insert");
    }
    let raw2 = crate::sqlite_open_v2(&enc_path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("file handle opens");
    let schema_read: rusqlite::Result<i64> =
        raw2.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0));
    assert!(
        schema_read.is_err(),
        "a sibling db.key must make a new estate whole-file encrypted"
    );
}
