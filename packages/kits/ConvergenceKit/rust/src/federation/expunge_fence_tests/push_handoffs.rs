// codechi:test zit
//! A fence committed before a push, or between two peer handoffs.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

#[test]
fn expunge_fence_before_commit_send_is_permitted() {
    let storage = make_storage();
    let peer_storage = make_storage();
    let relay = RecordingRelay::new();
    let mut peer = new_engine(&identity(), &relay);
    peer.enable(manifest(&["items"], LWW, None), peer_storage.clone()).expect("enable the peer");
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "queued"), &key.to_string());

    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0019)).expect("pair the sender with the peer");
    peer.pair(&sender, HyperplaneFamilySpec::new(0x5259_0019)).expect("pair the peer with the sender");
    assert_eq!(sender.push().expect("push").pushed, 1, "the send precedes the erasure");

    let (fenced, _dropped) = expunge(&*storage, "items", &[key]).expect("the erasure commits");
    assert_eq!(fenced, 1);
    peer.pull().expect("the peer pulls");
    assert_eq!(
        item_note(&*peer_storage, key).as_deref(),
        Some("queued"),
        "a send made before the commit is not recalled"
    );
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_commit_between_peer_handoffs() {
    let storage = make_storage();
    let relay = RecordingRelay::new();
    let first_id = identity();
    let second_id = identity();
    let first_key = first_id.public_key_bytes();
    let second_key = second_id.public_key_bytes();
    let mut first = new_engine(&first_id, &relay);
    first.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the first peer");
    let mut second = new_engine(&second_id, &relay);
    second.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the second peer");
    let erased = Uuid::new_v4();
    let kept = Uuid::new_v4();
    plant(&*storage, queued_record("items", erased, 1_000, "erased"), &erased.to_string());
    plant(&*storage, queued_record("items", kept, 1_001, "kept"), &kept.to_string());

    // Holds the first fence read after the first handoff: the second peer's re-check.
    let barrier = Barrier::new();
    let sent_relay = relay.clone();
    let gate = Gate {
        table: FENCE,
        op: Some(Op::Query),
        when: Box::new(move || sent_relay.sent_count() >= 1),
        barrier: barrier.clone(),
    };
    let (probed_storage, _probe) = probed(&storage, Probe { gate: Some(gate), ..Probe::default() });
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), probed_storage.clone()).expect("enable the sender");
    sender.pair(&first, HyperplaneFamilySpec::new(0x5259_0020)).expect("pair the sender with the first peer");
    sender.pair(&second, HyperplaneFamilySpec::new(0x5259_0020)).expect("pair the sender with the second peer");

    let worker = thread::spawn(move || push_on_thread(sender));
    assert!(barrier.wait_for_arrivals(1), "the push reached the fence read before the second handoff");
    fence(&*storage, "items", &[erased]).expect("the erasure commits between the two handoffs");
    barrier.open();
    let (mut sender, receipt) = worker.join().expect("the push thread");
    let receipt = receipt.expect("push");

    assert_eq!(receipt.pushed, 2, "a record counts once for the peers that accepted it");
    assert_eq!(
        sent_row_keys(&relay, &first_key),
        vec![vec![erased, kept]],
        "the first handoff ran before the commit and still carries the erased key"
    );
    assert_eq!(
        sent_row_keys(&relay, &second_key),
        vec![vec![kept]],
        "the second handoff is filtered after the commit and re-signed"
    );
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    sender.disable().expect("disable the sender");
    first.disable().expect("disable the first peer");
    second.disable().expect("disable the second peer");
}

#[test]
fn expunge_fence_commit_between_peer_handoffs_with_failure() {
    for (first_fails, second_fails, expected_pushed) in [(false, true, 2), (true, false, 1), (true, true, 0)] {
        let storage = make_storage();
        let erased = Uuid::new_v4();
        let kept = Uuid::new_v4();
        plant(&*storage, queued_record("items", erased, 1_000, "erased between peers"), &erased.to_string());
        plant(&*storage, queued_record("items", kept, 1_001, "survivor"), &kept.to_string());
        let relay = RecordingRelay::new();
        let barrier = Barrier::new();
        let sent_relay = relay.clone();
        let gate = Gate {
            table: FENCE,
            op: Some(Op::Query),
            when: Box::new(move || sent_relay.sent_count() >= 1),
            barrier: barrier.clone(),
        };
        let (probed_storage, _probe) = probed(&storage, Probe { gate: Some(gate), ..Probe::default() });
        let (sender, mut first, mut second) = two_peer_sender(probed_storage, &relay);
        let first_key = first.peer_identity().public_key;
        let second_key = second.peer_identity().public_key;
        for (fails, key) in [(first_fails, first_key), (second_fails, second_key)] {
            if fails {
                relay.failures.lock().expect("relay failures").insert(key);
            }
        }

        let worker = thread::spawn(move || push_on_thread(sender));
        assert!(barrier.wait_for_arrivals(1), "the second peer has not yet read its fence");
        assert_eq!(fence(&*storage, "items", &[erased]).expect("commit between handoffs without dropping the outbox row"), 1);
        barrier.open();
        let (mut sender, receipt) = worker.join().expect("join the push thread");
        assert_eq!(receipt.expect("push").pushed, expected_pushed,
            "the count is the union of accepted entry IDs, including an earlier accepted later-fenced entry; failures=({first_fails}, {second_fails})");
        assert_eq!(sent_row_keys(&relay, &first_key), vec![vec![erased, kept]], "the first attempt precedes the erasure");
        assert_eq!(sent_row_keys(&relay, &second_key), vec![vec![kept]], "the second attempt is freshly filtered and signed");
        assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &[kept]),
            "any failure retains the survivor, while the fenced entry is purged even when neither peer accepted");
        assert_eq!(outbox_payloads(&*storage).len(), 1);

        relay.failures.lock().expect("relay failures").clear();
        assert_eq!(sender.push().expect("retry the survivor").pushed, 1);
        assert_eq!(sent_row_keys(&relay, &first_key), vec![vec![erased, kept], vec![kept]]);
        assert_eq!(sent_row_keys(&relay, &second_key), vec![vec![kept], vec![kept]]);
        assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
        sender.disable().expect("disable the sender");
        first.disable().expect("disable the first peer");
        second.disable().expect("disable the second peer");
    }
}
