// codechi:test rit
//! The install key's custody at open: restore from the backup, the fix-it on loss, a configured key, and the re-exported remove and repair calls.

use super::*;

/// R-32: an encrypted estate whose key file is gone opens through
/// `load_install_key`, which recreates the key file from the backup record.
/// The open must not read a missing key file as "plaintext".
#[test]
fn ciphertext_estate_with_a_missing_key_file_opens_from_the_backup() {
    let scratch = ScratchDir::new("pk_pending_restore");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    keyed_estate(&dir, &path, &backup);
    std::fs::remove_file(install_key_path(&dir)).expect("remove the key file");

    let s = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert!(!s.encryption_pending());
    assert_eq!(val(&s, "a").as_deref(), Some("secret"), "the estate reads under the restored key");
    assert!(install_key_path(&dir).is_file(), "the key file was recreated from the backup");
}

/// Caller duty 2: an encrypted estate with neither key file nor backup record
/// fails at `SqliteStorage::new` with the library's fix-it text, and no key is
/// created.
#[test]
fn ciphertext_estate_with_no_key_and_no_backup_fails_with_the_fix_it() {
    let scratch = ScratchDir::new("pk_pending_unrecoverable");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    keyed_estate(&dir, &path, &backup);
    std::fs::remove_file(install_key_path(&dir)).expect("remove the key file");
    std::fs::remove_dir_all(scratch.path().join("backup")).expect("remove the backup folder");

    let expected = load_install_key(&dir, &backup).expect_err("the load must fail").to_string();
    let err = match SqliteStorage::new(config(&path, &backup, EstateEncryptionConfig::plaintext())) {
        Ok(_) => panic!("an encrypted estate with no key must not open"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains(&expected), "the open reports the load's fix-it as given: {err}");
    assert!(!install_key_path(&dir).exists(), "the open created no key");
}

/// A configured FullDatabase key decides an encrypted file's key: the open
/// uses it and never consults the install key, so a damaged `db.key` beside
/// the file does not matter and no backup record is read or written.
#[test]
fn configured_key_on_an_encrypted_file_ignores_a_damaged_install_key() {
    let scratch = ScratchDir::new("pk_pending_configured_cipher");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    let key: Vec<u8> = (0u8..32).map(|b| b.wrapping_mul(7).wrapping_add(3)).collect();
    let first = open(&path, &backup, EstateEncryptionConfig::full_database_with_key(key.clone()));
    insert(&first, "a", "configured");
    first.close().expect("close");
    std::fs::write(install_key_path(&dir), [9u8; 5]).expect("a damaged key file");

    let again = open(&path, &backup, EstateEncryptionConfig::full_database_with_key(key));
    assert!(!again.encryption_pending());
    assert_eq!(val(&again, "a").as_deref(), Some("configured"));
    assert!(!scratch.path().join("backup").exists(), "the install key custody was never consulted");
}

/// The configured backup location is the one the open uses: a key file with
/// no backup record gets its record written there, not into `$HOME`.
#[test]
fn keyed_open_writes_the_backup_record_into_the_configured_location() {
    let scratch = ScratchDir::new("pk_pending_backup_loc");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    keyed_estate(&dir, &path, &backup);
    std::fs::remove_dir_all(scratch.path().join("backup")).expect("remove the backup folder");

    let s = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert_eq!(val(&s, "a").as_deref(), Some("secret"));
    let folder = scratch.path().join("backup");
    let records = std::fs::read_dir(&folder).map(|d| d.count()).unwrap_or(0);
    assert_eq!(records, 1, "the open wrote one backup record into {folder:?}");
    assert_eq!(
        load_install_key(&dir, &backup).expect("load").source,
        InstallKeySource::KeyFile
    );
}

/// R-33 through PersistenceKit (R-34): with the estate's files gone, the
/// re-exported `remove_install_key` removes the key and its backup record.
#[test]
fn remove_install_key_is_reachable_through_persistence_kit() {
    let scratch = ScratchDir::new("pk_pending_remove");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    keyed_estate(&dir, &path, &backup);
    for entry in std::fs::read_dir(&dir).expect("list") {
        let entry = entry.expect("entry");
        if entry.file_name() != "db.key" {
            std::fs::remove_file(entry.path()).expect("remove estate file");
        }
    }
    remove_install_key(&dir, &backup).expect("remove the key");
    assert!(!install_key_path(&dir).exists());
    assert!(load_install_key(&dir, &backup).is_err(), "the backup record went with it");
}

/// R-34: the re-exported `repair_install_key` replaces a wrong-length key file
/// with the backup's bytes, at owner-only mode. EstateEncryption owns the
/// behaviour; this test proves the call is reachable through PersistenceKit.
#[test]
fn repair_install_key_is_reachable_through_persistence_kit() {
    let scratch = ScratchDir::new("pk_pending_repair");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let k = create_install_key(&dir, &backup).expect("create install key");
    std::fs::write(install_key_path(&dir), [7u8; 5]).expect("malform the key file");

    assert_eq!(
        repair_install_key(&dir, &backup, &k).expect("repair the key file"),
        InstallKeyRepair::Replaced
    );
    assert_eq!(std::fs::read(install_key_path(&dir)).expect("read the key file"), k);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(install_key_path(&dir)).expect("stat the key file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "the replaced key file is owner-only");
    }
}

/// R-34: the re-exported `repair_install_key` refuses a readable key file that
/// differs from the backup and leaves it as it was. EstateEncryption owns the
/// behaviour; this test proves the call is reachable through PersistenceKit.
#[test]
fn repair_install_key_through_persistence_kit_refuses_a_valid_differing_key() {
    let scratch = ScratchDir::new("pk_pending_repair_refuse");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let k = create_install_key(&dir, &backup).expect("create install key");
    std::fs::write(install_key_path(&dir), [9u8; 32]).expect("replace the key file");

    let result = repair_install_key(&dir, &backup, &k);
    assert!(
        matches!(result, Err(MigrationError::InstallKeyBackupMismatch { .. })),
        "a valid key that differs from the backup is refused: {result:?}"
    );
    assert_eq!(std::fs::read(install_key_path(&dir)).expect("read the key file"), [9u8; 32].to_vec());
}
