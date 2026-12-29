//! Helpers more than one install-key test piece uses.

use crate::test_support::{setup, KEY_A};
use crate::*;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

pub(super) fn record_path(folder: &Path, keys: &Path) -> PathBuf {
    folder.join(install_key_backup_record_name(keys).unwrap())
}

#[cfg(unix)]
pub(super) fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A good key file plus its backup record, established through the product
/// path itself (good key + absent backup writes the record).
pub(super) fn establish(keys: &Path, backup: &InstallKeyBackup, key: &[u8]) {
    std::fs::write(install_key_path(keys), key).unwrap();
    let loaded = load_install_key(keys, backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::KeyFile);
}

/// Bytes that are not a SQLite header: 4096 of `0xA5`. A file of these
/// classifies `Ciphertext`.
pub(super) fn ciphertext_bytes() -> Vec<u8> {
    vec![0xA5; 4096]
}

/// An estate manifest in GeniusLocusKit's format recording `encryption`.
pub(super) fn manifest(encryption: &str) -> String {
    format!(
        r#"{{"fileVersion":1,"name":"default","schemaVersion":1,"formatVersion":{{"major":1,"minor":8}},"encryption":"{encryption}","created":"2026-10-17T00:00:00Z"}}"#
    )
}

/// The error a create that must refuse returned. A create that returns a key
/// fails the test here, and the key bytes are not printed.
pub(super) fn create_refusal(keys: &Path, backup: &InstallKeyBackup) -> MigrationError {
    match create_install_key(keys, backup) {
        Err(e) => e,
        Ok(_) => panic!("create_install_key returned a key over an encrypted estate"),
    }
}

/// The R-78 refusal naming `estate` in `keys`, with the key path and the
/// backup record location that `create` reports.
pub(super) fn encrypted_refusal(keys: &Path, folder: &Path, estate: &str) -> MigrationError {
    MigrationError::InstallKeyMissingForEncryptedEstate {
        path: install_key_path(keys).display().to_string(),
        backup: record_path(folder, keys).display().to_string(),
        estate: estate.to_string(),
    }
}

/// The side effects an R-78 refusal must not have, for a test whose backup
/// folder was absent before the call: no key file, no record, no folder.
pub(super) fn assert_nothing_written(keys: &Path, folder: &Path) {
    assert!(
        std::fs::symlink_metadata(install_key_path(keys)).is_err(),
        "no key file may be written"
    );
    assert!(
        std::fs::symlink_metadata(record_path(folder, keys)).is_err(),
        "no backup record may be written"
    );
    assert!(
        std::fs::symlink_metadata(folder).is_err(),
        "no backup folder may be created"
    );
}

/// A create that must succeed made a 32-byte key file and its backup record.
pub(super) fn assert_key_created(keys: &Path, folder: &Path, backup: &InstallKeyBackup) {
    let key = create_install_key(keys, backup).unwrap();
    assert_eq!(key.len(), INSTALL_KEY_BYTE_COUNT);
    assert_eq!(std::fs::read(install_key_path(keys)).unwrap(), key);
    assert_eq!(
        &std::fs::read(record_path(folder, keys)).unwrap()[..INSTALL_KEY_BYTE_COUNT],
        &key[..]
    );
}

pub(super) const FOREIGN_PATH: &str = "/some/other/estates";
pub(super) const FOREIGN_DETAIL: &str = "the backup record belongs to another directory";

pub(super) fn record_bytes(key: &[u8], directory: &str) -> Vec<u8> {
    [key, directory.as_bytes()].concat()
}

pub(super) fn setup_move(tag: &str) -> (PathBuf, PathBuf, PathBuf, InstallKeyBackup) {
    let (from, folder, backup) = setup(tag);
    establish(&from, &backup, &KEY_A);
    let to = from.parent().unwrap().join("catalog");
    (from, to, folder, backup)
}

pub(super) fn plant_temp(folder: &Path, keys: &Path) {
    let name = install_key_backup_record_name(keys).unwrap();
    std::fs::write(folder.join(format!(".{name}.0123456789abcdef.tmp")), b"partial").unwrap();
}

#[cfg(not(windows))]
pub(super) fn relative_home_detail(value: &str) -> String {
    format!(
        "HOME is \"{value}\", which is not an absolute path, so the install key backup folder \
         would depend on the current directory; set HOME to your home directory and start again"
    )
}
