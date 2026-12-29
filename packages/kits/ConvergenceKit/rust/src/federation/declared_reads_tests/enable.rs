// codechi:test zit
//! A side-table read that fails during `enable` fails it and leaves nothing behind.

use super::support::*;
use super::*;

/// `enable` fails when the skew queue cannot be read for replay, leaves
/// nothing behind, and the held record stays queued.
#[test]
fn enable_fails_when_skew_drain_is_unreadable() {
    let mut p = paired(ConflictPolicy::LastWriterWinsByHLC);
    let holding = p.deliver(upsert_at("items", Uuid::new_v4(), "held", 1000, 2));
    assert_eq!((holding.conflicts, holding.pulled), (0, 0), "the newer-schema record is held, not applied");
    assert_eq!(held(&p.raw), 1, "the record is held in _fed_pending_skew");
    p.receiver.disable().expect("disable receiver");
    let (storage, _probe) = probed(&p.raw, Probe { refuse: vec![(FED_PENDING_SKEW_TABLE, Op::Query)], ..Probe::default() });
    let result = p.receiver.enable(manifest_at(ConflictPolicy::LastWriterWinsByHLC, 2), storage);
    assert!(result.is_err(), "an unreadable skew queue fails enable: {result:?}");
    assert_nothing_left(&p.receiver, "unreadable skew drain");
    assert!(matches!(p.receiver.push(), Err(SyncError::NotEnabled)), "the engine is not enabled");
    assert_eq!(held(&p.raw), 1, "the held record stays queued");
}

/// `enable` fails when `_fed_peers` cannot be read, rather than running
/// with an empty peer list that silently stops sync, and leaves nothing
/// behind.
#[test]
fn enable_fails_when_peer_reload_is_unreadable() {
    let raw = raw_storage(true);
    let (storage, _probe) = probed(&raw, Probe { refuse: vec![(FED_PEERS_TABLE, Op::Query)], ..Probe::default() });
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    let result = engine.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage);
    assert!(result.is_err(), "an unreadable peer table fails enable: {result:?}");
    assert_nothing_left(&engine, "unreadable peer reload");
    assert!(matches!(engine.push(), Err(SyncError::NotEnabled)), "the engine is not enabled");
}

/// An engine whose `enable` failed keeps no storage, inbox or observer,
/// so a later `pair` registers the peer in memory and writes nothing to
/// `_fed_peers`. Two failure points: the side-table open, before any
/// side table is declared, and the peer reload, after.
#[test]
fn failed_enable_leaves_no_storage_for_pairing() {
    let failures = [
        ("open refused", Probe { refuse_open: true, ..Probe::default() }),
        ("peer reload refused", Probe { refuse: vec![(FED_PEERS_TABLE, Op::Query)], ..Probe::default() }),
    ];
    for (label, probe) in failures {
        let (storage, probe) = probed(&raw_storage(false), probe);
        let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
        assert!(engine.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage).is_err(), "{label}: enable fails");
        assert_nothing_left(&engine, label);
        let mark = probe.seen_count();
        let peer = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
        engine.pair(&peer, crate::pairing::HyperplaneFamilySpec::new(42))
            .unwrap_or_else(|e| panic!("{label}: pair: {e:?}"));
        assert_eq!(probe.touched_after(FED_PEERS_TABLE, mark), Vec::<Op>::new(),
            "{label}: pairing reaches no row operation on _fed_peers");
    }
}
