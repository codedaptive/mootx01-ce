use crate::common::ScratchDir;
use persistence_kit::{
    check_pre_encryption_orphan, create_install_key, load_install_key, restore_estate_install_key,
    sqlite_open_v2, EstateEncryptionConfig, InstallKeyRestore, SqliteStorage, Storage, StorageError,
};
use std::path::Path;

#[path = "../preencryption_orphan_guard_tests/support.rs"]
mod support;

fn plaintext(path: &Path) {
    let conn = sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    conn.execute_batch("CREATE TABLE fixture (id INTEGER); INSERT INTO fixture VALUES (1)").unwrap();
}

fn ciphertext(scratch: &ScratchDir, path: &Path, key: &[u8]) {
    let storage = SqliteStorage::new(support::config(
        path, &support::backup_in(scratch), EstateEncryptionConfig::full_database_with_key(key.to_vec()),
    )).unwrap();
    storage.open(&support::schema()).unwrap();
    storage.close().unwrap();
    assert_ne!(&std::fs::read(path).unwrap()[..16], b"SQLite format 3\0");
}

#[test]
fn restore_estate_install_key_with_backup_and_preserves_estate_files() {
    for case in ["missing", "present", "damaged"] {
        let scratch = ScratchDir::new("pk_restore_key");
        let dir = support::estates_in(&scratch);
        let backup = support::backup_in(&scratch);
        let key = create_install_key(&dir, &backup).unwrap();
        let path = dir.join("estate.sqlite");
        ciphertext(&scratch, &path, &key);
        let key_path = dir.join("db.key");
        match case {
            "missing" => std::fs::remove_file(&key_path).unwrap(),
            "damaged" => std::fs::write(&key_path, b"damaged").unwrap(),
            _ => (),
        }
        let paths = [path.clone(), dir.join("estate.sqlite-wal"), dir.join("estate.sqlite-shm")];
        std::fs::write(&paths[1], b"wal fixture").unwrap();
        std::fs::write(&paths[2], b"shm fixture").unwrap();
        let before: Vec<_> = paths.iter().map(|p| {
            (std::fs::read(p).unwrap(), std::fs::metadata(p).unwrap().modified().unwrap())
        }).collect();
        let expected = if case == "present" { InstallKeyRestore::AlreadyPresent } else { InstallKeyRestore::Restored };
        assert_eq!(restore_estate_install_key(&path, Some(&backup)).unwrap(), expected, "{case}");
        let expected_key: &[u8] = if case == "damaged" { b"damaged" } else { &key };
        assert_eq!(std::fs::read(&key_path).unwrap(), expected_key, "{case}");
        for (p, (bytes, modified)) in paths.iter().zip(before) {
            assert_eq!(std::fs::read(p).unwrap(), bytes, "{case}: {p:?}");
            assert_eq!(std::fs::metadata(p).unwrap().modified().unwrap(), modified, "{case}: {p:?}");
        }
    }
}

#[test]
fn restore_estate_install_key_not_needed_without_ciphertext() {
    for case in ["plaintext", "absent", "empty"] {
        let scratch = ScratchDir::new("pk_restore_not_needed");
        let dir = support::estates_in(&scratch);
        let path = dir.join("estate.sqlite");
        match case {
            "plaintext" => plaintext(&path),
            "empty" => { support::plant_empty_canonical(&dir, "estate.sqlite"); },
            _ => (),
        }
        let before = std::fs::read(&path).ok();
        let backup = support::backup_in(&scratch);
        assert_eq!(restore_estate_install_key(&path, Some(&backup)).unwrap(), InstallKeyRestore::NotNeeded, "{case}");
        assert_eq!(std::fs::read(&path).ok(), before, "{case}");
        assert!(!dir.join("db.key").exists(), "{case}");
        let backup_dir = scratch.path().join("backup");
        assert!(!backup_dir.exists() || std::fs::read_dir(backup_dir).unwrap().next().is_none(), "{case}");
    }
}

#[test]
fn restore_estate_install_key_without_key_or_backup_refuses_with_custody_error() {
    let scratch = ScratchDir::new("pk_restore_unrecoverable");
    let dir = support::estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    ciphertext(&scratch, &path, &[42; 32]);
    let backup = support::backup_in(&scratch);
    let expected = load_install_key(&dir, &backup).unwrap_err().to_string();
    match restore_estate_install_key(&path, Some(&backup)).unwrap_err() {
        StorageError::BackendError { underlying } => assert_eq!(underlying, expected),
        other => panic!("expected BackendError, got {other:?}"),
    }
    assert!(!dir.join("db.key").exists());
}

#[cfg(unix)]
#[test]
fn restore_estate_install_key_refuses_symlink_before_classification() {
    let scratch = ScratchDir::new("pk_restore_symlink");
    let target_dir = scratch.path().join("target_dir");
    let link_dir = scratch.path().join("link_dir");
    std::fs::create_dir_all(&target_dir).unwrap();
    std::fs::create_dir_all(&link_dir).unwrap();
    let backup = support::backup_in(&scratch);
    let key = create_install_key(&target_dir, &backup).unwrap();
    let target = target_dir.join("estate.sqlite");
    ciphertext(&scratch, &target, &key);
    std::fs::remove_file(target_dir.join("db.key")).unwrap();
    let link = link_dir.join("estate.sqlite");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let expected = match SqliteStorage::new(support::config(&link, &backup, EstateEncryptionConfig::plaintext())).err().unwrap() {
        StorageError::BackendError { underlying } => underlying,
        _ => format!("sqlite open: refusing to open {:?} — path is a symbolic link. Pre-planted symlinks are a security risk.", link.to_str().unwrap()),
    };
    let backup_contents = || -> std::collections::BTreeMap<_, _> {
        std::fs::read_dir(scratch.path().join("backup")).unwrap().map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), std::fs::read(entry.path()).unwrap())
        }).collect()
    };
    let before = backup_contents();
    match restore_estate_install_key(&link, Some(&backup)).unwrap_err() {
        StorageError::BackendError { underlying } => assert_eq!(underlying, expected),
        other => panic!("expected BackendError, got {other:?}"),
    }
    assert!(!link_dir.join("db.key").exists());
    assert!(!target_dir.join("db.key").exists());
    assert_eq!(backup_contents(), before);
}

#[test]
fn restore_estate_install_key_refuses_orphan_verbatim() {
    for empty in [false, true] {
        let scratch = ScratchDir::new("pk_restore_orphan");
        let dir = support::estates_in(&scratch);
        let path = dir.join("estate.sqlite");
        let aside = dir.join("estate.sqlite.pre-encryption");
        plaintext(&aside);
        if empty { support::plant_empty_canonical(&dir, "estate.sqlite"); }
        let aside_before = std::fs::read(&aside).unwrap();
        let expected = check_pre_encryption_orphan(&path).unwrap_err().to_string();
        match restore_estate_install_key(&path, Some(&support::backup_in(&scratch))).unwrap_err() {
            StorageError::BackendError { underlying } => assert_eq!(underlying, expected, "empty={empty}"),
            other => panic!("expected BackendError, got {other:?}"),
        }
        assert_eq!(std::fs::read(&aside).unwrap(), aside_before);
        assert!(!dir.join("db.key").exists());
        assert!(!scratch.path().join("backup").exists());
        if empty { assert_eq!(std::fs::read(&path).unwrap(), b""); } else { assert!(!path.exists()); }
    }
}
