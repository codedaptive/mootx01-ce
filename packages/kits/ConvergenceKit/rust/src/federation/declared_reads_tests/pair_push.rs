// codechi:test zit
//! A refused `_fed_peers` persist or outbox confirm fails `pair` or `push` with no completion.

use super::support::*;
use super::*;

/// A pairing whose `_fed_peers` write is refused fails with
/// `TransportFailure` naming the table, and registers nothing: no peer in
/// memory, no `PeerConnected` event, no `_fed_peers` row. Both engines are
/// enabled on one relay and the handshake is valid, so the persist is the
/// only failure. Rust `accept_pairing_proposal` writes nothing, so the
/// refusal can only come from the proposer's own persist.
#[test]
fn pair_persist_failure_throws_and_registers_nothing() {
    let relay = Arc::new(FederationRelay::new());
    let raw = raw_storage(false);
    let (storage, probe) = probed(&raw, Probe { refuse: vec![(FED_PEERS_TABLE, Op::Upsert)], ..Probe::default() });
    let mut proposer = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut accepter = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    proposer.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage).expect("enable proposer");
    accepter.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), raw_storage(false)).expect("enable accepter");
    let events = proposer.subscribe();

    let result = proposer.pair(&accepter, crate::pairing::HyperplaneFamilySpec::new(42));
    match &result {
        Err(SyncError::TransportFailure { detail }) => assert!(detail.contains("_fed_peers"),
            "the error names _fed_peers: {detail}"),
        other => panic!("pair must fail with TransportFailure naming _fed_peers, got {other:?}"),
    }
    assert!(probe.touched(FED_PEERS_TABLE).contains(&Op::Upsert), "pair reached the refused _fed_peers upsert");
    assert!(proposer.state.paired_peers.is_empty(), "no peer is registered in memory");
    let connected: Vec<SyncEvent> = events.try_iter()
        .filter(|e| matches!(e, SyncEvent::PeerConnected { .. })).collect();
    assert!(connected.is_empty(), "no PeerConnected is emitted: {connected:?}");
    let rows = raw.row_store().count(FED_PEERS_TABLE, None).expect("count _fed_peers");
    assert_eq!(rows, 0, "no _fed_peers row is written");
}

/// A push whose outbox confirm (the `_fed_outbox` delete after relay
/// delivery) is refused fails with `TransportFailure` naming the confirm,
/// and reports no completed push: no receipt, no `PushCompleted` event,
/// `last_push_secs` unchanged. The entry stays in the outbox; the peer
/// already holds the envelope, and LWW absorbs the re-delivery. One
/// enqueue for one row key, so the coalescing delete in
/// `fed_outbox_append` never runs and the confirm is the only delete.
#[test]
fn push_confirm_failure_throws_without_receipt_or_event() {
    let relay = Arc::new(FederationRelay::new());
    let raw = raw_storage(false);
    let (storage, probe) = probed(&raw, Probe { refuse: vec![(FED_OUTBOX_TABLE, Op::Delete)], ..Probe::default() });
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    sender.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage).expect("enable sender");
    receiver.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), raw_storage(false)).expect("enable receiver");
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    sender.pair(&receiver, family.clone()).expect("pair sender");
    receiver.pair(&sender, family).expect("pair receiver");
    sender.enqueue(upsert("items", Uuid::new_v4(), "once", 1000)).expect("enqueue");
    assert_eq!(raw.row_store().count(FED_OUTBOX_TABLE, None).expect("count _fed_outbox"), 1, "one outbox entry");
    let before = sender.state.last_push_secs;
    let events = sender.subscribe();
    let mark = probe.seen_count();

    let result = sender.push();
    match &result {
        Err(SyncError::TransportFailure { detail }) => assert!(detail.contains("outbox confirm"),
            "the error names the outbox confirm: {detail}"),
        other => panic!("push must fail with TransportFailure naming the outbox confirm, got {other:?}"),
    }
    assert!(probe.touched_after(FED_OUTBOX_TABLE, mark).contains(&Op::Delete), "push reached the refused _fed_outbox delete");
    let completed: Vec<SyncEvent> = events.try_iter()
        .filter(|e| matches!(e, SyncEvent::PushCompleted { .. })).collect();
    assert!(completed.is_empty(), "no PushCompleted is emitted: {completed:?}");
    assert_eq!(sender.state.last_push_secs, before, "last_push_secs is unchanged");
    assert_eq!(before, None, "no push had completed before");
    assert_eq!(raw.row_store().count(FED_OUTBOX_TABLE, None).expect("count _fed_outbox"), 1, "the entry is retained");
    assert_eq!(receiver.pull().expect("pull").pulled, 1, "the peer received the envelope before the confirm");
}
