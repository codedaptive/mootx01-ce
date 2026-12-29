// codechi:test rit
//! The whole-file key reaches SQL only as `"x'<hex>'"` (`PRAGMA key`, `ATTACH
//! ... KEY`), so a FullDatabase key that is not 32 bytes is refused with
//! `InvalidConfiguration` when the estate is opened or a shard is created,
//! before any file is created, and the refusal never carries the key. It never
//! reaches SQLCipher, whose passphrase path would key the file with a
//! different, derived key. The character-level cases (fullwidth digits,
//! non-hex, wrong hex length) are the `key_form_tests` modules in
//! `encryption/key_form_tests.rs` and `sqlite/key_form_tests.rs`, because a configuration hex-encodes
//! bytes and cannot carry them.
//!
//! A valid key still opens and merges: `explicit_key_merge_uses_the_estate_configuration_key`
//! and `shard_keyed_with_the_explicit_estate_key_merges`, in `merge_shard_tests/merge.rs`
//! and `merge_shard_tests/shard.rs` respectively.
//! No key still opens plaintext: `keyless_conformance.rs`.

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup, SchemaDeclaration,
    SqliteShard, SqliteStorage, Storage, StorageError,
};
use rusqlite::ffi;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// The fixed refusal text both ports use.
const REFUSAL: &str = "the whole-file key is not a 32-byte raw key (64 ASCII hex characters)";

/// A temp directory removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("key-form-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn configuration(path: &str, key: Vec<u8>) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )
    .with_install_key_backup(InstallKeyBackup::Directory(
        Path::new(path).parent().unwrap().join("key-backup"),
    ));
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    config
}

/// The refusal is `InvalidConfiguration` with the fixed reason, and neither
/// the reason nor the display text carries the key's hex.
fn assert_refused(err: StorageError, key: &[u8], what: &str) {
    let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
    match &err {
        StorageError::InvalidConfiguration { reason } => assert_eq!(reason, REFUSAL, "{what}"),
        other => panic!("{what}: expected InvalidConfiguration, got {other}"),
    }
    if !hex.is_empty() {
        assert!(!err.to_string().contains(&hex), "{what}: the refusal must not echo the key");
        assert!(!format!("{err:?}").contains(&hex), "{what}: the refusal must not echo the key");
    }
}

#[test]
fn wrong_length_key_is_refused_at_open_before_the_file_is_created() {
    let dir = TempDir::new("open");
    for count in [0usize, 16, 31, 33, 64] {
        let key = vec![0xABu8; count];
        let path = dir.file(&format!("estate-{count}.sqlite"));
        let err = SqliteStorage::new(configuration(&path, key.clone()))
            .err()
            .unwrap_or_else(|| panic!("{count}-byte key: the open was accepted"));
        assert_refused(err, &key, &format!("{count}-byte key at open"));
        assert!(!Path::new(&path).exists(), "{count}-byte key: nothing is created");
    }
}

#[test]
fn wrong_length_key_is_refused_at_shard_create_before_the_file_is_claimed() {
    let dir = TempDir::new("shard");
    for count in [0usize, 16, 31, 33, 64] {
        let key = vec![0xCDu8; count];
        let path = dir.file(&format!("shard-{count}.sqlite"));
        let config = configuration(&dir.file("estate.sqlite"), key.clone());
        let err = SqliteShard::create(&path, &config)
            .err()
            .unwrap_or_else(|| panic!("{count}-byte key: the shard was created"));
        assert_refused(err, &key, &format!("{count}-byte key at shard create"));
        assert!(!Path::new(&path).exists(), "{count}-byte key: no shard is claimed");
    }
}

#[test]
fn a_32_byte_key_still_opens_keyed() {
    let dir = TempDir::new("valid");
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(configuration(&path, (0u8..32).collect())).expect("a 32-byte key opens");
    storage.open(&SchemaDeclaration::new("key-form", 1, vec![])).expect("open schema");
    storage.close().expect("close");
    let bytes = std::fs::read(&path).unwrap();
    assert!(!bytes.is_empty(), "the estate was written");
    assert!(!bytes.starts_with(b"SQLite format 3\0"), "the estate is encrypted");
}

#[test]
fn failed_open_releases_handle_once() {
    let dir = TempDir::new("failed-open");
    for _ in 0..16 {
        let error = SqliteStorage::new(configuration(dir.0.to_str().unwrap(), vec![0xAB; 32]))
            .err()
            .expect("a directory must not open as an estate");
        let StorageError::BackendError { underlying } = error else {
            panic!("expected BackendError, got {error:?}");
        };
        assert!(underlying.starts_with("sqlite open:"), "{underlying}");
    }
}

unsafe extern "C" fn deny_key_pragma(
    _: *mut c_void,
    action: c_int,
    name: *const c_char,
    _: *const c_char,
    _: *const c_char,
    _: *const c_char,
) -> c_int {
    if action == ffi::SQLITE_PRAGMA && !name.is_null() && CStr::from_ptr(name).to_bytes() == b"key" {
        ffi::SQLITE_DENY
    } else {
        ffi::SQLITE_OK
    }
}

// The extension is process-wide, but the authorizer belongs only to this
// test's marker files. Other concurrently opened estates are unchanged.
unsafe extern "C" fn install_key_pragma_denial(
    db: *mut ffi::sqlite3,
    _: *mut *mut c_char,
    _: *const ffi::sqlite3_api_routines,
) -> c_int {
    let path = ffi::sqlite3_db_filename(db, b"main\0".as_ptr().cast());
    if !path.is_null() && CStr::from_ptr(path).to_bytes().ends_with(b"/key-pragma-failure.sqlite") {
        ffi::sqlite3_set_authorizer(db, Some(deny_key_pragma), std::ptr::null_mut())
    } else {
        ffi::SQLITE_OK
    }
}

struct KeyPragmaDenial;

impl Drop for KeyPragmaDenial {
    fn drop(&mut self) {
        unsafe { ffi::sqlite3_cancel_auto_extension(Some(install_key_pragma_denial)); }
    }
}

#[test]
fn key_pragma_failure_carries_result_codes() {
    // Record initialization before auto-extension registration can initialize SQLite implicitly.
    drop(persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("open initialization probe"));
    assert_eq!(unsafe { ffi::sqlite3_auto_extension(Some(install_key_pragma_denial)) }, ffi::SQLITE_OK);
    let _denial = KeyPragmaDenial;
    let key: Vec<u8> = (0u8..32).collect();
    let key_hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
    let open_dir = TempDir::new("pragma-open");
    let open_path = open_dir.file("key-pragma-failure.sqlite");
    let config = configuration(&open_path, key.clone());
    let open_error = SqliteStorage::new(config.clone()).err().expect("the key pragma must be denied");
    let StorageError::BackendError { underlying: open_message } = open_error else {
        panic!("expected BackendError, got {open_error:?}");
    };
    assert_eq!(std::fs::metadata(&open_path).unwrap().len(), 0, "no keyless pages are written");

    let shard_dir = TempDir::new("pragma-shard");
    let shard_path = shard_dir.file("key-pragma-failure.sqlite");
    let shard_error = SqliteShard::create(&shard_path, &config).err().expect("the shard key pragma must be denied");
    let StorageError::BackendError { underlying: shard_message } = shard_error else {
        panic!("expected BackendError, got {shard_error:?}");
    };
    assert_eq!(std::fs::metadata(&shard_path).unwrap().len(), 0, "no keyless shard pages are written");

    let install_dir = TempDir::new("pragma-install");
    let backup = InstallKeyBackup::Directory(install_dir.0.join("backup"));
    persistence_kit::create_install_key(&install_dir.0, &backup).unwrap();
    let install_path = install_dir.file("key-pragma-failure.sqlite");
    let conn = persistence_kit::sqlite_open_v2(&install_path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").unwrap();
    let install_error = persistence_kit::apply_install_encryption_to_conn_with_backup(&conn, &install_path, &backup)
        .expect_err("the install key pragma must be denied");
    let rusqlite::Error::SqliteFailure(code, Some(install_message)) = install_error else {
        panic!("the helper must retain SqliteFailure, got {install_error:?}");
    };
    assert_eq!(i32::from(code.extended_code), ffi::SQLITE_AUTH);
    assert_eq!(std::fs::metadata(&install_path).unwrap().len(), 0, "no keyless install pages are written");

    let messages = [open_message, shard_message, install_message];
    for message in &messages {
        assert!(message.contains("PRAGMA key failed:"), "{messages:?}");
        assert!(message.contains("not authorized"), "{messages:?}");
        assert!(message.contains("rc=23"), "{messages:?}");
        assert!(message.contains("extended=23"), "{messages:?}");
        assert!(!message.contains(&key_hex), "the key must not appear in the error");
    }
}
