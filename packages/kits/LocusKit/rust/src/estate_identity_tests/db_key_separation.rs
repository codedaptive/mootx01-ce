// codechi:test rit
use super::support::{
    federating, key_file, open_sqlite, owner, public_b64, signing_error, snapshot_dir,
};
use crate::drawer_store::DrawerStore;
use crate::estate::Estate;
use crate::estate_types::{EstateError, IdentityKeyUnavailableReason};
use crate::test_scratch::ScratchDir;
use ed25519_dalek::SigningKey;
use persistence_kit::{ensure_install_key, install_key_path, InstallKeyBackup};
use getrandom::SysRng;
use rand_core::UnwrapErr;
use std::sync::Arc;

// MARK: - C1: db.key bytes are never an identity key

/// A SQLCipher estate's `db.key` bytes written as the estate's identity file
/// (`<uuid>.key`) are refused at signing: the reopen succeeds, signing throws
/// Mismatch, and neither the identity file nor `db.key` changes.
#[test]
fn identity_file_holding_db_key_bytes_is_refused_at_signing() {
    let scratch = ScratchDir::new("identity-c1-sign");
    let estate_dir = scratch.path().join("estate");
    std::fs::create_dir_all(&estate_dir).expect("estate directory");
    let db = estate_dir.join("estate.sqlite");
    let backup = scratch.path().join("key-backup");
    let identity = scratch.path().join("identity");
    ensure_install_key(&estate_dir, &InstallKeyBackup::Directory(backup.clone())).expect("create db.key");

    // Build the keyed estate, then mint its identity into the identity folder.
    let id = {
        let store: Arc<dyn DrawerStore> =
            Arc::new(open_sqlite(&db, &backup).expect("first keyed open"));
        Estate::create(store.clone(), owner(), None).expect("create");
        let minted = Estate::open_with_policy(store, owner(), federating(&identity), false)
            .expect("federating open mints into the identity folder");
        minted.estate_uuid()
    };

    // Put the install key's bytes where the identity key belongs.
    let install_key = std::fs::read(install_key_path(&estate_dir)).expect("read db.key");
    let identity_file = key_file(&identity, id);
    std::fs::write(&identity_file, &install_key).expect("write db.key bytes as the identity file");
    let db_key_before = std::fs::read(install_key_path(&estate_dir)).expect("db.key");
    let identity_before = std::fs::read(&identity_file).expect("identity file");

    let store: Arc<dyn DrawerStore> =
        Arc::new(open_sqlite(&db, &backup).expect("reopen the keyed estate"));
    let reopened = Estate::open_with_policy(store.clone(), owner(), federating(&identity), false)
        .expect("federating reopen opens");
    let err = signing_error(&reopened);

    let db_key_array: [u8; 32] = install_key
        .as_slice()
        .try_into()
        .expect("db.key is 32 bytes");
    let stored_pub = public_b64(&SigningKey::from_bytes(&db_key_array));
    let manifest_pub = store
        .read_manifest()
        .unwrap()
        .ed25519_public_key
        .expect("minted public key");
    assert!(
        matches!(
            &err,
            EstateError::IdentityKeyUnavailable {
                estate_id,
                reason: IdentityKeyUnavailableReason::Mismatch { .. },
            } if *estate_id == id
        ),
        "signing throws Mismatch"
    );
    assert_eq!(
        err.to_string(),
        format!(
            "estate {id} identity key does not match the manifest ed25519_public_key (manifest {manifest_pub}, stored {stored_pub})"
        ),
        "Mismatch names both public keys"
    );
    assert!(
        std::fs::read(install_key_path(&estate_dir)).expect("db.key") == db_key_before,
        "db.key is unchanged"
    );
    assert!(
        std::fs::read(&identity_file).expect("identity file") == identity_before,
        "the identity file is unchanged"
    );
}

/// A full-database SQLite estate whose `db.key` is overwritten with identity
/// bytes fails to open. The open refuses before it writes anything: the database
/// file, `db.key`, and the backup folder are all byte-identical afterwards.
#[test]
fn db_key_holding_identity_bytes_is_refused_at_open() {
    let scratch = ScratchDir::new("identity-c1-open");
    let estate_dir = scratch.path().join("estate");
    std::fs::create_dir_all(&estate_dir).expect("estate directory");
    let db = estate_dir.join("estate.sqlite");
    let backup = scratch.path().join("key-backup");
    ensure_install_key(&estate_dir, &InstallKeyBackup::Directory(backup.clone())).expect("create db.key");
    {
        let store: Arc<dyn DrawerStore> =
            Arc::new(open_sqlite(&db, &backup).expect("first keyed open"));
        Estate::create(store, owner(), None).expect("create");
    }

    let identity_seed = SigningKey::generate(&mut UnwrapErr(SysRng)).to_bytes();
    std::fs::write(install_key_path(&estate_dir), identity_seed)
        .expect("overwrite db.key with identity bytes");
    let db_before = std::fs::read(&db).expect("database file");
    let db_key_before = std::fs::read(install_key_path(&estate_dir)).expect("db.key");
    let backup_before = snapshot_dir(&backup);

    let opened = open_sqlite(&db, &backup);
    assert!(
        opened.is_err(),
        "an estate whose db.key holds identity bytes refuses to open"
    );
    assert!(
        std::fs::read(&db).expect("database file") == db_before,
        "the database file is unchanged after the failed open"
    );
    assert!(
        std::fs::read(install_key_path(&estate_dir)).expect("db.key") == db_key_before,
        "db.key is unchanged after the failed open"
    );
    assert!(
        snapshot_dir(&backup) == backup_before,
        "the backup folder is unchanged after the failed open"
    );
}
