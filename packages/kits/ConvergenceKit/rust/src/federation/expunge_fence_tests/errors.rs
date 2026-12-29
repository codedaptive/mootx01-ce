// codechi:test rit
//! Fence read and outbox delete errors at push, enqueue and observer capture.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

// ----- read and delete errors --------------------------------------------------

#[test]
fn expunge_fence_read_error_fails_push() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "queued"), &key.to_string());
    let (probed_storage, _probe) = probed(
        &storage,
        Probe { refuse: vec![(FENCE, Op::Query), (FENCE, Op::Count)], ..Probe::default() },
    );
    let relay = RecordingRelay::new();
    let mut peer = new_engine(&identity(), &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), probed_storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0006)).expect("pair the sender with the peer");

    match sender.push() {
        Err(error) => assert!(
            matches!(error, SyncError::TransportFailure { .. }),
            "a fence read failure is a transport failure, got {error:?}"
        ),
        Ok(_) => panic!("push was expected to fail on the fence read"),
    }
    assert_eq!(relay.sent_count(), 0, "nothing is handed to the transport");
    assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &[key]), "the entry stays queued");
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_delete_error_fails_push() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "queued"), &key.to_string());
    assert_eq!(fence(&*storage, "items", &[key]).expect("fence the key"), 1);
    let (probed_storage, _probe) = probed(
        &storage,
        Probe {
            refuse: vec![(FED_OUTBOX_TABLE, Op::Delete), (FED_OUTBOX_TABLE, Op::DeleteSync)],
            ..Probe::default()
        },
    );
    let relay = RecordingRelay::new();
    let mut peer = new_engine(&identity(), &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), probed_storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0007)).expect("pair the sender with the peer");

    match sender.push() {
        Err(error) => assert!(
            matches!(error, SyncError::TransportFailure { .. }),
            "a delete failure is a transport failure, got {error:?}"
        ),
        Ok(_) => panic!("push was expected to fail on the fenced row's delete"),
    }
    assert_eq!(relay.sent_count(), 0, "nothing is handed to the transport");
    assert_eq!(
        side_keys(&*storage, FED_OUTBOX_TABLE),
        pairs("items", &[key]),
        "the fenced row stays queued when its delete fails"
    );
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_read_error_aborts_append() {
    let storage = make_storage();
    let (probed_storage, _probe) = probed(
        &storage,
        Probe { refuse: vec![(FENCE, Op::Query), (FENCE, Op::Count)], ..Probe::default() },
    );
    let mut sender = new_engine(&identity(), &RecordingRelay::new());
    sender.enable(manifest(&["items"], LWW, None), probed_storage.clone()).expect("enable the sender");
    let key = Uuid::new_v4();

    match sender.enqueue(queued_record("items", key, 1_000, "queued")) {
        Err(error) => assert!(
            matches!(error, SyncError::TransportFailure { .. }),
            "the fence read's refusal reaches the caller, got {error:?}"
        ),
        Ok(()) => panic!("the append was expected to fail on the fence read"),
    }
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "the append commits nothing");
    sender.disable().expect("disable the sender");
}

#[test]
fn expunge_fence_observer_read_error_aborts_capture() {
    let storage = make_storage();
    let failed = Barrier::new();
    let (probed_storage, probe) = probed(
        &storage,
        Probe {
            refuse: vec![(FENCE, Op::Query), (FENCE, Op::Count)],
            transaction_failed: Some(failed.clone()),
            ..Probe::default()
        },
    );
    let mut sender = new_engine(&identity(), &RecordingRelay::new());
    sender.enable(manifest(&["items"], ConflictPolicy::FieldLevelLWW, None), probed_storage).expect("enable the sender");
    let events = sender.subscribe();
    let mark = probe.operations().len();
    let key = Uuid::new_v4();
    write_item(&*storage, key, "committed despite capture failure");
    assert_eq!(item_note(&*storage, key).as_deref(), Some("committed despite capture failure"));
    assert!(failed.wait_for_arrivals(1), "the worker's refused capture transaction returned after rollback");

    // The same worker must finish its existing error/log boundary and process a
    // second notification. No sleep, production test hook, or new error/event is needed.
    let next = Uuid::new_v4();
    write_item(&*storage, next, "the observer keeps running");
    assert!(failed.wait_for_arrivals(2), "the worker continued after reporting the first failed capture");
    assert!(matches!(sender.state(), SyncState::Enabled { .. }));
    sender.disable().expect("join the worker after its second error boundary");

    let operations = probe.operations();
    let capture = &operations[mark..];
    assert_eq!(capture.iter().filter(|operation| operation.table == FENCE).count(), 2, "each notification reached its refused fence read");
    assert!(capture.iter().filter(|operation| operation.table == FENCE).all(|operation| {
        matches!(operation.op, Op::Query | Op::Count)
            && operation.transaction.is_some_and(|transaction| transaction.isolation == IsolationLevel::Serializable)
    }), "the refusals happen inside serializable capture transactions");
    assert!(capture.iter().all(|operation| {
        operation.table != FED_OUTBOX_TABLE && operation.table != FED_SYNC_META_TABLE && operation.table != FED_SYNC_META_COLS_TABLE
    }), "neither capture even attempts an outbox or metadata operation after its refused read: {capture:?}");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    for id in [key, next] {
        assert_eq!(side_rows_for(&*storage, FED_SYNC_META_TABLE, id), 0);
        assert_eq!(side_rows_for(&*storage, FED_SYNC_META_COLS_TABLE, id), 0);
    }
    assert_eq!(item_note(&*storage, next).as_deref(), Some("the observer keeps running"));
    assert!(events.try_iter().next().is_none(), "observer capture errors stay at the existing logging boundary");
}
