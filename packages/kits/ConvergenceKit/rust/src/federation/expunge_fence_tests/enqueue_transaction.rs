// codechi:test zit
//! The fence check shares the append transaction; no append path bypasses it.

use super::fixtures::*;
use super::probe::*;
use super::relay::*;
use super::*;

// ----- enqueue transaction -----------------------------------------------------

#[test]
fn expunge_fence_check_shares_append_transaction() {
    // The public bypass must use the same transaction for its check and append.
    {
        let storage = make_storage();
        let (probed_storage, probe) = probed(&storage, Probe::default());
        let mut sender = new_engine(&identity(), &RecordingRelay::new());
        sender.enable(manifest(&["items"], LWW, None), probed_storage).expect("enable the explicit sender");
        let mark = probe.operations().len();
        let key = Uuid::new_v4();
        sender.enqueue(queued_record("items", key, 1_000, "explicit")).expect("explicit enqueue");
        assert_enqueue_transaction(&probe.operations()[mark..], false);
        assert_eq!(side_keys(&*storage, FED_OUTBOX_TABLE), pairs("items", &[key]));
        sender.disable().expect("disable the explicit sender");
    }

    let storage = make_storage();
    let key = Uuid::new_v4();
    let latch = Arc::new(AtomicBool::new(false));
    let barrier = Barrier::new();
    let latched = latch.clone();
    // Hold the observer's first outbox operation while an erasure races the capture.
    // The operation trace separately proves that the earlier fence read shares this
    // serializable transaction and precedes the row/column metadata stamps.
    let gate = Gate {
        table: FED_OUTBOX_TABLE,
        op: None,
        when: Box::new(move || latched.load(Ordering::SeqCst)),
        barrier: barrier.clone(),
    };
    let (probed_storage, probe) = probed(&storage, Probe { gate: Some(gate), ..Probe::default() });
    let relay = RecordingRelay::new();
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], ConflictPolicy::FieldLevelLWW, None), probed_storage.clone()).expect("enable the sender");
    let mark = probe.operations().len();
    latch.store(true, Ordering::SeqCst);
    write_item(&*probed_storage, key, "racing");
    assert!(barrier.wait_for_arrivals(1), "the observer's enqueue transaction reached the gate at its outbox operation");

    let raw = storage.clone();
    let erasure = thread::spawn(move || expunge(&*raw, "items", &[key]));
    barrier.open();
    let (_fenced, dropped) = erasure.join().expect("the erasure thread").expect("the erasure commits");
    sender.disable().expect("disable the sender");

    assert_eq!(dropped, 1, "the erasure runs after the enqueue commits, so it drops that entry");
    assert_enqueue_transaction(&probe.operations()[mark..], true);
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty());
    assert_eq!(side_keys(&*storage, FENCE), pairs("items", &[key]));
}

#[test]
fn expunge_fence_direct_append_cannot_bypass() {
    let storage = make_storage();
    let key = Uuid::new_v4();
    assert_eq!(fence(&*storage, "items", &[key]).expect("fence the key"), 1);
    let relay = RecordingRelay::new();
    let mut sender = new_engine(&identity(), &relay);
    sender.enable(manifest(&["items"], LWW, None), storage.clone()).expect("enable the sender");

    sender
        .enqueue(queued_record("items", key, 1_000, "queued"))
        .expect("a fenced enqueue is not an error; it appends nothing");
    assert!(side_keys(&*storage, FED_OUTBOX_TABLE).is_empty(), "a fenced key is appended by no path");
    assert_eq!(storage.row_store().count(FED_OUTBOX_TABLE, None).expect("count the outbox"), 0);
    sender.disable().expect("disable the sender");
}
