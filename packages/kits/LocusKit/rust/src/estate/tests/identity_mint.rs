// codechi:test zit
use super::support::FakeStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_identity_key_store::InMemoryEstateIdentityKeyStore;
use crate::estate_types::OwnerCredentials;
use std::sync::Arc;

/// First open mints an Ed25519 identity and persists only the public
/// half to the manifest. The private signing key must not be written
/// to manifest.value because that table is not secret storage.
#[test]
fn open_mints_ed25519_public_key_on_first_open_without_persisting_private_key() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "55555555-5555-5555-5555-555555555555",
    ));
    let identity_store = Arc::new(InMemoryEstateIdentityKeyStore::new());
    let estate = Estate::open_with_federation(
        store.clone(), OwnerCredentials::new("alice"),
        IdentityPosture::FederatingWithStore(identity_store.clone()),
    ).unwrap();
    let m = estate.manifest().unwrap();
    assert!(m.ed25519_public_key.is_some(), "public key should be minted");
    assert!(
        m.ed25519_private_key_wrapped.is_none(),
        "private key must not be persisted in the manifest"
    );
    // The public key is base64 of a 32-byte Ed25519 verifying key.
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let pub_bytes = b64
        .decode(m.ed25519_public_key.as_ref().unwrap())
        .expect("public key should be valid base64");
    assert_eq!(pub_bytes.len(), 32, "Ed25519 public key is 32 bytes");
}

/// Re-opening an estate that already has a public identity does NOT regenerate it.
#[test]
fn open_preserves_existing_ed25519_public_key() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "66666666-6666-6666-6666-666666666666",
    ));
    let identity_store = Arc::new(InMemoryEstateIdentityKeyStore::new());
    let estate1 = Estate::open_with_federation(
        store.clone(), OwnerCredentials::new("alice"),
        IdentityPosture::FederatingWithStore(identity_store.clone()),
    ).unwrap();
    let m1 = estate1.manifest().unwrap();
    let pub1 = m1.ed25519_public_key.clone().unwrap();

    // Second open: public key should be identical.
    let estate2 = Estate::open_with_federation(
        store.clone(), OwnerCredentials::new("alice"),
        IdentityPosture::FederatingWithStore(identity_store.clone()),
    ).unwrap();
    let m2 = estate2.manifest().unwrap();
    assert_eq!(
        m2.ed25519_public_key.as_ref().unwrap(),
        &pub1,
        "public key stable across re-opens"
    );
    assert!(
        m2.ed25519_private_key_wrapped.is_none(),
        "private key remains absent across re-opens"
    );
}

/// A declared non-federating open skips the identity step entirely: no
/// public key lands in the manifest, and a later federating open of the
/// same store mints then. The declaration is per open, not a persistent
/// estate property.
#[test]
fn open_with_federation_false_skips_identity_mint() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "77777777-7777-7777-7777-777777777777",
    ));
    let estate =
        Estate::open_with_federation(store.clone(), OwnerCredentials::new("alice"), IdentityPosture::Off)
            .unwrap();
    let m = estate.manifest().unwrap();
    assert!(
        m.ed25519_public_key.is_none(),
        "non-federating open must not mint a public key"
    );
    // A later federating open of the same store mints normally.
    let identity_store = Arc::new(InMemoryEstateIdentityKeyStore::new());
    let estate2 = Estate::open_with_federation(
        store.clone(), OwnerCredentials::new("alice"),
        IdentityPosture::FederatingWithStore(identity_store),
    ).unwrap();
    let m2 = estate2.manifest().unwrap();
    assert!(
        m2.ed25519_public_key.is_some(),
        "federating reopen mints the identity"
    );
}
