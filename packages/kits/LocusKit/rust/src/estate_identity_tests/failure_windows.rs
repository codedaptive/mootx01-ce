// codechi:test rit
use super::support::{
    fake_store, federating, owner, public_b64, signing_error, FailingKeyStore,
};
use crate::drawer_store::DrawerStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_identity_key_store::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use crate::estate_types::{EstateError, IdentityKeyUnavailableReason};
use crate::test_scratch::ScratchDir;
use ed25519_dalek::{Signer, Verifier};
use std::sync::Arc;
use uuid::Uuid;

// MARK: - Crash and failure windows

/// A manifest write that fails after the key store write leaves the key stored
/// and no public key in the manifest. The reopen adopts the key, signing works,
/// and the manifest public key matches it.
#[test]
fn manifest_write_failure_after_key_store_leaves_no_dead_public_key() {
    let scratch = ScratchDir::new("identity-c3a");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let (fake, store) = fake_store(id);

    fake.set_fail_set_meta(true);
    let failed = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false);
    assert!(
        matches!(failed, Err(EstateError::SubstrateUnavailable(_))),
        "a manifest write failure fails the open"
    );
    assert!(
        store.read_manifest().unwrap().ed25519_public_key.is_none(),
        "no public key reached the manifest"
    );
    let stored = FileEstateIdentityKeyStore::new(folder.clone())
        .load_private_key(id)
        .expect("load after the failed open")
        .expect("the key was stored before the manifest write");
    let stored_pub = public_b64(&stored);

    fake.set_fail_set_meta(false);
    let estate = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("reopen adopts the orphan key");
    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(stored_pub.as_str()),
        "manifest public key matches the adopted key"
    );
    let signing = estate.signing_key().expect("signing works after adoption");
    let message = b"c3a signing check";
    let signature = signing.sign(message);
    assert!(
        stored.verifying_key().verify(message, &signature).is_ok(),
        "a signature from the adopted key verifies against the stored public key"
    );
}

/// Once a public key is in the manifest, deleting the stored key does not mint
/// a new one. The reopen opens, the store stays empty, the manifest is unchanged,
/// and signing throws Absent.
#[test]
fn deleted_key_never_remints_and_signing_throws() {
    let scratch = ScratchDir::new("identity-c3b");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let (_fake, store) = fake_store(id);
    let minted = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("first federating open mints");
    let manifest_pub = store
        .read_manifest()
        .unwrap()
        .ed25519_public_key
        .expect("minted public key");
    drop(minted);

    let file = FileEstateIdentityKeyStore::new(folder.clone());
    file.delete_private_key(id).expect("delete the key");

    let reopened = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("federating reopen opens");
    assert!(
        file.load_private_key(id).expect("load after reopen").is_none(),
        "the store stays empty: no remint"
    );
    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(manifest_pub.as_str()),
        "the manifest public key is unchanged"
    );
    let err = signing_error(&reopened);
    assert!(
        matches!(
            &err,
            EstateError::IdentityKeyUnavailable {
                estate_id,
                reason: IdentityKeyUnavailableReason::Absent,
            } if *estate_id == id
        ),
        "signing throws Absent"
    );
    assert_eq!(
        err.to_string(),
        format!("estate {id} has no identity key in its key store"),
        "Absent Display text"
    );
}

/// A non-federating open, and a frozen open, never call the identity key store.
/// The store here refuses every call and counts them, so any call would fail
/// the open. A non-federating estate also refuses signing with NotFederating.
#[test]
fn non_federating_open_never_touches_failing_store() {
    let failing = Arc::new(FailingKeyStore::default());

    let plain_id = Uuid::new_v4();
    let (_plain_fake, plain) = fake_store(plain_id);
    let estate = Estate::open(plain.clone(), owner()).expect("non-federating open succeeds");
    assert!(
        plain.read_manifest().unwrap().ed25519_public_key.is_none(),
        "a non-federating open mints no public key"
    );
    let err = signing_error(&estate);
    assert_eq!(
        err.to_string(),
        format!("estate {plain_id} was opened without federation; it has no signing identity"),
        "NotFederating Display text"
    );

    let off_id = Uuid::new_v4();
    let (_off_fake, off) = fake_store(off_id);
    Estate::open_with_federation(off, owner(), IdentityPosture::Off)
        .expect("Off open succeeds");

    let frozen_id = Uuid::new_v4();
    let (_frozen_fake, frozen) = fake_store(frozen_id);
    let dyn_failing: Arc<dyn EstateIdentityKeyStore> = failing.clone();
    Estate::open_with_policy(
        frozen,
        owner(),
        IdentityPosture::FederatingWithStore(dyn_failing),
        true,
    )
    .expect("frozen open succeeds");

    assert_eq!(
        failing.count(),
        0,
        "the failing identity key store was never called"
    );
}
