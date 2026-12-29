// codechi:test zut
//! read_install_key: a read that never mints, never restores, never follows
//!
//! `read_install_key` reads the key file at `install_key_path(directory)` and
//! nothing else. It takes no backup, so no test here can reach a backup folder,
//! and it never reads HOME. It writes nothing: no key file, no key directory, no
//! backup record and no backup folder. It classifies the key path with `lstat`
//! and refuses a link or a directory there (K-2, K-3) with the error the loads
//! give for the same entry.

use crate::*;
use super::support::*;
use crate::test_support::{fresh_dir, setup, KEY_A, KEY_B};
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Every entry under `root`, recursively, sorted, one line each: the path
/// relative to `root`, the kind (`dir`, `file`, or `link -> target`), the mode
/// on unix, and for a file its length and FNV fingerprint (never its bytes).
/// Links are not followed. Two listings are equal exactly when the tree is
/// unchanged.
fn tree_listing(root: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            let rel = path.strip_prefix(base).unwrap().display().to_string();
            let meta = std::fs::symlink_metadata(&path).unwrap();
            #[cfg(unix)]
            let mode = format!(" mode={:o}", meta.permissions().mode() & 0o777);
            #[cfg(not(unix))]
            let mode = String::new();
            let kind = meta.file_type();
            if kind.is_symlink() {
                let target = std::fs::read_link(&path).unwrap();
                out.push(format!("{rel} link -> {}{mode}", target.display()));
            } else if kind.is_dir() {
                out.push(format!("{rel} dir{mode}"));
                walk(base, &path, out);
            } else {
                let content = match std::fs::read(&path) {
                    Ok(bytes) => format!("len={} fnv={}", bytes.len(), fnv1a64_hex(&bytes)),
                    Err(e) => format!("unreadable ({e})"),
                };
                out.push(format!("{rel} file{mode} {content}"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

/// A regular 32-byte key file is returned as read, and the file is unchanged.
#[test]
fn read_returns_a_regular_32_byte_key_unchanged() {
    let (keys, _folder, _backup) = setup("read-good");
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();

    assert_eq!(read_install_key(&keys).unwrap(), KEY_A);
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the key file must not change");
}

/// No key file, key directory present: the read is unavailable and mints no key.
/// The scratch tree is the same before and after.
#[test]
fn read_with_an_absent_key_file_is_unavailable_and_writes_nothing() {
    let (keys, _folder, _backup) = setup("read-absent");
    let root = keys.parent().unwrap().to_path_buf();
    let path = install_key_path(&keys);
    let before = tree_listing(&root);

    let err = read_install_key(&keys).unwrap_err();
    assert_eq!(
        err,
        MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: "the key file is absent".to_string(),
        }
    );
    assert_eq!(
        err.to_string(),
        format!("install key at {} is unavailable: the key file is absent", path.display())
    );
    assert_eq!(tree_listing(&root), before, "the read must not create or change anything");
}

/// The key directory itself is absent: the same unavailable error, and the read
/// does not create the directory.
#[test]
fn read_with_an_absent_key_directory_is_unavailable_and_creates_no_directory() {
    let root = fresh_dir("read-no-dir");
    let keys = root.join("estates");
    let path = install_key_path(&keys);

    assert_eq!(
        read_install_key(&keys).unwrap_err(),
        MigrationError::InstallKeyUnavailable {
            path: path.display().to_string(),
            detail: "the key file is absent".to_string(),
        }
    );
    assert!(std::fs::symlink_metadata(&keys).is_err(), "the key directory must not be created");
    assert_eq!(
        tree_listing(&root),
        Vec::<String>::new(),
        "nothing may be created under the scratch root"
    );
}

/// A key file of 5 bytes is malformed, reported with its length, and kept.
#[test]
fn read_with_a_five_byte_key_file_is_malformed_and_keeps_the_file() {
    let (keys, _folder, _backup) = setup("read-short");
    let path = install_key_path(&keys);
    std::fs::write(&path, b"short").unwrap();

    let err = read_install_key(&keys).unwrap_err();
    assert_eq!(
        err,
        MigrationError::InstallKeyMalformed { path: path.display().to_string(), count: 5 }
    );
    assert_eq!(
        err.to_string(),
        format!("install key at {} is 5 bytes, expected 32", path.display())
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"short", "the file must not change");
}

/// The read returns the key and never writes the backup: no record and no
/// backup folder appear. The premise shows the load on the same state writes
/// both, so the read's silence is measured against a state where a write
/// would have happened.
#[test]
fn read_with_a_good_key_and_no_backup_writes_no_record_or_folder() {
    let (premise_keys, premise_folder, premise_backup) = setup("read-premise-load");
    std::fs::write(install_key_path(&premise_keys), KEY_A).unwrap();
    load_install_key(&premise_keys, &premise_backup).unwrap();
    assert!(
        std::fs::symlink_metadata(record_path(&premise_folder, &premise_keys)).is_ok(),
        "premise: the load writes the backup record"
    );

    let (keys, folder, _backup) = setup("read-no-backup");
    std::fs::write(install_key_path(&keys), KEY_A).unwrap();
    let root = keys.parent().unwrap().to_path_buf();
    let before = tree_listing(&root);
    assert!(std::fs::symlink_metadata(&folder).is_err(), "the backup folder starts absent");

    assert_eq!(read_install_key(&keys).unwrap(), KEY_A);
    assert_eq!(
        tree_listing(&root),
        before,
        "the read must not write a record or create the backup folder"
    );
    assert!(std::fs::symlink_metadata(&folder).is_err(), "the backup folder must not appear");
}

/// The read ignores the record: a good key with a record holding another key
/// is returned, where the load reports a mismatch. The record is unchanged.
#[test]
fn read_with_a_good_key_and_a_differing_record_returns_the_key_and_changes_nothing() {
    let (keys, folder, backup) = setup("read-differing-record");
    // The record is written with KEY_B; the key file is then replaced with KEY_A.
    establish(&keys, &backup, &KEY_B);
    let path = install_key_path(&keys);
    std::fs::write(&path, KEY_A).unwrap();
    let record = record_path(&folder, &keys);
    let record_before = std::fs::read(&record).unwrap();

    // Premise: the load reads this state as a mismatch.
    assert_eq!(
        load_install_key(&keys, &backup).unwrap_err(),
        MigrationError::InstallKeyBackupMismatch {
            path: path.display().to_string(),
            backup: record.display().to_string(),
        }
    );

    assert_eq!(read_install_key(&keys).unwrap(), KEY_A);
    assert_eq!(std::fs::read(&record).unwrap(), record_before, "the backup record must not change");
    assert_eq!(std::fs::read(&path).unwrap(), KEY_A, "the key file must not change");
}
