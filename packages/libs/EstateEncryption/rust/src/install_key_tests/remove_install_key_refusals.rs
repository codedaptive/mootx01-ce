// codechi:test zut
//! R-33 / R-45: what stops remove_install_key, and the order of its checks.

use crate::*;
use super::support::*;
use crate::test_support::{setup, KEY_A};
#[cfg(unix)]
use crate::test_support::entry_names;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::symlink;

/// A backup folder that cannot be listed stops the removal at the record
/// location, because the listing cannot prove the folder holds no temp of this
/// record. Mode 0300 gives the owner write and search but no read: the folder
/// check passes and the listing fails. The listing is a check that runs before
/// any deletion, so the key file and the record, both established here, are
/// left in place.
#[cfg(unix)]
#[test]
fn remove_refuses_an_unlistable_backup_folder_at_the_record_location() {
    if skip_if_root(
        "remove_refuses_an_unlistable_backup_folder_at_the_record_location",
        "euid 0 reads a mode 300 folder, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, folder, backup) = setup("remove-unlistable");
    establish(&keys, &backup, &KEY_A);
    set_mode(&folder, 0o300);
    let listing = std::fs::read_dir(&folder).err().expect("premise: the folder cannot be listed");
    let result = remove_install_key(&keys, &backup);
    set_mode(&folder, 0o700);
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, record_path(&folder, &keys).display().to_string());
            assert_eq!(detail, format!("remove the key backup: {listing}"));
        }
        other => panic!("an unlistable backup folder stops the removal: {other:?}"),
    }
    assert!(install_key_path(&keys).exists(), "the key file is left: the listing is checked first");
    assert!(record_path(&folder, &keys).exists(), "the record is left");
}

/// A staging temp that cannot be unlinked stops the removal at the record
/// location and is left as found. Mode 0500 keeps the folder listable, so the
/// temp is found and its unlink is refused.
#[cfg(unix)]
#[test]
fn remove_refuses_an_undeletable_staging_temp_at_the_record_location() {
    if skip_if_root(
        "remove_refuses_an_undeletable_staging_temp_at_the_record_location",
        "euid 0 unlinks inside a mode 500 folder, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, folder, backup) = setup("remove-undeletable-temp");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o700);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let temp = folder.join(format!(".{record_name}.0123456789abcdef.tmp"));
    std::fs::write(&temp, b"partial").unwrap();
    set_mode(&folder, 0o500);
    let unlink = std::fs::remove_file(&temp).err().expect("premise: the temp cannot be unlinked");
    let result = remove_install_key(&keys, &backup);
    set_mode(&folder, 0o700);
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, record_path(&folder, &keys).display().to_string());
            assert_eq!(detail, format!("remove the key backup: {unlink}"));
        }
        other => panic!("an undeletable staging temp stops the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(&temp).unwrap(), b"partial".to_vec(), "the temp is left as found");
}

/// F2: assert that the removal refuses `temp`, a staging-temp name holding
/// something other than a regular file, with the temp's full path and the phrase.
/// Nothing is deleted: the key file, the record and the planted entry all remain,
/// and the backup folder holds exactly the record and the temp.
#[cfg(unix)]
fn assert_non_regular_temp_refused(
    keys: &Path,
    folder: &Path,
    backup: &InstallKeyBackup,
    temp: &Path,
) {
    match remove_install_key(keys, backup) {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, temp.display().to_string(), "the refusal names the temp's full path");
            assert_eq!(detail, "the key backup staging temp is not a regular file");
        }
        other => panic!("a non-regular staging temp stops the removal: {other:?}"),
    }
    assert!(std::fs::symlink_metadata(install_key_path(keys)).is_ok(), "the key file is left");
    assert!(std::fs::symlink_metadata(record_path(folder, keys)).is_ok(), "the record is left");
    assert!(std::fs::symlink_metadata(temp).is_ok(), "the planted entry is left");
    let mut expected = vec![
        std::ffi::OsString::from(install_key_backup_record_name(keys).unwrap()),
        temp.file_name().unwrap().to_os_string(),
    ];
    expected.sort();
    assert_eq!(entry_names(folder), expected, "nothing else in the backup folder is deleted");
}

/// F2: a staging-temp name that holds a directory, or a dangling symlink, is not a
/// temp this library wrote. The removal check refuses it before anything is
/// deleted, so the key file and this directory's record stay in place with the
/// planted entry. Each case runs in its own fresh directory.
#[cfg(unix)]
#[test]
fn remove_refuses_a_staging_temp_that_is_not_a_regular_file() {
    // (a) a directory at the temp name.
    let (keys, folder, backup) = setup("remove-temp-directory");
    establish(&keys, &backup, &KEY_A);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let directory_temp = folder.join(format!(".{record_name}.0123456789abcdef.tmp"));
    std::fs::create_dir(&directory_temp).unwrap();
    assert_non_regular_temp_refused(&keys, &folder, &backup, &directory_temp);
    assert!(
        std::fs::symlink_metadata(&directory_temp).unwrap().is_dir(),
        "the directory is left as found"
    );

    // (b) a dangling symlink at a temp name. The link is refused, not followed or removed.
    let (keys, folder, backup) = setup("remove-temp-symlink");
    establish(&keys, &backup, &KEY_A);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let link_temp = folder.join(format!(".{record_name}.fedcba9876543210.tmp"));
    let target = folder.join("missing-target");
    symlink(&target, &link_temp).unwrap();
    assert_non_regular_temp_refused(&keys, &folder, &backup, &link_temp);
    assert!(
        std::fs::symlink_metadata(&link_temp).unwrap().file_type().is_symlink(),
        "the symlink is left as found"
    );
    assert_eq!(std::fs::read_link(&link_temp).unwrap(), target, "the symlink keeps its target");
}

/// R-45: assert a refusal names `entry` and removed nothing.
fn assert_in_use_and_intact(keys: &Path, folder: &Path, backup: &InstallKeyBackup, entry: &str) {
    match remove_install_key(keys, backup) {
        Err(MigrationError::InstallKeyDirectoryInUse { path, entry: found }) => {
            assert_eq!(path, install_key_path(keys).display().to_string());
            assert_eq!(found, entry);
        }
        other => panic!("a directory holding {entry} refuses the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(install_key_path(keys)).unwrap(), KEY_A.to_vec());
    assert!(record_path(folder, keys).exists(), "the record is left");
}

/// R-45: the key belongs to its directory, and the directory may hold other
/// estates. While anything but `db.key` is there, nothing is removed; once the
/// estate's files are gone the same call succeeds.
#[test]
fn remove_refuses_while_the_directory_holds_an_estate() {
    let (keys, folder, backup) = setup("remove-in-use");
    establish(&keys, &backup, &KEY_A);
    let estate = keys.join("estate.sqlite");
    std::fs::write(&estate, b"x").unwrap();
    assert_in_use_and_intact(&keys, &folder, &backup, "estate.sqlite");
    std::fs::remove_file(&estate).unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert!(std::fs::symlink_metadata(record_path(&folder, &keys)).is_err());
}

/// R-45: WAL and journal files count as entries, empty or not.
#[test]
fn remove_counts_wal_and_journal_files() {
    let (keys, folder, backup) = setup("remove-wal");
    establish(&keys, &backup, &KEY_A);
    for name in ["estate.sqlite-wal", "estate.sqlite-journal"] {
        let sibling = keys.join(name);
        std::fs::write(&sibling, b"").unwrap();
        assert_in_use_and_intact(&keys, &folder, &backup, name);
        std::fs::remove_file(&sibling).unwrap();
    }
}

/// R-45: the entry named is the lowest by UTF-8 bytes, whatever the listing
/// order; dotfiles and subdirectories count.
#[test]
fn remove_names_the_lowest_entry_and_counts_dotfiles_and_directories() {
    let (keys, folder, backup) = setup("remove-order");
    establish(&keys, &backup, &KEY_A);
    std::fs::write(keys.join("b.sqlite"), b"").unwrap();
    std::fs::write(keys.join("a.sqlite"), b"").unwrap();
    assert_in_use_and_intact(&keys, &folder, &backup, "a.sqlite");
    std::fs::remove_file(keys.join("a.sqlite")).unwrap();
    std::fs::remove_file(keys.join("b.sqlite")).unwrap();

    std::fs::write(keys.join(".hidden"), b"").unwrap();
    assert_in_use_and_intact(&keys, &folder, &backup, ".hidden");
    std::fs::remove_file(keys.join(".hidden")).unwrap();

    std::fs::create_dir(keys.join("sub")).unwrap();
    assert_in_use_and_intact(&keys, &folder, &backup, "sub");
}

/// Order guard (SPEC § 8.6a steps 1 and 2): with a link at the key path AND
/// another entry in the directory, the occupied key path is the error.
#[cfg(unix)]
#[test]
fn remove_reports_an_occupied_key_path_before_a_busy_directory() {
    let (keys, _folder, backup) = setup("remove-occupied-busy");
    let target = keys.parent().unwrap().join("elsewhere.key");
    std::fs::write(&target, KEY_A).unwrap();
    symlink(&target, install_key_path(&keys)).unwrap();
    std::fs::write(keys.join("estate.sqlite"), b"x").unwrap();
    match remove_install_key(&keys, &backup) {
        Err(MigrationError::InstallKeyPathOccupied { kind, .. }) => assert_eq!(kind, "symbolic link"),
        other => panic!("the occupied key path is reported first: {other:?}"),
    }
    assert!(keys.join("estate.sqlite").exists());
}

/// R-45: a key directory that cannot be listed (mode 0300: search but no
/// read) is `InstallKeyUnavailable` naming the directory, and nothing is
/// removed. Root lists a 0300 directory, so the gate is void and skipped.
#[cfg(unix)]
#[test]
fn remove_refuses_a_key_directory_it_cannot_list_and_removes_nothing() {
    if skip_if_root(
        "remove_refuses_a_key_directory_it_cannot_list_and_removes_nothing",
        "a 0300 directory is listable by root, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, folder, backup) = setup("remove-unlistable");
    establish(&keys, &backup, &KEY_A);
    let record_before = std::fs::read(record_path(&folder, &keys)).unwrap();
    set_mode(&keys, 0o300);
    let result = remove_install_key(&keys, &backup);
    set_mode(&keys, 0o700);
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, keys.display().to_string());
            assert_eq!(detail, "list the key directory: Permission denied (os error 13)");
        }
        other => panic!("an unlistable key directory stops the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(install_key_path(&keys)).unwrap(), KEY_A.to_vec());
    assert_eq!(std::fs::read(record_path(&folder, &keys)).unwrap(), record_before);
}

/// Order guard (SPEC § 8.6a): the key path is classified before the record is
/// located. The directory is a non-UTF-8 name under a regular file, so the key
/// path's `lstat` fails with ENOTDIR and the record name cannot be computed;
/// the key path's error is the one reported.
#[cfg(unix)]
#[test]
fn remove_reports_the_key_path_before_an_unstandardizable_directory() {
    use std::os::unix::ffi::OsStrExt;
    let (keys, _folder, backup) = setup("remove-not-utf8");
    let file = keys.join("plain-file");
    std::fs::write(&file, b"x").unwrap();
    let directory = file.join(std::ffi::OsStr::from_bytes(b"\xff"));
    match remove_install_key(&directory, &backup) {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, install_key_path(&directory).display().to_string());
            assert_eq!(detail, "inspect: Not a directory (os error 20)");
        }
        other => panic!("the key path is inspected first: {other:?}"),
    }
}
