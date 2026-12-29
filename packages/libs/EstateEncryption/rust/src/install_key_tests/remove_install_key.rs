// codechi:test zut
//! R-33: remove_install_key

use crate::*;
use super::support::*;
use crate::test_support::{entry_names, setup, KEY_A};
#[cfg(unix)]
use crate::test_support::KEY_B;

#[cfg(unix)]
use std::{os::unix::fs::symlink, path::Path};

/// A hand-written record at this directory's record name holding `raw`, in a
/// 0700 folder: the format is written independently of the library.
#[cfg(unix)]
fn plant_record(folder: &Path, keys: &Path, raw: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    set_mode(folder, 0o700);
    std::fs::write(record_path(folder, keys), raw).unwrap();
}

/// Key and record both go, and the same directory then takes a NEW key with
/// no `InstallKeyBackupMismatch` (the regression R-39 holds PersistenceKit for).
#[test]
fn remove_deletes_the_key_then_its_record_and_a_new_key_follows() {
    let (keys, folder, backup) = setup("remove-both");
    establish(&keys, &backup, &KEY_A);
    assert!(record_path(&folder, &keys).exists(), "test premise");
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert!(std::fs::symlink_metadata(record_path(&folder, &keys)).is_err());
    let fresh = create_install_key(&keys, &backup).unwrap();
    assert_ne!(fresh, KEY_A.to_vec());
    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!((loaded.key, loaded.source), (fresh, InstallKeySource::KeyFile));
}

#[test]
fn remove_with_nothing_present_succeeds_and_creates_nothing() {
    let (keys, folder, backup) = setup("remove-none");
    remove_install_key(&keys, &backup).unwrap();
    assert!(!folder.exists(), "no backup folder is created by a removal");
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
}

/// A wrong-length key file is still this directory's key file: it goes too.
#[test]
fn remove_deletes_a_wrong_length_key_file_and_the_record() {
    let (keys, folder, backup) = setup("remove-short-key");
    establish(&keys, &backup, &KEY_A);
    std::fs::remove_file(install_key_path(&keys)).unwrap();
    std::fs::write(install_key_path(&keys), b"short").unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert!(std::fs::symlink_metadata(record_path(&folder, &keys)).is_err());
}

#[cfg(unix)]
#[test]
fn remove_refuses_a_link_at_the_key_path_and_removes_nothing() {
    let (keys, folder, backup) = setup("remove-link");
    let target = keys.parent().unwrap().join("elsewhere.key");
    std::fs::write(&target, KEY_A).unwrap();
    let mut record = KEY_A.to_vec();
    record.extend_from_slice(keys.to_str().unwrap().as_bytes());
    plant_record(&folder, &keys, &record);
    symlink(&target, install_key_path(&keys)).unwrap();
    match remove_install_key(&keys, &backup) {
        Err(MigrationError::InstallKeyPathOccupied { kind, .. }) => assert_eq!(kind, "symbolic link"),
        other => panic!("a link at the key path is refused: {other:?}"),
    }
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read(&target).unwrap(), KEY_A.to_vec());
    assert!(record_path(&folder, &keys).exists());
}

/// Another directory's record at this record name holds that directory's key:
/// the key file goes, the record stays byte for byte.
#[cfg(unix)]
#[test]
fn remove_leaves_another_directorys_record() {
    let (keys, folder, backup) = setup("remove-foreign");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    let mut foreign = KEY_B.to_vec();
    foreign.extend_from_slice(b"/some/other/estates");
    plant_record(&folder, &keys, &foreign);
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert_eq!(std::fs::read(record_path(&folder, &keys)).unwrap(), foreign);
}

/// A record whose owner cannot be confirmed (shorter than a key) stops the
/// removal before anything is deleted.
#[cfg(unix)]
#[test]
fn remove_refuses_an_unconfirmable_record_and_removes_nothing() {
    let (keys, folder, backup) = setup("remove-short-record");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    plant_record(&folder, &keys, b"0123");
    match remove_install_key(&keys, &backup) {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, record_path(&folder, &keys).display().to_string());
            assert_eq!(detail, "the backup record is 4 bytes, shorter than a key");
        }
        other => panic!("an unconfirmable record stops the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(install_key_path(&keys)).unwrap(), KEY_A.to_vec());
    assert_eq!(std::fs::read(record_path(&folder, &keys)).unwrap(), b"0123".to_vec());
}

#[cfg(unix)]
#[test]
fn remove_refuses_a_backup_folder_others_can_reach_and_removes_nothing() {
    let (keys, folder, backup) = setup("remove-open-folder");
    establish(&keys, &backup, &KEY_A);
    set_mode(&folder, 0o755);
    match remove_install_key(&keys, &backup) {
        Err(MigrationError::InstallKeyUnavailable { detail, .. }) => {
            assert!(detail.contains("mode 755"), "{detail}")
        }
        other => panic!("an open backup folder stops the removal: {other:?}"),
    }
    assert_eq!(std::fs::read(install_key_path(&keys)).unwrap(), KEY_A.to_vec());
    assert!(record_path(&folder, &keys).exists());
}

/// A staging temp of this directory, left by an interrupted write, goes with the
/// record: one is a hard link to the record (the shape a publish takes) and one
/// is a plain file. Both hold key bytes, so erasure must not leave them behind.
#[test]
fn remove_sweeps_this_directorys_staging_temps() {
    let (keys, folder, backup) = setup("remove-sweep-temps");
    establish(&keys, &backup, &KEY_A);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let linked = folder.join(format!(".{record_name}.0123456789abcdef.tmp"));
    std::fs::hard_link(record_path(&folder, &keys), &linked).unwrap();
    let plain = folder.join(format!(".{record_name}.fedcba9876543210.tmp"));
    std::fs::write(&plain, b"partial record").unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert_eq!(entry_names(&folder), Vec::<std::ffi::OsString>::new(), "the temps go with the record");
}

/// A staging temp with no record beside it (a crash before the publish that would
/// have made the record) is deleted too: the sweep does not depend on a record.
#[cfg(unix)]
#[test]
fn remove_sweeps_a_staging_temp_when_no_record_is_left() {
    let (keys, folder, backup) = setup("remove-sweep-no-record");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o700);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let temp = folder.join(format!(".{record_name}.0123456789abcdef.tmp"));
    std::fs::write(&temp, b"partial").unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
    assert_eq!(entry_names(&folder), Vec::<std::ffi::OsString>::new(), "the temp is swept");
}

/// Only this directory's temps are swept. Another directory's temp, and names
/// close to the pattern but not exactly it (uppercase or short hex, no leading
/// dot, another suffix), stay in the folder.
#[test]
fn remove_leaves_other_directorys_temps_and_near_misses() {
    let (keys, folder, backup) = setup("remove-sweep-others");
    establish(&keys, &backup, &KEY_A);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    let own = folder.join(format!(".{record_name}.0123456789abcdef.tmp"));
    std::fs::hard_link(record_path(&folder, &keys), &own).unwrap();
    // The names below differ from `own` in more than case. On a case-insensitive
    // volume an uppercase variant of `own` is the same file as `own`, which is a
    // hard link to the record, so writing it would write the record.
    let others = [
        ".fedcba9876543210.0123456789abcdef.tmp".to_string(),
        format!(".{record_name}.0123456789abcdeg.tmp"),
        format!(".{record_name}.0123456789abcde.tmp"),
        format!("{record_name}.0123456789abcdef.tmp"),
        format!(".{record_name}.0123456789abcdef.tmp.bak"),
    ];
    for name in &others {
        std::fs::write(folder.join(name), b"left alone").unwrap();
    }
    let mut survivors: Vec<std::ffi::OsString> =
        others.iter().map(|name| std::ffi::OsString::from(name.as_str())).collect();
    survivors.sort();
    remove_install_key(&keys, &backup).unwrap();
    assert_eq!(entry_names(&folder), survivors, "this directory's temp is swept; the others stay");
}

#[test]
fn remove_sweeps_a_valid_temp_and_leaves_an_uppercase_near_miss() {
    let (keys, folder, backup) = setup("remove-sweep-uppercase");
    establish(&keys, &backup, &KEY_A);
    let record_name = install_key_backup_record_name(&keys).unwrap();
    // No hard link to the record is planted here. The valid temp and the near
    // miss differ in more than case, so they are two files on every volume.
    let valid = folder.join(format!(".{record_name}.fedcba9876543210.tmp"));
    std::fs::write(&valid, b"swept").unwrap();
    let near_miss = format!(".{record_name}.0123456789ABCDEF.tmp");
    std::fs::write(folder.join(&near_miss), b"left alone").unwrap();
    remove_install_key(&keys, &backup).unwrap();
    assert_eq!(
        entry_names(&folder),
        vec![std::ffi::OsString::from(near_miss)],
        "the valid temp is swept; an uppercase hex suffix is not a staging temp"
    );
}
