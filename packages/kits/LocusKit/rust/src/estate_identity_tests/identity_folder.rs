// codechi:test zit
use super::support::{open_sqlite, owner};
use crate::drawer_store::DrawerStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_types::EstateError;
use crate::test_scratch::ScratchDir;
use std::sync::Arc;

// MARK: - Durable estate without an identity folder

/// A federating open of a durable (SQLite) estate with no identity folder is an
/// error: the store has no place to keep the key. No public key is minted.
#[test]
fn federating_open_of_durable_estate_without_identity_folder_is_an_error() {
    let scratch = ScratchDir::new("identity-folder-required");
    let db = scratch.path().join("estate.sqlite");
    let backup = scratch.path().join("key-backup");
    let store: Arc<dyn DrawerStore> =
        Arc::new(open_sqlite(&db, &backup).expect("durable open"));
    Estate::create(store.clone(), owner(), None).expect("create");

    let result = Estate::open_with_policy(
        store.clone(),
        owner(),
        IdentityPosture::Federating {
            identity_folder: None,
        },
        false,
    );
    let err = match result {
        Ok(_) => panic!("a federating open of a durable estate needs an identity folder"),
        Err(e) => e,
    };
    assert!(
        matches!(&err, EstateError::IdentityFolderRequired),
        "the error is IdentityFolderRequired"
    );
    assert_eq!(
        err.to_string(),
        "federating open of a durable estate requires an identity folder",
        "IdentityFolderRequired Display text"
    );
    assert!(
        store.read_manifest().unwrap().ed25519_public_key.is_none(),
        "no public key was minted"
    );
}
