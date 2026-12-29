// codechi:test zit
//! An erasure that commits while a capture or a built batch is held.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

// ----- erasure before the notification is handled ------------------------------

#[test]
fn expunge_fence_delayed_insert_is_never_queued_or_sent() {
    let storage = make_storage();
    let relay = RecordingRelay::new();
    let sender_id = identity();
    let mut peer = new_engine(&identity(), &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    let barrier = Barrier::new();
    let mut sender = new_engine(&sender_id, &relay);
    sender
        .enable(manifest(&["items"], LWW, Some(authorizer(&barrier, true))), storage.clone())
        .expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0001)).expect("pair the sender with the peer");

    let key = Uuid::new_v4();
    write_item(&*storage, key, "delayed");
    assert!(barrier.wait_for_arrivals(1), "the observer reached the authorizer with the insert");
    expunge(&*storage, "items", &[key]).expect("the erasure commits while the insert is held");
    barrier.open();
    sender.disable().expect("disable the sender");

    assert!(side_keys(&*storage, FENCE).contains(&("items".to_string(), key)), "the key is fenced");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "the held insert is not appended after the erasure");

    let mut resumed = new_engine(&sender_id, &relay);
    resumed.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the resumed sender");
    assert_eq!(resumed.push().expect("push").pushed, 0);
    assert_eq!(relay.sent_count(), 0, "the held insert is never sent");
    resumed.disable().expect("disable the resumed sender");
    peer.disable().expect("disable the peer");
}

#[test]
fn expunge_fence_built_batch_is_filtered_after_authorization() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    plant(&*storage, queued_record("items", key, 1_000, "queued"), &key.to_string());
    let relay = RecordingRelay::new();
    let barrier = Barrier::new();
    let mut sender = new_engine(&identity(), &relay);
    sender
        .enable(manifest(&["items"], LWW, Some(authorizer(&barrier, true))), storage.clone())
        .expect("enable the sender");
    let mut peer = new_engine(&identity(), &relay);
    peer.enable(manifest(&["items"], LWW, None), make_storage()).expect("enable the peer");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0002)).expect("pair the sender with the peer");

    let worker = thread::spawn(move || push_on_thread(sender));
    assert!(barrier.wait_for_arrivals(1), "the push reached the authorizer with the batch's first entry");
    expunge(&*storage, "items", &[key]).expect("the erasure commits after the batch was built");
    barrier.open();
    let (mut sender, receipt) = worker.join().expect("the push thread");
    let receipt = receipt.expect("push");

    assert_eq!(receipt.pushed, 0);
    assert_eq!(relay.sent_count(), 0, "the built batch is filtered before its handoff");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    sender.disable().expect("disable the sender");
    peer.disable().expect("disable the peer");
}
