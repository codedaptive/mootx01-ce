// codechi:test zut
//! Error text (P-1: fixed literals, pinned verbatim below)

use crate::*;

#[test]
fn install_key_path_occupied_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyPathOccupied {
        path: "/k/db.key".to_string(),
        kind: "directory".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "install key path /k/db.key is occupied (directory), not a key file. MOOTx01 never deletes, replaces or follows what is there: move it aside, then start again."
    );
}

#[test]
fn install_key_backup_mismatch_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyBackupMismatch {
        path: "/k/db.key".to_string(),
        backup: "/b/0dbd0cd0df43b013".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "the install key at /k/db.key differs from its backup at /b/0dbd0cd0df43b013; nothing was changed. Keep the copy that opens your estates, move the other aside, then start again."
    );
}

#[test]
fn install_key_unrecoverable_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyUnrecoverable {
        path: "/k/db.key".to_string(),
        backup: "/b/0dbd0cd0df43b013".to_string(),
        detail: "d".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "the estate key at /k/db.key cannot be read and no usable backup was found at /b/0dbd0cd0df43b013 (d). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to /k/db.key from your own copy, or restore the backup to /b/0dbd0cd0df43b013, then start again."
    );
}

#[test]
fn install_key_exists_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyExists { path: "/k/db.key".to_string() };
    assert_eq!(
        err.to_string(),
        "an install key already exists at /k/db.key; MOOTx01 never replaces an existing key"
    );
}

#[test]
fn install_key_directory_in_use_text_renders_the_full_message() {
    let err = MigrationError::InstallKeyDirectoryInUse {
        path: "/estates/db.key".to_string(),
        entry: "estate.sqlite-wal".to_string(),
    };
    assert_eq!(
        err.to_string(),
        "install key at /estates/db.key was not removed: its directory still holds estate.sqlite-wal. Nothing was changed. Remove the estate's files first, then remove the key."
    );
}
