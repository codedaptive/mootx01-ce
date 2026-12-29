// codechi:test zit
use crate::estate_identity_key_store::{EstateIdentityKeyStore, InMemoryEstateIdentityKeyStore};
use crate::estate_types::EstateError;
use ed25519_dalek::SigningKey;
use uuid::Uuid;

#[test]
fn in_memory_store_refuses_second_store_for_same_estate() {
    let id = Uuid::new_v4();
    let first = SigningKey::from_bytes(&[0x31; 32]);
    let second = SigningKey::from_bytes(&[0x32; 32]);
    let store = InMemoryEstateIdentityKeyStore::new();
    store.store_private_key(&first, id).expect("first store");

    assert!(matches!(
        store.store_private_key(&second, id),
        Err(EstateError::IdentityKeyExists { estate_id }) if estate_id == id
    ));
    assert!(
        store.load_private_key(id).expect("load").expect("first key").as_bytes()
            == first.as_bytes(),
        "the first key is unchanged after the refused store"
    );
}
