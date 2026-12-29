// codechi:test rit
//! Another thread's writes and transactions wait at the gate for the open bracket, then run on their own in arrival order.

use super::*;

// ─── A rolls back: B's writes survive, A's do not ───────────────────────────

/// B's three writes wait at the gate until A's rollback, then commit on their own,
/// so A's rollback cannot take them with it.
#[cfg(feature = "test-support")]
#[test]
fn foreign_writes_survive_rollback() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (a_id, b_id) = (Uuid::new_v4(), Uuid::new_v4());
        let (sync_insert, sync_upsert, seeded) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        fx.storage.row_store().insert("items", row(seeded, "seed")).unwrap();
        let event = audit_event();
        let (a, opened, release) = held_transaction(&fx.storage, a_id, true);
        opened.recv().unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let b = {
            let (storage, done, event) = (fx.storage.clone(), done.clone(), event.clone());
            thread::spawn(move || {
                let rows = storage.row_store();
                // The sync-apply writers (federation inbound) are writes too.
                // They go first, so each one reaches the gate while A is open;
                // a gated write ahead of them would hold them past A's end.
                rows.insert_sync("items", row(sync_insert, "sync-insert")).unwrap();
                rows.upsert_sync("items", row(sync_upsert, "sync-upsert"), &["id".to_string()]).unwrap();
                rows.delete_sync("items", &StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(seeded)))
                    .unwrap();
                rows.insert("items", row(b_id, "b")).unwrap();
                storage.audit_log().append(event).unwrap();
                storage.blob_store().put("foreign-blob", &[0xB]).unwrap();
                done.store(true, Ordering::SeqCst);
            })
        };
        // B must not finish before A releases the gate.
        let finished_inside_a = finished_inside_bracket(&fx, &done);
        release.send(()).unwrap();
        assert!(a.join().unwrap().is_err(), "{backend:?}: A must roll back");
        b.join().unwrap();
        assert!(!finished_inside_a, "{backend:?}: foreign writes completed while A was open: they joined it");
        assert_eq!(val(&fx.storage, a_id), None, "{backend:?}: A rolled back: its row must be absent");
        assert_eq!(val(&fx.storage, b_id).as_deref(), Some("b"), "{backend:?}: B's row must survive");
        assert_eq!(val(&fx.storage, sync_insert).as_deref(), Some("sync-insert"), "{backend:?}: B's insert_sync must survive");
        assert_eq!(val(&fx.storage, sync_upsert).as_deref(), Some("sync-upsert"), "{backend:?}: B's upsert_sync must survive");
        assert_eq!(val(&fx.storage, seeded), None, "{backend:?}: B's delete_sync must survive");
        assert_eq!(fx.storage.audit_log().events_for_row(event.row_id).unwrap().len(), 1,
            "{backend:?}: B's audit event must survive");
        assert!(fx.storage.blob_store().exists("foreign-blob").unwrap(), "{backend:?}: B's blob must survive");
    }
}

// ─── A commits: B's writes commit separately, after A ───────────────────────

#[cfg(feature = "test-support")]
#[test]
fn foreign_write_runs_after_commit() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (a_id, b_id) = (Uuid::new_v4(), Uuid::new_v4());
        let (a, opened, release) = held_transaction(&fx.storage, a_id, false);
        opened.recv().unwrap();
        let done = Arc::new(AtomicBool::new(false));
        let b = {
            let (storage, done) = (fx.storage.clone(), done.clone());
            thread::spawn(move || {
                // Same key A wrote: B's upsert must land after A's commit.
                storage.row_store().upsert("items", row(a_id, "b-after-a"), &["id".to_string()]).unwrap();
                storage.row_store().insert("items", row(b_id, "b")).unwrap();
                done.store(true, Ordering::SeqCst);
            })
        };
        let finished_inside_a = finished_inside_bracket(&fx, &done);
        release.send(()).unwrap();
        a.join().unwrap().unwrap();
        b.join().unwrap();
        assert!(!finished_inside_a, "{backend:?}: foreign writes completed while A was open: they joined it");
        assert_eq!(val(&fx.storage, a_id).as_deref(), Some("b-after-a"), "{backend:?}: B must run after A's commit");
        assert_eq!(val(&fx.storage, b_id).as_deref(), Some("b"));
    }
}

// ─── Waiting writes run in arrival order ────────────────────────────────────

#[cfg(feature = "test-support")]
#[test]
fn waiting_writes_run_in_arrival_order() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (a_id, key) = (Uuid::new_v4(), Uuid::new_v4());
        let (a, opened, release) = held_transaction(&fx.storage, a_id, true);
        opened.recv_timeout(Duration::from_secs(10)).expect("A must open its bracket");
        assert_eq!((fx.gate_waiter_count)(), 0, "{backend:?}: the holder is not queued");
        let writer = |val: &'static str| {
            let storage = fx.storage.clone();
            thread::spawn(move || {
                storage.row_store().upsert("items", row(key, val), &["id".to_string()]).unwrap();
            })
        };
        let first = writer("first");
        await_waiters(&fx, 1);
        let second = writer("second");
        await_waiters(&fx, 2);
        release.send(()).unwrap();
        assert!(a.join().unwrap().is_err());
        first.join().unwrap();
        second.join().unwrap();
        assert_eq!((fx.gate_waiter_count)(), 0, "{backend:?}: both writes have been served");
        assert_eq!(val(&fx.storage, key).as_deref(), Some("second"), "{backend:?}: the later arrival must run last");
    }
}

// ─── A foreign transaction waits for the open one ───────────────────────────

#[cfg(feature = "test-support")]
#[test]
fn foreign_transaction_waits() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (a_id, b_id) = (Uuid::new_v4(), Uuid::new_v4());
        let (a, opened, release) = held_transaction(&fx.storage, a_id, true);
        opened.recv().unwrap();
        let started = Arc::new(AtomicBool::new(false));
        let b = {
            let (storage, started) = (fx.storage.clone(), started.clone());
            thread::spawn(move || {
                storage
                    .transaction(IsolationLevel::Serializable, &mut |txn| {
                        started.store(true, Ordering::SeqCst);
                        txn.row_store().insert("items", row(b_id, "b")).map(|_| ())
                    })
                    .unwrap();
            })
        };
        let started_inside_a = finished_inside_bracket(&fx, &started);
        release.send(()).unwrap();
        assert!(a.join().unwrap().is_err());
        b.join().unwrap();
        assert!(!started_inside_a, "{backend:?}: B's transaction body ran while A's was open");
        assert_eq!(val(&fx.storage, a_id), None);
        assert_eq!(val(&fx.storage, b_id).as_deref(), Some("b"));
    }
}
