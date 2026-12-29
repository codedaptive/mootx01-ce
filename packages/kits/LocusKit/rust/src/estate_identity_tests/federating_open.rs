// codechi:test zit
use super::support::{fake_store, federating, key_file, owner, public_b64, signing_error};
use crate::drawer_store::DrawerStore;
use crate::estate::Estate;
use crate::estate_identity_key_store::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use crate::estate_types::{EstateError, IdentityKeyUnavailableReason};
use crate::test_scratch::ScratchDir;
use ed25519_dalek::SigningKey;
use getrandom::SysRng;
use rand_core::UnwrapErr;
use uuid::Uuid;

/// A federating open of an estate whose manifest has no public key adopts the
/// key already stored for its UUID: the manifest gets that key's public half,
/// the stored bytes stay as they were, and signing uses the stored key.
#[test]
fn first_federating_open_adopts_existing_stored_key() {
    let scratch = ScratchDir::new("identity-adopt");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let stored = SigningKey::generate(&mut UnwrapErr(SysRng));
    FileEstateIdentityKeyStore::new(folder.clone())
        .store_private_key(&stored, id)
        .expect("pre-store the key");

    let (_fake, store) = fake_store(id);
    let estate = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("federating open adopts the stored key");

    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(public_b64(&stored).as_str()),
        "manifest public key is the adopted key's public half"
    );
    let on_disk = std::fs::read(key_file(&folder, id)).expect("key file");
    assert!(
        on_disk.as_slice() == stored.to_bytes().as_slice(),
        "adoption leaves the stored bytes unchanged"
    );
    let signing = estate.signing_key().expect("signing key after adoption");
    assert!(
        signing.to_bytes() == stored.to_bytes(),
        "signing key is the stored key"
    );
}

/// A manifest public key that does not match the stored key is a mismatch.
/// The open still succeeds (it never re-mints or writes), and signing refuses,
/// naming both public keys. The manifest is unchanged.
#[test]
fn signing_refuses_key_from_another_estate() {
    let scratch = ScratchDir::new("identity-c2");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let (_fake, store) = fake_store(id);
    let first = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("first federating open mints");
    let manifest_pub = store
        .read_manifest()
        .unwrap()
        .ed25519_public_key
        .expect("minted public key");
    drop(first);

    // Replace estate A's stored key with another estate's key.
    let file = FileEstateIdentityKeyStore::new(folder.clone());
    let other = SigningKey::generate(&mut UnwrapErr(SysRng));
    file.delete_private_key(id).expect("delete A's key");
    file.store_private_key(&other, id).expect("store B's key for A");

    let reopened = Estate::open_with_policy(store.clone(), owner(), federating(&folder), false)
        .expect("reopen succeeds even on a mismatch");
    let err = signing_error(&reopened);

    assert!(
        matches!(
            &err,
            EstateError::IdentityKeyUnavailable {
                estate_id,
                reason: IdentityKeyUnavailableReason::Mismatch { .. },
            } if *estate_id == id
        ),
        "signing throws Mismatch for the estate"
    );
    let other_pub = public_b64(&other);
    assert_eq!(
        err.to_string(),
        format!(
            "estate {id} identity key does not match the manifest ed25519_public_key (manifest {manifest_pub}, stored {other_pub})"
        ),
        "Mismatch names both public keys"
    );
    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(manifest_pub.as_str()),
        "the manifest is unchanged"
    );
}
