// codechi:test zut
//! load_install_key

use crate::*;
use super::support::*;
use crate::test_support::{setup, KEY_A, KEY_B};
#[cfg(unix)]
use crate::test_support::mode;

#[cfg(unix)]
#[test]
fn load_unreadable_key_file_uses_backup_and_leaves_the_file_untouched() {
    if skip_if_root(
        "load_unreadable_key_file_uses_backup_and_leaves_the_file_untouched",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root",
    ) {
        return;
    }
    let (keys, _folder, backup) = setup("load-unreadable");
    establish(&keys, &backup, &KEY_A);
    let path = install_key_path(&keys);
    set_mode(&path, 0o000);

    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::RestoredFromBackup);
    assert_eq!(loaded.key, KEY_A);

    assert_eq!(mode(&path), 0o000, "the unreadable file's mode must not change");
    set_mode(&path, 0o600);
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the file's bytes must not change");
}

#[test]
fn load_wrong_length_key_file_uses_backup_and_leaves_the_file_untouched() {
    let (keys, _folder, backup) = setup("load-short");
    establish(&keys, &backup, &KEY_A);
    let path = install_key_path(&keys);
    std::fs::write(&path, b"short").unwrap();

    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::RestoredFromBackup);
    assert_eq!(loaded.key, KEY_A);
    assert_eq!(std::fs::read(&path).unwrap(), b"short");
}

#[test]
fn load_missing_key_file_is_recreated_from_the_backup() {
    let (keys, _folder, backup) = setup("load-recreate");
    establish(&keys, &backup, &KEY_A);
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();

    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::RecreatedFromBackup);
    assert_eq!(loaded.key, KEY_A);
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A);
    #[cfg(unix)]
    assert_eq!(mode(&path), 0o600);

    // The recreated file is now the key file of record.
    assert_eq!(load_install_key(&keys, &backup).unwrap().source, InstallKeySource::KeyFile);
}

#[test]
fn load_with_neither_key_nor_backup_is_unrecoverable_and_creates_nothing() {
    let (keys, folder, backup) = setup("load-unrecoverable");
    let path = install_key_path(&keys);

    let err = load_install_key(&keys, &backup).unwrap_err();
    let record = record_path(&folder, &keys).display().to_string();
    match &err {
        MigrationError::InstallKeyUnrecoverable { path: p, backup: b, .. } => {
            assert_eq!(p, &path.display().to_string());
            assert_eq!(b, &record);
        }
        other => panic!("expected InstallKeyUnrecoverable, got {other:?}"),
    }
    let text = err.to_string();
    assert!(text.contains(&path.display().to_string()), "{text}");
    assert!(text.contains(&record), "{text}");
    assert!(text.contains("will not make a new key"), "{text}");

    assert!(std::fs::symlink_metadata(&path).is_err(), "no key file may be created");
    assert!(std::fs::symlink_metadata(&folder).is_err(), "no backup folder may be created");
}

/// K-7: the whole message for an absent key and an absent backup.
#[test]
fn unrecoverable_text_for_absent_key_and_absent_backup_renders_the_full_message() {
    let (keys, folder, backup) = setup("text-absent-absent");
    let path = install_key_path(&keys).display().to_string();
    let record = record_path(&folder, &keys).display().to_string();
    assert_eq!(
        load_install_key(&keys, &backup).unwrap_err().to_string(),
        format!(
            "the estate key at {path} cannot be read and no usable backup was found at {record} \
             (the key file is absent; the backup record is absent). MOOTx01 will not make a new \
             key: a new key cannot open estates encrypted with the old one. Restore db.key (32 \
             bytes, owner-only) to {path} from your own copy, or restore the backup to {record}, \
             then start again."
        )
    );
}

/// K-7: the whole message for a 5-byte key and an absent backup.
#[test]
fn unrecoverable_text_for_a_wrong_length_key_and_absent_backup_renders_the_full_message() {
    let (keys, folder, backup) = setup("text-short-absent");
    std::fs::write(install_key_path(&keys), b"short").unwrap();
    let path = install_key_path(&keys).display().to_string();
    let record = record_path(&folder, &keys).display().to_string();
    assert_eq!(
        load_install_key(&keys, &backup).unwrap_err().to_string(),
        format!(
            "the estate key at {path} cannot be read and no usable backup was found at {record} \
             (the key file is 5 bytes, expected 32; the backup record is absent). MOOTx01 will \
             not make a new key: a new key cannot open estates encrypted with the old one. \
             Restore db.key (32 bytes, owner-only) to {path} from your own copy, or restore the \
             backup to {record}, then start again."
        )
    );
}

#[test]
fn load_with_a_wrong_length_key_and_no_backup_is_unrecoverable_and_keeps_the_file() {
    let (keys, _folder, backup) = setup("load-short-nobackup");
    let path = install_key_path(&keys);
    std::fs::write(&path, b"short").unwrap();

    let err = load_install_key(&keys, &backup).unwrap_err();
    assert!(matches!(err, MigrationError::InstallKeyUnrecoverable { .. }), "{err:?}");
    assert_eq!(std::fs::read(&path).unwrap(), b"short");
}

#[test]
fn load_with_a_good_key_and_no_backup_writes_the_backup_record() {
    let (keys, folder, backup) = setup("load-writes-backup");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();

    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded.source, InstallKeySource::KeyFile);
    assert_eq!(loaded.key, KEY_A);

    let record = record_path(&folder, &keys);
    let mut expected = KEY_A.to_vec();
    expected.extend_from_slice(keys.to_str().unwrap().as_bytes());
    assert_eq!(std::fs::read(&record).unwrap(), expected, "32 key bytes, then the path");
    #[cfg(unix)]
    {
        assert_eq!(mode(&folder), 0o700);
        assert_eq!(mode(&record), 0o600);
    }
}

#[test]
fn load_with_a_good_key_and_a_differing_backup_is_a_mismatch_and_writes_nothing() {
    let (keys, folder, backup) = setup("load-mismatch");
    establish(&keys, &backup, &KEY_A);
    let path = install_key_path(&keys);
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, KEY_B).unwrap();
    let record = record_path(&folder, &keys);
    let before = std::fs::read(&record).unwrap();

    let err = load_install_key(&keys, &backup).unwrap_err();
    assert_eq!(
        err,
        MigrationError::InstallKeyBackupMismatch {
            path: path.display().to_string(),
            backup: record.display().to_string(),
        }
    );
    assert_eq!(std::fs::read(&record).unwrap(), before, "the backup must not change");
    assert_eq!(std::fs::read(&path).unwrap(), KEY_B, "the key file must not change");
}

#[test]
fn a_record_for_another_directory_reads_as_no_backup() {
    let (keys, folder, backup) = setup("load-foreign-record");
    // Plant a record at this directory's name that carries another path: an
    // FNV collision. It must not be taken as this directory's key.
    std::fs::create_dir_all(&folder).unwrap();
    #[cfg(unix)]
    set_mode(&folder, 0o700);
    let mut foreign = KEY_B.to_vec();
    foreign.extend_from_slice(b"/somewhere/else");
    std::fs::write(record_path(&folder, &keys), &foreign).unwrap();

    let err = load_install_key(&keys, &backup).unwrap_err();
    assert!(matches!(err, MigrationError::InstallKeyUnrecoverable { .. }), "{err:?}");
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err());
}
