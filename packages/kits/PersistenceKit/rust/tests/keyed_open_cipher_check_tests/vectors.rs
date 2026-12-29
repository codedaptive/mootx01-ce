// codechi:test rit
//! Vectors V1, V2 and V4 to V9 of the cipher-status check.

use super::*;

/// V1: a keyed open of a new estate is refused by the cipher-status check. The
/// refusal is `BackendError` naming the check, it echoes no key, and the refused
/// open leaves no pages and no WAL sidecar.
#[test]
fn v1_keyed_open_is_refused_before_any_write() {
    install_denial_hook();
    let dir = TempDir::new("v1-open");
    let path = dir.file("v1-open.sqlite");
    let key = key_bytes(1);
    let err = SqliteStorage::new(keyed_configuration(&path, key.clone())).err().unwrap_or_else(|| {
        panic!("V1: the keyed open was accepted; no cipher-status check ran after PRAGMA key")
    });
    assert_cipher_refusal(&err, &key, "V1 open");
    assert_eq!(len_or_zero(&path), 0, "V1: the refused open writes no pages");
    assert!(!Path::new(&format!("{path}-wal")).exists(), "V1: the refused open leaves no WAL sidecar");
}

/// V2: a keyed shard create is refused by the check. The shard name is claimed
/// before the key is applied, so the shard file is left at zero bytes.
#[test]
fn v2_shard_writer_is_refused_before_any_write() {
    install_denial_hook();
    let dir = TempDir::new("v2-shard");
    let key = key_bytes(2);
    let config = keyed_configuration(&dir.file("estate.sqlite"), key.clone());
    let shard_path = dir.file("v2-shard.sqlite");
    let err = SqliteShard::create(&shard_path, &config).err().unwrap_or_else(|| {
        panic!("V2: the keyed shard was created; no cipher-status check ran after PRAGMA key")
    });
    assert_cipher_refusal(&err, &key, "V2 shard create");
    assert_eq!(len_or_zero(&shard_path), 0, "V2: the refused shard holds no pages");
}

/// V4: a merge of a keyed shard is refused by the check on the estate
/// connection, after the shard is attached. The refused merge copies no rows,
/// and the same merge succeeds once the denial is lifted, which shows the
/// refusal left the shard detached.
#[test]
fn v4_shard_attach_is_refused_and_the_shard_is_detached() {
    install_denial_hook();
    let dir = TempDir::new("v4-merge");
    let key = key_bytes(4);
    let estate = keyed_storage(&dir.file("v4-estate.sqlite"), &key);
    estate.row_store().insert("items", row("a", "estate")).unwrap();
    let shard_path = dir.file("estate.shard.sqlite");
    write_keyed_shard(&shard_path, estate.configuration(), &[("b", "two"), ("c", "three")]);

    let switch = denial("v4-estate.sqlite");
    switch.set(true);
    let err = estate.merge_shard(&shard_path, &[COPY_ITEMS.to_string()]).err().unwrap_or_else(|| {
        panic!("V4: the merge was accepted; no cipher-status check ran on the estate after the shard attach")
    });
    assert_cipher_refusal(&err, &key, "V4 merge");
    assert_eq!(count_items(&estate), 1, "V4: the refused merge copies no rows");
    assert_eq!(val(&estate, "a").as_deref(), Some("estate"), "V4: the estate row is unchanged");
    assert_eq!(val(&estate, "b"), None, "V4: no shard row reached the estate");

    switch.set(false);
    estate
        .merge_shard(&shard_path, &[COPY_ITEMS.to_string()])
        .expect("V4: a second merge must succeed, so the refused merge must have detached the shard");
    assert_eq!(val(&estate, "b").as_deref(), Some("two"));
    assert_eq!(val(&estate, "c").as_deref(), Some("three"));
}

/// V5 (control): a keyed open passes the real cipher-status check. Its path has
/// no denial marker, and the written estate must not have the plaintext header.
#[test]
fn v5_keyed_open_succeeds_under_cipher_status_one() {
    install_denial_hook();
    let dir = TempDir::new("v5-keyed");
    let path = dir.file("v5-keyed.sqlite");
    let storage = SqliteStorage::new(keyed_configuration(&path, key_bytes(5)))
        .expect("V5: a keyed open must succeed with real cipher status 1");
    storage.open(&schema()).expect("open schema");
    storage.row_store().insert("items", row("k", "keyed")).unwrap();
    assert_eq!(val(&storage, "k").as_deref(), Some("keyed"));
    drop(storage);

    let bytes = std::fs::read(&path).expect("V5: read the closed keyed estate");
    let header = bytes.get(..16).expect("V5: the keyed estate must contain at least one page");
    assert_ne!(header, b"SQLite format 3\0", "V5: the keyed estate must not be plaintext");
}

/// V6 (control): a plaintext open is not on the check's path. The denial is
/// first shown to be live on this path (the probe's statement is refused with
/// SQLITE_AUTH), so the open succeeds with the denial installed and the estate
/// is usable.
#[test]
fn v6_plaintext_open_makes_no_cipher_check() {
    install_denial_hook();
    let dir = TempDir::new("v6-plain");
    let path = dir.file("v6-plain.sqlite");
    {
        let probe = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").unwrap();
        match probe.prepare("PRAGMA main.cipher_status").err() {
            Some(rusqlite::Error::SqliteFailure(code, _)) => assert_eq!(
                i32::from(code.extended_code),
                ffi::SQLITE_AUTH,
                "V6 setup: the probe must be refused by the authorizer"
            ),
            other => panic!("V6 setup: the denial is not live on this path; the probe got {other:?}"),
        }
    }
    let storage = SqliteStorage::new(sqlite_configuration(&path))
        .expect("V6: a plaintext open must succeed with the denial installed");
    storage.open(&schema()).expect("open schema");
    storage.row_store().insert("items", row("p", "plain")).unwrap();
    assert_eq!(val(&storage, "p").as_deref(), Some("plain"));
}

/// V7: the install-key raw-connection helper refuses a keyed connection when
/// the check fails. No key is echoed and no pages are written.
#[test]
fn v7_install_key_apply_is_refused_before_any_write() {
    install_denial_hook();
    let dir = TempDir::new("v7-install");
    let backup = InstallKeyBackup::Directory(dir.0.join("backup"));
    let key = create_install_key(&dir.0, &backup).expect("the install key is created");
    let path = dir.file("v7-install.sqlite");
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").unwrap();
    let err = apply_install_encryption_to_conn_with_backup(&conn, &path, &backup).err().unwrap_or_else(|| {
        panic!("V7: the install-key apply was accepted; no cipher-status check ran after PRAGMA key")
    });
    assert_no_key_echo(&err, &key, "V7 apply");
    assert_eq!(len_or_zero(&path), 0, "V7: the refused install-key apply writes no pages");
    assert!(!Path::new(&format!("{path}-wal")).exists(), "V7: the refused install-key apply leaves no WAL sidecar");
}

/// V8: the attach helper refuses a keyed shard when the check fails. The alias
/// it attached is detached before the error returns, and the refusal echoes no key.
#[test]
fn v8_attach_with_install_key_is_refused_and_the_alias_is_detached() {
    install_denial_hook();
    let dir = TempDir::new("v8-attach");
    let backup = InstallKeyBackup::Directory(dir.0.join("backup"));
    let key = create_install_key(&dir.0, &backup).expect("the install key is created");
    let conn = persistence_kit::sqlite_open_v2(dir.file("v8-attach.sqlite"), rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").unwrap();
    let shard_path = dir.file("v8-shard.sqlite");
    let err = attach_with_install_key(&conn, &shard_path, "installed", &backup).err().unwrap_or_else(|| {
        panic!("V8: the keyed shard was attached; no cipher-status check ran on the alias")
    });
    assert_no_key_echo(&err, &key, "V8 attach");
    let attached = attached_names(&conn);
    assert!(
        !attached.iter().any(|name| name == "installed"),
        "V8: the refused alias must be detached: {attached:?}"
    );
}

/// V9: a failed cipher-status query retains SQLite's message and result codes
/// through the BackendError wrapper, and the refused open writes no pages or WAL.
#[test]
fn v9_failed_cipher_status_query_refusal_carries_the_result_codes() {
    install_denial_hook();
    let dir = TempDir::new("v9-query");
    let path = dir.file("v9-query.sqlite");
    let key = key_bytes(9);
    let err = SqliteStorage::new(keyed_configuration(&path, key.clone())).err().unwrap_or_else(|| {
        panic!("V9: the keyed open was accepted; the failed cipher-status query must refuse it")
    });
    let StorageError::BackendError { underlying } = &err else {
        panic!("V9: expected BackendError from the failed cipher-status query, got {err:?}");
    };
    assert_eq!(
        underlying,
        "estate encryption cipher status failed: not authorized; rc=23 extended=23",
        "V9: the wrapper must preserve the exact cipher-status query error and result codes"
    );
    assert_cipher_refusal(&err, &key, "V9 failed query");
    assert_eq!(len_or_zero(&path), 0, "V9: the refused open writes no pages");
    assert!(!Path::new(&format!("{path}-wal")).exists(), "V9: the refused open leaves no WAL sidecar");
}
