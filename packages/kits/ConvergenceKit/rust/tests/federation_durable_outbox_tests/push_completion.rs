// codechi:test rit
use std::collections::BTreeMap;
use std::sync::Arc;
use persistence_kit::TypedValue;
use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine};
use uuid::Uuid;

use super::relays::SendRecordingRelay;
use super::support::{make_pair, make_storage, manifest, outbox_count};

/// A paired push completes with an empty queue or an undecodable-only queue.
#[test]
fn paired_empty_batch_completes_push() {
    for malformed_entries in [0, 1] {
        let storage = make_storage();
        let relay = Arc::new(FederationRelay::new());
        let (mut sender, mut peer) = make_pair(relay.clone(), storage.clone(), make_storage());
        if malformed_entries == 1 {
            let values = BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("table_name".to_string(), TypedValue::Text("items".to_string())),
                ("row_key".to_string(), TypedValue::Text(Uuid::new_v4().to_string())),
                ("hlc_wire".to_string(), TypedValue::Blob(substrate_types::HLC {
                    physical_time: 1000, logical_count: 0, node_id: 1,
                }.wire_bytes().to_vec())),
                ("payload".to_string(), TypedValue::Blob(b"not JSON".to_vec())),
                ("enqueued_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".to_string())),
            ]);
            storage.row_store().insert("_fed_outbox", values).unwrap();
        }
        assert_eq!(outbox_count(&storage), malformed_entries);
        let events = sender.subscribe();
        let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        let receipt = sender.push().unwrap();
        let finished = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        assert_eq!((receipt.pushed, receipt.pulled, receipt.conflicts), (0, 0, 0));
        assert!((started..=finished).contains(&receipt.timestamp_secs));
        match sender.state() {
            convergence_kit::SyncState::Enabled { last_push_secs, .. } => {
                assert_eq!(last_push_secs, Some(receipt.timestamp_secs));
            }
            other => panic!("sender must remain enabled: {other:?}"),
        }
        let completions: Vec<_> = events.try_iter().filter_map(|event| match event {
            convergence_kit::SyncEvent::PushCompleted { receipt } => Some(receipt),
            _ => None,
        }).collect();
        assert_eq!(completions, vec![receipt], "exactly one matching completion");
        assert_eq!(outbox_count(&storage), malformed_entries, "skipped entries stay queued");
        assert_eq!(peer.pull().unwrap().pulled, 0);
        sender.disable().unwrap();
        peer.disable().unwrap();
    }
}

/// Without pairing, push is a no-op rather than a completed cycle.
#[test]
fn no_peers_push_does_not_complete() {
    let mut sender = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()));
    sender.enable(manifest(), make_storage()).unwrap();
    let events = sender.subscribe();
    assert_eq!(sender.push().unwrap().pushed, 0);
    match sender.state() {
        convergence_kit::SyncState::Enabled { last_push_secs, .. } => assert_eq!(last_push_secs, None),
        other => panic!("sender must remain enabled: {other:?}"),
    }
    assert!(!events.try_iter().any(|event| matches!(event, convergence_kit::SyncEvent::PushCompleted { .. })));
    sender.disable().unwrap();
}

/// Count records once on any acceptance; confirm only on unanimous acceptance.
#[test]
fn pushed_counts_records_accepted_by_any_peer() {
    for acceptance_mask in [0_u8, 1, 2, 3] {
        let relay = Arc::new(SendRecordingRelay::default());
        let storage = make_storage();
        let (mut sender, mut first) = make_pair(relay.clone(), storage.clone(), make_storage());
        let mut second = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
        second.enable(manifest(), make_storage()).unwrap();
        sender.pair(&second, convergence_kit::HyperplaneFamilySpec::new(42)).unwrap();
        let recipients = [first.peer_identity().public_key, second.peer_identity().public_key];
        *relay.failing.lock().unwrap() = recipients.iter().enumerate().filter_map(|(index, key)| {
            (acceptance_mask & (1 << index) == 0).then_some(*key)
        }).collect();
        for time in 1000..=1001 {
            sender.enqueue(convergence_kit::SyncRecord::new(
                "items", convergence_kit::SyncEventKind::Insert, Uuid::new_v4(), None,
                substrate_types::HLC { physical_time: time, logical_count: 0, node_id: 1 },
                1, "test-kit",
            )).unwrap();
        }
        assert_eq!(outbox_count(&storage), 2);
        let events = sender.subscribe();
        let receipt = sender.push().unwrap();
        assert_eq!(receipt.pushed, if acceptance_mask == 0 { 0 } else { 2 }, "count records, not sends");
        let attempts = relay.attempts.lock().unwrap();
        assert_eq!(attempts.iter().map(|(key, _)| *key).collect::<Vec<_>>(), recipients);
        for (_, payload) in attempts.iter() {
            assert_eq!(serde_json::from_slice::<Vec<convergence_kit::SyncRecord>>(payload).unwrap().len(), 2);
        }
        drop(attempts);
        assert_eq!(outbox_count(&storage), if acceptance_mask == 3 { 0 } else { 2 },
            "any failure retains the complete batch");
        match sender.state() {
            convergence_kit::SyncState::Enabled { last_push_secs, .. } => {
                assert_eq!(last_push_secs, Some(receipt.timestamp_secs));
            }
            other => panic!("sender must remain enabled: {other:?}"),
        }
        let completions: Vec<_> = events.try_iter().filter_map(|event| match event {
            convergence_kit::SyncEvent::PushCompleted { receipt } => Some(receipt),
            _ => None,
        }).collect();
        assert_eq!(completions, vec![receipt]);
        sender.disable().unwrap();
        first.disable().unwrap();
        second.disable().unwrap();
    }
}
