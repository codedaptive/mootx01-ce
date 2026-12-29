// codechi:test zut
//! load_install_key refusals: an occupied key path, a backup folder others can reach
//! or that is not a directory, and key paths or records that cannot be inspected.

use crate::*;
use super::support::*;
use crate::test_support::{setup, KEY_A, KEY_B};
#[cfg(unix)]
use crate::test_support::{fresh_dir, mode};

#[cfg(unix)]
use std::{os::unix::fs::symlink, path::Path};

#[cfg(unix)]
#[test]
fn key_path_occupied_by_a_link_or_directory_is_refused_by_load_and_create() {
    let (keys, folder, backup) = setup("occupied");
    let path = install_key_path(&keys);
    let target = keys.join("target.bin");
    std::fs::write(&target, KEY_A).unwrap();

    // Each case runs with a good backup record present: K-3 holds "whatever
    // the backup holds". The record is planted directly because the key path
    // is occupied in every case.
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o700);
    let mut record = KEY_A.to_vec();
    record.extend_from_slice(keys.to_str().unwrap().as_bytes());
    std::fs::write(record_path(&folder, &keys), &record).unwrap();

    let cases: [(&str, &dyn Fn()); 3] = [
        ("symbolic link", &|| symlink(keys.join("does-not-exist"), &path).unwrap()),
        ("symbolic link", &|| symlink(&target, &path).unwrap()),
        ("directory", &|| std::fs::create_dir(&path).unwrap()),
    ];
    for (kind, make) in cases {
        make();
        let expected = MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: kind.to_string(),
        };
        assert_eq!(load_install_key(&keys, &backup).unwrap_err(), expected);
        assert_eq!(create_install_key(&keys, &backup).unwrap_err(), expected);

        let meta = std::fs::symlink_metadata(&path).expect("the entry must still be there");
        if kind == "directory" {
            assert!(meta.is_dir());
            std::fs::remove_dir(&path).unwrap();
        } else {
            assert!(meta.file_type().is_symlink());
            std::fs::remove_file(&path).unwrap();
        }
        assert_eq!(std::fs::read(&target).unwrap(), KEY_A, "the link target is untouched");
        assert!(std::fs::symlink_metadata(keys.join("does-not-exist")).is_err());
        assert_eq!(std::fs::read(record_path(&folder, &keys)).unwrap(), record);
    }
}

/// K-3 before the backup: an occupied key path is reported even when the
/// backup folder is itself refused (0750). Goes red if `classify_key_path`
/// moves after `read_backup_record` in `load_install_key`.
#[cfg(unix)]
#[test]
fn an_occupied_key_path_wins_over_a_bad_backup_folder() {
    let (keys, folder, backup) = setup("occupied-beats-0750");
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o750);
    let path = install_key_path(&keys);
    std::fs::create_dir(&path).unwrap();

    assert_eq!(
        load_install_key(&keys, &backup).unwrap_err(),
        MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: "directory".to_string(),
        }
    );
    assert!(std::fs::symlink_metadata(&path).unwrap().is_dir(), "left intact");
}

#[cfg(unix)]
#[test]
fn a_backup_folder_other_users_can_reach_is_a_loud_error() {
    let (keys, folder, backup) = setup("backup-0755");
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o755);
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();

    for err in [
        load_install_key(&keys, &backup).unwrap_err(),
        create_install_key(&fresh_dir("backup-0755-create"), &backup).unwrap_err(),
    ] {
        match &err {
            MigrationError::InstallKeyUnavailable { path, detail } => {
                assert_eq!(path, &folder.display().to_string());
                assert!(detail.contains("chmod 700"), "{detail}");
            }
            other => panic!("expected InstallKeyUnavailable, got {other:?}"),
        }
    }
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0, "nothing written");
    assert_eq!(mode(&folder), 0o755, "the folder's mode is the user's to fix");
}

/// The detail given for a backup location that is not a directory.
#[cfg(unix)]
fn not_a_directory_detail(folder: &Path) -> String {
    format!(
        "the key backup location is not a directory (links are not followed); move it aside, \
         or replace it with a folder only you can reach (`chmod 700 {}`), and start again",
        folder.display()
    )
}

#[cfg(unix)]
#[test]
fn a_backup_location_that_is_a_link_or_a_file_is_loud_on_load_and_create() {
    for occupant in ["link", "file"] {
        let (keys, folder, backup) = setup("backup-not-dir");
        if occupant == "link" {
            // A link to a perfectly good 0700 folder is still refused: links
            // are never followed.
            let real = folder.with_file_name("real-backup");
            std::fs::create_dir(&real).unwrap();
            set_mode(&real, 0o700);
            symlink(&real, &folder).unwrap();
        } else {
            std::fs::write(&folder, b"not a folder").unwrap();
        }
        let expected = MigrationError::InstallKeyUnavailable {
            path: folder.display().to_string(),
            detail: not_a_directory_detail(&folder),
        };
        // The key is ABSENT, so without the folder check this load would be
        // InstallKeyUnrecoverable: the folder check must win.
        assert_eq!(load_install_key(&keys, &backup).unwrap_err(), expected, "{occupant}");
        assert_eq!(create_install_key(&keys, &backup).unwrap_err(), expected, "{occupant}");
        assert!(
            std::fs::symlink_metadata(install_key_path(&keys)).is_err(),
            "{occupant}: no key file may be written"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_loose_backup_folder_wins_over_unrecoverable_when_the_key_is_missing() {
    let (keys, folder, backup) = setup("backup-0750-nokey");
    std::fs::create_dir_all(&folder).unwrap();
    set_mode(&folder, 0o750);
    let expected = MigrationError::InstallKeyUnavailable {
        path: folder.display().to_string(),
        detail: format!(
            "the key backup folder has mode 750 and other users can reach it; run `chmod 700 {}` \
             and start again",
            folder.display()
        ),
    };
    assert_eq!(load_install_key(&keys, &backup).unwrap_err(), expected);
}

#[cfg(unix)]
#[test]
fn an_uninspectable_key_path_is_unavailable_not_unrecoverable() {
    if skip_if_root(
        "an_uninspectable_key_path_is_unavailable_not_unrecoverable",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root",
    ) {
        return;
    }
    let root = fresh_dir("load-locked-parent");
    let locked = root.join("locked");
    let keys = locked.join("estates");
    std::fs::create_dir_all(&keys).unwrap();
    let backup = InstallKeyBackup::Directory(root.join("backup"));
    set_mode(&locked, 0o000);

    let err = load_install_key(&keys, &backup).unwrap_err();
    set_mode(&locked, 0o700);
    match &err {
        MigrationError::InstallKeyUnavailable { path, .. } => {
            assert_eq!(path, &install_key_path(&keys).display().to_string());
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
    assert!(std::fs::symlink_metadata(root.join("backup")).is_err(), "nothing written");
}

#[cfg(unix)]
#[test]
fn an_uninspectable_record_is_unavailable_with_a_good_key_and_unrecoverable_without() {
    if skip_if_root(
        "an_uninspectable_record_is_unavailable_with_a_good_key_and_unrecoverable_without",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, folder, backup) = setup("record-uninspectable");
    std::fs::create_dir_all(&folder).unwrap();
    // 0o000 passes the group/other check but denies the lstat of the record.
    set_mode(&folder, 0o000);
    let record = record_path(&folder, &keys).display().to_string();

    let absent = load_install_key(&keys, &backup).unwrap_err();
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    let good = load_install_key(&keys, &backup).unwrap_err();
    set_mode(&folder, 0o700);

    match &absent {
        MigrationError::InstallKeyUnrecoverable { backup: b, detail, .. } => {
            assert_eq!(b, &record);
            // Detail shape: "<key-file detail>; <backup detail>".
            assert!(detail.starts_with("the key file is absent; "), "{detail}");
        }
        other => panic!("expected InstallKeyUnrecoverable, got {other:?}"),
    }
    match &good {
        MigrationError::InstallKeyUnavailable { path, .. } => assert_eq!(path, &record),
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
}

#[test]
fn a_good_key_with_another_directorys_record_is_unavailable_naming_the_record() {
    let (keys, folder, backup) = setup("good-key-foreign-record");
    std::fs::create_dir_all(&folder).unwrap();
    #[cfg(unix)]
    set_mode(&folder, 0o700);
    let record = record_path(&folder, &keys);
    let mut foreign = KEY_B.to_vec();
    foreign.extend_from_slice(b"/somewhere/else");
    std::fs::write(&record, &foreign).unwrap();
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();

    match load_install_key(&keys, &backup).unwrap_err() {
        MigrationError::InstallKeyUnavailable { path, detail } => {
            assert_eq!(path, record.display().to_string());
            assert!(detail.contains("another directory"), "{detail}");
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
    assert_eq!(std::fs::read(&record).unwrap(), foreign, "the record is never overwritten");
}
