// codechi:test zit
//! Local writes to a fenced key, across a reopen and beside a re-added key.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

// ----- local writes to a fenced key --------------------------------------------

#[test]
fn expunge_fence_scrub_update_is_not_queued() {
    let storage = make_storage();
    let erased = Uuid::new_v4();
    let kept = Uuid::new_v4();
    write_item(&*storage, erased, "before-erasure");
    assert_eq!(fence(&*storage, "items", &[erased]).expect("fence the key"), 1);

    let relay = RecordingRelay::new();
    let barrier = Barrier::new();
    let mut sender = new_engine(&identity(), &relay);
    sender
        .enable(manifest(&["items"], LWW, Some(authorizer(&barrier, false))), storage.clone())
        .expect("enable the sender");
    write_item(&*storage, kept, "control");
    write_item(&*storage, erased, "scrubbed");
    assert!(barrier.wait_for_arrivals(2), "both observed writes reached the authorizer");
    sender.disable().expect("disable the sender");

    assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &[kept]), "only the control insert is queued");
    assert_eq!(item_note(&*storage, erased).as_deref(), Some("scrubbed"), "the local scrub still writes the row");
}

#[test]
fn expunge_fence_field_lww_does_not_requeue_or_restamp() {
    let storage = make_storage();
    let erased = Uuid::new_v4();
    let kept = Uuid::new_v4();
    write_item(&*storage, erased, "before-erasure");
    assert_eq!(fence(&*storage, "items", &[erased]).expect("fence the key"), 1);

    let relay = RecordingRelay::new();
    let barrier = Barrier::new();
    let mut sender = new_engine(&identity(), &relay);
    sender
        .enable(
            manifest(&["items"], ConflictPolicy::FieldLevelLWW, Some(authorizer(&barrier, false))),
            storage.clone(),
        )
        .expect("enable the sender");
    write_item(&*storage, kept, "control");
    write_item(&*storage, erased, "scrubbed");
    assert!(barrier.wait_for_arrivals(2), "both observed writes reached the authorizer");
    sender.disable().expect("disable the sender");

    assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &[kept]), "only the control insert is queued");
    assert!(
        side_rows_for(&*storage, FED_SYNC_META_COLS_TABLE, kept) > 0,
        "the control write stamps its column HLCs"
    );
    assert_eq!(
        side_rows_for(&*storage, FED_SYNC_META_COLS_TABLE, erased),
        0,
        "the fenced key's column HLCs are not restamped"
    );
    assert_eq!(
        side_rows_for(&*storage, FED_SYNC_META_TABLE, erased),
        0,
        "the fenced key's row HLC is not restamped"
    );
}

// ----- restart and re-add ------------------------------------------------------

#[test]
fn expunge_fence_survives_storage_reopen() {
    let scratch = Scratch(std::env::temp_dir().join(format!("expunge-fence-{}", Uuid::new_v4())));
    std::fs::create_dir_all(&scratch.0).expect("create the scratch directory");
    let path = scratch.0.join("estate.sqlite").to_string_lossy().into_owned();
    let estate_id = Uuid::new_v4();
    let erased = Uuid::new_v4();
    let kept = Uuid::new_v4();

    let first = open_sqlite(&path, estate_id);
    write_item(&*first, erased, "before-erasure");
    assert_eq!(fence(&*first, "items", &[erased]).expect("fence the key"), 1);
    first.close().expect("close the first handle");

    let second = open_sqlite(&path, estate_id);
    assert_eq!(side_keys(&*second, FENCE), pairs("items", &[erased]), "the fence is durable across the reopen");
    let relay = RecordingRelay::new();
    let barrier = Barrier::new();
    let mut sender = new_engine(&identity(), &relay);
    sender
        .enable(manifest(&["items"], LWW, Some(authorizer(&barrier, false))), second.clone())
        .expect("enable the sender");
    write_item(&*second, erased, "scrubbed");
    write_item(&*second, kept, "control");
    assert!(barrier.wait_for_arrivals(2), "both observed writes reached the authorizer");
    sender.disable().expect("disable the sender");

    assert_eq!(
        side_keys(&*second, FED_OUTBOX_TABLE),
        pairs("items", &[kept]),
        "the fenced key is not queued after the reopen"
    );
    second.close().expect("close the second handle");
}

#[test]
fn expunge_fence_readd_with_new_key_syncs() {
    let storage = make_storage();
    let peer_storage = make_storage();
    let relay = RecordingRelay::new();
    let sender_id = identity();
    let peer_id = identity();
    let peer_key = peer_id.public_key_bytes();
    let mut peer = new_engine(&peer_id, &relay);
    peer.enable(manifest(&["items"], LWW, None), peer_storage.clone()).expect("enable the peer");
    let erased = Uuid::new_v4();
    let fresh = Uuid::new_v4();
    assert_eq!(fence(&*storage, "items", &[erased]).expect("fence the key"), 1);

    let barrier = Barrier::new();
    let mut sender = new_engine(&sender_id, &relay);
    sender
        .enable(manifest(&["items"], LWW, Some(authorizer(&barrier, false))), storage.clone())
        .expect("enable the sender");
    sender.pair(&peer, HyperplaneFamilySpec::new(0x5259_0005)).expect("pair the sender with the peer");
    peer.pair(&sender, HyperplaneFamilySpec::new(0x5259_0005)).expect("pair the peer with the sender");
    write_item(&*storage, erased, "erased");
    write_item(&*storage, fresh, "readded");
    assert!(barrier.wait_for_arrivals(2), "both observed writes reached the authorizer");
    sender.disable().expect("disable the sender");

    let mut resumed = new_engine(&sender_id, &relay);
    resumed.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the resumed sender");
    assert_eq!(resumed.push().expect("push").pushed, 1);
    assert_eq!(sent_row_keys(&relay, &peer_key), vec![vec![fresh]], "only the new key is sent");
    peer.pull().expect("the peer pulls");
    assert_eq!(item_note(&*peer_storage, fresh).as_deref(), Some("readded"), "a new key syncs after the fence");
    assert_eq!(item_note(&*peer_storage, erased), None, "the fenced key does not reach the peer");
    resumed.disable().expect("disable the resumed sender");
    peer.disable().expect("disable the peer");
}
