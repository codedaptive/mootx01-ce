// codechi:test rit
//! The raw-connection key application and the shard ATTACH follow the file.

use super::*;

/// R-40: the raw-connection key application follows the file too. A plaintext
/// file beside a key is opened without one; an encrypted file is keyed through
/// `load_install_key` with the backup the caller passes.
#[test]
fn apply_install_encryption_to_conn_follows_the_file() {
    let scratch = ScratchDir::new("pk_pending_apply");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let plain = dir.join("plain.sqlite");
    plaintext_estate(&plain, &backup);
    let keyed = dir.join("keyed.sqlite");
    keyed_estate(&dir, &keyed, &backup);

    let conn = persistence_kit::sqlite_open_v2(&plain, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open plain");
    apply_install_encryption_to_conn_with_backup(&conn, &plain.to_string_lossy(), &backup).expect("plaintext: no key");
    let n: i64 = conn.query_row("SELECT count(*) FROM items", [], |r| r.get(0)).expect("plaintext reads");
    assert_eq!(n, 1);

    let conn = persistence_kit::sqlite_open_v2(&keyed, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open keyed");
    apply_install_encryption_to_conn_with_backup(&conn, &keyed.to_string_lossy(), &backup).expect("keyed");
    let n: i64 = conn.query_row("SELECT count(*) FROM items", [], |r| r.get(0)).expect("keyed reads");
    assert_eq!(n, 1);
}

/// An encrypted file with no recoverable key is an error for the raw
/// connection, never a silent keyless open.
#[test]
fn apply_install_encryption_to_conn_fails_on_an_unrecoverable_key() {
    let scratch = ScratchDir::new("pk_pending_apply_fail");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let keyed = dir.join("keyed.sqlite");
    keyed_estate(&dir, &keyed, &backup);
    std::fs::remove_file(install_key_path(&dir)).expect("remove the key file");
    std::fs::remove_dir_all(scratch.path().join("backup")).expect("remove the backup folder");

    let conn = persistence_kit::sqlite_open_v2(&keyed, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open keyed");
    assert!(apply_install_encryption_to_conn_with_backup(&conn, &keyed.to_string_lossy(), &backup).is_err());
}

/// R-40: the shard ATTACH follows the file. A malformed key beside an
/// encrypted shard is an error (it must not attach `KEY ''` and fail later);
/// a plaintext shard beside a key attaches `KEY ''`.
#[test]
fn attach_with_install_key_follows_the_file() {
    let scratch = ScratchDir::new("pk_pending_attach");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let keyed = dir.join("keyed.sqlite");
    keyed_estate(&dir, &keyed, &backup);
    let plain_dir = scratch.path().join("plain");
    std::fs::create_dir_all(&plain_dir).expect("plain dir");
    let plain = plain_dir.join("plain.sqlite");
    plaintext_estate(&plain, &backup);
    create_install_key(&plain_dir, &backup).expect("key beside the plaintext shard");

    let main = persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("main");
    attach_with_install_key(&main, &keyed.to_string_lossy(), "k", &backup).expect("keyed attach");
    let n: i64 = main.query_row("SELECT count(*) FROM k.items", [], |r| r.get(0)).expect("keyed shard reads");
    assert_eq!(n, 1);
    attach_with_install_key(&main, &plain.to_string_lossy(), "p", &backup).expect("plaintext attach");
    let n: i64 = main.query_row("SELECT count(*) FROM p.items", [], |r| r.get(0)).expect("plaintext shard reads");
    assert_eq!(n, 1);

    // A malformed key file is the load's error (the library never replaces
    // it), not a keyless attach of an encrypted shard.
    std::fs::write(install_key_path(&dir), [7u8; 5]).expect("malform the key file");
    std::fs::remove_dir_all(scratch.path().join("backup")).expect("remove the backup folder");
    let main = persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("main");
    assert!(attach_with_install_key(&main, &keyed.to_string_lossy(), "k", &backup).is_err());
}
