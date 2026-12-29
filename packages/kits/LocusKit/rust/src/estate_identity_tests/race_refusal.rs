// codechi:test zit
use super::support::{fake_store, owner, public_b64, RaceRefusedKeyStore};
use crate::drawer_store::DrawerStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_types::{EstateError, IdentityKeyUnavailableReason};
use ed25519_dalek::SigningKey;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

// MARK: - Adoption and the manifest match

#[test]
fn race_refused_store_adopts_reloaded_key() {
    let id = Uuid::new_v4();
    let winner = SigningKey::from_bytes(&[0x71; 32]);
    let keys = Arc::new(RaceRefusedKeyStore {
        estate_id: id,
        reloaded: Some(winner.clone()),
        loads: AtomicUsize::new(0),
        stores: AtomicUsize::new(0),
    });
    let (_fake, store) = fake_store(id);
    let estate = Estate::open_with_federation(
        store.clone(),
        owner(),
        IdentityPosture::FederatingWithStore(keys.clone()),
    )
    .expect("the race loser adopts the reloaded key");

    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(public_b64(&winner).as_str()),
        "publish the winner's public key, never the refused candidate's"
    );
    assert!(
        estate.signing_key().expect("adopted signing key").as_bytes() == winner.as_bytes(),
        "signing uses the reloaded key"
    );
    assert_eq!(keys.loads.load(Ordering::SeqCst), 2);
    assert_eq!(keys.stores.load(Ordering::SeqCst), 1);
}

#[test]
fn race_refused_store_with_absent_reload_fails_open() {
    let id = Uuid::new_v4();
    let keys = Arc::new(RaceRefusedKeyStore {
        estate_id: id,
        reloaded: None,
        loads: AtomicUsize::new(0),
        stores: AtomicUsize::new(0),
    });
    let (_fake, store) = fake_store(id);
    let result = Estate::open_with_federation(
        store.clone(),
        owner(),
        IdentityPosture::FederatingWithStore(keys.clone()),
    );

    assert!(
        matches!(result, Err(EstateError::IdentityKeyUnavailable {
            estate_id,
            reason: IdentityKeyUnavailableReason::Absent,
        }) if estate_id == id),
        "an absent reload must fail the open, never publish the candidate"
    );
    assert!(
        store.read_manifest().unwrap().ed25519_public_key.is_none(),
        "no public key may be published without a stored private key"
    );
    assert_eq!(keys.loads.load(Ordering::SeqCst), 2);
    assert_eq!(keys.stores.load(Ordering::SeqCst), 1);
}
