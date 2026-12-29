// codechi:test rit
//! `apply_install_encryption_to_conn_with_backup` and the `FileKeyDecision` Debug redaction.

use super::*;

#[test]
fn key_directory_resolves_the_estate_parent() {
    use std::path::Path;
    for (path, expected) in [
        ("/a/b/estate.sqlite", "/a/b"),
        ("estate.sqlite", "."),
        ("dir/estate.sqlite", "dir"),
    ] {
        assert_eq!(crate::encryption::key_directory(Path::new(path)), Path::new(expected), "{path}");
    }
}

/// The backup folder for a test: inside its scratch directory, beside the
/// estate directory, so no test writes a record into `$HOME`.
fn scratch_backup(scratch: &crate::test_scratch::ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

// A new file beside a wrong-length db.key with no backup record fails
// closed: `load_install_key` cannot recover the key, so no private or
// sidecar store is created plaintext beside it.
#[test]
fn apply_install_encryption_fails_closed_on_wrong_length_key() {
    let scratch = crate::test_scratch::ScratchDir::new("pk_keyhelper_wrong");
    let dir = scratch.path().join("estates");
    std::fs::create_dir_all(&dir).expect("estates dir");
    let db_path = dir.join("estate.sqlite");
    // 6 bytes, not 32: malformed installer output.
    std::fs::write(dir.join(INSTALL_KEY_FILE), b"123456").expect("write key");
    // The refusal comes before the connection is touched; an in-memory
    // connection is a valid stand-in.
    let conn = crate::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open conn");
    let res = apply_install_encryption_to_conn_with_backup(&conn, db_path.to_str().unwrap(), &scratch_backup(&scratch));
    assert!(
        res.is_err(),
        "a wrong-length db.key with no backup must fail closed, not silently \
         open a private store unencrypted"
    );
}

// A new file with nothing at the key path is a new plaintext file.
#[test]
fn apply_install_encryption_ok_when_no_key_file() {
    let scratch = crate::test_scratch::ScratchDir::new("pk_keyhelper_absent");
    let db_path = scratch.path().join("estate.sqlite");
    let conn = crate::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open conn");
    let res = apply_install_encryption_to_conn_with_backup(&conn, db_path.to_str().unwrap(), &scratch_backup(&scratch));
    assert!(res.is_ok(), "no install key: a new file is plaintext");
}

// The key decision never prints key bytes.
#[test]
fn file_key_decision_debug_redacts_the_key() {
    let shown = format!("{:?}", FileKeyDecision::Keyed(vec![0xAB; 32]));
    assert_eq!(shown, "Keyed(<REDACTED>)");
}
