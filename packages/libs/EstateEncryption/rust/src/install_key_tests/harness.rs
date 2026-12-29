//! Harness pair (feature `harness-keyfile`).

use crate::*;
#[cfg(unix)]
use super::support::*;
use crate::test_support::{fresh_dir, KEY_A, KEY_B};
#[cfg(unix)]
use crate::test_support::mode;

#[cfg(unix)]
use std::os::unix::fs::symlink;

#[cfg(unix)]
#[test]
fn load_or_create_on_an_unreadable_file_errors_and_keeps_it() {
    if skip_if_root(
        "load_or_create_on_an_unreadable_file_errors_and_keeps_it",
        "chmod 000 does not stop root from reading, so this gate proves nothing as root",
    ) {
        return;
    }
    let dir = fresh_dir("harness-unreadable");
    let path = install_key_path(&dir);
    std::fs::write(&path, KEY_A).unwrap();
    set_mode(&path, 0o000);

    let err = load_or_create_install_key(&dir).unwrap_err();
    assert!(matches!(err, MigrationError::InstallKeyUnavailable { .. }), "{err:?}");
    assert_eq!(mode(&path), 0o000);
    set_mode(&path, 0o600);
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A);
}

#[test]
fn load_or_create_on_a_wrong_length_file_is_malformed_and_keeps_it() {
    let dir = fresh_dir("harness-short");
    let path = install_key_path(&dir);
    std::fs::write(&path, b"short").unwrap();
    assert_eq!(
        load_or_create_install_key(&dir).unwrap_err(),
        MigrationError::InstallKeyMalformed { path: path.display().to_string(), count: 5 }
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"short");
}

#[cfg(unix)]
#[test]
fn load_or_create_and_write_refuse_links_and_directories() {
    let dir = fresh_dir("harness-occupied");
    let path = install_key_path(&dir);
    let target = dir.join("target.bin");
    std::fs::write(&target, KEY_A).unwrap();

    let cases: [(&str, &dyn Fn()); 3] = [
        ("symbolic link", &|| symlink(dir.join("does-not-exist"), &path).unwrap()),
        ("symbolic link", &|| symlink(&target, &path).unwrap()),
        ("directory", &|| std::fs::create_dir(&path).unwrap()),
    ];
    for (kind, make) in cases {
        make();
        let expected = MigrationError::InstallKeyPathOccupied {
            path: path.display().to_string(),
            kind: kind.to_string(),
        };
        assert_eq!(load_or_create_install_key(&dir).unwrap_err(), expected);
        assert_eq!(write_install_key(&KEY_B, &dir).unwrap_err(), expected);
        let meta = std::fs::symlink_metadata(&path).expect("the entry must still be there");
        if kind == "directory" {
            assert!(meta.is_dir());
            std::fs::remove_dir(&path).unwrap();
        } else {
            assert!(meta.file_type().is_symlink());
            std::fs::remove_file(&path).unwrap();
        }
        assert_eq!(std::fs::read(&target).unwrap(), KEY_A);
        assert!(std::fs::symlink_metadata(dir.join("does-not-exist")).is_err());
    }
}

#[test]
fn write_install_key_never_replaces_an_existing_key() {
    let dir = fresh_dir("harness-write-exists");
    let path = install_key_path(&dir);
    write_install_key(&KEY_A, &dir).unwrap();
    #[cfg(unix)]
    assert_eq!(mode(&path), 0o600);

    assert_eq!(
        write_install_key(&KEY_B, &dir).unwrap_err(),
        MigrationError::InstallKeyExists { path: path.display().to_string() }
    );
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "old bytes intact");
}

#[test]
fn load_or_create_creates_once_then_reads_the_same_key() {
    let dir = fresh_dir("harness-create");
    let first = load_or_create_install_key(&dir).unwrap();
    assert_eq!(first.len(), INSTALL_KEY_BYTE_COUNT);
    #[cfg(unix)]
    assert_eq!(mode(&install_key_path(&dir)), 0o600);
    assert_eq!(load_or_create_install_key(&dir).unwrap(), first);
}
