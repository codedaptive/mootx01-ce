// codechi:test zit
use std::sync::Arc;
use std::time::Duration;
use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncEvent};

use super::support::{make_storage, sample_manifest, sample_record};

#[test]
fn engine_enable_disable_state_transitions() {
    let relay = Arc::new(FederationRelay::new());
    let id = Arc::new(LocalIdentity::generate());
    let mut engine = FederationSyncEngine::new(id, relay);
    engine.enable(sample_manifest(), make_storage()).unwrap();
    let st = engine.state();
    assert!(matches!(st, convergence_kit::SyncState::Enabled { .. }));
    engine.disable().unwrap();
    assert!(matches!(engine.state(), convergence_kit::SyncState::Disabled));
}

#[test]
fn two_peer_push_pull_roundtrip() {
    // Build two engines on a shared relay. Engine A enqueues a
    // record and pushes; engine B pulls and observes pulled > 0.
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_b.enable(sample_manifest(), make_storage()).unwrap();

    // Symmetric pairing required before push delivers envelopes.
    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine_a.pair(&engine_b, family.clone()).unwrap();
    engine_b.pair(&engine_a, family).unwrap();

    engine_a.enqueue(sample_record()).unwrap();
    let push_receipt = engine_a.push().unwrap();
    assert_eq!(push_receipt.pushed, 1);

    let pull_receipt = engine_b.pull().unwrap();
    assert_eq!(pull_receipt.pulled, 1);
    assert_eq!(pull_receipt.conflicts, 0);
}

/// Push routes envelopes only to explicitly paired peers. A third engine
/// registered on the same relay but not paired with the sender must not
/// receive any envelope. Enforces the pairing authorization boundary at
/// the push path.
#[test]
fn push_routes_only_to_paired_peers() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let id_c = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());
    let mut engine_c = FederationSyncEngine::new(id_c, relay.clone());

    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_b.enable(sample_manifest(), make_storage()).unwrap();
    engine_c.enable(sample_manifest(), make_storage()).unwrap();

    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine_a.pair(&engine_b, family.clone()).unwrap();
    engine_b.pair(&engine_a, family).unwrap();
    // engine_c is registered on the relay but NOT paired with engine_a.

    engine_a.enqueue(sample_record()).unwrap();
    let push_receipt = engine_a.push().unwrap();
    assert_eq!(push_receipt.pushed, 1);

    let paired_receipt = engine_b.pull().unwrap();
    assert_eq!(paired_receipt.pulled, 1);
    assert_eq!(paired_receipt.conflicts, 0);

    let unpaired_receipt = engine_c.pull().unwrap();
    assert_eq!(unpaired_receipt.pulled, 0, "unpaired engine must not receive envelopes");
    assert_eq!(unpaired_receipt.conflicts, 0);
}

#[test]
fn subscriber_receives_push_completed_event() {
    let relay = Arc::new(FederationRelay::new());
    let id = Arc::new(LocalIdentity::generate());
    let mut engine = FederationSyncEngine::new(id, relay.clone());
    // A second engine serves as the paired peer so push is not gated.
    let id_b = Arc::new(LocalIdentity::generate());
    let mut peer = FederationSyncEngine::new(id_b, relay);
    peer.enable(sample_manifest(), make_storage()).unwrap();
    engine.enable(sample_manifest(), make_storage()).unwrap();
    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine.pair(&peer, family).unwrap();
    let rx = engine.subscribe();
    engine.enqueue(sample_record()).unwrap();
    engine.push().unwrap();
    let event = rx
        .recv_timeout(Duration::from_millis(100))
        .expect("subscriber should receive a SyncEvent");
    match event {
        SyncEvent::PushCompleted { receipt } => {
            assert_eq!(receipt.pushed, 1);
        }
        other => panic!("unexpected event: {:?}", other),
    }
}

// MARK: - Pairing gate tests

#[test]
fn push_without_pairing_returns_empty() {
    // An enabled engine with no paired peers returns an empty receipt
    // on push.
    let relay = Arc::new(FederationRelay::new());
    let id = Arc::new(LocalIdentity::generate());
    let mut engine = FederationSyncEngine::new(id, relay);
    engine.enable(sample_manifest(), make_storage()).unwrap();
    engine.enqueue(sample_record()).unwrap();
    let receipt = engine.push().unwrap();
    assert_eq!(receipt.pushed, 0, "push without pairing must return empty");
    assert_eq!(receipt.pulled, 0);
    assert_eq!(receipt.conflicts, 0);
}

#[test]
fn disable_clears_paired_peers() {
    // Disable clears the in-memory peer list. The re-enable below uses fresh
    // storage, so no persisted peer reloads from _fed_peers.
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay);
    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_b.enable(sample_manifest(), make_storage()).unwrap();

    let family = convergence_kit::HyperplaneFamilySpec::new(42);
    engine_a.pair(&engine_b, family).unwrap();

    engine_a.enqueue(sample_record()).unwrap();
    let receipt = engine_a.push().unwrap();
    assert_eq!(receipt.pushed, 1, "should push when paired");

    engine_a.disable().unwrap();
    engine_a.enable(sample_manifest(), make_storage()).unwrap();
    engine_a.enqueue(sample_record()).unwrap();
    let receipt2 = engine_a.push().unwrap();
    assert_eq!(receipt2.pushed, 0, "re-enabled engine with no pairing must return empty");
}
