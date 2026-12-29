// codechi:test rit
use super::*;
use crate::community::manager_lane::manager_lane_verifier::ManagerLaneVerifier;
use crate::community::manager_lane::manager_lane_verifier_store::ManagerLaneVerifierStore;

fn verifier(salt: u8, stored: u8, server: u8) -> ManagerLaneVerifier {
    ManagerLaneVerifier { algorithm: "scram-sha-256".into(), iterations: 600_000,
        salt: vec![salt], stored_key: vec![stored], server_key: vec![server] }
}

#[test]
fn empty_store_loads_nil() {
    assert_eq!(InMemoryVerifierStore::default().load().unwrap(), None);
}

#[test]
fn saved_verifier_loads() {
    let store = InMemoryVerifierStore::default();
    store.save(verifier(1, 2, 3)).unwrap();
    assert_eq!(store.load().unwrap(), Some(verifier(1, 2, 3)));
}

#[test]
fn second_save_replaces_first() {
    let store = InMemoryVerifierStore::default();
    store.save(verifier(1, 2, 3)).unwrap();
    store.save(verifier(4, 5, 6)).unwrap();
    assert_eq!(store.load().unwrap(), Some(verifier(4, 5, 6)));
}
