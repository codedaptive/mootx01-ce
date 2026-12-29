//! Setup for the gate-queue tests (`test-support`): thread A's held bracket, the gate sampling and the foreign audit event.

use super::*;

#[cfg(feature = "test-support")]
pub(super) fn audit_event() -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 7 },
        verb: "store".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 1,
        after_operational: 2,
        after_provenance: 3,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "foreign-writer".into(),
        reason: None,
    }
}

/// Sample completion after observing a queued operation.
#[cfg(feature = "test-support")]
pub(super) fn finished_inside_bracket(fx: &Fixture, flag: &AtomicBool) -> bool {
    await_waiters(fx, 1);
    flag.load(Ordering::SeqCst)
}

/// Thread A: a transaction that writes `a_id`, reports it is open, holds until
/// released, then fails or commits. Returns A's join handle, the "opened"
/// receiver and the "release" sender.
#[cfg(feature = "test-support")]
pub(super) fn held_transaction(
    storage: &Arc<dyn Storage>,
    a_id: Uuid,
    fail: bool,
) -> (thread::JoinHandle<Result<(), StorageError>>, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (opened_tx, opened_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let storage = storage.clone();
    let a = thread::spawn(move || {
        storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", row(a_id, "a"))?;
            opened_tx.send(()).unwrap();
            release_rx.recv().unwrap();
            if fail { Err(injected()) } else { Ok(()) }
        })
    });
    (a, opened_rx, release_tx)
}
