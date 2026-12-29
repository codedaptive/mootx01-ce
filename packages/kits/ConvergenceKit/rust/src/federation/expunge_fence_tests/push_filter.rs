// codechi:test zit
//! A push drops fenced records from its batch and keeps the survivors.

use super::fixtures::*;
use super::relay::*;
use super::*;

// ----- push --------------------------------------------------------------------

#[test]
fn expunge_fence_mixed_batch_preserves_survivors() {
    let storage = make_storage();
    let fenced = Uuid::new_v4();
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    plant(&*storage, queued_record("items", fenced, 1_000, "fenced"), &fenced.to_string());
    plant(&*storage, queued_record("items", first, 1_001, "first"), &first.to_string());
    plant(&*storage, queued_record("items", second, 1_002, "second"), &second.to_string());
    // Fence only: the queued row stays, so the push has to filter it and delete it.
    assert_eq!(fence(&*storage, "items", &[fenced]).expect("fence the key"), 1);

    let relay = RecordingRelay::new();
    let peer_id = identity();
    let peer_key = peer_id.public_key_bytes();
    let mut peer = new_engine(&peer_id, &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0014)).expect("pair the sender with the peer");
    let receipt = sender.push().expect("push");

    assert_eq!(receipt.pushed, 2);
    assert_eq!(
        sent_row_keys(&relay, &peer_key),
        vec![vec![first, second]],
        "the survivors are re-signed and sent in batch order, the fenced record is not"
    );
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "the fenced row is deleted and the survivors are confirmed");
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_mixed_batch_failure_preserves_survivors() {
    for (first_fails, second_fails) in [(true, false), (false, true), (true, true)] {
        let storage = make_storage();
        let erased = Uuid::new_v4();
        let kept = [Uuid::new_v4(), Uuid::new_v4()];
        plant(&*storage, queued_record("items", erased, 1_000, "erased"), &erased.to_string());
        plant(&*storage, queued_record("items", kept[0], 1_001, "first survivor"), &kept[0].to_string());
        plant(&*storage, queued_record("items", kept[1], 1_002, "second survivor"), &kept[1].to_string());
        assert_eq!(fence(&*storage, "items", &[erased]).expect("fence without dropping the queued row"), 1);
        let relay = RecordingRelay::new();
        let (mut sender, mut first, mut second) = two_peer_sender(storage.clone(), &relay);
        let first_key = first.peer_identity().public_key;
        let second_key = second.peer_identity().public_key;
        for (fails, key) in [(first_fails, first_key), (second_fails, second_key)] {
            if fails {
                relay.failures.lock().expect("relay failures").insert(key);
            }
        }

        let receipt = sender.push().expect("push returns its accepted-record receipt");
        assert_eq!(receipt.pushed, if first_fails && second_fails { 0 } else { 2 },
            "records count once if any peer accepts: failures=({first_fails}, {second_fails})");
        assert_eq!(sent_row_keys(&relay, &first_key), vec![kept.to_vec()]);
        assert_eq!(sent_row_keys(&relay, &second_key), vec![kept.to_vec()]);
        assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &kept),
            "fenced entries are purged independently; every survivor stays after any failure");
        assert_eq!(outbox_payloads(&*storage).len(), 2);

        relay.failures.lock().expect("relay failures").clear();
        assert_eq!(sender.push().expect("retry the survivors").pushed, 2);
        assert_eq!(sent_row_keys(&relay, &first_key), vec![kept.to_vec(), kept.to_vec()]);
        assert_eq!(sent_row_keys(&relay, &second_key), vec![kept.to_vec(), kept.to_vec()]);
        assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "the successful retry confirms only survivors");
        sender.disable().expect("disable the sender");
        first.disable().expect("disable the first peer");
        second.disable().expect("disable the second peer");
    }
}

#[test]
fn expunge_fence_all_filtered_completes_once() {
    let storage = make_storage();
    let relay = RecordingRelay::new();
    let peer_id = identity();
    let mut peer = new_engine(&peer_id, &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "queued"), &key.to_string());
    assert_eq!(fence(&*storage, "items", &[key]).expect("fence the key"), 1);

    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0015)).expect("pair the sender with the peer");
    let events = sender.subscribe();
    let receipt = sender.push().expect("push");

    assert_eq!((receipt.pushed, receipt.pulled, receipt.conflicts), (0, 0, 0));
    match sender.state() {
        SyncState::Enabled { last_push_secs, .. } => {
            assert_eq!(last_push_secs, Some(receipt.timestamp_secs), "the last push is stamped with the receipt")
        }
        _ => panic!("the sender must remain enabled"),
    }
    assert_eq!(relay.sent_count(), 0, "a batch filtered to nothing sends no envelope");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    sender.disable().expect("disable the sender");
    let completed = events.try_iter().filter(|event| matches!(event, SyncEvent::PushCompleted { .. })).count();
    assert_eq!(completed, 1, "a push whose batch is filtered to nothing completes exactly once");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_is_scoped_by_table() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "items"), &key.to_string());
    plant(&*storage, queued_record("other", key, 1_001, "other"), &key.to_string());
    assert_eq!(fence(&*storage, "items", &[key]).expect("fence the items key"), 1);

    let relay = RecordingRelay::new();
    let peer_id = identity();
    let peer_key = peer_id.public_key_bytes();
    let mut peer = new_engine(&peer_id, &relay);
    peer.enable(manifest(&["items", "other"], LWW, None), make_storage()).expect("enable the peer");
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items", "other"], LWW, None), storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0016)).expect("pair the sender with the peer");
    assert_eq!(sender.push().expect("push").pushed, 1);

    let batches = sent_batches(&relay, &peer_key);
    let tables: Vec<Vec<String>> = batches
        .iter()
        .map(|batch| batch.iter().map(|record| record.table.clone()).collect::<Vec<String>>())
        .collect();
    assert_eq!(tables, vec![vec!["other".to_string()]], "only the unfenced table's record is sent");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}
