// codechi:test zut
//! Atomic key-file create (K7-K9): a stale create temp, and repair's recreate.

use crate::*;
use super::support::*;
use crate::test_support::{entry_names, setup, KEY_B};
#[cfg(unix)]
use crate::test_support::mode;

/// The name of a stale create temp the remove and load tests plant: the
/// `.db.key.create-<16 lowercase hex>` shape a crash between staging and unlink
/// would leave.
const STALE_CREATE_TEMP: &str = ".db.key.create-0123456789abcdef";

/// K7: a stale `.db.key.create-*` left by a crash is an entry like any other to
/// the R-45 check. Remove refuses naming it, and `db.key`, the record and the
/// temp all remain. Deleting the temp by hand clears the refusal.
#[test]
fn remove_reports_a_stale_create_temp_as_in_use() {
    let (keys, folder, backup) = setup("atomic-remove-stale-temp");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    let temp = keys.join(STALE_CREATE_TEMP);
    std::fs::write(&temp, KEY_B).unwrap();

    match remove_install_key(&keys, &backup) {
        Err(MigrationError::InstallKeyDirectoryInUse { path: p, entry }) => {
            assert_eq!(p, path.display().to_string());
            assert_eq!(entry, STALE_CREATE_TEMP);
        }
        other => panic!("a stale create temp refuses the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(&path).unwrap(), key, "db.key is left");
    assert!(record_path(&folder, &keys).exists(), "the record is left");
    assert_eq!(std::fs::read(&temp).unwrap(), KEY_B, "the temp is left as found");

    std::fs::remove_file(&temp).unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(&path).is_err());
    assert!(std::fs::symlink_metadata(record_path(&folder, &keys)).is_err());
}

/// K8: load never reads a stale create temp. With `db.key` gone and a temp of
/// other bytes beside it, load recreates `db.key` from the backup record, and
/// the temp is neither swept nor changed.
#[test]
fn load_ignores_a_stale_create_temp() {
    let (keys, _folder, backup) = setup("atomic-load-stale-temp");
    let key = create_install_key(&keys, &backup).unwrap();
    assert_ne!(key, KEY_B.to_vec(), "the temp's bytes differ from the key");
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();
    let temp = keys.join(STALE_CREATE_TEMP);
    std::fs::write(&temp, KEY_B).unwrap();

    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::RecreatedFromBackup);
    assert_eq!(loaded.key, key, "the backup key, not the temp's bytes");
    assert_eq!(std::fs::read(&path).unwrap(), key);
    assert_eq!(std::fs::read(&temp).unwrap(), KEY_B, "the stale temp is unchanged");
}

/// K9: repair's absent-key path recreates `db.key` through the create, and
/// leaves only `db.key`, owner-only and 32 bytes.
#[test]
fn repair_recreate_leaves_no_temp() {
    let (keys, _folder, backup) = setup("atomic-repair-recreate");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();

    assert_eq!(repair_install_key(&keys, &backup, &key).unwrap(), InstallKeyRepair::Recreated);
    assert_eq!(entry_names(&keys), vec![std::ffi::OsString::from("db.key")]);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(bytes.len(), INSTALL_KEY_BYTE_COUNT);
    assert_eq!(bytes, key);
    #[cfg(unix)]
    assert_eq!(mode(&path), 0o600);
}
