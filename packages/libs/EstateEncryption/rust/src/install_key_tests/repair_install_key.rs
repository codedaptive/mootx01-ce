// codechi:test zut
//! Explicit install-key repair (R-79, R-200)

use crate::*;
use super::support::*;
use crate::test_support::{entry_names, is_record_name_shape, setup, KEY_A};
#[cfg(unix)]
use crate::test_support::{inode, mode};

#[cfg(unix)]
use std::os::unix::fs::symlink;

#[test]
fn repair_replaces_wrong_length_key_file() {
    let (keys, _, backup) = setup("repair-length");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 7]).unwrap();
    #[cfg(unix)]
    let before_ino = inode(&path);
    assert_eq!(repair_install_key(&keys, &backup, &key).unwrap(), InstallKeyRepair::Replaced);
    assert_eq!(std::fs::read(&path).unwrap(), key);
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_file(), "db.key is a regular file");
    #[cfg(unix)]
    {
        assert_eq!(mode(&path), 0o600);
        assert_ne!(
            inode(&path),
            before_ino,
            "db.key has a new inode: the staged file was renamed into place, not written over db.key"
        );
    }
    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::KeyFile);
    assert_eq!(loaded.key, key);
}

/// A regular `db.key` at mode 0000 holds a valid 32-byte key that differs from
/// the backup. Repair cannot read that key, so it refuses at the key path with
/// the key-file phrase and leaves the file's bytes, mode and inode, and the key
/// directory, as they were.
#[cfg(unix)]
#[test]
fn repair_refuses_unreadable_key_file() {
    if skip_if_root("repair_refuses_unreadable_key_file",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root") {
        return;
    }
    let (keys, _, backup) = setup("repair-unreadable");
    let key = create_install_key(&keys, &backup).unwrap();
    let other: Vec<u8> = key.iter().map(|b| b ^ 0xff).collect();
    let path = install_key_path(&keys);
    std::fs::write(&path, &other).unwrap();
    set_mode(&path, 0o000);
    let before_ino = inode(&path);
    let before_names = entry_names(&keys);
    let result = repair_install_key(&keys, &backup, &key);
    let after_mode = mode(&path);
    let after_ino = inode(&path);
    let after_names = entry_names(&keys);
    set_mode(&path, 0o600);
    match result {
        Err(MigrationError::InstallKeyUnavailable { path: ref p, ref detail }) => {
            assert_eq!(*p, path.display().to_string(), "the refusal is at the key path");
            assert!(
                detail.starts_with("the key file cannot be read: "),
                "the refusal carries the key-file phrase: {detail:?}"
            );
        }
        unexpected => panic!("repair must refuse a key file it cannot read: {unexpected:?}"),
    }
    assert_eq!(after_mode, 0o000, "the refused file's mode must not change");
    assert_eq!(after_ino, before_ino, "db.key is the same inode it was before the repair");
    assert_eq!(after_names, before_names, "no temp or side file is left in the key directory");
    assert_eq!(std::fs::read(&path).unwrap(), other, "db.key keeps the key it held");
}

#[test]
fn repair_refuses_valid_differing_key_file() {
    let (keys, folder, backup) = setup("repair-differing");
    let key = create_install_key(&keys, &backup).unwrap();
    let other: Vec<u8> = key.iter().map(|b| b ^ 0xff).collect();
    let path = install_key_path(&keys);
    std::fs::write(&path, &other).unwrap();
    #[cfg(unix)]
    let before = std::fs::metadata(&path).unwrap();
    let result = repair_install_key(&keys, &backup, &key);
    assert_eq!(std::fs::read(&path).unwrap(), other);
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        let after = std::fs::metadata(&path).unwrap();
        assert_eq!(before.ino(), after.ino());
        assert_eq!(before.mode(), after.mode());
    }
    assert!(matches!(result, Err(MigrationError::InstallKeyBackupMismatch { path: ref p, backup: ref b })
        if *p == path.display().to_string() && *b == record_path(&folder, &keys).display().to_string()),
        "repair must refuse a valid differing key: {result:?}");
}

#[cfg(unix)]
#[test]
fn repair_result_is_mode_0600_from_wider_file() {
    let (keys, _, backup) = setup("repair-wide");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::write(&path, [5; 5]).unwrap();
    set_mode(&path, 0o644);
    assert_eq!(repair_install_key(&keys, &backup, &key).unwrap(), InstallKeyRepair::Replaced);
    assert_eq!(mode(&path), 0o600);
    assert_eq!(std::fs::read(&path).unwrap(), key);
}

#[test]
fn repair_leaves_equal_key_file_unchanged() {
    let (keys, _, backup) = setup("repair-equal");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    let before = std::fs::metadata(&path).unwrap();
    assert_eq!(repair_install_key(&keys, &backup, &key).unwrap(), InstallKeyRepair::Unchanged);
    let after = std::fs::metadata(&path).unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(before.ino(), after.ino());
    }
    assert_eq!(std::fs::read(&path).unwrap(), key);
}

#[test]
fn repair_recreates_absent_key_file() {
    let (keys, _, backup) = setup("repair-absent");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(repair_install_key(&keys, &backup, &key).unwrap(), InstallKeyRepair::Recreated);
    assert_eq!(std::fs::read(&path).unwrap(), key);
    #[cfg(unix)]
    assert_eq!(mode(&path), 0o600);
}

#[cfg(unix)]
#[test]
fn repair_refuses_symlink_at_key_path() {
    let (keys, _, backup) = setup("repair-link");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    let target = keys.parent().unwrap().join("target");
    std::fs::write(&target, [7; 7]).unwrap();
    std::fs::remove_file(&path).unwrap();
    symlink(&target, &path).unwrap();
    let result = repair_install_key(&keys, &backup, &key);
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&target).unwrap(), [7; 7]);
    assert!(matches!(result, Err(MigrationError::InstallKeyPathOccupied { path: ref p, kind: ref k })
        if *p == path.display().to_string() && k == "symbolic link"), "repair must refuse a symlink: {result:?}");
}

#[test]
fn repair_refuses_directory_at_key_path() {
    let (keys, _, backup) = setup("repair-directory");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let result = repair_install_key(&keys, &backup, &key);
    assert!(std::fs::symlink_metadata(&path).unwrap().is_dir());
    assert!(matches!(result, Err(MigrationError::InstallKeyPathOccupied { path: ref p, kind: ref k })
        if *p == path.display().to_string() && k == "directory"), "repair must refuse a directory: {result:?}");
}

#[cfg(unix)]
#[test]
fn repair_refuses_fifo_at_key_path() {
    use std::os::unix::fs::FileTypeExt;
    let (keys, _, backup) = setup("repair-fifo");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&path).status().unwrap();
    assert!(made.success(), "mkfifo must succeed");
    let result = repair_install_key(&keys, &backup, &key);
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
    assert!(matches!(result, Err(MigrationError::InstallKeyPathOccupied { path: ref p, kind: ref k })
        if *p == path.display().to_string() && k == "other"), "repair must refuse a fifo: {result:?}");
}

#[test]
fn repair_refuses_key_differing_from_backup_record() {
    let (keys, folder, backup) = setup("repair-backup-mismatch");
    let key = create_install_key(&keys, &backup).unwrap();
    let other: Vec<u8> = key.iter().map(|b| b ^ 0xff).collect();
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 7]).unwrap();
    let result = repair_install_key(&keys, &backup, &other);
    assert_eq!(std::fs::read(&path).unwrap(), [7; 7]);
    assert!(matches!(result, Err(MigrationError::InstallKeyBackupMismatch { path: ref p, backup: ref b })
        if *p == path.display().to_string() && *b == record_path(&folder, &keys).display().to_string()),
        "repair must refuse a key differing from the record: {result:?}");
}

#[test]
fn repair_refuses_absent_backup_record() {
    let (keys, folder, backup) = setup("repair-no-record");
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 7]).unwrap();
    let result = repair_install_key(&keys, &backup, &KEY_A);
    assert_eq!(std::fs::read(&path).unwrap(), [7; 7]);
    assert!(!folder.exists(), "refusal must not create the backup folder");
    assert!(matches!(result, Err(MigrationError::InstallKeyUnavailable { path: ref p, ref detail })
        if *p == record_path(&folder, &keys).display().to_string()
            && detail == "the backup record is absent"),
        "repair must name the absent backup record: {result:?}");
}

#[test]
fn repair_leaves_no_staging_temp() {
    let (keys, _, backup) = setup("repair-no-temp");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 7]).unwrap();
    let replaced = repair_install_key(&keys, &backup, &key);
    let names: Vec<_> = std::fs::read_dir(&keys).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from("db.key")]);
    assert_eq!(replaced.unwrap(), InstallKeyRepair::Replaced);
    let other: Vec<u8> = key.iter().map(|b| b ^ 0xff).collect();
    std::fs::write(&path, &other).unwrap();
    let refused = repair_install_key(&keys, &backup, &key);
    let names: Vec<_> = std::fs::read_dir(&keys).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from("db.key")]);
    assert!(matches!(refused, Err(MigrationError::InstallKeyBackupMismatch { .. })),
        "valid differing key must be refused: {refused:?}");
    assert_eq!(std::fs::read(&path).unwrap(), other);
}

/// A publish that fails after the staging temp is complete. The injected publish
/// checks the temp it is handed (a regular, owner-only file named
/// `.db.key.repair-<16 lowercase hex>` in the key directory), then fails. The
/// test asserts the failure is reported as a repair error, `db.key` keeps its
/// wrong-length bytes and inode, and no repair temp is left in the key directory.
#[test]
fn repair_failure_after_staging_removes_the_temp_and_keeps_db_key() {
    let (keys, _, backup) = setup("repair-publish-fails");
    let key = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    std::fs::write(&path, [7; 7]).unwrap();
    #[cfg(unix)]
    let before_ino = inode(&path);
    let mut seen_temp = false;
    let result = repair_install_key_with(&keys, &backup, &key, stage_temp, |temp, final_path| {
        seen_temp = true;
        assert_eq!(final_path, path.as_path(), "the publish targets db.key");
        assert_eq!(temp.parent(), Some(keys.as_path()), "the temp lives in the key directory");
        let name = temp.file_name().unwrap().to_str().unwrap();
        let random = name
            .strip_prefix(".db.key.repair-")
            .unwrap_or_else(|| panic!("temp name {name:?} is not .db.key.repair-<random>"));
        assert!(is_record_name_shape(random), "the random part is 16 lowercase hex, got {random:?}");
        assert!(
            std::fs::symlink_metadata(temp).unwrap().file_type().is_file(),
            "the staged temp is a regular file"
        );
        #[cfg(unix)]
        assert_eq!(mode(temp), 0o600, "the staged temp is owner-only");
        Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "injected publish failure"))
    });
    assert!(seen_temp, "the publish seam was called");
    assert!(
        matches!(result, Err(MigrationError::InstallKeyUnavailable { path: ref p, ref detail })
            if *p == path.display().to_string() && detail == "repair: injected publish failure"),
        "a failed publish is reported as a repair failure: {result:?}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), [7; 7], "db.key keeps its wrong-length bytes");
    #[cfg(unix)]
    assert_eq!(inode(&path), before_ino, "db.key is the same inode it was before the repair");
    assert_eq!(
        entry_names(&keys),
        vec![std::ffi::OsString::from("db.key")],
        "no repair temp remains in the key directory"
    );
}
