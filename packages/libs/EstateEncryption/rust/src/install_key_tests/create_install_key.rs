// codechi:test zut
//! create_install_key

use crate::*;
use super::support::*;
use crate::test_support::{setup, KEY_A};
#[cfg(unix)]
use crate::test_support::mode;

#[cfg(unix)]
#[test]
fn create_makes_the_backup_folder_before_the_key_file() {
    if skip_if_root(
        "create_makes_the_backup_folder_before_the_key_file",
        "a read-only parent does not stop root from creating the folder, so this gate proves nothing as root",
    ) {
        return;
    }
    // The folder's parent is read-only, so the folder cannot be made. The key
    // file must not be written either: a first key with nowhere to back it up
    // is refused whole.
    let (keys, folder, _) = setup("create-folder-first");
    let parent = folder.with_file_name("read-only");
    std::fs::create_dir(&parent).unwrap();
    let folder = parent.join("backup");
    let backup = InstallKeyBackup::Directory(folder.clone());
    set_mode(&parent, 0o500);

    let err = create_install_key(&keys, &backup).unwrap_err();
    set_mode(&parent, 0o700);
    match &err {
        MigrationError::InstallKeyUnavailable { path, .. } => {
            assert_eq!(path, &folder.display().to_string())
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
    assert!(std::fs::symlink_metadata(install_key_path(&keys)).is_err(), "no key file");
}


#[test]
fn create_writes_the_key_file_and_the_backup_owner_only() {
    let (keys, folder, backup) = setup("create");
    let key = create_install_key(&keys, &backup).unwrap();
    assert_eq!(key.len(), INSTALL_KEY_BYTE_COUNT);

    let path = install_key_path(&keys);
    let record = record_path(&folder, &keys);
    assert_eq!(std::fs::read(&path).unwrap(), key);
    assert_eq!(&std::fs::read(&record).unwrap()[..INSTALL_KEY_BYTE_COUNT], &key[..]);
    #[cfg(unix)]
    {
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(&record), 0o600);
        assert_eq!(mode(&folder), 0o700);
    }
    let loaded = load_install_key(&keys, &backup).unwrap();
    assert_eq!(loaded, LoadedInstallKey { key: key.clone(), source: InstallKeySource::KeyFile });

    // Two first keys are two CSPRNG draws.
    let (other_keys, _f, other_backup) = setup("create-second");
    assert_ne!(create_install_key(&other_keys, &other_backup).unwrap(), key);
}

#[test]
fn create_refuses_when_a_key_file_exists() {
    let (keys, folder, backup) = setup("create-exists");
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();

    assert_eq!(
        create_install_key(&keys, &backup).unwrap_err(),
        MigrationError::InstallKeyExists { path: path.display().to_string() }
    );
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A);
    assert!(std::fs::symlink_metadata(&folder).is_err(), "no backup written");
}

#[test]
fn create_refuses_when_a_backup_record_exists() {
    let (keys, folder, backup) = setup("create-record-exists");
    let first = create_install_key(&keys, &backup).unwrap();
    let path = install_key_path(&keys);
    let record = record_path(&folder, &keys);
    let record_before = std::fs::read(&record).unwrap();
    // The key file is lost; the record must still stop a second first key.
    std::fs::remove_file(&path).unwrap();

    assert_eq!(
        create_install_key(&keys, &backup).unwrap_err(),
        MigrationError::InstallKeyExists { path: record.display().to_string() }
    );
    assert!(std::fs::symlink_metadata(&path).is_err(), "no key file created");
    assert_eq!(std::fs::read(&record).unwrap(), record_before);
    // And load restores the original from that record.
    assert_eq!(load_install_key(&keys, &backup).unwrap().key, first);
}
